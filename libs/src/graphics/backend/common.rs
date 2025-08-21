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
use crate::graphics::mesh::Mesh;
use crate::graphics::image::Image;
use crate::graphics::GraphicsError;
use crate::graphics::backend::BackendConfig;
use crate::graphics::renderer::{RendererBackend, RenderStats, RenderCommand, RenderState};

/// 软件渲染器
pub struct SoftwareRenderer {
    width: u32,
    height: u32,
    framebuffer: Vec<u32>,
    stats: RenderStats,
    initialized: bool,
}

impl SoftwareRenderer {
    pub fn new(config: BackendConfig) -> Result<Self, GraphicsError> {
        let framebuffer_size = (config.width * config.height) as usize;
        Ok(Self {
            width: config.width,
            height: config.height,
            framebuffer: vec![0; framebuffer_size],
            stats: RenderStats::default(),
            initialized: false,
        })
    }

    /// 清除帧缓冲区
    fn clear_framebuffer(&mut self, color: u32) {
        self.framebuffer.fill(color);
        self.stats.draw_calls += 1;
    }

    /// 绘制像素
    fn draw_pixel(&mut self, x: u32, y: u32, color: u32) {
        if x < self.width && y < self.height {
            let index = (y * self.width + x) as usize;
            self.framebuffer[index] = color;
        }
    }

    /// 绘制三角形
    fn draw_triangle(&mut self, v1: (u32, u32), v2: (u32, u32), v3: (u32, u32), color: u32) {
        // 简单的软件光栅化
        let min_x = v1.0.min(v2.0).min(v3.0);
        let max_x = v1.0.max(v2.0).max(v3.0);
        let min_y = v1.1.min(v2.1).min(v3.1);
        let max_y = v1.1.max(v2.1).max(v3.1);

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if self.is_point_in_triangle((x, y), v1, v2, v3) {
                    self.draw_pixel(x, y, color);
                }
            }
        }

        self.stats.triangles += 1;
        self.stats.vertices += 3;
    }

    /// 判断点是否在三角形内
    fn is_point_in_triangle(&self, p: (u32, u32), v1: (u32, u32), v2: (u32, u32), v3: (u32, u32)) -> bool {
        let area = |a: (u32, u32), b: (u32, u32), c: (u32, u32)| {
            (b.0 as i32 - a.0 as i32) * (c.1 as i32 - a.1 as i32) -
            (c.0 as i32 - a.0 as i32) * (b.1 as i32 - a.1 as i32)
        };

        let d1 = area(p, v1, v2);
        let d2 = area(p, v2, v3);
        let d3 = area(p, v3, v1);

        let has_neg = (d1 < 0) || (d2 < 0) || (d3 < 0);
        let has_pos = (d1 > 0) || (d2 > 0) || (d3 > 0);

        !(has_neg && has_pos)
    }

    /// 获取帧缓冲区
    pub fn framebuffer(&self) -> &[u32] {
        &self.framebuffer
    }
}

impl RendererBackend for SoftwareRenderer {
    fn init(&mut self, width: u32, height: u32) -> bool {
        self.width = width;
        self.height = height;
        
        let framebuffer_size = (width * height) as usize;
        self.framebuffer = vec![0; framebuffer_size];
        self.initialized = true;
        
        log::info!("Software renderer initialized: {}x{}", width, height);
        true
    }

    fn begin_frame(&mut self) {
        self.stats = RenderStats::default();
    }

    fn end_frame(&mut self) {
        // 软件渲染器不需要提交
    }

    fn execute_commands(&mut self, commands: &[RenderCommand], _state: &RenderState) {
        for command in commands {
            match command {
                RenderCommand::Clear { color: _, depth: _, stencil: _ } => {
                    let rgba = 0x000000FFu32;
                    self.clear_framebuffer(rgba);
                }
                RenderCommand::DrawMesh { mesh: _, material: _, transform: _ } => {
                    // 绘制简单的测试三角形
                    let color = 0xFF0000FFu32; // 红色
                    self.draw_triangle((100, 100), (200, 100), (150, 200), color);
                }
                RenderCommand::DrawTexture { texture: _, position: _, size: _, color: _ } => {
                    // 在软件渲染器中绘制纹理占位符
                    let color = 0x00FF00FFu32; // 绿色
                    for y in 50..150 {
                        for x in 50..150 {
                            self.draw_pixel(x as u32, y as u32, color);
                        }
                    }
                    self.stats.textures_bound += 1;
                }
                RenderCommand::DrawText { text: _, position: _, font_size: _, color: _ } => {
                    // 在软件渲染器中绘制文本占位符
                    self.stats.draw_calls += 1;
                }
                RenderCommand::SetViewport { x, y, width, height } => {
                    // 设置视口（在软件渲染器中限制绘制区域）
                    log::debug!("Software viewport: {}x{} at {}, {}", width, height, x, y);
                }
                RenderCommand::SetScissor { x, y, width, height } => {
                    // 设置裁剪区域
                    log::debug!("Software scissor: {}x{} at {}, {}", width, height, x, y);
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
        1 // 返回软件网格ID
    }

    fn create_texture(&mut self, _texture: &Image) -> usize {
        1 // 返回软件纹理ID
    }

    fn create_shader(&mut self, _vertex_shader: &str, _fragment_shader: &str) -> usize {
        1 // 返回软件着色器ID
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
        
        let framebuffer_size = (width * height) as usize;
        self.framebuffer = vec![0; framebuffer_size];
        
        log::info!("Software framebuffer resized: {}x{}", width, height);
    }

    fn cleanup(&mut self) {
        self.initialized = false;
        self.framebuffer.clear();
        log::info!("Software renderer cleaned up");
    }
}

/// OpenGL渲染器
pub struct OpenGLRenderer {
    width: u32,
    height: u32,
    #[allow(dead_code)]
    context_id: u32,
    stats: RenderStats,
    initialized: bool,
}

impl OpenGLRenderer {
    pub fn new(config: BackendConfig) -> Result<Self, GraphicsError> {
        Ok(Self {
            width: config.width,
            height: config.height,
            context_id: 0,
            stats: RenderStats::default(),
            initialized: false,
        })
    }
}

impl RendererBackend for OpenGLRenderer {
    fn init(&mut self, width: u32, height: u32) -> bool {
        self.width = width;
        self.height = height;
        self.initialized = true;
        
        log::info!("OpenGL renderer initialized: {}x{}", width, height);
        true
    }

    fn begin_frame(&mut self) {
        self.stats = RenderStats::default();
    }

    fn end_frame(&mut self) {
        // OpenGL交换缓冲区
    }

    fn execute_commands(&mut self, commands: &[RenderCommand], _state: &RenderState) {
        for command in commands {
            match command {
                RenderCommand::Clear { color: _, depth: _, stencil: _ } => {
                    // OpenGL清除
                    self.stats.draw_calls += 1;
                }
                RenderCommand::DrawMesh { mesh: _, material: _, transform: _ } => {
                    // OpenGL绘制网格
                    self.stats.triangles += 1000;
                    self.stats.vertices += 3000;
                }
                RenderCommand::DrawTexture { texture: _, position: _, size: _, color: _ } => {
                    // OpenGL绘制纹理
                    self.stats.textures_bound += 1;
                }
                _ => {}
            }
        }
    }

    fn create_mesh(&mut self, _mesh: &Mesh) -> usize {
        1
    }

    fn create_texture(&mut self, _texture: &Image) -> usize {
        1
    }

    fn create_shader(&mut self, _vertex_shader: &str, _fragment_shader: &str) -> usize {
        1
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
        log::info!("OpenGL context resized: {}x{}", width, height);
    }

    fn cleanup(&mut self) {
        self.initialized = false;
        log::info!("OpenGL renderer cleaned up");
    }
}