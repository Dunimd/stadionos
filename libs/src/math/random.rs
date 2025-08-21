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

use core::sync::atomic::{AtomicU64, Ordering};

/// Xorshift随机数生成器
pub struct XorShiftRng {
    state: AtomicU64,
}

impl XorShiftRng {
    /// 创建新的随机数生成器
    pub fn new(seed: u64) -> Self {
        let mut seed = seed;
        if seed == 0 {
            seed = 0x123456789ABCDEF0;
        }
        
        Self {
            state: AtomicU64::new(seed),
        }
    }
    
    /// 生成下一个随机数
    pub fn next_u64(&self) -> u64 {
        let mut x = self.state.load(Ordering::Relaxed);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state.store(x, Ordering::Relaxed);
        x
    }
    
    /// 生成32位随机数
    pub fn next_u32(&self) -> u32 {
        self.next_u64() as u32
    }
    
    /// 生成指定范围内的随机整数
    pub fn gen_range(&self, min: i32, max: i32) -> i32 {
        let range = (max - min) as u32;
        if range == 0 {
            return min;
        }
        let val = self.next_u32() % range;
        min + val as i32
    }
    
    /// 生成0-1之间的随机浮点数
    pub fn gen_float(&self) -> f32 {
        const U32_TO_FLOAT: f32 = 1.0 / (u32::MAX as f32 + 1.0);
        self.next_u32() as f32 * U32_TO_FLOAT
    }
    
    /// 生成指定范围内的随机浮点数
    pub fn gen_float_range(&self, min: f32, max: f32) -> f32 {
        min + self.gen_float() * (max - min)
    }
    
    /// 生成随机bool值
    pub fn gen_bool(&self, probability: f32) -> bool {
        self.gen_float() < probability
    }
}

/// 全局随机数生成器
pub struct GlobalRng;

impl GlobalRng {
    /// 获取全局随机数生成器实例
    pub fn instance() -> &'static XorShiftRng {
        static mut RNG: XorShiftRng = XorShiftRng {
            state: AtomicU64::new(0x123456789ABCDEF0),
        };
        unsafe {
            &*core::ptr::addr_of!(RNG)
        }
    }
    
    /// 生成随机整数
    pub fn rand_int(min: i32, max: i32) -> i32 {
        Self::instance().gen_range(min, max)
    }
    
    /// 生成随机浮点数
    pub fn rand_float(min: f32, max: f32) -> f32 {
        Self::instance().gen_float_range(min, max)
    }
    
    /// 生成随机bool值
    pub fn rand_bool(probability: f32) -> bool {
        Self::instance().gen_bool(probability)
    }
}

/// 生成随机整数
pub fn rand_int(min: i32, max: i32) -> i32 {
    GlobalRng::rand_int(min, max)
}

/// 生成随机浮点数
pub fn rand_float(min: f32, max: f32) -> f32 {
    GlobalRng::rand_float(min, max)
}

/// 生成随机bool值
pub fn rand_bool(probability: f32) -> bool {
    GlobalRng::rand_bool(probability)
}

/// 生成随机颜色
pub fn rand_color() -> u32 {
    let r = rand_int(0, 255) as u32;
    let g = rand_int(0, 255) as u32;
    let b = rand_int(0, 255) as u32;
    (r << 16) | (g << 8) | b
}

/// 生成随机向量
pub fn rand_vec2(min_x: f32, max_x: f32, min_y: f32, max_y: f32) -> (f32, f32) {
    (
        GlobalRng::rand_float(min_x, max_x),
        GlobalRng::rand_float(min_y, max_y),
    )
}

/// 生成随机向量3D
pub fn rand_vec3(min_x: f32, max_x: f32, min_y: f32, max_y: f32, min_z: f32, max_z: f32) -> (f32, f32, f32) {
    (
        GlobalRng::rand_float(min_x, max_x),
        GlobalRng::rand_float(min_y, max_y),
        GlobalRng::rand_float(min_z, max_z),
    )
}