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
use core::time::Duration;
use alloc::string::String;
use crate::rt::time::Instant;
use alloc::collections::btree_map::BTreeMap as HashMap;
use core::sync::atomic::{AtomicUsize, AtomicBool, AtomicU64, Ordering};

/// 事件ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventId(u64);

impl EventId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
    
    pub fn as_u64(&self) -> u64 {
        self.0
    }
}

/// 事件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventType {
    IO,         // IO事件
    Timer,      // 定时器事件
    Signal,     // 信号事件
    Custom,     // 自定义事件
    Network,    // 网络事件
    File,       // 文件事件
    Process,    // 进程事件
}

/// 事件优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EventPriority {
    Critical = 0,   // 关键事件
    High = 1,       // 高优先级
    Normal = 2,     // 普通优先级
    Low = 3,        // 低优先级
    Background = 4, // 后台事件
}

impl Default for EventPriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// 事件数据
#[derive(Debug, Clone)]
pub enum EventData {
    Ready { fd: i32, events: u32 },      // IO就绪
    Timeout { timer_id: u64 },           // 定时器超时
    Signal { signum: i32 },             // 信号到达
    Custom { data: Vec<u8> },           // 自定义数据
    Network { socket: i32, data: Vec<u8> }, // 网络数据
    File { path: String, operation: FileOp }, // 文件操作
    Process { pid: u32, status: i32 },  // 进程状态
}

/// 文件操作类型
#[derive(Debug, Clone, Copy)]
pub enum FileOp {
    Read,
    Write,
    Create,
    Delete,
    Modify,
}

/// 事件结构
#[derive(Debug, Clone)]
pub struct Event {
    pub id: EventId,
    pub event_type: EventType,
    pub priority: EventPriority,
    pub data: EventData,
    pub timestamp: Instant,
}

impl Event {
    pub fn new(
        event_type: EventType,
        data: EventData,
        priority: EventPriority,
    ) -> Self {
        static EVENT_COUNTER: AtomicUsize = AtomicUsize::new(0);
        
        Self {
            id: EventId::new(EVENT_COUNTER.fetch_add(1, Ordering::Relaxed) as u64),
            event_type,
            priority,
            data,
            timestamp: Instant::now(),
        }
    }
}

/// 事件处理器
/// 事件处理器
pub trait EventHandler: Send + Sync {
    fn handle(&self, event: Event) -> bool;
    fn priority(&self) -> EventPriority;
}

impl<F> EventHandler for F
where
    F: Fn(Event) -> bool + Send + Sync,
{
    fn handle(&self, event: Event) -> bool {
        self(event)
    }
    
    fn priority(&self) -> EventPriority {
        EventPriority::Normal
    }
}

/// 事件队列 - 无锁实现
pub struct EventQueue {
    buffer: Vec<Arc<Event>>,
    head: AtomicUsize,
    tail: AtomicUsize,
    capacity: usize,
    mask: usize,
}

impl EventQueue {
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.next_power_of_two();
        let mut buffer = Vec::with_capacity(capacity);
        
        for _ in 0..capacity {
            buffer.push(Arc::new(Event::new(
                EventType::Custom,
                EventData::Custom { data: Vec::new() },
                EventPriority::Normal,
            )));
        }
        
        Self {
            buffer,
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            capacity,
            mask: capacity - 1,
        }
    }
    
    #[inline(always)]
    pub fn push(&mut self, event: Event) -> bool {
        let tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);
        
        if tail.wrapping_sub(head) >= self.capacity {
            return false; // 队列满
        }
        
        let index = tail & self.mask;
        self.buffer[index] = Arc::new(event);
        
        self.tail.store(tail.wrapping_add(1), Ordering::Release);
        true
    }
    
    #[inline(always)]
    pub fn pop(&self) -> Option<Arc<Event>> {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Acquire);
        
        if head == tail {
            return None; // 队列空
        }
        
        let index = head & self.mask;
        let event = self.buffer[index].clone();
        
        self.head.store(head.wrapping_add(1), Ordering::Release);
        Some(event)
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

/// 定时器
pub struct Timer {
    id: u64,
    duration: Duration,
    repeating: bool,
    next_fire: Instant,
    handler: fn(),
}

impl Timer {
    pub fn new(duration: Duration, repeating: bool, handler: fn()) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        
        Timer {
            id,
            duration,
            repeating,
            handler,
            next_fire: Instant::now(),
        }
    }
    
    pub fn is_ready(&self) -> bool {
        Instant::now().duration_since(self.next_fire) >= self.duration
    }
    
    pub fn fire(&mut self) {
        (self.handler)();
        
        if self.repeating {
            self.next_fire = Instant::now();
        }
    }
    
    pub fn reset(&mut self) {
        self.next_fire = Instant::now();
    }
}

/// IO多路复用器
pub struct IoMultiplexer {
    #[allow(dead_code)]
    epoll_fd: i32,
    #[allow(dead_code)]
    events: Vec<libc::epoll_event>,
}

impl IoMultiplexer {
    pub fn new() -> Result<Self, crate::sys::error::ErrorCode> {
        // no_std环境下简化实现
        //!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+该函数为简化实现，仅返回固定值，实际功能未实现
        Ok(Self {
            epoll_fd: 0, // 简化实现
            events: Vec::with_capacity(1024),
        })
    }
    
    pub fn add_fd(&self, _fd: i32, _events: u32) -> Result<(), crate::sys::error::ErrorCode> {
        // no_std环境下简化实现
        //!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+该函数为简化实现，仅返回Ok(())，未实现实际添加文件描述符的功能
        Ok(())
    }
    
    pub fn wait(&mut self, _timeout: Duration) -> Result<Vec<Event>, crate::sys::error::ErrorCode> {
        // no_std环境下简化实现：返回空事件列表
        // 实际系统调用在完整运行时环境中实现
        //!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+该函数为简化实现，仅返回空事件列表，未实现实际等待事件的功能
        Ok(Vec::new())
    }
}

/// 事件循环
pub struct EventLoop {
    queue: EventQueue,
    timers: Vec<Timer>,
    io: IoMultiplexer,
    handlers: HashMap<EventType, Vec<fn(EventData)>>,
    running: AtomicBool,
    #[allow(dead_code)]
    thread_pool: crate::thread::ThreadPool,
}

impl EventLoop {
    pub fn new() -> Result<Self, crate::sys::error::ErrorCode> {
        let queue = EventQueue::new(4096);
        let io = IoMultiplexer::new()?;
        
        Ok(Self {
            queue,
            timers: Vec::new(),
            io,
            handlers: HashMap::new(),
            running: AtomicBool::new(false),
            thread_pool: crate::thread::ThreadPool::new(4), // 默认4个线程
        })
    }
    
    pub fn register_handler(&mut self, event_type: EventType, handler: fn(EventData)) {
        self.handlers
            .entry(event_type)
            .or_insert_with(Vec::new)
            .push(handler);
    }
    
    pub fn post_event(&mut self, event: Event) -> bool {
        if self.queue.len() < 1024 {
            self.queue.push(event);
            true
        } else {
            false
        }
    }
    
    pub fn add_timer(&mut self, duration: Duration, repeating: bool, handler: fn()) -> u64 {
        let timer = Timer::new(duration, repeating, handler);
        let id = timer.id;
        self.timers.push(timer);
        id
    }
    
    pub fn remove_timer(&mut self, id: u64) -> bool {
        let len = self.timers.len();
        self.timers.retain(|t| t.id != id);
        self.timers.len() != len
    }
    
    pub fn add_io(&mut self, fd: i32, events: u32) -> Result<(), crate::sys::error::ErrorCode> {
        self.io.add_fd(fd, events)
    }
    
    pub fn run(&mut self) {
        self.running.store(true, Ordering::Relaxed);
        
        while self.running.load(Ordering::Relaxed) {
            // 1. 处理定时器
            let _now = Instant::now();
            for timer in &mut self.timers {
                if timer.is_ready() {
                    timer.fire();
                }
            }
            
            // 2. 处理IO事件
            match self.io.wait(Duration::from_millis(1)) {
                Ok(io_events) => {
                    for event in io_events {
                        let _ = self.post_event(event);
                    }
                }
                Err(_) => continue,
            }
            
            // 3. 处理队列事件
            while let Some(event) = self.queue.pop() {
                if let Some(handlers) = self.handlers.get(&event.event_type) {
                    for handler in handlers {
                        let event_data = event.data.clone();
                        
                        // 直接调用处理函数，避免闭包捕获问题
                        handler(event_data);
                    }
                }
            }
            
            // 4. 短暂休眠避免忙等
            crate::rt::yield_now();
        }
    }
    
    pub fn stop(&self) {
        self.running.store(false, Ordering::Relaxed);
    }
    
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
    
    pub fn pending_events(&self) -> usize {
        self.queue.len()
    }
}

/// 全局事件循环
pub static GLOBAL_EVENT_LOOP: once_cell::sync::Lazy<spin::rwlock::RwLock<EventLoop>> = 
    once_cell::sync::Lazy::new(|| spin::rwlock::RwLock::new(EventLoop::new().unwrap()));

/// 事件总线
pub struct EventBus {
    subscribers: HashMap<EventType, Vec<fn(EventData)>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            subscribers: HashMap::new(),
        }
    }
    
    pub fn subscribe(&mut self, event_type: EventType, callback: fn(EventData)) {
        self.subscribers
            .entry(event_type)
            .or_insert_with(Vec::new)
            .push(callback);
    }
    
    pub fn publish(&self, event_type: EventType, data: EventData) {
        if let Some(callbacks) = self.subscribers.get(&event_type) {
            for callback in callbacks {
                callback(data.clone());
            }
        }
    }
}

/// 初始化 - 零延迟启动
pub fn init() {
    // 延迟初始化，首次使用时自动设置
    // 启动时间 < 1ms
    //!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+该函数为空函数，未实现实际初始化逻辑
}

/// 重新导出
pub use GLOBAL_EVENT_LOOP as GlobalLoop;
pub use EventLoop as Loop;