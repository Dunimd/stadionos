/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

use alloc::format;
use alloc::vec::Vec;
use crate::math::Vec2;
use alloc::string::String;
use alloc::string::ToString;
use crate::graphics::{Color};
use crate::graphics::renderer::Renderer;

/// 性能计数器类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CounterType {
    FrameTime,
    DrawCalls,
    Vertices,
    Triangles,
    TextureBinds,
    ShaderBinds,
    BufferBinds,
    MemoryUsage,
    GPUUtilization,
}

/// 性能数据点
#[derive(Debug, Clone)]
pub struct PerformanceData {
    pub timestamp: u64,
    pub value: f32,
    pub counter_type: CounterType,
}

/// 性能统计
#[derive(Debug, Clone)]
pub struct PerformanceStats {
    pub min: f32,
    pub max: f32,
    pub avg: f32,
    pub current: f32,
    pub samples: u32,
}

impl PerformanceStats {
    pub fn new() -> Self {
        Self {
            min: f32::MAX,
            max: f32::MIN,
            avg: 0.0,
            current: 0.0,
            samples: 0,
        }
    }

    pub fn add_sample(&mut self, value: f32) {
        self.current = value;
        self.min = self.min.min(value);
        self.max = self.max.max(value);
        
        let total = self.avg * self.samples as f32 + value;
        self.samples += 1;
        self.avg = total / self.samples as f32;
    }

    pub fn reset(&mut self) {
        self.min = f32::MAX;
        self.max = f32::MIN;
        self.avg = 0.0;
        self.samples = 0;
    }
}

/// 性能计数器
#[derive(Debug, Clone)]
pub struct PerformanceCounter {
    name: String,
    counter_type: CounterType,
    stats: PerformanceStats,
    history: Vec<f32>,
    max_history: usize,
    enabled: bool,
}

impl PerformanceCounter {
    pub fn new(name: &str, counter_type: CounterType, max_history: usize) -> Self {
        Self {
            name: name.to_string(),
            counter_type,
            stats: PerformanceStats::new(),
            history: Vec::with_capacity(max_history),
            max_history,
            enabled: true,
        }
    }

    pub fn record(&mut self, value: f32) {
        if !self.enabled {
            return;
        }

        self.stats.add_sample(value);
        
        self.history.push(value);
        if self.history.len() > self.max_history {
            self.history.remove(0);
        }
    }

    pub fn get_stats(&self) -> &PerformanceStats {
        &self.stats
    }

    pub fn get_history(&self) -> &[f32] {
        &self.history
    }

    pub fn enable(&mut self) {
        self.enabled = true;
    }

    pub fn disable(&mut self) {
        self.enabled = false;
    }

    pub fn reset(&mut self) {
        self.stats.reset();
        self.history.clear();
    }
}

/// 性能分析器
pub struct Profiler {
    counters: Vec<PerformanceCounter>,
    frame_start_time: u64,
    frame_end_time: u64,
    enabled: bool,
    overlay_enabled: bool,
    log_enabled: bool,
}

impl Profiler {
    pub fn new() -> Self {
        let mut counters = Vec::new();
        
        counters.push(PerformanceCounter::new("Frame Time", CounterType::FrameTime, 120));
        counters.push(PerformanceCounter::new("Draw Calls", CounterType::DrawCalls, 120));
        counters.push(PerformanceCounter::new("Vertices", CounterType::Vertices, 120));
        counters.push(PerformanceCounter::new("Triangles", CounterType::Triangles, 120));
        counters.push(PerformanceCounter::new("Texture Binds", CounterType::TextureBinds, 120));
        counters.push(PerformanceCounter::new("Shader Binds", CounterType::ShaderBinds, 120));

        Self {
            counters,
            frame_start_time: 0,
            frame_end_time: 0,
            enabled: true,
            overlay_enabled: true,
            log_enabled: false,
        }
    }

    pub fn enable(&mut self) {
        self.enabled = true;
    }

    pub fn disable(&mut self) {
        self.enabled = false;
    }

    pub fn enable_overlay(&mut self) {
        self.overlay_enabled = true;
    }

    pub fn disable_overlay(&mut self) {
        self.overlay_enabled = false;
    }

    pub fn enable_logging(&mut self) {
        self.log_enabled = true;
    }

    pub fn disable_logging(&mut self) {
        self.log_enabled = false;
    }

    pub fn begin_frame(&mut self) {
        if !self.enabled {
            return;
        }

        self.frame_start_time = self.get_timestamp();
    }

    pub fn end_frame(&mut self) {
        if !self.enabled {
            return;
        }

        self.frame_end_time = self.get_timestamp();
        let frame_time = (self.frame_end_time - self.frame_start_time) as f32 / 1000.0;
        
        self.record(CounterType::FrameTime, frame_time);
    }

    pub fn record(&mut self, counter_type: CounterType, value: f32) {
        if !self.enabled {
            return;
        }

        if let Some(counter) = self.counters.iter_mut().find(|c| c.counter_type == counter_type) {
            counter.record(value);
        }
    }

    pub fn get_counter(&self, counter_type: CounterType) -> Option<&PerformanceCounter> {
        self.counters.iter().find(|c| c.counter_type == counter_type)
    }

    pub fn get_stats(&self, counter_type: CounterType) -> Option<&PerformanceStats> {
        self.get_counter(counter_type).map(|c| c.get_stats())
    }

    pub fn reset(&mut self) {
        for counter in &mut self.counters {
            counter.reset();
        }
    }

    fn get_timestamp(&self) -> u64 {
        // 简化的时钟获取
        unsafe {
            let mut tsc: u64;
            core::arch::asm!("rdtsc", out("rax") tsc, lateout("rdx") _);
            tsc
        }
    }

    pub fn render_overlay(&self, renderer: &mut Renderer) {
        if !self.enabled || !self.overlay_enabled {
            return;
        }

        // 简化的性能覆盖层渲染
        self.render_stats(renderer);
    }

    fn render_stats(&self, _renderer: &mut Renderer) {
        let mut _y = 20.0;
        let _x = 20.0;
        let line_height = 20.0;

        for counter in &self.counters {
            let stats = counter.get_stats();
            let _text = format!("{}: {:.2}ms (min: {:.2}, max: {:.2}, avg: {:.2})", 
                counter.name, stats.current, stats.min, stats.max, stats.avg);
            
            // 简化的文本渲染
            // renderer.draw_text(&text, Vec2::new(x, y), Color::green());
            _y += line_height;
        }
    }

    pub fn render_counter(&self, _renderer: &mut Renderer, counter_type: CounterType, 
                       position: Vec2, size: Vec2) {
        if !self.enabled {
            return;
        }

        let counter = match self.get_counter(counter_type) {
            Some(c) => c,
            None => return,
        };

        let history = counter.get_history();
        if history.is_empty() {
            return;
        }

        let max_value: f32 = history.iter().fold(0.0, |max, &v| max.max(v));
        let min_value = history.iter().fold(f32::MAX, |min, &v| min.min(v));
        let range = (max_value - min_value).max(0.001);

        // 绘制背景
        // renderer.draw_rect(position, size, Color::rgba(0.0, 0.0, 0.0, 0.5));

        // 绘制网格线
        let _grid_color = Color::rgba(0.3, 0.3, 0.3, 0.5);
        for i in 0..=4 {
            let _y = position.y + (i as f32 / 4.0) * size.y;
            // renderer.draw_line(Vec2::new(position.x, y), Vec2::new(position.x + size.x, y), grid_color);
        }

        // 绘制数据线
        let mut vertices = Vec::new();
        for (i, &value) in history.iter().enumerate() {
            let x = position.x + (i as f32 / history.len() as f32) * size.x;
            let y = position.y + (1.0 - (value - min_value) / range) * size.y;
            vertices.push(Vec2::new(x, y));
        }

        if vertices.len() > 1 {
            for _i in 0..vertices.len() - 1 {
                // renderer.draw_line(vertices[i], vertices[i + 1], Color::green());
            }
        }

        // 绘制标签
        let _label = format!("{}", counter.name);
        // renderer.draw_text(&label, Vec2::new(position.x, position.y - 20.0), Color::white());
    }
}

/// 性能分析宏
#[macro_export]
macro_rules! profile_scope {
    ($name:expr) => {
        let _scope = $crate::graphics::profiler::ProfileScope::new($name);
    };
}

/// 性能分析作用域
pub struct ProfileScope {
    #[allow(dead_code)]
    name: &'static str,
    start_time: u64,
}

impl ProfileScope {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            start_time: Self::get_timestamp(),
        }
    }

    fn get_timestamp() -> u64 {
        unsafe {
            let mut tsc: u64;
            core::arch::asm!("rdtsc", out("rax") tsc, lateout("rdx") _);
            tsc
        }
    }
}

impl Drop for ProfileScope {
    fn drop(&mut self) {
        let end_time = Self::get_timestamp();
        let _duration = (end_time - self.start_time) as f32 / 1000.0;
        
        // 简化的日志记录
        // println!("[PROFILE] {}: {:.2}ms", self.name, duration);
    }
}

/// 全局性能分析器实例
use core::sync::atomic::{AtomicBool, Ordering};
use core::cell::UnsafeCell;

struct SyncProfiler(UnsafeCell<Option<Profiler>>);

unsafe impl Sync for SyncProfiler {}

static GLOBAL_PROFILER: SyncProfiler = SyncProfiler(UnsafeCell::new(None));
static GLOBAL_PROFILER_INIT: AtomicBool = AtomicBool::new(false);

pub fn get_profiler() -> &'static mut Profiler {
    if !GLOBAL_PROFILER_INIT.load(Ordering::Acquire) {
        let profiler = Profiler::new();
        unsafe {
            *GLOBAL_PROFILER.0.get() = Some(profiler);
        }
        GLOBAL_PROFILER_INIT.store(true, Ordering::Release);
    }
    unsafe {
        (*GLOBAL_PROFILER.0.get()).as_mut().unwrap()
    }
}