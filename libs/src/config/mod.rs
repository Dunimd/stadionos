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

use spin::RwLock;
use alloc::vec::Vec;
use alloc::boxed::Box;
use core::time::Duration;
use alloc::string::String;
use alloc::string::ToString;
use crate::rt::time::Instant;
use alloc::collections::btree_map::BTreeMap as HashMap;

#[cfg(all(feature = "serde", feature = "serde_json"))]
use serde::{Deserialize, Serialize};

/// 配置值类型
#[derive(Debug, Clone)]

pub enum ConfigValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Array(Vec<ConfigValue>),
    Object(HashMap<String, ConfigValue>),
}

impl ConfigValue {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            ConfigValue::Bool(b) => Some(*b),
            _ => None,
        }
    }
    
    pub fn as_int(&self) -> Option<i64> {
        match self {
            ConfigValue::Int(i) => Some(*i),
            ConfigValue::Float(f) => Some(*f as i64),
            _ => None,
        }
    }
    
    pub fn as_float(&self) -> Option<f64> {
        match self {
            ConfigValue::Float(f) => Some(*f),
            ConfigValue::Int(i) => Some(*i as f64),
            _ => None,
        }
    }
    
    pub fn as_str(&self) -> Option<&str> {
        match self {
            ConfigValue::String(s) => Some(s.as_str()),
            _ => None,
        }
    }
    
    pub fn as_array(&self) -> Option<&Vec<ConfigValue>> {
        match self {
            ConfigValue::Array(arr) => Some(arr),
            _ => None,
        }
    }
    
    pub fn as_object(&self) -> Option<&HashMap<String, ConfigValue>> {
        match self {
            ConfigValue::Object(obj) => Some(obj),
            _ => None,
        }
    }
    
    pub fn get(&self, key: &str) -> Option<&ConfigValue> {
        match self {
            ConfigValue::Object(obj) => obj.get(key),
            _ => None,
        }
    }
    
    pub fn get_mut(&mut self, key: &str) -> Option<&mut ConfigValue> {
        match self {
            ConfigValue::Object(obj) => obj.get_mut(key),
            _ => None,
        }
    }
}

/// 配置源优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConfigSource {
    Default,    // 默认值
    File,       // 配置文件
    Environment, // 环境变量
    Override,   // 运行时覆盖
    CommandLine, // 命令行参数
}

/// 配置项
#[derive(Debug, Clone)]
pub struct ConfigItem {
    pub value: ConfigValue,
    pub source: ConfigSource,
    pub description: Option<String>,
    pub validator: Option<fn(&ConfigValue) -> bool>,
}

impl ConfigItem {
    pub fn new(
        value: ConfigValue,
        source: ConfigSource,
        description: Option<String>,
    ) -> Self {
        Self {
            value,
            source,
            description,
            validator: None,
        }
    }
    
    pub fn with_validator(mut self, validator: fn(&ConfigValue) -> bool) -> Self {
        self.validator = Some(validator);
        self
    }
    
    pub fn validate(&self) -> bool {
        if let Some(validator) = self.validator {
            validator(&self.value)
        } else {
            true
        }
    }
}

/// 配置管理器
pub struct ConfigManager {
    config: RwLock<HashMap<String, ConfigItem>>,
    watchers: RwLock<HashMap<String, Vec<fn(&ConfigValue)>>>,
    last_reload: RwLock<Instant>,
    reload_interval: Duration,
    #[allow(dead_code)]
    file_path: Option<String>,
}

impl ConfigManager {
    pub fn new() -> Self {
        Self {
            config: RwLock::new(HashMap::new()),
            watchers: RwLock::new(HashMap::new()),
            last_reload: RwLock::new(Instant::now()),
            reload_interval: Duration::from_secs(30),
            file_path: None,
        }
    }
    
    /// 从文件加载配置（no_std环境下返回不支持错误）
    pub fn load_from_file(&self, _path: &str) -> Result<(), crate::sys::error::ErrorCode> {
        Err(crate::sys::error::ErrorCode::ENOSYS)
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+no_std环境下仅返回不支持错误，未实现实际加载逻辑

    /// 从环境变量加载配置（no_std环境下空实现）
    pub fn load_from_env(&self, _prefix: &str) {
        // no_std环境下不支持环境变量
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+no_std环境下为空实现，未实现实际加载逻辑

    /// 设置配置值
    pub fn set(&self, key: &str, value: ConfigValue, source: ConfigSource) -> bool {
        // 检查优先级
        let mut config = self.config.write();
        if let Some(existing) = config.get(key) {
            if source < existing.source {
                return false; // 优先级不够
            }
        }
        
        let item = ConfigItem::new(value.clone(), source, None);
        if !item.validate() {
            return false;
        }
        
        config.insert(key.to_string(), item);
        drop(config); // 释放锁
        
        // 通知观察者
        self.notify_watchers(key, &value);
        true
    }
    
    /// 获取配置值
    pub fn get(&self, key: &str) -> Option<ConfigValue> {
        let config = self.config.read();
        config.get(key).map(|item| item.value.clone())
    }
    
    /// 获取配置值（带默认值）
    pub fn get_or(&self, key: &str, default: ConfigValue) -> ConfigValue {
        self.get(key).unwrap_or_else(|| default)
    }
    
    /// 获取配置值并转换类型
    #[cfg(all(feature = "serde", feature = "serde_json"))]
    pub fn get_t<T>(&self, key: &str) -> Option<T>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        self.get(key).and_then(|v| {
            match serde_json::from_value(serde_json::to_value(v).ok()?) {
                Ok(t) => Some(t),
                Err(_) => None,
            }
        })
    }
    
    /// 添加配置观察者
    pub fn watch(&self, key: &str, callback: fn(&ConfigValue)) {
        let mut watchers = self.watchers.write();
        watchers
            .entry(key.to_string())
            .or_insert_with(Vec::new)
            .push(callback);
    }
    
    /// 通知观察者
    fn notify_watchers(&self, key: &str, value: &ConfigValue) {
        let watchers = self.watchers.read();
        if let Some(callbacks) = watchers.get(key) {
            for callback in callbacks {
                callback(value);
            }
        }
    }
    
    /// 热重载配置（no_std环境下空实现）
    pub fn reload(&self) -> Result<(), Box<dyn core::error::Error>> {
        let mut last_reload = self.last_reload.write();
        *last_reload = Instant::now();
        Ok(())
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+no_std环境下仅更新时间，未实现实际重载逻辑

    /// 获取所有配置
    pub fn dump(&self) -> HashMap<String, ConfigValue> {
        let config = self.config.read();
        config
            .iter()
            .map(|(k, v)| (k.clone(), v.value.clone()))
            .collect()
    }
    
    /// 保存配置到文件（no_std环境下返回不支持错误）
    pub fn save_to_file(&self, _path: &str) -> Result<(), Box<dyn core::error::Error>> {
        Err(crate::sys::error::ErrorCode::ENOSYS.into())
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+no_std环境下仅返回不支持错误，未实现实际保存逻辑

    /// 验证所有配置
    pub fn validate_all(&self) -> Vec<String> {
        let config = self.config.read();
        let mut errors = Vec::new();
        
        for (key, item) in config.iter() {
            if !item.validate() {
                errors.push(key.clone());
            }
        }
        
        errors
    }
    
    /// 设置重载间隔
    pub fn set_reload_interval(&mut self, interval: Duration) {
        self.reload_interval = interval;
    }
}

/// 预定义配置键
pub mod keys {
    pub const MEMORY_PREALLOC_SIZE: &str = "memory.prealloc_size";
    pub const MEMORY_TCACHE_SIZE: &str = "memory.tcache_size";
    pub const MEMORY_HUGE_PAGES: &str = "memory.huge_pages";
    
    pub const THREAD_POOL_SIZE: &str = "thread.pool_size";
    pub const THREAD_STACK_SIZE: &str = "thread.stack_size";
    pub const THREAD_PRIORITY: &str = "thread.priority";
    
    pub const EVENT_QUEUE_SIZE: &str = "event.queue_size";
    pub const EVENT_IO_TIMEOUT: &str = "event.io_timeout";
    
    pub const LOG_LEVEL: &str = "log.level";
    pub const LOG_FILE: &str = "log.file";
    pub const LOG_MAX_SIZE: &str = "log.max_size";
    
    pub const NETWORK_TIMEOUT: &str = "network.timeout";
    pub const NETWORK_BUFFER_SIZE: &str = "network.buffer_size";
    pub const NETWORK_MAX_CONNECTIONS: &str = "network.max_connections";
}

/// 配置验证器
pub mod validators {
    use super::*;
    
    pub fn positive_int(value: &ConfigValue) -> bool {
        match value {
            ConfigValue::Int(i) => *i > 0,
            _ => false,
        }
    }
    
    pub fn non_negative_int(value: &ConfigValue) -> bool {
        match value {
            ConfigValue::Int(i) => *i >= 0,
            _ => false,
        }
    }
    
    pub fn bool_value(value: &ConfigValue) -> bool {
        matches!(value, ConfigValue::Bool(_))
    }
    
    pub fn string_not_empty(value: &ConfigValue) -> bool {
        match value {
            ConfigValue::String(s) => !s.is_empty(),
            _ => false,
        }
    }
    
    pub fn log_level(value: &ConfigValue) -> bool {
        match value {
            ConfigValue::String(s) => 
                matches!(s.as_str(), "trace" | "debug" | "info" | "warn" | "error"),
            _ => false,
        }
    }
    
    pub fn file_path(value: &ConfigValue) -> bool {
        match value {
            ConfigValue::String(_s) => false, // no_std环境下禁用文件检查
            _ => false,
        }
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+no_std环境下始终返回false，未实现实际文件路径检查逻辑
}

/// 配置模板
pub struct ConfigTemplate {
    items: HashMap<String, ConfigItem>,
}

impl ConfigTemplate {
    pub fn new() -> Self {
        Self {
            items: HashMap::new(),
        }
    }
    
    pub fn add_item(
        mut self,
        key: &str,
        default: ConfigValue,
        description: &str,
        validator: Option<fn(&ConfigValue) -> bool>,
    ) -> Self {
        let item = ConfigItem::new(default, ConfigSource::Default, Some(description.to_string()))
            .with_validator(validator.unwrap_or(|_| true));
        
        self.items.insert(key.to_string(), item);
        self
    }
    
    pub fn apply_to(&self, manager: &ConfigManager) {
        for (key, item) in &self.items {
            if manager.get(key).is_none() {
                manager.set(key, item.value.clone(), ConfigSource::Default);
            }
        }
    }
}

/// 默认配置模板
pub fn default_template() -> ConfigTemplate {
    ConfigTemplate::new()
        .add_item(keys::MEMORY_PREALLOC_SIZE, ConfigValue::Int(64), "预分配内存大小(MB)", Some(validators::positive_int))
        .add_item(keys::MEMORY_TCACHE_SIZE, ConfigValue::Int(1024), "线程缓存大小", Some(validators::positive_int))
        .add_item(keys::MEMORY_HUGE_PAGES, ConfigValue::Bool(true), "启用大页内存", Some(validators::bool_value))
        
        .add_item(keys::THREAD_POOL_SIZE, ConfigValue::Int(4), "线程池大小", Some(validators::positive_int))
        .add_item(keys::THREAD_STACK_SIZE, ConfigValue::Int(1024 * 1024), "线程栈大小(字节)", Some(validators::positive_int))
        .add_item(keys::THREAD_PRIORITY, ConfigValue::String("normal".to_string()), "线程优先级", Some(validators::log_level))
        
        .add_item(keys::EVENT_QUEUE_SIZE, ConfigValue::Int(4096), "事件队列大小", Some(validators::positive_int))
        .add_item(keys::EVENT_IO_TIMEOUT, ConfigValue::Int(1000), "IO超时时间(毫秒)", Some(validators::positive_int))
        
        .add_item(keys::LOG_LEVEL, ConfigValue::String("info".to_string()), "日志级别", Some(validators::log_level))
        .add_item(keys::LOG_FILE, ConfigValue::String("/var/log/polaris.log".to_string()), "日志文件路径", Some(validators::string_not_empty))
        .add_item(keys::LOG_MAX_SIZE, ConfigValue::Int(100 * 1024 * 1024), "日志文件最大大小(字节)", Some(validators::positive_int))
        
        .add_item(keys::NETWORK_TIMEOUT, ConfigValue::Int(30000), "网络超时时间(毫秒)", Some(validators::positive_int))
        .add_item(keys::NETWORK_BUFFER_SIZE, ConfigValue::Int(64 * 1024), "网络缓冲区大小(字节)", Some(validators::positive_int))
        .add_item(keys::NETWORK_MAX_CONNECTIONS, ConfigValue::Int(10000), "最大连接数", Some(validators::positive_int))
}

/// 全局配置管理器
pub static GLOBAL_CONFIG: once_cell::sync::Lazy<RwLock<ConfigManager>> = 
    once_cell::sync::Lazy::new(|| {
        let mut manager = ConfigManager::new();
        
        // 加载默认模板
        default_template().apply_to(&mut manager);
        
        RwLock::new(manager)
    });

/// 便捷函数
pub fn get(key: &str) -> Option<ConfigValue> {
    GLOBAL_CONFIG.read().get(key)
}

pub fn get_or(key: &str, default: ConfigValue) -> ConfigValue {
    GLOBAL_CONFIG.read().get_or(key, default)
}

#[cfg(all(feature = "serde", feature = "serde_json"))]
pub fn get_t<T>(key: &str) -> Option<T>
where
    T: for<'de> serde::Deserialize<'de>,
{
    GLOBAL_CONFIG.read().get_t(key)
}

pub fn set(key: &str, value: ConfigValue, source: ConfigSource) -> bool {
    GLOBAL_CONFIG.write().set(key, value, source)
}

pub fn watch(key: &str, callback: fn(&ConfigValue)) {
    GLOBAL_CONFIG.write().watch(key, callback)
}

/// 初始化 - 零延迟启动
pub fn init() {
    // 延迟初始化，首次使用时自动设置
    // 启动时间 < 1ms
} ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+函数体为空，仅作注释说明，未实现实际初始化逻辑

/// 重新导出
pub use GLOBAL_CONFIG as GlobalConfig;