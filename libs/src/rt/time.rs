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

use alloc::vec::Vec;
use core::time::Duration;

/// 运行时Instant类型 - 基于系统时钟的简化实现
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Instant(u64);

impl Instant {
    /// 创建新的Instant实例
    #[inline]
    pub fn now() -> Self {
        Self(crate::libc::syscall::time_now().as_nanos() as u64)
    }

    /// 从当前时间创建一个Instant
    #[inline]
    pub fn new() -> Self {
        Self::now()
    }

    /// 计算与另一个Instant的时间差
    #[inline]
    pub fn duration_since(&self, earlier: Instant) -> Duration {
        Duration::from_nanos(self.0.saturating_sub(earlier.0))
    }

    /// 计算与另一个Instant的时间差，返回Option
    #[inline]
    pub fn checked_duration_since(&self, earlier: Instant) -> Option<Duration> {
        if self.0 >= earlier.0 {
            Some(Duration::from_nanos(self.0 - earlier.0))
        } else {
            None
        }
    }

    /// 计算与另一个Instant的时间差，返回Option
    #[inline]
    pub fn saturating_duration_since(&self, earlier: Instant) -> Duration {
        self.duration_since(earlier)
    }

    /// 计算距离另一个Instant的剩余时间
    #[inline]
    pub fn duration_until(&self, later: Instant) -> Duration {
        Duration::from_nanos(later.0.saturating_sub(self.0))
    }

    /// 计算距离另一个Instant的剩余时间，返回Option
    #[inline]
    pub fn checked_duration_until(&self, later: Instant) -> Option<Duration> {
        if later.0 >= self.0 {
            Some(Duration::from_nanos(later.0 - self.0))
        } else {
            None
        }
    }

    /// 计算距离另一个Instant的剩余时间，返回Duration
    #[inline]
    pub fn saturating_duration_until(&self, later: Instant) -> Duration {
        self.duration_until(later)
    }

    /// 获取自创建以来的时间
    #[inline]
    pub fn elapsed(&self) -> Duration {
        Self::now().duration_since(*self)
    }

    /// 检查是否已经过去指定时间
    #[inline]
    pub fn elapsed_since(&self, duration: Duration) -> bool {
        self.elapsed() >= duration
    }
}

impl Default for Instant {
    #[inline]
    fn default() -> Self {
        Self::now()
    }
}

/// 时间工具类
pub struct TimeUtils;

impl TimeUtils {
    /// 获取当前时间戳（纳秒）
    #[inline]
    pub fn timestamp_ns() -> u64 {
        use crate::libc::syscall::time_now;
        time_now().as_nanos() as u64
    }

    /// 获取当前时间戳（微秒）
    #[inline]
    pub fn timestamp_us() -> u64 {
        use crate::libc::syscall::time_now;
        time_now().as_micros() as u64
    }

    /// 获取当前时间戳（毫秒）
    #[inline]
    pub fn timestamp_ms() -> u64 {
        use crate::libc::syscall::time_now;
        time_now().as_millis() as u64
    }

    /// 睡眠指定时间
    #[inline]
    pub fn sleep(duration: Duration) {
        crate::libc::syscall::sleep(duration);
    }

    /// 高精度睡眠（纳秒级）
    #[inline]
    pub fn sleep_ns(nanos: u64) {
        Self::sleep(Duration::from_nanos(nanos));
    }

    /// 微秒级睡眠
    #[inline]
    pub fn sleep_us(micros: u64) {
        Self::sleep(Duration::from_micros(micros));
    }

    /// 毫秒级睡眠
    #[inline]
    pub fn sleep_ms(millis: u64) {
        Self::sleep(Duration::from_millis(millis));
    }

    /// 计算两个时间点之间的时间差
    #[inline]
    pub fn duration_between(start: Instant, end: Instant) -> Duration {
        end.duration_since(start)
    }

    /// 测量代码执行时间
    #[inline]
    pub fn measure<T, F: FnOnce() -> T>(f: F) -> (T, Duration) {
        let start = Instant::now();
        let result = f();
        let duration = start.elapsed();
        (result, duration)
    }
}

/// 定时器类型
#[derive(Debug, Clone)]
pub struct Timer {
    id: u32,
    interval: Duration,
    callback: fn(),
    active: bool,
    last_trigger: Instant,
}

impl Timer {
    /// 创建新的定时器
    pub fn new(id: u32, interval: Duration, callback: fn()) -> Self {
        Self {
            id,
            interval,
            callback,
            active: false,
            last_trigger: Instant::now(),
        }
    }

    /// 启动定时器
    pub fn start(&mut self) {
        self.active = true;
        self.last_trigger = Instant::now();
    }

    /// 停止定时器
    pub fn stop(&mut self) {
        self.active = false;
    }

    /// 检查是否应该触发
    pub fn should_trigger(&mut self) -> bool {
        if !self.active {
            return false;
        }

        let now = Instant::now();
        if now.duration_since(self.last_trigger) >= self.interval {
            self.last_trigger = now;
            true
        } else {
            false
        }
    }

    /// 触发回调
    pub fn trigger(&self) {
        (self.callback)();
    }
}

/// 定时器管理器
pub struct TimerManager {
    timers: Vec<Timer>,
    next_id: u32,
}

impl TimerManager {
    /// 创建新的定时器管理器
    pub fn new() -> Self {
        Self {
            timers: Vec::new(),
            next_id: 1,
        }
    }

    /// 创建并添加定时器
    pub fn create_timer(&mut self, interval: Duration, callback: fn()) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        
        let timer = Timer::new(id, interval, callback);
        self.timers.push(timer);
        id
    }

    /// 获取定时器
    pub fn get_timer(&mut self, id: u32) -> Option<&mut Timer> {
        self.timers.iter_mut().find(|t| t.id == id)
    }

    /// 启动定时器
    pub fn start_timer(&mut self, id: u32) -> bool {
        if let Some(timer) = self.get_timer(id) {
            timer.start();
            true
        } else {
            false
        }
    }

    /// 停止定时器
    pub fn stop_timer(&mut self, id: u32) -> bool {
        if let Some(timer) = self.get_timer(id) {
            timer.stop();
            true
        } else {
            false
        }
    }

    /// 更新所有定时器
    pub fn update(&mut self) {
        let mut to_trigger = Vec::new();
        
        for timer in &mut self.timers {
            if timer.should_trigger() {
                to_trigger.push(timer.callback);
            }
        }

        for callback in to_trigger {
            callback();
        }
    }

    /// 移除定时器
    pub fn remove_timer(&mut self, id: u32) -> bool {
        if let Some(pos) = self.timers.iter().position(|t| t.id == id) {
            self.timers.remove(pos);
            true
        } else {
            false
        }
    }
}

// 全局定时器管理器实例
static mut TIMER_MANAGER: Option<TimerManager> = None;

/// 初始化全局定时器管理器
pub fn init_timer_manager() {
    unsafe {
        core::ptr::write(&raw mut TIMER_MANAGER, Some(TimerManager::new()));
    }
}

/// 获取全局定时器管理器
pub fn timer_manager() -> &'static mut TimerManager {
    unsafe {
        core::ptr::addr_of_mut!(TIMER_MANAGER).as_mut().unwrap().as_mut().expect("Timer manager not initialized")
    }
}

/// 创建定时器（便捷函数）
pub fn create_timer(interval: Duration, callback: fn()) -> u32 {
    timer_manager().create_timer(interval, callback)
}

/// 启动定时器（便捷函数）
pub fn start_timer(id: u32) -> bool {
    timer_manager().start_timer(id)
}

/// 停止定时器（便捷函数）
pub fn stop_timer(id: u32) -> bool {
    timer_manager().stop_timer(id)
}