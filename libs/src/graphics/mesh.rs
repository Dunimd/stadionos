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
use alloc::string::String;
use alloc::string::ToString;
use libm::{cosf, sinf, sqrtf};

/// 3D顶点
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tex_coord: [f32; 2],
    pub color: [f32; 4],
}

impl Vertex {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self {
            position: [x, y, z],
            normal: [0.0, 0.0, 1.0],
            tex_coord: [0.0, 0.0],
            color: [1.0, 1.0, 1.0, 1.0],
        }
    }

    pub fn with_normal(mut self, nx: f32, ny: f32, nz: f32) -> Self {
        self.normal = [nx, ny, nz];
        self
    }

    pub fn with_tex_coord(mut self, u: f32, v: f32) -> Self {
        self.tex_coord = [u, v];
        self
    }

    pub fn with_color(mut self, r: f32, g: f32, b: f32, a: f32) -> Self {
        self.color = [r, g, b, a];
        self
    }
}

/// 网格拓扑类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveType {
    Points,
    Lines,
    LineStrip,
    Triangles,
    TriangleStrip,
    TriangleFan,
}

/// 3D网格
#[derive(Clone)]
pub struct Mesh {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    primitive_type: PrimitiveType,
    name: String,
}

impl Mesh {
    /// 创建空网格
    pub fn new(name: &str, primitive_type: PrimitiveType) -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
            primitive_type,
            name: name.to_string(),
        }
    }

    /// 从顶点创建网格
    pub fn from_vertices(vertices: Vec<Vertex>, primitive_type: PrimitiveType) -> Self {
        Self {
            vertices,
            indices: Vec::new(),
            primitive_type,
            name: "Unnamed".to_string(),
        }
    }

    /// 从顶点和索引创建网格
    pub fn from_vertices_and_indices(
        vertices: Vec<Vertex>,
        indices: Vec<u32>,
        primitive_type: PrimitiveType,
    ) -> Self {
        Self {
            vertices,
            indices,
            primitive_type,
            name: "Unnamed".to_string(),
        }
    }

    /// 创建立方体网格
    pub fn cube(size: f32) -> Self {
        let half = size * 0.5;
        
        let vertices = vec![
            // 前面
            Vertex::new(-half, -half, half).with_normal(0.0, 0.0, 1.0).with_tex_coord(0.0, 0.0),
            Vertex::new(half, -half, half).with_normal(0.0, 0.0, 1.0).with_tex_coord(1.0, 0.0),
            Vertex::new(half, half, half).with_normal(0.0, 0.0, 1.0).with_tex_coord(1.0, 1.0),
            Vertex::new(-half, half, half).with_normal(0.0, 0.0, 1.0).with_tex_coord(0.0, 1.0),
            
            // 后面
            Vertex::new(-half, -half, -half).with_normal(0.0, 0.0, -1.0).with_tex_coord(1.0, 0.0),
            Vertex::new(-half, half, -half).with_normal(0.0, 0.0, -1.0).with_tex_coord(1.0, 1.0),
            Vertex::new(half, half, -half).with_normal(0.0, 0.0, -1.0).with_tex_coord(0.0, 1.0),
            Vertex::new(half, -half, -half).with_normal(0.0, 0.0, -1.0).with_tex_coord(0.0, 0.0),
            
            // 顶面
            Vertex::new(-half, half, -half).with_normal(0.0, 1.0, 0.0).with_tex_coord(0.0, 1.0),
            Vertex::new(-half, half, half).with_normal(0.0, 1.0, 0.0).with_tex_coord(0.0, 0.0),
            Vertex::new(half, half, half).with_normal(0.0, 1.0, 0.0).with_tex_coord(1.0, 0.0),
            Vertex::new(half, half, -half).with_normal(0.0, 1.0, 0.0).with_tex_coord(1.0, 1.0),
            
            // 底面
            Vertex::new(-half, -half, -half).with_normal(0.0, -1.0, 0.0).with_tex_coord(1.0, 1.0),
            Vertex::new(half, -half, -half).with_normal(0.0, -1.0, 0.0).with_tex_coord(0.0, 1.0),
            Vertex::new(half, -half, half).with_normal(0.0, -1.0, 0.0).with_tex_coord(0.0, 0.0),
            Vertex::new(-half, -half, half).with_normal(0.0, -1.0, 0.0).with_tex_coord(1.0, 0.0),
            
            // 右面
            Vertex::new(half, -half, -half).with_normal(1.0, 0.0, 0.0).with_tex_coord(1.0, 0.0),
            Vertex::new(half, half, -half).with_normal(1.0, 0.0, 0.0).with_tex_coord(1.0, 1.0),
            Vertex::new(half, half, half).with_normal(1.0, 0.0, 0.0).with_tex_coord(0.0, 1.0),
            Vertex::new(half, -half, half).with_normal(1.0, 0.0, 0.0).with_tex_coord(0.0, 0.0),
            
            // 左面
            Vertex::new(-half, -half, -half).with_normal(-1.0, 0.0, 0.0).with_tex_coord(0.0, 0.0),
            Vertex::new(-half, -half, half).with_normal(-1.0, 0.0, 0.0).with_tex_coord(1.0, 0.0),
            Vertex::new(-half, half, half).with_normal(-1.0, 0.0, 0.0).with_tex_coord(1.0, 1.0),
            Vertex::new(-half, half, -half).with_normal(-1.0, 0.0, 0.0).with_tex_coord(0.0, 1.0),
        ];

        let indices = vec![
            0, 1, 2, 2, 3, 0,       // 前面
            4, 5, 6, 6, 7, 4,       // 后面
            8, 9, 10, 10, 11, 8,    // 顶面
            12, 13, 14, 14, 15, 12, // 底面
            16, 17, 18, 18, 19, 16, // 右面
            20, 21, 22, 22, 23, 20, // 左面
        ];

        Self::from_vertices_and_indices(vertices, indices, PrimitiveType::Triangles)
    }

    /// 创建球体网格
    pub fn sphere(radius: f32, segments: u32, rings: u32) -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        for ring in 0..=rings {
            let phi = core::f32::consts::PI * ring as f32 / rings as f32;
            let y = radius * cosf(phi);
            let r = radius * sinf(phi);

            for segment in 0..=segments {
                let theta = 2.0 * core::f32::consts::PI * segment as f32 / segments as f32;
                let x = r * cosf(theta);
                let z = r * sinf(theta);

                let vertex = Vertex::new(x, y, z)
                    .with_normal(x / radius, y / radius, z / radius)
                    .with_tex_coord(segment as f32 / segments as f32, ring as f32 / rings as f32);
                
                vertices.push(vertex);
            }
        }

        for ring in 0..rings {
            for segment in 0..segments {
                let current = ring * (segments + 1) + segment;
                let next = current + segments + 1;

                indices.push(current);
                indices.push(next);
                indices.push(current + 1);

                indices.push(next);
                indices.push(next + 1);
                indices.push(current + 1);
            }
        }

        Self::from_vertices_and_indices(vertices, indices, PrimitiveType::Triangles)
    }

    /// 创建平面网格
    pub fn plane(width: f32, height: f32, segments_x: u32, segments_y: u32) -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        for y in 0..=segments_y {
            let y_pos = height * (y as f32 / segments_y as f32 - 0.5);
            for x in 0..=segments_x {
                let x_pos = width * (x as f32 / segments_x as f32 - 0.5);
                
                let vertex = Vertex::new(x_pos, y_pos, 0.0)
                    .with_normal(0.0, 0.0, 1.0)
                    .with_tex_coord(x as f32 / segments_x as f32, y as f32 / segments_y as f32);
                
                vertices.push(vertex);
            }
        }

        for y in 0..segments_y {
            for x in 0..segments_x {
                let current = y * (segments_x + 1) + x;
                let next = current + segments_x + 1;

                indices.push(current);
                indices.push(next);
                indices.push(current + 1);

                indices.push(next);
                indices.push(next + 1);
                indices.push(current + 1);
            }
        }

        Self::from_vertices_and_indices(vertices, indices, PrimitiveType::Triangles)
    }

    /// 获取顶点数据
    pub fn vertices(&self) -> &[Vertex] {
        &self.vertices
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+简单的访问器方法，仅返回成员变量引用，无额外逻辑

    /// 获取索引数据
    pub fn indices(&self) -> &[u32] {
        &self.indices
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+简单的访问器方法，仅返回成员变量引用，无额外逻辑

    /// 获取顶点数量
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+简单的访问器方法，仅返回成员变量长度，无额外逻辑

    /// 获取索引数量
    pub fn index_count(&self) -> usize {
        self.indices.len()
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+简单的访问器方法，仅返回成员变量长度，无额外逻辑

    /// 获取图元类型
    pub fn primitive_type(&self) -> PrimitiveType {
        self.primitive_type
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+简单的访问器方法，仅返回成员变量值，无额外逻辑

    /// 获取网格名称
    pub fn name(&self) -> &str {
        &self.name
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+简单的访问器方法，仅返回成员变量引用，无额外逻辑

    /// 计算法线（如果没有提供）
    pub fn compute_normals(&mut self) {
        if self.indices.is_empty() {
            return;
        }

        // 重置法线
        for vertex in &mut self.vertices {
            vertex.normal = [0.0, 0.0, 0.0];
        }

        // 计算每个三角形的法线并累加
        for chunk in self.indices.chunks_exact(3) {
            let i0 = chunk[0] as usize;
            let i1 = chunk[1] as usize;
            let i2 = chunk[2] as usize;

            if i0 < self.vertices.len() && i1 < self.vertices.len() && i2 < self.vertices.len() {
                let v0 = self.vertices[i0].position;
                let v1 = self.vertices[i1].position;
                let v2 = self.vertices[i2].position;

                let edge1 = [v1[0] - v0[0], v1[1] - v0[1], v1[2] - v0[2]];
                let edge2 = [v2[0] - v0[0], v2[1] - v0[1], v2[2] - v0[2]];

                let normal = [
                    edge1[1] * edge2[2] - edge1[2] * edge2[1],
                    edge1[2] * edge2[0] - edge1[0] * edge2[2],
                    edge1[0] * edge2[1] - edge1[1] * edge2[0],
                ];

                let length = sqrtf(normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]);
                if length > 0.0 {
                    let normal = [normal[0] / length, normal[1] / length, normal[2] / length];
                    
                    self.vertices[i0].normal[0] += normal[0];
                    self.vertices[i0].normal[1] += normal[1];
                    self.vertices[i0].normal[2] += normal[2];
                    
                    self.vertices[i1].normal[0] += normal[0];
                    self.vertices[i1].normal[1] += normal[1];
                    self.vertices[i1].normal[2] += normal[2];
                    
                    self.vertices[i2].normal[0] += normal[0];
                    self.vertices[i2].normal[1] += normal[1];
                    self.vertices[i2].normal[2] += normal[2];
                }
            }
        }

        // 归一化法线
        for vertex in &mut self.vertices {
            let normal = vertex.normal;
            let length = sqrtf(normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]);
            if length > 0.0 {
                vertex.normal[0] /= length;
                vertex.normal[1] /= length;
                vertex.normal[2] /= length;
            }
        }
    }
}

/// 网格管理器
pub struct MeshManager {
    meshes: Vec<Mesh>,
}

impl MeshManager {
    /// 创建新的网格管理器
    pub fn new() -> Self {
        Self {
            meshes: Vec::new(),
        }
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+仅初始化成员变量，无额外逻辑

    /// 添加网格
    pub fn add_mesh(&mut self, mesh: Mesh) -> usize {
        self.meshes.push(mesh);
        self.meshes.len() - 1
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+仅执行向量的push操作并返回索引，无额外逻辑

    /// 获取网格
    pub fn get_mesh(&self, index: usize) -> Option<&Mesh> {
        self.meshes.get(index)
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+简单的访问器方法，仅调用向量的get方法，无额外逻辑

    /// 获取可变的网格
    pub fn get_mesh_mut(&mut self, index: usize) -> Option<&mut Mesh> {
        self.meshes.get_mut(index)
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+简单的访问器方法，仅调用向量的get_mut方法，无额外逻辑

    /// 删除网格
    pub fn remove_mesh(&mut self, index: usize) -> Option<Mesh> {
        if index < self.meshes.len() {
            Some(self.meshes.remove(index))
        } else {
            None
        }
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+仅执行向量的remove操作并处理边界情况，无额外逻辑
}