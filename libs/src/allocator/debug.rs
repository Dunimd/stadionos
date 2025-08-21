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

use alloc::format;
use crate::types::*;
use core::arch::asm;
use alloc::string::String;
use core::sync::atomic::{AtomicU32, Ordering};

/// Memory debugging flags
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u32)]
pub enum DebugFlags {
    /// No debug flags enabled
    None = 0,
    /// Enable memory bounds checking
    EnableBoundsChecking = 1 << 0,
    /// Enable memory leak detection
    EnableLeakDetection = 1 << 1,
    /// Enable double free detection
    EnableDoubleFreeDetection = 1 << 2,
    /// Enable use after free detection
    EnableUseAfterFreeDetection = 1 << 3,
    /// Enable stack trace capture
    EnableStackTraces = 1 << 4,
    /// Enable memory pattern filling
    EnablePatternFilling = 1 << 5,
    /// Enable memory statistics collection
    EnableStatistics = 1 << 6,
    /// Enable all debug flags
    All = 0xFFFFFFFF,
}

/// Checks if the current flags contain the specified flag.
///
/// # Arguments
///
/// * `flag` - The flag to check for.
///
/// # Returns
///
/// `true` if the current flags contain the specified flag, `false` otherwise.
impl DebugFlags {
    pub fn contains(&self, flag: DebugFlags) -> bool {
        (*self as u32) & (flag as u32) != 0
    }
}

/// Memory debugging header
#[repr(C)]
pub struct DebugHeader {
    /// Magic number to identify valid memory blocks
    pub magic: u32,
    /// Size of the allocated memory block
    pub size: usize,
    /// Debug flags associated with the memory block
    pub flags: DebugFlags,
    /// ID of the thread that allocated the memory
    pub thread_id: u64,
    /// Timestamp when the memory was allocated
    pub timestamp: u64,
    /// Stack backtrace at the time of allocation
    pub backtrace: [usize; 8],
    /// Guard pattern before the allocated memory
    pub guard_before: [u8; 16],
    /// Guard pattern after the allocated memory
    pub guard_after: [u8; 16],
}

impl DebugHeader {
    /// Magic number constant for valid memory blocks
    pub const MAGIC: u32 = 0xBAADF00D;
    /// Guard pattern constant for memory blocks
    pub const GUARD_PATTERN: [u8; 16] = [0xDE, 0xAD, 0xBE, 0xEF, 0xDE, 0xAD, 0xBE, 0xEF,
                                        0xCA, 0xFE, 0xBA, 0xBE, 0xCA, 0xFE, 0xBA, 0xBE];
    
    /// Creates a new `DebugHeader` instance.
    ///
    /// # Arguments
    ///
    /// * `size` - Size of the allocated memory block.
    /// * `flags` - Debug flags associated with the memory block.
    ///
    /// # Returns
    ///
    /// A new `DebugHeader` instance.
    pub fn new(size: usize, flags: DebugFlags) -> Self {
        let timestamp = unsafe { crate::sys::syscall::sys_time() };
        let thread_id = unsafe { crate::sys::syscall::sys_gettid() as u64 };
        
        Self {
            magic: Self::MAGIC,
            size,
            flags,
            thread_id,
            timestamp,
            backtrace: Self::capture_backtrace(),
            guard_before: Self::GUARD_PATTERN,
            guard_after: Self::GUARD_PATTERN,
        }
    }
    
    /// Captures the stack backtrace.
    ///
    /// # Returns
    ///
    /// An array of 8 `usize` values representing the stack backtrace.
    fn capture_backtrace() -> [usize; 8] {
        let mut backtrace = [0; 8];
        let mut frame_ptr: *const usize;
        
        unsafe {
            asm!("mov {}, rbp", out(reg) frame_ptr);
            
            for i in 0..8 {
                if frame_ptr.is_null() {
                    break;
                }
                backtrace[i] = *frame_ptr.add(1);
                frame_ptr = *frame_ptr as *const usize;
            }
        }
        
        backtrace
    }
    
    /// Checks if the `DebugHeader` is valid.
    ///
    /// # Returns
    ///
    /// `true` if the magic number matches, `false` otherwise.
    pub fn is_valid(&self) -> bool {
        self.magic == Self::MAGIC
    }
    
    /// Checks if the guard patterns are intact.
    ///
    /// # Returns
    ///
    /// `true` if both guard patterns match the constant pattern, `false` otherwise.
    pub fn check_guards(&self) -> bool {
        self.guard_before == Self::GUARD_PATTERN &&
        self.guard_after == Self::GUARD_PATTERN
    }
    
    /// Gets the pointer to the allocated memory data.
    ///
    /// # Returns
    ///
    /// A pointer to the allocated memory data.
    pub fn data_ptr(&self) -> *mut u8 {
        unsafe {
            (self as *const _ as *mut u8).add(core::mem::size_of::<DebugHeader>())
        }
    }
    
    /// Gets the `DebugHeader` pointer from the data pointer.
    ///
    /// # Arguments
    ///
    /// * `ptr` - Pointer to the allocated memory data.
    ///
    /// # Returns
    ///
    /// A pointer to the `DebugHeader`.
    pub fn from_data_ptr(ptr: *mut u8) -> *mut DebugHeader {
        unsafe {
            ptr.sub(core::mem::size_of::<DebugHeader>()) as *mut DebugHeader
        }
    }
}

/// Memory allocation tracking information
#[derive(Debug, Clone)]
pub struct AllocationInfo {
    /// Pointer to the allocated memory
    pub ptr: usize,
    /// Size of the allocated memory block
    pub size: usize,
    /// ID of the thread that allocated the memory
    pub thread_id: u64,
    /// Timestamp when the memory was allocated
    pub timestamp: u64,
    /// Stack backtrace at the time of allocation
    pub backtrace: [usize; 8],
}

/// Memory debugger
pub struct MemoryDebugger {
    /// Debug flags for the memory debugger
    pub flags: DebugFlags,
    /// List of tracked memory allocations
    pub allocations: Vec<AllocationInfo>,
    /// Total size of allocated memory
    pub total_allocated: usize,
    /// Total size of freed memory
    pub total_freed: usize,
    /// Peak memory usage
    pub peak_usage: usize,
    /// Lock for thread-safe operations
    pub lock: AtomicU32,
}

impl MemoryDebugger {
    /// Creates a new `MemoryDebugger` instance.
    ///
    /// # Arguments
    ///
    /// * `flags` - Debug flags for the memory debugger.
    ///
    /// # Returns
    ///
    /// A new `MemoryDebugger` instance.
    pub fn new(flags: DebugFlags) -> Self {
        Self {
            flags,
            allocations: Vec::new(),
            total_allocated: 0,
            total_freed: 0,
            peak_usage: 0,
            lock: AtomicU32::new(0),
        }
    }
    
    /// Performs a debug memory allocation.
    ///
    /// # Arguments
    ///
    /// * `size` - Size of the memory block to allocate.
    ///
    /// # Returns
    ///
    /// A pointer to the allocated memory, or `null_mut()` if allocation fails.
    pub fn debug_malloc(&mut self, size: usize) -> *mut u8 {
        self.lock_debugger();
        
        let total_size = size + core::mem::size_of::<DebugHeader>() + 32; // Add front and back guards
        let raw_ptr = unsafe {
            crate::sys::syscall::sys_mmap(
                core::ptr::null_mut(),
                total_size,
                0x1 | 0x2,
                0x1 | 0x20,
                -1,
                0,
            )
        };
        
        if raw_ptr == (-1isize as *mut u8) {
            self.unlock_debugger();
            return core::ptr::null_mut();
        }
        
        let debug_ptr = raw_ptr as *mut DebugHeader;
        let data_ptr = unsafe { raw_ptr.add(core::mem::size_of::<DebugHeader>()) };
        
        unsafe {
            *debug_ptr = DebugHeader::new(size, self.flags);
            
            // Fill pattern
            if self.flags.contains(DebugFlags::EnablePatternFilling) {
                core::ptr::write_bytes(data_ptr, 0xCD, size);
            }
            
            // Set guard area
            let guard_after = data_ptr.add(size);
            core::ptr::write_bytes(guard_after, 0xAB, 32);
        }
        
        // Record allocation
        let info = AllocationInfo {
            ptr: data_ptr as usize,
            size,
            thread_id: unsafe { crate::sys::syscall::sys_gettid() as u64 },
            timestamp: unsafe { crate::sys::syscall::sys_time() },
            backtrace: DebugHeader::capture_backtrace(),
        };
        
        self.allocations.push(info);
        self.total_allocated += size;
        self.peak_usage = core::cmp::max(self.peak_usage, self.total_allocated - self.total_freed);
        
        self.unlock_debugger();
        data_ptr
    }
    
    /// Performs a debug memory free.
    ///
    /// # Arguments
    ///
    /// * `ptr` - Pointer to the memory block to free.
    pub fn debug_free(&mut self, ptr: *mut u8) {
        if ptr.is_null() {
            return;
        }
        
        self.lock_debugger();
        
        let debug_ptr = DebugHeader::from_data_ptr(ptr);
        
        unsafe {
            if !(*debug_ptr).is_valid() {
                self.report_error("Invalid memory block freed", ptr);
                self.unlock_debugger();
                return;
            }
            
            if !(*debug_ptr).check_guards() {
                self.report_error("Buffer overflow/underflow detected", ptr);
            }
            
            // Check for double free
            if let Some(index) = self.allocations.iter().position(|info| info.ptr == ptr as usize) {
                let info = self.allocations.remove(index);
                self.total_freed += info.size;
                
                // Fill free pattern
                if self.flags.contains(DebugFlags::EnablePatternFilling) {
                    core::ptr::write_bytes(ptr, 0xFE, info.size);
                }
                
                // Unmap memory
                let total_size = info.size + core::mem::size_of::<DebugHeader>() + 32;
                crate::sys::syscall::sys_munmap(
                    (debug_ptr as *mut u8).sub(0) as *mut u8,
                    total_size,
                );
            } else {
                self.report_error("Double free detected", ptr);
            }
        }
        
        self.unlock_debugger();
    }
    
    /// Performs a debug memory reallocation.
    ///
    /// # Arguments
    ///
    /// * `ptr` - Pointer to the memory block to reallocate.
    /// * `new_size` - New size of the memory block.
    ///
    /// # Returns
    ///
    /// A pointer to the reallocated memory, or `null_mut()` if reallocation fails.
    pub fn debug_realloc(&mut self, ptr: *mut u8, new_size: usize) -> *mut u8 {
        if ptr.is_null() {
            return self.debug_malloc(new_size);
        }
        
        if new_size == 0 {
            self.debug_free(ptr);
            return core::ptr::null_mut();
        }
        
        self.lock_debugger();
        
        let debug_ptr = DebugHeader::from_data_ptr(ptr);
        let old_size = unsafe { (*debug_ptr).size };
        
        let new_ptr = self.debug_malloc(new_size);
        if !new_ptr.is_null() {
            unsafe {
                core::ptr::copy_nonoverlapping(ptr, new_ptr, core::cmp::min(old_size, new_size));
            }
            self.debug_free(ptr);
        }
        
        self.unlock_debugger();
        new_ptr
    }
    
    /// Checks for memory leaks.
    ///
    /// # Returns
    ///
    /// A vector of `AllocationInfo` representing leaked memory blocks.
    pub fn check_leaks(&self) -> Vec<AllocationInfo> {
        self.allocations.clone()
    }
    
    /// Gets the memory debug statistics.
    ///
    /// # Returns
    ///
    /// A `DebugStats` instance containing the memory statistics.
    pub fn get_stats(&self) -> DebugStats {
        DebugStats {
            total_allocated: self.total_allocated,
            total_freed: self.total_freed,
            current_usage: self.total_allocated - self.total_freed,
            peak_usage: self.peak_usage,
            active_allocations: self.allocations.len(),
        }
    }
    
    /// Reports a memory debug error.
    ///
    /// # Arguments
    ///
    /// * `message` - Error message to report.
    /// * `ptr` - Pointer associated with the error.
    fn report_error(&self, message: &str, ptr: *mut u8) {
        // Record error information
        let error_info = format!(
            "Memory Debug Error: {} at {:p}",
            message, ptr
        );
        
        // Should write to system log here
        unsafe {
            crate::sys::syscall::sys_write(2, error_info.as_ptr(), error_info.len());
        }
    }
    
    /// Locks the memory debugger to ensure thread-safe operations.
    fn lock_debugger(&self) {
        while self.lock.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed).is_err() {
            // Spin wait
        }
    }
    
    /// Unlocks the memory debugger to allow other threads to access it.
    fn unlock_debugger(&self) {
        self.lock.store(0, Ordering::Release);
    }
}

/// Debug statistics
#[derive(Debug, Clone, Copy)]
pub struct DebugStats {
    /// Total size of allocated memory
    pub total_allocated: usize,
    /// Total size of freed memory
    pub total_freed: usize,
    /// Current memory usage
    pub current_usage: usize,
    /// Peak memory usage
    pub peak_usage: usize,
    /// Number of active memory allocations
    pub active_allocations: usize,
}

/// Memory validator
pub struct MemoryValidator {
    /// Memory debugger instance
    debugger: MemoryDebugger,
}

impl MemoryValidator {
    /// Creates a new `MemoryValidator` instance.
    ///
    /// # Returns
    ///
    /// A new `MemoryValidator` instance.
    pub fn new() -> Self {
        Self {
            debugger: MemoryDebugger::new(DebugFlags::All),
        }
    }
    
    /// Validates memory for leaks.
    ///
    /// # Returns
    ///
    /// `true` if no memory leaks are detected, `false` otherwise.
    pub fn validate_memory(&self) -> bool {
        let leaks = self.debugger.check_leaks();
        
        if !leaks.is_empty() {
            for leak in leaks {
                let message = format!(
                    "Memory leak detected: {} bytes at 0x{:x}",
                    leak.size, leak.ptr
                );
                unsafe {
                    crate::sys::syscall::sys_write(2, message.as_ptr(), message.len());
                }
            }
            return false;
        }
        
        true
    }
    
    /// Gets the memory usage report.
    ///
    /// # Returns
    ///
    /// A string containing the memory usage report.
    pub fn get_memory_report(&self) -> String {
        let stats = self.debugger.get_stats();
        format!(
            "Memory Report:
Total Allocated: {} bytes
Total Freed: {} bytes
Current Usage: {} bytes
Peak Usage: {} bytes
Active Allocations: {}",
            stats.total_allocated,
            stats.total_freed,
            stats.current_usage,
            stats.peak_usage,
            stats.active_allocations
        )
    }
}

// Global debugger
static mut MEMORY_DEBUGGER: Option<MemoryDebugger> = None;

/// Initializes the global memory debugger.
///
/// # Arguments
///
/// * `flags` - Debug flags for the memory debugger.
pub fn init_memory_debugger(flags: DebugFlags) {
    unsafe {
        core::ptr::write(&mut MEMORY_DEBUGGER, Some(MemoryDebugger::new(flags)));
    }
}

/// Performs a debug memory allocation using the global memory debugger.
///
/// # Arguments
///
/// * `size` - Size of the memory block to allocate.
///
/// # Returns
///
/// A pointer to the allocated memory, or calls system malloc if debugger is not initialized.
pub fn debug_malloc(size: usize) -> *mut u8 {
    unsafe {
        let debugger_ptr = &mut MEMORY_DEBUGGER;
        if let Some(ref mut debugger) = *debugger_ptr {
            debugger.debug_malloc(size)
        } else {
            super::heap::system_malloc(size)
        }
    }
}

/// Performs a debug memory free using the global memory debugger.
///
/// # Arguments
///
/// * `ptr` - Pointer to the memory block to free.
pub fn debug_free(ptr: *mut u8) {
    unsafe {
        let debugger_ptr = &mut MEMORY_DEBUGGER;
        if let Some(ref mut debugger) = *debugger_ptr {
            debugger.debug_free(ptr)
        } else {
            super::heap::system_free(ptr)
        }
    }
}

/// Performs a debug memory reallocation using the global memory debugger.
///
/// # Arguments
///
/// * `ptr` - Pointer to the memory block to reallocate.
/// * `new_size` - New size of the memory block.
///
/// # Returns
///
/// A pointer to the reallocated memory, or calls system realloc if debugger is not initialized.
pub fn debug_realloc(ptr: *mut u8, new_size: usize) -> *mut u8 {
    unsafe {
        let debugger_ptr = &mut MEMORY_DEBUGGER;
        if let Some(ref mut debugger) = *debugger_ptr {
            debugger.debug_realloc(ptr, new_size)
        } else {
            super::heap::system_realloc(ptr, new_size)
        }
    }
}
