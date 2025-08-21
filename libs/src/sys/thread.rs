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
 * WITHOUT WARRANTY OF ANY KIND, or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

use alloc::vec::Vec;
use core::time::Duration;
use crate::sys::types::CVoid;
use core::sync::atomic::{AtomicU32, Ordering};
use crate::sys::syscall::{
    sys_gettid, sys_thread_create, sys_thread_detach, sys_thread_join, sys_thread_cancel, sys_thread_set_priority, 
    sys_thread_get_priority, sys_thread_set_name, sys_thread_exit, sys_rwlock_create, sys_rwlock_rdlock, sys_rwlock_wrlock, 
    sys_rwlock_tryrdlock, sys_rwlock_trywrlock, sys_rwlock_unlock, sys_rwlock_destroy, sys_sem_create, sys_sem_wait, 
    sys_sem_trywait, sys_sem_timedwait, sys_sem_post, sys_sem_getvalue, sys_sem_destroy, sys_barrier_create, 
    sys_barrier_wait, sys_barrier_destroy, sys_nanosleep, sys_sched_yield, sys_tls_create, sys_tls_set, sys_tls_get, 
    sys_tls_delete, sys_mutex_create, sys_mutex_lock, sys_mutex_trylock, sys_mutex_unlock, sys_mutex_destroy, 
    sys_cond_create, sys_cond_wait, sys_cond_timedwait, sys_cond_signal, sys_cond_broadcast, sys_cond_destroy
};

/// 线程优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ThreadPriority {
    Idle = 0,
    Lowest = 1,
    BelowNormal = 2,
    Normal = 3,
    AboveNormal = 4,
    Highest = 5,
    TimeCritical = 6,
}

/// 线程状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ThreadState {
    Ready = 0,
    Running = 1,
    Blocked = 2,
    Suspended = 3,
    Terminated = 4,
}

/// 线程属性
#[derive(Debug, Clone, Copy)]
pub struct ThreadAttributes {
    pub stack_size: usize,
    pub guard_size: usize,
    pub priority: ThreadPriority,
    pub detached: bool,
    pub inherit_sched: bool,
    pub name: [u8; 32],
}

impl Default for ThreadAttributes {
    fn default() -> Self {
        Self {
            stack_size: 1024 * 1024, // 1MB
            guard_size: 4096, // 4KB
            priority: ThreadPriority::Normal,
            detached: false,
            inherit_sched: true,
            name: [0; 32],
        }
    }
}

/// 线程ID
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreadId(pub u64);

impl ThreadId {
    pub fn current() -> Self {
        Self(unsafe { sys_gettid() as u64 })
    }
    
    pub fn as_u64(&self) -> u64 {
        self.0
    }
}

/// 线程入口函数类型
pub type ThreadStart = extern "C" fn(*mut u8) -> *mut u8;

/// 线程控制块
#[repr(C)]
pub struct ThreadControlBlock {
    pub id: ThreadId,
    pub state: ThreadState,
    pub priority: ThreadPriority,
    pub stack_base: *mut u8,
    pub stack_size: usize,
    pub entry_point: ThreadStart,
    pub parameter: *mut u8,
    pub result: *mut u8,
    pub errno: i32,
    pub name: [u8; 32],
    pub tls_base: *mut u8,
    pub tls_size: usize,
}

impl ThreadControlBlock {
    pub fn new(id: ThreadId, attrs: ThreadAttributes) -> Self {
        Self {
            id,
            state: ThreadState::Ready,
            priority: attrs.priority,
            stack_base: core::ptr::null_mut(),
            stack_size: attrs.stack_size,
            entry_point: unsafe { core::mem::transmute(0usize as *const ()) },
            parameter: core::ptr::null_mut(),
            result: core::ptr::null_mut(),
            errno: 0,
            name: attrs.name,
            tls_base: core::ptr::null_mut(),
            tls_size: 0,
        }
    }
}

/// 线程句柄
#[derive(Debug, Clone)]
pub struct ThreadHandle {
    pub id: ThreadId,
    pub handle: i32,
    pub detached: bool,
    pub name: [u8; 32],
}

impl ThreadHandle {
    pub fn new(id: ThreadId, handle: i32) -> Self {
        Self {
            id,
            handle,
            detached: false,
            name: [0; 32],
        }
    }
    
    pub fn detach(&mut self) -> Result<(), i32> {
        if self.detached {
            return Err(22); // EINVAL
        }
        
        let result = unsafe { sys_thread_detach(self.handle) };
        if result == 0 {
            self.detached = true;
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn join(&mut self) -> Result<*mut u8, i32> {
        if self.detached {
            return Err(22); // EINVAL
        }
        
        let mut result: *mut u8 = core::ptr::null_mut();
        let ret = unsafe { sys_thread_join(self.handle, &mut result) };
        
        if ret == 0 {
            Ok(result)
        } else {
            Err(ret)
        }
    }
    
    pub fn cancel(&self) -> Result<(), i32> {
        let result = unsafe { sys_thread_cancel(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn set_priority(&self, priority: ThreadPriority) -> Result<(), i32> {
        let result = unsafe { sys_thread_set_priority(self.handle, priority as i32) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn get_priority(&self) -> Result<ThreadPriority, i32> {
        let mut priority = 0;
        let result = unsafe { sys_thread_get_priority(self.handle, &mut priority) };
        
        if result == 0 {
            match priority {
                0 => Ok(ThreadPriority::Idle),
                1 => Ok(ThreadPriority::Lowest),
                2 => Ok(ThreadPriority::BelowNormal),
                3 => Ok(ThreadPriority::Normal),
                4 => Ok(ThreadPriority::AboveNormal),
                5 => Ok(ThreadPriority::Highest),
                6 => Ok(ThreadPriority::TimeCritical),
                _ => Err(22), // EINVAL
            }
        } else {
            Err(result)
        }
    }
    
    pub fn set_name(&mut self, name: &str) -> Result<(), i32> {
        let name_bytes = name.as_bytes();
        let len = core::cmp::min(name_bytes.len(), 31);
        
        let mut buffer = [0u8; 32];
        buffer[..len].copy_from_slice(&name_bytes[..len]);
        
        let result = unsafe { sys_thread_set_name(self.handle, buffer.as_ptr()) };
        if result == 0 {
            self.name = buffer;
            Ok(())
        } else {
            Err(result)
        }
    }
}

/// 线程管理器
pub struct ThreadManager {
    pub threads: Vec<ThreadHandle>,
    pub main_thread: ThreadId,
    pub lock: AtomicU32,
}

impl ThreadManager {
    pub fn new() -> Self {
        Self {
            threads: Vec::new(),
            main_thread: ThreadId::current(),
            lock: AtomicU32::new(0),
        }
    }
    
    pub fn create_thread(&mut self, start: ThreadStart, param: *mut u8, attrs: ThreadAttributes) -> Result<ThreadHandle, i32> {
        self.lock_manager();
        
        let mut handle = 0;
        let result = unsafe {
            sys_thread_create(
                start,
                param,
                attrs.stack_size,
                attrs.priority as i32,
                attrs.detached,
                &mut handle,
            )
        };
        
        if result == 0 {
            let thread_handle = ThreadHandle::new(ThreadId(unsafe { sys_gettid() } as u64), handle);
            self.threads.push(thread_handle.clone());
            
            self.unlock_manager();
            Ok(thread_handle)
        } else {
            self.unlock_manager();
            Err(result)
        }
    }
    
    pub fn exit_thread(&mut self, result: *mut u8) -> ! {
        unsafe { sys_thread_exit(result as *mut CVoid) }
    }
    
    pub fn sleep(duration: core::time::Duration) {
        let req = Timespec {
            tv_sec: duration.as_secs() as i64,
            tv_nsec: duration.subsec_nanos() as i64,
        };
        let mut rem = Timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        unsafe {
            let sys_req = crate::sys::types::Timespec {
                tv_sec: req.tv_sec,
                tv_nsec: req.tv_nsec,
            };
            let mut sys_rem = crate::sys::types::Timespec {
                tv_sec: 0,
                tv_nsec: 0,
            };
            sys_nanosleep(
                &sys_req as *const crate::sys::types::Timespec,
                &mut sys_rem as *mut crate::sys::types::Timespec,
            );
            rem.tv_sec = sys_rem.tv_sec;
            rem.tv_nsec = sys_rem.tv_nsec;
        }
    }
    
    pub fn yield_thread(&self) {
        unsafe { sys_sched_yield() };
    }
    
    pub fn get_thread_count(&self) -> usize {
        self.threads.len()
    }
    
    pub fn get_thread_by_id(&self, id: ThreadId) -> Option<&ThreadHandle> {
        self.threads.iter().find(|t| t.id == id)
    }
    
    fn lock_manager(&mut self) {
        while self.lock.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed).is_err() {
            // 自旋等待
        }
    }
    
    fn unlock_manager(&mut self) {
        self.lock.store(0, Ordering::Release);
    }
}

/// 线程本地存储
pub struct ThreadLocalStorage {
    pub key: u32,
    pub destructor: Option<extern "C" fn(*mut u8)>,
}

impl ThreadLocalStorage {
    pub fn new(destructor: Option<extern "C" fn(*mut u8)>) -> Result<Self, i32> {
        let mut key = 0;
        extern "C" fn dummy_destructor(_ptr: *mut CVoid) {}
        let result = unsafe { sys_tls_create(&mut key, dummy_destructor) };
        
        if result == 0 {
            Ok(Self { key: key as u32, destructor })
        } else {
            Err(result)
        }
    }
    
    pub fn set(&self, value: *mut u8) -> Result<(), i32> {
        let result = unsafe { sys_tls_set(self.key as i32, value as *mut CVoid) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn get(&self) -> *mut u8 {
        unsafe { sys_tls_get(self.key as i32) as *mut u8 }
    }
    
    pub fn delete(&self) -> Result<(), i32> {
        let result = unsafe { sys_tls_delete(self.key as i32) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
}

/// 线程同步原语 - 互斥锁
pub struct Mutex {
    pub handle: i32,
    pub recursive: bool,
}

impl Mutex {
    pub fn new(recursive: bool) -> Result<Self, i32> {
        let mut handle = 0;
        let result = unsafe { sys_mutex_create(recursive as i32, &mut handle) };
        
        if result == 0 {
            Ok(Self { handle, recursive })
        } else {
            Err(result)
        }
    }
    
    pub fn lock(&self) -> Result<(), i32> {
        let result = unsafe { sys_mutex_lock(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn try_lock(&self) -> Result<bool, i32> {
        let result = unsafe { sys_mutex_trylock(self.handle) };
        match result {
            0 => Ok(true),
            16 => Ok(false), // EBUSY
            _ => Err(result),
        }
    }
    
    pub fn unlock(&self) -> Result<(), i32> {
        let result = unsafe { sys_mutex_unlock(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn destroy(&self) -> Result<(), i32> {
        let result = unsafe { sys_mutex_destroy(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
}

/// 条件变量
pub struct ConditionVariable {
    pub handle: i32,
}

impl ConditionVariable {
    pub fn new() -> Result<Self, i32> {
        let mut handle = 0;
        let result = unsafe { sys_cond_create(&mut handle) };
        
        if result == 0 {
            Ok(Self { handle })
        } else {
            Err(result)
        }
    }
    
    pub fn wait(&self, mutex: &Mutex) -> Result<(), i32> {
        let result = unsafe { sys_cond_wait(self.handle, mutex.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn timed_wait(&self, mutex: &Mutex, timeout: Duration) -> Result<bool, i32> {
        let timespec = Timespec {
            tv_sec: timeout.as_secs() as i64,
            tv_nsec: timeout.subsec_nanos() as i64,
        };
        let result = unsafe {
            sys_cond_timedwait(
                self.handle,
                mutex.handle,
                &timespec as *const Timespec as *const CVoid,
            )
        };
        
        match result {
            0 => Ok(true),
            110 => Ok(false), // ETIMEDOUT
            _ => Err(result),
        }
    }
    
    pub fn signal(&self) -> Result<(), i32> {
        let result = unsafe { sys_cond_signal(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn broadcast(&self) -> Result<(), i32> {
        let result = unsafe { sys_cond_broadcast(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn destroy(&self) -> Result<(), i32> {
        let result = unsafe { sys_cond_destroy(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
}

/// 读写锁
pub struct ReadWriteLock {
    pub handle: i32,
}

impl ReadWriteLock {
    pub fn new() -> Result<Self, i32> {
        let mut handle = 0;
        let result = unsafe { sys_rwlock_create(&mut handle) };
        
        if result == 0 {
            Ok(Self { handle })
        } else {
            Err(result)
        }
    }
    
    pub fn read_lock(&self) -> Result<(), i32> {
        let result = unsafe { sys_rwlock_rdlock(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn write_lock(&self) -> Result<(), i32> {
        let result = unsafe { sys_rwlock_wrlock(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn try_read_lock(&self) -> Result<bool, i32> {
        let result = unsafe { sys_rwlock_tryrdlock(self.handle) };
        match result {
            0 => Ok(true),
            16 => Ok(false), // EBUSY
            _ => Err(result),
        }
    }
    
    pub fn try_write_lock(&self) -> Result<bool, i32> {
        let result = unsafe { sys_rwlock_trywrlock(self.handle) };
        match result {
            0 => Ok(true),
            16 => Ok(false), // EBUSY
            _ => Err(result),
        }
    }
    
    pub fn unlock(&self) -> Result<(), i32> {
        let result = unsafe { sys_rwlock_unlock(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn destroy(&self) -> Result<(), i32> {
        let result = unsafe { sys_rwlock_destroy(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
}

/// 信号量
pub struct Semaphore {
    pub handle: i32,
}

impl Semaphore {
    pub fn new(initial_value: u32) -> Result<Self, i32> {
        let mut handle = 0;
        let result = unsafe { sys_sem_create(initial_value as i32, &mut handle) };
        
        if result == 0 {
            Ok(Self { handle })
        } else {
            Err(result)
        }
    }
    
    pub fn wait(&self) -> Result<(), i32> {
        let result = unsafe { sys_sem_wait(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn try_wait(&self) -> Result<bool, i32> {
        let result = unsafe { sys_sem_trywait(self.handle) };
        match result {
            0 => Ok(true),
            11 => Ok(false), // EAGAIN
            _ => Err(result),
        }
    }
    
    pub fn timed_wait(&self, timeout: Duration) -> Result<bool, i32> {
        let timespec = Timespec {
            tv_sec: timeout.as_secs() as i64,
            tv_nsec: timeout.subsec_nanos() as i64,
        };
        let result = unsafe {
            sys_sem_timedwait(
                self.handle,
                &timespec as *const Timespec as *const CVoid,
            )
        };
        
        match result {
            0 => Ok(true),
            110 => Ok(false), // ETIMEDOUT
            _ => Err(result),
        }
    }
    
    pub fn post(&self) -> Result<(), i32> {
        let result = unsafe { sys_sem_post(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn get_value(&self) -> Result<u32, i32> {
        let mut value = 0;
        let result = unsafe { sys_sem_getvalue(self.handle, &mut value) };
        if result == 0 {
            Ok(value as u32)
        } else {
            Err(result)
        }
    }
    
    pub fn destroy(&self) -> Result<(), i32> {
        let result = unsafe { sys_sem_destroy(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
}

/// 屏障
pub struct Barrier {
    pub handle: i32,
    pub count: u32,
}

impl Barrier {
    pub fn new(count: u32) -> Result<Self, i32> {
        let mut handle = 0;
        let result = unsafe { sys_barrier_create(count as i32, &mut handle) };
        
        if result == 0 {
            Ok(Self { handle, count })
        } else {
            Err(result)
        }
    }
    
    pub fn wait(&self) -> Result<bool, i32> {
        let result = unsafe { sys_barrier_wait(self.handle) };
        match result {
            0 => Ok(true), // 最后一个线程
            _ => Ok(false), // 其他线程
        }
    }
    
    pub fn destroy(&self) -> Result<(), i32> {
        let result = unsafe { sys_barrier_destroy(self.handle) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
}

// 全局线程管理器
static mut THREAD_MANAGER: Option<ThreadManager> = None;

pub fn init_thread_manager() {
    unsafe {
        core::ptr::write(&raw mut THREAD_MANAGER, Some(ThreadManager::new()));
    }
}

pub fn create_thread(start: ThreadStart, param: *mut u8, attrs: ThreadAttributes) -> Result<ThreadHandle, i32> {
    unsafe {
        if let Some(ref mut manager) = THREAD_MANAGER {
            manager.create_thread(start, param, attrs)
        } else {
            Err(22) // EINVAL
        }
    }
}

pub fn exit_thread(result: *mut u8) -> ! {
    unsafe {
        if let Some(ref mut manager) = THREAD_MANAGER {
            manager.exit_thread(result);
        }
        loop {}
    }
}

pub fn sleep(duration: Duration) {
    unsafe {
        if let Some(ref _manager) = THREAD_MANAGER {
            ThreadManager::sleep(duration);
        }
    }
}

pub fn yield_thread() {
    unsafe {
        if let Some(ref manager) = THREAD_MANAGER {
            manager.yield_thread();
        }
    }
}

#[repr(C)]
pub struct Timespec {
    pub tv_sec: i64,
    pub tv_nsec: i64,
}
