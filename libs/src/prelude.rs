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

pub use crate::sys::types::{Timespec, Timeval, Stat, Sockaddr, SockaddrIn};
pub use crate::types::{ErrorCode, Handle, PhysAddr, VirtAddr, NanoTime, MicroTime, MilliTime};
pub use alloc::{boxed::Box,collections::{BTreeMap, BTreeSet, VecDeque},format,rc::Rc,string::{String, ToString},sync::Arc,vec::Vec,};
pub use core::{convert::{TryFrom, TryInto},default::Default,fmt::{self, Debug, Display, Formatter},marker::{Copy, PhantomData},mem,ops::{Deref, DerefMut, Drop},option::Option,result::Result,slice,str,};

// System information constants - Version and platform identification
/// StadionOS version number
pub const STADION_VERSION: &str = env!("CARGO_PKG_VERSION");
/// StadionOS project name
pub const STADION_NAME: &str = env!("CARGO_PKG_NAME");
/// Build timestamp
pub const BUILD_TIMESTAMP: &str = env!("VERGEN_BUILD_TIMESTAMP");
/// Git commit hash
pub const GIT_SHA: &str = env!("VERGEN_GIT_SHA");

// Platform-specific exports - Architecture and operating system adaptation
#[cfg(target_os = "linux")]
pub use crate::platform::linux::*;

#[cfg(target_os = "windows")]
pub use crate::platform::windows::*;

#[cfg(target_arch = "x86_64")]
pub use crate::platform::x86_64::*;

#[cfg(target_arch = "aarch64")]
pub use crate::platform::aarch64::*;

// Core system functions - User-space runtime lifecycle management
/// Initialize the user-space runtime environment.
#[inline]
pub fn init() -> SysResult<()> {
    crate::crt::init()
}

/// Gracefully exit the user-space environment.
#[inline]
pub fn exit(code: i32) -> ! {
    crate::crt::exit(code)
}

/// Get the system uptime in milliseconds.
#[inline]
pub fn uptime() -> MilliTime {
    MilliTime::new(crate::rt::time::TimeUtils::timestamp_ms())
}

/// Get the high-precision timestamp in nanoseconds.
#[inline]
pub fn timestamp() -> NanoTime {
    NanoTime::new(crate::rt::time::TimeUtils::timestamp_ns())
}

// Memory management tools - Safe and efficient memory operations
/// Allocate a memory block of the specified size.
/// 
/// # Safety
/// The returned pointer must be freed via `dealloc` after use.
#[inline]
pub unsafe fn alloc(size: usize) -> *mut u8 {
    crate::allocator::alloc(size)
}

/// Free a previously allocated memory block.
/// 
/// # Safety
/// Must pass a pointer and size previously allocated via `alloc`.
#[inline]
pub unsafe fn dealloc(ptr: *mut u8, size: usize) {
    crate::allocator::dealloc(ptr, size)
}

/// Reallocate a memory block to a new size.
/// 
/// # Safety
/// Must pass a pointer and old size previously allocated via `alloc`.
#[inline]
pub unsafe fn realloc(ptr: *mut u8, old_size: usize, new_size: usize) -> *mut u8 {
    crate::allocator::realloc(ptr, old_size, new_size)
}

/// Create a zero-initialized Box.
#[inline]
pub fn box_zeroed<T>() -> Box<T> {
    unsafe { Box::new_zeroed().assume_init() }
}

// File system tools - Concise and efficient file operations
/// Read file contents into a byte vector.
#[inline]
pub fn read_file(path: impl AsRef<str>) -> SysResult<Vec<u8>> {
    crate::fs::read_file(path.as_ref())
}

/// Write byte data to a file.
#[inline]
pub fn write_file(path: impl AsRef<str>, data: &[u8]) -> SysResult<()> {
    crate::fs::write_file(path.as_ref(), data)
}

/// Read file contents into a string.
#[inline]
pub fn read_string(path: impl AsRef<str>) -> SysResult<String> {
    let bytes = read_file(path)?;
    String::from_utf8(bytes).map_err(|_| ErrorCode::EINVAL)
}

/// Create a directory (recursively create parent directories if necessary).
#[inline]
pub fn create_dir(path: impl AsRef<str>) -> SysResult<()> {
    crate::fs::create_dir(path.as_ref())
}

/// Remove an empty directory.
#[inline]
pub fn remove_dir(path: impl AsRef<str>) -> SysResult<()> {
    crate::fs::remove_dir(path.as_ref())
}

/// Remove a file.
#[inline]
pub fn remove_file(path: impl AsRef<str>) -> SysResult<()> {
    crate::fs::remove_file(path.as_ref())
}

// Network tools - Modern network operations
/// Perform an HTTP GET request.
#[inline]
pub fn http_get(url: impl AsRef<str>) -> SysResult<Vec<u8>> {
    crate::net::http::get(url.as_ref())
}

/// Perform an HTTP POST request.
#[inline]
pub fn http_post(url: impl AsRef<str>, data: &[u8]) -> SysResult<Vec<u8>> {
    crate::net::http::post(url.as_ref(), data)
}

/// Perform an HTTP POST request and send JSON data.
#[inline]
pub fn http_post_json(url: impl AsRef<str>, json: &str) -> SysResult<Vec<u8>> {
    crate::net::http::post_json(url.as_ref(), json)
}

/// Establish a TCP connection.
#[inline]
pub fn tcp_connect(addr: impl AsRef<str>) -> SysResult<crate::net::TcpStream> {
    crate::net::TcpStream::connect(addr.as_ref())
}

// Graphics and UI tools - Modern interface development
/// Create a new window.
#[inline]
pub fn create_window(title: impl AsRef<str>, width: u32, height: u32) -> SysResult<crate::ui::Window> {
    crate::ui::Window::new(title.as_ref(), width, height)
}

/// Create a canvas.
#[inline]
pub fn create_canvas(width: u32, height: u32) -> crate::graphics::Canvas {
    crate::graphics::Canvas::new(width, height)
}

/// Load an image file.
#[inline]
pub fn load_image(path: impl AsRef<str>) -> SysResult<crate::graphics::Image> {
    crate::graphics::Image::from_file(path.as_ref())
}

// Input tools - Unified event handling
/// Check if a key is pressed.
#[inline]
pub fn is_key_pressed(key: crate::input::Key) -> bool {
    crate::input::get_key_state(key)
}

/// Get the mouse position.
#[inline]
pub fn mouse_position() -> (i32, i32) {
    crate::input::get_mouse_pos()
}

// Audio tools - Concise audio playback
/// Play an audio file.
#[inline]
pub fn play_audio(path: impl AsRef<str>) -> SysResult<()> {
    crate::audio::play_sound(path.as_ref())
}

/// Stop the currently playing audio.
#[inline]
pub fn stop_audio() {
    crate::audio::stop_sound()
}

// Debugging and logging tools - Professional development experience
/// Set the debug level.
#[inline]
pub fn set_debug_level(level: crate::debug::DebugLevel) {
    crate::debug::set_debug_level(level)
}

/// Get the current debug level.
#[inline]
pub fn debug_level() -> crate::debug::DebugLevel {
    crate::debug::get_debug_level()
}

// Internationalization tools - Global application support
/// Set the current language.
#[inline]
pub fn set_language(lang: impl AsRef<str>) {
    crate::i18n::set_language(lang.as_ref())
}

/// Translate a text.
#[inline]
pub fn tr(key: impl AsRef<str>) -> String {
    crate::i18n::translate(key.as_ref())
}

// Package management tools - Modern dependency management
/// Install a package of the specified version.
#[inline]
pub fn install_package(name: impl AsRef<str>, version: impl AsRef<str>) -> SysResult<()> {
    crate::package::install(name.as_ref(), version.as_ref())
}

/// Update a specified package to the latest version.
#[inline]
pub fn update_package(name: impl AsRef<str>) -> SysResult<()> {
    crate::package::update(name.as_ref())
}

// Professional macro tools - Improve development efficiency
/// Assertion macro with detailed error information.
#[macro_export]
macro_rules! ensure {
    ($cond:expr) => {
        if !$cond {
            return Err($crate::types::ErrorCode::EINVAL);
        }
    };
    ($cond:expr, $msg:expr) => {
        if !$cond {
            $crate::debug::error!("Assertion failed: {}", $msg);
            return Err($crate::types::ErrorCode::EINVAL);
        }
    };
}

/// Debug assertion macro that only takes effect in debug mode.
#[macro_export]
macro_rules! debug_ensure {
    ($cond:expr) => {
        if cfg!(debug_assertions) && !$cond {
            $crate::debug::error!("Debug assertion failed: {}", stringify!($cond));
            return Err($crate::types::ErrorCode::EINVAL);
        }
    };
}

/// Macro to safely create a Box.
#[macro_export]
macro_rules! boxed {
    ($val:expr) => {
        Box::new($val)
    };
}

/// Macro to create a zero-initialized Box.
#[macro_export]
macro_rules! boxed_zeroed {
    ($t:ty) => {{
        let layout = core::alloc::Layout::new::<$t>();
        unsafe {
            let ptr = alloc::alloc::alloc_zeroed(layout) as *mut $t;
            if ptr.is_null() {
                Err($crate::types::ErrorCode::ENOMEM)
            } else {
                Ok(Box::from_raw(ptr))
            }
        }
    }};
}

/// Error handling macro for elegant error propagation.
#[macro_export]
macro_rules! bail {
    ($msg:expr) => {
        $crate::debug::error!("Error: {}", $msg);
        return Err($crate::types::ErrorCode::EINVAL);
    };
    ($code:expr, $msg:expr) => {
        $crate::debug::error!("Error {}: {}", $code.as_i32(), $msg);
        return Err($code);
    };
}

/// Logging macro for a structured logging system.
#[macro_export]
macro_rules! log {
    ($level:expr, $($arg:tt)*) => {{
        let message = format!($($arg)*);
        crate::debug::log($level, &message);
    }};
}

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {{
        let message = format!($($arg)*);
        crate::debug::log($crate::debug::DebugLevel::Info, &message);
    }};
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {{
        let message = format!($($arg)*);
        crate::debug::log($crate::debug::DebugLevel::Warn, &message);
    }};
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {{
        let message = format!($($arg)*);
        crate::debug::log($crate::debug::DebugLevel::Error, &message);
    }};
}

#[macro_export]
macro_rules! trace {
    ($($arg:tt)*) => {{
        let message = format!($($arg)*);
        crate::debug::log($crate::debug::DebugLevel::Trace, &message);
    }};
}

/// Performance timing macro for precise performance analysis.
#[macro_export]
macro_rules! timeit {
    ($name:expr, $block:expr) => {{
        let start = crate::rt::time::TimeUtils::timestamp_ns();
        let result = $block;
        let elapsed = crate::rt::time::TimeUtils::timestamp_ns() - start;
        crate::debug::log(
            $crate::debug::DebugLevel::Info,
            &format!("{} completed in {}μs", $name, elapsed / 1000)
        );
        result
    }};
}

/// Test macro for an integrated test framework.
#[macro_export]
macro_rules! test_case {
    ($name:expr, $block:expr) => {{
        crate::debug::info!("🟧\tRunning test: {}", $name);
        let start = crate::rt::time::TimeUtils::timestamp_ns();
        let result = core::panic::catch_unwind(|| $block);
        let elapsed = crate::rt::time::TimeUtils::timestamp_ns() - start;
        
        match result {
            Ok(true) => {
                crate::debug::info!("✅\tTest passed: {} ({}μs)", $name, elapsed / 1000);
                true
            }
            Ok(false) => {
                crate::debug::error!("❌\tTest failed: {} ({}μs)", $name, elapsed / 1000);
                false
            }
            Err(_) => {
                crate::debug::error!("🟧\tTest panicked: {} ({}μs)", $name, elapsed / 1000);
                false
            }
        }
    }};
}

/// Conditional compilation macro for platform adaptation.
#[macro_export]
macro_rules! cfg_if {
    ($($cfg:meta => $expr:expr),+ $(,)?) => {{
        $(
            #[cfg($cfg)]
            { $expr }
        )+
    }};
}