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

#![no_std]

// Provides a basic println macro (no-op in minimal build)
#[macro_export]
macro_rules! println {
    ($($arg:tt)*) => { { let _ = ($($arg)*); } };
}

// Provides the debug_info macro (no-op)
#[macro_export]
macro_rules! debug_info {
    ($($arg:tt)*) => { println!($($arg)*) };
}

pub mod math;
pub mod utils;

// Keep the crate minimal for now
pub fn init() {}

// Panic handler - general implementation
#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}