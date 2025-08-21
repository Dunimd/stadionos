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

/// 输入设备类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum InputDeviceType {
    Keyboard = 0,
    Mouse = 1,
    Touch = 2,
    Gamepad = 3,
    Joystick = 4,
    Sensor = 5,
}

/// 键盘按键类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum KeyCode {
    A = 0x41, B = 0x42, C = 0x43, D = 0x44, E = 0x45, F = 0x46,
    G = 0x47, H = 0x48, I = 0x49, J = 0x4A, K = 0x4B, L = 0x4C,
    M = 0x4D, N = 0x4E, O = 0x4F, P = 0x50, Q = 0x51, R = 0x52,
    S = 0x53, T = 0x54, U = 0x55, V = 0x56, W = 0x57, X = 0x58,
    Y = 0x59, Z = 0x5A,
    
    // 数字键
    Key0 = 0x30, Key1 = 0x31, Key2 = 0x32, Key3 = 0x33, Key4 = 0x34,
    Key5 = 0x35, Key6 = 0x36, Key7 = 0x37, Key8 = 0x38, Key9 = 0x39,
    
    // 功能键
    F1 = 0x70, F2 = 0x71, F3 = 0x72, F4 = 0x73, F5 = 0x74,
    F6 = 0x75, F7 = 0x76, F8 = 0x77, F9 = 0x78, F10 = 0x79,
    F11 = 0x7A, F12 = 0x7B,
    
    // 控制键
    Escape = 0x1B,
    Tab = 0x09,
    CapsLock = 0x14,
    ShiftLeft = 0xA0,
    ShiftRight = 0xA1,
    CtrlLeft = 0xA2,
    CtrlRight = 0xA3,
    AltLeft = 0xA4,
    AltRight = 0xA5,
    Space = 0x20,
    Enter = 0x0D,
    Backspace = 0x08,
    
    // 方向键
    ArrowUp = 0x26,
    ArrowDown = 0x28,
    ArrowLeft = 0x25,
    ArrowRight = 0x27,
    
    // 其他
    Insert = 0x2D,
    Delete = 0x2E,
    Home = 0x24,
    End = 0x23,
    PageUp = 0x21,
    PageDown = 0x22,
    
    // 未知键
    Unknown = 0xFFFF,
}

impl KeyCode {
    pub fn from_u32(value: u32) -> KeyCode {
        match value {
            0x41 => KeyCode::A,
            0x42 => KeyCode::B,
            0x43 => KeyCode::C,
            0x44 => KeyCode::D,
            0x45 => KeyCode::E,
            0x46 => KeyCode::F,
            0x47 => KeyCode::G,
            0x48 => KeyCode::H,
            0x49 => KeyCode::I,
            0x4A => KeyCode::J,
            0x4B => KeyCode::K,
            0x4C => KeyCode::L,
            0x4D => KeyCode::M,
            0x4E => KeyCode::N,
            0x4F => KeyCode::O,
            0x50 => KeyCode::P,
            0x51 => KeyCode::Q,
            0x52 => KeyCode::R,
            0x53 => KeyCode::S,
            0x54 => KeyCode::T,
            0x55 => KeyCode::U,
            0x56 => KeyCode::V,
            0x57 => KeyCode::W,
            0x58 => KeyCode::X,
            0x59 => KeyCode::Y,
            0x5A => KeyCode::Z,
            0x30 => KeyCode::Key0,
            0x31 => KeyCode::Key1,
            0x32 => KeyCode::Key2,
            0x33 => KeyCode::Key3,
            0x34 => KeyCode::Key4,
            0x35 => KeyCode::Key5,
            0x36 => KeyCode::Key6,
            0x37 => KeyCode::Key7,
            0x38 => KeyCode::Key8,
            0x39 => KeyCode::Key9,
            0x70 => KeyCode::F1,
            0x71 => KeyCode::F2,
            0x72 => KeyCode::F3,
            0x73 => KeyCode::F4,
            0x74 => KeyCode::F5,
            0x75 => KeyCode::F6,
            0x76 => KeyCode::F7,
            0x77 => KeyCode::F8,
            0x78 => KeyCode::F9,
            0x79 => KeyCode::F10,
            0x7A => KeyCode::F11,
            0x7B => KeyCode::F12,
            0x1B => KeyCode::Escape,
            0x09 => KeyCode::Tab,
            0x14 => KeyCode::CapsLock,
            0xA0 => KeyCode::ShiftLeft,
            0xA1 => KeyCode::ShiftRight,
            0xA2 => KeyCode::CtrlLeft,
            0xA3 => KeyCode::CtrlRight,
            0xA4 => KeyCode::AltLeft,
            0xA5 => KeyCode::AltRight,
            0x20 => KeyCode::Space,
            0x0D => KeyCode::Enter,
            0x08 => KeyCode::Backspace,
            0x26 => KeyCode::ArrowUp,
            0x28 => KeyCode::ArrowDown,
            0x25 => KeyCode::ArrowLeft,
            0x27 => KeyCode::ArrowRight,
            0x2D => KeyCode::Insert,
            0x2E => KeyCode::Delete,
            0x24 => KeyCode::Home,
            0x23 => KeyCode::End,
            0x21 => KeyCode::PageUp,
            0x22 => KeyCode::PageDown,
            _ => KeyCode::Unknown,
        }
    }
}

/// 键盘修饰键
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyModifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
    pub caps_lock: bool,
    pub num_lock: bool,
}

impl KeyModifiers {
    pub const fn empty() -> Self {
        KeyModifiers {
            shift: false,
            ctrl: false,
            alt: false,
            meta: false,
            caps_lock: false,
            num_lock: false,
        }
    }

    pub fn is_empty(&self) -> bool {
        !self.shift && !self.ctrl && !self.alt && !self.meta && 
        !self.caps_lock && !self.num_lock
    }
}

/// 键盘事件
#[derive(Debug, Clone, Copy)]
pub struct KeyboardEvent {
    pub key_code: KeyCode,
    pub pressed: bool,
    pub modifiers: KeyModifiers,
    pub timestamp: u64,
}

impl KeyboardEvent {
    pub fn new(key_code: KeyCode, pressed: bool, modifiers: KeyModifiers) -> Self {
        let timestamp = crate::sys::time::TimeUtils::timestamp_ms().unwrap_or(0);
        KeyboardEvent {
            key_code,
            pressed,
            modifiers,
            timestamp,
        }
    }

    pub fn is_key_down(&self, key: KeyCode) -> bool {
        self.key_code == key && self.pressed
    }

    pub fn is_key_up(&self, key: KeyCode) -> bool {
        self.key_code == key && !self.pressed
    }
}

/// 鼠标按钮
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum MouseButton {
    Left = 0,
    Right = 1,
    Middle = 2,
    Back = 3,
    Forward = 4,
}

/// 鼠标事件
#[derive(Debug, Clone, Copy)]
pub struct MouseEvent {
    pub x: i32,
    pub y: i32,
    pub delta_x: i32,
    pub delta_y: i32,
    pub button: Option<MouseButton>,
    pub pressed: bool,
    pub timestamp: u64,
}

impl MouseEvent {
    pub fn new(x: i32, y: i32, delta_x: i32, delta_y: i32, 
               button: Option<MouseButton>, pressed: bool) -> Self {
        let timestamp = crate::sys::time::TimeUtils::timestamp_ms().unwrap_or(0);
        MouseEvent {
            x,
            y,
            delta_x,
            delta_y,
            button,
            pressed,
            timestamp,
        }
    }

    pub fn is_button_down(&self, button: MouseButton) -> bool {
        self.button == Some(button) && self.pressed
    }

    pub fn is_button_up(&self, button: MouseButton) -> bool {
        self.button == Some(button) && !self.pressed
    }
}

/// 触摸事件
#[derive(Debug, Clone, Copy)]
pub struct TouchEvent {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub pressure: u32,
    pub timestamp: u64,
}

impl TouchEvent {
    pub fn new(id: u32, x: i32, y: i32, pressure: u32) -> Self {
        let timestamp = crate::sys::time::TimeUtils::timestamp_ms().unwrap_or(0);
        TouchEvent {
            id,
            x,
            y,
            pressure,
            timestamp,
        }
    }
}

/// 输入事件类型
#[derive(Debug, Clone, Copy)]
pub enum InputEvent {
    Keyboard(KeyboardEvent),
    Mouse(MouseEvent),
    Touch(TouchEvent),
}

/// 输入设备状态
#[derive(Debug, Clone)]
pub struct InputDeviceState {
    pub device_type: InputDeviceType,
    pub connected: bool,
    pub enabled: bool,
    pub last_activity: u64,
}

impl InputDeviceState {
    pub fn new(device_type: InputDeviceType) -> Self {
        InputDeviceState {
            device_type,
            connected: false,
            enabled: true,
            last_activity: 0,
        }
    }
}

/// 键盘状态
#[derive(Debug, Clone)]
pub struct KeyboardState {
    pub key_states: [bool; 256],
    pub modifiers: KeyModifiers,
}

impl KeyboardState {
    pub fn new() -> Self {
        KeyboardState {
            key_states: [false; 256],
            modifiers: KeyModifiers::empty(),
        }
    }

    pub fn is_key_pressed(&self, key: KeyCode) -> bool {
        self.key_states[key as usize]
    }

    pub fn update_key(&mut self, key: KeyCode, pressed: bool) {
        self.key_states[key as usize] = pressed;
        
        // 更新修饰键状态
        match key {
            KeyCode::ShiftLeft | KeyCode::ShiftRight => self.modifiers.shift = pressed,
            KeyCode::CtrlLeft | KeyCode::CtrlRight => self.modifiers.ctrl = pressed,
            KeyCode::AltLeft | KeyCode::AltRight => self.modifiers.alt = pressed,
            KeyCode::CapsLock => if pressed { self.modifiers.caps_lock = !self.modifiers.caps_lock },
            _ => {},
        }
    }
}

/// 鼠标状态
#[derive(Debug, Clone)]
pub struct MouseState {
    pub x: i32,
    pub y: i32,
    pub button_states: [bool; 5],
    pub wheel_delta: i32,
}

impl MouseState {
    pub fn new() -> Self {
        MouseState {
            x: 0,
            y: 0,
            button_states: [false; 5],
            wheel_delta: 0,
        }
    }

    pub fn is_button_pressed(&self, button: MouseButton) -> bool {
        self.button_states[button as usize]
    }

    pub fn update_position(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
    }

    pub fn update_button(&mut self, button: MouseButton, pressed: bool) {
        self.button_states[button as usize] = pressed;
    }
}

/// 输入管理器
pub struct InputManager {
    pub keyboard: KeyboardState,
    pub mouse: MouseState,
    pub touch_events: Vec<TouchEvent>,
    pub event_queue: Vec<InputEvent>,
    pub devices: Vec<InputDeviceState>,
}

impl InputManager {
    pub fn new() -> Self {
        InputManager {
            keyboard: KeyboardState::new(),
            mouse: MouseState::new(),
            touch_events: Vec::new(),
            event_queue: Vec::new(),
            devices: Vec::new(),
        }
    }

    pub fn add_device(&mut self, device_type: InputDeviceType) -> usize {
        let device = InputDeviceState::new(device_type);
        self.devices.push(device);
        self.devices.len() - 1
    }

    pub fn get_device(&self, index: usize) -> Option<&InputDeviceState> {
        self.devices.get(index)
    }

    pub fn get_device_mut(&mut self, index: usize) -> Option<&mut InputDeviceState> {
        self.devices.get_mut(index)
    }

    pub fn process_keyboard_event(&mut self, event: KeyboardEvent) {
        self.keyboard.update_key(event.key_code, event.pressed);
        self.event_queue.push(InputEvent::Keyboard(event));
    }

    pub fn process_mouse_event(&mut self, event: MouseEvent) {
        self.mouse.update_position(event.x, event.y);
        if let Some(button) = event.button {
            self.mouse.update_button(button, event.pressed);
        }
        self.event_queue.push(InputEvent::Mouse(event));
    }

    pub fn process_touch_event(&mut self, event: TouchEvent) {
        self.touch_events.push(event);
        self.event_queue.push(InputEvent::Touch(event));
    }

    pub fn get_next_event(&mut self) -> Option<InputEvent> {
        if self.event_queue.is_empty() {
            None
        } else {
            Some(self.event_queue.remove(0))
        }
    }

    pub fn has_events(&self) -> bool {
        !self.event_queue.is_empty()
    }

    pub fn clear_events(&mut self) {
        self.event_queue.clear();
        self.touch_events.clear();
    }

    pub fn poll_events(&mut self) -> bool {
        // 从输入设备读取事件
        // 这里简化处理，实际需要从硬件或系统输入子系统读取
        false
    }
}

// 全局输入管理器
static mut INPUT_MANAGER: Option<InputManager> = None;

pub fn init_input() -> Result<(), i32> {
    unsafe {
        core::ptr::write(&raw mut INPUT_MANAGER, Some(InputManager::new()));
        
        // 添加默认设备
        if let Some(manager) = core::ptr::addr_of_mut!(INPUT_MANAGER).as_mut().unwrap().as_mut() {
            manager.add_device(InputDeviceType::Keyboard);
            manager.add_device(InputDeviceType::Mouse);
            manager.add_device(InputDeviceType::Touch);
        }
    }
    Ok(())
}

pub fn get_input_manager() -> Option<&'static mut InputManager> {
    unsafe { 
        core::ptr::addr_of_mut!(INPUT_MANAGER).as_mut().unwrap().as_mut()
    }
}

/// 输入事件处理
pub struct InputHandler {
    pub on_key_down: Option<fn(KeyCode, KeyModifiers)>,
    pub on_key_up: Option<fn(KeyCode, KeyModifiers)>,
    pub on_mouse_move: Option<fn(i32, i32)>,
    pub on_mouse_button_down: Option<fn(MouseButton, i32, i32)>,
    pub on_mouse_button_up: Option<fn(MouseButton, i32, i32)>,
    pub on_touch: Option<fn(u32, i32, i32, u32)>,
}

impl InputHandler {
    pub fn new() -> Self {
        InputHandler {
            on_key_down: None,
            on_key_up: None,
            on_mouse_move: None,
            on_mouse_button_down: None,
            on_mouse_button_up: None,
            on_touch: None,
        }
    }

    pub fn process_events(&mut self) {
        if let Some(manager) = get_input_manager() {
            while let Some(event) = manager.get_next_event() {
                match event {
                    InputEvent::Keyboard(key_event) => {
                        if key_event.pressed {
                            if let Some(handler) = self.on_key_down {
                                handler(key_event.key_code, key_event.modifiers);
                            }
                        } else {
                            if let Some(handler) = self.on_key_up {
                                handler(key_event.key_code, key_event.modifiers);
                            }
                        }
                    }
                    InputEvent::Mouse(mouse_event) => {
                        if let Some(button) = mouse_event.button {
                            if mouse_event.pressed {
                                if let Some(handler) = self.on_mouse_button_down {
                                    handler(button, mouse_event.x, mouse_event.y);
                                }
                            } else {
                                if let Some(handler) = self.on_mouse_button_up {
                                    handler(button, mouse_event.x, mouse_event.y);
                                }
                            }
                        } else {
                            if let Some(handler) = self.on_mouse_move {
                                handler(mouse_event.x, mouse_event.y);
                            }
                        }
                    }
                    InputEvent::Touch(touch_event) => {
                        if let Some(handler) = self.on_touch {
                            handler(touch_event.id, touch_event.x, touch_event.y, touch_event.pressure);
                        }
                    }
                }
            }
        }
    }
}

// C兼容的输入API
#[no_mangle]
pub extern "C" fn stadion_input_init() -> i32 {
    if init_input().is_ok() {
        0
    } else {
        -1
    }
}

#[no_mangle]
pub extern "C" fn stadion_input_poll() -> i32 {
    if let Some(manager) = get_input_manager() {
        if manager.poll_events() {
            1
        } else {
            0
        }
    } else {
        -1
    }
}

#[no_mangle]
pub extern "C" fn stadion_input_is_key_pressed(key: u32) -> i32 {
    if let Some(manager) = get_input_manager() {
        if manager.keyboard.is_key_pressed(KeyCode::from_u32(key)) {
            1
        } else {
            0
        }
    } else {
        -1
    }
}

#[no_mangle]
pub extern "C" fn stadion_input_get_mouse_pos(x: *mut i32, y: *mut i32) -> i32 {
    if let Some(manager) = get_input_manager() {
        unsafe {
            *x = manager.mouse.x;
            *y = manager.mouse.y;
        }
        0
    } else {
        -1
    }
}

#[no_mangle]
pub extern "C" fn stadion_input_is_mouse_button_pressed(button: u32) -> i32 {
    if let Some(manager) = get_input_manager() {
        let mouse_button = match button {
            0 => MouseButton::Left,
            1 => MouseButton::Right,
            2 => MouseButton::Middle,
            3 => MouseButton::Back,
            4 => MouseButton::Forward,
            _ => return -1,
        };
        
        if manager.mouse.is_button_pressed(mouse_button) {
            1
        } else {
            0
        }
    } else {
        -1
    }
}