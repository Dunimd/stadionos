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
use alloc::sync::Arc;
use alloc::alloc::{alloc, dealloc, Layout};
use core::sync::atomic::{AtomicUsize, Ordering};

/// 网络缓冲区，支持零拷贝操作
#[derive(Debug, Clone)]
pub struct NetworkBuffer {
    data: Arc<[u8]>,
    offset: usize,
    length: usize,
}

impl NetworkBuffer {
    pub fn new(data: Vec<u8>) -> Self {
        let length = data.len();
        NetworkBuffer {
            data: data.into(),
            offset: 0,
            length,
        }
    }
    
    pub fn from_slice(data: &[u8]) -> Self {
        NetworkBuffer {
            data: Arc::from(data),
            offset: 0,
            length: data.len(),
        }
    }
    
    pub fn len(&self) -> usize {
        self.length
    }
    
    pub fn is_empty(&self) -> bool {
        self.length == 0
    }
    
    pub fn as_slice(&self) -> &[u8] {
        &self.data[self.offset..self.offset + self.length]
    }
    
    pub fn split_at(&self, mid: usize) -> (NetworkBuffer, NetworkBuffer) {
        assert!(mid <= self.length);
        
        let left = NetworkBuffer {
            data: self.data.clone(),
            offset: self.offset,
            length: mid,
        };
        
        let right = NetworkBuffer {
            data: self.data.clone(),
            offset: self.offset + mid,
            length: self.length - mid,
        };
        
        (left, right)
    }
    
    pub fn slice(&self, range: core::ops::Range<usize>) -> NetworkBuffer {
        assert!(range.start <= range.end);
        assert!(range.end <= self.length);
        
        NetworkBuffer {
            data: self.data.clone(),
            offset: self.offset + range.start,
            length: range.end - range.start,
        }
    }
}

/// 零拷贝缓冲区
pub struct ZeroCopyBuffer {
    buffer: *mut u8,
    capacity: usize,
    len: AtomicUsize,
}

impl ZeroCopyBuffer {
    pub fn new(capacity: usize) -> Self {
        let layout = Layout::array::<u8>(capacity).unwrap();
        let buffer = unsafe { alloc(layout) };
        
        ZeroCopyBuffer {
            buffer,
            capacity,
            len: AtomicUsize::new(0),
        }
    }
    
    pub fn capacity(&self) -> usize {
        self.capacity
    }
    
    pub fn len(&self) -> usize {
        self.len.load(Ordering::Acquire)
    }
    
    pub fn as_slice(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.buffer, self.len()) }
    }
    
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { core::slice::from_raw_parts_mut(self.buffer, self.len()) }
    }
    
    pub fn clear(&self) {
        self.len.store(0, Ordering::Release);
    }
    
    pub fn extend_from_slice(&self, data: &[u8]) -> bool {
        let current_len = self.len.load(Ordering::Acquire);
        let new_len = current_len + data.len();
        
        if new_len <= self.capacity {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    data.as_ptr(),
                    self.buffer.add(current_len),
                    data.len(),
                );
            }
            self.len.store(new_len, Ordering::Release);
            true
        } else {
            false
        }
    }
}

impl Drop for ZeroCopyBuffer {
    fn drop(&mut self) {
        let layout = Layout::array::<u8>(self.capacity).unwrap();
        unsafe { dealloc(self.buffer, layout) };
    }
}

/// 缓冲区池
pub struct BufferPool {
    pool: Vec<ZeroCopyBuffer>,
    max_size: usize,
}

impl BufferPool {
    pub fn new(capacity: usize, buffer_size: usize) -> Self {
        let mut pool = Vec::with_capacity(capacity);
        
        for _ in 0..capacity {
            pool.push(ZeroCopyBuffer::new(buffer_size));
        }
        
        BufferPool {
            pool,
            max_size: capacity,
        }
    }
    
    pub fn acquire(&mut self) -> Option<ZeroCopyBuffer> {
        self.pool.pop()
    }
    
    pub fn release(&mut self, buffer: ZeroCopyBuffer) {
        if self.pool.len() < self.max_size {
            self.pool.push(buffer);
        }
    }
    
    pub fn available(&self) -> usize {
        self.pool.len()
    }
    
    pub fn total(&self) -> usize {
        self.max_size
    }
}

/// 全局缓冲区池
static mut BUFFER_POOL: Option<BufferPool> = None;

/// 初始化缓冲区池
pub fn init_buffer_pool() {
    unsafe {
        BUFFER_POOL = Some(BufferPool::new(1024, 4096));
    }
}

/// 获取缓冲区
pub fn get_buffer() -> Option<ZeroCopyBuffer> {
    unsafe {
        match core::ptr::addr_of_mut!(BUFFER_POOL).as_mut()? {
            Some(ref mut pool) => pool.acquire(),
            None => None,
        }
    }
}

/// 归还缓冲区
pub fn return_buffer(buffer: ZeroCopyBuffer) {
    unsafe {
        if let Some(Some(ref mut pool)) = core::ptr::addr_of_mut!(BUFFER_POOL).as_mut() {
            pool.release(buffer);
        }
    }
}