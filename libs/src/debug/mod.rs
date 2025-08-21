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

use alloc::format;
use alloc::vec::Vec;
use alloc::boxed::Box;
use alloc::string::{String, ToString};

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => (println!("[INFO] {}", format_args!($($arg)*)));
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => (println!("[WARN] {}", format_args!($($arg)*)));
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => (println!("[ERROR] {}", format_args!($($arg)*)));
}

/// 调试级别
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}

impl DebugLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Trace => "TRACE",
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
            Self::Fatal => "FATAL",
        }
    }

    pub fn from_str(level: &str) -> Option<Self> {
        match level.to_uppercase().as_str() {
            "TRACE" => Some(Self::Trace),
            "DEBUG" => Some(Self::Debug),
            "INFO" => Some(Self::Info),
            "WARN" => Some(Self::Warn),
            "ERROR" => Some(Self::Error),
            "FATAL" => Some(Self::Fatal),
            _ => None,
        }
    }
}

/// 日志记录器
pub struct Logger {
    level: DebugLevel,
    prefix: String,
    file: Option<String>,
    console: bool,
}

impl Logger {
    pub fn new(prefix: &str) -> Self {
        Self {
            level: DebugLevel::Info,
            prefix: prefix.to_string(),
            file: None,
            console: true,
        }
    }

    pub fn set_level(&mut self, level: DebugLevel) {
        self.level = level;
    }

    pub fn set_file(&mut self, file: &str) {
        self.file = Some(file.to_string());
    }

    pub fn set_console(&mut self, enable: bool) {
        self.console = enable;
    }

    pub fn log(&self, level: DebugLevel, message: &str) {
        if level as u8 >= self.level as u8 {
            let log_entry = format!(
                "[{}] [{}] {}",
                self.prefix,
                level.as_str(),
                message
            );

            if self.console {
                println!("{}", log_entry);
            }

            if let Some(ref file) = self.file {
                // 文件日志记录
                self.write_to_file(file, &log_entry);
            }
        }
    }

    pub fn trace(&self, message: &str) {
        self.log(DebugLevel::Trace, message);
    }

    pub fn debug(&self, message: &str) {
        self.log(DebugLevel::Debug, message);
    }

    pub fn info(&self, message: &str) {
        self.log(DebugLevel::Info, message);
    }

    pub fn warn(&self, message: &str) {
        self.log(DebugLevel::Warn, message);
    }

    pub fn error(&self, message: &str) {
        self.log(DebugLevel::Error, message);
    }

    pub fn fatal(&self, message: &str) {
        self.log(DebugLevel::Fatal, message);
    }

    fn write_to_file(&self, _file: &str, _content: &str) {
        // 简化的文件写入
        ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+空壳函数，仅包含注释，未实现实际的文件写入逻辑
    }
}

use core::sync::atomic::{AtomicPtr, Ordering};

/// 全局日志实例（使用原子指针避免可变静态引用警告）
static GLOBAL_LOGGER_PTR: AtomicPtr<Logger> = AtomicPtr::new(core::ptr::null_mut());

/// 初始化全局日志
pub fn init_logger(prefix: &str) {
    let logger = Box::into_raw(Box::new(Logger::new(prefix)));
    GLOBAL_LOGGER_PTR.store(logger, Ordering::Release);
}

/// 获取全局日志
pub fn get_logger() -> &'static Logger {
    let ptr = GLOBAL_LOGGER_PTR.load(Ordering::Acquire);
    if ptr.is_null() {
        panic!("Logger not initialized");
    }
    unsafe { &*ptr }
}

/// 断言工具
pub struct Assert;

impl Assert {
    pub fn is_true(condition: bool, message: &str) {
        if !condition {
            get_logger().fatal(&format!("Assertion failed: {}", message));
            panic!("Assertion failed: {}", message);
        }
    }

    pub fn is_false(condition: bool, message: &str) {
        Self::is_true(!condition, message);
    }

    pub fn is_not_null<T>(ptr: *const T, message: &str) {
        Self::is_true(!ptr.is_null(), message);
    }

    pub fn is_null<T>(ptr: *const T, message: &str) {
        Self::is_true(ptr.is_null(), message);
    }

    pub fn equals<T: PartialEq>(expected: T, actual: T, message: &str) {
        Self::is_true(expected == actual, message);
    }

    pub fn not_equals<T: PartialEq>(expected: T, actual: T, message: &str) {
        Self::is_true(expected != actual, message);
    }

    pub fn is_within_range(value: f64, min: f64, max: f64, message: &str) {
        Self::is_true(value >= min && value <= max, message);
    }
}

/// 性能分析器
pub struct Profiler {
    name: String,
    start_time: u64,
    measurements: Vec<(String, u64)>,
}

impl Profiler {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            start_time: Self::get_timestamp(),
            measurements: Vec::new(),
        }
    }

    pub fn start_measurement(&mut self, name: &str) {
        let start = Self::get_timestamp();
        self.measurements.push((name.to_string(), start));
    }

    pub fn end_measurement(&mut self, name: &str) {
        let end = Self::get_timestamp();
        if let Some(pos) = self.measurements.iter().position(|(n, _)| n == name) {
            let start = self.measurements[pos].1;
            let duration = end - start;
            get_logger().debug(&format!("[{}] {} took {}μs", self.name, name, duration));
        }
    }

    pub fn get_total_time(&self) -> u64 {
        Self::get_timestamp() - self.start_time
    }

    pub fn print_summary(&self) {
        let total = self.get_total_time();
        get_logger().info(&format!("[{}] Total execution time: {}μs", self.name, total));
    }

    fn get_timestamp() -> u64 {
        // 简化的时钟获取
        0
        ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+空壳函数，仅返回固定值0，未实现实际的时钟获取逻辑
    }
}

/// 内存分析器
pub struct MemoryProfiler {
    allocations: usize,
    deallocations: usize,
    total_allocated: usize,
    total_deallocated: usize,
    current_usage: usize,
    peak_usage: usize,
}

impl MemoryProfiler {
    pub fn new() -> Self {
        Self {
            allocations: 0,
            deallocations: 0,
            total_allocated: 0,
            total_deallocated: 0,
            current_usage: 0,
            peak_usage: 0,
        }
    }

    pub fn record_allocation(&mut self, size: usize) {
        self.allocations += 1;
        self.total_allocated += size;
        self.current_usage += size;
        self.peak_usage = self.peak_usage.max(self.current_usage);
    }

    pub fn record_deallocation(&mut self, size: usize) {
        self.deallocations += 1;
        self.total_deallocated += size;
        self.current_usage -= size;
    }

    pub fn print_summary(&self) {
        get_logger().info("=== Memory Usage Summary ===");
        get_logger().info(&format!("Allocations: {}", self.allocations));
        get_logger().info(&format!("Deallocations: {}", self.deallocations));
        get_logger().info(&format!("Total allocated: {} bytes", self.total_allocated));
        get_logger().info(&format!("Total deallocated: {} bytes", self.total_deallocated));
        get_logger().info(&format!("Current usage: {} bytes", self.current_usage));
        get_logger().info(&format!("Peak usage: {} bytes", self.peak_usage));
        
        if self.allocations != self.deallocations {
            get_logger().warn("Memory leak detected!");
        }
    }
}

/// 调用栈跟踪
pub struct CallStackTracer {
    stack: Vec<String>,
}

impl CallStackTracer {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
        }
    }

    pub fn enter(&mut self, function: &str) {
        self.stack.push(function.to_string());
        get_logger().debug(&format!(
            "Enter: {}",
            self.stack.join(" -> ")
        ));
    }

    pub fn exit(&mut self, function: &str) {
        if let Some(last) = self.stack.last() {
            if last == function {
                self.stack.pop();
                get_logger().debug(&format!(
                    "Exit: {}",
                    if self.stack.is_empty() {
                        "<empty>".to_string()
                    } else {
                        self.stack.join(" -> ")
                    }
                ));
            }
        }
    }

    pub fn print_stack(&self) {
        get_logger().info(&format!("Current call stack: {}", self.stack.join(" -> ")));
    }
}

/// 代码覆盖率工具
pub struct CoverageTracker {
    covered_lines: Vec<(String, u32)>,
    total_lines: usize,
}

impl CoverageTracker {
    pub fn new() -> Self {
        Self {
            covered_lines: Vec::new(),
            total_lines: 0,
        }
    }

    pub fn record_line(&mut self, file: &str, line: u32) {
        let location = (file.to_string(), line);
        if !self.covered_lines.contains(&location) {
            self.covered_lines.push(location);
        }
    }

    pub fn set_total_lines(&mut self, total: usize) {
        self.total_lines = total;
    }

    pub fn get_coverage_percentage(&self) -> f64 {
        if self.total_lines == 0 {
            return 0.0;
        }
        (self.covered_lines.len() as f64 / self.total_lines as f64) * 100.0
    }

    pub fn print_summary(&self) {
        let percentage = self.get_coverage_percentage();
        get_logger().info(&format!("Code coverage: {:.2}%", percentage));
        get_logger().info(&format!("Covered lines: {}", self.covered_lines.len()));
        get_logger().info(&format!("Total lines: {}", self.total_lines));
    }
}

/// 调试宏
#[macro_export]
macro_rules! debug_trace {
    ($($arg:tt)*) => {
        $crate::debug::get_logger().trace(&format!($($arg)*))
    };
}

#[macro_export]
macro_rules! debug_debug {
    ($($arg:tt)*) => {
        $crate::debug::get_logger().debug(&format!($($arg)*))
    };
}



#[macro_export]
macro_rules! debug_warn {
    ($($arg:tt)*) => {
        $crate::debug::get_logger().warn(&format!($($arg)*))
    };
}

#[macro_export]
macro_rules! debug_error {
    ($($arg:tt)*) => {
        $crate::debug::get_logger().error(&format!($($arg)*))
    };
}

#[macro_export]
macro_rules! debug_fatal {
    ($($arg:tt)*) => {
        $crate::debug::get_logger().fatal(&format!($($arg)*))
    };
}

/// 性能分析宏
#[macro_export]
macro_rules! profile_function {
    () => {
        let _profiler = $crate::debug::Profiler::new(module_path!());
    };
}

/// 内存调试宏
#[macro_export]
macro_rules! debug_memory {
    ($expr:expr) => {
        {
            let mut profiler = $crate::debug::MemoryProfiler::new();
            let result = $expr;
            profiler.print_summary();
            result
        }
    };
}

/// 断言宏
#[macro_export]
macro_rules! debug_assert_not_null {
    ($ptr:expr) => {
        $crate::debug::Assert::is_not_null($ptr, stringify!($ptr))
    };
}

/// C兼容的调试API
#[no_mangle]
pub extern "C" fn stadion_debug_init(prefix: *const u8) {
    if !prefix.is_null() {
        let prefix_str = unsafe { core::ffi::CStr::from_ptr(prefix as *const i8) };
        if let Ok(prefix) = prefix_str.to_str() {
            init_logger(prefix);
        }
    }
}

#[no_mangle]
pub extern "C" fn stadion_debug_log(level: u32, message: *const u8) {
    if !message.is_null() {
        let msg_str = unsafe { core::ffi::CStr::from_ptr(message as *const i8) };
        if let Ok(msg) = msg_str.to_str() {
            let level = match level {
                0 => DebugLevel::Trace,
                1 => DebugLevel::Debug,
                2 => DebugLevel::Info,
                3 => DebugLevel::Warn,
                4 => DebugLevel::Error,
                5 => DebugLevel::Fatal,
                _ => DebugLevel::Info,
            };
            get_logger().log(level, msg);
        }
    }
}

#[no_mangle]
pub extern "C" fn stadion_debug_profiler_new(name: *const u8) -> *mut Profiler {
    if !name.is_null() {
        let name_str = unsafe { core::ffi::CStr::from_ptr(name as *const i8) };
        if let Ok(name) = name_str.to_str() {
            return Box::into_raw(Box::new(Profiler::new(name)));
        }
    }
    core::ptr::null_mut()
}

#[no_mangle]
pub extern "C" fn stadion_debug_profiler_free(profiler: *mut Profiler) {
    if !profiler.is_null() {
        unsafe { let _ = Box::from_raw(profiler); };
    }
}

#[no_mangle]
pub extern "C" fn stadion_debug_profiler_start(profiler: *mut Profiler, name: *const u8) {
    if !profiler.is_null() && !name.is_null() {
        let name_str = unsafe { core::ffi::CStr::from_ptr(name as *const i8) };
        if let Ok(name) = name_str.to_str() {
            unsafe { (*profiler).start_measurement(name) };
        }
    }
}

#[no_mangle]
pub extern "C" fn stadion_debug_profiler_end(profiler: *mut Profiler, name: *const u8) {
    if !profiler.is_null() && !name.is_null() {
        let name_str = unsafe { core::ffi::CStr::from_ptr(name as *const i8) };
        if let Ok(name) = name_str.to_str() {
            unsafe { (*profiler).end_measurement(name) };
        }
    }
}