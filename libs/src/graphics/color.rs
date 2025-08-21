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

use core::fmt;
use alloc::vec::Vec;
use libm::{powf, sqrtf};

/// 颜色结构体
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    /// 常用颜色常量
    pub const BLACK: Color = Color::rgb(0.0, 0.0, 0.0);
    pub const WHITE: Color = Color::rgb(1.0, 1.0, 1.0);
    pub const RED: Color = Color::rgb(1.0, 0.0, 0.0);
    pub const GREEN: Color = Color::rgb(0.0, 1.0, 0.0);
    pub const BLUE: Color = Color::rgb(0.0, 0.0, 1.0);
    pub const YELLOW: Color = Color::rgb(1.0, 1.0, 0.0);
    pub const CYAN: Color = Color::rgb(0.0, 1.0, 1.0);
    pub const MAGENTA: Color = Color::rgb(1.0, 0.0, 1.0);
    pub const GRAY: Color = Color::rgb(0.5, 0.5, 0.5);
    pub const LIGHT_GRAY: Color = Color::rgb(0.75, 0.75, 0.75);
    pub const DARK_GRAY: Color = Color::rgb(0.25, 0.25, 0.25);
    pub const TRANSPARENT: Color = Color::rgba(0.0, 0.0, 0.0, 0.0);

    /// 从RGB创建颜色
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// 从RGBA创建颜色
    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// 从8位RGB创建颜色
    pub const fn from_rgb8(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: 1.0,
        }
    }

    /// 从8位RGBA创建颜色
    pub const fn from_rgba8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: a as f32 / 255.0,
        }
    }

    /// 从十六进制字符串创建颜色
    pub fn from_hex(hex: &str) -> Result<Self, &'static str> {
        let hex = hex.trim_start_matches('#');
        
        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| "Invalid hex")?;
                let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| "Invalid hex")?;
                let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| "Invalid hex")?;
                Ok(Self::from_rgb8(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| "Invalid hex")?;
                let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| "Invalid hex")?;
                let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| "Invalid hex")?;
                let a = u8::from_str_radix(&hex[6..8], 16).map_err(|_| "Invalid hex")?;
                Ok(Self::from_rgba8(r, g, b, a))
            }
            _ => Err("Invalid hex format"),
        }
    }

    /// 转换为RGBA32格式
    pub fn to_rgba32(&self) -> u32 {
        let r = (self.r * 255.0) as u32;
        let g = (self.g * 255.0) as u32;
        let b = (self.b * 255.0) as u32;
        let a = (self.a * 255.0) as u32;
        
        (a << 24) | (r << 16) | (g << 8) | b
    }

    /// 转换为ARGB32格式
    pub fn to_argb32(&self) -> u32 {
        let r = (self.r * 255.0) as u32;
        let g = (self.g * 255.0) as u32;
        let b = (self.b * 255.0) as u32;
        let a = (self.a * 255.0) as u32;
        
        (a << 24) | (r << 16) | (g << 8) | b
    }

    /// 转换为RGB8格式
    pub fn to_rgb8(&self) -> (u8, u8, u8) {
        (
            (self.r * 255.0) as u8,
            (self.g * 255.0) as u8,
            (self.b * 255.0) as u8,
        )
    }

    /// 转换为RGBA8格式
    pub fn to_rgba8(&self) -> (u8, u8, u8, u8) {
        (
            (self.r * 255.0) as u8,
            (self.g * 255.0) as u8,
            (self.b * 255.0) as u8,
            (self.a * 255.0) as u8,
        )
    }

    /// 线性插值
    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
            a: self.a + (other.a - self.a) * t,
        }
    }

    /// 乘法混合
    pub fn multiply(&self, other: &Self) -> Self {
        Self {
            r: self.r * other.r,
            g: self.g * other.g,
            b: self.b * other.b,
            a: self.a * other.a,
        }
    }

    /// 加法混合
    pub fn add(&self, other: &Self) -> Self {
        Self {
            r: (self.r + other.r).min(1.0),
            g: (self.g + other.g).min(1.0),
            b: (self.b + other.b).min(1.0),
            a: (self.a + other.a).min(1.0),
        }
    }

    /// 转换为灰度
    pub fn to_grayscale(&self) -> Self {
        let gray = 0.299 * self.r + 0.587 * self.g + 0.114 * self.b;
        Self {
            r: gray,
            g: gray,
            b: gray,
            a: self.a,
        }
    }

    /// 转换为HSV
    pub fn to_hsv(&self) -> (f32, f32, f32) {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        let delta = max - min;

        let h = if delta == 0.0 {
            0.0
        } else if max == self.r {
            60.0 * (((self.g - self.b) / delta) % 6.0)
        } else if max == self.g {
            60.0 * (((self.b - self.r) / delta) + 2.0)
        } else {
            60.0 * (((self.r - self.g) / delta) + 4.0)
        };

        let s = if max == 0.0 { 0.0 } else { delta / max };
        let v = max;

        (h, s, v)
    }

    /// 从HSV创建颜色
    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;

        let (r, g, b) = match ((h / 60.0) as i32) % 6 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            5 => (c, 0.0, x),
            _ => (0.0, 0.0, 0.0),
        };

        Self {
            r: r + m,
            g: g + m,
            b: b + m,
            a: 1.0,
        }
    }

    /// 转换为HSL
    pub fn to_hsl(&self) -> (f32, f32, f32) {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        let delta = max - min;

        let h = if delta == 0.0 {
            0.0
        } else if max == self.r {
            60.0 * (((self.g - self.b) / delta) % 6.0)
        } else if max == self.g {
            60.0 * (((self.b - self.r) / delta) + 2.0)
        } else {
            60.0 * (((self.r - self.g) / delta) + 4.0)
        };

        let l = (max + min) / 2.0;
        let s = if delta == 0.0 {
            0.0
        } else {
            delta / (1.0 - (2.0 * l - 1.0).abs())
        };

        (h, s, l)
    }

    /// 从HSL创建颜色
    pub fn from_hsl(h: f32, s: f32, l: f32) -> Self {
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = l - c / 2.0;

        let (r, g, b) = match (h / 60.0) as i32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            5 => (c, 0.0, x),
            _ => (0.0, 0.0, 0.0),
        };

        Self {
            r: r + m,
            g: g + m,
            b: b + m,
            a: 1.0,
        }
    }

    /// 调整亮度
    pub fn brighten(&self, amount: f32) -> Self {
        Self {
            r: (self.r + amount).min(1.0),
            g: (self.g + amount).min(1.0),
            b: (self.b + amount).min(1.0),
            a: self.a,
        }
    }

    /// 调整暗度
    pub fn darken(&self, amount: f32) -> Self {
        Self {
            r: (self.r - amount).max(0.0),
            g: (self.g - amount).max(0.0),
            b: (self.b - amount).max(0.0),
            a: self.a,
        }
    }

    /// 调整饱和度
    pub fn saturate(&self, amount: f32) -> Self {
        let (_, s, v) = self.to_hsv();
        Self::from_hsv(0.0, (s * amount).min(1.0), v)
    }

    /// 反色
    pub fn invert(&self) -> Self {
        Self {
            r: 1.0 - self.r,
            g: 1.0 - self.g,
            b: 1.0 - self.b,
            a: self.a,
        }
    }

    /// 计算亮度
    pub fn luminance(&self) -> f32 {
        0.299 * self.r + 0.587 * self.g + 0.114 * self.b
    }

    /// 计算对比度
    pub fn contrast(&self, factor: f32) -> Self {
        Self {
            r: ((self.r - 0.5) * factor + 0.5).clamp(0.0, 1.0),
            g: ((self.g - 0.5) * factor + 0.5).clamp(0.0, 1.0),
            b: ((self.b - 0.5) * factor + 0.5).clamp(0.0, 1.0),
            a: self.a,
        }
    }

    /// 获取透明色
    pub fn transparent() -> Self {
        Self::rgba(0.0, 0.0, 0.0, 0.0)
    }

    /// 获取白色
    pub fn white() -> Self {
        Self::WHITE
    }

    /// 获取黑色
    pub fn black() -> Self {
        Self::BLACK
    }

    /// 线性插值（别名）
    pub fn interpolate(&self, other: &Self, t: f32) -> Self {
        self.lerp(other, t)
    }
}

use core::ops;

impl ops::Mul<f32> for Color {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        Self {
            r: (self.r * rhs).clamp(0.0, 1.0),
            g: (self.g * rhs).clamp(0.0, 1.0),
            b: (self.b * rhs).clamp(0.0, 1.0),
            a: (self.a * rhs).clamp(0.0, 1.0),
        }
    }
}

impl ops::Mul<Color> for f32 {
    type Output = Color;

    fn mul(self, rhs: Color) -> Self::Output {
        rhs * self
    }
}

impl ops::Mul<Color> for Color {
    type Output = Self;

    fn mul(self, rhs: Color) -> Self::Output {
        Self {
            r: (self.r * rhs.r).clamp(0.0, 1.0),
            g: (self.g * rhs.g).clamp(0.0, 1.0),
            b: (self.b * rhs.b).clamp(0.0, 1.0),
            a: (self.a * rhs.a).clamp(0.0, 1.0),
        }
    }
}

impl ops::Add for Color {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            r: (self.r + rhs.r).clamp(0.0, 1.0),
            g: (self.g + rhs.g).clamp(0.0, 1.0),
            b: (self.b + rhs.b).clamp(0.0, 1.0),
            a: (self.a + rhs.a).clamp(0.0, 1.0),
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rgba({:.2}, {:.2}, {:.2}, {:.2})", self.r, self.g, self.b, self.a)
    }
}

/// 颜色空间枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSpace {
    Srgb,
    Linear,
    Hdr,
}

pub struct ColorUtils;

impl ColorUtils {
    /// 将线性空间转换为sRGB
    pub fn linear_to_srgb(color: Color) -> Color {
        fn gamma_encode(c: f32) -> f32 {
            if c <= 0.0031308 {
                12.92 * c
            } else {
                1.055 * powf(c, 1.0 / 2.4) - 0.055
            }
        }

        Color {
            r: gamma_encode(color.r),
            g: gamma_encode(color.g),
            b: gamma_encode(color.b),
            a: color.a,
        }
    }

    /// 将sRGB转换为线性空间
    pub fn srgb_to_linear(color: Color) -> Color {
        fn gamma_decode(c: f32) -> f32 {
            if c <= 0.04045 {
                c / 12.92
            } else {
                powf((c + 0.055) / 1.055, 2.4)
            }
        }

        Color {
            r: gamma_decode(color.r),
            g: gamma_decode(color.g),
            b: gamma_decode(color.b),
            a: color.a,
        }
    }

    /// 计算两个颜色的距离
    pub fn color_distance(c1: Color, c2: Color) -> f32 {
        let dr = c1.r - c2.r;
        let dg = c1.g - c2.g;
        let db = c1.b - c2.b;
        sqrtf(dr * dr + dg * dg + db * db)
    }

    /// 生成颜色渐变
    pub fn gradient(start: Color, end: Color, steps: usize) -> Vec<Color> {
        (0..steps)
            .map(|i| {
                let t = i as f32 / (steps - 1) as f32;
                start.lerp(&end, t)
            })
            .collect()
    }

    /// 生成调色板
    pub fn generate_palette(base: Color, count: usize) -> Vec<Color> {
        let hue_step = 360.0 / count as f32;
        (0..count)
            .map(|i| {
                let hue = i as f32 * hue_step;
                let (_, s, v) = base.to_hsv();
                Color::from_hsv(hue, s, v)
            })
            .collect()
    }
}