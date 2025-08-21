/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

use crate::types::*;
use crate::sys::syscall as sys;
use core::sync::atomic::{AtomicU32, Ordering};

/// Heap allocator configuration
#[derive(Debug, Clone, Copy)]
pub struct HeapConfig {
    pub initial_size: usize,
    pub max_size: usize,
    pub grow_factor: f32,
    pub alignment: usize,
}

impl Default for HeapConfig {
    /// Returns the default heap configuration.
    /// - Initial size: 1MB
    /// - Max size: 1GB
    /// - Grow factor: 1.5
    /// - Alignment: 16 bytes
    fn default() -> Self {
        Self {
            initial_size: 1024 * 1024, // 1MB
            max_size: 1024 * 1024 * 1024, // 1GB
            grow_factor: 1.5,
            alignment: 16,
        }
    }
}

/// Heap memory block state
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u8)]
pub enum BlockState {
    Free = 0,
    Allocated = 1,
    Guard = 2,
}

/// Memory block header
#[repr(C)]
pub struct BlockHeader {
    pub size: usize,
    pub state: BlockState,
    pub prev: *mut BlockHeader,
    pub next: *mut BlockHeader,
    pub magic: u32,
}

impl BlockHeader {
    pub const MAGIC: u32 = 0xDEADBEEF;
    
    /// Creates a new block header with the given size and state.
    pub fn new(size: usize, state: BlockState) -> Self {
        Self {
            size,
            state,
            prev: core::ptr::null_mut(),
            next: core::ptr::null_mut(),
            magic: Self::MAGIC,
        }
    }
    
    /// Checks if the block header is valid by verifying the magic number.
    pub fn is_valid(&self) -> bool {
        self.magic == Self::MAGIC
    }
    
    /// Returns a pointer to the data region of the block.
    pub fn data_ptr(&self) -> *mut u8 {
        unsafe { (self as *const _ as *mut u8).add(core::mem::size_of::<BlockHeader>()) }
    }
    
    /// Converts a pointer to the data region to a pointer to the block header.
    pub fn from_data_ptr(ptr: *mut u8) -> *mut BlockHeader {
        unsafe { ptr.sub(core::mem::size_of::<BlockHeader>()) as *mut BlockHeader }
    }
}

/// System-level heap allocator
pub struct SystemHeap {
    base: *mut u8,
    size: usize,
    used: usize,
    config: HeapConfig,
    free_list: *mut BlockHeader,
    allocated_list: *mut BlockHeader,
    lock: AtomicU32,
}

impl SystemHeap {
    /// Creates a new system heap with the given configuration.
    /// Returns `None` if memory mapping fails.
    pub fn new(config: HeapConfig) -> Option<Self> {
        let size = config.initial_size;
        
        let base = unsafe {
            sys::sys_mmap(
                core::ptr::null_mut(),
                size,
                0x1 | 0x2,  // PROT_READ | PROT_WRITE
                0x1 | 0x20, // MAP_PRIVATE | MAP_ANONYMOUS
                -1,
                0,
            )
        };
        
        if base == (-1isize as *mut u8) {
            return None;
        }
        
        let mut heap = Self {
            base,
            size,
            used: 0,
            config,
            free_list: core::ptr::null_mut(),
            allocated_list: core::ptr::null_mut(),
            lock: AtomicU32::new(0),
        };
        
        // Initialize the free block
        heap.initialize_heap();
        
        Some(heap)
    }
    
    /// Initializes the heap by creating the first free block.
    fn initialize_heap(&mut self) {
        let first_block = self.base as *mut BlockHeader;
        unsafe {
            *first_block = BlockHeader::new(
                self.size - core::mem::size_of::<BlockHeader>(),
                BlockState::Free
            );
            self.free_list = first_block;
        }
    }
    
    /// Allocates a block of memory of the given size.
    /// Returns a pointer to the allocated memory or `null_mut()` if allocation fails.
    pub fn malloc(&mut self, size: usize) -> *mut u8 {
        self.lock_heap();
        let result = self.allocate_block(size);
        self.unlock_heap();
        result
    }
    
    /// Frees the memory block pointed to by `ptr`.
    /// Does nothing if `ptr` is `null_mut()`.
    pub fn free(&mut self, ptr: *mut u8) {
        if ptr.is_null() {
            return;
        }
        
        self.lock_heap();
        self.deallocate_block(ptr);
        self.unlock_heap();
    }
    
    /// Reallocates the memory block pointed to by `ptr` to the new size.
    /// - If `ptr` is `null_mut()`, it behaves like `malloc`.
    /// - If `new_size` is 0, it behaves like `free`.
    /// Returns a pointer to the reallocated memory or `null_mut()` if reallocation fails.
    pub fn realloc(&mut self, ptr: *mut u8, new_size: usize) -> *mut u8 {
        if ptr.is_null() {
            return self.malloc(new_size);
        }
        
        if new_size == 0 {
            self.free(ptr);
            return core::ptr::null_mut();
        }
        
        self.lock_heap();
        let header = BlockHeader::from_data_ptr(ptr);
        
        if !header.is_valid() {
            self.unlock_heap();
            return core::ptr::null_mut();
        }
        
        let old_size = header.size;
        let new_ptr = self.allocate_block(new_size);
        
        if !new_ptr.is_null() {
            unsafe {
                core::ptr::copy_nonoverlapping(ptr, new_ptr, core::cmp::min(old_size, new_size));
            }
            self.deallocate_block(ptr);
        }
        
        self.unlock_heap();
        new_ptr
    }
    
    /// Attempts to allocate a block of memory of the given size.
    /// Returns a pointer to the allocated memory or `null_mut()` if allocation fails.
    fn allocate_block(&mut self, size: usize) -> *mut u8 {
        let aligned_size = self.align_size(size);
        let total_size = aligned_size + core::mem::size_of::<BlockHeader>();
        
        let mut current = self.free_list;
        let mut prev: *mut BlockHeader = core::ptr::null_mut();
        
        while !current.is_null() {
            unsafe {
                if (*current).size >= total_size {
                    return self.split_block(current, prev, total_size);
                }
                prev = current;
                current = (*current).next;
            }
        }
        
        // Try to extend the heap
        if let Some(new_ptr) = self.extend_heap(total_size) {
            return new_ptr;
        }
        
        core::ptr::null_mut()
    }
    
    /// Splits a free block into two blocks if there is enough remaining space.
    /// Returns a pointer to the allocated memory.
    fn split_block(&mut self, block: *mut BlockHeader, prev: *mut BlockHeader, total_size: usize) -> *mut u8 {
        unsafe {
            let remaining_size = (*block).size - total_size;
            
            if remaining_size > core::mem::size_of::<BlockHeader>() + 16 {
                // Split the block
                let new_block = (block as *mut u8).add(total_size) as *mut BlockHeader;
                *new_block = BlockHeader::new(remaining_size - core::mem::size_of::<BlockHeader>(), BlockState::Free);
                
                new_block.as_mut().unwrap().next = (*block).next;
                new_block.as_mut().unwrap().prev = (*block).prev;
                
                (*block).size = total_size - core::mem::size_of::<BlockHeader>();
                (*block).state = BlockState::Allocated;
            } else {
                // Use the whole block
                (*block).state = BlockState::Allocated;
            }
            
            // Add to the allocated list
            (*block).next = self.allocated_list;
            (*block).prev = core::ptr::null_mut();
            if !self.allocated_list.is_null() {
                (*self.allocated_list).prev = block;
            }
            self.allocated_list = block;
            
            self.used += (*block).size + core::mem::size_of::<BlockHeader>();
            (*block).data_ptr()
        }
    }
    
    /// Deallocates the memory block pointed to by `ptr`.
    fn deallocate_block(&mut self, ptr: *mut u8) {
        let header = BlockHeader::from_data_ptr(ptr);
        
        unsafe {
            if !header.is_valid() {
                return;
            }
            
            // Remove from the allocated list
            if !(*header).prev.is_null() {
                (*(*header).prev).next = (*header).next;
            } else {
                self.allocated_list = (*header).next;
            }
            
            if !(*header).next.is_null() {
                (*(*header).next).prev = (*header).prev;
            }
            
            // Coalesce adjacent free blocks
            (*header).state = BlockState::Free;
            self.coalesce_blocks(header);
            
            self.used -= (*header).size + core::mem::size_of::<BlockHeader>();
        }
    }
    
    /// Coalesces the given block with its adjacent free block if possible.
    fn coalesce_blocks(&mut self, block: *mut BlockHeader) {
        unsafe {
            // Coalesce with the next block
            let next_block = (block as *mut u8).add((*block).size + core::mem::size_of::<BlockHeader>()) as *mut BlockHeader;
            if (next_block as *mut u8) < self.base.add(self.size) &&
               !next_block.is_null() &&
               (*next_block).state == BlockState::Free {
                (*block).size += (*next_block).size + core::mem::size_of::<BlockHeader>();
            }
        }
    }
    
    /// Attempts to extend the heap to accommodate the required size.
    /// Returns `Some(pointer)` to the allocated memory if successful, `None` otherwise.
    fn extend_heap(&mut self, required_size: usize) -> Option<*mut u8> {
        let new_size = (self.size as f32 * self.config.grow_factor) as usize;
        let min_size = self.size + required_size;
        let final_size = core::cmp::max(new_size, min_size);
        
        if final_size > self.config.max_size {
            return None;
        }
        
        let new_base = unsafe {
            sys::sys_mmap(
                self.base.add(self.size),
                final_size - self.size,
                0x1 | 0x2,
                0x1 | 0x20,
                -1,
                0,
            )
        };
        
        if new_base == (-1isize as *mut u8) {
            return None;
        }
        
        self.size = final_size;
        
        // Create a new free block
        let new_block = new_base as *mut BlockHeader;
        unsafe {
            *new_block = BlockHeader::new(
                final_size - self.size - core::mem::size_of::<BlockHeader>(),
                BlockState::Free
            );
        }
        
        None
    }
    
    /// 分配内存
    pub fn allocate(&self, size: usize, align: usize) -> Option<*mut u8> {
        self.alloc(size, align)
    }

    /// 释放内存
    pub fn deallocate(&self, ptr: *mut u8, size: usize, align: usize) {
        self.dealloc(ptr, size, align)
    }
    
    /// Aligns the given size to the heap's alignment configuration.
    fn align_size(&self, size: usize) -> usize {
        (size + self.config.alignment - 1) & !(self.config.alignment - 1)
    }
    
    /// Locks the heap to ensure exclusive access.
    fn lock_heap(&self) {
        while self.lock.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed).is_err() {
            // Spin wait
        }
    }
    
    /// Unlocks the heap to allow other access.
    fn unlock_heap(&self) {
        self.lock.store(0, Ordering::Release);
    }
    
    /// Gets the heap statistics.
    pub fn get_stats(&self) -> HeapStats {
        HeapStats {
            total_size: self.size,
            used_size: self.used,
            free_size: self.size - self.used,
            block_count: self.count_blocks(),
        }
    }
    
    /// Counts the number of allocated blocks in the heap.
    fn count_blocks(&self) -> usize {
        let mut count = 0;
        let mut current = self.allocated_list;
        
        while !current.is_null() {
            count += 1;
            unsafe { current = (*current).next; }
        }
        
        count
    }
}

/// Heap statistics
#[derive(Debug, Clone, Copy)]
pub struct HeapStats {
    pub total_size: usize,
    pub used_size: usize,
    pub free_size: usize,
    pub block_count: usize,
}

// Global system heap
static mut SYSTEM_HEAP: Option<SystemHeap> = None;

/// Initializes the global system heap with default configuration.
pub fn init_system_heap() {
    unsafe {
        core::ptr::write(&raw mut SYSTEM_HEAP, SystemHeap::new(HeapConfig::default()));
    }
}

/// Allocates a block of memory using the global system heap.
/// Returns a pointer to the allocated memory or `null_mut()` if allocation fails.
pub fn system_malloc(size: usize) -> *mut u8 {
    unsafe {
        let heap_ptr = &raw mut SYSTEM_HEAP;
        if let Some(ref mut heap) = heap_ptr.read() {
            heap.malloc(size)
        } else {
            core::ptr::null_mut()
        }
    }
}

/// Frees the memory block pointed to by `ptr` using the global system heap.
/// Does nothing if `ptr` is `null_mut()`.
pub fn system_free(ptr: *mut u8) {
    unsafe {
        let heap_ptr = &raw mut SYSTEM_HEAP;
        if let Some(ref mut heap) = heap_ptr.read() {
            heap.free(ptr);
        }
    }
}

/// Reallocates the memory block pointed to by `ptr` to the new size using the global system heap.
/// - If `ptr` is `null_mut()`, it behaves like `system_malloc`.
/// - If `new_size` is 0, it behaves like `system_free`.
/// Returns a pointer to the reallocated memory or `null_mut()` if reallocation fails.
pub fn system_realloc(ptr: *mut u8, new_size: usize) -> *mut u8 {
    unsafe {
        let heap_ptr = &raw mut SYSTEM_HEAP;
        if let Some(ref mut heap) = heap_ptr.read() {
            heap.realloc(ptr, new_size)
        } else {
            core::ptr::null_mut()
        }
    }
}
    
    pub fn dealloc(&mut self, ptr: *mut u8, _layout: Layout) {
        self.free(ptr);
    }
    
    if ptr.is_null() {
            return;
        }
        
        let block = (ptr as *mut u8).sub(core::mem::size_of::<BlockHeader>()) as *mut BlockHeader;
        unsafe {
            (*block).is_free = true;
            self.coalesce_blocks();
        }
    }