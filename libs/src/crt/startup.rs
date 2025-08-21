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

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // 基本的程序入口
    let msg = b"StadionOS CRT: Program started\n";
    unsafe { crate::sys::syscall::sys_write(1, msg.as_ptr() as *const u8, msg.len()); }
    
    extern "C" {
        fn main() -> i32; ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此为外部声明的函数，无具体实现，属于空壳函数
    }
    
    unsafe {
        let ret = main();
        crate::sys::syscall::sys_exit(ret);
    }
}