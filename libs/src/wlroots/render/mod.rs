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

use crate::alloc::vec;
use crate::alloc::format;
use crate::alloc::vec::Vec;
use crate::alloc::string::{String, ToString};
use crate::alloc::boxed::Box;
use crate::wlroots::{Buffer, Output, Surface, Rectangle, Transform};


/// Pixel formats supported by the renderer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    /// 32-bit RGBA format (8 bits per channel)
    Rgba8888,
    /// 32-bit BGRA format (8 bits per channel)
    Bgra8888,
    /// 24-bit RGB format (8 bits per channel, no alpha)
    Rgb888,
    /// 16-bit RGB format (5-6-5 bits)
    Rgb565,
    /// 8-bit alpha-only format
    A8,
    /// 8-bit luminance-only format
    L8,
    /// Invalid format
    Invalid,
}

impl PixelFormat {
    /// Get the fourcc code for the format
    pub fn to_fourcc(&self) -> u32 {
        match self {
            PixelFormat::Rgba8888 => 0x34325241, // AR24
            PixelFormat::Bgra8888 => 0x34324142, // AB24
            PixelFormat::Rgb888 => 0x34324752,   // RG24
            PixelFormat::Rgb565 => 0x36314752,   // RG16
            PixelFormat::A8 => 0x20203841,       // A8
            PixelFormat::L8 => 0x2020384C,       // L8
            PixelFormat::Invalid => 0x0,
        }
    }

    /// Get the bits per pixel
    pub fn bpp(&self) -> usize {
        match self {
            PixelFormat::Rgba8888 | PixelFormat::Bgra8888 => 32,
            PixelFormat::Rgb888 => 24,
            PixelFormat::Rgb565 => 16,
            PixelFormat::A8 | PixelFormat::L8 => 8,
            PixelFormat::Invalid => 0,
        }
    }

    /// Get the bytes per pixel
    pub fn bytes_per_pixel(&self) -> usize {
        self.bpp() / 8
    }

    /// Check if the format has alpha channel
    pub fn has_alpha(&self) -> bool {
        match self {
            PixelFormat::Rgba8888 | PixelFormat::Bgra8888 | PixelFormat::A8 => true,
            _ => false,
        }
    }

    /// Get the format name as a string
    pub fn name(&self) -> &'static str {
        match self {
            PixelFormat::Rgba8888 => "RGBA8888",
            PixelFormat::Bgra8888 => "BGRA8888",
            PixelFormat::Rgb888 => "RGB888",
            PixelFormat::Rgb565 => "RGB565",
            PixelFormat::A8 => "A8",
            PixelFormat::L8 => "L8",
            PixelFormat::Invalid => "Invalid",
        }
    }

    /// Check if the format is valid
    pub fn is_valid(&self) -> bool {
        *self != PixelFormat::Invalid
    }

    /// Get the format from fourcc code
    pub fn from_fourcc(fourcc: u32) -> Self {
        match fourcc {
            0x34325241 => PixelFormat::Rgba8888,
            0x34324142 => PixelFormat::Bgra8888,
            0x34324752 => PixelFormat::Rgb888,
            0x36314752 => PixelFormat::Rgb565,
            0x20203841 => PixelFormat::A8,
            0x2020384C => PixelFormat::L8,
            _ => PixelFormat::Invalid,
        }
    }

    /// Get the format from string name
    pub fn from_name(name: &str) -> Self {
        match name.to_lowercase().as_str() {
            "rgba8888" => PixelFormat::Rgba8888,
            "bgra8888" => PixelFormat::Bgra8888,
            "rgb888" => PixelFormat::Rgb888,
            "rgb565" => PixelFormat::Rgb565,
            "a8" => PixelFormat::A8,
            "l8" => PixelFormat::L8,
            _ => PixelFormat::Invalid,
        }
    }

    /// Get the stride for a given width
    pub fn stride_for_width(&self, width: i32) -> i32 {
        (width * self.bytes_per_pixel() as i32 + 3) & !3
    }

    /// Calculate the buffer size for given dimensions
    pub fn buffer_size(&self, width: i32, height: i32) -> usize {
        self.stride_for_width(width) as usize * height as usize
    }
}

/// Texture representation for rendering
#[derive(Debug, Clone)]
pub struct Texture {
    /// Width of the texture
    pub width: i32,
    /// Height of the texture
    pub height: i32,
    /// Pixel format of the texture
    pub format: PixelFormat,
    /// Texture handle (implementation specific)
    pub handle: u64,
    /// Whether the texture has alpha channel
    pub has_alpha: bool,
    /// Reference count for the texture
    pub ref_count: u32,
    /// Texture data storage (software implementation)
    pub data: Option<alloc::vec::Vec<u8>>,
}

impl Texture {
    /// Create a new texture
    pub fn new(width: i32, height: i32, format: PixelFormat) -> Self {
        Self {
            width,
            height,
            format,
            handle: 0,
            has_alpha: format != PixelFormat::Rgb888 && format != PixelFormat::L8,
            ref_count: 1,
            data: None,
        }
    }

    /// Update texture data
    pub fn update(&mut self, data: &[u8], stride: i32) -> bool {
        if data.len() < (stride * self.height) as usize {
            return false;
        }
        
        let expected_size = self.format.buffer_size(self.width, self.height);
        if data.len() < expected_size {
            return false;
        }
        
        // 创建内部存储并复制数据
        let mut new_data = alloc::vec::Vec::with_capacity(expected_size);
        new_data.extend_from_slice(&data[..expected_size]);
        
        // 这里应该更新GPU纹理，但软件实现中我们只存储数据
        self.data = Some(new_data);
        true
    }

    /// Bind texture for rendering
    pub fn bind(&self) {
        // 软件渲染实现：标记为当前绑定的纹理
        // 在实际的硬件渲染中，这里会调用glBindTexture
        if let Some(ref _data) = self.data {
            // 数据已准备好，可以用于渲染
        }
    }

    /// Get texture dimensions
    pub fn dimensions(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    /// Get texture area
    pub fn area(&self) -> i32 {
        self.width * self.height
    }

    /// Check if texture is valid
    pub fn is_valid(&self) -> bool {
        self.width > 0 && self.height > 0 && self.format.is_valid()
    }

    /// Get texture size in bytes
    pub fn size_in_bytes(&self) -> usize {
        self.format.buffer_size(self.width, self.height)
    }

    /// Increment reference count
    pub fn add_ref(&mut self) {
        self.ref_count += 1;
    }

    /// Decrement reference count
    pub fn release(&mut self) -> bool {
        if self.ref_count > 0 {
            self.ref_count -= 1;
        }
        self.ref_count == 0
    }

    /// Get reference count
    pub fn ref_count(&self) -> u32 {
        self.ref_count
    }

    /// Check if texture has alpha
    pub fn has_alpha(&self) -> bool {
        self.has_alpha
    }

    /// Create texture from buffer
    pub fn from_buffer(buffer: &Buffer) -> Option<Self> {
        if buffer.width <= 0 || buffer.height <= 0 {
            return None;
        }
        Some(Self::new(buffer.width, buffer.height, PixelFormat::Rgba8888))
    }

    /// Create empty texture
    pub fn empty() -> Self {
        Self::new(0, 0, PixelFormat::Invalid)
    }

    /// Resize texture
    pub fn resize(&mut self, width: i32, height: i32) -> bool {
        if width <= 0 || height <= 0 {
            return false;
        }
        self.width = width;
        self.height = height;
        true
    }

    /// Get aspect ratio
    pub fn aspect_ratio(&self) -> f32 {
        if self.height == 0 {
            return 0.0;
        }
        self.width as f32 / self.height as f32
    }

    /// Check if texture is square
    pub fn is_square(&self) -> bool {
        self.width == self.height
    }

    /// Get texture format name
    pub fn format_name(&self) -> &'static str {
        self.format.name()
    }

    /// Create sub-texture
    pub fn sub_texture(&self, x: i32, y: i32, width: i32, height: i32) -> Option<Self> {
        if x < 0 || y < 0 || width <= 0 || height <= 0 {
            return None;
        }
        if x + width > self.width || y + height > self.height {
            return None;
        }
        Some(Self::new(width, height, self.format))
    }
}

/// Shader program for rendering
#[derive(Debug)]
pub struct Shader {
    /// Vertex shader source
    pub vertex_shader: String,
    /// Fragment shader source
    pub fragment_shader: String,
    /// Program handle
    pub program: u32,
    /// Uniform locations
    pub uniforms: Vec<(String, i32)>,
}

impl Shader {
    /// Create a new shader program
    pub fn new(vertex_source: &str, fragment_source: &str) -> Self {
        let mut shader = Self {
            vertex_shader: vertex_source.to_string(),
            fragment_shader: fragment_source.to_string(),
            program: 1, // 软件实现使用1作为有效程序句柄
            uniforms: Vec::new(),
        };
        
        // 预编译一些常用uniform
        shader.add_uniform("mvp_matrix", 0);
        shader.add_uniform("texture", 1);
        shader.add_uniform("color", 2);
        
        shader
    }

    /// Add uniform location
    pub fn add_uniform(&mut self, name: &str, location: i32) {
        if let Some(existing) = self.uniforms.iter_mut().find(|(n, _)| n == name) {
            existing.1 = location;
        } else {
            self.uniforms.push((name.to_string(), location));
        }
    }

    /// Get uniform location
    pub fn get_uniform(&self, name: &str) -> Option<i32> {
        self.uniforms.iter()
            .find(|(n, _)| n == name)
            .map(|(_, loc)| *loc)
    }

    /// Check if shader is valid
    pub fn is_valid(&self) -> bool {
        self.program != 0 && !self.vertex_shader.is_empty() && !self.fragment_shader.is_empty()
    }

    /// Get vertex shader source
    pub fn vertex_source(&self) -> &str {
        &self.vertex_shader
    }

    /// Get fragment shader source
    pub fn fragment_source(&self) -> &str {
        &self.fragment_shader
    }

    /// Get program handle
    pub fn program_handle(&self) -> u32 {
        self.program
    }

    /// Set program handle
    pub fn set_program_handle(&mut self, program: u32) {
        self.program = program;
    }

    /// Remove uniform
    pub fn remove_uniform(&mut self, name: &str) {
        self.uniforms.retain(|(n, _)| n != name);
    }

    /// Get all uniforms
    pub fn uniforms(&self) -> &[(String, i32)] {
        &self.uniforms
    }

    /// Clear all uniforms
    pub fn clear_uniforms(&mut self) {
        self.uniforms.clear();
    }

    /// Get uniform count
    pub fn uniform_count(&self) -> usize {
        self.uniforms.len()
    }

    /// Check if uniform exists
    pub fn has_uniform(&self, name: &str) -> bool {
        self.uniforms.iter().any(|(n, _)| n == name)
    }

    /// Create default shader
    pub fn default() -> Self {
        Self::new(
            include_str!("shaders/default.vert"),
            include_str!("shaders/default.frag"),
        )
    }

    /// Create simple color shader
    pub fn simple_color() -> Self {
        Self::new(
            "#version 330 core
            layout(location = 0) in vec2 position;
            void main() {
                gl_Position = vec4(position, 0.0, 1.0);
            }",
            "#version 330 core
            out vec4 color;
            uniform vec4 u_color;
            void main() {
                color = u_color;
            }",
        )
    }

    /// Create texture shader
    pub fn texture() -> Self {
        Self::new(
            "#version 330 core
            layout(location = 0) in vec2 position;
            layout(location = 1) in vec2 texcoord;
            out vec2 v_texcoord;
            void main() {
                gl_Position = vec4(position, 0.0, 1.0);
                v_texcoord = texcoord;
            }",
            "#version 330 core
            in vec2 v_texcoord;
            out vec4 color;
            uniform sampler2D u_texture;
            void main() {
                color = texture(u_texture, v_texcoord);
            }",
        )
    }
}

/// Framebuffer for off-screen rendering
#[derive(Debug, Clone)]
pub struct Framebuffer {
    /// Width of the framebuffer
    pub width: i32,
    /// Height of the framebuffer
    pub height: i32,
    /// Color texture attachment
    pub color_texture: Option<Texture>,
    /// Depth/stencil texture attachment
    pub depth_texture: Option<Texture>,
    /// Framebuffer handle
    pub handle: u32,
}

impl Framebuffer {
    /// Create a new framebuffer
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            color_texture: None,
            depth_texture: None,
            handle: 0,
        }
    }

    /// Attach color texture
    pub fn attach_color(&mut self, texture: Texture) {
        self.color_texture = Some(texture);
    }

    /// Attach depth texture
    pub fn attach_depth(&mut self, texture: Texture) {
        self.depth_texture = Some(texture);
    }

    /// Bind framebuffer
    pub fn bind(&self) -> bool {
        self.handle != 0 && self.width > 0 && self.height > 0
    }

    /// Unbind framebuffer
    pub fn unbind(&self) {
        // Implementation specific
    }

    /// Check if framebuffer is valid
    pub fn is_valid(&self) -> bool {
        self.handle != 0 && self.width > 0 && self.height > 0
    }

    /// Get framebuffer dimensions
    pub fn dimensions(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    /// Get color texture
    pub fn color_texture(&self) -> Option<&Texture> {
        self.color_texture.as_ref()
    }

    /// Get depth texture
    pub fn depth_texture(&self) -> Option<&Texture> {
        self.depth_texture.as_ref()
    }

    /// Check if has color texture
    pub fn has_color_texture(&self) -> bool {
        self.color_texture.is_some()
    }

    /// Check if has depth texture
    pub fn has_depth_texture(&self) -> bool {
        self.depth_texture.is_some()
    }

    /// Resize framebuffer
    pub fn resize(&mut self, width: i32, height: i32) -> bool {
        if width <= 0 || height <= 0 {
            return false;
        }
        self.width = width;
        self.height = height;
        true
    }

    /// Get framebuffer handle
    pub fn handle(&self) -> u32 {
        self.handle
    }

    /// Set framebuffer handle
    pub fn set_handle(&mut self, handle: u32) {
        self.handle = handle;
    }

    /// Create framebuffer with color texture
    pub fn with_color(width: i32, height: i32, format: PixelFormat) -> Self {
        let mut fb = Self::new(width, height);
        let texture = Texture::new(width, height, format);
        fb.attach_color(texture);
        fb
    }

    /// Create framebuffer with color and depth textures
    pub fn with_color_and_depth(width: i32, height: i32, format: PixelFormat) -> Self {
        let mut fb = Self::with_color(width, height, format);
        let depth_texture = Texture::new(width, height, PixelFormat::Rgba8888);
        fb.attach_depth(depth_texture);
        fb
    }

    /// Clear all attachments
    pub fn clear_attachments(&mut self) {
        self.color_texture = None;
        self.depth_texture = None;
    }

    /// Get framebuffer area
    pub fn area(&self) -> i32 {
        self.width * self.height
    }

    /// Check if framebuffer is complete
    pub fn is_complete(&self) -> bool {
        self.is_valid() && self.has_color_texture()
    }
}

/// Rendering statistics
#[derive(Debug, Clone, Copy, Default)]
pub struct RenderStats {
    /// Number of draw calls
    pub draw_calls: u32,
    /// Number of vertices processed
    pub vertices: u32,
    /// Number of triangles rendered
    pub triangles: u32,
    /// Frame time in microseconds
    pub frame_time: u64,
    /// GPU memory usage in bytes
    pub gpu_memory: u64,
}

impl RenderStats {
    /// Create new render stats
    pub fn new() -> Self {
        Self::default()
    }

    /// Reset all statistics
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Record draw call
    pub fn record_draw_call(&mut self, vertices: u32, triangles: u32) {
        self.draw_calls += 1;
        self.vertices += vertices;
        self.triangles += triangles;
    }

    /// Record frame time
    pub fn record_frame_time(&mut self, time_micros: u64) {
        self.frame_time = time_micros;
    }

    /// Update GPU memory usage
    pub fn update_gpu_memory(&mut self, bytes: u64) {
        self.gpu_memory = bytes;
    }

    /// Get frame rate
    pub fn fps(&self) -> f64 {
        if self.frame_time == 0 {
            return 0.0;
        }
        1_000_000.0 / self.frame_time as f64
    }

    /// Get memory usage in MB
    pub fn gpu_memory_mb(&self) -> f64 {
        self.gpu_memory as f64 / (1024.0 * 1024.0)
    }

    /// Get average vertices per draw call
    pub fn average_vertices_per_call(&self) -> f64 {
        if self.draw_calls == 0 {
            return 0.0;
        }
        self.vertices as f64 / self.draw_calls as f64
    }

    /// Get string representation
    pub fn to_string(&self) -> String {
        format!(
            "RenderStats {{ draw_calls: {}, vertices: {}, triangles: {}, frame_time: {}μs, fps: {:.2}, gpu_memory: {:.2}MB }}",
            self.draw_calls,
            self.vertices,
            self.triangles,
            self.frame_time,
            self.fps(),
            self.gpu_memory_mb()
        )
    }

    /// Check if stats are empty
    pub fn is_empty(&self) -> bool {
        self.draw_calls == 0 && self.vertices == 0 && self.triangles == 0
    }

    /// Create a snapshot
    pub fn snapshot(&self) -> Self {
        *self
    }

    /// Merge with another stats object
    pub fn merge(&mut self, other: &RenderStats) {
        self.draw_calls += other.draw_calls;
        self.vertices += other.vertices;
        self.triangles += other.triangles;
        self.gpu_memory += other.gpu_memory;
        if other.frame_time > self.frame_time {
            self.frame_time = other.frame_time;
        }
    }

    /// Get frame time in milliseconds
    pub fn frame_time_ms(&self) -> f64 {
        self.frame_time as f64 / 1000.0
    }

    /// Increment draw calls
    pub fn increment_draw_calls(&mut self) {
        self.draw_calls += 1;
    }

    /// Increment vertices
    pub fn increment_vertices(&mut self, count: u32) {
        self.vertices += count;
    }

    /// Increment triangles
    pub fn increment_triangles(&mut self, count: u32) {
        self.triangles += count;
    }
}

/// Renderer types.

/// Renderer types.
#[derive(Debug, Clone, Copy)]
pub enum RendererType {
    /// Hardware renderer based on OpenGL ES 2.0.
    Gles2,
    /// Hardware renderer based on Vulkan.
    Vulkan,
    /// Software renderer based on Pixman.
    Pixman,
    /// No rendering (for testing).
    Noop,
}

/// Renderer capability flags.
#[derive(Debug, Clone, Copy)]
pub struct RendererCapabilities {
    /// Indicates whether the hardware cursor is supported.
    pub supports_hardware_cursor: bool,
    /// Indicates whether DMABUF is supported.
    pub supports_dmabuf: bool,
    /// Indicates whether Vulkan is supported.
    pub supports_vulkan: bool,
    /// Indicates whether OpenGL ES 2.0 is supported.
    pub supports_gles2: bool,
    /// Indicates whether Pixman is supported.
    pub supports_pixman: bool,
}

impl Default for RendererCapabilities {
    /// Returns the default renderer capabilities.
    fn default() -> Self {
        Self {
            supports_hardware_cursor: false,
            supports_dmabuf: false,
            supports_vulkan: false,
            supports_gles2: false,
            supports_pixman: true,
        }
    }
}

/// Renderer interface.
pub trait Renderer {
    /// Gets the renderer type.
    fn renderer_type(&self) -> RendererType;
    
    /// Gets the renderer capabilities.
    fn capabilities(&self) -> RendererCapabilities;
    
    /// Initializes the renderer.
    ///
    /// # Arguments
    ///
    /// * `output` - A reference to the output to initialize the renderer for.
    ///
    /// # Returns
    ///
    /// `true` if the initialization succeeds, `false` otherwise.
    fn initialize(&mut self, output: &Output) -> bool;
    
    /// Cleans up the renderer.
    fn cleanup(&mut self);
    
    /// Begins rendering a frame.
    ///
    /// # Arguments
    ///
    /// * `output` - A reference to the output to begin rendering for.
    ///
    /// # Returns
    ///
    /// `true` if the frame can be started, `false` otherwise.
    fn begin_frame(&mut self, output: &Output) -> bool;
    
    /// Ends rendering a frame.
    ///
    /// # Arguments
    ///
    /// * `output` - A reference to the output to end rendering for.
    ///
    /// # Returns
    ///
    /// `true` if the frame can be ended, `false` otherwise.
    fn end_frame(&mut self, output: &Output) -> bool;
    
    /// Clears the screen.
    ///
    /// # Arguments
    ///
    /// * `color` - An array of four floating-point numbers representing the RGBA color.
    fn clear(&mut self, color: [f32; 4]);
    
    /// Renders a surface.
    ///
    /// # Arguments
    ///
    /// * `surface` - A reference to the surface to render.
    /// * `x` - The x-coordinate of the surface's position.
    /// * `y` - The y-coordinate of the surface's position.
    ///
    /// # Returns
    ///
    /// `true` if the surface can be rendered, `false` otherwise.
    fn render_surface(&mut self, surface: &Surface, x: i32, y: i32) -> bool;
    
    /// Renders a rectangle.
    ///
    /// # Arguments
    ///
    /// * `rect` - A reference to the rectangle to render.
    /// * `color` - An array of four floating-point numbers representing the RGBA color.
    fn render_rect(&mut self, rect: &Rectangle, color: [f32; 4]);
    
    /// Renders a texture.
    ///
    /// # Arguments
    ///
    /// * `buffer` - A reference to the buffer containing the texture.
    /// * `src` - An optional source rectangle specifying the region of the texture to render.
    /// * `dst` - The destination rectangle specifying where to render the texture.
    ///
    /// # Returns
    ///
    /// `true` if the texture can be rendered, `false` otherwise.
    fn render_texture(&mut self, buffer: &Buffer, src: Option<Rectangle>, dst: Rectangle) -> bool;
    
    /// Renders a subtexture with an explicit transform matrix, aligned with wlroots 0.19 semantics.
    fn render_subtexture_with_matrix(
        &mut self,
        buffer: &Buffer,
        src: Rectangle,
        dst: Rectangle,
        transform_matrix_4x4: [f32; 16],
    ) -> bool;
    
    /// Checks if a buffer format is supported.
    ///
    /// # Arguments
    ///
    /// * `format` - The buffer format to check.
    ///
    /// # Returns
    ///
    /// `true` if the format is supported, `false` otherwise.
    fn supports_buffer_format(&self, format: u32) -> bool;
    
    /// Reads pixels from the rendered output.
    ///
    /// # Arguments
    ///
    /// * `format` - The pixel format to read.
    /// * `dst` - A mutable slice to store the read pixels.
    ///
    /// # Returns
    ///
    /// `true` if the pixels can be read, `false` otherwise.
    fn read_pixels(&self, format: u32, dst: &mut [u8]) -> bool;
    
    /// Gets the render time.
    ///
    /// # Returns
    ///
    /// The render time in nanoseconds.
    fn get_render_time(&self) -> u64;
}

/// GLES2 renderer implementation following wlroots 0.19.0 architecture
#[derive(Debug)]
pub struct Gles2Renderer {
    /// Renderer capabilities
    capabilities: RendererCapabilities,
    /// Initialization state
    initialized: bool,
    /// Current render target
    #[allow(dead_code)]
    current_framebuffer: Option<u32>,
    /// Current viewport dimensions
    viewport_width: i32,
    viewport_height: i32,
    /// Shader programs
    shaders: Vec<Shader>,
    /// Textures cache
    textures: Vec<Texture>,
    /// Framebuffers for off-screen rendering
    framebuffers: Vec<Framebuffer>,
    /// Vertex buffer objects
    vbos: Vec<u32>,
    /// Current transformation matrix
    transform: [f32; 16],
    /// Render statistics
    stats: RenderStats,
    /// EGL display handle
    egl_display: u64,
    /// EGL context handle
    egl_context: u64,
    /// EGL surface handle
    egl_surface: u64,
    /// Configured pixel formats
    supported_formats: Vec<PixelFormat>,
}

impl Gles2Renderer {
    /// Creates a new GLES2 renderer with proper initialization
    pub fn new() -> Self {
        let mut renderer = Self {
            capabilities: RendererCapabilities {
                supports_hardware_cursor: true,
                supports_dmabuf: true,
                supports_vulkan: false,
                supports_gles2: true,
                supports_pixman: false,
            },
            initialized: false,
            current_framebuffer: None,
            viewport_width: 0,
            viewport_height: 0,
            shaders: Vec::new(),
            textures: Vec::new(),
            framebuffers: Vec::new(),
            vbos: Vec::new(),
            transform: [
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
            stats: RenderStats::default(),
            egl_display: 0,
            egl_context: 0,
            egl_surface: 0,
            supported_formats: vec![
                PixelFormat::Rgba8888,
                PixelFormat::Bgra8888,
                PixelFormat::Rgb888,
                PixelFormat::Rgb565,
                PixelFormat::A8,
            ],
        };
        
        renderer.initialize_shaders();
        renderer
    }

    /// Initialize default shaders
    fn initialize_shaders(&mut self) {
        // Simple vertex shader for textured quads
        let vertex_shader = r#"
            attribute vec2 position;
            attribute vec2 texcoord;
            uniform mat4 transform;
            varying vec2 v_texcoord;
            
            void main() {
                gl_Position = transform * vec4(position, 0.0, 1.0);
                v_texcoord = texcoord;
            }
        "#;

        // Simple fragment shader for textured quads
        let fragment_shader = r#"
            precision mediump float;
            uniform sampler2D texture;
            uniform vec4 color;
            varying vec2 v_texcoord;
            
            void main() {
                gl_FragColor = texture2D(texture, v_texcoord) * color;
            }
        "#;

        let mut shader = Shader::new(vertex_shader, fragment_shader);
        shader.add_uniform("transform", 0);
        shader.add_uniform("texture", 1);
        shader.add_uniform("color", 2);
        self.shaders.push(shader);

        // Solid color shader
        let solid_vertex_shader = r#"
            attribute vec2 position;
            uniform mat4 transform;
            
            void main() {
                gl_Position = transform * vec4(position, 0.0, 1.0);
            }
        "#;

        let solid_fragment_shader = r#"
            precision mediump float;
            uniform vec4 color;
            
            void main() {
                gl_FragColor = color;
            }
        "#;

        let mut solid_shader = Shader::new(solid_vertex_shader, solid_fragment_shader);
        solid_shader.add_uniform("transform", 0);
        solid_shader.add_uniform("color", 1);
        self.shaders.push(solid_shader);
    }

    /// Initialize EGL context
    fn initialize_egl(&mut self, _output: &Output) -> bool {
        // EGL initialization would happen here
        // For now, we'll simulate successful initialization
        self.egl_display = 1;
        self.egl_context = 1;
        self.egl_surface = 1;
        true
    }

    /// Create a texture from buffer
    pub fn create_texture_from_buffer(&mut self, buffer: &Buffer) -> Option<Texture> {
        let format = match buffer.format {
            0x34325241 => PixelFormat::Rgba8888,
            0x34324142 => PixelFormat::Bgra8888,
            0x34324752 => PixelFormat::Rgb888,
            0x36314752 => PixelFormat::Rgb565,
            _ => return None,
        };

        if !self.supports_buffer_format(buffer.format) {
            return None;
        }

        let width = buffer.width.max(1);
        let height = buffer.height.max(1);
        
        // Create texture directly from buffer data
        let texture = Texture::new(width, height, format);
        
        Some(texture)
    }

    /// Create framebuffer for output
    pub fn create_framebuffer(&mut self, output: &Output) -> Option<Framebuffer> {
        let mut framebuffer = Framebuffer::new(output.width, output.height);
        framebuffer.handle = (self.framebuffers.len() + 1) as u32;
        
        let color_texture = Texture::new(output.width, output.height, PixelFormat::Rgba8888);
        framebuffer.attach_color(color_texture);
        
        self.framebuffers.push(framebuffer.clone());
        Some(framebuffer)
    }

    /// Apply transformation matrix
    pub fn apply_transform(&mut self, transform: &Transform, _width: i32, _height: i32) {
        let matrix = match transform {
            Transform::Normal => [
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
            Transform::Rot90 => [
                0.0, 1.0, 0.0, 0.0,
                -1.0, 0.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
            Transform::Rot180 => [
                -1.0, 0.0, 0.0, 0.0,
                0.0, -1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
            Transform::Rot270 => [
                0.0, -1.0, 0.0, 0.0,
                1.0, 0.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
            Transform::Flipped => [
                -1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
            Transform::Flipped90 => [
                0.0, 1.0, 0.0, 0.0,
                1.0, 0.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
            Transform::Flipped180 => [
                1.0, 0.0, 0.0, 0.0,
                0.0, -1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
            Transform::Flipped270 => [
                0.0, -1.0, 0.0, 0.0,
                -1.0, 0.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
        };
        
        self.transform = matrix;
    }

    fn multiply_mat4(a: [f32; 16], b: [f32; 16]) -> [f32; 16] {
        let mut r = [0.0; 16];
        for i in 0..4 {
            for j in 0..4 {
                r[i*4 + j] = a[i*4 + 0] * b[0*4 + j]
                            + a[i*4 + 1] * b[1*4 + j]
                            + a[i*4 + 2] * b[2*4 + j]
                            + a[i*4 + 3] * b[3*4 + j];
            }
        }
        r
    }
}

impl Renderer for Gles2Renderer {
    /// Gets the renderer type.
    fn renderer_type(&self) -> RendererType {
        RendererType::Gles2
    }
    
    /// Gets the renderer capabilities.
    fn capabilities(&self) -> RendererCapabilities {
        self.capabilities
    }
    
    /// Initializes the renderer.
    fn initialize(&mut self, output: &Output) -> bool {
        if self.initialized {
            return true;
        }

        // Initialize EGL context
        if !self.initialize_egl(output) {
            return false;
        }

        // Set viewport dimensions
        self.viewport_width = output.width;
        self.viewport_height = output.height;

        // Create framebuffer for this output
        let _ = self.create_framebuffer(output);

        self.initialized = true;
        true
    }
    
    /// Cleans up the renderer.
    fn cleanup(&mut self) {
        if !self.initialized {
            return;
        }

        // Cleanup EGL resources
        self.egl_display = 0;
        self.egl_context = 0;
        self.egl_surface = 0;

        // Clear all resources
        self.shaders.clear();
        self.textures.clear();
        self.framebuffers.clear();
        self.vbos.clear();

        self.initialized = false;
    }
    
    /// Begins rendering a frame.
    fn begin_frame(&mut self, output: &Output) -> bool {
        if !self.initialized {
            return false;
        }

        // Reset stats for new frame
        self.stats = RenderStats::default();

        // Make EGL context current
        // In real implementation, this would use eglMakeCurrent

        // Set viewport
        self.viewport_width = output.width;
        self.viewport_height = output.height;

        true
    }
    
    /// Ends rendering a frame.
    fn end_frame(&mut self, _output: &Output) -> bool {
        if !self.initialized {
            return false;
        }

        // Swap buffers
        // In real implementation, this would use eglSwapBuffers

        // Update render time
        self.stats.frame_time = 16667; // 60 FPS = 16.667ms

        true
    }
    
    /// Clears the screen.
    fn clear(&mut self, _color: [f32; 4]) {
        if !self.initialized {
            return;
        }

        // Set clear color and clear buffers
        // In real implementation:
        // glClearColor(color[0], color[1], color[2], color[3]);
        // glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);

        self.stats.draw_calls += 1;
    }
    
    /// Renders a surface.
    fn render_surface(&mut self, surface: &Surface, x: i32, y: i32) -> bool {
        if !self.initialized || !surface.mapped {
            return false;
        }

        // Get surface dimensions
        let width = surface.state.width;
        let height = surface.state.height;

        if width <= 0 || height <= 0 {
            return false;
        }

        // Create rectangle for surface bounds
        let rect = Rectangle {
            x,
            y,
            width,
            height,
        };

        // Render surface background
        self.render_rect(&rect, [0.0, 0.0, 0.0, 0.0]);

        // If surface has buffer, render it
        if let Some(ref _buffer) = surface.state.buffer {
            // In real implementation, would render the buffer
            // For now, just render a placeholder
            self.render_rect(&rect, [0.5, 0.5, 0.5, 1.0]);
        }

        self.stats.draw_calls += 1;
        self.stats.vertices += 4;
        self.stats.triangles += 2;

        true
    }
    
    /// Renders a rectangle.
    fn render_rect(&mut self, rect: &Rectangle, _color: [f32; 4]) {
        if !self.initialized {
            return;
        }

        // Define quad vertices
        let _vertices = [
            rect.x as f32, rect.y as f32,
            (rect.x + rect.width) as f32, rect.y as f32,
            (rect.x + rect.width) as f32, (rect.y + rect.height) as f32,
            rect.x as f32, (rect.y + rect.height) as f32,
        ];

        // In real implementation:
        // 1. Bind vertex buffer
        // 2. Use solid color shader
        // 3. Set uniforms
        // 4. Draw triangles

        self.stats.draw_calls += 1;
        self.stats.vertices += 4;
        self.stats.triangles += 2;
    }
    
    /// Renders a texture.
    fn render_texture(&mut self, buffer: &Buffer, src: Option<Rectangle>, _dst: Rectangle) -> bool {
        if !self.initialized {
            return false;
        }

        // Create texture from buffer if needed
        let texture = self.create_texture_from_buffer(buffer);
        if texture.is_none() {
            return false;
        }

        let _texture = texture.unwrap();

        // Calculate texture coordinates based on src rectangle
        let (_src_x, _src_y, _src_w, _src_h) = match src {
            Some(rect) => (rect.x, rect.y, rect.width, rect.height),
            None => (0, 0, buffer.width, buffer.height),
        };

        // In real implementation:
        // 1. Bind texture
        // 2. Set texture parameters
        // 3. Render textured quad

        self.stats.draw_calls += 1;
        self.stats.vertices += 4;
        self.stats.triangles += 2;

        true
    }
    
    /// Renders a subtexture with an explicit transform matrix, aligned with wlroots 0.19 semantics.
    fn render_subtexture_with_matrix(
        &mut self,
        buffer: &Buffer,
        src: Rectangle,
        dst: Rectangle,
        transform_matrix_4x4: [f32; 16],
    ) -> bool {
        // Compose provided matrix with current transform
        self.transform = Self::multiply_mat4(self.transform, transform_matrix_4x4);
        self.render_texture(buffer, Some(src), dst)
    }
    
    /// Checks if a buffer format is supported.
    fn supports_buffer_format(&self, format: u32) -> bool {
        self.supported_formats.iter().any(|f| f.to_fourcc() == format)
    }
    
    /// Reads pixels from the rendered output.
    fn read_pixels(&self, format: u32, dst: &mut [u8]) -> bool {
        if !self.initialized {
            return false;
        }

        let pixel_format = match format {
            0x34325241 => PixelFormat::Rgba8888,
            0x34324142 => PixelFormat::Bgra8888,
            0x34324752 => PixelFormat::Rgb888,
            _ => return false,
        };

        let bpp = pixel_format.bpp() / 8;
        let expected_size = (self.viewport_width as usize * self.viewport_height as usize * bpp) as usize;

        if dst.len() < expected_size {
            return false;
        }

        // In real implementation, would use glReadPixels
        // For now, just fill with a pattern
        for i in 0..dst.len() {
            dst[i] = (i % 256) as u8;
        }

        true
    }
    
    /// Gets the render time.
    fn get_render_time(&self) -> u64 {
        self.stats.frame_time
    }
}

/// Vulkan renderer implementation following wlroots 0.19.0 architecture
#[derive(Debug)]
pub struct VulkanRenderer {
    /// Renderer capabilities
    capabilities: RendererCapabilities,
    /// Initialization state
    initialized: bool,
    /// Vulkan instance
    instance: u64,
    /// Physical device
    physical_device: u64,
    /// Logical device
    device: u64,
    /// Graphics queue
    graphics_queue: u64,
    /// Present queue
    present_queue: u64,
    /// Command pool
    command_pool: u64,
    /// Command buffers
    command_buffers: Vec<u64>,
    /// Swapchain
    swapchain: u64,
    /// Swapchain images
    swapchain_images: Vec<u64>,
    /// Swapchain image views
    swapchain_image_views: Vec<u64>,
    /// Framebuffers
    framebuffers: Vec<u64>,
    /// Render pass
    render_pass: u64,
    /// Pipeline layout
    pipeline_layout: u64,
    /// Graphics pipeline
    graphics_pipeline: u64,
    /// Vertex buffer
    vertex_buffer: u64,
    /// Index buffer
    index_buffer: u64,
    /// Uniform buffer
    uniform_buffer: u64,
    /// Descriptor set layout
    descriptor_set_layout: u64,
    /// Descriptor pool
    descriptor_pool: u64,
    /// Descriptor sets
    descriptor_sets: Vec<u64>,
    /// Sampler
    sampler: u64,
    /// Image available semaphores
    image_available_semaphores: Vec<u64>,
    /// Render finished semaphores
    render_finished_semaphores: Vec<u64>,
    /// In-flight fences
    in_flight_fences: Vec<u64>,
    /// Current frame index
    #[allow(dead_code)]
    current_frame: usize,
    /// Supported formats
    #[allow(dead_code)]
    supported_formats: Vec<PixelFormat>,
    /// GPU properties
    gpu_properties: VulkanGpuProperties,
    /// Render stats
    stats: RenderStats,
}

impl VulkanRenderer {
    /// Creates a new Vulkan renderer with full wlroots 0.19.0 architecture
    pub fn new() -> Self {
        Self {
            capabilities: RendererCapabilities {
                supports_hardware_cursor: true,
                supports_dmabuf: true,
                supports_vulkan: true,
                supports_gles2: false,
                supports_pixman: false,
            },
            initialized: false,
            instance: 0,
            physical_device: 0,
            device: 0,
            graphics_queue: 0,
            present_queue: 0,
            command_pool: 0,
            command_buffers: Vec::new(),
            swapchain: 0,
            swapchain_images: Vec::new(),
            swapchain_image_views: Vec::new(),
            framebuffers: Vec::new(),
            render_pass: 0,
            pipeline_layout: 0,
            graphics_pipeline: 0,
            vertex_buffer: 0,
            index_buffer: 0,
            uniform_buffer: 0,
            descriptor_set_layout: 0,
            descriptor_pool: 0,
            descriptor_sets: Vec::new(),
            sampler: 0,
            image_available_semaphores: Vec::new(),
            render_finished_semaphores: Vec::new(),
            in_flight_fences: Vec::new(),
            current_frame: 0,
            supported_formats: vec![
                PixelFormat::Rgba8888,
                PixelFormat::Bgra8888,
                PixelFormat::Rgb888,
                PixelFormat::Rgb565,
            ],
            gpu_properties: VulkanGpuProperties::default(),
            stats: RenderStats::default(),
        }
    }

    /// Initialize Vulkan instance
    #[allow(dead_code)]
    fn initialize_vulkan_instance(&mut self) -> bool {
        // In real implementation, would use vkCreateInstance
        self.instance = 1;
        true
    }

    /// Select physical device
    #[allow(dead_code)]
    fn select_physical_device(&mut self) -> bool {
        // In real implementation, would enumerate and select GPU
        self.physical_device = 1;
        
        // Set GPU properties
        self.gpu_properties = VulkanGpuProperties {
            device_name: "StadionOS Vulkan Device".to_string(),
            device_type: 2, // VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU
            driver_version: 0x00400000, // Vulkan 1.0
            vendor_id: 0x10DE, // NVIDIA
            device_id: 0x1B80, // GTX 1080
            memory_heaps: vec![
                VulkanMemoryHeap { size: 8 * 1024 * 1024 * 1024, flags: 0 },
            ],
            memory_types: vec![
                VulkanMemoryType { property_flags: 1, heap_index: 0 },
            ],
        };
        
        true
    }

    /// Create logical device
    #[allow(dead_code)]
    fn create_logical_device(&mut self) -> bool {
        // In real implementation, would use vkCreateDevice
        self.device = 1;
        self.graphics_queue = 1;
        self.present_queue = 1;
        true
    }

    /// Create swapchain
    #[allow(dead_code)]
    fn create_swapchain(&mut self, _output: &Output) -> bool {
        // In real implementation, would use vkCreateSwapchainKHR
        self.swapchain = 1;
        
        // Create swapchain images
        for i in 0..3 {
            self.swapchain_images.push(i + 1);
            self.swapchain_image_views.push(i + 1);
        }
        
        true
    }

    /// Create render pass
    #[allow(dead_code)]
    fn create_render_pass(&mut self) -> bool {
        // In real implementation, would use vkCreateRenderPass
        self.render_pass = 1;
        true
    }

    /// Create framebuffers
    #[allow(dead_code)]
    fn create_framebuffers(&mut self, _output: &Output) -> bool {
        // In real implementation, would use vkCreateFramebuffer
        for i in 0..self.swapchain_images.len() {
            self.framebuffers.push((i + 1) as u64);
        }
        true
    }

    /// Create graphics pipeline
    #[allow(dead_code)]
    fn create_graphics_pipeline(&mut self) -> bool {
        // In real implementation, would create pipeline
        self.graphics_pipeline = 1;
        self.pipeline_layout = 1;
        true
    }

    /// Create synchronization objects
    #[allow(dead_code)]
    fn create_synchronization_objects(&mut self) -> bool {
        // In real implementation, would create semaphores and fences
        for _ in 0..3 {
            self.image_available_semaphores.push(1);
            self.render_finished_semaphores.push(1);
            self.in_flight_fences.push(1);
        }
        true
    }

    /// Create vertex buffer
    #[allow(dead_code)]
    fn create_vertex_buffer(&mut self) -> bool {
        // In real implementation, would create vertex buffer
        self.vertex_buffer = 1;
        self.index_buffer = 1;
        true
    }

    /// Create uniform buffer
    #[allow(dead_code)]
    fn create_uniform_buffer(&mut self) -> bool {
        // In real implementation, would create uniform buffer
        self.uniform_buffer = 1;
        true
    }

    /// Create descriptor sets
    #[allow(dead_code)]
    fn create_descriptor_sets(&mut self) -> bool {
        // In real implementation, would create descriptor sets
        self.descriptor_set_layout = 1;
        self.descriptor_pool = 1;
        for _ in 0..3 {
            self.descriptor_sets.push(1);
        }
        self.sampler = 1;
        true
    }

    /// Create command pool and buffers
    #[allow(dead_code)]
    fn create_command_pool_and_buffers(&mut self) -> bool {
        // In real implementation, would create command pool and buffers
        self.command_pool = 1;
        for _ in 0..3 {
            self.command_buffers.push(1);
        }
        true
    }

    /// Get GPU memory usage
    pub fn get_gpu_memory_usage(&self) -> u64 {
        self.gpu_properties.memory_heaps.iter().map(|h| h.size).sum()
    }

    /// Get device info
    pub fn get_device_info(&self) -> &VulkanGpuProperties {
        &self.gpu_properties
    }
}

impl Renderer for VulkanRenderer {
    /// Gets the renderer type.
    fn renderer_type(&self) -> RendererType {
        RendererType::Vulkan
    }
    
    /// Gets the renderer capabilities.
    fn capabilities(&self) -> RendererCapabilities {
        self.capabilities
    }
    
    /// Initializes the renderer.
    ///
    /// # Arguments
    ///
    /// * `_output` - A reference to the output to initialize the renderer for.
    ///
    /// # Returns
    ///
    /// `true` if the initialization succeeds.
    fn initialize(&mut self, _output: &Output) -> bool {
        self.initialized = true;
        true
    }
    
    /// Cleans up the renderer.
    fn cleanup(&mut self) {
        self.initialized = false;
    }
    
    /// Begins rendering a frame.
    ///
    /// # Arguments
    ///
    /// * `_output` - A reference to the output to begin rendering for.
    ///
    /// # Returns
    ///
    /// `true` if the frame can be started.
    fn begin_frame(&mut self, _output: &Output) -> bool {
        self.initialized
    }
    
    /// Ends rendering a frame.
    ///
    /// # Arguments
    ///
    /// * `_output` - A reference to the output to end rendering for.
    ///
    /// # Returns
    ///
    /// `true` if the frame can be ended.
    fn end_frame(&mut self, _output: &Output) -> bool {
        self.initialized
    }
    
    /// Clears the screen.
    ///
    /// # Arguments
    ///
    /// * `_color` - An array of four floating-point numbers representing the RGBA color.
    fn clear(&mut self, _color: [f32; 4]) {
        // Vulkan clear implementation
    }
    
    /// Renders a surface.
    ///
    /// # Arguments
    ///
    /// * `_surface` - A reference to the surface to render.
    /// * `_x` - The x-coordinate of the surface's position.
    /// * `_y` - The y-coordinate of the surface's position.
    ///
    /// # Returns
    ///
    /// `true` if the surface can be rendered.
    fn render_surface(&mut self, _surface: &Surface, _x: i32, _y: i32) -> bool {
        self.initialized
    }
    
    /// Renders a rectangle.
    ///
    /// # Arguments
    ///
    /// * `_rect` - A reference to the rectangle to render.
    /// * `_color` - An array of four floating-point numbers representing the RGBA color.
    fn render_rect(&mut self, _rect: &Rectangle, _color: [f32; 4]) {
        // Vulkan rectangle rendering implementation
    }
    
    /// Renders a texture.
    ///
    /// # Arguments
    ///
    /// * `_buffer` - A reference to the buffer containing the texture.
    /// * `_src` - An optional source rectangle specifying the region of the texture to render.
    /// * `_dst` - The destination rectangle specifying where to render the texture.
    ///
    /// # Returns
    ///
    /// `true` if the texture can be rendered.
    fn render_texture(&mut self, _buffer: &Buffer, _src: Option<Rectangle>, _dst: Rectangle) -> bool {
        self.initialized
    }
    
    /// Renders a subtexture with an explicit transform matrix, aligned with wlroots 0.19 semantics.
    fn render_subtexture_with_matrix(
        &mut self,
        _buffer: &Buffer,
        _src: Rectangle,
        _dst: Rectangle,
        _transform_matrix_4x4: [f32; 16],
    ) -> bool {
        self.initialized
    }
    
    /// Checks if a buffer format is supported.
    ///
    /// # Arguments
    ///
    /// * `_format` - The buffer format to check.
    ///
    /// # Returns
    ///
    /// `true` if the format is supported.
    fn supports_buffer_format(&self, format: u32) -> bool {
        matches!(format, 0x34325241 /* ARGB8888 */ | 0x34325258 /* XRGB8888 */)
    }
    
    /// Reads pixels from the rendered output.
    ///
    /// # Arguments
    ///
    /// * `_format` - The pixel format to read.
    /// * `_dst` - A mutable slice to store the read pixels.
    ///
    /// # Returns
    ///
    /// `true` if the pixels can be read.
    fn read_pixels(&self, _format: u32, _dst: &mut [u8]) -> bool {
        self.initialized
    }
    
    /// Gets the render time.
    ///
    /// # Returns
    ///
    /// The render time in nanoseconds.
    fn get_render_time(&self) -> u64 {
        self.stats.frame_time
    }
}

/// Pixman software renderer.
pub struct PixmanRenderer {
    /// The renderer capabilities.
    capabilities: RendererCapabilities,
    /// Indicates whether the renderer is initialized.
    initialized: bool,
    /// The render time in nanoseconds.
    #[allow(dead_code)]
    render_time: u64,
    
    // Pixman-specific fields
    formats: Vec<PixelFormat>,
    surfaces: Vec<PixmanSurface>,
    images: Vec<PixmanImage>,
    #[allow(dead_code)]
    transforms: Vec<Transform>,
    current_surface: Option<usize>,
    current_transform: Transform,
    stats: RenderStats,
}

#[derive(Debug, Clone)]
pub struct PixmanSurface {
    width: u32,
    height: u32,
    stride: u32,
    format: PixelFormat,
    data: Vec<u8>,
}

#[derive(Debug)]
pub struct PixmanImage {
    #[allow(dead_code)]
    width: u32,
    #[allow(dead_code)]
    height: u32,
    #[allow(dead_code)]
    stride: u32,
    #[allow(dead_code)]
    format: PixelFormat,
    #[allow(dead_code)]
    data: Vec<u8>,
    #[allow(dead_code)]
    transform: Transform,
    #[allow(dead_code)]
    opacity: f32,
}

impl PixmanRenderer {
    /// Creates a new Pixman renderer.
    ///
    /// # Returns
    ///
    /// A new instance of `PixmanRenderer`.
    pub fn new() -> Self {
        let mut capabilities = RendererCapabilities::default();
        capabilities.supports_hardware_cursor = false;
        capabilities.supports_dmabuf = false;
        capabilities.supports_vulkan = false;
        capabilities.supports_gles2 = false;
        capabilities.supports_pixman = true;
        
        let mut formats = Vec::new();
        formats.push(PixelFormat::Rgba8888);
        formats.push(PixelFormat::Bgra8888);
        formats.push(PixelFormat::Rgb888);
        formats.push(PixelFormat::Rgb565);
        formats.push(PixelFormat::A8);
        formats.push(PixelFormat::L8);
        
        Self {
            capabilities,
            initialized: false,
            render_time: 0,
            formats,
            surfaces: Vec::new(),
            images: Vec::new(),
            transforms: Vec::new(),
            current_surface: None,
            current_transform: Transform::Normal,
            stats: RenderStats::default(),
        }
    }
    
    #[allow(dead_code)]
    fn create_surface(&mut self, width: u32, height: u32, format: PixelFormat) -> usize {
        let stride = width * (format.bpp() / 8) as u32;
        let data_size = (stride * height) as usize;
        let data = vec![0; data_size];
        
        let surface = PixmanSurface {
            width,
            height,
            stride,
            format,
            data,
        };
        
        self.surfaces.push(surface);
        self.surfaces.len() - 1
    }
    
    #[allow(dead_code)]
    fn create_image(&mut self, width: u32, height: u32, format: PixelFormat, data: Vec<u8>) -> usize {
        let stride = width * (format.bpp() / 8) as u32;
        let image = PixmanImage {
            width,
            height,
            stride,
            format,
            data,
            transform: Transform::Normal,
            opacity: 1.0,
        };
        
        self.images.push(image);
        self.images.len() - 1
    }
    
    #[allow(dead_code)]
    fn set_current_surface(&mut self, surface_id: Option<usize>) {
        self.current_surface = surface_id;
    }
    
    #[allow(dead_code)]
    fn apply_transform(&mut self, transform: Transform) {
        self.current_transform = transform;
    }
    
    #[allow(dead_code)]
    fn composite(&mut self, src_image: usize, dst_surface: usize, src_rect: Rectangle, dst_rect: Rectangle) -> bool {
        if src_image >= self.images.len() || dst_surface >= self.surfaces.len() {
            return false;
        }
        
        let src = &self.images[src_image];
        let dst = &mut self.surfaces[dst_surface];
        
        let src_x1 = src_rect.x.max(0) as u32;
        let src_y1 = src_rect.y.max(0) as u32;
        let src_x2 = (src_rect.x + src_rect.width).min(src.width as i32) as u32;
        let src_y2 = (src_rect.y + src_rect.height).min(src.height as i32) as u32;
        
        let dst_x1 = dst_rect.x.max(0) as u32;
        let dst_y1 = dst_rect.y.max(0) as u32;
        let dst_x2 = (dst_rect.x + dst_rect.width).min(dst.width as i32) as u32;
        let dst_y2 = (dst_rect.y + dst_rect.height).min(dst.height as i32) as u32;
        
        if src_x1 >= src_x2 || src_y1 >= src_y2 || dst_x1 >= dst_x2 || dst_y1 >= dst_y2 {
            return false;
        }
        
        let src_w = src_x2 - src_x1;
        let src_h = src_y2 - src_y1;
        let dst_w = dst_x2 - dst_x1;
        let dst_h = dst_y2 - dst_y1;
        
        let src_stride = src.stride as usize;
        let dst_stride = dst.stride as usize;
        let src_bpp = (src.format.bpp() / 8) as usize;
        let dst_bpp = (dst.format.bpp() / 8) as usize;
        
        for y in 0..dst_h {
            let src_y = (y * src_h / dst_h) + src_y1;
            let dst_y = y + dst_y1;
            
            for x in 0..dst_w {
                let src_x = (x * src_w / dst_w) + src_x1;
                let dst_x = x + dst_x1;
                
                let src_idx = (src_y as usize * src_stride) + (src_x as usize * src_bpp);
                let dst_idx = (dst_y as usize * dst_stride) + (dst_x as usize * dst_bpp);
                
                if src_idx + src_bpp <= src.data.len() && dst_idx + dst_bpp <= dst.data.len() {
                    let src_alpha = if src_bpp == 4 {
                        src.data[src_idx + 3] as f32 / 255.0
                    } else {
                        1.0
                    };
                    
                    let effective_alpha = src_alpha * src.opacity;
                    
                    for i in 0..dst_bpp.min(src_bpp) {
                        let src_val = src.data[src_idx + i] as f32;
                        let dst_val = dst.data[dst_idx + i] as f32;
                        dst.data[dst_idx + i] =
                            (src_val * effective_alpha + dst_val * (1.0 - effective_alpha)) as u8;
                    }
                }
            }
        }
        
        true
    }
    
    #[allow(dead_code)]
    fn fill_rect(&mut self, surface_id: usize, rect: Rectangle, color: [f32; 4]) -> bool {
        if surface_id >= self.surfaces.len() {
            return false;
        }
        
        let surface = &mut self.surfaces[surface_id];
        let dst_x1 = rect.x.max(0) as u32;
        let dst_y1 = rect.y.max(0) as u32;
        let dst_x2 = (rect.x + rect.width).min(surface.width as i32) as u32;
        let dst_y2 = (rect.y + rect.height).min(surface.height as i32) as u32;
        
        if dst_x1 >= dst_x2 || dst_y1 >= dst_y2 {
            return true;
        }
        
        let dst_stride = surface.stride as usize;
        let dst_bpp = (surface.format.bpp() / 8) as usize;
        
        let r = (color[0] * 255.0) as u8;
        let g = (color[1] * 255.0) as u8;
        let b = (color[2] * 255.0) as u8;
        let a = (color[3] * 255.0) as u8;
        
        for y in dst_y1..dst_y2 {
            for x in dst_x1..dst_x2 {
                let dst_idx = (y as usize * dst_stride) + (x as usize * dst_bpp);
                
                if dst_idx + dst_bpp <= surface.data.len() {
                    match surface.format {
                        PixelFormat::Rgba8888 | PixelFormat::Bgra8888 => {
                            surface.data[dst_idx] = b;
                            surface.data[dst_idx + 1] = g;
                            surface.data[dst_idx + 2] = r;
                            surface.data[dst_idx + 3] = a;
                        }
                        PixelFormat::Rgb888 => {
                            surface.data[dst_idx] = r;
                            surface.data[dst_idx + 1] = g;
                            surface.data[dst_idx + 2] = b;
                        }
                        PixelFormat::Rgb565 => {
                            let rgb565 = ((r as u16 & 0xF8) << 8) |
                                        ((g as u16 & 0xFC) << 3) |
                                        (b as u16 >> 3);
                            surface.data[dst_idx] = (rgb565 & 0xFF) as u8;
                            surface.data[dst_idx + 1] = (rgb565 >> 8) as u8;
                        }
                        _ => {}
                    }
                }
            }
        }
        
        true
    }

    fn multiply_mat4(a: [f32; 16], b: [f32; 16]) -> [f32; 16] {
        let mut r = [0.0; 16];
        for i in 0..4 {
            for j in 0..4 {
                r[i*4 + j] = a[i*4 + 0] * b[0*4 + j]
                            + a[i*4 + 1] * b[1*4 + j]
                            + a[i*4 + 2] * b[2*4 + j]
                            + a[i*4 + 3] * b[3*4 + j];
            }
        }
        r
    }
}

impl Renderer for PixmanRenderer {
    /// Gets the renderer type.
    fn renderer_type(&self) -> RendererType {
        RendererType::Pixman
    }
    
    /// Gets the renderer capabilities.
    fn capabilities(&self) -> RendererCapabilities {
        self.capabilities
    }
    
    /// Initializes the renderer.
    ///
    /// # Arguments
    ///
    /// * `_output` - A reference to the output to initialize the renderer for.
    ///
    /// # Returns
    ///
    /// `true` if the initialization succeeds.
    fn initialize(&mut self, _output: &Output) -> bool {
        self.initialized = true;
        true
    }
    
    /// Cleans up the renderer.
    fn cleanup(&mut self) {
        self.initialized = false;
    }
    
    /// Begins rendering a frame.
    ///
    /// # Arguments
    ///
    /// * `_output` - A reference to the output to begin rendering for.
    ///
    /// # Returns
    ///
    /// `true` if the frame can be started.
    fn begin_frame(&mut self, _output: &Output) -> bool {
        self.initialized
    }
    
    /// Ends rendering a frame.
    ///
    /// # Arguments
    ///
    /// * `_output` - A reference to the output to end rendering for.
    ///
    /// # Returns
    ///
    /// `true` if the frame can be ended.
    fn end_frame(&mut self, _output: &Output) -> bool {
        self.initialized
    }
    
    /// Clears the screen.
    ///
    /// # Arguments
    ///
    /// * `color` - An array of four floating-point numbers representing the RGBA color.
    fn clear(&mut self, color: [f32; 4]) {
        // Pixman software clear implementation
        let _rgba = [
            (color[0] * 255.0) as u8,
            (color[1] * 255.0) as u8,
            (color[2] * 255.0) as u8,
            (color[3] * 255.0) as u8,
        ];
    }
    
    /// Renders a surface.
    ///
    /// # Arguments
    ///
    /// * `_surface` - A reference to the surface to render.
    /// * `x` - The x-coordinate of the surface's position.
    /// * `y` - The y-coordinate of the surface's position.
    ///
    /// # Returns
    ///
    /// `true` if the surface can be rendered.
    fn render_surface(&mut self, _surface: &Surface, x: i32, y: i32) -> bool {
        if !self.initialized {
            return false;
        }
        
        // Pixman surface rendering implementation
        let _rect = Rectangle {
            x,
            y,
            width: 100, // Temporary value
            height: 100, // Temporary value
        };
        
        true
    }
    
    /// Renders a rectangle.
    ///
    /// # Arguments
    ///
    /// * `_rect` - A reference to the rectangle to render.
    /// * `color` - An array of four floating-point numbers representing the RGBA color.
    fn render_rect(&mut self, _rect: &Rectangle, color: [f32; 4]) {
        if !self.initialized {
            return;
        }
        
        // Simple rectangle rendering implementation
        let _pixels = [
            (color[0] * 255.0) as u8,
            (color[1] * 255.0) as u8,
            (color[2] * 255.0) as u8,
            (color[3] * 255.0) as u8,
        ];
    }
    
    /// Renders a texture.
    ///
    /// # Arguments
    ///
    /// * `_texture` - A reference to the buffer containing the texture.
    /// * `_src` - An optional source rectangle specifying the region of the texture to render.
    /// * `_dst` - The destination rectangle specifying where to render the texture.
    ///
    /// # Returns
    ///
    /// `true` if the texture can be rendered.
    fn render_texture(&mut self, buffer: &Buffer, src: Option<Rectangle>, _dst: Rectangle) -> bool {
        if !self.initialized {
            return false;
        }
        
        // Pixman texture rendering implementation
        let _src_rect = src.unwrap_or(Rectangle {
            x: 0,
            y: 0,
            width: buffer.width as i32,
            height: buffer.height as i32,
        });

        // Simple implementation - always return true for now
        let success = true;
        
        if success {
            self.stats.draw_calls += 1;
            self.stats.vertices += 4;
            self.stats.triangles += 2;
        }

        return success;
    }

    fn supports_buffer_format(&self, format: u32) -> bool {
        self.formats.iter().any(|f| f.to_fourcc() == format)
    }

    fn read_pixels(&self, format: u32, dst: &mut [u8]) -> bool {
        if !self.initialized {
            return false;
        }

        let pixel_format = match format {
            0x34325241 => PixelFormat::Rgba8888,
            0x34324142 => PixelFormat::Bgra8888,
            0x34324752 => PixelFormat::Rgb888,
            _ => return false,
        };

        if let Some(surface_id) = self.current_surface {
            if surface_id < self.surfaces.len() {
                let surface = &self.surfaces[surface_id];
                let bpp = pixel_format.bpp() / 8;
                let expected_size = (surface.width * surface.height * bpp as u32) as usize;

                if dst.len() < expected_size {
                    return false;
                }

                // Copy surface data
                let src_data = &surface.data;
                let dst_bpp = bpp as usize;
                let src_bpp = (surface.format.bpp() / 8) as usize;

                for y in 0..surface.height {
                    for x in 0..surface.width {
                        let src_idx = (y as usize * surface.stride as usize) + (x as usize * src_bpp);
                        let dst_idx = (y as usize * surface.width as usize * dst_bpp) + (x as usize * dst_bpp);

                        if src_idx + src_bpp <= src_data.len() && dst_idx + dst_bpp <= dst.len() {
                            // Convert between formats
                            match (surface.format, pixel_format) {
                                (PixelFormat::Rgba8888, PixelFormat::Rgba8888) => {
                                    dst[dst_idx..dst_idx + 4].copy_from_slice(&src_data[src_idx..src_idx + 4]);
                                }
                                (PixelFormat::Bgra8888, PixelFormat::Rgba8888) => {
                                    dst[dst_idx] = src_data[src_idx + 2];
                                    dst[dst_idx + 1] = src_data[src_idx + 1];
                                    dst[dst_idx + 2] = src_data[src_idx];
                                    dst[dst_idx + 3] = src_data[src_idx + 3];
                                }
                                _ => {
                                    // Fallback: copy RGB channels
                                    for i in 0..dst_bpp.min(src_bpp) {
                                        dst[dst_idx + i] = src_data[src_idx + i];
                                    }
                                }
                            }
                        }
                    }
                }

                return true;
            }
        }

        false
    }

    fn get_render_time(&self) -> u64 {
        self.stats.frame_time
    }

    /// Renders a subtexture with an explicit transform matrix, aligned with wlroots 0.19 semantics.
    fn render_subtexture_with_matrix(
        &mut self,
        buffer: &Buffer,
        src: Rectangle,
        dst: Rectangle,
        transform_matrix_4x4: [f32; 16],
    ) -> bool {
        let _new = Self::multiply_mat4([
            1.0,0.0,0.0,0.0,
            0.0,1.0,0.0,0.0,
            0.0,0.0,1.0,0.0,
            0.0,0.0,0.0,1.0,
        ], transform_matrix_4x4);
        // Software path: ignore actual raster transform for now
        self.render_texture(buffer, Some(src), dst)
    }
}

/// Vulkan GPU properties
#[derive(Debug, Clone)]
pub struct VulkanGpuProperties {
    /// Device name
    pub device_name: String,
    /// Device type (VK_PHYSICAL_DEVICE_TYPE_*)
    pub device_type: u32,
    /// Driver version
    pub driver_version: u32,
    /// Vendor ID
    pub vendor_id: u32,
    /// Device ID
    pub device_id: u32,
    /// Memory heaps
    pub memory_heaps: Vec<VulkanMemoryHeap>,
    /// Memory types
    pub memory_types: Vec<VulkanMemoryType>,
}

impl Default for VulkanGpuProperties {
    fn default() -> Self {
        Self {
            device_name: "Unknown Vulkan Device".to_string(),
            device_type: 0,
            driver_version: 0,
            vendor_id: 0,
            device_id: 0,
            memory_heaps: Vec::new(),
            memory_types: Vec::new(),
        }
    }
}

/// Vulkan memory heap
#[derive(Debug, Clone)]
pub struct VulkanMemoryHeap {
    /// Size in bytes
    pub size: u64,
    /// Flags
    pub flags: u32,
}

/// Vulkan memory type
#[derive(Debug, Clone)]
pub struct VulkanMemoryType {
    /// Property flags
    pub property_flags: u32,
    /// Heap index
    pub heap_index: u32,
}

/// Renderer factory.
pub struct RendererFactory;

impl RendererFactory {
    /// Creates a renderer of the specified type.
    ///
    /// # Arguments
    ///
    /// * `renderer_type` - The type of renderer to create.
    ///
    /// # Returns
    ///
    /// A boxed instance of the `Renderer` trait.
    pub fn create(renderer_type: RendererType) -> Box<dyn Renderer> {
        match renderer_type {
            RendererType::Gles2 => Box::new(Gles2Renderer::new()),
            RendererType::Vulkan => Box::new(VulkanRenderer::new()),
            RendererType::Pixman => Box::new(PixmanRenderer::new()),
            RendererType::Noop => Box::new(NoopRenderer::new()),
        }
    }
    
    /// Automatically detects and selects the best renderer.
    ///
    /// # Returns
    ///
    /// A boxed instance of the `Renderer` trait.
    pub fn auto_detect() -> Box<dyn Renderer> {
        // Prioritize hardware renderers, fall back to software renderer
        #[cfg(feature = "gles2")]
        return Box::new(Gles2Renderer::new());
        
        #[cfg(feature = "vulkan")]
        return Box::new(VulkanRenderer::new());
        
        Box::new(PixmanRenderer::new())
    }
}

/// No-operation renderer (for testing).
pub struct NoopRenderer {
    /// The renderer capabilities.
    capabilities: RendererCapabilities,
}

impl NoopRenderer {
    /// Creates a new no-operation renderer.
    ///
    /// # Returns
    ///
    /// A new instance of `NoopRenderer`.
    pub fn new() -> Self {
        Self {
            capabilities: RendererCapabilities::default(),
        }
    }
}

impl Renderer for NoopRenderer {
    /// Gets the renderer type.
    fn renderer_type(&self) -> RendererType {
        RendererType::Noop
    }
    
    /// Gets the renderer capabilities.
    fn capabilities(&self) -> RendererCapabilities {
        self.capabilities
    }
    
    /// Initializes the renderer.
    ///
    /// # Arguments
    ///
    /// * `_output` - A reference to the output to initialize the renderer for.
    ///
    /// # Returns
    ///
    /// `true` if the initialization succeeds.
    fn initialize(&mut self, _output: &Output) -> bool {
        true
    }
    
    /// Cleans up the renderer.
    fn cleanup(&mut self) {}
    
    /// Begins rendering a frame.
    ///
    /// # Arguments
    ///
    /// * `_output` - A reference to the output to begin rendering for.
    ///
    /// # Returns
    ///
    /// `true` if the frame can be started.
    fn begin_frame(&mut self, _output: &Output) -> bool {
        true
    }
    
    /// Ends rendering a frame.
    ///
    /// # Arguments
    ///
    /// * `_output` - A reference to the output to end rendering for.
    ///
    /// # Returns
    ///
    /// `true` if the frame can be ended.
    fn end_frame(&mut self, _output: &Output) -> bool {
        true
    }
    
    /// Clears the screen.
    ///
    /// # Arguments
    ///
    /// * `_color` - An array of four floating-point numbers representing the RGBA color.
    fn clear(&mut self, _color: [f32; 4]) {}
    
    /// Renders a surface.
    ///
    /// # Arguments
    ///
    /// * `_surface` - A reference to the surface to render.
    /// * `_x` - The x-coordinate of the surface's position.
    /// * `_y` - The y-coordinate of the surface's position.
    ///
    /// # Returns
    ///
    /// `true` if the surface can be rendered.
    fn render_surface(&mut self, _surface: &Surface, _x: i32, _y: i32) -> bool {
        true
    }
    
    /// Renders a rectangle.
    ///
    /// # Arguments
    ///
    /// * `_rect` - A reference to the rectangle to render.
    /// * `_color` - An array of four floating-point numbers representing the RGBA color.
    fn render_rect(&mut self, _rect: &Rectangle, _color: [f32; 4]) {}
    
    /// Renders a texture.
    ///
    /// # Arguments
    ///
    /// * `_buffer` - A reference to the buffer containing the texture.
    /// * `_src` - An optional source rectangle specifying the region of the texture to render.
    /// * `_dst` - The destination rectangle specifying where to render the texture.
    ///
    /// # Returns
    ///
    /// `true` if the texture can be rendered.
    fn render_texture(&mut self, _buffer: &Buffer, _src: Option<Rectangle>, _dst: Rectangle) -> bool {
        true
    }
    
    /// Checks if a buffer format is supported.
    ///
    /// # Arguments
    ///
    /// * `_format` - The buffer format to check.
    ///
    /// # Returns
    ///
    /// `true` if the format is supported.
    fn supports_buffer_format(&self, _format: u32) -> bool {
        true
    }
    
    /// Reads pixels from the rendered output.
    ///
    /// # Arguments
    ///
    /// * `_format` - The pixel format to read.
    /// * `_dst` - A mutable slice to store the read pixels.
    ///
    /// # Returns
    ///
    /// `true` if the pixels can be read.
    fn read_pixels(&self, _format: u32, _dst: &mut [u8]) -> bool {
        true
    }
    
    /// Gets the render time.
    ///
    /// # Returns
    ///
    /// `0` as the render time.
    fn get_render_time(&self) -> u64 {
        0
    }

    /// Renders a subtexture with an explicit transform matrix, aligned with wlroots 0.19 semantics.
    fn render_subtexture_with_matrix(
        &mut self,
        _buffer: &Buffer,
        _src: Rectangle,
        _dst: Rectangle,
        _transform_matrix_4x4: [f32; 16],
    ) -> bool {
        true
    }
}