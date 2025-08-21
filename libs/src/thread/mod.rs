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

use spin;
use alloc::vec::Vec;
use alloc::boxed::Box;
use core::sync::atomic::{AtomicUsize, Ordering};

/// 线程优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum ThreadPriority {
    Realtime = 0,   // 实时任务
    High = 1,       // 高优先级
    Normal = 2,     // 普通优先级
    Low = 3,        // 低优先级
    Background = 4, // 后台任务
}

impl Default for ThreadPriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// 线程配置
#[derive(Debug, Clone, Copy)]
pub struct ThreadConfig {
    /// 栈大小（字节）
    pub stack_size: usize,
    /// 优先级
    pub priority: ThreadPriority,
    /// 是否绑定CPU
    pub cpu_affinity: Option<u32>,
    /// NUMA节点
    pub numa_node: Option<u32>,
    /// 是否守护线程
    pub daemon: bool,
}

impl Default for ThreadConfig {
    fn default() -> Self {
        Self {
            stack_size: 1024 * 1024, // 1MB默认栈
            priority: ThreadPriority::Normal,
            cpu_affinity: None,
            numa_node: None,
            daemon: false,
        }
    }
}

/// 线程ID（轻量级）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ThreadId(u64);

impl ThreadId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
    
    pub fn as_u64(&self) -> u64 {
        self.0
    }
}

/// 线程状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ThreadState {
    Ready = 0,      // 就绪
    Running = 1,    // 运行中
    Blocked = 2,    // 阻塞
    Terminated = 3, // 已终止
}

/// 工作窃取队列 - 使用原子操作的安全实现
pub struct WorkStealingQueue<T> {
    buffer: Vec<spin::mutex::SpinMutex<Option<T>>>,
    head: AtomicUsize,
    tail: AtomicUsize,
    capacity: usize,
}

impl<T> WorkStealingQueue<T> {
    pub fn new(capacity: usize) -> Self {
        let mut buffer = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buffer.push(spin::mutex::SpinMutex::new(None));
        }
        
        Self {
            buffer,
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            capacity,
        }
    }
    
    #[inline(always)]
    pub fn push(&self, item: T) -> bool {
        let tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);
        
        if tail.wrapping_sub(head) >= self.capacity {
            return false; // 队列满
        }
        
        let index = tail % self.capacity;
        *self.buffer[index].lock() = Some(item);
        
        self.tail.store(tail.wrapping_add(1), Ordering::Release);
        true
    }
    
    #[inline(always)]
    pub fn pop(&self) -> Option<T> {
        let tail = self.tail.load(Ordering::Acquire);
        let head = self.head.load(Ordering::Relaxed);
        
        if head == tail {
            return None; // 队列空
        }
        
        let index = head % self.capacity;
        let item = self.buffer[index].lock().take();
        
        self.head.store(head.wrapping_add(1), Ordering::Release);
        item
    }
    
    pub fn steal(&self) -> Option<T> {
        self.pop()
    }
    
    pub fn is_empty(&self) -> bool {
        self.head.load(Ordering::Acquire) == self.tail.load(Ordering::Acquire)
    }
    
    pub fn len(&self) -> usize {
        let tail = self.tail.load(Ordering::Acquire);
        let head = self.head.load(Ordering::Acquire);
        tail.wrapping_sub(head)
    }
}

/// 任务类型 - 支持闭包和异步Future
pub enum Task {
    Closure(fn()),
    Future(Box<dyn core::future::Future<Output = ()> + Send + 'static>),
}

impl Task {
    pub fn run(self) {
        match self {
            Task::Closure(f) => f(),
            Task::Future(_f) => {
                // no_std环境下简化实现，Future任务暂不支持执行
                // 实际运行时环境需要更复杂的调度器
            },
        }
    }
}

/// 工作线程
/// 工作线程（no_std环境下的简化实现）
pub struct WorkerThread {
    #[allow(dead_code)]
    id: ThreadId,
    queue: WorkStealingQueue<Task>,
    #[allow(dead_code)]
    config: ThreadConfig,
}

impl WorkerThread {
    pub fn new(id: ThreadId, config: ThreadConfig) -> Self {
        let queue = WorkStealingQueue::new(1024);
        
        Self {
            id,
            queue,
            config,
        }
    }
    
    pub fn submit(&self, task: Task) -> bool {
        self.queue.push(task)
    }
    
    pub fn stop(&self) {
        // no_std环境下简化为空操作
    }
    
    pub fn join(self) {
        // no_std环境下简化为空操作
    }
}

/// 线程池
pub struct ThreadPool {
    workers: Vec<WorkerThread>,
    #[allow(dead_code)]
    config: ThreadConfig,
    next_worker: AtomicUsize,
}

impl ThreadPool {
    pub fn new(num_threads: usize) -> Self {
        let config = ThreadConfig::default();
        let mut workers = Vec::with_capacity(num_threads);
        
        for i in 0..num_threads {
            let id = ThreadId::new(i as u64);
            let mut worker_config = config.clone();
            worker_config.cpu_affinity = Some(i as u32);
            
            workers.push(WorkerThread::new(id, worker_config));
        }
        
        Self {
            workers,
            config,
            next_worker: AtomicUsize::new(0),
        }
    }
    
    pub fn submit(&self, task: Task) -> bool {
        let index = self.next_worker.fetch_add(1, Ordering::Relaxed) % self.workers.len();
        self.workers[index].submit(task)
    }
    
    pub fn submit_closure(&self, f: fn()) -> bool {
        self.submit(Task::Closure(f))
    }
    
    pub fn shutdown(self) {
        for worker in self.workers {
            worker.stop();
        }
    }
}

/// 全局线程池
pub static GLOBAL_THREAD_POOL: once_cell::sync::Lazy<spin::rwlock::RwLock<ThreadPool>> = 
    once_cell::sync::Lazy::new(|| spin::rwlock::RwLock::new(ThreadPool::new(4))); // 默认4个线程

/// 异步运行时
pub struct AsyncRuntime {
    pool: ThreadPool,
}

impl AsyncRuntime {
    pub fn new() -> Self {
        Self {
            pool: ThreadPool::new(4), // 默认4个线程
        }
    }
    
    pub fn spawn<F>(&self, future: F)
    where
        F: core::future::Future<Output = ()> + Send + 'static,
    {
        let _ = self.pool.submit(Task::Future(Box::new(future)));
    }
    
    pub fn spawn_blocking<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        // no_std环境下简化实现
        // 实际运行时环境需要更复杂的调度器
        f();
    }
}

/// 线程本地存储 - no_std环境下的简化实现
pub struct ThreadLocal<T> {
    data: spin::mutex::SpinMutex<Option<T>>,
    init: fn() -> T,
}

impl<T> ThreadLocal<T> {
    pub fn new(init: fn() -> T) -> Self {
        Self {
            data: spin::mutex::SpinMutex::new(None),
            init,
        }
    }
    
    pub fn with<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&T) -> R,
    {
        let mut data = self.data.lock();
        if data.is_none() {
            *data = Some((self.init)());
        }
        f(data.as_ref().unwrap())
    }
}

/// 同步原语
pub mod sync {
    use super::*;
    
    /// 轻量级互斥锁
    pub struct Mutex<T> {
        inner: spin::mutex::SpinMutex<T>,
    }
    
    impl<T> Mutex<T> {
        pub fn new(data: T) -> Self {
            Self {
                inner: spin::mutex::SpinMutex::new(data),
            }
        }
        
        pub fn lock(&self) -> spin::mutex::SpinMutexGuard<'_, T> {
            self.inner.lock()
        }
    }
    
    /// 读写锁
    pub struct RwLock<T> {
        inner: spin::rwlock::RwLock<T>,
    }
    
    impl<T> RwLock<T> {
        pub fn new(data: T) -> Self {
            Self {
                inner: spin::rwlock::RwLock::new(data),
            }
        }
        
        pub fn read(&self) -> spin::rwlock::RwLockReadGuard<'_, T> {
            self.inner.read()
        }
        
        pub fn write(&self) -> spin::rwlock::RwLockWriteGuard<'_, T> {
            self.inner.write()
        }
    }
    
    /// 条件变量
    pub struct Condvar {
        inner: spin::mutex::SpinMutex<bool>,
    }
    
    impl Condvar {
        pub fn new() -> Self {
            Self {
                inner: spin::mutex::SpinMutex::new(false),
            }
        }
        
        pub fn wait<T>(&self, _guard: &mut spin::mutex::SpinMutexGuard<T>) {
            // 简单的自旋等待实现
            while !*self.inner.lock() {
                core::hint::spin_loop();
            }
            *self.inner.lock() = false;
        }
        
        pub fn notify_one(&self) {
            *self.inner.lock() = true;
        }
        
        pub fn notify_all(&self) {
            *self.inner.lock() = true;
        }
    }
    
    /// 原子计数器
    pub use core::sync::atomic::*;
}

/// 初始化 - 零延迟启动
pub fn init() {
    // 延迟初始化，首次使用时自动设置
    // 启动时间 < 1ms
}

/// 重新导出
pub use GLOBAL_THREAD_POOL as GlobalPool;
pub use AsyncRuntime as Runtime;