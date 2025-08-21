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

#![allow(non_camel_case_types)]
use core::{fmt, ops};

/// 错误码类型 - 统一的错误处理系统
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct ErrorCode(pub i32);

impl ErrorCode {
    // 成功状态
    pub const SUCCESS: ErrorCode = ErrorCode(0);
    
    // 通用错误
    pub const EPERM: ErrorCode = ErrorCode(1);      // Operation not permitted
    pub const ENOENT: ErrorCode = ErrorCode(2);     // No such file or directory
    pub const ESRCH: ErrorCode = ErrorCode(3);      // No such process
    pub const EINTR: ErrorCode = ErrorCode(4);      // Interrupted system call
    pub const EIO: ErrorCode = ErrorCode(5);        // I/O error
    pub const ENXIO: ErrorCode = ErrorCode(6);      // No such device or address
    pub const E2BIG: ErrorCode = ErrorCode(7);      // Argument list too long
    pub const ENOEXEC: ErrorCode = ErrorCode(8);    // Exec format error
    pub const EBADF: ErrorCode = ErrorCode(9);     // Bad file number
    pub const ECHILD: ErrorCode = ErrorCode(10);   // No child processes
    pub const EAGAIN: ErrorCode = ErrorCode(11);   // Try again
    pub const ENOMEM: ErrorCode = ErrorCode(12);   // Out of memory
    pub const EACCES: ErrorCode = ErrorCode(13);   // Permission denied
    pub const EFAULT: ErrorCode = ErrorCode(14);   // Bad address
    pub const ENOTBLK: ErrorCode = ErrorCode(15);  // Block device required
    pub const EBUSY: ErrorCode = ErrorCode(16);   // Device or resource busy
    pub const EEXIST: ErrorCode = ErrorCode(17);  // File exists
    pub const EXDEV: ErrorCode = ErrorCode(18);   // Cross-device link
    pub const ENODEV: ErrorCode = ErrorCode(19);  // No such device
    pub const ENOTDIR: ErrorCode = ErrorCode(20); // Not a directory
    pub const EISDIR: ErrorCode = ErrorCode(21);  // Is a directory
    pub const EINVAL: ErrorCode = ErrorCode(22);  // Invalid argument
    pub const ENFILE: ErrorCode = ErrorCode(23);  // File table overflow
    pub const EMFILE: ErrorCode = ErrorCode(24);  // Too many open files
    pub const ENOTTY: ErrorCode = ErrorCode(25);  // Not a typewriter
    pub const ETXTBSY: ErrorCode = ErrorCode(26); // Text file busy
    pub const EFBIG: ErrorCode = ErrorCode(27);   // File too large
    pub const ENOSPC: ErrorCode = ErrorCode(28);  // No space left on device
    pub const ESPIPE: ErrorCode = ErrorCode(29);  // Illegal seek
    pub const EROFS: ErrorCode = ErrorCode(30);   // Read-only file system
    pub const EMLINK: ErrorCode = ErrorCode(31);  // Too many links
    pub const EPIPE: ErrorCode = ErrorCode(32);   // Broken pipe
    pub const EDOM: ErrorCode = ErrorCode(33);    // Math argument out of domain
    pub const ERANGE: ErrorCode = ErrorCode(34);  // Math result not representable
    
    // 网络相关错误
    pub const EDEADLK: ErrorCode = ErrorCode(35); // Resource deadlock would occur
    pub const ENAMETOOLONG: ErrorCode = ErrorCode(36); // File name too long
    pub const ENOLCK: ErrorCode = ErrorCode(37);  // No record locks available
    pub const ENOSYS: ErrorCode = ErrorCode(38);  // Function not implemented
    pub const ENOTEMPTY: ErrorCode = ErrorCode(39); // Directory not empty
    pub const ELOOP: ErrorCode = ErrorCode(40);   // Too many symbolic links
    pub const ENOMSG: ErrorCode = ErrorCode(42);  // No message of desired type
    pub const EIDRM: ErrorCode = ErrorCode(43);   // Identifier removed
    pub const ECHRNG: ErrorCode = ErrorCode(44);  // Channel number out of range
    pub const EL2NSYNC: ErrorCode = ErrorCode(45); // Level 2 not synchronized
    pub const EL3HLT: ErrorCode = ErrorCode(46);   // Level 3 halted
    pub const EL3RST: ErrorCode = ErrorCode(47);   // Level 3 reset
    pub const ELNRNG: ErrorCode = ErrorCode(48);   // Link number out of range
    pub const EUNATCH: ErrorCode = ErrorCode(49);  // Protocol driver not attached
    pub const ENOCSI: ErrorCode = ErrorCode(50);   // No CSI structure available
    pub const EL2HLT: ErrorCode = ErrorCode(51);   // Level 2 halted
    pub const EBADE: ErrorCode = ErrorCode(52);    // Invalid exchange
    pub const EBADR: ErrorCode = ErrorCode(53);    // Invalid request descriptor
    pub const EXFULL: ErrorCode = ErrorCode(54);   // Exchange full
    pub const ENOANO: ErrorCode = ErrorCode(55);   // No anode
    pub const EBADRQC: ErrorCode = ErrorCode(56);  // Invalid request code
    pub const EBADSLT: ErrorCode = ErrorCode(57);  // Invalid slot
    
    // 网络错误
    pub const EDEADLOCK: ErrorCode = ErrorCode(58); // File locking deadlock error
    pub const EBFONT: ErrorCode = ErrorCode(59);   // Bad font file format
    pub const ENOSTR: ErrorCode = ErrorCode(60);   // Device not a stream
    pub const ENODATA: ErrorCode = ErrorCode(61);  // No data available
    pub const ETIME: ErrorCode = ErrorCode(62);    // Timer expired
    pub const ENOSR: ErrorCode = ErrorCode(63);    // Out of streams resources
    pub const ENONET: ErrorCode = ErrorCode(64);   // Machine is not on the network
    pub const ENOPKG: ErrorCode = ErrorCode(65);   // Package not installed
    pub const EREMOTE: ErrorCode = ErrorCode(66);  // Object is remote
    pub const ENOLINK: ErrorCode = ErrorCode(67);  // Link has been severed
    pub const EADV: ErrorCode = ErrorCode(68);     // Advertise error
    pub const ESRMNT: ErrorCode = ErrorCode(69);   // Srmount error
    pub const ECOMM: ErrorCode = ErrorCode(70);    // Communication error on send
    pub const EPROTO: ErrorCode = ErrorCode(71);   // Protocol error
    pub const EMULTIHOP: ErrorCode = ErrorCode(72); // Multihop attempted
    pub const EDOTDOT: ErrorCode = ErrorCode(73);   // RFS specific error
    pub const EBADMSG: ErrorCode = ErrorCode(74);  // Not a data message
    pub const ENOTUNIQ: ErrorCode = ErrorCode(76); // Name not unique on network
    pub const EBADFD: ErrorCode = ErrorCode(77);   // File descriptor in bad state
    pub const EREMCHG: ErrorCode = ErrorCode(78);  // Remote address changed
    pub const ELIBACC: ErrorCode = ErrorCode(79);  // Can not access a needed shared library
    pub const ELIBBAD: ErrorCode = ErrorCode(80);  // Accessing a corrupted shared library
    pub const ELIBSCN: ErrorCode = ErrorCode(81);  // .lib section in a.out corrupted
    pub const ELIBMAX: ErrorCode = ErrorCode(82);  // Attempting to link in too many shared libraries
    pub const ELIBEXEC: ErrorCode = ErrorCode(83); // Cannot exec a shared library directly
    pub const EILSEQ: ErrorCode = ErrorCode(84);   // Illegal byte sequence
    pub const ERESTART: ErrorCode = ErrorCode(85); // Interrupted system call should be restarted
    pub const ESTRPIPE: ErrorCode = ErrorCode(86); // Streams pipe error
    pub const EUSERS: ErrorCode = ErrorCode(87);  // Too many users
    pub const ENOTSOCK: ErrorCode = ErrorCode(88); // Socket operation on non-socket
    pub const EDESTADDRREQ: ErrorCode = ErrorCode(89); // Destination address required
    pub const EMSGSIZE: ErrorCode = ErrorCode(90); // Message too long
    pub const EPROTOTYPE: ErrorCode = ErrorCode(91); // Protocol wrong type for socket
    pub const ENOPROTOOPT: ErrorCode = ErrorCode(92); // Protocol not available
    pub const EPROTONOSUPPORT: ErrorCode = ErrorCode(93); // Protocol not supported
    pub const ESOCKTNOSUPPORT: ErrorCode = ErrorCode(94); // Socket type not supported
    pub const EOPNOTSUPP: ErrorCode = ErrorCode(95); // Operation not supported on transport endpoint
    pub const EPFNOSUPPORT: ErrorCode = ErrorCode(96); // Protocol family not supported
    pub const EAFNOSUPPORT: ErrorCode = ErrorCode(97); // Address family not supported by protocol
    pub const EADDRINUSE: ErrorCode = ErrorCode(98); // Address already in use
    pub const EADDRNOTAVAIL: ErrorCode = ErrorCode(99); // Cannot assign requested address
    pub const ENETDOWN: ErrorCode = ErrorCode(100); // Network is down
    pub const ENETUNREACH: ErrorCode = ErrorCode(101); // Network is unreachable
    pub const ENETRESET: ErrorCode = ErrorCode(102); // Network dropped connection because of reset
    pub const ECONNABORTED: ErrorCode = ErrorCode(103); // Software caused connection abort
    pub const ECONNRESET: ErrorCode = ErrorCode(104); // Connection reset by peer
    pub const ENOBUFS: ErrorCode = ErrorCode(105); // No buffer space available
    pub const EISCONN: ErrorCode = ErrorCode(106); // Transport endpoint is already connected
    pub const ENOTCONN: ErrorCode = ErrorCode(107); // Transport endpoint is not connected
    pub const ESHUTDOWN: ErrorCode = ErrorCode(108); // Cannot send after transport endpoint shutdown
    pub const ETOOMANYREFS: ErrorCode = ErrorCode(109); // Too many references: cannot splice
    pub const ETIMEDOUT: ErrorCode = ErrorCode(110); // Connection timed out
    pub const ECONNREFUSED: ErrorCode = ErrorCode(111); // Connection refused
    pub const EHOSTDOWN: ErrorCode = ErrorCode(112); // Host is down
    pub const EHOSTUNREACH: ErrorCode = ErrorCode(113); // No route to host
    pub const EALREADY: ErrorCode = ErrorCode(114); // Operation already in progress
    pub const EINPROGRESS: ErrorCode = ErrorCode(115); // Operation now in progress
    pub const ESTALE: ErrorCode = ErrorCode(116); // Stale file handle
    pub const EUCLEAN: ErrorCode = ErrorCode(117); // Structure needs cleaning
    pub const ENOTNAM: ErrorCode = ErrorCode(118); // Not a XENIX named type file
    pub const ENAVAIL: ErrorCode = ErrorCode(119); // No XENIX semaphores available
    pub const EISNAM: ErrorCode = ErrorCode(120); // Is a named type file
    pub const EREMOTEIO: ErrorCode = ErrorCode(121); // Remote I/O error
    pub const EDQUOT: ErrorCode = ErrorCode(122); // Quota exceeded
    
    // 方法
    #[inline]
    pub const fn is_success(&self) -> bool {
        self.0 == 0
    }
    
    #[inline]
    pub const fn as_i32(&self) -> i32 {
        self.0
    }
    
    #[inline]
    pub const fn from_i32(code: i32) -> Self {
        Self(code)
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ErrorCode({})", self.0)
    }
}

/// 文件描述符 - 类型安全的句柄
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Handle(pub i32);

impl Handle {
    pub const INVALID: Handle = Handle(-1);
    pub const STDIN: Handle = Handle(0);
    pub const STDOUT: Handle = Handle(1);
    pub const STDERR: Handle = Handle(2);
    
    #[inline]
    pub const fn new(fd: i32) -> Self {
        Self(fd)
    }
    
    #[inline]
    pub const fn as_i32(&self) -> i32 {
        self.0
    }
    
    #[inline]
    pub const fn is_valid(&self) -> bool {
        self.0 >= 0
    }
    
    #[inline]
    pub const fn is_invalid(&self) -> bool {
        self.0 < 0
    }
}

impl fmt::Display for Handle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Handle({})", self.0)
    }
}

// ============================================================================
// 内存地址类型 - 物理地址和虚拟地址
// ============================================================================

/// 物理地址 - 表示真实的物理内存地址
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct PhysAddr(pub usize);

impl PhysAddr {
    #[inline]
    pub const fn new(addr: usize) -> Self {
        Self(addr)
    }
    
    #[inline]
    pub const fn as_usize(&self) -> usize {
        self.0
    }
    
    #[inline]
    pub const fn is_null(&self) -> bool {
        self.0 == 0
    }
    
    #[inline]
    pub const fn align_up(&self, align: usize) -> Self {
        Self((self.0 + align - 1) & !(align - 1))
    }
    
    #[inline]
    pub const fn align_down(&self, align: usize) -> Self {
        Self(self.0 & !(align - 1))
    }
    
    #[inline]
    pub const fn is_aligned(&self, align: usize) -> bool {
        self.0 & (align - 1) == 0
    }
}

impl fmt::Display for PhysAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PhysAddr(0x{:016x})", self.0)
    }
}

impl ops::Add<usize> for PhysAddr {
    type Output = Self;
    #[inline]
    fn add(self, rhs: usize) -> Self::Output {
        Self(self.0 + rhs)
    }
}

impl ops::Sub<usize> for PhysAddr {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: usize) -> Self::Output {
        Self(self.0 - rhs)
    }
}

/// 虚拟地址 - 表示进程虚拟地址空间的地址
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct VirtAddr(pub usize);

impl VirtAddr {
    #[inline]
    pub const fn new(addr: usize) -> Self {
        Self(addr)
    }
    
    #[inline]
    pub const fn as_usize(&self) -> usize {
        self.0
    }
    
    #[inline]
    pub const fn is_null(&self) -> bool {
        self.0 == 0
    }
    
    #[inline]
    pub const fn align_up(&self, align: usize) -> Self {
        Self((self.0 + align - 1) & !(align - 1))
    }
    
    #[inline]
    pub const fn align_down(&self, align: usize) -> Self {
        Self(self.0 & !(align - 1))
    }
    
    #[inline]
    pub const fn is_aligned(&self, align: usize) -> bool {
        self.0 & (align - 1) == 0
    }
    
    #[inline]
    pub const fn page_offset(&self) -> usize {
        self.0 & 0xFFF
    }
    
    #[inline]
    pub const fn page_number(&self) -> usize {
        self.0 >> 12
    }
}

impl fmt::Display for VirtAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VirtAddr(0x{:016x})", self.0)
    }
}

impl ops::Add<usize> for VirtAddr {
    type Output = Self;
    #[inline]
    fn add(self, rhs: usize) -> Self::Output {
        Self(self.0 + rhs)
    }
}

impl ops::Sub<usize> for VirtAddr {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: usize) -> Self::Output {
        Self(self.0 - rhs)
    }
}

// ============================================================================
// 时间类型 - 高精度时间表示
// ============================================================================

/// 纳秒时间戳 - 表示从某个基准开始的纳秒数
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct NanoTime(pub u64);

impl NanoTime {
    #[inline]
    pub const fn new(nanos: u64) -> Self {
        Self(nanos)
    }
    
    #[inline]
    pub const fn as_nanos(&self) -> u64 {
        self.0
    }
    
    #[inline]
    pub const fn as_micros(&self) -> u64 {
        self.0 / 1000
    }
    
    #[inline]
    pub const fn as_millis(&self) -> u64 {
        self.0 / 1_000_000
    }
    
    #[inline]
    pub const fn as_secs(&self) -> u64 {
        self.0 / 1_000_000_000
    }
    
    #[inline]
    pub const fn from_micros(micros: u64) -> Self {
        Self(micros * 1000)
    }
    
    #[inline]
    pub const fn from_millis(millis: u64) -> Self {
        Self(millis * 1_000_000)
    }
    
    #[inline]
    pub const fn from_secs(secs: u64) -> Self {
        Self(secs * 1_000_000_000)
    }
}

impl fmt::Display for NanoTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}ns", self.0)
    }
}

/// 微秒时间戳
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct MicroTime(pub u64);

impl MicroTime {
    #[inline]
    pub const fn new(micros: u64) -> Self {
        Self(micros)
    }
    
    #[inline]
    pub const fn as_micros(&self) -> u64 {
        self.0
    }
    
    #[inline]
    pub const fn as_millis(&self) -> u64 {
        self.0 / 1000
    }
    
    #[inline]
    pub const fn as_secs(&self) -> u64 {
        self.0 / 1_000_000
    }
}

impl fmt::Display for MicroTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}μs", self.0)
    }
}

/// 毫秒时间戳
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct MilliTime(pub u64);

impl MilliTime {
    #[inline]
    pub const fn new(millis: u64) -> Self {
        Self(millis)
    }
    
    #[inline]
    pub const fn as_millis(&self) -> u64 {
        self.0
    }
    
    #[inline]
    pub const fn as_secs(&self) -> u64 {
        self.0 / 1000
    }
}

impl fmt::Display for MilliTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}ms", self.0)
    }
}

// ============================================================================
// 结果类型 - 统一的错误处理
// ============================================================================

/// 系统结果类型 - 所有系统调用的统一返回类型
pub type SysResult<T> = Result<T, ErrorCode>;

/// 系统错误扩展trait
pub trait SysErrorExt {
    fn to_sys_error(&self) -> ErrorCode;
}

impl SysErrorExt for ErrorCode {
    #[inline]
    fn to_sys_error(&self) -> ErrorCode {
        *self
    }
}

// ============================================================================
// 工具类型 - 系统级工具类型
// ============================================================================

/// 字节缓冲区 - 安全的内存缓冲区表示
#[derive(Debug)]
pub struct ByteBuffer {
    ptr: *mut u8,
    len: usize,
    capacity: usize,
}

impl ByteBuffer {
    #[inline]
    pub unsafe fn from_raw_parts(ptr: *mut u8, len: usize, capacity: usize) -> Self {
        Self { ptr, len, capacity }
    }
    
    #[inline]
    pub fn as_ptr(&self) -> *const u8 {
        self.ptr
    }
    
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr
    }
    
    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }
    
    #[inline]
    pub fn capacity(&self) -> usize {
        self.capacity
    }
    
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

// ============================================================================
// 常量定义 - 系统级常量
// ============================================================================

/// 页面大小常量
pub const PAGE_SIZE: usize = 4096;
pub const PAGE_SHIFT: usize = 12;

/// 缓存行大小
pub const CACHE_LINE_SIZE: usize = 64;

/// 最大路径长度
pub const MAX_PATH_LEN: usize = 4096;

/// 最大文件名长度
pub const MAX_NAME_LEN: usize = 255;

// ============================================================================
// 宏定义 - 类型转换工具
// ============================================================================

/// 错误码检查宏
#[macro_export]
macro_rules! sys_try {
    ($expr:expr) => {
        match $expr {
            0 => Ok(()),
            err => Err($crate::types::ErrorCode::from_i32(err)),
        }
    };
    ($expr:expr, $ok:expr) => {
        match $expr {
            0 => Ok($ok),
            err => Err($crate::types::ErrorCode::from_i32(err)),
        }
    };
}

/// 安全转换宏
#[macro_export]
macro_rules! cast {
    ($expr:expr, $ty:ty) => {{
        let val = $expr;
        if val >= <$ty>::MIN as _ && val <= <$ty>::MAX as _ {
            Ok(val as $ty)
        } else {
            Err($crate::types::ErrorCode::ERANGE)
        }
    }};
}

// ============================================================================
// 测试模块
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_error_code() {
        assert!(ErrorCode::SUCCESS.is_success());
        assert!(!ErrorCode::ENOENT.is_success());
        assert_eq!(ErrorCode::ENOENT.as_i32(), 2);
    }
    
    #[test]
    fn test_handle() {
        assert!(Handle::STDOUT.is_valid());
        assert!(!Handle::INVALID.is_valid());
        assert_eq!(Handle::STDIN.as_i32(), 0);
    }
    
    #[test]
    fn test_time_types() {
        let nano = NanoTime::from_secs(1);
        assert_eq!(nano.as_secs(), 1);
        assert_eq!(nano.as_millis(), 1000);
        assert_eq!(nano.as_micros(), 1_000_000);
        assert_eq!(nano.as_nanos(), 1_000_000_000);
    }
    
    #[test]
    fn test_address_types() {
        let addr = VirtAddr::new(0x1234);
        assert_eq!(addr.page_offset(), 0x234);
        assert_eq!(addr.page_number(), 0x1);
        
        let aligned = addr.align_up(0x1000);
        assert_eq!(aligned.as_usize(), 0x2000);
    }
}

// 重新导出sys::types中的类型
pub use crate::sys::types::*;