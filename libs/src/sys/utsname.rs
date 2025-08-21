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

/// 系统信息结构体
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UtsName {
    pub sysname: [CChar; 65],
    pub nodename: [CChar; 65],
    pub release: [CChar; 65],
    pub version: [CChar; 65],
    pub machine: [CChar; 65],
    pub domainname: [CChar; 65],
}

impl UtsName {
    pub fn new() -> Self {
        Self {
            sysname: [0; 65],
            nodename: [0; 65],
            release: [0; 65],
            version: [0; 65],
            machine: [0; 65],
            domainname: [0; 65],
        }
    }

    pub fn sysname(&self) -> &str {
        unsafe {
            let len = self.sysname.iter().position(|&c| c == 0).unwrap_or(64);
            core::str::from_utf8_unchecked(core::slice::from_raw_parts(self.sysname[..len].as_ptr() as *const u8, len))
        }
    }

    pub fn nodename(&self) -> &str {
        unsafe {
            let len = self.nodename.iter().position(|&c| c == 0).unwrap_or(64);
            core::str::from_utf8_unchecked(core::slice::from_raw_parts(self.nodename[..len].as_ptr() as *const u8, len))
        }
    }

    pub fn release(&self) -> &str {
        unsafe {
            let len = self.release.iter().position(|&c| c == 0).unwrap_or(64);
            core::str::from_utf8_unchecked(core::slice::from_raw_parts(self.release[..len].as_ptr() as *const u8, len))
        }
    }

    pub fn version(&self) -> &str {
        unsafe {
            let len = self.version.iter().position(|&c| c == 0).unwrap_or(64);
            core::str::from_utf8_unchecked(core::slice::from_raw_parts(self.version[..len].as_ptr() as *const u8, len))
        }
    }

    pub fn machine(&self) -> &str {
        unsafe {
            let len = self.machine.iter().position(|&c| c == 0).unwrap_or(64);
            core::str::from_utf8_unchecked(core::slice::from_raw_parts(self.machine[..len].as_ptr() as *const u8, len))
        }
    }

    pub fn domainname(&self) -> &str {
        unsafe {
            let len = self.domainname.iter().position(|&c| c == 0).unwrap_or(64);
            core::str::from_utf8_unchecked(core::slice::from_raw_parts(self.domainname[..len].as_ptr() as *const u8, len))
        }
    }
}