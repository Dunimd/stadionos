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
use alloc::boxed::Box;
use alloc::string::ToString;
use crate::graphics::{color::Color, camera::{Camera2D, Camera3D}, mesh::Mesh, shader::{ShaderProgram, Shader, ShaderType}, lighting::{Light, Material}, canvas::Canvas, image::Image};

/// 渲染命令类型
#[derive(Debug, Clone)]
pub enum RenderCommand {
    Clear {
        color: Color,
        depth: Option<f32>,
        stencil: Option<u32>,
    },
    DrawMesh {
        mesh: usize,
        material: Material,
        transform: [[f32; 4]; 4],
    },
    DrawTexture {
        texture: usize,
        position: [f32; 2],
        size: [f32; 2],
        color: Color,
    },
    DrawText {
        text: String,
        position: [f32; 2],
        font_size: f32,
        color: Color,
    },
    SetViewport {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    SetScissor {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    EnableScissor,
    DisableScissor,
}

/// 渲染状态
#[derive(Debug, Clone)]
pub struct RenderState {
    pub clear_color: Color,
    pub clear_depth: Option<f32>,
    pub clear_stencil: Option<u32>,
    pub viewport: [u32; 4],
    pub scissor: Option<[u32; 4]>,
    pub blend_enabled: bool,
    pub depth_test: bool,
    pub cull_face: bool,
    pub wireframe: bool,
}

impl Default for RenderState {
    fn default() -> Self {
        Self {
            clear_color: Color::rgb(0.2, 0.3, 0.3),
            clear_depth: Some(1.0),
            clear_stencil: None,
            viewport: [0, 0, 800, 600],
            scissor: None,
            blend_enabled: true,
            depth_test: true,
            cull_face: true,
            wireframe: false,
        }
    }
}

/// 渲染统计
#[derive(Debug, Default, Clone)]
pub struct RenderStats {
    pub draw_calls: u32,
    pub triangles: u32,
    pub vertices: u32,
    pub textures_bound: u32,
    pub shaders_used: u32,
    pub frame_time: f32,
}

/// 渲染器接口
pub trait RendererBackend {
    /// 初始化渲染器
    fn init(&mut self, width: u32, height: u32) -> bool;

    /// 开始帧渲染
    fn begin_frame(&mut self);

    /// 结束帧渲染
    fn end_frame(&mut self);

    /// 执行渲染命令
    fn execute_commands(&mut self, commands: &[RenderCommand], state: &RenderState);

    /// 创建网格
    fn create_mesh(&mut self, mesh: &Mesh) -> usize;

    /// 创建纹理
    fn create_texture(&mut self, texture: &Image) -> usize;

    /// 创建着色器程序
    fn create_shader(&mut self, vertex_shader: &str, fragment_shader: &str) -> usize;

    /// 更新网格数据
    fn update_mesh(&mut self, id: usize, mesh: &Mesh) -> bool;

    /// 更新纹理数据
    fn update_texture(&mut self, id: usize, texture: &Image) -> bool;

    /// 获取渲染统计
    fn get_stats(&self) -> RenderStats;

    /// 调整大小
    fn resize(&mut self, width: u32, height: u32);

    /// 清理资源
    fn cleanup(&mut self);
}

/// 软件渲染器
pub struct SoftwareRenderer {
    canvas: Canvas,
    meshes: Vec<Mesh>,
    textures: Vec<Image>,
    shaders: Vec<ShaderProgram>,
    stats: RenderStats,
    state: RenderState,
}

impl SoftwareRenderer {
    pub fn new() -> Self {
        Self {
            canvas: Canvas::new(800, 600),
            meshes: Vec::new(),
            textures: Vec::new(),
            shaders: Vec::new(),
            stats: RenderStats::default(),
            state: RenderState::default(),
        }
    }

    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    pub fn canvas_mut(&mut self) -> &mut Canvas {
        &mut self.canvas
    }
}

impl RendererBackend for SoftwareRenderer {
    fn init(&mut self, width: u32, height: u32) -> bool {
        self.canvas = Canvas::new(width, height);
        true
    }

    fn begin_frame(&mut self) {
        self.stats = RenderStats::default();
    }

    fn end_frame(&mut self) {
        // 在软件渲染器中，帧结束不需要特殊处理
    }

    fn execute_commands(&mut self, commands: &[RenderCommand], state: &RenderState) {
        self.state = state.clone();

        for command in commands {
            match command {
                RenderCommand::Clear { color, depth: _, stencil: _ } => {
                    self.canvas.clear(*color);
                    self.stats.draw_calls += 1;
                }
                RenderCommand::DrawTexture { texture, position: _, size: _, color: _ } => {
                    if *texture < self.textures.len() {
                        // 简化的纹理绘制
                        let _tex = &self.textures[*texture];
                        self.stats.draw_calls += 1;
                        self.stats.triangles += 2; // 一个矩形
                    }
                }
                RenderCommand::DrawText { text: _, position: _, font_size: _, color: _ } => {
                    // 简化的文本绘制
                    self.stats.draw_calls += 1;
                }
                RenderCommand::SetViewport { x: _, y: _, width: _, height: _ } => { 
                    // 设置视口
                }
                RenderCommand::SetScissor { x: _, y: _, width: _, height: _ } => {
                    // 设置裁剪区域
                }
                RenderCommand::EnableScissor => {
                    // 启用裁剪
                }
                RenderCommand::DisableScissor => {
                    // 禁用裁剪
                }
                _ => {
                    // 其他命令暂不处理
                }
            }
        }
    }

    fn create_mesh(&mut self, mesh: &Mesh) -> usize {
        self.meshes.push(mesh.clone());
        self.meshes.len() - 1
    }

    fn create_texture(&mut self, texture: &Image) -> usize {
        self.textures.push(texture.clone());
        self.textures.len() - 1
    }

    fn create_shader(&mut self, vertex_shader: &str, fragment_shader: &str) -> usize {
        let mut shader = ShaderProgram::new();
        
        let mut vert_shader = Shader::from_source(vertex_shader, ShaderType::Vertex);
        let mut frag_shader = Shader::from_source(fragment_shader, ShaderType::Fragment);
        
        vert_shader.compile().unwrap();
        frag_shader.compile().unwrap();
        
        shader.add_shader(vert_shader).unwrap();
        shader.add_shader(frag_shader).unwrap();
        shader.link().unwrap();
        
        self.shaders.push(shader);
        self.shaders.len() - 1
    }

    fn update_mesh(&mut self, id: usize, mesh: &Mesh) -> bool {
        if id < self.meshes.len() {
            self.meshes[id] = mesh.clone();
            true
        } else {
            false
        }
    }

    fn update_texture(&mut self, id: usize, texture: &Image) -> bool {
        if id < self.textures.len() {
            self.textures[id] = texture.clone();
            true
        } else {
            false
        }
    }

    fn get_stats(&self) -> RenderStats {
        self.stats.clone()
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.canvas = Canvas::new(width, height);
        self.state.viewport = [0, 0, width, height];
    }

    fn cleanup(&mut self) {
        self.meshes.clear();
        self.textures.clear();
        self.shaders.clear();
    }
}

/// 渲染器
pub struct Renderer {
    backend: Box<dyn RendererBackend>,
    command_buffer: Vec<RenderCommand>,
    render_state: RenderState,
    camera_2d: Option<Camera2D>,
    camera_3d: Option<Camera3D>,
    lights: Vec<Light>,
}

impl Renderer {
    pub fn new(backend: Box<dyn RendererBackend>) -> Self {
        Self {
            backend,
            command_buffer: Vec::new(),
            render_state: RenderState::default(),
            camera_2d: None,
            camera_3d: None,
            lights: Vec::new(),
        }
    }

    pub fn init(&mut self, width: u32, height: u32) -> bool {
        self.backend.init(width, height)
    }

    pub fn begin_frame(&mut self) {
        self.command_buffer.clear();
        self.backend.begin_frame();
    }

    pub fn end_frame(&mut self) {
        self.backend.execute_commands(&self.command_buffer, &self.render_state);
        self.backend.end_frame();
    }

    pub fn clear(&mut self, color: Color) {
        self.command_buffer.push(RenderCommand::Clear {
            color,
            depth: Some(1.0),
            stencil: None,
        });
    }

    pub fn set_viewport(&mut self, x: u32, y: u32, width: u32, height: u32) {
        self.render_state.viewport = [x, y, width, height];
        self.command_buffer.push(RenderCommand::SetViewport { x, y, width, height });
    }

    pub fn enable_scissor(&mut self, x: u32, y: u32, width: u32, height: u32) {
        self.render_state.scissor = Some([x, y, width, height]);
        self.command_buffer.push(RenderCommand::SetScissor { x, y, width, height });
        self.command_buffer.push(RenderCommand::EnableScissor);
    }

    pub fn disable_scissor(&mut self) {
        self.render_state.scissor = None;
        self.command_buffer.push(RenderCommand::DisableScissor);
    }

    pub fn draw_mesh(&mut self, mesh_id: usize, material: Material, transform: [[f32; 4]; 4]) {
        self.command_buffer.push(RenderCommand::DrawMesh {
            mesh: mesh_id,
            material,
            transform,
        });
    }

    pub fn draw_texture(&mut self, texture_id: usize, position: [f32; 2], size: [f32; 2], color: Color) {
        self.command_buffer.push(RenderCommand::DrawTexture {
            texture: texture_id,
            position,
            size,
            color,
        });
    }

    pub fn draw_text(&mut self, text: &str, position: [f32; 2], font_size: f32, color: Color) {
        self.command_buffer.push(RenderCommand::DrawText {
            text: text.to_string(),
            position,
            font_size,
            color,
        });
    }

    pub fn set_camera_2d(&mut self, camera: Camera2D) {
        self.camera_2d = Some(camera);
    }

    pub fn set_camera_3d(&mut self, camera: Camera3D) {
        self.camera_3d = Some(camera);
    }

    pub fn add_light(&mut self, light: Light) -> usize {
        self.lights.push(light);
        self.lights.len() - 1
    }

    pub fn get_light(&mut self, index: usize) -> Option<&mut Light> {
        self.lights.get_mut(index)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.backend.resize(width, height);
    }

    pub fn get_stats(&self) -> RenderStats {
        self.backend.get_stats()
    }

    pub fn cleanup(&mut self) {
        self.backend.cleanup();
    }
}

// 在文件开头添加缺失的类型定义
/// 图形API枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicsAPI {
    OpenGL,
    Vulkan,
    DirectX,
    Metal,
    Software,
}

/// 渲染器配置
#[derive(Debug, Clone)]
pub struct RendererConfig {
    pub api: GraphicsAPI,
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub vsync: bool,
    pub multisample: u32,
    pub depth_bits: u32,
    pub stencil_bits: u32,
}

impl RendererConfig {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            api: GraphicsAPI::OpenGL,
            width,
            height,
            fullscreen: false,
            vsync: true,
            multisample: 4,
            depth_bits: 24,
            stencil_bits: 8,
        }
    }

    pub fn with_api(mut self, api: GraphicsAPI) -> Self {
        self.api = api;
        self
    }

    pub fn with_fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    pub fn with_vsync(mut self, vsync: bool) -> Self {
        self.vsync = vsync;
        self
    }
}

/// OpenGL渲染器
pub struct OpenGLRenderer {
    #[allow(dead_code)]
    config: RendererConfig,
}

impl OpenGLRenderer {
    pub fn new(config: &RendererConfig) -> Result<Self, &'static str> {
        Ok(Self {
            config: config.clone(),
        })
    }
}

impl RendererBackend for OpenGLRenderer {
    fn init(&mut self, _width: u32, _height: u32) -> bool {
        true
    }

    fn begin_frame(&mut self) {}

    fn end_frame(&mut self) {}

    fn execute_commands(&mut self, _commands: &[RenderCommand], _state: &RenderState) {}

    fn create_mesh(&mut self, _mesh: &Mesh) -> usize {
        0
    }

    fn create_texture(&mut self, _texture: &Image) -> usize {
        0
    }

    fn create_shader(&mut self, _vertex_shader: &str, _fragment_shader: &str) -> usize {
        0
    }

    fn update_mesh(&mut self, _id: usize, _mesh: &Mesh) -> bool {
        true
    }

    fn update_texture(&mut self, _id: usize, _texture: &Image) -> bool {
        true
    }

    fn get_stats(&self) -> RenderStats {
        RenderStats::default()
    }

    fn resize(&mut self, _width: u32, _height: u32) {}

    fn cleanup(&mut self) {}
}

/// Vulkan渲染器
pub struct VulkanRenderer {
    #[allow(dead_code)]
    config: RendererConfig,
}

impl VulkanRenderer {
    pub fn new(config: &RendererConfig) -> Result<Self, &'static str> {
        Ok(Self {
            config: config.clone(),
        })
    }
}

impl RendererBackend for VulkanRenderer {
    fn init(&mut self, _width: u32, _height: u32) -> bool {
        true
    }

    fn begin_frame(&mut self) {}

    fn end_frame(&mut self) {}

    fn execute_commands(&mut self, _commands: &[RenderCommand], _state: &RenderState) {}

    fn create_mesh(&mut self, _mesh: &Mesh) -> usize {
        0
    }

    fn create_texture(&mut self, _texture: &Image) -> usize {
        0
    }

    fn create_shader(&mut self, _vertex_shader: &str, _fragment_shader: &str) -> usize {
        0
    }

    fn update_mesh(&mut self, _id: usize, _mesh: &Mesh) -> bool {
        true
    }

    fn update_texture(&mut self, _id: usize, _texture: &Image) -> bool {
        true
    }

    fn get_stats(&self) -> RenderStats {
        RenderStats::default()
    }

    fn resize(&mut self, _width: u32, _height: u32) {}

    fn cleanup(&mut self) {}
}