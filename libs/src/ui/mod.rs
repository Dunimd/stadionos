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
use alloc::boxed::Box;
use alloc::string::String;
use crate::display::{DisplayBuffer, PixelFormat};

/// 窗口类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowType {
    Normal,
    Dialog,
    Popup,
    Tooltip,
    Menu,
    Desktop,
}

/// 窗口状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowState {
    Normal,
    Minimized,
    Maximized,
    Fullscreen,
    Hidden,
}

/// 窗口属性
#[derive(Debug, Clone)]
pub struct WindowAttributes {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub window_type: WindowType,
    pub resizable: bool,
    pub closable: bool,
    pub minimizable: bool,
    pub maximizable: bool,
    pub always_on_top: bool,
    pub transparent: bool,
}

impl Default for WindowAttributes {
    fn default() -> Self {
        Self {
            title: String::from("StadionOS Window"),
            width: 800,
            height: 600,
            x: 0,
            y: 0,
            window_type: WindowType::Normal,
            resizable: true,
            closable: true,
            minimizable: true,
            maximizable: true,
            always_on_top: false,
            transparent: false,
        }
    }
}

/// 窗口管理器
pub struct WindowManager {
    windows: Vec<Window>,
    active_window: Option<usize>,
    desktop_buffer: DisplayBuffer,
}

/// 窗口结构
pub struct Window {
    pub id: usize,
    pub attributes: WindowAttributes,
    pub state: WindowState,
    pub buffer: DisplayBuffer,
    pub visible: bool,
    pub z_order: usize,
}

impl Window {
    pub fn new(id: usize, attributes: WindowAttributes) -> Result<Self, i32> {
        let buffer = DisplayBuffer::new(
            attributes.width,
            attributes.height,
            PixelFormat::RGBA8888,
        )?;
        
        Ok(Self {
            id,
            attributes,
            state: WindowState::Normal,
            buffer,
            visible: true,
            z_order: 0,
        })
    }
    
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), i32> {
        self.attributes.width = width;
        self.attributes.height = height;
        self.buffer = DisplayBuffer::new(width, height, PixelFormat::RGBA8888)?;
        Ok(())
    }
    
    pub fn move_to(&mut self, x: i32, y: i32) {
        self.attributes.x = x;
        self.attributes.y = y;
    }
    
    pub fn show(&mut self) {
        self.visible = true;
    }
    
    pub fn hide(&mut self) {
        self.visible = false;
    }
    
    pub fn minimize(&mut self) {
        self.state = WindowState::Minimized;
    }
    
    pub fn maximize(&mut self) {
        self.state = WindowState::Maximized;
    }
    
    pub fn restore(&mut self) {
        self.state = WindowState::Normal;
    }
    
    pub fn close(&mut self) {
        self.visible = false;
        self.state = WindowState::Hidden;
    }
    
    pub fn clear(&mut self, color: u32) {
        self.buffer.clear(color);
    }
    
    pub fn draw_rect(&mut self, x: i32, y: i32, width: u32, height: u32, color: u32) {
        if x >= 0 && y >= 0 && (x + width as i32) <= self.attributes.width as i32 && (y + height as i32) <= self.attributes.height as i32 {
            self.buffer.fill_rect(x as u32, y as u32, width, height, color);
        }
    }
}

impl WindowManager {
    pub fn new(screen_width: u32, screen_height: u32) -> Result<Self, i32> {
        let desktop_buffer = DisplayBuffer::new(screen_width, screen_height, PixelFormat::RGBA8888)?;
        
        Ok(Self {
            windows: Vec::new(),
            active_window: None,
            desktop_buffer,
        })
    }
    
    pub fn create_window(&mut self, attributes: WindowAttributes) -> Result<usize, i32> {
        let id = self.windows.len();
        let window = Window::new(id, attributes)?;
        self.windows.push(window);
        Ok(id)
    }
    
    pub fn get_window(&self, id: usize) -> Option<&Window> {
        self.windows.get(id)
    }
    
    pub fn get_window_mut(&mut self, id: usize) -> Option<&mut Window> {
        self.windows.get_mut(id)
    }
    
    pub fn destroy_window(&mut self, id: usize) -> Result<(), i32> {
        if id < self.windows.len() {
            self.windows.remove(id);
            if let Some(active) = self.active_window {
                if active == id {
                    self.active_window = None;
                }
            }
            Ok(())
        } else {
            Err(-1)
        }
    }
    
    pub fn set_active_window(&mut self, id: usize) {
        if id < self.windows.len() {
            self.active_window = Some(id);
            // 提升z-order
            let windows_len = self.windows.len();
            if let Some(window) = self.windows.get_mut(id) {
                window.z_order = windows_len;
            }
            // 调整其他窗口的z-order
            for (i, w) in self.windows.iter_mut().enumerate() {
                if i != id {
                    w.z_order = w.z_order.saturating_sub(1);
                }
            }
        }
    }
    
    pub fn render(&mut self) {
        // 清空桌面背景
        self.desktop_buffer.clear(0xFF2E3440);
        
        // 获取窗口索引和z-order，避免借用冲突
        let mut window_indices: Vec<(usize, u32)> = self.windows
            .iter()
            .enumerate()
            .filter(|(_, w)| w.visible && w.state != WindowState::Minimized)
            .map(|(i, w)| (i, w.z_order as u32))
            .collect();
        
        window_indices.sort_by(|a, b| a.1.cmp(&b.1));
        
        for (index, _) in window_indices {
            let window = &self.windows[index];
            self.desktop_buffer.blit(
                &window.buffer,
                0, 0,
                window.attributes.x as u32,
                window.attributes.y as u32,
                window.attributes.width,
                window.attributes.height,
            );
        }
    }
    
// render_window_by_index方法已被内联到render方法中
    
    pub fn handle_mouse_event(&mut self, x: i32, y: i32, _button: MouseButton, _pressed: bool) {
        // 简单的鼠标事件处理
        if let Some(active_id) = self.active_window {
            if let Some(window) = self.windows.get_mut(active_id) {
                let wx = window.attributes.x;
                let wy = window.attributes.y;
                let ww = window.attributes.width as i32;
                let wh = window.attributes.height as i32;
                
                if x >= wx && x < wx + ww && y >= wy && y < wy + wh {
                    // 在窗口内
                }
            }
        }
    }
    
    pub fn handle_keyboard_event(&mut self, _key: KeyCode, _pressed: bool) {
        // 键盘事件处理
        if let Some(active_id) = self.active_window {
            if let Some(_window) = self.windows.get_mut(active_id) {
                // 处理键盘输入
            }
        }
    }
}

/// 鼠标按钮
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Other(u8),
}

/// 键盘按键
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCode {
    A, B, C, D, E, F, G, H, I, J, K, L, M,
    N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Key0, Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    Escape, Tab, Shift, Control, Alt, Space, Enter, Backspace,
    Left, Right, Up, Down,
    Other(u32),
}

/// 事件系统
pub struct EventSystem {
    #[allow(dead_code)]
    events: Vec<UIEvent>,
    handlers: Vec<Box<dyn Fn(&UIEvent)>>,
}

#[derive(Debug, Clone)]
pub enum UIEvent {
    WindowCreated { id: usize },
    WindowClosed { id: usize },
    WindowResized { id: usize, width: u32, height: u32 },
    MouseMove { x: i32, y: i32 },
    MouseClick { x: i32, y: i32, button: MouseButton },
    KeyPress { key: KeyCode },
    KeyRelease { key: KeyCode },
}

impl EventSystem {
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
            handlers: Vec::new(),
        }
    }
    
    pub fn add_handler(&mut self, handler: Box<dyn Fn(&UIEvent)>) {
        self.handlers.push(handler);
    }
    
    pub fn emit(&self, event: UIEvent) {
        for handler in &self.handlers {
            handler(&event);
        }
    }
}

/// 主题系统
pub struct Theme {
    pub primary_color: u32,
    pub secondary_color: u32,
    pub background_color: u32,
    pub text_color: u32,
    pub border_color: u32,
    pub accent_color: u32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            primary_color: 0xFF5E81AC,
            secondary_color: 0xFF81A1C1,
            background_color: 0xFF2E3440,
            text_color: 0xFFECEFF4,
            border_color: 0xFF4C566A,
            accent_color: 0xFF88C0D0,
        }
    }
}