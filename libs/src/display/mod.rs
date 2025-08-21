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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum DisplayType {
    Framebuffer = 0,
    VgaText = 1,
    Serial = 2,
    Network = 3,
}

/// 像素格式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum PixelFormat {
    RGB888 = 0,
    BGR888 = 1,
    RGBA8888 = 2,
    ARGB8888 = 3,
    RGB565 = 4,
    RGBA5551 = 5,
    RGBA4444 = 6,
}

impl PixelFormat {
    pub fn bytes_per_pixel(&self) -> u32 {
        match self {
            PixelFormat::RGB888 | PixelFormat::BGR888 => 3,
            PixelFormat::RGBA8888 | PixelFormat::ARGB8888 => 4,
            PixelFormat::RGB565 => 2,
            PixelFormat::RGBA5551 | PixelFormat::RGBA4444 => 2,
        }
    }
}

/// 显示模式
#[derive(Debug, Clone, Copy)]
pub struct DisplayMode {
    pub width: u32,
    pub height: u32,
    pub refresh_rate: u32,
    pub pixel_format: PixelFormat,
}

impl DisplayMode {
    pub const fn new(width: u32, height: u32, refresh_rate: u32, format: PixelFormat) -> Self {
        DisplayMode {
            width,
            height,
            refresh_rate,
            pixel_format: format,
        }
    }

    pub fn pixels_per_line(&self) -> u32 {
        self.width
    }

    pub fn bytes_per_pixel(&self) -> u32 {
        match self.pixel_format {
            PixelFormat::RGB888 | PixelFormat::BGR888 => 3,
            PixelFormat::RGBA8888 | PixelFormat::ARGB8888 => 4,
            PixelFormat::RGB565 | PixelFormat::RGBA5551 => 2,
            PixelFormat::RGBA4444 => 2,
        }
    }

    pub fn frame_buffer_size(&self) -> usize {
        (self.width * self.height * self.bytes_per_pixel()) as usize
    }
}

/// 显示缓冲区
pub struct DisplayBuffer {
    pub width: u32,
    pub height: u32,
    pub pixel_format: PixelFormat,
    pub data: *mut u8,
    pub size: usize,
}

impl DisplayBuffer {
    pub fn new(width: u32, height: u32, format: PixelFormat) -> Result<Self, i32> {
        let size = (width * height * format.bytes_per_pixel()) as usize;
        
        // 分配内存
        let data = crate::allocator::malloc(size);
        if data.is_null() {
            return Err(-1);
        }

        Ok(DisplayBuffer {
            width,
            height,
            pixel_format: format,
            data,
            size,
        })
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Option<u32> {
        if x >= self.width || y >= self.height {
            return None;
        }

        let offset = ((y * self.width + x) * self.pixel_format.bytes_per_pixel()) as usize;
        if offset + self.pixel_format.bytes_per_pixel() as usize > self.size {
            return None;
        }

        let ptr = unsafe { self.data.add(offset) };
        let value = match self.pixel_format.bytes_per_pixel() {
            3 => unsafe {
                (*ptr as u32) | ((*(ptr.add(1)) as u32) << 8) | ((*(ptr.add(2)) as u32) << 16)
            },
            4 => unsafe {
                *(ptr as *const u32)
            },
            2 => unsafe {
                *(ptr as *const u16) as u32
            },
            _ => 0,
        };

        Some(value)
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: u32) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }

        let offset = ((y * self.width + x) * self.pixel_format.bytes_per_pixel()) as usize;
        if offset + self.pixel_format.bytes_per_pixel() as usize > self.size {
            return false;
        }

        let ptr = unsafe { self.data.add(offset) };
        
        match self.pixel_format.bytes_per_pixel() {
            3 => unsafe {
                *ptr = (color & 0xFF) as u8;
                *ptr.add(1) = ((color >> 8) & 0xFF) as u8;
                *ptr.add(2) = ((color >> 16) & 0xFF) as u8;
            },
            4 => unsafe {
                *(ptr as *mut u32) = color;
            },
            2 => unsafe {
                *(ptr as *mut u16) = (color & 0xFFFF) as u16;
            },
            _ => return false,
        }

        true
    }

    pub fn fill_rect(&mut self, x: u32, y: u32, width: u32, height: u32, color: u32) {
        let x_end = (x + width).min(self.width);
        let y_end = (y + height).min(self.height);

        for py in y..y_end {
            for px in x..x_end {
                self.set_pixel(px, py, color);
            }
        }
    }

    pub fn clear(&mut self, color: u32) {
        self.fill_rect(0, 0, self.width, self.height, color);
    }

    pub fn blit(&mut self, src: &DisplayBuffer, src_x: u32, src_y: u32, 
                dst_x: u32, dst_y: u32, width: u32, height: u32) -> bool {
        if src_x + width > src.width || src_y + height > src.height {
            return false;
        }
        if dst_x + width > self.width || dst_y + height > self.height {
            return false;
        }

        for y in 0..height {
            for x in 0..width {
                if let Some(color) = src.get_pixel(src_x + x, src_y + y) {
                    self.set_pixel(dst_x + x, dst_y + y, color);
                }
            }
        }

        true
    }
}

impl Drop for DisplayBuffer {
    fn drop(&mut self) {
        if !self.data.is_null() {
            crate::allocator::free(self.data);
        }
    }
}

/// 显示设备
pub struct DisplayDevice {
    pub device_type: DisplayType,
    pub mode: DisplayMode,
    pub buffer: Option<DisplayBuffer>,
    pub is_initialized: bool,
}

impl DisplayDevice {
    pub fn new(device_type: DisplayType) -> Self {
        DisplayDevice {
            device_type,
            mode: DisplayMode::new(800, 600, 60, PixelFormat::RGB888),
            buffer: None,
            is_initialized: false,
        }
    }

    pub fn initialize(&mut self, mode: DisplayMode) -> Result<(), i32> {
        self.mode = mode;
        
        match self.device_type {
            DisplayType::Framebuffer => {
                self.buffer = Some(DisplayBuffer::new(mode.width, mode.height, mode.pixel_format)?);
            }
            DisplayType::VgaText => {
                // VGA文本模式不需要缓冲区
                self.buffer = None;
            }
            DisplayType::Serial => {
                // 串口模式
                self.buffer = None;
            }
            DisplayType::Network => {
                // 网络显示模式
                self.buffer = Some(DisplayBuffer::new(mode.width, mode.height, mode.pixel_format)?);
            }
        }

        self.is_initialized = true;
        Ok(())
    }

    pub fn get_mode(&self) -> DisplayMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: DisplayMode) -> Result<(), i32> {
        if self.is_initialized {
            self.initialize(mode)
        } else {
            self.mode = mode;
            Ok(())
        }
    }

    pub fn clear(&mut self, color: u32) -> bool {
        if let Some(ref mut buffer) = self.buffer {
            buffer.clear(color);
            true
        } else {
            false
        }
    }

    pub fn flush(&self) -> bool {
        match self.device_type {
            DisplayType::Framebuffer => {
                if let Some(ref buffer) = self.buffer {
                    unsafe {
                        crate::sys::syscall::sys_write(
                            1, // stdout
                            buffer.data as *const _,
                            buffer.size,
                        ) >= 0
                    }
                } else {
                    false
                }
            }
            DisplayType::VgaText => {
                true
            }
            DisplayType::Serial => {
                true
            }
            DisplayType::Network => {
                true
            }
        }
    }
}

/// 显示管理器
pub struct DisplayManager {
    pub devices: Vec<DisplayDevice>,
    pub active_device: Option<usize>,
}

impl DisplayManager {
    pub fn new() -> Self {
        DisplayManager {
            devices: Vec::new(),
            active_device: None,
        }
    }

    pub fn add_device(&mut self, device: DisplayDevice) -> usize {
        self.devices.push(device);
        self.devices.len() - 1
    }

    pub fn get_device(&self, index: usize) -> Option<&DisplayDevice> {
        self.devices.get(index)
    }

    pub fn get_device_mut(&mut self, index: usize) -> Option<&mut DisplayDevice> {
        self.devices.get_mut(index)
    }

    pub fn set_active_device(&mut self, index: usize) -> bool {
        if index < self.devices.len() {
            self.active_device = Some(index);
            true
        } else {
            false
        }
    }

    pub fn get_active_device(&self) -> Option<&DisplayDevice> {
        self.active_device.map(|idx| &self.devices[idx])
    }

    pub fn get_active_device_mut(&mut self) -> Option<&mut DisplayDevice> {
        self.active_device.map(|idx| &mut self.devices[idx])
    }

    pub fn clear_all(&mut self, color: u32) {
        for device in &mut self.devices {
            device.clear(color);
        }
    }

    pub fn flush_all(&self) {
        for device in &self.devices {
            device.flush();
        }
    }
}

// 全局显示管理器
static mut DISPLAY_MANAGER: Option<DisplayManager> = None;

pub fn init_display() -> Result<(), i32> {
    unsafe {
        core::ptr::write(&raw mut DISPLAY_MANAGER, Some(DisplayManager::new()));
    }
    Ok(())
}

pub fn get_display_manager() -> Option<&'static mut DisplayManager> {
    unsafe { 
        core::ptr::addr_of_mut!(DISPLAY_MANAGER).as_mut().unwrap().as_mut()
    }
}

// C兼容的显示API
#[no_mangle]
pub extern "C" fn stadion_display_init(width: u32, height: u32, format: u32) -> i32 {
    let pixel_format = match format {
        0 => PixelFormat::RGB888,
        1 => PixelFormat::BGR888,
        2 => PixelFormat::RGBA8888,
        3 => PixelFormat::ARGB8888,
        4 => PixelFormat::RGB565,
        5 => PixelFormat::RGBA5551,
        6 => PixelFormat::RGBA4444,
        _ => return -1,
    };

    let mode = DisplayMode::new(width, height, 60, pixel_format);
    
    if let Some(manager) = get_display_manager() {
        if let Some(device) = manager.get_active_device_mut() {
            if device.initialize(mode).is_ok() {
                return 0;
            }
        }
    }
    
    -1
}

#[no_mangle]
pub extern "C" fn stadion_display_clear(color: u32) -> i32 {
    if let Some(manager) = get_display_manager() {
        if let Some(device) = manager.get_active_device_mut() {
            if device.clear(color) {
                return 0;
            }
        }
    }
    -1
}

#[no_mangle]
pub extern "C" fn stadion_display_flush() -> i32 {
    if let Some(manager) = get_display_manager() {
        manager.flush_all();
        return 0;
    }
    -1
}

#[no_mangle]
pub extern "C" fn stadion_display_set_pixel(x: u32, y: u32, color: u32) -> i32 {
    if let Some(manager) = get_display_manager() {
        if let Some(device) = manager.get_active_device_mut() {
            if let Some(ref mut buffer) = device.buffer {
                if buffer.set_pixel(x, y, color) {
                    return 0;
                }
            }
        }
    }
    -1
}

#[no_mangle]
pub extern "C" fn stadion_display_fill_rect(x: u32, y: u32, width: u32, height: u32, color: u32) -> i32 {
    if let Some(manager) = get_display_manager() {
        if let Some(device) = manager.get_active_device_mut() {
            if let Some(ref mut buffer) = device.buffer {
                buffer.fill_rect(x, y, width, height, color);
                return 0;
            }
        }
    }
    -1
}