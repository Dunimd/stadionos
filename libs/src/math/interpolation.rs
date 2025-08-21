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

use libm::cosf;
use alloc::vec::Vec;
use crate::math::vector::*;

/// 线性插值
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// 向量线性插值
#[inline]
pub fn lerp_vec2(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    Vec2::new(
        lerp(a.x, b.x, t),
        lerp(a.y, b.y, t),
    )
}

/// 3D向量线性插值
#[inline]
pub fn lerp_vec3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    Vec3::new(
        lerp(a.x, b.x, t),
        lerp(a.y, b.y, t),
        lerp(a.z, b.z, t),
    )
}

/// 4D向量线性插值
#[inline]
pub fn lerp_vec4(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    Vec4::new(
        lerp(a.x, b.x, t),
        lerp(a.y, b.y, t),
        lerp(a.z, b.z, t),
        lerp(a.w, b.w, t),
    )
}

/// 平滑插值（ease-in-out）
#[inline]
pub fn smooth_step(a: f32, b: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    a + (b - a) * t
}

/// 缓入插值（ease-in）
#[inline]
pub fn ease_in(a: f32, b: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let t = t * t;
    a + (b - a) * t
}

/// 缓出插值（ease-out）
#[inline]
pub fn ease_out(a: f32, b: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let t = 1.0 - (1.0 - t) * (1.0 - t);
    a + (b - a) * t
}

/// 三次贝塞尔插值
#[inline]
pub fn bezier(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let t2 = t * t;
    let t3 = t2 * t;
    
    p0 * (1.0 - 3.0 * t + 3.0 * t2 - t3) +
    p1 * (3.0 * t - 6.0 * t2 + 3.0 * t3) +
    p2 * (3.0 * t2 - 3.0 * t3) +
    p3 * t3
}

/// 二次贝塞尔插值
#[inline]
pub fn quadratic_bezier(p0: f32, p1: f32, p2: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let t2 = t * t;
    let mt = 1.0 - t;
    let mt2 = mt * mt;
    
    p0 * mt2 + p1 * 2.0 * mt * t + p2 * t2
}

/// 余弦插值
#[inline]
pub fn cosine_interpolate(a: f32, b: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let ft = t * core::f32::consts::PI;
    let f = (1.0 - cosf(ft)) * 0.5;
    a * (1.0 - f) + b * f
}

/// Catmull-Rom样条插值
#[inline]
pub fn catmull_rom(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let t2 = t * t;
    let t3 = t2 * t;
    
    0.5 * (2.0 * p1 + (-p0 + p2) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2 + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

/// Hermite插值
#[inline]
pub fn hermite(p0: f32, p1: f32, m0: f32, m1: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let t2 = t * t;
    let t3 = t2 * t;
    
    let h1 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h2 = -2.0 * t3 + 3.0 * t2;
    let h3 = t3 - 2.0 * t2 + t;
    let h4 = t3 - t2;
    
    p0 * h1 + p1 * h2 + m0 * h3 + m1 * h4
}

/// 样条插值器结构体
pub struct SplineInterpolator {
    points: Vec<f32>,
}

impl SplineInterpolator {
    /// 创建新的样条插值器
    pub fn new(points: &[f32]) -> Self {
        Self {
            points: points.to_vec(),
        }
    }
    
    /// 在指定位置进行插值
    pub fn interpolate(&self, t: f32) -> f32 {
        if self.points.is_empty() {
            return 0.0;
        }
        
        let n = self.points.len();
        if n == 1 {
            return self.points[0];
        }
        
        let t = t.clamp(0.0, 1.0) * (n - 1) as f32;
        let index = t as usize;
        let frac = t - index as f32;
        
        if index >= n - 1 {
            return self.points[n - 1];
        }
        
        let p0 = if index > 0 { self.points[index - 1] } else { self.points[0] };
        let p1 = self.points[index];
        let p2 = self.points[index + 1];
        let p3 = if index + 2 < n { self.points[index + 2] } else { self.points[n - 1] };
        
        catmull_rom(p0, p1, p2, p3, frac)
    }
}