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

pub type CChar = i8;
pub type CSChar = i8;
pub type CUChar = u8;
pub type CShort = i16;
pub type CUShort = u16;
pub type CInt = i32;
pub type CUint = u32;
pub type CLong = i64;
pub type CUlong = u64;
pub type CLongLong = i64;
pub type CUlongLong = u64;
pub type CVoid = core::ffi::c_void;

// 系统类型定义
pub type SizeT = usize;
pub type SsizeT = isize;
pub type PtrDiffT = isize;
pub type OffT = i64;
pub type ModeT = u32;
pub type DevT = u64;
pub type InoT = u64;
pub type NlinkT = u64;
pub type UidT = u32;
pub type GidT = u32;
pub type PidT = i32;
pub type IdT = i32;
pub type KeyT = i32;
pub type TimeT = i64;
pub type SusecondsT = i64;
pub type ClockT = i64;
pub type BlksizeT = i64;
pub type BlkcntT = i64;
// 文件描述符类型
pub type FdT = CInt;
pub type SocketT = CInt;

// 时间相关类型
#[repr(C)]
pub struct Timespec {
    pub tv_sec: TimeT,
    pub tv_nsec: i64,
}

#[repr(C)]
pub struct Timeval {
    pub tv_sec: TimeT,
    pub tv_usec: SusecondsT,
}

// 文件状态类型
#[repr(C)]
pub struct Stat {
    pub st_dev: DevT,
    pub st_ino: InoT,
    pub st_nlink: NlinkT,
    pub st_mode: ModeT,
    pub st_uid: UidT,
    pub st_gid: GidT,
    pub st_rdev: DevT,
    pub st_size: OffT,
    pub st_blksize: BlksizeT,
    pub st_blocks: BlkcntT,
    pub st_atime: TimeT,
    pub st_atime_nsec: i64,
    pub st_mtime: TimeT,
    pub st_mtime_nsec: i64,
    pub st_ctime: TimeT,
    pub st_ctime_nsec: i64,
}

// 网络相关类型
#[repr(C)]
pub struct Sockaddr {
    pub sa_family: u16,
    pub sa_data: [CChar; 14],
}

#[repr(C)]
pub struct SockaddrIn {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: InAddr,
    pub sin_zero: [CChar; 8],
}

#[repr(C)]
pub struct InAddr {
    pub s_addr: u32,
}

// 扩展类型定义 - 已重构为安全类型系统
pub use crate::sys::error::ErrorCode;
// VirtAddr定义在types_ext中

/// 设备信息结构体
#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub device_id: u64,
    pub device_type: u32,
    pub vendor_id: u32,
    pub product_id: u32,
    pub version: u32,
}



/// 文件模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileMode(pub u32);

/// 用户ID
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserId(pub u32);

/// 组ID
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupId(pub u32);

// 进程相关类型
#[repr(C)]
pub struct Rusage {
    pub ru_utime: Timeval,
    pub ru_stime: Timeval,
    pub ru_maxrss: CLong,
    pub ru_ixrss: CLong,
    pub ru_idrss: CLong,
    pub ru_isrss: CLong,
    pub ru_minflt: CLong,
    pub ru_majflt: CLong,
    pub ru_nswap: CLong,
    pub ru_inblock: CLong,
    pub ru_oublock: CLong,
    pub ru_msgsnd: CLong,
    pub ru_msgrcv: CLong,
    pub ru_nsignals: CLong,
    pub ru_nvcsw: CLong,
    pub ru_nivcsw: CLong,
}

// 时间相关结构体
#[repr(C)]
pub struct utimbuf {
    pub actime: TimeT,
    pub modtime: TimeT,
}

#[repr(C)]
pub struct timeval {
    pub tv_sec: TimeT,
    pub tv_usec: SusecondsT,
}

#[repr(C)]
pub struct timezone {
    pub tz_minuteswest: CInt,
    pub tz_dsttime: CInt,
}

// 系统信息类型
#[repr(C)]
pub struct Utsname {
    pub sysname: [CChar; 65],
    pub nodename: [CChar; 65],
    pub release: [CChar; 65],
    pub version: [CChar; 65],
    pub machine: [CChar; 65],
    pub domainname: [CChar; 65],
}

// 系统调用参数类型
pub type SyscallArgT = CLong;

// 错误码类型
pub type ErrnoT = CInt;

// 信号类型
pub type SigsetT = u64;
pub type SigactionT = usize;

// 目录条目类型
#[repr(C)]
pub struct linux_dirent64 {
    pub d_ino: u64,
    pub d_off: i64,
    pub d_reclen: u16,
    pub d_type: u8,
    pub d_name: [u8; 0],
}

// 信号量操作结构体
#[repr(C)]
pub struct sembuf {
    pub sem_num: u16,
    pub sem_op: i16,
    pub sem_flg: i16,
}

// 信号处理结构体
#[repr(C)]
pub struct sigaction {
    pub sa_handler: extern "C" fn(i32),
    pub sa_flags: u64,
    pub sa_restorer: extern "C" fn(),
    pub sa_mask: u64,
}

// 内存相关类型
pub type ProtT = CInt;

// 目录条目类型别名
pub type Dirent64 = linux_dirent64;
pub type FlagsT = CInt;
pub type AdviceT = CInt;

// 权限相关类型
pub type CapUserHeaderT = *mut CVoid;
pub type CapUserDataT = *mut CVoid;

// 错误码类型已在上面导入