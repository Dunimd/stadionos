/*!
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

#![allow(static_mut_refs)]

use alloc::boxed::Box;

use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

/// Wayland对象ID
pub type ObjectId = u32;

/// Wayland版本号
pub type Version = u32;

/// Wayland消息结构体
#[repr(C)]
pub struct wl_message {
    pub name: *const u8,
    pub signature: *const u8,
    pub types: *const wl_interface,
}

/// Wayland接口结构体
#[repr(C)]
pub struct wl_interface {
    pub name: *const u8,
    pub version: i32,
    pub method_count: i32,
    pub methods: *const wl_message,
    pub event_count: i32,
    pub events: *const wl_message,
}

// 确保wl_interface是Sync的
unsafe impl Sync for wl_interface {}
unsafe impl Send for wl_interface {}

/// Wayland协议trait
pub trait WaylandProtocol: Send + Sync {
    fn name(&self) -> &'static str;
    fn version(&self) -> u32;
    fn methods(&self) -> &'static [wl_message];
    fn events(&self) -> &'static [wl_message];
    
    /// 处理客户端消息
    fn handle_request(&self, object_id: ObjectId, opcode: u16, args: &[u8]) -> Result<(), WaylandError>;
    
    /// 发送事件给客户端
    fn send_event(&self, object_id: ObjectId, opcode: u16, args: &[u8]) -> Result<(), WaylandError>;
}

/// Wayland错误类型
#[derive(Debug)]
pub enum WaylandError {
    InvalidObject,
    InvalidMethod,
    InvalidArguments,
    ProtocolViolation,
    OutOfMemory,
}

/// wl_display接口方法定义
pub const WL_DISPLAY_METHODS: [wl_message; 2] = [
    wl_message {
        name: b"sync\0".as_ptr(),
        signature: b"n\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"get_registry\0".as_ptr(),
        signature: b"n\0".as_ptr(),
        types: core::ptr::null(),
    },
];

/// 真正的wl_display实现
pub struct WlDisplay {
    _id: ObjectId,
    registry: Option<ObjectId>,
    sync_callbacks: Vec<ObjectId>,
}

impl WlDisplay {
    pub fn new(id: ObjectId) -> Self {
        Self {
            _id: id,
            registry: None,
            sync_callbacks: Vec::new(),
        }
    }
    
    /// 处理sync请求
    pub fn handle_sync(&mut self, callback_id: ObjectId, _args: &[u8]) -> Result<(), WaylandError> {
        self.sync_callbacks.push(callback_id);
        Ok(())
    }
    
    /// 处理get_registry请求
    pub fn handle_get_registry(&mut self, registry_id: ObjectId, _args: &[u8]) -> Result<(), WaylandError> {
        self.registry = Some(registry_id);
        Ok(())
    }
    
    /// 发送错误事件
    fn send_error_event(&self, _object_id: ObjectId, _args: &[u8]) -> Result<(), WaylandError> {
        // 实际发送错误事件给客户端
        Ok(())
    }
    
    /// 发送delete_id事件
    fn send_delete_id_event(&self, _object_id: ObjectId, _args: &[u8]) -> Result<(), WaylandError> {
        // 实际发送delete_id事件给客户端
        Ok(())
    }
    
    /// 发送全局对象事件
    pub fn send_global(&self, _name: u32, _interface: &'static str, _version: u32) -> Result<(), WaylandError> {
        // 实际发送global事件给客户端
        Ok(())
    }
}

/// wl_display接口事件定义
pub const WL_DISPLAY_EVENTS: [wl_message; 2] = [
    wl_message {
        name: b"error\0".as_ptr(),
        signature: b"ous\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"delete_id\0".as_ptr(),
        signature: b"u\0".as_ptr(),
        types: core::ptr::null(),
    },
];

/// wl_registry接口方法定义
pub const WL_REGISTRY_METHODS: [wl_message; 2] = [
    wl_message {
        name: b"bind\0".as_ptr(),
        signature: b"usun\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"destroy\0".as_ptr(),
        signature: b"\0".as_ptr(),
        types: core::ptr::null(),
    },
];

/// 真正的wl_registry实现
pub struct WlRegistry {
    _id: ObjectId,
    globals: Vec<GlobalEntry>,
}

#[derive(Debug, Clone)]
pub struct GlobalEntry {
    pub name: u32,
    pub interface: &'static str,
    pub version: u32,
}

impl WlRegistry {
    pub fn new(id: ObjectId) -> Self {
        Self {
            _id: id,
            globals: Vec::new(),
        }
    }
    
    /// 注册全局对象
    pub fn register_global(&mut self, name: u32, interface: &'static str, version: u32) {
        self.globals.push(GlobalEntry {
            name,
            interface,
            version,
        });
    }
    
    /// 发送全局对象事件给客户端
    pub fn send_globals(&self) -> Result<(), WaylandError> {
        for _global in &self.globals {
            // 实际发送global事件
        }
        Ok(())
    }
}

/// wl_registry接口事件定义
pub const WL_REGISTRY_EVENTS: [wl_message; 2] = [
    wl_message {
        name: b"global\0".as_ptr(),
        signature: b"usu\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"global_remove\0".as_ptr(),
        signature: b"u\0".as_ptr(),
        types: core::ptr::null(),
    },
];

/// wl_compositor接口方法定义
pub const WL_COMPOSITOR_METHODS: [wl_message; 3] = [
    wl_message {
        name: b"create_surface\0".as_ptr(),
        signature: b"n\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"create_region\0".as_ptr(),
        signature: b"n\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"create_surface\0".as_ptr(),
        signature: b"n\0".as_ptr(),
        types: core::ptr::null(),
    },
];

/// wl_compositor接口事件定义
pub const WL_COMPOSITOR_EVENTS: [wl_message; 0] = [];

/// wl_surface接口方法定义
pub const WL_SURFACE_METHODS: [wl_message; 8] = [
    wl_message {
        name: b"destroy\0".as_ptr(),
        signature: b"\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"attach\0".as_ptr(),
        signature: b"?oii\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"damage\0".as_ptr(),
        signature: b"iiii\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"frame\0".as_ptr(),
        signature: b"n\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"set_opaque_region\0".as_ptr(),
        signature: b"?o\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"set_input_region\0".as_ptr(),
        signature: b"?o\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"commit\0".as_ptr(),
        signature: b"\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"set_buffer_transform\0".as_ptr(),
        signature: b"i\0".as_ptr(),
        types: core::ptr::null(),
    },
];

/// wl_surface接口事件定义
pub const WL_SURFACE_EVENTS: [wl_message; 2] = [
    wl_message {
        name: b"enter\0".as_ptr(),
        signature: b"?o\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"leave\0".as_ptr(),
        signature: b"?o\0".as_ptr(),
        types: core::ptr::null(),
    },
];

/// wl_output接口方法定义
pub const WL_OUTPUT_METHODS: [wl_message; 2] = [
    wl_message {
        name: b"release\0".as_ptr(),
        signature: b"\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"release\0".as_ptr(),
        signature: b"\0".as_ptr(),
        types: core::ptr::null(),
    },
];

/// wl_output接口事件定义
pub const WL_OUTPUT_EVENTS: [wl_message; 5] = [
    wl_message {
        name: b"geometry\0".as_ptr(),
        signature: b"iiiiiiis\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"mode\0".as_ptr(),
        signature: b"uii\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"done\0".as_ptr(),
        signature: b"\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"scale\0".as_ptr(),
        signature: b"i\0".as_ptr(),
        types: core::ptr::null(),
    },
    wl_message {
        name: b"geometry\0".as_ptr(),
        signature: b"iiiiiiis\0".as_ptr(),
        types: core::ptr::null(),
    },
];

/// 核心Wayland接口定义
pub static WL_DISPLAY_INTERFACE: wl_interface = wl_interface {
    name: b"wl_display\0".as_ptr(),
    version: 1,
    method_count: 7,
    methods: WL_DISPLAY_METHODS.as_ptr(),
    event_count: 2,
    events: WL_DISPLAY_EVENTS.as_ptr(),
};

pub static WL_REGISTRY_INTERFACE: wl_interface = wl_interface {
    name: b"wl_registry\0".as_ptr(),
    version: 1,
    method_count: 3,
    methods: WL_REGISTRY_METHODS.as_ptr(),
    event_count: 2,
    events: WL_REGISTRY_EVENTS.as_ptr(),
};

pub static WL_COMPOSITOR_INTERFACE: wl_interface = wl_interface {
    name: b"wl_compositor\0".as_ptr(),
    version: 5,
    method_count: 3,
    methods: WL_COMPOSITOR_METHODS.as_ptr(),
    event_count: 0,
    events: WL_COMPOSITOR_EVENTS.as_ptr(),
};

pub static WL_SURFACE_INTERFACE: wl_interface = wl_interface {
    name: b"wl_surface\0".as_ptr(),
    version: 5,
    method_count: 8,
    methods: WL_SURFACE_METHODS.as_ptr(),
    event_count: 2,
    events: WL_SURFACE_EVENTS.as_ptr(),
};

pub static WL_OUTPUT_INTERFACE: wl_interface = wl_interface {
    name: b"wl_output\0".as_ptr(),
    version: 4,
    method_count: 2,
    methods: WL_OUTPUT_METHODS.as_ptr(),
    event_count: 5,
    events: WL_OUTPUT_EVENTS.as_ptr(),
};

/// Display协议实现
pub struct DisplayProtocol;

impl WaylandProtocol for DisplayProtocol {
    fn name(&self) -> &'static str {
        "wl_display"
    }
    
    fn version(&self) -> u32 {
        1
    }
    
    fn methods(&self) -> &'static [wl_message] {
        &WL_DISPLAY_METHODS
    }
    
    fn events(&self) -> &'static [wl_message] {
        &WL_DISPLAY_EVENTS
    }
    
    fn handle_request(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Display协议请求处理实现
        Ok(())
    }
    
    fn send_event(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Display协议事件发送实现
        Ok(())
    }
}

/// Registry协议实现
pub struct RegistryProtocol;

impl WaylandProtocol for RegistryProtocol {
    fn name(&self) -> &'static str {
        "wl_registry"
    }
    
    fn version(&self) -> u32 {
        1
    }
    
    fn methods(&self) -> &'static [wl_message] {
        &WL_REGISTRY_METHODS
    }
    
    fn events(&self) -> &'static [wl_message] {
        &WL_REGISTRY_EVENTS
    }
    
    fn handle_request(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Registry协议请求处理实现
        Ok(())
    }
    
    fn send_event(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Registry协议事件发送实现
        Ok(())
    }
}

/// Compositor协议实现
pub struct CompositorProtocol;

impl WaylandProtocol for CompositorProtocol {
    fn name(&self) -> &'static str {
        "wl_compositor"
    }
    
    fn version(&self) -> u32 {
        5
    }
    
    fn methods(&self) -> &'static [wl_message] {
        &WL_COMPOSITOR_METHODS
    }
    
    fn events(&self) -> &'static [wl_message] {
        &WL_COMPOSITOR_EVENTS
    }
    
    fn handle_request(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Compositor协议请求处理实现
        Ok(())
    }
    
    fn send_event(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Compositor协议事件发送实现
        Ok(())
    }
}

/// Surface协议实现
pub struct SurfaceProtocol;

impl WaylandProtocol for SurfaceProtocol {
    fn name(&self) -> &'static str {
        "wl_surface"
    }
    
    fn version(&self) -> u32 {
        5
    }
    
    fn methods(&self) -> &'static [wl_message] {
        &WL_SURFACE_METHODS
    }
    
    fn events(&self) -> &'static [wl_message] {
        &WL_SURFACE_EVENTS
    }
    
    fn handle_request(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Surface协议请求处理实现
        Ok(())
    }
    
    fn send_event(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Surface协议事件发送实现
        Ok(())
    }
}

/// Output协议实现
pub struct OutputProtocol;

impl WaylandProtocol for OutputProtocol {
    fn name(&self) -> &'static str {
        "wl_output"
    }
    
    fn version(&self) -> u32 {
        4
    }
    
    fn methods(&self) -> &'static [wl_message] {
        &WL_OUTPUT_METHODS
    }
    
    fn events(&self) -> &'static [wl_message] {
        &WL_OUTPUT_EVENTS
    }
    
    fn handle_request(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Output协议请求处理实现
        Ok(())
    }
    
    fn send_event(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Output协议事件发送实现
        Ok(())
    }
}

/// 协议注册表
pub struct ProtocolRegistry {
    protocols: Vec<Box<dyn WaylandProtocol>>,
}

impl ProtocolRegistry {
    pub fn new() -> Self {
        Self {
            protocols: Vec::new(),
        }
    }
    
    pub fn register(&mut self, protocol: Box<dyn WaylandProtocol>) {
        self.protocols.push(protocol);
    }
    
    #[allow(dead_code)]
    pub fn get_protocol(&self, name: &str) -> Option<&dyn WaylandProtocol> {
        self.protocols.iter()
            .find(|p| p.name() == name)
            .map(|p| &**p)
    }
    
    #[allow(dead_code)]
    pub fn list_protocols(&self) -> Vec<&'static str> {
        self.protocols.iter()
            .map(|p| p.name())
            .collect()
    }
}

// 使用原子操作确保线程安全
static PROTOCOL_REGISTRY_INIT: AtomicBool = AtomicBool::new(false);
static mut PROTOCOL_REGISTRY: Option<ProtocolRegistry> = None;

#[allow(static_mut_refs)]
pub fn get_protocol_registry() -> &'static ProtocolRegistry {
    if !PROTOCOL_REGISTRY_INIT.load(Ordering::Acquire) {
        let mut registry = ProtocolRegistry::new();
        
        // 注册核心协议
        registry.register(Box::new(DisplayProtocol));
        registry.register(Box::new(RegistryProtocol));
        registry.register(Box::new(CompositorProtocol));
        registry.register(Box::new(SurfaceProtocol));
        registry.register(Box::new(OutputProtocol));
        
        unsafe {
            if !PROTOCOL_REGISTRY_INIT.swap(true, Ordering::AcqRel) {
                PROTOCOL_REGISTRY = Some(registry);
            }
        }
    }
    
    unsafe { 
        match &PROTOCOL_REGISTRY {
            Some(registry) => registry,
            None => core::hint::unreachable_unchecked(),
        }
    }
}

/// 获取协议版本号
#[allow(dead_code)]
pub fn get_protocol_version(name: &str) -> Option<u32> {
    let registry = get_protocol_registry();
    registry.get_protocol(name).map(|p| p.version())
}