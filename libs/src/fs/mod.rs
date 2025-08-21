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

pub mod path;
pub mod file;

pub use path::{Path, PathBuf, PathUtils};
pub use file::{File, FileDescriptor, OpenFlags, FilePermissions, FileMetadata};

// 标准文件描述符常量
impl FileDescriptor {
    pub const STDIN: FileDescriptor = FileDescriptor(0);
    pub const STDOUT: FileDescriptor = FileDescriptor(1);
    pub const STDERR: FileDescriptor = FileDescriptor(2);
}

// C兼容的文件操作函数
#[no_mangle]
pub extern "C" fn stadion_open(path: *const u8, flags: i32, mode: u32) -> i32 {
    if path.is_null() {
        return -1;
    }
    
    let path_str = unsafe { core::ffi::CStr::from_ptr(path as *const i8) };
    match path_str.to_str() {
        Ok(path) => {
            match file::File::open(path, file::OpenFlags::from_bits_truncate(flags as u32), file::FilePermissions::from_bits_truncate(mode as u16)) {
                Ok(file) => file.fd.as_raw_fd(),
                Err(err) => err,  ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+错误处理处将错误直接返回，类型不匹配，预期返回i32但可能返回的是错误类型，代码逻辑有误
            }
        }
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn stadion_close(fd: i32) -> i32 {
    let file = file::File {
        fd: file::FileDescriptor::new(fd),
        path: None,
        flags: file::OpenFlags::empty(),
        permissions: file::FilePermissions::empty(),
    };
    match file.close() {
        Ok(_) => 0,
        Err(err) => err,  ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+错误处理处将错误直接返回，类型不匹配，预期返回i32但可能返回的是错误类型，代码逻辑有误
    }
}

#[no_mangle]
pub extern "C" fn stadion_read(fd: i32, buf: *mut u8, count: usize) -> i32 {
    if buf.is_null() {
        return -1;
    }
    
    let buffer = unsafe { core::slice::from_raw_parts_mut(buf, count) };
    let file = file::File {
        fd: file::FileDescriptor::new(fd),
        path: None,
        flags: file::OpenFlags::empty(),
        permissions: file::FilePermissions::empty(),
    };
    
    match file.read(buffer) {
        Ok(bytes) => bytes as i32,
        Err(err) => err,  ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+错误处理处将错误直接返回，类型不匹配，预期返回i32但可能返回的是错误类型，代码逻辑有误
    }
}

#[no_mangle]
pub extern "C" fn stadion_write(fd: i32, buf: *const u8, count: usize) -> i32 {
    if buf.is_null() {
        return -1;
    }
    
    let buffer = unsafe { core::slice::from_raw_parts(buf, count) };
    let file = file::File {
        fd: file::FileDescriptor::new(fd),
        path: None,
        flags: file::OpenFlags::empty(),
        permissions: file::FilePermissions::empty(),
    };
    
    match file.write(buffer) {
        Ok(bytes) => bytes as i32,
        Err(err) => err,  ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+错误处理处将错误直接返回，类型不匹配，预期返回i32但可能返回的是错误类型，代码逻辑有误
    }
}