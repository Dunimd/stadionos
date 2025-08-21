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

/// 信号类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Signal {
    SIGHUP = 1,     // 挂起
    SIGINT = 2,     // 中断 (Ctrl+C)
    SIGQUIT = 3,    // 退出
    SIGILL = 4,     // 非法指令
    SIGTRAP = 5,    // 跟踪陷阱
    SIGABRT = 6,    // 异常终止
    SIGBUS = 7,     // 总线错误
    SIGFPE = 8,     // 浮点异常
    SIGKILL = 9,    // 杀死进程
    SIGUSR1 = 10,   // 用户定义信号1
    SIGSEGV = 11,   // 段错误
    SIGUSR2 = 12,   // 用户定义信号2
    SIGPIPE = 13,   // 管道破裂
    SIGALRM = 14,   // 闹钟
    SIGTERM = 15,   // 终止
    SIGCHLD = 17,   // 子进程状态改变
    SIGCONT = 18,   // 继续执行
    SIGSTOP = 19,   // 停止进程
    SIGTSTP = 20,   // 终端停止
    SIGTTIN = 21,   // 后台读TTY
    SIGTTOU = 22,   // 后台写TTY
    SIGURG = 23,    // 紧急情况
    SIGXCPU = 24,   // CPU时间限制
    SIGXFSZ = 25,   // 文件大小限制
    SIGVTALRM = 26, // 虚拟闹钟
    SIGPROF = 27,   // 性能分析闹钟
    SIGWINCH = 28,  // 窗口大小改变
    SIGIO = 29,     // I/O可能
    SIGPWR = 30,    // 电源故障
    SIGSYS = 31,    // 系统调用错误
}

impl Signal {
    pub fn from_raw(value: i32) -> Option<Self> {
        match value {
            1 => Some(Signal::SIGHUP),
            2 => Some(Signal::SIGINT),
            3 => Some(Signal::SIGQUIT),
            4 => Some(Signal::SIGILL),
            5 => Some(Signal::SIGTRAP),
            6 => Some(Signal::SIGABRT),
            7 => Some(Signal::SIGBUS),
            8 => Some(Signal::SIGFPE),
            9 => Some(Signal::SIGKILL),
            10 => Some(Signal::SIGUSR1),
            11 => Some(Signal::SIGSEGV),
            12 => Some(Signal::SIGUSR2),
            13 => Some(Signal::SIGPIPE),
            14 => Some(Signal::SIGALRM),
            15 => Some(Signal::SIGTERM),
            17 => Some(Signal::SIGCHLD),
            18 => Some(Signal::SIGCONT),
            19 => Some(Signal::SIGSTOP),
            20 => Some(Signal::SIGTSTP),
            21 => Some(Signal::SIGTTIN),
            22 => Some(Signal::SIGTTOU),
            23 => Some(Signal::SIGURG),
            24 => Some(Signal::SIGXCPU),
            25 => Some(Signal::SIGXFSZ),
            26 => Some(Signal::SIGVTALRM),
            27 => Some(Signal::SIGPROF),
            28 => Some(Signal::SIGWINCH),
            29 => Some(Signal::SIGIO),
            30 => Some(Signal::SIGPWR),
            31 => Some(Signal::SIGSYS),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Signal::SIGHUP => "SIGHUP",
            Signal::SIGINT => "SIGINT",
            Signal::SIGQUIT => "SIGQUIT",
            Signal::SIGILL => "SIGILL",
            Signal::SIGTRAP => "SIGTRAP",
            Signal::SIGABRT => "SIGABRT",
            Signal::SIGBUS => "SIGBUS",
            Signal::SIGFPE => "SIGFPE",
            Signal::SIGKILL => "SIGKILL",
            Signal::SIGUSR1 => "SIGUSR1",
            Signal::SIGSEGV => "SIGSEGV",
            Signal::SIGUSR2 => "SIGUSR2",
            Signal::SIGPIPE => "SIGPIPE",
            Signal::SIGALRM => "SIGALRM",
            Signal::SIGTERM => "SIGTERM",
            Signal::SIGCHLD => "SIGCHLD",
            Signal::SIGCONT => "SIGCONT",
            Signal::SIGSTOP => "SIGSTOP",
            Signal::SIGTSTP => "SIGTSTP",
            Signal::SIGTTIN => "SIGTTIN",
            Signal::SIGTTOU => "SIGTTOU",
            Signal::SIGURG => "SIGURG",
            Signal::SIGXCPU => "SIGXCPU",
            Signal::SIGXFSZ => "SIGXFSZ",
            Signal::SIGVTALRM => "SIGVTALRM",
            Signal::SIGPROF => "SIGPROF",
            Signal::SIGWINCH => "SIGWINCH",
            Signal::SIGIO => "SIGIO",
            Signal::SIGPWR => "SIGPWR",
            Signal::SIGSYS => "SIGSYS",
        }
    }
}

/// 信号处理动作
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SigAction {
    pub sa_handler: extern "C" fn(i32),
    pub sa_flags: u64,
    pub sa_mask: u64,
}

impl SigAction {
    pub const fn new(handler: extern "C" fn(i32)) -> Self {
        SigAction {
            sa_handler: handler,
            sa_flags: 0,
            sa_mask: 0,
        }
    }

    pub const fn default() -> Self {
        SigAction {
            sa_handler: SIG_DFL,
            sa_flags: 0,
            sa_mask: 0,
        }
    }

    pub const fn ignore() -> Self {
        SigAction {
            sa_handler: SIG_IGN,
            sa_flags: 0,
            sa_mask: 0,
        }
    }
}

/// 信号处理标志
pub struct SigFlags;

impl SigFlags {
    pub const SA_NOCLDSTOP: u64 = 0x00000001;
    pub const SA_NOCLDWAIT: u64 = 0x00000002;
    pub const SA_SIGINFO: u64 = 0x00000004;
    pub const SA_ONSTACK: u64 = 0x08000000;
    pub const SA_RESTART: u64 = 0x10000000;
    pub const SA_NODEFER: u64 = 0x40000000;
    pub const SA_RESETHAND: u64 = 0x80000000;
}

/// 信号工具类
pub struct SignalManager;

impl SignalManager {
    /// 发送信号给进程
    pub fn send_signal(pid: i32, signal: Signal) -> Result<(), i32> {
        let result = unsafe {
            crate::sys::syscall::sys_kill(pid, signal as i32)
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }

    /// 发送信号给进程组
    pub fn send_signal_group(pgid: i32, signal: Signal) -> Result<(), i32> {
        Self::send_signal(-pgid, signal)
    }

    /// 设置信号处理动作
    #[allow(invalid_value)]
    pub fn set_signal_handler(signal: Signal, action: &SigAction) -> Result<(), i32> {
        let mut sys_action = core::mem::MaybeUninit::<crate::sys::types::sigaction>::uninit();
        let sys_action_ptr = sys_action.as_mut_ptr();
        
        unsafe {
            (*sys_action_ptr).sa_handler = action.sa_handler;
            (*sys_action_ptr).sa_flags = action.sa_flags;
            (*sys_action_ptr).sa_restorer = core::mem::transmute(0usize);
            (*sys_action_ptr).sa_mask = action.sa_mask;
        }
        
        let result = unsafe {
            crate::sys::syscall::sys_sigaction(
                signal as i32,
                sys_action.as_ptr(),
                core::ptr::null_mut(),
            )
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }

    /// 阻塞信号
    pub fn block_signals(signals: &[Signal]) -> Result<u64, i32> {
        let mut mask = 0u64;
        for &sig in signals {
            mask |= 1 << (sig as i32);
        }
        
        let old_mask = unsafe {
            crate::sys::syscall::sigprocmask(0, &mask as *const u64, core::ptr::null_mut())
        };
        
        if old_mask >= 0 {
            Ok(old_mask as u64)
        } else {
            Err(old_mask)
        }
    }

    /// 解除信号阻塞
    pub fn unblock_signals(signals: &[Signal]) -> Result<u64, i32> {
        let mut mask = 0u64;
        for &sig in signals {
            mask |= 1 << (sig as i32);
        }
        
        let old_mask = unsafe {
            crate::sys::syscall::sigprocmask(1, &mask as *const u64, core::ptr::null_mut())
        };
        
        if old_mask >= 0 {
            Ok(old_mask as u64)
        } else {
            Err(old_mask)
        }
    }

    /// 等待信号
    pub fn wait_signal(signal: Signal) -> Result<(), i32> {
        let mut set = 0u64;
        set |= 1 << (signal as i32);
        
        let result = unsafe {
            crate::sys::syscall::sys_sigsuspend(&set as *const u64)
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }

    /// 检查信号是否挂起
    pub fn is_signal_pending(signal: Signal) -> Result<bool, i32> {
        let mut set = 0u64;
        let result = unsafe {
            crate::sys::syscall::sys_sigpending(&mut set as *mut u64)
        };
        
        if result == 0 {
            Ok((set & (1 << (signal as i32))) != 0)
        } else {
            Err(result)
        }
    }
}

/// 信号处理函数类型
pub type SignalHandler = extern "C" fn(i32);

/// 默认信号处理函数
pub extern "C" fn sig_dfl_handler(_: i32) {}

/// 忽略信号处理函数
pub extern "C" fn sig_ign_handler(_: i32) {}

/// 默认信号处理
pub const SIG_DFL: extern "C" fn(i32) = sig_dfl_handler;

/// 忽略信号处理
pub const SIG_IGN: extern "C" fn(i32) = sig_ign_handler;

// C兼容的信号API
#[no_mangle]
pub extern "C" fn stadion_signal(signal: i32, handler: extern "C" fn(i32)) -> extern "C" fn(i32) {
    let old_action = unsafe {
        crate::sys::syscall::sys_signal(signal, handler)
    };
    
    if old_action as usize == SIG_DFL as usize {
        SIG_DFL
    } else if old_action as usize == SIG_IGN as usize {
        SIG_IGN
    } else {
        old_action
    }
}

#[no_mangle]
pub extern "C" fn stadion_kill(pid: i32, sig: i32) -> i32 {
    if let Some(signal) = Signal::from_raw(sig) {
        match SignalManager::send_signal(pid, signal) {
            Ok(_) => 0,
            Err(e) => e,
        }
    } else {
        -1
    }
}

#[no_mangle]
pub extern "C" fn stadion_raise(sig: i32) -> i32 {
    let pid = unsafe { crate::sys::syscall::sys_getpid() };
    stadion_kill(pid, sig)
}