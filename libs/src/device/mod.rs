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
use alloc::format;
use alloc::vec::Vec;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::string::ToString;
use crate::rt::time::Instant;
use core::sync::atomic::{AtomicU32, Ordering};
use crate::libc::{enumerate_devices as libc_enumerate_devices, free_devices as libc_free_devices, get_device_info as libc_get_device_info, open_device as libc_open_device, device_id_from_path as libc_device_id_from_path, register_device_listener as libc_register_device_listener, unregister_device_listener as libc_unregister_device_listener};

/// 设备ID - 64位全局唯一
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DeviceId(u64);

impl DeviceId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
    
    pub fn as_u64(&self) -> u64 {
        self.0
    }
    
    pub fn is_valid(&self) -> bool {
        self.0 > 0 && self.0 < u64::MAX
    }
}

impl core::fmt::Display for DeviceId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 设备类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceType {
    Unknown,
    Block,          // 块设备
    Char,           // 字符设备
    Network,        // 网络设备
    Input,          // 输入设备
    Display,        // 显示设备
    Audio,          // 音频设备
    Storage,        // 存储设备
    Sensor,         // 传感器
    Camera,         // 摄像头
    Printer,        // 打印机
    Usb,            // USB设备
    Pci,            // PCI设备
    Virtual,        // 虚拟设备
}

impl From<DeviceType> for u32 {
    fn from(value: DeviceType) -> u32 {
        match value {
            DeviceType::Unknown => 0,
            DeviceType::Block => 1,
            DeviceType::Char => 2,
            DeviceType::Network => 3,
            DeviceType::Input => 4,
            DeviceType::Display => 5,
            DeviceType::Audio => 6,
            DeviceType::Storage => 7,
            DeviceType::Sensor => 8,
            DeviceType::Camera => 9,
            DeviceType::Printer => 10,
            DeviceType::Usb => 11,
            DeviceType::Pci => 12,
            DeviceType::Virtual => 13,
        }
    }
}

impl From<u32> for DeviceType {
    fn from(value: u32) -> Self {
        match value {
            1 => DeviceType::Block,
            2 => DeviceType::Char,
            3 => DeviceType::Network,
            4 => DeviceType::Input,
            5 => DeviceType::Display,
            6 => DeviceType::Audio,
            7 => DeviceType::Storage,
            8 => DeviceType::Sensor,
            9 => DeviceType::Camera,
            10 => DeviceType::Printer,
            11 => DeviceType::Usb,
            12 => DeviceType::Pci,
            13 => DeviceType::Virtual,
            _ => DeviceType::Unknown,
        }
    }
}

/// 设备状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceState {
    Unknown,
    Present,        // 存在但未初始化
    Initialized,    // 已初始化
    Active,         // 活跃使用中
    Suspended,      // 挂起状态
    Removed,        // 已移除
    Error,          // 错误状态
}

/// 设备权限
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DevicePermission {
    pub readable: bool,
    pub writable: bool,
    pub executable: bool,
    pub admin: bool,
}

impl Default for DevicePermission {
    fn default() -> Self {
        Self {
            readable: true,
            writable: false,
            executable: false,
            admin: false,
        }
    }
}

/// 设备能力
#[derive(Debug, Clone)]
pub struct DeviceCapabilities {
    pub supports_async: bool,
    pub supports_mmap: bool,
    pub supports_dma: bool,
    pub supports_interrupt: bool,
    pub supports_power_management: bool,
    pub max_transfer_size: usize,
    pub buffer_size: usize,
}

impl Default for DeviceCapabilities {
    fn default() -> Self {
        Self {
            supports_async: true,
            supports_mmap: false,
            supports_dma: false,
            supports_interrupt: true,
            supports_power_management: true,
            max_transfer_size: 64 * 1024, // 64KB
            buffer_size: 4 * 1024,        // 4KB
        }
    }
}

/// 设备信息
#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub id: DeviceId,
    pub name: String,
    pub device_type: DeviceType,
    pub state: DeviceState,
    pub vendor: String,
    pub product: String,
    pub serial: String,
    pub version: String,
    pub capabilities: DeviceCapabilities,
    pub permissions: DevicePermission,
    pub mount_point: Option<String>,
    pub driver: String,
    pub bus: String,
    pub address: u32,
    pub irq: Option<u32>,
    pub dma: Option<u32>,
}

/// 设备配置
#[derive(Debug, Clone)]
pub struct DeviceConfig {
    pub name: Option<String>,
    pub permissions: DevicePermission,
    pub buffer_size: usize,
    pub async_mode: bool,
    pub auto_mount: bool,
    pub exclusive: bool,
    pub power_save: bool,
}

impl Default for DeviceConfig {
    fn default() -> Self {
        Self {
            name: None,
            permissions: DevicePermission::default(),
            buffer_size: 4096,
            async_mode: true,
            auto_mount: true,
            exclusive: false,
            power_save: true,
        }
    }
}

impl DeviceConfig {
    pub fn with_name(mut self, name: &str) -> Self {
        self.name = Some(name.to_string());
        self
    }
    
    pub fn with_permissions(mut self, permissions: DevicePermission) -> Self {
        self.permissions = permissions;
        self
    }
    
    pub fn with_async(mut self, enabled: bool) -> Self {
        self.async_mode = enabled;
        self
    }
}

/// 设备句柄
pub struct DeviceHandle {
    id: DeviceId,
    info: DeviceInfo,
    config: DeviceConfig,
    #[allow(dead_code)]
    fd: i32,
}

impl DeviceHandle {
    pub fn id(&self) -> DeviceId {
        self.id
    }
    
    pub fn info(&self) -> &DeviceInfo {
        &self.info
    }
    
    pub fn config(&self) -> &DeviceConfig {
        &self.config
    }
    
    /// 读取数据
    pub async fn read(&self, offset: u64, size: usize) -> Result<Vec<u8>, DeviceError> {
        let mut buffer = vec![0u8; size];
        let result = crate::libc::device_read(
            self.id.as_u64(),
            offset,
            buffer.as_mut_ptr(),
            size
        );
        
        match result {
            Ok(bytes_read) => {
                buffer.truncate(bytes_read);
                Ok(buffer)
            }
            Err(code) => Err(DeviceError::SystemError(code as i32))
        }
    }
    
    /// 写入数据
    pub async fn write(&self, offset: u64, data: &[u8]) -> Result<usize, DeviceError> {
        let result = crate::libc::device_write(
            self.id.as_u64(),
            offset,
            data.as_ptr(),
            data.len()
        );
        
        result.map_err(|code| DeviceError::SystemError(code as i32))
    }
    
    /// 控制设备
    pub fn ioctl(&self, command: u32, arg: u64) -> Result<u64, DeviceError> {
        let result = crate::libc::device_ioctl(self.id.as_u64(), command, arg);
        
        result.map_err(|code| DeviceError::SystemError(code as i32))
    }
    
    /// 刷新缓存
    pub fn flush(&self) -> Result<(), DeviceError> {
        let result = crate::libc::device_flush(self.id.as_u64());
        
        result.map_err(|code| DeviceError::SystemError(code as i32))
    }
    
    /// 关闭设备
    pub fn close(self) -> Result<(), DeviceError> {
        let result = crate::libc::device_close(self.id.as_u64());
        
        result.map_err(|code| DeviceError::SystemError(code as i32))
    }
    
    /// 获取设备状态
    pub fn status(&self) -> Result<DeviceState, DeviceError> {
        let state = crate::libc::device_status(self.id.as_u64());
        
        match state {
            Ok(state_code) => Ok(match state_code {
                0 => DeviceState::Unknown,
                1 => DeviceState::Present,
                2 => DeviceState::Initialized,
                3 => DeviceState::Active,
                4 => DeviceState::Suspended,
                5 => DeviceState::Removed,
                6 => DeviceState::Error,
                _ => DeviceState::Unknown,
            }),
            Err(code) => Err(DeviceError::SystemError(code as i32))
        }
    }
}

/// 设备错误类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceError {
    NotFound,
    PermissionDenied,
    DeviceBusy,
    DeviceNotReady,
    InvalidOperation,
    IoError,
    SystemError(i32),
}

/// 设备管理器 - 单例模式
pub struct DeviceManager;

impl DeviceManager {
    /// 枚举所有设备
    pub fn enumerate() -> Vec<DeviceInfo> {
        let mut count = 0u32;
        let devices_ptr = libc_enumerate_devices(&mut count);
        if devices_ptr.is_null() || count == 0 {
            return Vec::new();
        }
        
        let sys_devices = unsafe { 
            core::slice::from_raw_parts(devices_ptr, count as usize) 
        };
        
        let result = sys_devices.iter().map(|sys_info| DeviceInfo {
            id: DeviceId::new(sys_info.device_id),
            name: format!("device_{}", sys_info.device_id),
            device_type: DeviceType::from(sys_info.device_type),
            state: DeviceState::Unknown,
            vendor: format!("vendor_{:04x}", sys_info.vendor_id),
            product: format!("product_{:04x}", sys_info.product_id),
            serial: format!("serial_{:08x}", sys_info.version),
            version: format!("{}.{}.{}.", 
            (sys_info.version >> 16) & 0xFF,
            (sys_info.version >> 8) & 0xFF,
            sys_info.version & 0xFF),
            capabilities: DeviceCapabilities::default(),
            permissions: DevicePermission::default(),
            mount_point: None,
            driver: "unknown".to_string(),
            bus: "unknown".to_string(),
            address: 0,
            irq: None,
            dma: None,
        }).collect();
        
        libc_free_devices(devices_ptr);
        result
    }
    
    /// 按类型枚举设备
    pub fn enumerate_by_type(device_type: DeviceType) -> Vec<DeviceInfo> {
        Self::enumerate()
            .into_iter()
            .filter(|info| info.device_type == device_type)
            .collect()
    }
    
    /// 按名称查找设备
    pub fn find_by_name(name: &str) -> Option<DeviceInfo> {
        Self::enumerate()
            .into_iter()
            .find(|info| info.name == name)
    }
    
    /// 按路径查找设备
    pub fn find_by_path(path: &str) -> Option<DeviceInfo> {
        let id = libc_device_id_from_path(path);
        match id {
            Ok(device_id) => Self::info(DeviceId::new(device_id)),
            Err(_) => None,
        }
    }
    
    /// 获取设备信息
    pub fn info(id: DeviceId) -> Option<DeviceInfo> {
        let info = libc_get_device_info(id.as_u64());
        
        info.ok().map(|sys_info| DeviceInfo {
            id,
            name: format!("device_{}", sys_info.device_id),
            device_type: DeviceType::from(sys_info.device_type),
            state: DeviceState::Unknown,
            vendor: format!("vendor_{:04x}", sys_info.vendor_id),
            product: format!("product_{:04x}", sys_info.product_id),
            serial: format!("serial_{:08x}", sys_info.version),
            version: format!("{}.{}.{}", 
                (sys_info.version >> 16) & 0xFF,
                (sys_info.version >> 8) & 0xFF,
                sys_info.version & 0xFF),
            capabilities: DeviceCapabilities::default(),
            permissions: DevicePermission::default(),
            mount_point: None,
            driver: "unknown".to_string(),
            bus: "unknown".to_string(),
            address: 0,
            irq: None,
            dma: None,
        })
    }
    
    /// 打开设备
    pub fn open(id: DeviceId, config: DeviceConfig) -> Result<DeviceHandle, DeviceError> {
        let fd = crate::libc::open_device(id.as_u64())
            .map_err(|code| DeviceError::SystemError(code as i32))?;
        let info = Self::info(id).ok_or(DeviceError::NotFound)?;
        Ok(DeviceHandle {
            id,
            info,
            config,
            fd: fd.0 as i32,
        })
    }
    
    /// 按名称打开设备
    pub fn open_by_name(name: &str, config: DeviceConfig) -> Result<DeviceHandle, DeviceError> {
        let info = Self::find_by_name(name).ok_or(DeviceError::NotFound)?;
        Self::open(info.id, config)
    }
    
    /// 按路径打开设备
    pub fn open_by_path(path: &str, config: DeviceConfig) -> Result<DeviceHandle, DeviceError> {
        let info = Self::find_by_path(path).ok_or(DeviceError::NotFound)?;
        Self::open(info.id, config)
    }
    
    /// 注册设备事件监听器
    pub fn register_listener<F>(callback: F) -> Result<DeviceListener, DeviceError>
    where
        F: Fn(DeviceEvent) + Send + Sync + 'static,
    {
        let listener = DeviceListener::new(callback);
        libc_register_device_listener(listener.id() as u64)
            .map_err(|code| DeviceError::SystemError(code as i32))?;
        
        Ok(listener)
    }
    
    /// 注销设备事件监听器
    pub fn unregister_listener(listener: DeviceListener) -> Result<(), DeviceError> {
        libc_unregister_device_listener(listener.id() as u64)
            .map_err(|code| DeviceError::SystemError(code as i32))?;
        Ok(())
    }
    
    /// 热插拔事件处理
    pub fn handle_hotplug(&self, event: DeviceEvent) {
        match event.event_type {
            DeviceEventType::DeviceAdded => {
                // 自动初始化设备
                if let Some(info) = Self::info(event.device_id) {
                    if info.capabilities.supports_power_management {
                        let _ = Self::open(event.device_id, DeviceConfig::default());
                    }
                }
            }
            DeviceEventType::DeviceRemoved => {
                // 通知相关进程设备已移除
                ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+该分支函数体为空，仅包含注释，未实现具体通知逻辑
            }
            _ => {}
        }
    }
}

/// 设备事件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceEventType {
    DeviceAdded,
    DeviceRemoved,
    DeviceStateChanged,
    DeviceError,
}

/// 设备事件
#[derive(Debug, Clone)]
pub struct DeviceEvent {
    pub event_type: DeviceEventType,
    pub device_id: DeviceId,
    pub timestamp: Instant,
    pub data: Option<Vec<u8>>,
}

/// 设备监听器
pub struct DeviceListener {
    id: u32,
    _callback: Box<dyn Fn(DeviceEvent) + Send + Sync>,
}

impl DeviceListener {
    pub fn new<F>(callback: F) -> Self
    where
        F: Fn(DeviceEvent) + Send + Sync + 'static,
    {
        static NEXT_ID: AtomicU32 = AtomicU32::new(1);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        
        Self {
            id,
            _callback: Box::new(callback),
        }
    }
    
    pub fn id(&self) -> u32 {
        self.id
    }
}

/// 块设备接口
pub struct BlockDevice {
    handle: DeviceHandle,
}

impl BlockDevice {
    pub fn new(handle: DeviceHandle) -> Result<Self, DeviceError> {
        if handle.info.device_type != DeviceType::Block {
            return Err(DeviceError::InvalidOperation);
        }
        
        Ok(Self { handle })
    }
    
    pub async fn read_blocks(&self, sector: u64, count: usize) -> Result<Vec<u8>, DeviceError> {
        let offset = sector * 512; // 标准扇区大小
        let size = count * 512;
        self.handle.read(offset, size).await
    }
    
    pub async fn write_blocks(&self, sector: u64, data: &[u8]) -> Result<(), DeviceError> {
        let offset = sector * 512;
        self.handle.write(offset, data).await?;
        Ok(())
    }
    
    pub fn get_capacity(&self) -> Result<u64, DeviceError> {
        let capacity = self.handle.ioctl(0x8001, 0)?; // 获取容量
        Ok(capacity)
    }
}

/// 网络设备接口
pub struct NetworkDevice {
    handle: DeviceHandle,
}

impl NetworkDevice {
    pub fn new(handle: DeviceHandle) -> Result<Self, DeviceError> {
        if handle.info.device_type != DeviceType::Network {
            return Err(DeviceError::InvalidOperation);
        }
        
        Ok(Self { handle })
    }
    
    pub fn get_mac_address(&self) -> Result<[u8; 6], DeviceError> {
        let mac = self.handle.ioctl(0x8002, 0)?;
        let mac_bytes = mac.to_be_bytes();
        let mut result = [0u8; 6];
        result.copy_from_slice(&mac_bytes[2..8]);
        Ok(result)
    }
    
    pub fn get_mtu(&self) -> Result<u32, DeviceError> {
        let mtu = self.handle.ioctl(0x8003, 0)?;
        Ok(mtu as u32)
    }
}

/// 便捷函数
pub fn enumerate_devices() -> Vec<crate::sys::types::DeviceInfo> {
    unsafe {
        let mut count = 0u32;
        let devices_ptr = crate::libc::enumerate_devices(&mut count);
        if devices_ptr.is_null() || count == 0 {
            return Vec::new();
        }
        
        let devices = core::slice::from_raw_parts(devices_ptr, count as usize);
        
        let result = devices.to_vec();
        crate::libc::free_devices(devices_ptr);
        result
    }
}

pub fn find_device(name: &str) -> Option<DeviceInfo> {
    DeviceManager::find_by_name(name)
}

pub fn open_device(name: &str) -> Result<DeviceHandle, DeviceError> {
    let id = DeviceManager::find_by_name(name)
        .ok_or(DeviceError::NotFound)?
        .id;
    let fd = libc_open_device(id.as_u64())
        .map_err(|code| DeviceError::SystemError(code as i32))?;
    let info = DeviceManager::info(id).ok_or(DeviceError::NotFound)?;
    Ok(DeviceHandle {
        id,
        info,
        config: DeviceConfig::default(),
        fd: fd.0 as i32,
    })
}

/// 初始化 - 零延迟启动
pub fn init() {
    // 延迟初始化，首次使用时自动设置
    ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+该函数体仅包含注释，未实现具体初始化逻辑
}