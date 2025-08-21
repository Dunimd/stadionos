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
use alloc::string::{String, ToString};

/// 着色器类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderType {
    Vertex,
    Fragment,
    Geometry,
    Compute,
    TessellationControl,
    TessellationEvaluation,
}

/// 着色器阶段
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderStage {
    Vertex = 0x00000001,
    Fragment = 0x00000010,
    Geometry = 0x00000008,
    Compute = 0x00000020,
    TessellationControl = 0x00000002,
    TessellationEvaluation = 0x00000004,
}

/// 着色器程序
#[derive(Debug, Clone)]
pub struct Shader {
    shader_type: ShaderType,
    source: String,
    compiled: bool,
}

impl Shader {
    /// 从源代码创建着色器
    pub fn from_source(source: &str, shader_type: ShaderType) -> Self {
        Self {
            shader_type,
            source: source.to_string(),
            compiled: false,
        }
    }

    /// 从文件加载着色器
    pub fn from_file(_path: &str, _shader_type: ShaderType) -> Result<Self, &'static str> {
        Err("Shader file loading not implemented yet")
    }

    /// 编译着色器
    pub fn compile(&mut self) -> Result<(), &'static str> {
        // 这里实现着色器编译逻辑
        self.compiled = true;
        Ok(())
    }

    /// 获取着色器类型
    pub fn shader_type(&self) -> ShaderType {
        self.shader_type
    }

    /// 获取源代码
    pub fn source(&self) -> &str {
        &self.source
    }

    /// 检查是否已编译
    pub fn is_compiled(&self) -> bool {
        self.compiled
    }
}

/// 着色器程序
pub struct ShaderProgram {
    vertex_shader: Option<Shader>,
    fragment_shader: Option<Shader>,
    geometry_shader: Option<Shader>,
    compute_shader: Option<Shader>,
    linked: bool,
}

impl ShaderProgram {
    /// 创建新的着色器程序
    pub fn new() -> Self {
        Self {
            vertex_shader: None,
            fragment_shader: None,
            geometry_shader: None,
            compute_shader: None,
            linked: false,
        }
    }

    /// 添加着色器
    pub fn add_shader(&mut self, shader: Shader) -> Result<(), &'static str> {
        match shader.shader_type() {
            ShaderType::Vertex => {
                self.vertex_shader = Some(shader);
                Ok(())
            }
            ShaderType::Fragment => {
                self.fragment_shader = Some(shader);
                Ok(())
            }
            ShaderType::Geometry => {
                self.geometry_shader = Some(shader);
                Ok(())
            }
            ShaderType::Compute => {
                self.compute_shader = Some(shader);
                Ok(())
            }
            _ => Err("Unsupported shader type"),
        }
    }

    /// 链接着色器程序
    pub fn link(&mut self) -> Result<(), &'static str> {
        // 这里实现着色器程序链接逻辑
        self.linked = true;
        Ok(())
    }

    /// 使用着色器程序
    pub fn use_program(&self) -> Result<(), &'static str> {
        if !self.linked {
            return Err("Shader program not linked");
        }
        Ok(())
    }

    /// 获取uniform位置
    pub fn get_uniform_location(&self, _name: &str) -> Result<i32, &'static str> {
        Ok(0)
    }

    /// 设置uniform值
    pub fn set_uniform_f32(&self, _location: i32, _value: f32) -> Result<(), &'static str> {
        Ok(())
    }

    pub fn set_uniform_vec2(&self, _location: i32, _x: f32, _y: f32) -> Result<(), &'static str> {
        Ok(())
    }

    pub fn set_uniform_vec3(&self, _location: i32, _x: f32, _y: f32, _z: f32) -> Result<(), &'static str> {
        Ok(())
    }

    pub fn set_uniform_vec4(&self, _location: i32, _x: f32, _y: f32, _z: f32, _w: f32) -> Result<(), &'static str> {
        Ok(())
    }

    pub fn set_uniform_mat4(&self, _location: i32, _matrix: &[f32; 16]) -> Result<(), &'static str> {
        Ok(())
    }
}

/// 着色器管理器
pub struct ShaderManager {
    shaders: Vec<Shader>,
    programs: Vec<ShaderProgram>,
}

impl ShaderManager {
    /// 创建新的着色器管理器
    pub fn new() -> Self {
        Self {
            shaders: Vec::new(),
            programs: Vec::new(),
        }
    }

    /// 创建默认着色器
    pub fn create_default_shaders(&mut self) -> Result<(), &'static str> {
        // 顶点着色器
        let vertex_shader_source = r#"
            #version 450
            layout(location = 0) in vec3 position;
            layout(location = 1) in vec2 texCoord;
            layout(location = 2) in vec3 normal;
            
            layout(binding = 0) uniform UniformBufferObject {
                mat4 model;
                mat4 view;
                mat4 projection;
            } ubo;
            
            layout(location = 0) out vec2 fragTexCoord;
            layout(location = 1) out vec3 fragNormal;
            
            void main() {
                gl_Position = ubo.projection * ubo.view * ubo.model * vec4(position, 1.0);
                fragTexCoord = texCoord;
                fragNormal = mat3(transpose(inverse(ubo.model))) * normal;
            }
        "#;

        // 片段着色器
        let fragment_shader_source = r#"
            #version 450
            layout(location = 0) in vec2 fragTexCoord;
            layout(location = 1) in vec3 fragNormal;
            
            layout(location = 0) out vec4 outColor;
            
            void main() {
                vec3 lightDir = normalize(vec3(1.0, 1.0, 1.0));
                float diff = max(dot(fragNormal, lightDir), 0.0);
                outColor = vec4(diff * vec3(1.0, 0.5, 0.3), 1.0);
            }
        "#;

        let mut vertex_shader = Shader::from_source(vertex_shader_source, ShaderType::Vertex);
        let mut fragment_shader = Shader::from_source(fragment_shader_source, ShaderType::Fragment);

        vertex_shader.compile()?;
        fragment_shader.compile()?;

        let mut program = ShaderProgram::new();
        program.add_shader(vertex_shader.clone())?;
        program.add_shader(fragment_shader.clone())?;
        program.link()?;

        self.shaders.push(vertex_shader);
        self.shaders.push(fragment_shader);
        self.programs.push(program);

        Ok(())
    }
}