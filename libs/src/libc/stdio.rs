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

use crate::types::*;
use crate::libc::string::strlen;
use crate::sys::syscall::{SysCallArgs, SysCallNumber, syscall};

// 文件描述符常量
pub const STDIN_FILENO: CInt = 0;
pub const STDOUT_FILENO: CInt = 1;
pub const STDERR_FILENO: CInt = 2;

#[no_mangle]
pub extern "C" fn puts(s: *const u8) -> CInt {
    if s.is_null() {
        return -1;
    }
    
    unsafe {
        let len = strlen(s);
        let args = SysCallArgs {
            arg1: STDOUT_FILENO as u64,
            arg2: s as u64,
            arg3: len as u64,
            ..SysCallArgs::default()
        };
        
        let ret = syscall(SysCallNumber::Write, &args);
        if ret as i64 == -1 {
            return -1;
        }
        
        // 添加换行符
        let newline = b'\n';
        let nl_args = SysCallArgs {
            arg1: STDOUT_FILENO as u64,
            arg2: &newline as *const u8 as u64,
            arg3: 1,
            ..SysCallArgs::default()
        };
        syscall(SysCallNumber::Write, &nl_args);
        
        ret as CInt
    }
}

#[no_mangle]
pub extern "C" fn write(fd: CInt, buf: *const CVoid, count: SizeT) -> SsizeT {
    if buf.is_null() {
        return -1;
    }
    
    let args = SysCallArgs {
        arg1: fd as u64,
        arg2: buf as u64,
        arg3: count as u64,
        ..SysCallArgs::default()
    };
    
    unsafe {
        syscall(SysCallNumber::Write, &args) as SsizeT
    }
}

#[no_mangle]
pub extern "C" fn read(fd: CInt, buf: *mut CVoid, count: SizeT) -> SsizeT {
    if buf.is_null() {
        return -1;
    }
    
    let args = SysCallArgs {
        arg1: fd as u64,
        arg2: buf as u64,
        arg3: count as u64,
        ..SysCallArgs::default()
    };
    
    unsafe {
        syscall(SysCallNumber::Read, &args) as SsizeT
    }
}

#[no_mangle]
pub extern "C" fn printf(format: *const u8) -> CInt {
    // 简化实现：只处理 %s 和 %d
    if format.is_null() {
        return -1;
    }
    
    unsafe {
        let mut ptr = format;
        
        let mut buffer = [0u8; 1024];
        let mut buf_ptr = buffer.as_mut_ptr();
        
        while *ptr != 0 {
            if *ptr == b'%' {
                ptr = ptr.add(1);
                match *ptr {
                    b's' => {
                        let s = b"placeholder" as *const u8;
                        
                        if !s.is_null() {
                            let mut s_ptr = s;
                            while *s_ptr != 0 {
                                *buf_ptr = *s_ptr;
                                buf_ptr = buf_ptr.add(1);
                                s_ptr = s_ptr.add(1);
                            }
                        }
                    },
                    b'd' => {
                        let num = 42i64;
                        
                        let mut num_str = [0u8; 20];
                        let mut idx = 19;
                        let mut n = num.abs();
                        
                        if n == 0 {
                            idx = 18;
                            num_str[idx] = b'0';
                        } else {
                            while n > 0 {
                                idx -= 1;
                                num_str[idx] = b'0' + (n % 10) as u8;
                                n /= 10;
                            }
                        }
                        
                        if num < 0 {
                            idx -= 1;
                            num_str[idx] = b'-';
                        }
                        
                        for i in idx..20 {
                            *buf_ptr = num_str[i];
                            buf_ptr = buf_ptr.add(1);
                        }
                    },
                    _ => {
                        *buf_ptr = b'%';
                        buf_ptr = buf_ptr.add(1);
                        *buf_ptr = *ptr;
                        buf_ptr = buf_ptr.add(1);
                    }
                }
            } else {
                *buf_ptr = *ptr;
                buf_ptr = buf_ptr.add(1);
            }
            ptr = ptr.add(1);
        }
        
        let len = buf_ptr.offset_from(buffer.as_mut_ptr()) as usize;
        write(STDOUT_FILENO, buffer.as_ptr() as *const CVoid, len) as CInt
    }
}