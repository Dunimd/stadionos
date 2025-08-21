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

use alloc::vec;
use alloc::format;
use alloc::vec::Vec;
use crate::types::*;
use alloc::string::String;

use crate::sys::syscall::{
    sys_close, sys_execve, sys_exit, sys_fork, sys_getpid, sys_getppid, sys_getpriority,
    sys_kill, sys_msgget, sys_nanosleep, sys_pipe, sys_semget, sys_semop, sys_setpriority, sys_setsid, sys_shmat, sys_shmdt, sys_shmget,
    sys_wait4
};

/// 进程ID类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessId(pub i32);

impl ProcessId {
    pub const ROOT: ProcessId = ProcessId(1);
    pub const KERNEL: ProcessId = ProcessId(0);
    
    pub fn new(pid: CInt) -> Self {
        Self(pid)
    }
    
    pub fn as_raw(&self) -> CInt {
        self.0
    }
    
    pub fn current_pid() -> Self {
        Self(unsafe { sys_getpid() })
    }
    
    pub fn is_valid(&self) -> bool {
        self.0 > 0
    }
}

/// 进程状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ProcessState {
    Running = 0,
    Sleeping = 1,
    DiskSleep = 2,
    Zombie = 3,
    Stopped = 4,
    Tracing = 5,
    Dead = 6,
    Wakekill = 7,
    Waking = 8,
    Parked = 9,
}

/// 进程优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessPriority {
    Idle = -20,
    Low = -10,
    Normal = 0,
    High = 10,
    Realtime = 20,
}

/// 进程资源限制
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ResourceLimit {
    pub current: u64,
    pub max: u64,
}

/// 进程统计信息
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ProcessStat {
    pub pid: ProcessId,
    pub ppid: ProcessId,
    pub pgid: ProcessId,
    pub sid: ProcessId,
    pub state: ProcessState,
    pub priority: i32,
    pub nice: i32,
    pub utime: u64,
    pub stime: u64,
    pub cutime: u64,
    pub cstime: u64,
    pub start_time: u64,
    pub vsize: u64,
    pub rss: u64,
    pub rlim: u64,
    pub cpu: u32,
    pub rt_priority: u32,
    pub policy: u32,
}

/// 进程信息
#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: ProcessId,
    pub name: String,
    pub cmdline: String,
    pub cwd: String,
    pub environ: Vec<String>,
    pub open_files: Vec<String>,
    pub memory_maps: Vec<MemoryMap>,
}

/// 内存映射信息
#[derive(Debug, Clone)]
pub struct MemoryMap {
    pub start: *mut u8,
    pub end: *mut u8,
    pub permissions: String,
    pub offset: u64,
    pub device: String,
    pub inode: u64,
    pub pathname: String,
}

/// 进程控制块
pub struct ProcessControlBlock {
    pub pid: ProcessId,
    pub ppid: ProcessId,
    pub state: ProcessState,
    pub priority: ProcessPriority,
    pub nice: i32,
    pub memory_usage: u64,
    pub cpu_usage: f64,
    pub start_time: u64,
}

/// 进程管理器
pub struct ProcessManager;

impl ProcessManager {
    /// 获取当前进程ID
    pub fn current_pid() -> ProcessId {
        ProcessId(unsafe { sys_getpid() })
    }
    
    /// 获取父进程ID
    pub fn parent_pid() -> ProcessId {
        ProcessId(unsafe { sys_getppid() })
    }
    
    /// 创建新进程
    pub fn fork() -> Result<ProcessId, i32> {
        let pid = unsafe { sys_fork() };
        if pid < 0 {
            Err(pid)
        } else {
            Ok(ProcessId(pid))
        }
    }
    
    /// 执行程序
    pub fn exec(path: &str, args: &[&str], env: &[&str]) -> Result<(), i32> {
        let path_ptr = path.as_ptr();
        let args_ptr: Vec<*const u8> = args.iter().map(|s| s.as_ptr()).collect();
        let env_ptr: Vec<*const u8> = env.iter().map(|s| s.as_ptr()).collect();
        
        let result = unsafe {
            sys_execve(
                path_ptr,
                args_ptr.as_ptr() as *const *const u8,
                env_ptr.as_ptr() as *const *const u8,
            )
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    /// 等待进程结束
    pub fn waitpid(pid: ProcessId, options: i32) -> Result<(ProcessId, i32), i32> {
        let mut status: i32 = 0;
        let ret = unsafe { sys_wait4(pid.0, &mut status, options) };
        if ret < 0 {
            Err(ret)
        } else {
            Ok((ProcessId(ret), status))
        }
    }
    
    /// 发送信号
    pub fn kill(pid: ProcessId, signal: i32) -> Result<(), i32> {
        let result = unsafe { sys_kill(pid.as_raw(), signal) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    /// 获取进程信息
    pub fn get_process_info(pid: ProcessId) -> Result<ProcessInfo, i32> {
        // 简化的进程信息获取
        Ok(ProcessInfo {
            pid,
            name: format!("process_{}", pid.as_raw()),
            cmdline: String::new(),
            cwd: String::from("/"),
            environ: Vec::new(),
            open_files: Vec::new(),
            memory_maps: Vec::new(),
        })
    }
    
    /// 获取进程统计信息
    pub fn get_process_stat(pid: ProcessId) -> Result<ProcessStat, i32> {
        Ok(ProcessStat {
            pid,
            ppid: Self::parent_pid(),
            pgid: ProcessId(0),
            sid: ProcessId(0),
            state: ProcessState::Running,
            priority: 0,
            nice: 0,
            utime: 0,
            stime: 0,
            cutime: 0,
            cstime: 0,
            start_time: 0,
            vsize: 0,
            rss: 0,
            rlim: 0,
            cpu: 0,
            rt_priority: 0,
            policy: 0,
        })
    }
    
    /// 设置进程优先级
    pub fn set_priority(pid: ProcessId, priority: ProcessPriority) -> Result<(), i32> {
        let result = unsafe { sys_setpriority(0, pid.as_raw() as u32, priority as i32) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    /// 获取进程优先级
    pub fn get_priority(pid: ProcessId) -> Result<ProcessPriority, i32> {
        let result = unsafe { sys_getpriority(0, pid.as_raw() as u32) };
        if result >= -20 && result <= 19 {
            match result {
                16..=19 => Ok(ProcessPriority::Idle),
                6..=15 => Ok(ProcessPriority::Low),
                -5..=5 => Ok(ProcessPriority::Normal),
                -15..=-6 => Ok(ProcessPriority::High),
                -20..=-16 => Ok(ProcessPriority::Realtime),
                _ => Ok(ProcessPriority::Normal),
            }
        } else {
            Err(result)
        }
    }
    
    /// 设置进程nice值
    pub fn set_nice(pid: ProcessId, _nice: i32) -> Result<(), i32> {
        Self::set_priority(pid, ProcessPriority::Normal)
    }
    
    /// 获取进程列表
    pub fn list_processes() -> Vec<ProcessId> {
        // 简化的进程列表获取
        vec![ProcessId::current_pid()]
    }
    
    /// 获取系统负载
    pub fn get_system_load() -> (f64, f64, f64) {
        (0.0, 0.0, 0.0)
    }
    
    /// 获取内存信息
    pub fn get_memory_info() -> (u64, u64, u64) {
        (0, 0, 0)
    }
    
    /// 获取CPU信息
    pub fn get_cpu_info() -> Vec<String> {
        vec![String::from("CPU0")]
    }
    
    /// 守护进程化
    pub fn daemonize() -> Result<(), i32> {
        // 第一次fork
        let pid = Self::fork()?;
        if pid.as_raw() > 0 {
            // 父进程退出
            unsafe { sys_exit(0) };
        }
        
        // 创建新会话
        let sid = unsafe { sys_setsid() };
        if sid < 0 {
            return Err(sid);
        }
        
        // 第二次fork
        let pid = Self::fork()?;
        if pid.as_raw() > 0 {
            unsafe { sys_exit(0) };
        }
        
        // 关闭标准文件描述符
        unsafe {
            sys_close(0);
            sys_close(1);
            sys_close(2);
        }
        
        Ok(())
    }
    
    /// 进程间通信 - 管道
    pub fn pipe() -> Result<(CInt, CInt), i32> {
        let mut pipefd = [0; 2];
        let result = unsafe { sys_pipe(pipefd.as_mut_ptr()) };
        if result == 0 {
            Ok((pipefd[0], pipefd[1]))
        } else {
            Err(result)
        }
    }
    
    /// 进程间通信 - 共享内存
    pub fn shmget(key: CInt, size: SizeT, flags: CInt) -> Result<CInt, i32> {
        let result = unsafe { sys_shmget(key, size, flags) };
        if result >= 0 {
            Ok(result)
        } else {
            Err(result)
        }
    }
    
    /// 进程间通信 - 共享内存附加
    pub fn shmat(shmid: i32, shmaddr: *const CVoid, shmflg: i32) -> Result<*mut CVoid, i32> {
        let ret = unsafe { sys_shmat(shmid, shmaddr, shmflg) };
        if ret.is_null() {
            Err(-1)
        } else {
            Ok(ret)
        }
    }

    /// 进程间通信 - 共享内存分离
    pub fn shmdt(shmaddr: *const CVoid) -> Result<(), i32> {
        let result = unsafe { sys_shmdt(shmaddr) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    /// 进程间通信 - 消息队列
    pub fn msgget(key: CInt, flags: CInt) -> Result<CInt, i32> {
        let result = unsafe { sys_msgget(key, flags) };
        if result >= 0 {
            Ok(result)
        } else {
            Err(result)
        }
    }
    
    /// 进程间通信 - 信号量
    pub fn semget(key: CInt, nsems: CInt, flags: CInt) -> Result<CInt, i32> {
        let result = unsafe { sys_semget(key, nsems, flags) };
        if result >= 0 {
            Ok(result)
        } else {
            Err(result)
        }
    }
    
    /// 进程间通信 - 信号量操作
    pub fn semop(semid: CInt, sops: *const CVoid, nsops: SizeT) -> Result<(), i32> {
        let result = unsafe { sys_semop(semid, sops as *const sembuf, nsops) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
}

/// 标准进程函数
#[no_mangle]
pub extern "C" fn sleep(seconds: CUint) -> CUint {
    // 简化的sleep实现
    let req = Timespec {
        tv_sec: seconds as i64,
        tv_nsec: 0,
    };
    
    unsafe {
            let sys_req: crate::sys::types::Timespec = req.into();
            let ret = sys_nanosleep(&sys_req as *const crate::sys::types::Timespec, core::ptr::null_mut());
            if ret < 0 {
                return seconds;
            }
            0
        }
}

/// 时间结构体
#[repr(C)]
pub struct Timespec {
    pub tv_sec: CLong,
    pub tv_nsec: CLong,
}

impl From<Timespec> for crate::sys::types::Timespec {
    fn from(ts: Timespec) -> Self {
        crate::sys::types::Timespec {
            tv_sec: ts.tv_sec,
            tv_nsec: ts.tv_nsec,
        }
    }
}

#[no_mangle]
pub extern "C" fn getpid() -> CInt {
    ProcessManager::current_pid().as_raw()
}

#[no_mangle]
pub extern "C" fn exit(status: CInt) -> ! {
    unsafe { sys_exit(status) }
}


