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
use crate::sys::Stat;
use alloc::string::String;
use alloc::string::ToString;
use crate::fs::path::PathUtils;
use crate::sys::syscall as sys;
use crate::sys::types::{utimbuf, linux_dirent64};

// 确保bitflags宏可用
bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct OpenFlags: u32 {
        const READ_ONLY = 0x00000000;
        const WRITE_ONLY = 0x00000001;
        const READ_WRITE = 0x00000002;
        const APPEND = 0x00000008;
        const CREATE = 0x00000040;
        const EXCLUSIVE = 0x00000080;
        const TRUNCATE = 0x00000200;
        const NON_BLOCK = 0x00000800;
        const SYNC = 0x00001000;
        const DIRECT = 0x00004000;
        const LARGEFILE = 0x00008000;
        const DIRECTORY = 0x00010000;
        const NO_FOLLOW = 0x00020000;
        const NO_ATIME = 0x00040000;
        const CLOEXEC = 0x00080000;
    }
}

bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct FilePermissions: u16 {
        const OWNER_READ = 0o400;
        const OWNER_WRITE = 0o200;
        const OWNER_EXEC = 0o100;
        const GROUP_READ = 0o040;
        const GROUP_WRITE = 0o020;
        const GROUP_EXEC = 0o010;
        const OTHER_READ = 0o004;
        const OTHER_WRITE = 0o002;
        const OTHER_EXEC = 0o001;
        const ALL_READ = 0o444;
        const ALL_WRITE = 0o222;
        const ALL_EXEC = 0o111;
        const ALL = 0o777;
    }
}

/// 文件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FileType {
    Regular = 0,
    Directory = 1,
    Symlink = 2,
    BlockDevice = 3,
    CharDevice = 4,
    Fifo = 5,
    Socket = 6,
    Unknown = 7,
}

/// 文件元数据
#[derive(Debug, Clone, Copy)]
pub struct FileMetadata {
    pub device: u64,
    pub inode: u64,
    pub mode: u32,
    pub nlink: u64,
    pub uid: u32,
    pub gid: u32,
    pub device_id: u64,
    pub size: i64,
    pub block_size: i64,
    pub blocks: i64,
    pub atime: i64,
    pub mtime: i64,
    pub ctime: i64,
}

impl FileMetadata {
    pub fn new() -> Self {
        Self {
            device: 0,
            inode: 0,
            mode: 0,
            nlink: 0,
            uid: 0,
            gid: 0,
            device_id: 0,
            size: 0,
            block_size: 0,
            blocks: 0,
            atime: 0,
            mtime: 0,
            ctime: 0,
        }
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+空壳函数，仅返回各字段为0的默认实例，实际使用时可能需要根据具体情况初始化
    pub fn file_type(&self) -> FileType {
        let file_type = (self.mode & 0o170000) >> 12;
        match file_type {
            0o10 => FileType::Regular,
            0o04 => FileType::Directory,
            0o12 => FileType::Symlink,
            0o06 => FileType::BlockDevice,
            0o02 => FileType::CharDevice,
            0o01 => FileType::Fifo,
            0o14 => FileType::Socket,
            _ => FileType::Unknown,
        }
    }
    
    pub fn permissions(&self) -> FilePermissions {
        FilePermissions::from_bits_truncate((self.mode & 0o777) as u16)
    }
    
    pub fn is_file(&self) -> bool {
        self.file_type() == FileType::Regular
    }
    
    pub fn is_dir(&self) -> bool {
        self.file_type() == FileType::Directory
    }
    
    pub fn is_symlink(&self) -> bool {
        self.file_type() == FileType::Symlink
    }
    
    pub fn len(&self) -> u64 {
        self.size as u64
    }
    
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
}

/// 文件描述符
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileDescriptor(pub i32);

impl FileDescriptor {
    pub fn new(fd: i32) -> Self {
        Self(fd)
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+空壳函数，仅做简单的结构体封装
    pub fn as_raw_fd(&self) -> i32 {
        self.0
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+空壳函数，仅返回结构体内部的字段值
    pub fn is_valid(&self) -> bool {
        self.0 >= 0
    }
    
    pub fn close(&self) -> Result<(), i32> {
        let result = unsafe { sys::sys_close(self.as_raw_fd()) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
}

/// 文件操作结构体
pub struct File {
    pub fd: FileDescriptor,
    pub path: Option<String>,
    pub flags: OpenFlags,
    pub permissions: FilePermissions,
}

impl File {
    pub fn open(path: &str, flags: OpenFlags, permissions: FilePermissions) -> Result<Self, i32> {
        let fd = unsafe {
            sys::sys_open(
                path.as_ptr(),
                flags.bits() as i32,
                permissions.bits() as u32,
            )
        };
        
        if fd < 0 {
            return Err(fd);
        }
        
        Ok(Self {
            fd: FileDescriptor::new(fd),
            path: Some(path.to_string()),
            flags,
            permissions,
        })
    }
    
    pub fn create(path: &str, permissions: FilePermissions) -> Result<Self, i32> {
        Self::open(
            path,
            OpenFlags::CREATE | OpenFlags::WRITE_ONLY | OpenFlags::TRUNCATE,
            permissions,
        )
    }
    
    pub fn open_read_only(path: &str) -> Result<Self, i32> {
        Self::open(path, OpenFlags::READ_ONLY, FilePermissions::empty())
    }
    
    pub fn open_write_only(path: &str) -> Result<Self, i32> {
        Self::open(path, OpenFlags::WRITE_ONLY, FilePermissions::empty())
    }
    
    pub fn open_read_write(path: &str) -> Result<Self, i32> {
        Self::open(path, OpenFlags::READ_WRITE, FilePermissions::empty())
    }
    
    pub fn close(&self) -> Result<(), i32> {
        let result = unsafe { sys::sys_close(self.fd.as_raw_fd()) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn read(&self, buffer: &mut [u8]) -> Result<usize, i32> {
        let bytes_read = unsafe {
            sys::sys_read(
                self.fd.as_raw_fd(),
                buffer.as_mut_ptr(),
                buffer.len() as SizeT,
            )
        };
        
        if bytes_read < 0 {
            Err(bytes_read as i32)
        } else {
            Ok(bytes_read as usize)
        }
    }
    
    pub fn write(&self, buffer: &[u8]) -> Result<usize, i32> {
        let bytes_written = unsafe {
            sys::sys_write(
                self.fd.as_raw_fd(),
                buffer.as_ptr(),
                buffer.len() as SizeT,
            )
        };
        
        if bytes_written < 0 {
            Err(bytes_written as i32)
        } else {
            Ok(bytes_written as usize)
        }
    }
    
    pub fn seek(&self, offset: i64, whence: i32) -> Result<i64, i32> {
        let new_offset = unsafe {
            sys::sys_lseek(self.fd.as_raw_fd(), offset, whence)
        };
        
        if new_offset < 0 {
            Err(new_offset as i32)
        } else {
            Ok(new_offset as i64)
        }
    }
    
    pub fn seek_from_start(&self, offset: u64) -> Result<u64, i32> {
        let new_offset = self.seek(offset as i64, 0)?;
        Ok(new_offset as u64)
    }
    
    pub fn seek_from_current(&self, offset: i64) -> Result<u64, i32> {
        let new_offset = self.seek(offset, 1)?;
        Ok(new_offset as u64)
    }
    
    pub fn seek_from_end(&self, offset: i64) -> Result<u64, i32> {
        let new_offset = self.seek(offset, 2)?;
        Ok(new_offset as u64)
    }
    
    pub fn tell(&self) -> Result<u64, i32> {
        self.seek_from_current(0)
    }
    
    pub fn truncate(&self, size: i64) -> Result<(), i32> {
        let result = unsafe { sys::sys_ftruncate(self.fd.as_raw_fd(), size) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn sync(&self) -> Result<(), i32> {
        let result = unsafe { sys::sys_fsync(self.fd.as_raw_fd()) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn metadata(&self) -> Result<FileMetadata, i32> {
        let mut stat = Stat {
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
        let result = unsafe { sys::sys_fstat(self.fd.as_raw_fd(), &mut stat) };
        
        if result == 0 {
            Ok(FileMetadata::from_stat(&stat))
        } else {
            Err(result)
        }
    }
    
    pub fn set_permissions(&self, permissions: FilePermissions) -> Result<(), i32> {
        let result = unsafe {
            sys::sys_fchmod(self.fd.as_raw_fd(), permissions.bits() as u32)
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn duplicate(&self) -> Result<Self, i32> {
        let new_fd = unsafe { sys::sys_dup(self.fd.as_raw_fd()) };
        
        if new_fd < 0 {
            Err(new_fd)
        } else {
            Ok(Self {
                fd: FileDescriptor::new(new_fd),
                path: self.path.clone(),
                flags: self.flags.clone(),
                permissions: self.permissions.clone(),
            })
        }
    }
    
    pub fn duplicate_to(&self, new_fd: FileDescriptor) -> Result<(), i32> {
        let result = unsafe {
            sys::sys_dup2(self.fd.as_raw_fd(), new_fd.as_raw_fd())
        };
        
        if result >= 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn is_tty(&self) -> bool {
        unsafe { sys::sys_isatty(self.fd.as_raw_fd()) == 1 }
    }
    
    pub fn size(&self) -> Result<u64, i32> {
        let metadata = self.metadata()?;
        Ok(metadata.size as u64)
    }
    
    pub fn read_all(&self) -> Result<Vec<u8>, i32> {
        let size = self.size()? as usize;
        let mut buffer = vec![0; size];
        let mut total_read = 0;

        while total_read < buffer.len() {
            let chunk = &mut buffer[total_read..];
            let bytes_read = self.read(chunk)?;
            if bytes_read == 0 {
                break;
            }
            total_read += bytes_read;
        }

        buffer.truncate(total_read);
        Ok(buffer)
    }
    
    pub fn write_all(&self, data: &[u8]) -> Result<(), i32> {
        let mut total_written = 0;
        
        while total_written < data.len() {
            let bytes_written = self.write(&data[total_written..])?;
            if bytes_written == 0 {
                return Err(5); // EIO
            }
            total_written += bytes_written;
        }
        
        Ok(())
    }
}

impl FileMetadata {
    pub fn from_stat(stat: &Stat) -> Self {
        Self {
            device: stat.st_dev,
            inode: stat.st_ino,
            mode: stat.st_mode,
            nlink: stat.st_nlink,
            uid: stat.st_uid,
            gid: stat.st_gid,
            device_id: stat.st_rdev,
            size: stat.st_size as i64,
            block_size: stat.st_blksize as i64,
            blocks: stat.st_blocks as i64,
            atime: stat.st_atime as i64,
            mtime: stat.st_mtime as i64,
            ctime: stat.st_ctime as i64,
        }
    }
}

/// 文件工具函数
pub struct FileUtils;

impl FileUtils {
    pub fn exists(path: &str) -> bool {
        unsafe { sys::sys_access(path.as_ptr(), 0) == 0 }
    }
    
    pub fn is_file(path: &str) -> bool {
        let mut stat = Stat {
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
        unsafe {
            if sys::sys_stat(path.as_ptr(), &mut stat) == 0 {
                (stat.st_mode & 0o170000) == 0o100000
            } else {
                false
            }
        }
    }
    
    pub fn is_dir(path: &str) -> bool {
        let mut stat = Stat {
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
        unsafe {
            if sys::sys_stat(path.as_ptr(), &mut stat) == 0 {
                (stat.st_mode & 0o170000) == 0o040000
            } else {
                false
            }
        }
    }
    
    pub fn metadata(path: &str) -> Result<FileMetadata, i32> {
        let mut stat = Stat {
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
        let result = unsafe { sys::sys_stat(path.as_ptr(), &mut stat) };
        
        if result == 0 {
            Ok(FileMetadata::from_stat(&stat))
        } else {
            Err(result)
        }
    }
    
    pub fn symlink_metadata(path: &str) -> Result<FileMetadata, i32> {
        let mut stat = Stat {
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
        let result = unsafe { sys::sys_lstat(path.as_ptr(), &mut stat) };
        
        if result == 0 {
            Ok(FileMetadata::from_stat(&stat))
        } else {
            Err(result)
        }
    }
    
    pub fn read_link(path: &str) -> Result<String, i32> {
        let mut buffer = vec![0; 1024];
        let bytes_read = unsafe {
            sys::sys_readlink(path.as_ptr(), buffer.as_mut_ptr(), buffer.len())
        };
        
        if bytes_read < 0 {
            Err(bytes_read as i32)
        } else {
            let link_target = String::from_utf8_lossy(&buffer[..bytes_read as usize]);
            Ok(link_target.to_string())
        }
    }
    
    pub fn remove_file(path: &str) -> Result<(), i32> {
        let result = unsafe { sys::sys_unlink(path.as_ptr()) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn create_dir(path: &str, permissions: FilePermissions) -> Result<(), i32> {
        let result = unsafe {
            sys::sys_mkdir(path.as_ptr(), permissions.bits() as u32)
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn remove_dir(path: &str) -> Result<(), i32> {
        let result = unsafe { sys::sys_rmdir(path.as_ptr()) };
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn rename(old_path: &str, new_path: &str) -> Result<(), i32> {
        let result = unsafe {
            sys::sys_rename(old_path.as_ptr(), new_path.as_ptr())
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn hard_link(src: &str, dst: &str) -> Result<(), i32> {
        let result = unsafe {
            sys::sys_link(src.as_ptr(), dst.as_ptr())
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn symlink(src: &str, dst: &str) -> Result<(), i32> {
        let result = unsafe {
            sys::sys_symlink(src.as_ptr(), dst.as_ptr())
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn set_permissions(path: &str, permissions: FilePermissions) -> Result<(), i32> {
        let result = unsafe {
            sys::sys_chmod(path.as_ptr(), permissions.bits() as u32)
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn set_owner(path: &str, uid: u32, gid: u32) -> Result<(), i32> {
        let result = unsafe {
            sys::sys_chown(path.as_ptr(), uid, gid)
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn set_times(path: &str, atime: i64, mtime: i64) -> Result<(), i32> {
        let times = utimbuf {
            actime: atime,
            modtime: mtime,
        };
        
        let result = unsafe {
            sys::sys_utime(path.as_ptr(), &times)
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }
    
    pub fn copy(src: &str, dst: &str) -> Result<(), i32> {
        let src_file = File::open_read_only(src)?;
        let dst_file = File::create(dst, FilePermissions::from_bits_truncate(0o644))?;
        
        let buffer = src_file.read_all()?;
        dst_file.write_all(&buffer)?;
        
        Ok(())
    }
    
    pub fn read_to_string(path: &str) -> Result<String, i32> {
        let file = File::open_read_only(path)?;
        let buffer = file.read_all()?;
        
        String::from_utf8(buffer)
            .map_err(|_| 84) // EILSEQ
    }
    
    pub fn write(path: &str, data: &[u8]) -> Result<(), i32> {
        let file = File::create(path, FilePermissions::from_bits_truncate(0o644))?;
        file.write_all(data)
    }
}

/// 目录操作
pub struct Directory {
    pub fd: FileDescriptor,
    pub path: String,
}

impl Directory {
    pub fn open(path: &str) -> Result<Self, i32> {
        let fd = unsafe {
            sys::sys_open(
                path.as_ptr(),
                (OpenFlags::READ_ONLY | OpenFlags::DIRECTORY | OpenFlags::CLOEXEC).bits() as i32,
                0,
            )
        };
        
        if fd < 0 {
            return Err(fd);
        }
        
        Ok(Self {
            fd: FileDescriptor::new(fd),
            path: path.to_string(),
        })
    }
    
    pub fn create(path: &str, permissions: FilePermissions) -> Result<Self, i32> {
        FileUtils::create_dir(path, permissions)?;
        Self::open(path)
    }
    
    pub fn close(&self) -> Result<(), i32> {
        self.fd.close()
    }
    
    pub fn entries(&self) -> Result<Vec<DirEntry>, i32> {
        let mut entries = Vec::new();
        let mut buffer = vec![0; 8192];
        
        loop {
            let bytes_read = unsafe {
                sys::sys_getdents64(
                    self.fd.as_raw_fd(),
                    buffer.as_mut_ptr() as *mut linux_dirent64,
                    buffer.len() as SizeT,
                )
            };
            
            if bytes_read <= 0 {
                break;
            }
            
            let mut offset = 0;
            while offset < bytes_read as usize {
                let dirent = unsafe {
                    &*(buffer.as_ptr().add(offset) as *const linux_dirent64)
                };
                
                if dirent.d_name.get(0).copied().unwrap_or(0) != 0 {
                    let name = {
                        let len = dirent.d_name.iter().position(|&c| c == 0).unwrap_or(0);
                        String::from_utf8_lossy(&dirent.d_name[..len])
                    };
                    
                    if name != "." && name != ".." {
                        let entry = DirEntry::new(
                            name.to_string(),
                            dirent.d_type,
                            self.path.clone(),
                        );
                        entries.push(entry);
                    }
                }
                
                offset += dirent.d_reclen as usize;
            }
        }
        
        Ok(entries)
    }
    
    pub fn walk(&self) -> Result<Vec<DirEntry>, i32> {
        let mut all_entries = Vec::new();
        let mut stack = vec![self.path.clone()];
        
        while let Some(current_path) = stack.pop() {
            let dir = Directory::open(&current_path)?;
            let entries = dir.entries()?;
            
            for entry in entries {
                all_entries.push(entry.clone());
                
                if entry.is_dir() {
                    let sub_path = PathUtils::join_paths(&[&current_path, &entry.name]);
                    stack.push(sub_path);
                }
            }
        }
        
        Ok(all_entries)
    }
}

/// 目录条目
#[derive(Debug, Clone)]
pub struct DirEntry {
    pub name: String,
    pub file_type: FileType,
    pub path: String,
}

impl DirEntry {
    pub fn new(name: String, file_type: u8, parent_path: String) -> Self {
        let file_type_enum = match file_type {
            1 => FileType::Regular,
            2 => FileType::Directory,
            3 => FileType::Symlink,
            4 => FileType::BlockDevice,
            5 => FileType::CharDevice,
            6 => FileType::Fifo,
            7 => FileType::Socket,
            _ => FileType::Unknown,
        };
        
        let name_clone = name.clone();
        Self {
            name,
            file_type: file_type_enum,
            path: if parent_path.ends_with('/') {
                format!("{}{}", parent_path, name_clone)
            } else {
                format!("{}/{}", parent_path, name_clone)
            },
        }
    }
    
    pub fn is_file(&self) -> bool {
        self.file_type == FileType::Regular
    }
    
    pub fn is_dir(&self) -> bool {
        self.file_type == FileType::Directory
    }
    
    pub fn is_symlink(&self) -> bool {
        self.file_type == FileType::Symlink
    }
    
    pub fn metadata(&self) -> Result<FileMetadata, i32> {
        FileUtils::metadata(&self.path)
    }
    
    pub fn symlink_metadata(&self) -> Result<FileMetadata, i32> {
        FileUtils::symlink_metadata(&self.path)
    }
}