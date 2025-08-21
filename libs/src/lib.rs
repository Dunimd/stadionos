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
extern crate alloc;

// Provides a basic println macro
#[macro_export]
macro_rules! println {
    ($($arg:tt)*) => {
        {
            use alloc::format;
            let s = format!($($arg)*);
            let bytes = s.as_bytes();
            unsafe {
                $crate::sys::syscall::sys_write(1, bytes.as_ptr(), bytes.len());
            }
        }
    };
}

// Provides the debug_info macro
#[macro_export]
macro_rules! debug_info {
    ($($arg:tt)*) => {
        println!($($arg)*)
    };
}

// Expose modules - core system functions
pub mod types;
pub mod sys;
pub mod rt;

// Third-party dependencies
pub use spin;

// Core modules
pub mod allocator;
pub mod audio;
pub mod config;
pub mod crt;
pub mod debug;
pub mod device;
pub mod display;
pub mod event;
pub mod fs;
pub mod graphics;
pub mod i18n;
pub mod input;
pub mod libc;
pub mod math;
pub mod net;
pub mod package;
pub mod platform;
pub mod process;
pub mod security;
pub mod thread;
pub mod ui;
pub mod utils;
pub mod wlroots;
pub mod wayland;

// Initialization
pub fn init() {
    event::init();
}

// Panic handler - general implementation
#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo) -> ! {
    // Simple panic handling without relying on formatted output
    loop {
        core::hint::spin_loop();
    }
}