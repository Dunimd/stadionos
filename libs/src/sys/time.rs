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
use alloc::vec::Vec;

/// 时间戳结构
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct TimeSpec {
    pub tv_sec: i64,   // 秒
    pub tv_nsec: i64,  // 纳秒
}

impl TimeSpec {
    pub const fn new(sec: i64, nsec: i64) -> Self {
        TimeSpec {
            tv_sec: sec,
            tv_nsec: nsec,
        }
    }

    pub const fn zero() -> Self {
        TimeSpec::new(0, 0)
    }

    pub fn duration(&self) -> core::time::Duration {
        core::time::Duration::new(self.tv_sec as u64, self.tv_nsec as u32)
    }

    pub fn from_duration(duration: core::time::Duration) -> Self {
        TimeSpec::new(
            duration.as_secs() as i64,
            duration.subsec_nanos() as i64,
        )
    }
}

/// 时间区间结构
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct TimeVal {
    pub tv_sec: i64,   // 秒
    pub tv_usec: i64,  // 微秒
}

impl TimeVal {
    pub const fn new(sec: i64, usec: i64) -> Self {
        TimeVal {
            tv_sec: sec,
            tv_usec: usec,
        }
    }

    pub const fn zero() -> Self {
        TimeVal::new(0, 0)
    }

    pub fn duration(&self) -> core::time::Duration {
        core::time::Duration::new(
            self.tv_sec as u64,
            (self.tv_usec * 1000) as u32,
        )
    }
}

/// 时钟类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ClockId {
    Realtime = 0,           // CLOCK_REALTIME
    Monotonic = 1,          // CLOCK_MONOTONIC
    ProcessCputimeId = 2,   // CLOCK_PROCESS_CPUTIME_ID
    ThreadCputimeId = 3,    // CLOCK_THREAD_CPUTIME_ID
}

/// 时间工具类
pub struct TimeUtils;

impl TimeUtils {
    /// 获取当前时间
    pub fn now(clock: ClockId) -> Result<TimeSpec, i32> {
        let mut ts = TimeSpec::zero();
        let result = unsafe {
            crate::sys::syscall::sys_clock_gettime(clock as i32, &mut ts as *mut TimeSpec as *mut CVoid)
        };
        
        if result == 0 {
            Ok(ts)
        } else {
            Err(result)
        }
    }

    /// 获取高精度时间
    pub fn now_precise() -> Result<TimeSpec, i32> {
        Self::now(ClockId::Monotonic)
    }

    /// 获取单调时间
    pub fn get_monotonic_time() -> Result<TimeSpec, i32> {
        Self::now(ClockId::Monotonic)
    }

    /// 获取系统时间
    pub fn system_time() -> Result<TimeSpec, i32> {
        Self::now(ClockId::Realtime)
    }

    /// 睡眠指定时间
    pub fn sleep(duration: core::time::Duration) -> Result<(), i32> {
        let ts = TimeSpec::from_duration(duration);
        let result = unsafe {
            let sys_ts = crate::sys::types::Timespec {
                tv_sec: ts.tv_sec,
                tv_nsec: ts.tv_nsec,
            };
            crate::sys::syscall::sys_nanosleep(&sys_ts as *const crate::sys::types::Timespec, core::ptr::null_mut())
        };
        
        if result == 0 {
            Ok(())
        } else {
            Err(result)
        }
    }

    /// 高精度睡眠
    pub fn sleep_precise(duration: core::time::Duration) -> Result<(), i32> {
        Self::sleep(duration)
    }

    /// 获取时间戳（毫秒）
    pub fn timestamp_ms() -> Result<u64, i32> {
        let ts = Self::now_precise()?;
        Ok((ts.tv_sec * 1000 + ts.tv_nsec / 1_000_000) as u64)
    }

    /// 获取时间戳（微秒）
    pub fn timestamp_us() -> Result<u64, i32> {
        let ts = Self::now_precise()?;
        Ok((ts.tv_sec * 1_000_000 + ts.tv_nsec / 1000) as u64)
    }

    /// 获取时间戳（纳秒）
    pub fn timestamp_ns() -> Result<u64, i32> {
        let ts = Self::now_precise()?;
        Ok((ts.tv_sec * 1_000_000_000 + ts.tv_nsec) as u64)
    }
}

/// 定时器管理器
pub struct TimerManager {
    timers: Vec<Timer>,
}

#[derive(Debug, Clone)]
pub struct Timer {
    pub id: u32,
    pub interval: core::time::Duration,
    pub callback: fn(),
    pub active: bool,
}

impl TimerManager {
    pub fn new() -> Self {
        TimerManager {
            timers: Vec::new(),
        }
    }

    pub fn create_timer(&mut self, interval: core::time::Duration, callback: fn()) -> u32 {
        let id = self.timers.len() as u32;
        let timer = Timer {
            id,
            interval,
            callback,
            active: true,
        };
        self.timers.push(timer);
        id
    }

    pub fn start_timer(&mut self, id: u32) -> Result<(), i32> {
        if let Some(timer) = self.timers.get_mut(id as usize) {
            timer.active = true;
            Ok(())
        } else {
            Err(-1)
        }
    }

    pub fn stop_timer(&mut self, id: u32) -> Result<(), i32> {
        if let Some(timer) = self.timers.get_mut(id as usize) {
            timer.active = false;
            Ok(())
        } else {
            Err(-1)
        }
    }

    pub fn remove_timer(&mut self, id: u32) -> Result<(), i32> {
        if (id as usize) < self.timers.len() {
            self.timers.remove(id as usize);
            Ok(())
        } else {
            Err(-1)
        }
    }
}

// C兼容的时间API
#[no_mangle]
pub extern "C" fn stadion_time_now() -> i64 {
    match TimeUtils::timestamp_ms() {
        Ok(ts) => ts as i64,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn stadion_time_sleep(ms: u64) -> i32 {
    let duration = core::time::Duration::from_millis(ms);
    match TimeUtils::sleep(duration) {
        Ok(_) => 0,
        Err(e) => e,
    }
}

#[no_mangle]
pub extern "C" fn stadion_time_get_monotonic(ts: *mut TimeSpec) -> i32 {
    if ts.is_null() {
        return -1;
    }
    
    match TimeUtils::now_precise() {
        Ok(time) => {
            unsafe {
                *ts = time;
            }
            0
        }
        Err(e) => e,
    }
}