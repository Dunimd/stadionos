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
use super::heap::{BlockHeader, BlockState};
use core::sync::atomic::{AtomicU32, Ordering};

/// 内存池配置
#[derive(Debug, Clone, Copy)]
pub struct PoolConfig {
    pub block_size: usize,
    pub pool_size: usize,
    pub max_pools: usize,
    pub alignment: usize,
}

impl PoolConfig {
    pub fn new(block_size: usize, pool_size: usize) -> Self {
        Self {
            block_size,
            pool_size,
            max_pools: 32,
            alignment: 16,
        }
    }
}

/// 内存池块
#[repr(C)]
pub struct PoolBlock {
    pub next: *mut PoolBlock,
    pub data: [u8; 0],
}

/// 内存池
pub struct MemoryPool {
    pub config: PoolConfig,
    pub free_list: *mut PoolBlock,
    pub pools: Vec<PoolChunk>,
    pub lock: AtomicU32,
}

pub struct PoolChunk {
    pub base: *mut u8,
    pub size: usize,
    pub used: usize,
    pub blocks: Vec<*mut PoolBlock>,
}

impl MemoryPool {
    pub fn new(config: PoolConfig) -> Option<Self> {
        let mut pool = Self {
            config,
            free_list: core::ptr::null_mut(),
            pools: Vec::new(),
            lock: AtomicU32::new(0),
        };
        
        pool.allocate_chunk()?
            .then(|| pool)
    }
    
    fn allocate_chunk(&mut self) -> Option<bool> {
        use crate::sys::syscall as sys;
        
        let chunk_size = self.config.pool_size * (self.config.block_size + core::mem::size_of::<PoolBlock>());
        let base = unsafe {
            sys::sys_mmap(
                core::ptr::null_mut(),
                chunk_size,
                0x1 | 0x2,
                0x1 | 0x20,
                -1,
                0,
            )
        };
        
        if base == (-1isize as *mut u8) {
            return None;
        }
        
        let mut chunk = PoolChunk {
            base: base as *mut u8,
            size: chunk_size,
            used: 0,
            blocks: Vec::new(),
        };
        
        // 初始化所有块
        unsafe {
            let mut current = base as *mut u8;
            for _ in 0..self.config.pool_size {
                let block = current as *mut PoolBlock;
                (*block).next = self.free_list;
                self.free_list = block;
                
                chunk.blocks.push(block);
                current = current.add(self.config.block_size + core::mem::size_of::<PoolBlock>());
            }
        }
        
        self.pools.push(chunk);
        Some(true)
    }
    
    pub fn allocate(&mut self) -> *mut u8 {
        self.lock_pool();
        
        if self.free_list.is_null() {
            if !self.allocate_chunk().unwrap_or(false) {
                self.unlock_pool();
                return core::ptr::null_mut();
            }
        }
        
        let block = self.free_list;
        unsafe {
            self.free_list = (*block).next;
            if let Some(chunk) = self.pools.iter_mut().find(|c| {
                block >= c.base as *mut PoolBlock &&
                (block as *const u8) < c.base.add(c.size)
            }) {
                chunk.used += 1;
            }
        }
        
        self.unlock_pool();
        unsafe { block.add(1) as *mut u8 }
    }
    
    pub fn deallocate(&mut self, ptr: *mut u8) {
        if ptr.is_null() {
            return;
        }
        
        self.lock_pool();
        
        let block = (ptr as *mut u8).sub(core::mem::size_of::<PoolBlock>()) as *mut PoolBlock;
        unsafe {
            (*block).next = self.free_list;
            self.free_list = block;
            
            if let Some(chunk) = self.pools.iter_mut().find(|c| {
                block >= c.base as *mut PoolBlock &&
                (block as *const u8) < c.base.add(c.size)
            }) {
                chunk.used -= 1;
            }
        }
        
        self.unlock_pool();
    }
    
    pub fn get_stats(&self) -> PoolStats {
        let total_blocks = self.config.pool_size * self.pools.len();
        let used_blocks: usize = self.pools.iter().map(|c| c.used).sum();
        
        PoolStats {
            total_blocks,
            used_blocks,
            free_blocks: total_blocks - used_blocks,
            chunk_count: self.pools.len(),
        }
    }
    
    fn lock_pool(&self) {
        while self.lock.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed).is_err() {
            // 自旋等待
        }
    }
    
    fn unlock_pool(&self) {
        self.lock.store(0, Ordering::Release);
    }
}

/// 内存池统计信息
#[derive(Debug, Clone, Copy)]
pub struct PoolStats {
    pub total_blocks: usize,
    pub used_blocks: usize,
    pub free_blocks: usize,
    pub chunk_count: usize,
}

/// 固定大小的对象池
pub struct ObjectPool<T> {
    pool: MemoryPool,
    _phantom: core::marker::PhantomData<T>,
}

impl<T> ObjectPool<T> {
    pub fn new(capacity: usize) -> Option<Self> {
        let config = PoolConfig::new(core::mem::size_of::<T>(), capacity);
        let pool = MemoryPool::new(config)?;
        
        Some(Self {
            pool,
            _phantom: core::marker::PhantomData,
        })
    }
    
    pub fn allocate(&mut self) -> *mut T {
        self.pool.allocate() as *mut T
    }
    
    pub fn deallocate(&mut self, ptr: *mut T) {
        self.pool.deallocate(ptr as *mut u8);
    }
}

/// 全局内存池管理器
pub struct PoolManager {
    pub small_pools: [Option<MemoryPool>; 8],
    pub medium_pools: [Option<MemoryPool>; 4],
    pub large_pools: [Option<MemoryPool>; 2],
}

impl PoolManager {
    pub fn new() -> Self {
        let small_configs = [
            PoolConfig::new(8, 1024),
            PoolConfig::new(16, 1024),
            PoolConfig::new(32, 512),
            PoolConfig::new(64, 512),
            PoolConfig::new(128, 256),
            PoolConfig::new(256, 256),
            PoolConfig::new(512, 128),
            PoolConfig::new(1024, 128),
        ];
        
        let medium_configs = [
            PoolConfig::new(2048, 64),
            PoolConfig::new(4096, 64),
            PoolConfig::new(8192, 32),
            PoolConfig::new(16384, 32),
        ];
        
        let large_configs = [
            PoolConfig::new(32768, 16),
            PoolConfig::new(65536, 8),
        ];
        
        let mut small_pools = [None; 8];
        let mut medium_pools = [None; 4];
        let mut large_pools = [None; 2];
        
        for (i, config) in small_configs.iter().enumerate() {
            small_pools[i] = MemoryPool::new(*config);
        }
        
        for (i, config) in medium_configs.iter().enumerate() {
            medium_pools[i] = MemoryPool::new(*config);
        }
        
        for (i, config) in large_configs.iter().enumerate() {
            large_pools[i] = MemoryPool::new(*config);
        }
        
        Self {
            small_pools,
            medium_pools,
            large_pools,
        }
    }
    
    pub fn allocate(&mut self, size: usize) -> *mut u8 {
        if size <= 1024 {
            for pool in self.small_pools.iter_mut().flatten() {
                if size <= pool.config.block_size {
                    return pool.allocate();
                }
            }
        } else if size <= 16384 {
            for pool in self.medium_pools.iter_mut().flatten() {
                if size <= pool.config.block_size {
                    return pool.allocate();
                }
            }
        } else if size <= 65536 {
            for pool in self.large_pools.iter_mut().flatten() {
                if size <= pool.config.block_size {
                    return pool.allocate();
                }
            }
        }
        
        // 回退到系统堆
        use super::heap;
        unsafe {
            if let Some(ref mut heap) = heap::SYSTEM_HEAP {
                heap.malloc(size)
            } else {
                core::ptr::null_mut()
            }
        }
    }
    
    pub fn deallocate(&mut self, ptr: *mut u8, size: usize) {
        // 根据大小确定使用哪个池
        if size <= 1024 {
            for pool in self.small_pools.iter_mut().flatten() {
                if size <= pool.config.block_size {
                    pool.deallocate(ptr);
                    return;
                }
            }
        } else if size <= 16384 {
            for pool in self.medium_pools.iter_mut().flatten() {
                if size <= pool.config.block_size {
                    pool.deallocate(ptr);
                    return;
                }
            }
        } else if size <= 65536 {
            for pool in self.large_pools.iter_mut().flatten() {
                if size <= pool.config.block_size {
                    pool.deallocate(ptr);
                    return;
                }
            }
        }
        
        // 回退到系统堆
        use super::heap;
        unsafe {
            if let Some(ref mut heap) = heap::SYSTEM_HEAP {
                heap.free(ptr);
            }
        }
    }
}

// 全局池管理器
static mut POOL_MANAGER: Option<PoolManager> = None;

pub fn init_pool_manager() {
    unsafe {
        core::ptr::write(&mut POOL_MANAGER, Some(PoolManager::new()));
    }
}

pub fn pooled_malloc(size: usize) -> *mut u8 {
    unsafe {
        if let Some(ref mut manager) = POOL_MANAGER {
            manager.allocate(size)
        } else {
            use super::heap;
            if let Some(ref mut heap) = heap::SYSTEM_HEAP {
                heap.malloc(size)
            } else {
                core::ptr::null_mut()
            }
        }
    }
}

pub fn pooled_free(ptr: *mut u8, size: usize) {
    unsafe {
        if let Some(ref mut manager) = POOL_MANAGER {
            manager.deallocate(ptr, size);
        } else {
            use super::heap;
            if let Some(ref mut heap) = heap::SYSTEM_HEAP {
                heap.free(ptr);
            }
        }
    }
}

    pub fn allocate(&mut self, layout: Layout) -> Result<NonNull<u8>, AllocError> {
        let size = layout.size();
        let align = layout.align();
        
        // 检查是否有合适的块
        for (i, block) in self.blocks.iter_mut().enumerate() {
            if block.size >= size && block.align >= align {
                let ptr = block.allocate(size, align)?;
                return Ok(ptr);
            }
        }
        
        // 如果没有合适的块，创建新块
        let mut new_block = MemoryBlock::new(size.max(self.block_size), align)?;
        let ptr = new_block.allocate(size, align)?;
        self.blocks.push(new_block);
        
        Ok(ptr)
    }

    /// 释放内存
    pub unsafe fn deallocate(&mut self, ptr: NonNull<u8>, layout: Layout) {
        for block in &mut self.blocks {
            if block.contains(ptr.as_ptr()) {
                block.deallocate(ptr.as_ptr(), layout.size(), layout.align());
                return;
            }
        }
    }