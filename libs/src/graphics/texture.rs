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

use alloc::vec;
use alloc::vec::Vec;
use crate::graphics::color::Color;

/// 纹理格式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFormat {
    R8,
    Rg8,
    Rgb8,
    Rgba8,
    R16,
    Rg16,
    Rgb16,
    Rgba16,
    R32F,
    Rg32F,
    Rgb32F,
    Rgba32F,
    Depth16,
    Depth24,
    Depth32F,
}

/// 纹理过滤模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterMode {
    Nearest,
    Linear,
}

/// 纹理环绕模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrapMode {
    Repeat,
    ClampToEdge,
    ClampToBorder,
    MirroredRepeat,
}

/// 纹理采样器设置
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SamplerDesc {
    pub min_filter: FilterMode,
    pub mag_filter: FilterMode,
    pub wrap_s: WrapMode,
    pub wrap_t: WrapMode,
    pub wrap_r: WrapMode,
    pub border_color: [f32; 4],
}

impl Default for SamplerDesc {
    fn default() -> Self {
        Self {
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            wrap_s: WrapMode::Repeat,
            wrap_t: WrapMode::Repeat,
            wrap_r: WrapMode::Repeat,
            border_color: [0.0, 0.0, 0.0, 1.0],
        }
    }
}

/// 2D纹理
#[derive(Clone)]
pub struct Texture2D {
    width: u32,
    height: u32,
    format: TextureFormat,
    pixels: Vec<u8>,
    sampler: SamplerDesc,
}

impl Texture2D {
    /// 创建空白纹理
    pub fn new(width: u32, height: u32, format: TextureFormat) -> Self {
        let pixel_size = match format {
            TextureFormat::R8 => 1,
            TextureFormat::Rg8 => 2,
            TextureFormat::Rgb8 => 3,
            TextureFormat::Rgba8 => 4,
            TextureFormat::R16 => 2,
            TextureFormat::Rg16 => 4,
            TextureFormat::Rgb16 => 6,
            TextureFormat::Rgba16 => 8,
            TextureFormat::R32F => 4,
            TextureFormat::Rg32F => 8,
            TextureFormat::Rgb32F => 12,
            TextureFormat::Rgba32F => 16,
            _ => 4, // 默认4字节
        };

        let size = (width * height * pixel_size as u32) as usize;
        Self {
            width,
            height,
            format,
            pixels: vec![0; size],
            sampler: SamplerDesc::default(),
        }
    }

    /// 从颜色数据创建纹理
    pub fn from_colors(colors: &[Color], width: u32, height: u32) -> Self {
        let mut pixels = Vec::with_capacity((width * height * 4) as usize);
        
        for color in colors {
            pixels.extend_from_slice(&[
                (color.r * 255.0) as u8,
                (color.g * 255.0) as u8,
                (color.b * 255.0) as u8,
                (color.a * 255.0) as u8,
            ]);
        }

        Self {
            width,
            height,
            format: TextureFormat::Rgba8,
            pixels,
            sampler: SamplerDesc::default(),
        }
    }

    /// 从文件加载纹理
    pub fn from_file(_path: &str) -> Result<Self, &'static str> {
        // 这里实现图像文件加载逻辑
        Err("Texture file loading not implemented yet")
    }

    /// 获取纹理宽度
    pub fn width(&self) -> u32 {
        self.width
    }

    /// 获取纹理高度
    pub fn height(&self) -> u32 {
        self.height
    }

    /// 获取纹理格式
    pub fn format(&self) -> TextureFormat {
        self.format
    }

    /// 获取像素数据
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// 获取可变的像素数据
    pub fn pixels_mut(&mut self) -> &mut [u8] {
        &mut self.pixels
    }

    /// 设置采样器参数
    pub fn set_sampler(&mut self, sampler: SamplerDesc) {
        self.sampler = sampler;
    }

    /// 获取采样器参数
    pub fn sampler(&self) -> &SamplerDesc {
        &self.sampler
    }

    /// 获取像素颜色
    pub fn get_pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x >= self.width || y >= self.height {
            return None;
        }

        let index = ((y * self.width + x) * 4) as usize;
        if index + 3 >= self.pixels.len() {
            return None;
        }

        Some(Color::rgba(
            self.pixels[index] as f32 / 255.0,
            self.pixels[index + 1] as f32 / 255.0,
            self.pixels[index + 2] as f32 / 255.0,
            self.pixels[index + 3] as f32 / 255.0,
        ))
    }

    /// 设置像素颜色
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }

        let index = ((y * self.width + x) * 4) as usize;
        if index + 3 < self.pixels.len() {
            self.pixels[index] = (color.r * 255.0) as u8;
            self.pixels[index + 1] = (color.g * 255.0) as u8;
            self.pixels[index + 2] = (color.b * 255.0) as u8;
            self.pixels[index + 3] = (color.a * 255.0) as u8;
        }
    }

    /// 采样纹理颜色
    pub fn sample(&self, u: f32, v: f32) -> Color {
        let u = match self.sampler.wrap_s {
            WrapMode::Repeat => u - (u as i32 as f32),
            WrapMode::ClampToEdge => u.clamp(0.0, 1.0),
            WrapMode::ClampToBorder => {
                if u < 0.0 || u > 1.0 {
                    return Color::rgba(
                        self.sampler.border_color[0],
                        self.sampler.border_color[1],
                        self.sampler.border_color[2],
                        self.sampler.border_color[3],
                    );
                }
                u.clamp(0.0, 1.0)
            }
            WrapMode::MirroredRepeat => {
                let u = u.abs();
                let u = if (u as i32) % 2 == 0 { u - (u as i32 as f32) } else { 1.0 - (u - (u as i32 as f32)) };
                u.clamp(0.0, 1.0)
            }
        };

        let v = match self.sampler.wrap_t {
            WrapMode::Repeat => v - (v as i32 as f32),
            WrapMode::ClampToEdge => v.clamp(0.0, 1.0),
            WrapMode::ClampToBorder => {
                if v < 0.0 || v > 1.0 {
                    return Color::rgba(
                        self.sampler.border_color[0],
                        self.sampler.border_color[1],
                        self.sampler.border_color[2],
                        self.sampler.border_color[3],
                    );
                }
                v.clamp(0.0, 1.0)
            }
            WrapMode::MirroredRepeat => {
                let v = v.abs();
                let v = if (v as i32) % 2 == 0 { v - (v as i32 as f32) } else { 1.0 - (v - (v as i32 as f32)) };
                v.clamp(0.0, 1.0)
            }
        };

        let x = (u * (self.width - 1) as f32) as u32;
        let y = (v * (self.height - 1) as f32) as u32;

        self.get_pixel(x, y).unwrap_or(Color::rgb(0.0, 0.0, 0.0))
    }
}

/// 纹理管理器
pub struct TextureManager {
    textures: Vec<Texture2D>,
}

impl TextureManager {
    /// 创建新的纹理管理器
    pub fn new() -> Self {
        Self {
            textures: Vec::new(),
        }
    }

    /// 添加纹理
    pub fn add_texture(&mut self, texture: Texture2D) -> usize {
        self.textures.push(texture);
        self.textures.len() - 1
    }

    /// 获取纹理
    pub fn get_texture(&self, index: usize) -> Option<&Texture2D> {
        self.textures.get(index)
    }

    /// 获取可变的纹理
    pub fn get_texture_mut(&mut self, index: usize) -> Option<&mut Texture2D> {
        self.textures.get_mut(index)
    }

    /// 删除纹理
    pub fn remove_texture(&mut self, index: usize) -> Option<Texture2D> {
        if index < self.textures.len() {
            Some(self.textures.remove(index))
        } else {
            None
        }
    }
}