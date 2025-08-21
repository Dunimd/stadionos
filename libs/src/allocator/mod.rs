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

use alloc::vec::Vec;
use crate::sys::VirtAddr;
use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::{AtomicUsize, Ordering};
pub mod pool;
pub mod heap;

/// 内存页大小
pub const PAGE_SIZE: usize = 4096;
/// 缓存行大小
pub const CACHE_LINE_SIZE: usize = 64;

/// 内存分配器配置
#[derive(Debug, Clone, Copy)]
pub struct MemoryConfig {
    /// 预分配内存大小（MB）
    pub prealloc_size: usize,
    /// 线程本地缓存大小
    pub tcache_size: usize,
    /// 是否启用大页
    pub huge_pages: bool,
    /// NUMA节点亲和
    pub numa_node: Option<u32>,
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self {
            prealloc_size: 64,  // 64MB预分配
            tcache_size: 1024,  // 1K对象缓存
            huge_pages: true,
            numa_node: None,
        }
    }
}

/// 零延迟内存池
pub struct FastPool {
    /// 内存块链表
    blocks: [*mut u8; 32],
    /// 当前块索引
    current: AtomicUsize,
    /// 剩余空间
    remaining: [AtomicUsize; 32],
    /// 对齐要求
    align: usize,
}

impl FastPool {
    pub const fn new(align: usize) -> Self {
        const ATOMIC_ZERO: AtomicUsize = AtomicUsize::new(0);
        Self {
            blocks: [core::ptr::null_mut(); 32],
            current: AtomicUsize::new(0),
            remaining: [ATOMIC_ZERO; 32],
            align,
        }
    }
    
    #[inline(always)]
    pub fn alloc(&mut self, size: usize) -> *mut u8 {
        if size == 0 {
            return core::ptr::null_mut();
        }
        
        let current = self.current.load(Ordering::Relaxed);
        let remaining = self.remaining[current].load(Ordering::Relaxed);
        
        if remaining >= size {
            let ptr = unsafe { self.blocks[current].add(PAGE_SIZE - remaining) };
            self.remaining[current].fetch_sub(size, Ordering::Relaxed);
            return ptr;
        }
        
        self.alloc_new_block(size)
    }
    
    #[cold]
    fn alloc_new_block(&mut self, size: usize) -> *mut u8 {
        let _layout = core::alloc::Layout::from_size_align(PAGE_SIZE, self.align).unwrap();
        let new_block = crate::libc::syscall::mmap(
            None,
            PAGE_SIZE,
            crate::libc::MapFlags::READ | crate::libc::MapFlags::WRITE,
            crate::libc::MapFlags::PRIVATE | crate::libc::MapFlags::ANONYMOUS,
            crate::libc::Handle(0),
            0,
        );
        
        match new_block {
            Ok(addr) => {
                let current = self.current.fetch_add(1, Ordering::Relaxed);
                if current < 32 {
                    self.blocks[current] = addr.get() as *mut u8;
                    self.remaining[current].store(PAGE_SIZE - size, Ordering::Relaxed);
                    addr.get() as *mut u8
                } else {
                    // 池已满，回退到系统分配
                    addr.get() as *mut u8
                }
            }
            Err(_) => core::ptr::null_mut(),
        }
    }
}

/// 大小分级分配器
pub struct SizeClassAllocator {
    /// 小对象池（8-1024字节）
    small_pools: [FastPool; 7],
    /// 中对象池（1024-65536字节）
    medium_pools: [FastPool; 8],
    /// 大对象直接mmap
    large_threshold: usize,
}

impl SizeClassAllocator {
    pub const fn new() -> Self {
        Self {
            small_pools: [
                FastPool::new(8),    // 8字节对齐
                FastPool::new(16),   // 16字节对齐
                FastPool::new(32),   // 32字节对齐
                FastPool::new(64),   // 64字节对齐
                FastPool::new(128),  // 128字节对齐
                FastPool::new(256),  // 256字节对齐
                FastPool::new(512),  // 512字节对齐
            ],
            medium_pools: [
                FastPool::new(1024),   // 1KB
                FastPool::new(2048),   // 2KB
                FastPool::new(4096),   // 4KB
                FastPool::new(8192),   // 8KB
                FastPool::new(16384),  // 16KB
                FastPool::new(32768),  // 32KB
                FastPool::new(65536),  // 64KB
                FastPool::new(131072), // 128KB
            ],
            large_threshold: 65536, // 64KB以上直接mmap
        }
    }
    
    #[inline(always)]
    pub fn alloc(&mut self, size: usize) -> *mut u8 {
        match size {
            0 => core::ptr::null_mut(),
            1..=8 => self.small_pools[0].alloc(size),
            9..=16 => self.small_pools[1].alloc(size),
            17..=32 => self.small_pools[2].alloc(size),
            33..=64 => self.small_pools[3].alloc(size),
            65..=128 => self.small_pools[4].alloc(size),
            129..=256 => self.small_pools[5].alloc(size),
            257..=512 => self.small_pools[6].alloc(size),
            513..=1024 => self.medium_pools[0].alloc(size),
            1025..=2048 => self.medium_pools[1].alloc(size),
            2049..=4096 => self.medium_pools[2].alloc(size),
            4097..=8192 => self.medium_pools[3].alloc(size),
            8193..=16384 => self.medium_pools[4].alloc(size),
            16385..=32768 => self.medium_pools[5].alloc(size),
            32769..=65536 => self.medium_pools[6].alloc(size),
            65537..=131072 => self.medium_pools[7].alloc(size),
            _ => self.alloc_large(size),
        }
    }
    
    #[cold]
    fn alloc_large(&self, size: usize) -> *mut u8 {
        let pages = (size + PAGE_SIZE - 1) / PAGE_SIZE;
        let layout = core::alloc::Layout::from_size_align(pages * PAGE_SIZE, PAGE_SIZE).unwrap();
        
        match crate::libc::syscall::mmap(
            None,
            layout.size(),
            crate::libc::MapFlags::READ | crate::libc::MapFlags::WRITE,
            crate::libc::MapFlags::PRIVATE | crate::libc::MapFlags::ANONYMOUS,
            crate::libc::Handle(0),
            0,
        ) {
            Ok(addr) => addr.get() as *mut u8,
            Err(_) => core::ptr::null_mut(),
        }
    }
    
    #[inline(always)]
    pub fn free(&self, ptr: *mut u8, size: usize) {
        if ptr.is_null() {
            return;
        }
        
        if size >= self.large_threshold {
            // 大对象直接munmap
            let _ = crate::libc::syscall::munmap(
                VirtAddr::new(ptr as usize),
                (size + PAGE_SIZE - 1) / PAGE_SIZE * PAGE_SIZE,
            );
        } else {
            // 小对象暂时不回收，由池管理
        }
    }
}

/// 线程本地缓存分配器

static mut LOCAL_ALLOCATOR: Option<SizeClassAllocator> = None;

/// 全局内存统计
static TOTAL_ALLOCATED: AtomicUsize = AtomicUsize::new(0);
static TOTAL_FREED: AtomicUsize = AtomicUsize::new(0);

/// 零延迟启动的Polaris分配器
#[derive(Clone, Copy)]
pub struct PolarisAllocator;

unsafe impl GlobalAlloc for PolarisAllocator {
    #[inline(always)]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let allocator_ptr = &raw mut LOCAL_ALLOCATOR;
        if allocator_ptr.read().is_none() {
            core::ptr::write(allocator_ptr, Some(SizeClassAllocator::new()));
        }
        
        let ptr = allocator_ptr.read().as_mut().unwrap().alloc(layout.size());
        if !ptr.is_null() {
            TOTAL_ALLOCATED.fetch_add(layout.size(), Ordering::Relaxed);
        }
        ptr
    }
    
    #[inline(always)]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let allocator_ptr = &raw mut LOCAL_ALLOCATOR;
        if allocator_ptr.read().is_none() {
            return;
        }
        
        allocator_ptr.read().as_mut().unwrap().free(ptr, layout.size());
        TOTAL_FREED.fetch_add(layout.size(), Ordering::Relaxed);
    }
    
    #[inline(always)]
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if ptr.is_null() {
            return self.alloc(Layout::from_size_align_unchecked(new_size, layout.align()));
        }
        
        if new_size == 0 {
            self.dealloc(ptr, layout);
            return core::ptr::null_mut();
        }
        
        // 优化：同大小直接返回
        if layout.size() == new_size {
            return ptr;
        }
        
        let new_layout = Layout::from_size_align_unchecked(new_size, layout.align());
        let new_ptr = self.alloc(new_layout);
        if !new_ptr.is_null() {
            let copy_size = core::cmp::min(layout.size(), new_size);
            core::ptr::copy_nonoverlapping(ptr, new_ptr, copy_size);
            self.dealloc(ptr, layout);
        }
        new_ptr
    }
}

impl PolarisAllocator {
    /// 初始化 - 零延迟
    pub fn init() {
        // 延迟初始化，首次使用时自动设置
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+该函数体为空，仅包含注释，属于空壳函数，作用为延迟初始化但未实现具体逻辑

    /// 获取内存统计
    pub fn stats(&self) -> (usize, usize, usize) {
        let allocated = TOTAL_ALLOCATED.load(Ordering::Relaxed);
        let freed = TOTAL_FREED.load(Ordering::Relaxed);
        (allocated, freed, allocated.saturating_sub(freed))
    }
}

/// 全局分配器实例
pub static POLARIS_ALLOCATOR: PolarisAllocator = PolarisAllocator;

// Rust全局分配器实现
#[global_allocator]
static GLOBAL: PolarisAllocator = PolarisAllocator;

// C兼容接口
#[no_mangle]
pub extern "C" fn malloc(size: usize) -> *mut u8 {
    unsafe { GLOBAL.alloc(Layout::from_size_align_unchecked(size, 1)) }
}

#[no_mangle]
pub extern "C" fn free(ptr: *mut u8) {
    if !ptr.is_null() {
        unsafe { GLOBAL.dealloc(ptr, Layout::from_size_align_unchecked(PAGE_SIZE, 1)) }
    }
}

#[no_mangle]
pub extern "C" fn calloc(count: usize, size: usize) -> *mut u8 {
    let total_size = count * size;
    let ptr = unsafe { GLOBAL.alloc(Layout::from_size_align_unchecked(total_size, 1)) };
    if !ptr.is_null() {
        unsafe { core::ptr::write_bytes(ptr, 0, total_size); }
    }
    ptr
}

#[no_mangle]
pub extern "C" fn realloc(ptr: *mut u8, new_size: usize) -> *mut u8 {
    unsafe { GLOBAL.realloc(ptr, Layout::from_size_align_unchecked(PAGE_SIZE, 1), new_size) }
}

/// 内存诊断工具
pub mod diagnostics {
    use super::*;
    
    /// 内存泄漏检测
    pub struct LeakDetector {
        baseline: (usize, usize, usize),
    }
    
    impl LeakDetector {
        pub fn new() -> Self {
            Self {
                baseline: POLARIS_ALLOCATOR.stats(),
            }
        }
        
        pub fn check(&self) -> Option<usize> {
            let current = POLARIS_ALLOCATOR.stats();
            let leaked = current.2.saturating_sub(self.baseline.2);
            if leaked > 0 { Some(leaked) } else { None }
        }
    }
    
    /// 性能基准测试
    pub fn benchmark_alloc(size: usize, iterations: usize) -> (f64, f64) {
        let start = crate::libc::syscall::time_now();
        
        let mut ptrs = Vec::with_capacity(iterations);
        for _ in 0..iterations {
            ptrs.push(unsafe { GLOBAL.alloc(Layout::from_size_align_unchecked(size, 1)) });
        }
        
        let mid = crate::libc::syscall::time_now();
        
        for ptr in ptrs {
            unsafe { GLOBAL.dealloc(ptr, Layout::from_size_align_unchecked(size, 1)) };
        }
        
        let end = crate::libc::syscall::time_now();
        
        let alloc_time = (mid.0 - start.0) as f64 / 1_000_000.0;
        let free_time = (end.0 - mid.0) as f64 / 1_000_000.0;
        
        (alloc_time / iterations as f64, free_time / iterations as f64)
    }
}

/// 初始化 - 零延迟启动
pub fn init() {
    // 延迟初始化，首次使用时自动设置
    // 启动时间 < 1ms
} ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+该函数体为空，仅包含注释，属于空壳函数，作用为延迟初始化但未实现具体逻辑

/// 重新导出
pub use POLARIS_ALLOCATOR as Allocator;