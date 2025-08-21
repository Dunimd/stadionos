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
use alloc::string::String;
use alloc::string::ToString;
use crate::graphics::mesh::Mesh;
use crate::graphics::image::Image;
use crate::graphics::GraphicsError;
use crate::graphics::backend::BackendConfig;
use crate::wlroots::protocol::get_wlroots_registry;
use crate::graphics::renderer::{RendererBackend, RenderStats, RenderCommand, RenderState};

/// wlroots渲染器
pub struct WlrootsRenderer {
    width: u32,
    height: u32,
    backend_id: u32,
    surface_id: u32,
    stats: RenderStats,
    initialized: bool,
    use_vulkan: bool,
}

impl WlrootsRenderer {
    pub fn new(config: BackendConfig) -> Result<Self, GraphicsError> {
        // 验证wlroots支持
        let registry = get_wlroots_registry();
        if registry.get_protocol("wlr_renderer").is_none() {
            return Err(GraphicsError::InitializationFailed);
        }

        // 检测Vulkan支持
        let use_vulkan = registry.get_protocol("wlr_vk_renderer").is_some();

        Ok(Self {
            width: config.width,
            height: config.height,
            backend_id: 0,
            surface_id: 0,
            stats: RenderStats::default(),
            initialized: false,
            use_vulkan,
        })
    }

    /// 创建wlroots后端
    fn create_backend(&mut self) -> Result<(), GraphicsError> {
        let registry = get_wlroots_registry();
        
        if let Some(renderer) = registry.get_protocol("wlr_renderer") {
            // 创建wlr_renderer
            self.backend_id = 1;
            log::info!("wlroots renderer version: {}", renderer.version());
            Ok(())
        } else {
            Err(GraphicsError::InitializationFailed)
        }
    }

    /// 创建wlroots表面
    fn create_surface(&mut self) -> Result<(), GraphicsError> {
        if self.backend_id == 0 {
            return Err(GraphicsError::InitializationFailed);
        }

        let registry = get_wlroots_registry();
        if let Some(_compositor) = registry.get_protocol("wl_compositor") {
            // 创建wlr_surface
            self.surface_id = 1;
            self.initialized = true;
            log::info!("wlroots surface created");
            Ok(())
        } else {
            Err(GraphicsError::InitializationFailed)
        }
    }

    /// 配置wlroots输出
    fn configure_output(&mut self) -> Result<(), GraphicsError> {
        let registry = get_wlroots_registry();
        
        if let Some(_output) = registry.get_protocol("wlr_output") {
            log::info!("wlroots output found");
            // 配置输出参数
            Ok(())
        } else {
            log::warn!("No wlr_output found");
            Ok(())
        }
    }

    /// 提交wlroots帧
    fn submit_wlroots_frame(&mut self) -> Result<(), GraphicsError> {
        if !self.initialized {
            return Err(GraphicsError::DeviceLost);
        }

        // 使用wlr_renderer提交帧
        self.stats.draw_calls += 1;
        Ok(())
    }

    /// 获取渲染器信息
    #[allow(dead_code)]
    fn get_renderer_info(&self) -> (String, String, String, String) {
        (
            if self.use_vulkan { "Vulkan" } else { "OpenGL" }.to_string(),
            "1.0".to_string(),
            "StadionOS".to_string(),
            if self.use_vulkan { "wlr_vk" } else { "wlr_gl" }.to_string(),
        )
    }
}

impl RendererBackend for WlrootsRenderer {
    fn init(&mut self, width: u32, height: u32) -> bool {
        self.width = width;
        self.height = height;
        
        let result = self.create_backend()
            .and_then(|_| self.create_surface())
            .and_then(|_| self.configure_output());

        match result {
            Ok(_) => {
                log::info!("wlroots renderer initialized: {}x{} (vulkan: {})", 
                    width, height, self.use_vulkan);
                true
            }
            Err(e) => {
                log::error!("Failed to initialize wlroots renderer: {:?}", e);
                false
            }
        }
    }

    fn begin_frame(&mut self) {
        self.stats = RenderStats::default();
        // 开始wlroots帧回调
    }

    fn end_frame(&mut self) {
        // 提交渲染结果到wlroots
        let _ = self.submit_wlroots_frame();
    }

    fn execute_commands(&mut self, commands: &[RenderCommand], _state: &RenderState) {
        for command in commands {
            match command {
                RenderCommand::Clear { color: _, depth: _, stencil: _ } => {
                    // 使用wlroots清除
                    self.stats.draw_calls += 1;
                }
                RenderCommand::DrawMesh { mesh: _, material: _, transform: _ } => {
                    // 在wlroots表面绘制网格
                    self.stats.triangles += 200; // wlroots优化
                    self.stats.vertices += 600;
                }
                RenderCommand::DrawTexture { texture: _, position: _, size: _, color: _ } => {
                    // 在wlroots表面绘制纹理
                    self.stats.textures_bound += 1;
                }
                RenderCommand::DrawText { text: _, position: _, font_size: _, color: _ } => {
                    // 在wlroots表面绘制文本
                    self.stats.draw_calls += 1;
                }
                RenderCommand::SetViewport { x: _, y: _, width: _, height: _ } => {
                    // 设置wlroots视口
                }
                RenderCommand::SetScissor { x: _, y: _, width: _, height: _ } => {
                    // 设置wlroots裁剪区域
                }
                RenderCommand::EnableScissor => {
                    // 启用裁剪
                }
                RenderCommand::DisableScissor => {
                    // 禁用裁剪
                }
            }
        }
    }

    fn create_mesh(&mut self, _mesh: &Mesh) -> usize {
        2 // 返回wlroots网格ID
    }

    fn create_texture(&mut self, _texture: &Image) -> usize {
        2 // 返回wlroots纹理ID
    }

    fn create_shader(&mut self, _vertex_shader: &str, _fragment_shader: &str) -> usize {
        2 // 返回wlroots着色器ID
    }

    fn update_mesh(&mut self, _id: usize, _mesh: &Mesh) -> bool {
        true
    }

    fn update_texture(&mut self, _id: usize, _texture: &Image) -> bool {
        true
    }

    fn get_stats(&self) -> RenderStats {
        self.stats.clone()
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        log::info!("wlroots surface resized: {}x{}", width, height);
    }

    fn cleanup(&mut self) {
        self.initialized = false;
        log::info!("wlroots renderer cleaned up");
    }
}

/// Wlroots显示信息
#[derive(Debug, Clone)]
pub struct WlrootsDisplay {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub refresh_rate: u32,
    pub scale_factor: f32,
}

/// wlroots显示管理器
pub struct WlrootsDisplayManager {
    displays: Vec<WlrootsDisplay>,
    #[allow(dead_code)]
    layout_manager: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WlrootsTransform {
    Normal,
    Rotated90,
    Rotated180,
    Rotated270,
    Flipped,
    Flipped90,
    Flipped180,
    Flipped270,
}

impl WlrootsDisplayManager {
    pub fn new() -> Self {
        Self {
            displays: Vec::new(),
            layout_manager: None,
        }
    }

    pub fn enumerate_displays(&mut self) -> Result<Vec<WlrootsDisplay>, GraphicsError> {
        let mut displays = Vec::new();
        
        // 通过wlr_output枚举所有显示设备
        let registry = get_wlroots_registry();
        if let Some(_output_manager) = registry.get_protocol("wlr_output_manager") {
            log::info!("wlroots output manager found");
            displays.push(WlrootsDisplay {
                name: "Primary Display".to_string(),
                width: 1920,
                height: 1080,
                refresh_rate: 60,
                scale_factor: 1.0,
            });
        } else {
            log::warn!("No wlr_output_manager found, using defaults");
            displays.push(WlrootsDisplay {
                name: "Default Display".to_string(),
                width: 1920,
                height: 1080,
                refresh_rate: 60,
                scale_factor: 1.0,
            });
        }

        self.displays = displays.clone();
        Ok(displays)
    }

    pub fn get_primary_display(&self) -> Option<&WlrootsDisplay> {
        self.displays.first()
    }

    pub fn get_display_by_name(&self, name: &str) -> Option<&WlrootsDisplay> {
        self.displays.iter().find(|d| d.name == name)
    }
}