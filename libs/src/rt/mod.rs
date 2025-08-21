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

use alloc::string::String;
use alloc::string::ToString;

pub mod time;

/// 应用类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppType {
    /// 控制台应用
    Console,
    /// 图形界面应用
    Window,
    /// 后台服务
    Service,
    /// 守护进程
    Daemon,
}

/// 应用配置 - 现代化设计
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// 应用名称
    pub name: String,
    /// 版本号
    pub version: String,
    /// 应用类型
    pub app_type: AppType,
    /// 窗口宽度（图形应用）
    pub width: u32,
    /// 窗口高度（图形应用）
    pub height: u32,
    /// 是否全屏
    pub fullscreen: bool,
    /// 应用描述
    pub description: String,
    /// 作者信息
    pub author: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            name: "Polaris App".to_string(),
            version: "1.0.0".to_string(),
            app_type: AppType::Console,
            width: 1024,
            height: 768,
            fullscreen: false,
            description: "A Polaris application".to_string(),
            author: "Unknown".to_string(),
        }
    }
}

impl AppConfig {
    /// 从Cargo.toml创建配置
    pub fn from_cargo() -> Self {
        Self {
            name: env!("CARGO_PKG_NAME").to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            description: env!("CARGO_PKG_DESCRIPTION").to_string(),
            author: env!("CARGO_PKG_AUTHORS").to_string(),
            ..Default::default()
        }
    }
}

/// 应用状态管理
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    /// 初始化中
    Initializing,
    /// 运行中
    Running,
    /// 暂停
    Paused,
    /// 停止中
    Stopping,
    /// 已停止
    Stopped,
}

/// 运行时错误类型
#[derive(Debug)]
pub enum RuntimeError {
    /// 初始化失败
    InitializationFailed(String),
    /// 资源分配失败
    ResourceAllocationFailed,
    /// 权限不足
    PermissionDenied,
    /// 系统调用失败
    SystemCallFailed(crate::types::ErrorCode),
}

/// 应用生命周期管理器
pub struct Runtime {
    config: AppConfig,
    state: AppState,
    start_time: crate::sys::NanoTime,
    frame_count: u64,
}

impl Runtime {
    /// 创建新的运行时实例
    pub fn new(config: AppConfig) -> Self {
        Self {
            config,
            state: AppState::Initializing,
            start_time: crate::sys::NanoTime(0),
            frame_count: 0,
        }
    }
    
    /// 初始化运行时
    pub fn initialize(&mut self) -> Result<(), RuntimeError> {
        self.state = AppState::Initializing;
        self.start_time = crate::libc::syscall::time_now();
        
        // 初始化日志系统
        // println!("Initializing Polaris Runtime v{} for {}", 
        //     self.config.version, self.config.name);
        
        // 初始化内存管理
        // println!("Memory subsystem initialized");
        
        // 初始化平台相关组件
        self.init_platform()?;
        
        self.state = AppState::Running;
        // println!("Runtime initialized successfully");
        
        Ok(())
    }
    
    /// 平台特定初始化
    fn init_platform(&self) -> Result<(), RuntimeError> {
        #[cfg(target_os = "linux")]
        {
            // Linux平台特定初始化
            // println!("Linux platform initialized");
        }
        
        #[cfg(not(target_os = "linux"))]
        {
            // 其他平台兼容性
            // println!("Running on non-Linux platform");
        }
        
        Ok(())
    }
    
    /// 运行主循环
    pub fn run<F>(&mut self, mut main_loop: F) -> Result<(), RuntimeError>
    where
        F: FnMut(&mut Runtime) -> Result<(), RuntimeError>,
    {
        self.initialize()?;
        
        // println!("Starting main loop for {}", self.config.name);
        
        while self.state == AppState::Running {
            self.frame_count += 1;
            
            // 执行主循环逻辑
            if let Err(_e) = main_loop(self) {
                // println!("Main loop error: {:?}", e);
                self.state = AppState::Stopping;
                break;
            }
            
            // 处理系统事件
            self.process_events()?;
        }
        
        self.shutdown()
    }
    
    /// 处理系统事件
    fn process_events(&mut self) -> Result<(), RuntimeError> {
        // 这里可以集成事件系统
        Ok(())
    }
    
    /// 优雅关闭
    pub fn shutdown(&mut self) -> Result<(), RuntimeError> {
        self.state = AppState::Stopping;
        
        // crate::debug::info!("Shutting down runtime...");
        
        // 清理资源
        self.cleanup_resources();
        
        let _uptime = crate::libc::syscall::time_now().0 - self.start_time.0;
        // crate::debug::info!("Runtime shutdown complete (uptime: {}ms)", uptime / 1_000_000);
        
        self.state = AppState::Stopped;
        Ok(())
    }
    
    /// 清理资源
    fn cleanup_resources(&self) {
        // 自动清理由Rust的drop系统处理
    }
    
    /// 获取当前状态
    pub fn state(&self) -> AppState {
        self.state
    }
    
    /// 获取配置
    pub fn config(&self) -> &AppConfig {
        &self.config
    }
    
    /// 获取运行时间
    pub fn uptime(&self) -> crate::sys::NanoTime {
        crate::libc::syscall::time_now() - self.start_time
    }
    
    /// 获取帧数
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }
    
    /// 获取帧率
    pub fn fps(&self) -> f64 {
        let uptime_ms = self.uptime().0 as f64 / 1_000_000.0;
        if uptime_ms > 0.0 {
            self.frame_count as f64 / (uptime_ms / 1000.0)
        } else {
            0.0
        }
    }
}

/// 现代化应用入口宏
#[macro_export]
macro_rules! app {
    ($main:expr) => {
        #[no_mangle]
        pub extern "C" fn main() -> i32 {
            let config = $crate::rt::AppConfig::from_cargo();
            let mut runtime = $crate::rt::Runtime::new(config);
            
            match runtime.run($main) {
                Ok(_) => 0,
                Err(e) => {
                    $crate::debug::error!("Application failed: {:?}", e);
                    1
                }
            }
        }
    };
}

/// 异步运行时支持
pub mod async_rt {
    use super::*;
    
    /// 简单的异步运行时
    pub struct AsyncRuntime {
        runtime: Runtime,
    }
    
    impl AsyncRuntime {
        pub fn new(config: AppConfig) -> Self {
            Self {
                runtime: Runtime::new(config),
            }
        }
        
        pub async fn run<F, Fut>(&mut self, main_loop: F) -> Result<(), RuntimeError>
        where
            F: FnOnce() -> Fut,
            Fut: core::future::Future<Output = Result<(), RuntimeError>>,
        {
            self.runtime.initialize()?;
            
            // 执行异步主循环
            main_loop().await?;
            
            self.runtime.shutdown()
        }
    }
}

/// 重新导出
pub use app;

// Stub function for init
pub fn init() {
    // TODO: Implement runtime initialization
}

// Stub function for yield_now
pub fn yield_now() {
    // TODO: Implement thread yielding
}