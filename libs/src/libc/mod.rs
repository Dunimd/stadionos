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

use crate::sys::VirtAddr;
use alloc::string::String;
use crate::sys::error::ErrorCode;
use crate::sys::syscall::{syscall0, syscall1, syscall2, syscall3, syscall4, syscall6};

/// 系统调用结果类型
pub type SysResult<T> = Result<T, crate::sys::types::ErrorCode>;

/// 现代文件描述符 - 强类型、零开销
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Handle(pub u32);

bitflags::bitflags! {
    pub struct OpenFlags: u32 {
        const READ = 1 << 0;
        const WRITE = 1 << 1;
        const CREATE = 1 << 2;
        const TRUNCATE = 1 << 3;
        const APPEND = 1 << 4;
        const NONBLOCK = 1 << 5;
        const CLOEXEC = 1 << 6;
    }
}

bitflags::bitflags! {
    #[derive(Copy, Clone)]
    pub struct MapFlags: u32 {
        const READ = 1 << 0;
        const WRITE = 1 << 1;
        const EXEC = 1 << 2;
        const PRIVATE = 1 << 3;
        const SHARED = 1 << 4;
        const FIXED = 1 << 5;
        const ANONYMOUS = 1 << 6;
    }
}

/// 现代系统调用接口
pub mod syscall {
    use super::*;
    
    /// 打开文件 - 现代路径处理
    #[inline(always)]
    pub fn open(path: &str, flags: OpenFlags, mode: u32) -> SysResult<Handle> {
        let path_bytes = path.as_bytes();
        let handle = unsafe {
            syscall3(
                crate::sys::syscall::syscall_numbers::SYS_OPEN as usize,
                path_bytes.as_ptr() as usize,
                flags.bits() as usize,
                mode as usize,
            )
        };
        
        if (handle as i64) < 0 {
            Err(crate::sys::types::ErrorCode::from((-(handle as i64)) as i32))
        } else {
            Ok(Handle(handle as u32))
        }
    }
    
    /// 关闭文件句柄
    #[inline(always)]
    pub fn close(handle: Handle) -> SysResult<()> {
        let ret = unsafe {
            syscall1(crate::sys::syscall::syscall_numbers::SYS_CLOSE as usize, handle.0 as usize)
        };
        
        if (ret as i64) < 0 {
            Err(crate::sys::types::ErrorCode::from(-(ret as i64) as i32))
        } else {
            Ok(())
        }
    }
    
    /// 读取数据 - 零拷贝友好的缓冲区设计
    #[inline(always)]
    pub fn read(handle: Handle, buf: &mut [u8]) -> SysResult<usize> {
        let ret = unsafe {
            syscall3(
                crate::sys::syscall::syscall_numbers::SYS_READ as usize,
                handle.0 as usize,
                buf.as_mut_ptr() as usize,
                buf.len(),
            )
        };
        
        if (ret as i64) < 0 {
            Err(crate::sys::types::ErrorCode::from((-(ret as i64)) as i32))
        } else {
            Ok(ret as usize)
        }
    }
    
    /// 写入数据 - 高效批量操作
    #[inline(always)]
    pub fn write(handle: Handle, buf: &[u8]) -> SysResult<usize> {
        let ret = unsafe {
            syscall3(
                crate::sys::syscall::syscall_numbers::SYS_WRITE as usize,
                handle.0 as usize,
                buf.as_ptr() as usize,
                buf.len(),
            )
        };
        
        if (ret as i64) < 0 {
            Err(crate::sys::types::ErrorCode::from(-(ret as i64) as i32))
        } else {
            Ok(ret as usize)
        }
    }
    
    /// 内存映射 - 现代虚拟内存管理
    #[inline(always)]
    pub fn mmap(
        addr: Option<VirtAddr>,
        length: usize,
        prot: MapFlags,
        flags: MapFlags,
        handle: Handle,
        offset: u64,
    ) -> SysResult<VirtAddr> {
        let ret = unsafe {
            syscall6(
                crate::sys::syscall::syscall_numbers::SYS_MMAP as usize,
                addr.map_or(0, |a| a.0),
                length,
                prot.bits() as usize,
                flags.bits() as usize,
                handle.0 as usize,
                offset as usize,
            )
        };
        
        if (ret as i64) < 0 {
            Err(crate::sys::types::ErrorCode::from(-(ret as i64) as i32))
        } else {
            Ok(VirtAddr(ret))
        }
    }
    
    /// 内存取消映射
    #[inline(always)]
    pub fn munmap(addr: VirtAddr, length: usize) -> SysResult<()> {
        let ret = unsafe {
            syscall2(
                crate::sys::syscall::syscall_numbers::SYS_MUNMAP as usize,
                addr.0,
                length,
            )
        };
        
        if (ret as i64) < 0 {
            Err(crate::sys::types::ErrorCode::from(-(ret as i64) as i32))
        } else {
            Ok(())
        }
    }
    
    /// 获取当前时间 - 纳秒精度
    #[inline(always)]
    pub fn time_now() -> crate::sys::NanoTime {
        let ret = unsafe { syscall0(crate::sys::syscall::syscall_numbers::SYS_TIME as usize) };
        crate::sys::NanoTime(ret as u64)
    }

    /// 睡眠指定时间
    #[inline(always)]
    pub fn sleep(duration: core::time::Duration) {
        let nanos = duration.as_nanos() as u64;
        unsafe {
            syscall1(crate::sys::syscall::syscall_numbers::SYS_NANOSLEEP as usize, nanos as usize);
        }
    }

    /// 获取进程ID
    #[inline(always)]
    pub fn getpid() -> i32 {
        unsafe { syscall0(crate::sys::syscall::syscall_numbers::SYS_GETPID as usize) as i32 }
    }

    /// 获取父进程ID
    #[inline(always)]
    pub fn getppid() -> i32 {
        unsafe { syscall0(crate::sys::syscall::syscall_numbers::SYS_GETPPID as usize) as i32 }
    }
    
    /// 从路径获取设备ID
    #[inline(always)]
    pub fn device_id_from_path(path: &str) -> SysResult<u64> {
        let ret = unsafe {
            syscall2(
                crate::sys::syscall::syscall_numbers::SYS_DEVICE_ID_FROM_PATH as usize,
                path.as_ptr() as usize,
                path.len(),
            )
        };
        
        if (ret as i64) < 0 {
            Err(crate::sys::types::ErrorCode::from(-(ret as i64) as i32))
        } else {
            Ok(ret as u64)
        }
    }
    
    /// 获取设备信息
    #[inline(always)]
    pub fn get_device_info(device_id: u64) -> SysResult<crate::sys::types::DeviceInfo> {
        let mut info = core::mem::MaybeUninit::<crate::sys::types::DeviceInfo>::uninit();
        let ret = unsafe {
            syscall2(
                crate::sys::syscall::syscall_numbers::SYS_GET_DEVICE_INFO as usize,
                device_id as usize,
                info.as_mut_ptr() as usize,
            )
        };
        
        if (ret as i64) < 0 {
            Err(crate::sys::types::ErrorCode::from(-(ret as i64) as i32))
        } else {
            Ok(unsafe { info.assume_init() })
        }
    }
    
    /// 枚举所有设备
    #[inline(always)]
    pub fn enumerate_devices(count: &mut u32) -> *const crate::sys::types::DeviceInfo {
        let ret = unsafe {
            syscall2(
                crate::sys::syscall::syscall_numbers::SYS_ENUMERATE_DEVICES as usize,
                count as *mut u32 as usize,
                0,
            )
        };
        
        if (ret as i64) < 0 {
            core::ptr::null()
        } else {
            ret as *const crate::sys::types::DeviceInfo
        }
    }
    
    /// 释放设备列表内存
    #[inline(always)]
    pub fn free_devices(devices: *const crate::sys::types::DeviceInfo) {
        unsafe {
            syscall1(
                crate::sys::syscall::syscall_numbers::SYS_FREE_DEVICES as usize,
                devices as usize,
            );
        }
    }
    
    /// 打开设备
    #[inline(always)]
    pub fn open_device(device_id: u64) -> SysResult<Handle> {
        let ret = unsafe {
            syscall1(
                crate::sys::syscall::syscall_numbers::SYS_OPEN_DEVICE as usize,
                device_id as usize,
            )
        };
        
        if (ret as i64) < 0 {
            Err(crate::sys::types::ErrorCode::from(-(ret as i64) as i32))
        } else {
            Ok(Handle(ret as u32))
        }
    }
    
    /// 创建进程组
    #[inline(always)]
    pub fn create_process_group() -> i32 {
        unsafe { syscall0(crate::sys::syscall::syscall_numbers::SYS_CREATE_PROCESS_GROUP as usize) as i32 }
    }
    
    /// 设置进程组
    #[inline(always)]
    pub fn set_process_group(pid: u64, pgid: i32) -> i32 {
        unsafe { 
            syscall2(
                crate::sys::syscall::syscall_numbers::SYS_SET_PROCESS_GROUP as usize,
                pid as usize,
                pgid as usize,
            ) as i32
        }
    }
    
    /// 向进程组发送信号
    #[inline(always)]
    pub fn send_signal_group(pgid: i32, signal: i32) -> i32 {
        unsafe { 
            syscall2(
                crate::sys::syscall::syscall_numbers::SYS_SEND_SIGNAL_GROUP as usize,
                pgid as usize,
                signal as usize,
            ) as i32
        }
    }
    
    /// 创建会话
    #[inline(always)]
    pub fn create_session() -> i32 {
        unsafe { syscall0(crate::sys::syscall::syscall_numbers::SYS_CREATE_SESSION as usize) as i32 }
    }
    
    /// 注册设备监听器
    #[inline(always)]
    pub fn register_device_listener(listener_id: u64) -> SysResult<()> {
        let ret = unsafe {
            syscall1(
                crate::sys::syscall::syscall_numbers::SYS_REGISTER_DEVICE_LISTENER as usize,
                listener_id as usize,
            )
        };
        
        if (ret as i64) < 0 {
            Err(crate::sys::types::ErrorCode::from(-(ret as i64) as i32))
        } else {
            Ok(())
        }
    }
    
    /// 注销设备监听器
    #[inline(always)]
    pub fn unregister_device_listener(listener_id: u64) -> SysResult<()> {
        let ret = unsafe {
            syscall1(
                crate::sys::syscall::syscall_numbers::SYS_UNREGISTER_DEVICE_LISTENER as usize,
                listener_id as usize,
            )
        };
        
        if (ret as i64) < 0 {
            Err(crate::sys::types::ErrorCode::from(-(ret as i64) as i32))
        } else {
            Ok(())
        }
    }
    
    /// 进程退出 - 优雅终止
    #[inline(always)]
    pub fn exit(status: i32) -> ! {
        unsafe {
            syscall1(crate::sys::syscall::syscall_numbers::SYS_EXIT as usize, status as usize);
        }
        loop {}
    }
}

/// 设备相关系统调用
    pub mod device {
    use super::*;

        
        /// 读取设备数据
        #[inline(always)]
        pub fn device_read(device_id: u64, offset: u64, buf: *mut u8, size: usize) -> SysResult<usize> {
            let ret = unsafe {
                syscall4(
                    crate::sys::syscall::syscall_numbers::SYS_DEVICE_READ as usize,
                    device_id as usize,
                    offset as usize,
                    buf as usize,
                    size,
                )
            };
            
            if (ret as i64) < 0 {
                Err(ErrorCode::from(-(ret as i64) as i32))
            } else {
                Ok(ret as usize)
            }
        }
        
        /// 写入设备数据
        #[inline(always)]
        pub fn device_write(device_id: u64, offset: u64, buf: *const u8, size: usize) -> SysResult<usize> {
            let ret = unsafe {
                syscall4(
                    crate::sys::syscall::syscall_numbers::SYS_DEVICE_WRITE as usize,
                    device_id as usize,
                    offset as usize,
                    buf as usize,
                    size,
                )
            };
            
            if (ret as i64) < 0 {
                Err(ErrorCode::from(-(ret as i64) as i32))
            } else {
                Ok(ret as usize)
            }
        }
        
        /// 设备控制
        #[inline(always)]
        pub fn device_ioctl(device_id: u64, command: u32, arg: u64) -> SysResult<u64> {
            let ret = unsafe {
                syscall3(
                    crate::sys::syscall::syscall_numbers::SYS_DEVICE_IOCTL as usize,
                    device_id as usize,
                    command as usize,
                    arg as usize,
                )
            };
            
            if (ret as i64) < 0 {
                Err(ErrorCode::from(-(ret as i64) as i32))
            } else {
                Ok(ret as u64)
            }
        }
        
        /// 关闭设备
        #[inline(always)]
        pub fn device_close(device_id: u64) -> SysResult<()> {
            let ret = unsafe {
                syscall1(crate::sys::syscall::syscall_numbers::SYS_DEVICE_CLOSE as usize, device_id as usize)
            };
            
            if (ret as i64) < 0 {
                Err(ErrorCode::from(-(ret as i64) as i32))
            } else {
                Ok(())
            }
        }
        
        /// 获取设备状态
        #[inline(always)]
        pub fn device_status(device_id: u64) -> SysResult<i32> {
            let ret = unsafe {
                syscall1(crate::sys::syscall::syscall_numbers::SYS_DEVICE_STATUS as usize, device_id as usize)
            };
            
            if (ret as i64) < 0 {
                Err(ErrorCode::from(-(ret as i64) as i32))
            } else {
                Ok(ret as i32)
            }
        }

        /// 刷新设备缓冲区
        #[inline(always)]
        pub fn device_flush(device_id: u64) -> SysResult<()> {
            let ret = unsafe {
                syscall1(crate::sys::syscall::syscall_numbers::SYS_DEVICE_FLUSH as usize, device_id as usize)
            };
            
            if (ret as i64) < 0 {
                Err(ErrorCode::from(-(ret as i64) as i32))
            } else {
                Ok(())
            }
        }
    }

    /// 现代文件系统抽象
pub mod fs {
    use super::*;
    
    /// 现代文件类型
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum FileType {
        Regular,
        Directory,
        Symlink,
        Socket,
        Pipe,
        Device,
    }
    
    /// 文件元数据 - 现代化设计
    #[derive(Debug, Clone)]
    pub struct FileMetadata {
        pub file_type: FileType,
        pub size: u64,
        pub created: crate::sys::NanoTime,
        pub modified: crate::sys::NanoTime,
        pub accessed: crate::sys::NanoTime,
        pub permissions: crate::sys::types::FileMode,
        pub owner: crate::sys::types::UserId,
        pub group: crate::sys::types::GroupId,
    }
    
    /// 现代文件操作
    pub struct File {
        pub handle: Handle,
    }
    
    impl File {
        /// 打开文件
        pub fn open(path: &str, flags: OpenFlags) -> SysResult<Self> {
            syscall::open(path, flags, 0o644).map(|handle| File { handle })
        }
        
        /// 创建文件
        pub fn create(path: &str) -> SysResult<Self> {
            syscall::open(
                path,
                OpenFlags::CREATE | OpenFlags::WRITE | OpenFlags::TRUNCATE,
                0o644,
            )
            .map(|handle| File { handle })
        }
        
        /// 读取到缓冲区
        pub fn read(&self, buf: &mut [u8]) -> SysResult<usize> {
            syscall::read(self.handle, buf)
        }
        
        /// 读取到字符串
        pub fn read_to_string(&self) -> SysResult<String> {
            let mut content = alloc::vec::Vec::new();
            let mut buf = [0u8; 1024];
            
            loop {
                let n = syscall::read(self.handle, &mut buf)?;
                if n == 0 {
                    break;
                }
                content.extend_from_slice(&buf[..n]);
            }
            
            let s = core::str::from_utf8(&content).unwrap_or("unknown");
            Ok(String::from(s))
        }
        
        /// 读取到缓冲区末尾
        pub fn read_to_end(&self, buf: &mut alloc::vec::Vec<u8>) -> SysResult<usize> {
            let mut temp = [0u8; 1024];
            let mut total = 0;
            
            loop {
                let n = syscall::read(self.handle, &mut temp)?;
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&temp[..n]);
                total += n;
            }
            
            Ok(total)
        }
        
        /// 写入数据
        pub fn write(&self, buf: &[u8]) -> SysResult<usize> {
            syscall::write(self.handle, buf)
        }
        
        /// 获取元数据
        pub fn metadata(&self) -> SysResult<FileMetadata> {
            let mut stat = crate::sys::types::Stat {
                st_dev: 0,
                st_ino: 0,
                st_nlink: 0,
                st_mode: 0,
                st_uid: 0,
                st_gid: 0,
                st_rdev: 0,
                st_size: 0,
                st_blksize: 0,
                st_blocks: 0,
                st_atime: 0,
                st_atime_nsec: 0,
                st_mtime: 0,
                st_mtime_nsec: 0,
                st_ctime: 0,
                st_ctime_nsec: 0,
            };
            let result = unsafe { crate::sys::syscall::sys_fstat(self.handle.0 as i32, &mut stat) };
            
            if result < 0 {
                return Err(crate::sys::types::ErrorCode::from(-result as i32));
            }
            
            let file_type = if (stat.st_mode & 0o170000) == 0o100000 {
                FileType::Regular
            } else if (stat.st_mode & 0o170000) == 0o040000 {
                FileType::Directory
            } else if (stat.st_mode & 0o170000) == 0o120000 {
                FileType::Symlink
            } else {
                FileType::Regular // 其他类型统一处理为Regular
            };
            
            Ok(FileMetadata {
                file_type,
                size: stat.st_size as u64,
                created: crate::sys::NanoTime::new(stat.st_ctime as u64 * 1_000_000_000),
                modified: crate::sys::NanoTime::new(stat.st_mtime as u64 * 1_000_000_000),
                accessed: crate::sys::NanoTime::new(stat.st_atime as u64 * 1_000_000_000),
                permissions: crate::sys::types::FileMode(stat.st_mode as u32),
                owner: crate::sys::types::UserId(stat.st_uid as u32),
                group: crate::sys::types::GroupId(stat.st_gid as u32),
            })
        }
    }
    
    impl Drop for File {
        fn drop(&mut self) {
            let _ = syscall::close(self.handle);
        }
    }
}

/// 现代进程管理
pub mod process {
    use super::*;
    
    /// 进程ID - 强类型
    pub use crate::process::ProcessId;
    
    /// 线程ID - 强类型
    pub use crate::thread::ThreadId;
    
    /// 进程信息
    #[derive(Debug, Clone)]
    pub struct ProcessInfo {
        pub pid: ProcessId,
        pub ppid: ProcessId,
        pub name: String, // 进程名
        pub id: u64,      // 进程ID
        pub state: ProcessState,
        pub memory_usage: u64,
        pub cpu_time: crate::sys::NanoTime,
    }
    
    /// 进程状态
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ProcessState {
        Running,
        Sleeping,
        Stopped,
        Zombie,
    }
    
    /// 当前进程信息
    pub fn current() -> ProcessInfo {
        let pid = syscall::getpid();
        let ppid = syscall::getppid();
        
        // 获取进程名从/proc/self/cmdline
        let mut name = String::from("unknown");
        if let Ok(file) = fs::File::open("/proc/self/cmdline", OpenFlags::READ) {
            let mut buf = [0u8; 256];
            if let Ok(n) = file.read(&mut buf) {
                if n > 0 {
                    let end = buf.iter().position(|&b| b == 0).unwrap_or(n);
                    let s = core::str::from_utf8(&buf[..end]).unwrap_or("unknown");
                    name = String::from(s);
                }
            }
        }
        
        ProcessInfo {
            pid: ProcessId::new(pid as u64),
            ppid: ProcessId::new(ppid as u64),
            name,
            id: pid as u64,
            state: ProcessState::Running,
            memory_usage: 0, // 可以从/proc/self/status获取
            cpu_time: crate::sys::NanoTime::new(0), // 可以从/proc/self/stat获取
        }
    }
    
    /// 退出当前进程
    pub fn exit(status: i32) -> ! {
        syscall::exit(status)
    }
}

/// 现代内存管理
pub mod memory {
    use super::*;
    
    /// 内存映射区域
    pub struct MemoryMap {
        addr: VirtAddr,
        length: usize,
        #[allow(dead_code)]
        prot: MapFlags,
    }
    
    impl MemoryMap {
        /// 创建匿名内存映射
        pub fn anonymous(length: usize, prot: MapFlags) -> SysResult<Self> {
            let addr = syscall::mmap(
                None,
                length,
                prot,
                MapFlags::PRIVATE | MapFlags::ANONYMOUS,
                Handle(0),
                0,
            )?;
            
            Ok(MemoryMap { addr, length, prot })
        }
        
        /// 文件映射
        pub fn file(file: &fs::File, offset: u64, length: usize, prot: MapFlags) -> SysResult<Self> {
            let addr = syscall::mmap(
                None,
                length,
                prot,
                MapFlags::PRIVATE,
                file.handle,
                offset,
            )?;
            
            Ok(MemoryMap { addr, length, prot })
        }
        
        /// 获取内存地址
        pub fn as_ptr(&self) -> *mut u8 {
            self.addr.0 as *mut u8
        }
        
        /// 获取内存大小
        pub fn len(&self) -> usize {
            self.length
        }
    }
    
    impl Drop for MemoryMap {
        fn drop(&mut self) {
            let _ = syscall::munmap(self.addr, self.length);
        }
    }
}

/// 设备相关函数 - 直接导出到根模块
pub use device::*;

/// 重新导出现代接口
pub use fs::File;
pub use process::{exit, ProcessId, ThreadId};
pub use syscall::*;
pub use memory::MemoryMap;