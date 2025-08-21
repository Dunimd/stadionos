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
use crate::sys::syscall::{SysCallArgs, SysCallNumber, syscall};

// 进程控制
#[no_mangle]
pub extern "C" fn exit(status: CInt) -> ! {
    let args = SysCallArgs {
        arg1: status as u64,
        ..SysCallArgs::default()
    };
    
    unsafe {
        syscall(SysCallNumber::Exit, &args);
    }
    loop {}
}

#[no_mangle]
pub extern "C" fn getpid() -> CInt {
    unsafe {
        syscall(SysCallNumber::Getpid, &SysCallArgs::default()) as CInt
    }
}

// 内存管理
#[no_mangle]
pub extern "C" fn malloc(size: SizeT) -> *mut CVoid {
    if size == 0 {
        return core::ptr::null_mut();
    }
    
    let args = SysCallArgs {
        arg1: 0, // addr = NULL (让内核选择地址)
        arg2: size as u64,
        arg3: 0x3, // PROT_READ | PROT_WRITE
        arg4: 0x22, // MAP_PRIVATE | MAP_ANONYMOUS
        arg5: 0xFFFFFFFF, // fd = -1
        arg6: 0, // offset = 0
    };
    
    let ptr = unsafe { syscall(SysCallNumber::Mmap, &args) };
    if ptr as i64 == -1 {
        core::ptr::null_mut()
    } else {
        ptr as *mut CVoid
    }
}

#[no_mangle]
pub extern "C" fn free(ptr: *mut CVoid) {
    if ptr.is_null() {
        return;
    }
    
    let args = SysCallArgs {
        arg1: ptr as u64,
        arg2: 0x1000, // 页大小
        ..SysCallArgs::default()
    };
    
    unsafe {
        syscall(SysCallNumber::Munmap, &args);
    }
}

// 字符串转换
#[no_mangle]
pub extern "C" fn atoi(s: *const u8) -> CInt {
    if s.is_null() {
        return 0;
    }
    
    unsafe {
        let mut result = 0;
        let mut sign = 1;
        let mut ptr = s;
        
        while *ptr == b' ' || *ptr == b'\t' || *ptr == b'\n' {
            ptr = ptr.add(1);
        }
        
        if *ptr == b'-' {
            sign = -1;
            ptr = ptr.add(1);
        } else if *ptr == b'+' {
            ptr = ptr.add(1);
        }
        
        while *ptr >= b'0' && *ptr <= b'9' {
            result = result * 10 + (*ptr - b'0') as CInt;
            ptr = ptr.add(1);
        }
        
        result * sign
    }
}

#[no_mangle]
pub extern "C" fn abs(i: CInt) -> CInt {
    i.abs()
}