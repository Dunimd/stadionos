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

pub mod color;
pub mod canvas;
pub mod mesh;
pub mod transform;
pub mod texture;
pub mod image;
pub mod font;
pub mod renderer;
pub mod camera;
pub mod shader;
pub mod lighting;
pub mod backend;

// 图形系统错误类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicsError {
    InitializationFailed,
    InvalidOperation,
    OutOfMemory,
    InvalidParameter,
    DeviceLost,
    UnsupportedFormat,
    ShaderCompilationFailed,
    ResourceNotFound,
}

// 重新导出核心功能
pub use color::Color;
pub use canvas::Canvas;
pub use mesh::{Mesh, Vertex, PrimitiveType};
pub use transform::Transform2D;
pub use texture::{Texture2D, TextureFormat, FilterMode, WrapMode};
pub use image::{Image, ImageFormat};
pub use font::{Font, FontStyle, FontManager, TextAlign, TextBaseline};
pub use renderer::{GraphicsAPI, RendererConfig, OpenGLRenderer, VulkanRenderer};
pub use camera::{Camera3D, ProjectionType};
pub use shader::{Shader, ShaderProgram, ShaderType};
pub use lighting::{Light, LightType, Material};

// 新增高级功能
pub mod postprocessing;
pub mod particles;
pub mod animation;
pub mod debug;
pub mod profiler;

// 导出后端系统
pub use backend::{GraphicsBackend, BackendConfig, GraphicsContext};

/// 初始化图形系统
pub fn init(backend: GraphicsBackend) -> Result<GraphicsContext, GraphicsError> {
    let config = BackendConfig {
        backend,
        ..Default::default()
    };
    
    GraphicsContext::new(config)
}

/// 初始化图形系统并指定配置
pub fn init_with_config(config: BackendConfig) -> Result<GraphicsContext, GraphicsError> {
    GraphicsContext::new(config)
}