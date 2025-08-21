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

use crate::sys::types::CInt;

/// 系统错误码枚举
///
/// 基于POSIX错误码标准，提供统一的错误处理接口
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ErrorCode {
    /// 成功
    Success = 0,
    /// 操作不被允许
    EPERM = 1,
    /// 没有这样的文件或目录
    ENOENT = 2,
    /// 没有这样的进程
    ESRCH = 3,
    /// 中断的系统调用
    EINTR = 4,
    /// I/O错误
    EIO = 5,
    /// 没有这样的设备或地址
    ENXIO = 6,
    /// 参数列表太长
    E2BIG = 7,
    /// 可执行文件格式错误
    ENOEXEC = 8,
    /// 错误的文件描述符
    EBADF = 9,
    /// 没有子进程
    ECHILD = 10,
    /// 资源暂时不可用
    EAGAIN = 11,
    /// 内存不足
    ENOMEM = 12,
    /// 权限被拒绝
    EACCES = 13,
    /// 错误的地址
    EFAULT = 14,
    /// 块设备要求
    ENOTBLK = 15,
    /// 设备或资源忙
    EBUSY = 16,
    /// 文件已存在
    EEXIST = 17,
    /// 交叉设备链接
    EXDEV = 18,
    /// 没有这样的设备
    ENODEV = 19,
    /// 不是目录
    ENOTDIR = 20,
    /// 是目录
    EISDIR = 21,
    /// 参数无效
    EINVAL = 22,
    /// 文件表溢出
    ENFILE = 23,
    /// 打开文件过多
    EMFILE = 24,
    /// 不是字符设备
    ENOTTY = 25,
    /// 文本文件忙
    ETXTBSY = 26,
    /// 文件太大
    EFBIG = 27,
    /// 设备上没有剩余空间
    ENOSPC = 28,
    /// 查找不允许
    ESPIPE = 29,
    /// 只读文件系统
    EROFS = 30,
    /// 链接太多
    EMLINK = 31,
    /// 管道损坏
    EPIPE = 32,
    /// 数值参数超出范围
    ERANGE = 34,
    /// 数学结果不可表示
    EDOM = 33,
    /// 资源死锁避免
    EDEADLK = 35,
    /// 文件名太长
    ENAMETOOLONG = 36,
    /// 没有锁可用
    ENOLCK = 37,
    /// 功能未实现
    ENOSYS = 38,
    /// 目录非空
    ENOTEMPTY = 39,
    /// 数值参数非法
    ELOOP = 40,
    /// 协议错误
    EPROTO = 71,
    /// 多跳尝试
    EMULTIHOP = 72,
    /// 链路已切断
    ENOLINK = 67,
    /// 值太大
    EOVERFLOW = 75,
    /// 非法字节序列
    EILSEQ = 84,
    /// 名称解析临时失败
    ERESTART = 85,
    /// 流管道错误
    ESTRPIPE = 86,
    /// 用户配额超出
    EUSERS = 87,
    /// 不是套接字
    ENOTSOCK = 88,
    /// 目标已存在
    EDESTADDRREQ = 89,
    /// 消息太长
    EMSGSIZE = 90,
    /// 协议不可用
    ENOPROTOOPT = 92,
    /// 协议类型错误
    EPROTONOSUPPORT = 93,
    /// 套接字类型不支持
    ESOCKTNOSUPPORT = 94,
    /// 操作不支持
    EOPNOTSUPP = 95,

    /// 协议族不支持
    EPFNOSUPPORT = 96,
    /// 地址族不支持
    EAFNOSUPPORT = 97,
    /// 地址已被使用
    EADDRINUSE = 98,
    /// 无法分配请求的地址
    EADDRNOTAVAIL = 99,
    /// 网络已关闭
    ENETDOWN = 100,
    /// 网络不可达
    ENETUNREACH = 101,
    /// 网络重置
    ENETRESET = 102,
    /// 连接被软件中断
    ECONNABORTED = 103,
    /// 连接被对等方重置
    ECONNRESET = 104,
    /// 没有可用的缓冲区空间
    ENOBUFS = 105,
    /// 传输端点已连接
    EISCONN = 106,
    /// 传输端点未连接
    ENOTCONN = 107,
    /// 无法发送，传输端点已关闭
    ESHUTDOWN = 108,
    /// 太多引用，无法拼接
    ETOOMANYREFS = 109,
    /// 连接超时
    ETIMEDOUT = 110,
    /// 连接被拒绝
    ECONNREFUSED = 111,
    /// 主机已关闭
    EHOSTDOWN = 112,
    /// 没有路由到主机
    EHOSTUNREACH = 113,
    /// 操作已在进行中
    EALREADY = 114,
    /// 操作正在进行中
    EINPROGRESS = 115,
    /// 陈旧文件句柄
    ESTALE = 116,
    /// 结构需要清理
    EUCLEAN = 117,
    /// 不是XENIX命名类型文件
    ENOTNAM = 118,
    /// 远程I/O错误
    EREMOTEIO = 121,
    /// 超出配额
    EDQUOT = 122,
    /// 无介质
    ENOMEDIUM = 123,
    /// 介质类型错误
    EMEDIUMTYPE = 124,
    /// 操作取消
    ECANCELED = 125,
    /// 所需键不可用
    ENOKEY = 126,
    /// 键已过期
    EKEYEXPIRED = 127,
    /// 键已被撤销
    EKEYREVOKED = 128,
    /// 键被服务拒绝
    EKEYREJECTED = 129,
    /// 拥有者已死
    EOWNERDEAD = 130,
    /// 状态不可恢复
    ENOTRECOVERABLE = 131,
    /// 操作不允许
    ERFKILL = 132,
    /// 硬件错误
    EHWPOISON = 133,
}

impl ErrorCode {
    /// 从原始错误码创建ErrorCode
    #[inline]
    pub fn from(code: CInt) -> Self {
        match code {
            0 => ErrorCode::Success,
            1 => ErrorCode::EPERM,
            2 => ErrorCode::ENOENT,
            3 => ErrorCode::ESRCH,
            4 => ErrorCode::EINTR,
            5 => ErrorCode::EIO,
            6 => ErrorCode::ENXIO,
            7 => ErrorCode::E2BIG,
            8 => ErrorCode::ENOEXEC,
            9 => ErrorCode::EBADF,
            10 => ErrorCode::ECHILD,
            11 => ErrorCode::EAGAIN,
            12 => ErrorCode::ENOMEM,
            13 => ErrorCode::EACCES,
            14 => ErrorCode::EFAULT,
            15 => ErrorCode::ENOTBLK,
            16 => ErrorCode::EBUSY,
            17 => ErrorCode::EEXIST,
            18 => ErrorCode::EXDEV,
            19 => ErrorCode::ENODEV,
            20 => ErrorCode::ENOTDIR,
            21 => ErrorCode::EISDIR,
            22 => ErrorCode::EINVAL,
            23 => ErrorCode::ENFILE,
            24 => ErrorCode::EMFILE,
            25 => ErrorCode::ENOTTY,
            26 => ErrorCode::ETXTBSY,
            27 => ErrorCode::EFBIG,
            28 => ErrorCode::ENOSPC,
            29 => ErrorCode::ESPIPE,
            30 => ErrorCode::EROFS,
            31 => ErrorCode::EMLINK,
            32 => ErrorCode::EPIPE,
            33 => ErrorCode::EDOM,
            34 => ErrorCode::ERANGE,
            35 => ErrorCode::EDEADLK,
            36 => ErrorCode::ENAMETOOLONG,
            37 => ErrorCode::ENOLCK,
            38 => ErrorCode::ENOSYS,
            39 => ErrorCode::ENOTEMPTY,
            40 => ErrorCode::ELOOP,
            67 => ErrorCode::ENOLINK,
            71 => ErrorCode::EPROTO,
            72 => ErrorCode::EMULTIHOP,
            75 => ErrorCode::EOVERFLOW,
            84 => ErrorCode::EILSEQ,
            85 => ErrorCode::ERESTART,
            86 => ErrorCode::ESTRPIPE,
            87 => ErrorCode::EUSERS,
            88 => ErrorCode::ENOTSOCK,
            89 => ErrorCode::EDESTADDRREQ,
            90 => ErrorCode::EMSGSIZE,
            92 => ErrorCode::ENOPROTOOPT,
            93 => ErrorCode::EPROTONOSUPPORT,
            94 => ErrorCode::ESOCKTNOSUPPORT,
            95 => ErrorCode::EOPNOTSUPP,
            96 => ErrorCode::EPFNOSUPPORT,
            97 => ErrorCode::EAFNOSUPPORT,
            98 => ErrorCode::EADDRINUSE,
            99 => ErrorCode::EADDRNOTAVAIL,
            100 => ErrorCode::ENETDOWN,
            101 => ErrorCode::ENETUNREACH,
            102 => ErrorCode::ENETRESET,
            103 => ErrorCode::ECONNABORTED,
            104 => ErrorCode::ECONNRESET,
            105 => ErrorCode::ENOBUFS,
            106 => ErrorCode::EISCONN,
            107 => ErrorCode::ENOTCONN,
            108 => ErrorCode::ESHUTDOWN,
            109 => ErrorCode::ETOOMANYREFS,
            110 => ErrorCode::ETIMEDOUT,
            111 => ErrorCode::ECONNREFUSED,
            112 => ErrorCode::EHOSTDOWN,
            113 => ErrorCode::EHOSTUNREACH,
            114 => ErrorCode::EALREADY,
            115 => ErrorCode::EINPROGRESS,
            116 => ErrorCode::ESTALE,
            117 => ErrorCode::EUCLEAN,
            118 => ErrorCode::ENOTNAM,
            121 => ErrorCode::EREMOTEIO,
            122 => ErrorCode::EDQUOT,
            123 => ErrorCode::ENOMEDIUM,
            124 => ErrorCode::EMEDIUMTYPE,
            125 => ErrorCode::ECANCELED,
            126 => ErrorCode::ENOKEY,
            127 => ErrorCode::EKEYEXPIRED,
            128 => ErrorCode::EKEYREVOKED,
            129 => ErrorCode::EKEYREJECTED,
            130 => ErrorCode::EOWNERDEAD,
            131 => ErrorCode::ENOTRECOVERABLE,
            132 => ErrorCode::ERFKILL,
            133 => ErrorCode::EHWPOISON,
            _ => ErrorCode::EINVAL, // 未知错误码默认映射为EINVAL
        }
    }

    /// 获取原始错误码值
    #[inline]
    pub fn as_i32(self) -> CInt {
        self as CInt
    }

    /// 获取错误描述
    pub fn description(&self) -> &'static str {
        match self {
            ErrorCode::Success => "Success",
            ErrorCode::EPERM => "Operation not permitted",
            ErrorCode::ENOENT => "No such file or directory",
            ErrorCode::ESRCH => "No such process",
            ErrorCode::EINTR => "Interrupted system call",
            ErrorCode::EIO => "I/O error",
            ErrorCode::ENXIO => "No such device or address",
            ErrorCode::E2BIG => "Argument list too long",
            ErrorCode::ENOEXEC => "Exec format error",
            ErrorCode::EBADF => "Bad file descriptor",
            ErrorCode::ECHILD => "No child processes",
            ErrorCode::EAGAIN => "Resource temporarily unavailable",
            ErrorCode::ENOMEM => "Out of memory",
            ErrorCode::EACCES => "Permission denied",
            ErrorCode::EFAULT => "Bad address",
            ErrorCode::ENOTBLK => "Block device required",
            ErrorCode::EBUSY => "Device or resource busy",
            ErrorCode::EEXIST => "File exists",
            ErrorCode::EXDEV => "Cross-device link",
            ErrorCode::ENODEV => "No such device",
            ErrorCode::ENOTDIR => "Not a directory",
            ErrorCode::EISDIR => "Is a directory",
            ErrorCode::EINVAL => "Invalid argument",
            ErrorCode::ENFILE => "Too many open files in system",
            ErrorCode::EMFILE => "Too many open files",
            ErrorCode::ENOTTY => "Inappropriate ioctl for device",
            ErrorCode::ETXTBSY => "Text file busy",
            ErrorCode::EFBIG => "File too large",
            ErrorCode::ENOSPC => "No space left on device",
            ErrorCode::ESPIPE => "Illegal seek",
            ErrorCode::EROFS => "Read-only file system",
            ErrorCode::EMLINK => "Too many links",
            ErrorCode::EPIPE => "Broken pipe",
            ErrorCode::EDOM => "Numerical argument out of domain",
            ErrorCode::ERANGE => "Numerical result out of range",
            ErrorCode::EDEADLK => "Resource deadlock avoided",
            ErrorCode::ENAMETOOLONG => "File name too long",
            ErrorCode::ENOLCK => "No locks available",
            ErrorCode::ENOSYS => "Function not implemented",
            ErrorCode::ENOTEMPTY => "Directory not empty",
            ErrorCode::ELOOP => "Too many symbolic links encountered",
            ErrorCode::EPROTO => "Protocol error",
            ErrorCode::EOVERFLOW => "Value too large for defined data type",
            ErrorCode::ENOTSOCK => "Socket operation on non-socket",
            ErrorCode::EDESTADDRREQ => "Destination address required",
            ErrorCode::EMSGSIZE => "Message too long",
            ErrorCode::ENOPROTOOPT => "Protocol not available",
            ErrorCode::EPROTONOSUPPORT => "Protocol not supported",
            ErrorCode::EOPNOTSUPP => "Operation not supported on transport endpoint",
            ErrorCode::EPFNOSUPPORT => "Protocol family not supported",
            ErrorCode::EAFNOSUPPORT => "Address family not supported by protocol",
            ErrorCode::EADDRINUSE => "Address already in use",
            ErrorCode::EADDRNOTAVAIL => "Cannot assign requested address",
            ErrorCode::ENETDOWN => "Network is down",
            ErrorCode::ENETUNREACH => "Network is unreachable",
            ErrorCode::ENETRESET => "Network dropped connection because of reset",
            ErrorCode::ECONNABORTED => "Software caused connection abort",
            ErrorCode::ECONNRESET => "Connection reset by peer",
            ErrorCode::ENOBUFS => "No buffer space available",
            ErrorCode::EISCONN => "Transport endpoint is already connected",
            ErrorCode::ENOTCONN => "Transport endpoint is not connected",
            ErrorCode::ESHUTDOWN => "Cannot send after transport endpoint shutdown",
            ErrorCode::ETOOMANYREFS => "Too many references: cannot splice",
            ErrorCode::ETIMEDOUT => "Connection timed out",
            ErrorCode::ECONNREFUSED => "Connection refused",
            ErrorCode::EHOSTDOWN => "Host is down",
            ErrorCode::EHOSTUNREACH => "No route to host",
            ErrorCode::EALREADY => "Operation already in progress",
            ErrorCode::EINPROGRESS => "Operation now in progress",
            ErrorCode::ESTALE => "Stale file handle",
            ErrorCode::EUCLEAN => "Structure needs cleaning",
            ErrorCode::ENOTNAM => "Not a XENIX named type file",
            ErrorCode::EREMOTEIO => "Remote I/O error",
            ErrorCode::EDQUOT => "Quota exceeded",
            ErrorCode::ENOMEDIUM => "No medium found",
            ErrorCode::EMEDIUMTYPE => "Wrong medium type",
            ErrorCode::ECANCELED => "Operation Canceled",
            ErrorCode::ENOKEY => "Required key not available",
            ErrorCode::EKEYEXPIRED => "Key has expired",
            ErrorCode::EKEYREVOKED => "Key has been revoked",
            ErrorCode::EKEYREJECTED => "Key was rejected by service",
            ErrorCode::EOWNERDEAD => "Owner died",
            ErrorCode::ENOTRECOVERABLE => "State not recoverable",
            ErrorCode::ERFKILL => "Operation not possible due to RF-kill",
            ErrorCode::EHWPOISON => "Memory page has hardware error",
            ErrorCode::EMULTIHOP => "Multihop attempted",
            ErrorCode::ENOLINK => "Link has been severed",
            ErrorCode::EILSEQ => "Illegal byte sequence",
            ErrorCode::ERESTART => "Interrupted system call should be restarted",
            ErrorCode::ESTRPIPE => "Streams pipe error",
            ErrorCode::EUSERS => "Too many users",
            ErrorCode::ESOCKTNOSUPPORT => "Socket type not supported",
        }
    }

    /// 转换为SysResult
    pub fn to_result<T>(self) -> Result<T, Self> {
        if self == ErrorCode::Success {
            panic!("Cannot convert Success to error")
        } else {
            Err(self)
        }
    }
}

impl core::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} ({:x})", self.description(), self.as_i32())
    }
}

impl core::error::Error for ErrorCode {}

/// 系统调用结果类型别名
pub type SysResult<T> = Result<T, ErrorCode>;