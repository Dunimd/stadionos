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

#[no_mangle]
pub extern "C" fn strlen(s: *const u8) -> SizeT {
    if s.is_null() {
        return 0;
    }
    
    unsafe {
        let mut len = 0;
        let mut ptr = s;
        while *ptr != 0 {
            len += 1;
            ptr = ptr.add(1);
        }
        len
    }
}

#[no_mangle]
pub extern "C" fn strcpy(dest: *mut u8, src: *const u8) -> *mut u8 {
    if dest.is_null() || src.is_null() {
        return dest;
    }
    
    unsafe {
        let mut d = dest;
        let mut s = src;
        
        while *s != 0 {
            *d = *s;
            d = d.add(1);
            s = s.add(1);
        }
        *d = 0;
    }
    dest
}

#[no_mangle]
pub extern "C" fn memcpy(dest: *mut CVoid, src: *const CVoid, n: SizeT) -> *mut CVoid {
    if dest.is_null() || src.is_null() || n == 0 {
        return dest;
    }
    
    unsafe {
        let d = dest as *mut u8;
        let s = src as *const u8;
        
        for i in 0..n {
            *d.add(i) = *s.add(i);
        }
    }
    dest
}

#[no_mangle]
pub extern "C" fn memset(dest: *mut CVoid, c: CInt, n: SizeT) -> *mut CVoid {
    if dest.is_null() || n == 0 {
        return dest;
    }
    
    unsafe {
        let d = dest as *mut u8;
        let byte = c as u8;
        
        for i in 0..n {
            *d.add(i) = byte;
        }
    }
    dest
}

#[no_mangle]
pub extern "C" fn strcmp(s1: *const u8, s2: *const u8) -> CInt {
    if s1.is_null() || s2.is_null() {
        return 0;
    }
    
    unsafe {
        let mut p1 = s1;
        let mut p2 = s2;
        
        while *p1 != 0 && *p2 != 0 && *p1 == *p2 {
            p1 = p1.add(1);
            p2 = p2.add(1);
        }
        
        (*p1 as CInt) - (*p2 as CInt)
    }
}

#[no_mangle]
pub extern "C" fn strcat(dest: *mut u8, src: *const u8) -> *mut u8 {
    if dest.is_null() || src.is_null() {
        return dest;
    }
    
    unsafe {
        let mut d = dest;
        while *d != 0 {
            d = d.add(1);
        }
        
        let mut s = src;
        while *s != 0 {
            *d = *s;
            d = d.add(1);
            s = s.add(1);
        }
        *d = 0;
    }
    dest
}