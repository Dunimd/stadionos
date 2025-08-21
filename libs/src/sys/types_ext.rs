/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

use core::fmt;
use core::ops::{Add, Sub};

/// 虚拟地址类型 - 用户态虚拟内存地址
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct VirtAddr(pub usize);

impl VirtAddr {
    /// 创建新的虚拟地址
    #[inline]
    pub const fn new(addr: usize) -> Self {
        Self(addr)
    }

    /// 获取地址值
    #[inline]
    pub const fn get(&self) -> usize {
        self.0
    }

    /// 检查地址是否对齐
    #[inline]
    pub const fn is_aligned_to(&self, align: usize) -> bool {
        self.0 % align == 0
    }

    /// 地址对齐
    #[inline]
    pub const fn align_up(&self, align: usize) -> Self {
        Self((self.0 + align - 1) & !(align - 1))
    }

    /// 地址向下对齐
    #[inline]
    pub const fn align_down(&self, align: usize) -> Self {
        Self(self.0 & !(align - 1))
    }

    /// 转换为指针
    #[inline]
    pub const fn as_ptr<T>(&self) -> *const T {
        self.0 as *const T
    }

    /// 转换为可变指针
    #[inline]
    pub const fn as_mut_ptr<T>(&self) -> *mut T {
        self.0 as *mut T
    }
}

impl fmt::Display for VirtAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "0x{:016x}", self.0)
    }
}

impl Add<usize> for VirtAddr {
    type Output = Self;
    #[inline]
    fn add(self, rhs: usize) -> Self::Output {
        Self(self.0 + rhs)
    }
}

impl Sub<usize> for VirtAddr {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: usize) -> Self::Output {
        Self(self.0 - rhs)
    }
}

/// 纳秒时间戳类型 - 高精度时间测量
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct NanoTime(pub u64);

impl NanoTime {
    /// 创建新的纳秒时间戳
    #[inline]
    pub const fn new(nanos: u64) -> Self {
        Self(nanos)
    }

    /// 获取纳秒值
    #[inline]
    pub const fn as_nanos(&self) -> u64 {
        self.0
    }

    /// 转换为微秒
    #[inline]
    pub const fn as_micros(&self) -> u64 {
        self.0 / 1000
    }

    /// 转换为毫秒
    #[inline]
    pub const fn as_millis(&self) -> u64 {
        self.0 / 1_000_000
    }

    /// 转换为秒
    #[inline]
    pub const fn as_secs(&self) -> u64 {
        self.0 / 1_000_000_000
    }

    /// 转换为Duration
    #[inline]
    pub fn duration(&self) -> core::time::Duration {
        core::time::Duration::from_nanos(self.0)
    }
}

impl fmt::Display for NanoTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 < 1000 {
            write!(f, "{}ns", self.0)
        } else if self.0 < 1_000_000 {
            write!(f, "{:.2}μs", self.0 as f64 / 1000.0)
        } else if self.0 < 1_000_000_000 {
            write!(f, "{:.2}ms", self.0 as f64 / 1_000_000.0)
        } else {
            write!(f, "{:.2}s", self.0 as f64 / 1_000_000_000.0)
        }
    }
}

impl Add<NanoTime> for NanoTime {
    type Output = Self;
    #[inline]
    fn add(self, rhs: NanoTime) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl Sub<NanoTime> for NanoTime {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: NanoTime) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

/// 用户ID类型 - 系统用户标识
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct UserId(pub u32);

impl UserId {
    /// 创建新的用户ID
    #[inline]
    pub const fn new(uid: u32) -> Self {
        Self(uid)
    }

    /// 获取用户ID值
    #[inline]
    pub const fn get(&self) -> u32 {
        self.0
    }

    /// 检查是否为root用户
    #[inline]
    pub const fn is_root(&self) -> bool {
        self.0 == 0
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 组ID类型 - 系统组标识
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct GroupId(pub u32);

impl GroupId {
    /// 创建新的组ID
    #[inline]
    pub const fn new(gid: u32) -> Self {
        Self(gid)
    }

    /// 获取组ID值
    #[inline]
    pub const fn get(&self) -> u32 {
        self.0
    }
}

impl fmt::Display for GroupId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 文件权限模式类型 - Unix风格的文件权限
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct FileMode(pub u32);

impl FileMode {
    /// 创建新的文件模式
    #[inline]
    pub const fn new(mode: u32) -> Self {
        Self(mode & 0o7777)
    }

    /// 获取模式值
    #[inline]
    pub const fn get(&self) -> u32 {
        self.0
    }

    /// 检查是否为目录
    #[inline]
    pub const fn is_dir(&self) -> bool {
        (self.0 & 0o170000) == 0o040000
    }

    /// 检查是否为普通文件
    #[inline]
    pub const fn is_file(&self) -> bool {
        (self.0 & 0o170000) == 0o100000
    }

    /// 检查是否为符号链接
    #[inline]
    pub const fn is_symlink(&self) -> bool {
        (self.0 & 0o170000) == 0o120000
    }

    /// 检查所有者读权限
    #[inline]
    pub const fn owner_read(&self) -> bool {
        (self.0 & 0o0400) != 0
    }

    /// 检查所有者写权限
    #[inline]
    pub const fn owner_write(&self) -> bool {
        (self.0 & 0o0200) != 0
    }

    /// 检查所有者执行权限
    #[inline]
    pub const fn owner_execute(&self) -> bool {
        (self.0 & 0o0100) != 0
    }

    /// 检查组读权限
    #[inline]
    pub const fn group_read(&self) -> bool {
        (self.0 & 0o0040) != 0
    }

    /// 检查组写权限
    #[inline]
    pub const fn group_write(&self) -> bool {
        (self.0 & 0o0020) != 0
    }

    /// 检查组执行权限
    #[inline]
    pub const fn group_execute(&self) -> bool {
        (self.0 & 0o0010) != 0
    }

    /// 检查其他读权限
    #[inline]
    pub const fn other_read(&self) -> bool {
        (self.0 & 0o0004) != 0
    }

    /// 检查其他写权限
    #[inline]
    pub const fn other_write(&self) -> bool {
        (self.0 & 0o0002) != 0
    }

    /// 检查其他执行权限
    #[inline]
    pub const fn other_execute(&self) -> bool {
        (self.0 & 0o0001) != 0
    }

    /// 创建目录权限模式
    #[inline]
    pub const fn dir() -> Self {
        Self(0o755)
    }

    /// 创建文件权限模式
    #[inline]
    pub const fn file() -> Self {
        Self(0o644)
    }

    /// 创建可执行文件权限模式
    #[inline]
    pub const fn executable() -> Self {
        Self(0o755)
    }
}

impl fmt::Display for FileMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04o}", self.0)
    }
}

/// 进程ID类型 - 系统进程标识
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct ProcessId(pub i32);

impl ProcessId {
    /// 创建新的进程ID
    #[inline]
    pub const fn new(pid: i32) -> Self {
        Self(pid)
    }

    /// 获取进程ID值
    #[inline]
    pub const fn get(&self) -> i32 {
        self.0
    }

    /// 检查是否为有效进程ID
    #[inline]
    pub const fn is_valid(&self) -> bool {
        self.0 > 0
    }
}

impl fmt::Display for ProcessId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 线程ID类型 - 系统线程标识
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct ThreadId(pub i32);

impl ThreadId {
    /// 创建新的线程ID
    #[inline]
    pub const fn new(tid: i32) -> Self {
        Self(tid)
    }

    /// 获取线程ID值
    #[inline]
    pub const fn get(&self) -> i32 {
        self.0
    }

    /// 检查是否为有效线程ID
    #[inline]
    pub const fn is_valid(&self) -> bool {
        self.0 > 0
    }
}

impl fmt::Display for ThreadId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 句柄类型 - 系统资源句柄
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Handle(pub i32);

impl Handle {
    /// 创建新的句柄
    #[inline]
    pub const fn new(handle: i32) -> Self {
        Self(handle)
    }

    /// 获取句柄值
    #[inline]
    pub const fn get(&self) -> i32 {
        self.0
    }

    /// 检查是否为有效句柄
    #[inline]
    pub const fn is_valid(&self) -> bool {
        self.0 >= 0
    }

    /// 无效句柄
    #[inline]
    pub const fn invalid() -> Self {
        Self(-1)
    }
}

impl fmt::Display for Handle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 信号类型 - Unix信号
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum Signal {
    SIGHUP = 1,
    SIGINT = 2,
    SIGQUIT = 3,
    SIGILL = 4,
    SIGTRAP = 5,
    SIGABRT = 6,
    SIGBUS = 7,
    SIGFPE = 8,
    SIGKILL = 9,
    SIGUSR1 = 10,
    SIGSEGV = 11,
    SIGUSR2 = 12,
    SIGPIPE = 13,
    SIGALRM = 14,
    SIGTERM = 15,
    SIGCHLD = 17,
    SIGCONT = 18,
    SIGSTOP = 19,
    SIGTSTP = 20,
    SIGTTIN = 21,
    SIGTTOU = 22,
    SIGURG = 23,
    SIGXCPU = 24,
    SIGXFSZ = 25,
    SIGVTALRM = 26,
    SIGPROF = 27,
    SIGWINCH = 28,
    SIGIO = 29,
    SIGPWR = 30,
    SIGSYS = 31,
}

impl Signal {
    /// 检查是否为有效信号
    pub const fn is_valid(signum: i32) -> bool {
        signum >= 1 && signum <= 31
    }

    /// 从数值获取信号
    pub const fn from_raw(signum: i32) -> Option<Self> {
        match signum {
            1 => Some(Self::SIGHUP),
            2 => Some(Self::SIGINT),
            3 => Some(Self::SIGQUIT),
            4 => Some(Self::SIGILL),
            5 => Some(Self::SIGTRAP),
            6 => Some(Self::SIGABRT),
            7 => Some(Self::SIGBUS),
            8 => Some(Self::SIGFPE),
            9 => Some(Self::SIGKILL),
            10 => Some(Self::SIGUSR1),
            11 => Some(Self::SIGSEGV),
            12 => Some(Self::SIGUSR2),
            13 => Some(Self::SIGPIPE),
            14 => Some(Self::SIGALRM),
            15 => Some(Self::SIGTERM),
            17 => Some(Self::SIGCHLD),
            18 => Some(Self::SIGCONT),
            19 => Some(Self::SIGSTOP),
            20 => Some(Self::SIGTSTP),
            21 => Some(Self::SIGTTIN),
            22 => Some(Self::SIGTTOU),
            23 => Some(Self::SIGURG),
            24 => Some(Self::SIGXCPU),
            25 => Some(Self::SIGXFSZ),
            26 => Some(Self::SIGVTALRM),
            27 => Some(Self::SIGPROF),
            28 => Some(Self::SIGWINCH),
            29 => Some(Self::SIGIO),
            30 => Some(Self::SIGPWR),
            31 => Some(Self::SIGSYS),
            _ => None,
        }
    }
}

impl fmt::Display for Signal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::SIGHUP => "SIGHUP",
            Self::SIGINT => "SIGINT",
            Self::SIGQUIT => "SIGQUIT",
            Self::SIGILL => "SIGILL",
            Self::SIGTRAP => "SIGTRAP",
            Self::SIGABRT => "SIGABRT",
            Self::SIGBUS => "SIGBUS",
            Self::SIGFPE => "SIGFPE",
            Self::SIGKILL => "SIGKILL",
            Self::SIGUSR1 => "SIGUSR1",
            Self::SIGSEGV => "SIGSEGV",
            Self::SIGUSR2 => "SIGUSR2",
            Self::SIGPIPE => "SIGPIPE",
            Self::SIGALRM => "SIGALRM",
            Self::SIGTERM => "SIGTERM",
            Self::SIGCHLD => "SIGCHLD",
            Self::SIGCONT => "SIGCONT",
            Self::SIGSTOP => "SIGSTOP",
            Self::SIGTSTP => "SIGTSTP",
            Self::SIGTTIN => "SIGTTIN",
            Self::SIGTTOU => "SIGTTOU",
            Self::SIGURG => "SIGURG",
            Self::SIGXCPU => "SIGXCPU",
            Self::SIGXFSZ => "SIGXFSZ",
            Self::SIGVTALRM => "SIGVTALRM",
            Self::SIGPROF => "SIGPROF",
            Self::SIGWINCH => "SIGWINCH",
            Self::SIGIO => "SIGIO",
            Self::SIGPWR => "SIGPWR",
            Self::SIGSYS => "SIGSYS",
        };
        write!(f, "{}", name)
    }
}