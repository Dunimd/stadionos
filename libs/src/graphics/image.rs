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
use libm::roundf;
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImageFormat {
    RGBA8,
    RGB8,
    RGBA16F,
    RGB16F,
    RGBA32F,
    RGB32F,
    L8,
    LA8,
}

#[derive(Debug, Clone)]
pub struct Image {
    width: u32,
    height: u32,
    format: ImageFormat,
    data: Vec<u8>,
}

impl Image {
    pub fn new(width: u32, height: u32, format: ImageFormat) -> Self {
        let pixel_size = match format {
            ImageFormat::RGBA8 => 4,
            ImageFormat::RGB8 => 3,
            ImageFormat::RGBA16F => 8,
            ImageFormat::RGB16F => 6,
            ImageFormat::RGBA32F => 16,
            ImageFormat::RGB32F => 12,
            ImageFormat::L8 => 1,
            ImageFormat::LA8 => 2,
        };
        
        let data_size = (width * height) as usize * pixel_size;
        
        Image {
            width,
            height,
            format,
            data: vec![0; data_size],
        }
    }

    pub fn from_raw(width: u32, height: u32, format: ImageFormat, data: Vec<u8>) -> Result<Self, &'static str> {
        let expected_size = (width * height) as usize * match format {
            ImageFormat::RGBA8 => 4,
            ImageFormat::RGB8 => 3,
            ImageFormat::RGBA16F => 8,
            ImageFormat::RGB16F => 6,
            ImageFormat::RGBA32F => 16,
            ImageFormat::RGB32F => 12,
            ImageFormat::L8 => 1,
            ImageFormat::LA8 => 2,
        };
        
        if data.len() != expected_size {
            return Err("Data size does not match dimensions and format");
        }
        
        Ok(Image {
            width,
            height,
            format,
            data,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn format(&self) -> ImageFormat {
        self.format
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Result<[f32; 4], &'static str> {
        if x >= self.width || y >= self.height {
            return Err("Coordinates out of bounds");
        }
        
        let index = ((y * self.width + x) as usize) * match self.format {
            ImageFormat::RGBA8 => 4,
            ImageFormat::RGB8 => 3,
            ImageFormat::RGBA16F => 8,
            ImageFormat::RGB16F => 6,
            ImageFormat::RGBA32F => 16,
            ImageFormat::RGB32F => 12,
            ImageFormat::L8 => 1,
            ImageFormat::LA8 => 2,
        };
        
        match self.format {
            ImageFormat::RGBA8 => {
                let r = self.data[index] as f32 / 255.0;
                let g = self.data[index + 1] as f32 / 255.0;
                let b = self.data[index + 2] as f32 / 255.0;
                let a = self.data[index + 3] as f32 / 255.0;
                Ok([r, g, b, a])
            }
            ImageFormat::RGB8 => {
                let r = self.data[index] as f32 / 255.0;
                let g = self.data[index + 1] as f32 / 255.0;
                let b = self.data[index + 2] as f32 / 255.0;
                Ok([r, g, b, 1.0])
            }
            ImageFormat::RGBA32F => {
                let r = f32::from_le_bytes([self.data[index], self.data[index + 1], self.data[index + 2], self.data[index + 3]]);
                let g = f32::from_le_bytes([self.data[index + 4], self.data[index + 5], self.data[index + 6], self.data[index + 7]]);
                let b = f32::from_le_bytes([self.data[index + 8], self.data[index + 9], self.data[index + 10], self.data[index + 11]]);
                let a = f32::from_le_bytes([self.data[index + 12], self.data[index + 13], self.data[index + 14], self.data[index + 15]]);
                Ok([r, g, b, a])
            }
            ImageFormat::RGB32F => {
                let r = f32::from_le_bytes([self.data[index], self.data[index + 1], self.data[index + 2], self.data[index + 3]]);
                let g = f32::from_le_bytes([self.data[index + 4], self.data[index + 5], self.data[index + 6], self.data[index + 7]]);
                let b = f32::from_le_bytes([self.data[index + 8], self.data[index + 9], self.data[index + 10], self.data[index + 11]]);
                Ok([r, g, b, 1.0])
            }
            ImageFormat::L8 => {
                let l = self.data[index] as f32 / 255.0;
                Ok([l, l, l, 1.0])
            }
            ImageFormat::LA8 => {
                let l = self.data[index] as f32 / 255.0;
                let a = self.data[index + 1] as f32 / 255.0;
                Ok([l, l, l, a])
            }
            _ => Err("Unsupported format for get_pixel"),
        }
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: [f32; 4]) -> Result<(), &'static str> {
        if x >= self.width || y >= self.height {
            return Err("Coordinates out of bounds");
        }
        
        let index = ((y * self.width + x) as usize) * match self.format {
            ImageFormat::RGBA8 => 4,
            ImageFormat::RGB8 => 3,
            ImageFormat::RGBA16F => 8,
            ImageFormat::RGB16F => 6,
            ImageFormat::RGBA32F => 16,
            ImageFormat::RGB32F => 12,
            ImageFormat::L8 => 1,
            ImageFormat::LA8 => 2,
        };
        
        match self.format {
            ImageFormat::RGBA8 => {
                self.data[index] = roundf(color[0] * 255.0) as u8;
                self.data[index + 1] = roundf(color[1] * 255.0) as u8;
                self.data[index + 2] = roundf(color[2] * 255.0) as u8;
                self.data[index + 3] = roundf(color[3] * 255.0) as u8;
            }
            ImageFormat::RGB8 => {
                self.data[index] = roundf(color[0] * 255.0) as u8;
                self.data[index + 1] = roundf(color[1] * 255.0) as u8;
                self.data[index + 2] = roundf(color[2] * 255.0) as u8;
            }
            ImageFormat::RGBA32F => {
                let r_bytes = color[0].to_le_bytes();
                let g_bytes = color[1].to_le_bytes();
                let b_bytes = color[2].to_le_bytes();
                let a_bytes = color[3].to_le_bytes();
                
                self.data[index..index + 4].copy_from_slice(&r_bytes);
                self.data[index + 4..index + 8].copy_from_slice(&g_bytes);
                self.data[index + 8..index + 12].copy_from_slice(&b_bytes);
                self.data[index + 12..index + 16].copy_from_slice(&a_bytes);
            }
            ImageFormat::RGB32F => {
                let r_bytes = color[0].to_le_bytes();
                let g_bytes = color[1].to_le_bytes();
                let b_bytes = color[2].to_le_bytes();
                
                self.data[index..index + 4].copy_from_slice(&r_bytes);
                self.data[index + 4..index + 8].copy_from_slice(&g_bytes);
                self.data[index + 8..index + 12].copy_from_slice(&b_bytes);
            }
            ImageFormat::L8 => {
                let l = (0.299 * color[0] + 0.587 * color[1] + 0.114 * color[2]) * 255.0;
                self.data[index] = roundf(l) as u8;
            }
            ImageFormat::LA8 => {
                let l = (0.299 * color[0] + 0.587 * color[1] + 0.114 * color[2]) * 255.0;
                self.data[index] = roundf(l) as u8;
                self.data[index + 1] = roundf(color[3] * 255.0) as u8;
            }
            _ => return Err("Unsupported format for set_pixel"),
        }
        
        Ok(())
    }

    pub fn flip_vertical(&mut self) {
        let pixel_size = match self.format {
            ImageFormat::RGBA8 => 4,
            ImageFormat::RGB8 => 3,
            ImageFormat::RGBA16F => 8,
            ImageFormat::RGB16F => 6,
            ImageFormat::RGBA32F => 16,
            ImageFormat::RGB32F => 12,
            ImageFormat::L8 => 1,
            ImageFormat::LA8 => 2,
        };
        
        let row_size = self.width as usize * pixel_size;
        let mut temp_row = vec![0u8; row_size];
        
        for y in 0..self.height / 2 {
            let top_row_start = (y * self.width) as usize * pixel_size;
            let bottom_row_start = ((self.height - 1 - y) * self.width) as usize * pixel_size;
            
            // 使用split_at_mut来避免借用冲突
            let (top_part, bottom_part) = self.data.split_at_mut(bottom_row_start);
            let top_slice = &mut top_part[top_row_start..top_row_start + row_size];
            let bottom_slice = &mut bottom_part[..row_size];
            
            temp_row.copy_from_slice(top_slice);
            top_slice.copy_from_slice(bottom_slice);
            bottom_slice.copy_from_slice(&temp_row);
        }
    }

    pub fn resize(&mut self, new_width: u32, new_height: u32) -> Result<(), &'static str> {
        let pixel_size = match self.format {
            ImageFormat::RGBA8 => 4,
            ImageFormat::RGB8 => 3,
            ImageFormat::RGBA16F => 8,
            ImageFormat::RGB16F => 6,
            ImageFormat::RGBA32F => 16,
            ImageFormat::RGB32F => 12,
            ImageFormat::L8 => 1,
            ImageFormat::LA8 => 2,
        };
        
        let new_data_size = (new_width * new_height) as usize * pixel_size;
        let mut new_data = vec![0u8; new_data_size];
        
        // 简单的最近邻重采样
        let x_ratio = self.width as f32 / new_width as f32;
        let y_ratio = self.height as f32 / new_height as f32;
        
        for y in 0..new_height {
            for x in 0..new_width {
                let src_x = (x as f32 * x_ratio).min(self.width as f32 - 1.0) as u32;
                let src_y = (y as f32 * y_ratio).min(self.height as f32 - 1.0) as u32;
                
                let src_index = ((src_y * self.width + src_x) as usize) * pixel_size;
                let dst_index = ((y * new_width + x) as usize) * pixel_size;
                
                for i in 0..pixel_size {
                    new_data[dst_index + i] = self.data[src_index + i];
                }
            }
        }
        
        self.width = new_width;
        self.height = new_height;
        self.data = new_data;
        
        Ok(())
    }

    ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+该函数仅返回错误信息，未实现实际的PNG保存功能
    pub fn save_as_png(&self, _path: &str) -> Result<(), &'static str> {
        Err("PNG saving not implemented")
    }

    ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+该函数仅返回错误信息，未实现实际的PNG加载功能
    pub fn load_from_png(_path: &str) -> Result<Self, &'static str> {
        Err("PNG loading not implemented")
    }
}