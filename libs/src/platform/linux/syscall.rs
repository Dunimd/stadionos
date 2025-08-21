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

pub use crate::sys::syscall::*;

pub type SysCallArgs = crate::sys::syscall::CLong;
pub type SysCallNumber = crate::sys::syscall::CLong;

// 系统调用包装函数
#[inline(always)]
pub unsafe fn syscall(number: SysCallNumber, args: &[SysCallArgs]) -> SysCallArgs {
    match args.len() {
        0 => syscall0(number as usize) as SysCallArgs,
        1 => syscall1(number as usize, args[0] as usize) as SysCallArgs,
        2 => syscall2(number as usize, args[0] as usize, args[1] as usize) as SysCallArgs,
        3 => syscall3(number as usize, args[0] as usize, args[1] as usize, args[2] as usize) as SysCallArgs,
        4 => syscall4(number as usize, args[0] as usize, args[1] as usize, args[2] as usize, args[3] as usize) as SysCallArgs,
        5 => syscall5(number as usize, args[0] as usize, args[1] as usize, args[2] as usize, args[3] as usize, args[4] as usize) as SysCallArgs,
        6 => syscall6(number as usize, args[0] as usize, args[1] as usize, args[2] as usize, args[3] as usize, args[4] as usize, args[5] as usize) as SysCallArgs,
        _ => -1,
    }
}

// 低层系统调用包装（从sys::syscall重新导出)
pub use crate::sys::syscall::{
    syscall0, syscall1, syscall2, syscall3, syscall4, syscall5, syscall6,
    CInt, CLong, CVoid, SizeT, SsizeT, OffT
};

// 系统调用号重新导出
pub use crate::sys::syscall::syscall_numbers::*;