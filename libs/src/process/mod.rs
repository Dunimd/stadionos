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
use core::time::Duration;
use alloc::string::String;
use alloc::string::ToString;
use crate::rt::time::Instant;
use core::sync::atomic::{AtomicU64, Ordering};
use alloc::collections::btree_map::BTreeMap as HashMap;
use alloc::format;

/// 进程ID - 64位全局唯一
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProcessId(u64);

impl ProcessId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
    
    pub fn as_u64(&self) -> u64 {
        self.0
    }
    
    pub fn is_valid(&self) -> bool {
        self.0 > 0 && self.0 < u64::MAX
    }
}

impl Default for ProcessId {
    fn default() -> Self {
        Self(0)
    }
}

/// 进程状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    Ready,      // 就绪
    Running,    // 运行中
    Sleeping,   // 睡眠
    Stopped,    // 已停止
    Zombie,     // 僵尸进程
    Dead,       // 已销毁
}

/// 进程优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProcessPriority {
    Realtime = 0,   // 实时进程
    High = 1,       // 高优先级
    Normal = 2,     // 普通优先级
    Low = 3,        // 低优先级
    Background = 4, // 后台进程
}

/// 进程资源限制
#[derive(Debug, Clone, Copy)]
pub struct ResourceLimit {
    pub max_memory: Option<usize>,      // 最大内存(字节)
    pub max_cpu_time: Option<Duration>, // 最大CPU时间
    pub max_open_files: Option<u32>,    // 最大文件描述符
    pub max_processes: Option<u32>,     // 最大子进程数
    pub max_threads: Option<u32>,        // 最大线程数
}

impl Default for ResourceLimit {
    fn default() -> Self {
        Self {
            max_memory: Some(1024 * 1024 * 1024), // 1GB
            max_cpu_time: None,
            max_open_files: Some(1024),
            max_processes: Some(64),
            max_threads: Some(256),
        }
    }
}

/// 进程权限
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessCaps {
    pub can_fork: bool,
    pub can_exec: bool,
    pub can_network: bool,
    pub can_filesystem: bool,
    pub can_devices: bool,
    pub can_admin: bool,
}

/// 进程信号
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessSignal {
    Terminate,  // SIGTERM - 优雅终止
    Kill,       // SIGKILL - 强制杀死
    Stop,       // SIGSTOP - 暂停
    Continue,   // SIGCONT - 继续
    User(u32),  // 用户自定义信号
}

impl From<ProcessSignal> for i32 {
    fn from(signal: ProcessSignal) -> i32 {
        match signal {
            ProcessSignal::Terminate => 15,
            ProcessSignal::Kill => 9,
            ProcessSignal::Stop => 19,
            ProcessSignal::Continue => 18,
            ProcessSignal::User(num) => num as i32,
        }
    }
}

/// 进程错误类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessError {
    NotFound,
    PermissionDenied,
    InvalidConfig,
    ResourceLimitExceeded,
    NotSupported,
    SystemError(i32),
}

impl Default for ProcessCaps {
    fn default() -> Self {
        Self {
            can_fork: true,
            can_exec: true,
            can_network: true,
            can_filesystem: true,
            can_devices: false,
            can_admin: false,
        }
    }
}

/// 进程创建参数
#[derive(Debug, Clone)]
pub struct ProcessConfig {
    pub name: String,
    pub executable: String,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub cwd: String,
    pub priority: ProcessPriority,
    pub resource_limits: ResourceLimit,
    pub capabilities: ProcessCaps,
    pub sandbox: bool,
    pub detached: bool,
}

impl Default for ProcessConfig {
    fn default() -> Self {
        Self {
            name: String::from("unnamed"),
            executable: String::new(),
            args: Vec::new(),
            env: HashMap::new(),
            cwd: String::from("/"),
            priority: ProcessPriority::Normal,
            resource_limits: ResourceLimit::default(),
            capabilities: ProcessCaps::default(),
            sandbox: true,
            detached: false,
        }
    }
}

impl ProcessConfig {
    pub fn new(executable: &str) -> Self {
        #[allow(unused_imports)]
        let mut config = Self::default();
        config.executable = executable.to_string();
        config.name = executable.to_string();
        config
    }
    
    pub fn with_args(mut self, args: &[&str]) -> Self {
        self.args = args.iter().map(|s| s.to_string()).collect();
        self
    }
    
    pub fn with_env(mut self, key: &str, value: &str) -> Self {
        self.env.insert(key.to_string(), value.to_string());
        self
    }
    
    pub fn with_priority(mut self, priority: ProcessPriority) -> Self {
        self.priority = priority;
        self
    }
    
    pub fn with_sandbox(mut self, enabled: bool) -> Self {
        self.sandbox = enabled;
        self
    }
}

/// 进程信息
#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: ProcessId,
    pub name: String,
    pub state: ProcessState,
    pub priority: ProcessPriority,
    pub memory_usage: usize,
    pub cpu_time: Duration,
    pub start_time: Instant,
    pub parent: Option<ProcessId>,
    pub children: Vec<ProcessId>,
}

/// 进程句柄
pub struct ProcessHandle {
    pid: ProcessId,
    state: ProcessState,
    info: ProcessInfo,
}

impl ProcessHandle {
    pub fn pid(&self) -> ProcessId {
        self.pid
    }
    
    pub fn state(&self) -> ProcessState {
        self.state
    }
    
    pub fn info(&self) -> &ProcessInfo {
        &self.info
    }
    
    /// 等待进程结束
    pub async fn wait(&self) -> Result<i32, ProcessError> {
        ProcessManager::wait_pid(self.pid).await
    }
    
    /// 发送信号
    pub fn signal(&self, signal: ProcessSignal) -> Result<(), ProcessError> {
        ProcessManager::send_signal(self.pid, signal)
    }
    
    /// 终止进程
    pub fn terminate(&self) -> Result<(), ProcessError> {
        ProcessManager::terminate(self.pid)
    }
    
    /// 强制杀死进程
    pub fn kill(&self) -> Result<(), ProcessError> {
        ProcessManager::kill(self.pid)
    }
    
    /// 获取资源使用统计
    pub fn resource_usage(&self) -> Result<ResourceUsage, ProcessError> {
        ProcessManager::get_resource_usage(self.pid)
    }
}

/// 资源使用统计
#[derive(Debug, Clone, Copy)]
pub struct ResourceUsage {
    pub memory_rss: usize,
    pub memory_vms: usize,
    pub cpu_time_user: Duration,
    pub cpu_time_system: Duration,
    pub io_read: usize,
    pub io_write: usize,
    pub open_files: u32,
    pub threads: u32,
}

/// 进程管理器 - 单例模式
pub struct ProcessManager;

impl ProcessManager {
    /// 创建新进程
    pub fn spawn(config: ProcessConfig) -> Result<ProcessHandle, ProcessError> {
        static NEXT_PID: AtomicU64 = AtomicU64::new(1);
        let pid = ProcessId::new(NEXT_PID.fetch_add(1, Ordering::Relaxed));
        
        // 系统调用创建进程
        let result = unsafe {
            crate::sys::syscall::sys_fork()
        };
        
        if result >= 0 {
            let info = ProcessInfo {
                pid,
                name: config.name.clone(),
                state: ProcessState::Running,
                priority: config.priority,
                memory_usage: 0,
                cpu_time: Duration::ZERO,
                start_time: Instant::now(),
                parent: None,
                children: Vec::new(),
            };
            
            Ok(ProcessHandle {
                pid,
                state: ProcessState::Running,
                info,
            })
        } else {
            Err(ProcessError::SystemError(result as i32))
        }
    }
    
    /// 获取进程信息
    pub fn info(pid: ProcessId) -> Result<ProcessInfo, ProcessError> {
        let pid_int = pid.0 as i32;
        
        // 获取进程状态
        let mut status: i32 = 0;
        let result = unsafe { crate::sys::syscall::sys_waitpid(pid_int, &mut status, 1) }; // WNOHANG = 1
        let state = if result < 0 {
            ProcessState::Zombie
        } else {
            ProcessState::Running
        };
        
        // 获取进程名
        let mut name = String::from("unknown");
        let path = format!("/proc/{}/cmdline", pid.0);
        if let Ok(file) = crate::libc::fs::File::open(&path, crate::libc::OpenFlags::READ) {
            let mut buf = [0u8; 256];
            if let Ok(n) = file.read(&mut buf) {
                if n > 0 {
                    let end = buf.iter().position(|&b| b == 0).unwrap_or(n);
                    let s = core::str::from_utf8(&buf[..end]).unwrap_or("unknown");
                    name = String::from(s);
                }
            }
        }
        
        // 获取内存使用
        let mut memory_usage = 0;
        let status_path = format!("/proc/{}/status", pid.0);
        if let Ok(file) = crate::libc::fs::File::open(&status_path, crate::libc::OpenFlags::READ) {
            if let Ok(content) = file.read_to_string() {
                for line in content.lines() {
                    if line.starts_with("VmRSS:") {
                        if let Some(value) = line.split_whitespace().nth(1) {
                            memory_usage = value.parse::<usize>().unwrap_or(0) * 1024; // KB to bytes
                        }
                        break;
                    }
                }
            }
        }
        
        Ok(ProcessInfo {
            pid,
            name,
            state,
            memory_usage,
            cpu_time: Duration::ZERO, // 可以从/proc/pid/stat获取
            priority: ProcessPriority::Normal,
            start_time: Instant::now(), // 实际应从/proc/pid/stat获取
            parent: None,
            children: Vec::new(),
        })
    }
    
    /// 列出所有进程
    pub fn list() -> Vec<ProcessInfo> {
        let mut processes = Vec::new();
        
        // 简化实现：先返回当前进程作为示例
        if let Ok(current) = Self::info(Self::current_pid()) {
            processes.push(current);
        }
        
        processes
    }
    
    /// 等待进程结束
    pub async fn wait_pid(_pid: ProcessId) -> Result<i32, ProcessError> {
        // no_std环境下简化实现
        Err(ProcessError::NotSupported)
    }
    
    /// 发送信号
    pub fn send_signal(pid: ProcessId, signal: ProcessSignal) -> Result<(), ProcessError> {
        let result = unsafe {
            crate::sys::syscall::sys_kill(pid.0 as i32, i32::from(signal))
        };
        
        if result >= 0 {
            Ok(())
        } else {
            Err(ProcessError::SystemError(result))
        }
    }
    
    /// 终止进程 (发送SIGTERM)
    pub fn terminate(pid: ProcessId) -> Result<(), ProcessError> {
        Self::send_signal(pid, ProcessSignal::Terminate)
    }
    
    /// 强制杀死进程 (发送SIGKILL)
    pub fn kill(pid: ProcessId) -> Result<(), ProcessError> {
        Self::send_signal(pid, ProcessSignal::Kill)
    }
    
    /// 获取资源使用统计
    pub fn get_resource_usage(_pid: ProcessId) -> Result<ResourceUsage, ProcessError> {
        // no_std环境下简化实现
        Err(ProcessError::NotSupported)
    }
    
    /// 设置进程优先级
    pub fn set_priority(_pid: ProcessId, _priority: ProcessPriority) -> Result<(), ProcessError> {
        // no_std环境下简化实现
        Err(ProcessError::NotSupported)
    }
    
    /// 获取当前进程ID
    pub fn current_pid() -> ProcessId {
        unsafe {
            ProcessId::new(crate::sys::syscall::sys_getpid() as u64)
        }
    }
    
    /// 获取父进程ID
    pub fn parent_pid() -> Option<ProcessId> {
        let ppid = unsafe { crate::sys::syscall::sys_getppid() } as u64;
        if ppid > 0 {
            Some(ProcessId::new(ppid))
        } else {
            None
        }
    }
}

/// 进程组管理
pub struct ProcessGroup {
    pgid: u32,
    processes: Vec<ProcessId>,
}

impl ProcessGroup {
    pub fn new() -> Result<Self, ProcessError> {
        let pgid = unsafe { crate::sys::syscall::sys_create_process_group() };
        if pgid < 0 {
            return Err(ProcessError::SystemError(pgid));
        }
        
        Ok(Self {
            pgid: pgid as u32,
            processes: Vec::new(),
        })
    }
    
    pub fn add(&mut self, pid: ProcessId) -> Result<(), ProcessError> {
        let result = unsafe {
            crate::sys::syscall::sys_set_process_group(pid.0 as i32, self.pgid as i32)
        };
        
        if result >= 0 {
            self.processes.push(pid);
            Ok(())
        } else {
            Err(ProcessError::SystemError(result))
        }
    }
    
    pub fn signal_all(&self, signal: ProcessSignal) -> Result<(), ProcessError> {
        let result = unsafe {
            crate::sys::syscall::sys_send_signal_group(self.pgid as i32, i32::from(signal))
        };
        
        if result >= 0 {
            Ok(())
        } else {
            Err(ProcessError::SystemError(result))
        }
    }
}

/// 会话管理
pub struct Session {
    #[allow(dead_code)]
    sid: u32,
    #[allow(dead_code)]
    leader: ProcessId,
    #[allow(dead_code)]
    groups: Vec<ProcessGroup>,
}

impl Session {
    pub fn new(leader: ProcessId) -> Result<Self, ProcessError> {
        let sid = unsafe { crate::sys::syscall::sys_create_session() };
        if sid < 0 {
            return Err(ProcessError::SystemError(sid));
        }
        
        Ok(Self {
            sid: sid as u32,
            leader,
            groups: Vec::new(),
        })
    }
}

/// 便捷函数
pub fn spawn(executable: &str) -> Result<ProcessHandle, ProcessError> {
    let config = ProcessConfig::new(executable);
    ProcessManager::spawn(config)
}

pub fn spawn_with_args(executable: &str, args: &[&str]) -> Result<ProcessHandle, ProcessError> {
    let config = ProcessConfig::new(executable).with_args(args);
    ProcessManager::spawn(config)
}

/// 初始化 - 零延迟启动
pub fn init() {
    // 延迟初始化，首次使用时自动设置
}