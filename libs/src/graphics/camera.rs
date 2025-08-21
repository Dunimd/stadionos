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
use libm::{sqrtf, tanf};
use core::f32::consts::PI;
use crate::graphics::transform::Transform2D;


/// 相机投影类型
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProjectionType {
    Perspective,
    Orthographic,
}

/// 3D相机
#[derive(Debug, Clone)]
pub struct Camera3D {
    position: [f32; 3],
    target: [f32; 3],
    up: [f32; 3],
    projection_type: ProjectionType,
    fov: f32,
    aspect: f32,
    near: f32,
    far: f32,
    left: f32,
    right: f32,
    bottom: f32,
    top: f32,
}

impl Camera3D {
    pub fn new() -> Self {
        Camera3D {
            position: [0.0, 0.0, 0.0],
            target: [0.0, 0.0, -1.0],
            up: [0.0, 1.0, 0.0],
            projection_type: ProjectionType::Perspective,
            fov: 45.0,
            aspect: 16.0 / 9.0,
            near: 0.1,
            far: 100.0,
            left: -1.0,
            right: 1.0,
            bottom: -1.0,
            top: 1.0,
        }
    }

    pub fn set_position(&mut self, x: f32, y: f32, z: f32) {
        self.position = [x, y, z];
    }

    pub fn set_target(&mut self, x: f32, y: f32, z: f32) {
        self.target = [x, y, z];
    }

    pub fn set_up(&mut self, x: f32, y: f32, z: f32) {
        self.up = [x, y, z];
    }

    pub fn set_perspective(&mut self, fov: f32, aspect: f32, near: f32, far: f32) {
        self.projection_type = ProjectionType::Perspective;
        self.fov = fov;
        self.aspect = aspect;
        self.near = near;
        self.far = far;
    }

    pub fn set_orthographic(&mut self, left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) {
        self.projection_type = ProjectionType::Orthographic;
        self.left = left;
        self.right = right;
        self.bottom = bottom;
        self.top = top;
        self.near = near;
        self.far = far;
    }

    pub fn view_matrix(&self) -> [[f32; 4]; 4] {
        let f = [
            self.target[0] - self.position[0],
            self.target[1] - self.position[1],
            self.target[2] - self.position[2],
        ];
        let f_len = sqrtf(f[0] * f[0] + f[1] * f[1] + f[2] * f[2]);
        let f = [f[0] / f_len, f[1] / f_len, f[2] / f_len];

        let right = [
            self.up[1] * f[2] - self.up[2] * f[1],
            self.up[2] * f[0] - self.up[0] * f[2],
            self.up[0] * f[1] - self.up[1] * f[0],
        ];
        let right_len = sqrtf(right[0] * right[0] + right[1] * right[1] + right[2] * right[2]);
        let right = [right[0] / right_len, right[1] / right_len, right[2] / right_len];

        let up = [
            f[1] * right[2] - f[2] * right[1],
            f[2] * right[0] - f[0] * right[2],
            f[0] * right[1] - f[1] * right[0],
        ];

        [
            [right[0], up[0], f[0], 0.0],
            [right[1], up[1], f[1], 0.0],
            [right[2], up[2], f[2], 0.0],
            [
                -right[0] * self.position[0] - right[1] * self.position[1] - right[2] * self.position[2],
                -up[0] * self.position[0] - up[1] * self.position[1] - up[2] * self.position[2],
                -f[0] * self.position[0] - f[1] * self.position[1] - f[2] * self.position[2],
                1.0,
            ],
        ]
    }

    pub fn projection_matrix(&self) -> [[f32; 4]; 4] {
        match self.projection_type {
            ProjectionType::Perspective => {
                let f = 1.0 / tanf(self.fov * PI / 360.0);
                [
                    [f / self.aspect, 0.0, 0.0, 0.0],
                    [0.0, f, 0.0, 0.0],
                    [0.0, 0.0, (self.far + self.near) / (self.near - self.far), -1.0],
                    [0.0, 0.0, (2.0 * self.far * self.near) / (self.near - self.far), 0.0],
                ]
            }
            ProjectionType::Orthographic => {
                [
                    [2.0 / (self.right - self.left), 0.0, 0.0, 0.0],
                    [0.0, 2.0 / (self.top - self.bottom), 0.0, 0.0],
                    [0.0, 0.0, -2.0 / (self.far - self.near), 0.0],
                    [
                        -(self.right + self.left) / (self.right - self.left),
                        -(self.top + self.bottom) / (self.top - self.bottom),
                        -(self.far + self.near) / (self.far - self.near),
                        1.0,
                    ],
                ]
            }
        }
    }

    pub fn world_to_screen(&self, world_pos: [f32; 3], screen_width: f32, screen_height: f32) -> [f32; 2] {
        let view = self.view_matrix();
        let proj = self.projection_matrix();
        
        let mut clip_pos = [
            world_pos[0] * view[0][0] + world_pos[1] * view[1][0] + world_pos[2] * view[2][0] + view[3][0],
            world_pos[0] * view[0][1] + world_pos[1] * view[1][1] + world_pos[2] * view[2][1] + view[3][1],
            world_pos[0] * view[0][2] + world_pos[1] * view[1][2] + world_pos[2] * view[2][2] + view[3][2],
            world_pos[0] * view[0][3] + world_pos[1] * view[1][3] + world_pos[2] * view[2][3] + view[3][3],
        ];
        
        clip_pos = [
            clip_pos[0] * proj[0][0] + clip_pos[1] * proj[1][0] + clip_pos[2] * proj[2][0] + clip_pos[3] * proj[3][0],
            clip_pos[0] * proj[0][1] + clip_pos[1] * proj[1][1] + clip_pos[2] * proj[2][1] + clip_pos[3] * proj[3][1],
            clip_pos[0] * proj[0][2] + clip_pos[1] * proj[1][2] + clip_pos[2] * proj[2][2] + clip_pos[3] * proj[3][2],
            clip_pos[0] * proj[0][3] + clip_pos[1] * proj[1][3] + clip_pos[2] * proj[2][3] + clip_pos[3] * proj[3][3],
        ];
        
        if clip_pos[3] != 0.0 {
            clip_pos[0] /= clip_pos[3];
            clip_pos[1] /= clip_pos[3];
            clip_pos[2] /= clip_pos[3];
        }
        
        [
            (clip_pos[0] + 1.0) * 0.5 * screen_width,
            (1.0 - clip_pos[1]) * 0.5 * screen_height,
        ]
    }

    pub fn position(&self) -> Vector3 {
        self.position
    }

    pub fn target(&self) -> Vector3 {
        self.target
    }

    pub fn up(&self) -> Vector3 {
        self.up
    }

    pub fn projection(&self) -> Mat4 {
        match self.projection {
            Projection::Perspective { fovy, aspect, near, far } => {
                Mat4::perspective(fovy, aspect, near, far)
            },
            Projection::Orthographic { left, right, bottom, top, near, far } => {
                Mat4::orthographic(left, right, bottom, top, near, far)
            }
        }
    }
    pub fn get_position(&self) -> [f32; 3] {
        self.position
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取位置，仅返回结构体字段，逻辑简单无复杂操作
    pub fn get_target(&self) -> [f32; 3] {
        self.target
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取目标点，仅返回结构体字段，逻辑简单无复杂操作
    pub fn get_up(&self) -> [f32; 3] {
        self.up
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取上向量，仅返回结构体字段，逻辑简单无复杂操作
    pub fn get_projection_type(&self) -> ProjectionType {
        self.projection_type
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取投影类型，仅返回结构体字段，逻辑简单无复杂操作
}

/// 2D相机
#[derive(Debug, Clone)]
pub struct Camera2D {
    position: [f32; 2],
    rotation: f32,
    zoom: f32,
    viewport_width: f32,
    viewport_height: f32,
}

impl Camera2D {
    pub fn new() -> Self {
        Self {
            position: [0.0, 0.0],
            rotation: 0.0,
            zoom: 1.0,
            viewport_width: 800.0,
            viewport_height: 600.0,
        }
    }

    pub fn position(&self) -> [f32; 2] {
        self.position
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取位置，仅返回结构体字段，逻辑简单无复杂操作
    pub fn set_position(&mut self, position: [f32; 2]) {
        self.position = position;
    }

    pub fn rotation(&self) -> f32 {
        self.rotation
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取旋转角度，仅返回结构体字段，逻辑简单无复杂操作
    pub fn set_rotation(&mut self, rotation: f32) {
        self.rotation = rotation;
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取缩放值，仅返回结构体字段，逻辑简单无复杂操作
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.max(0.001);
    }

    pub fn viewport_width(&self) -> f32 {
        self.viewport_width
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取视口宽度，仅返回结构体字段，逻辑简单无复杂操作
    pub fn set_viewport_width(&mut self, width: f32) {
        self.viewport_width = width.max(1.0);
    }

    pub fn viewport_height(&self) -> f32 {
        self.viewport_height
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取视口高度，仅返回结构体字段，逻辑简单无复杂操作
    pub fn set_viewport_height(&mut self, height: f32) {
        self.viewport_height = height.max(1.0);
    }

    /// 获取视图矩阵
    pub fn view_matrix(&self) -> Transform2D {
        Transform2D::translate(-self.position[0], -self.position[1]) *
        Transform2D::rotate(-self.rotation) *
        Transform2D::scale(1.0 / self.zoom, 1.0 / self.zoom)
    }

    /// 将世界坐标转换为屏幕坐标
    pub fn world_to_screen(&self, world_pos: [f32; 2]) -> [f32; 2] {
        let half_width = self.viewport_width * 0.5;
        let half_height = self.viewport_height * 0.5;

        let transform = Transform2D::translate(-self.position[0], -self.position[1]) *
                       Transform2D::rotate(-self.rotation) *
                       Transform2D::scale(1.0 / self.zoom, 1.0 / self.zoom);

        let screen_pos = transform.transform_point(world_pos[0], world_pos[1]);
        [
            screen_pos.0 + half_width,
            half_height - screen_pos.1,
        ]
    }

    /// 将屏幕坐标转换为世界坐标
    pub fn screen_to_world(&self, screen_pos: [f32; 2]) -> [f32; 2] {
        let half_width = self.viewport_width * 0.5;
        let half_height = self.viewport_height * 0.5;

        let local_pos = [
            screen_pos[0] - half_width,
            half_height - screen_pos[1],
        ];

        let transform = Transform2D::scale(self.zoom, self.zoom) *
                       Transform2D::rotate(self.rotation) *
                       Transform2D::translate(self.position[0], self.position[1]);

        let world_pos = transform.transform_point(local_pos[0], local_pos[1]);
        [world_pos.0, world_pos.1]
    }

    /// 移动相机
    pub fn move_by(&mut self, delta: [f32; 2]) {
        let transform = Transform2D::rotate(self.rotation);
        let delta_pos = transform.transform_point(delta[0], delta[1]);
        
        self.position[0] += delta_pos.0;
        self.position[1] += delta_pos.1;
    }

    /// 缩放相机
    pub fn zoom_by(&mut self, factor: f32) {
        self.zoom *= factor;
    }
}

/// 相机管理器
pub struct CameraManager {
    cameras_3d: Vec<Camera3D>,
    cameras_2d: Vec<Camera2D>,
    active_3d: usize,
    active_2d: usize,
}

impl CameraManager {
    pub fn new() -> Self {
        Self {
            cameras_3d: vec![{
                let mut cam = Camera3D::new();
                cam.set_position(0.0, 0.0, 5.0);
                cam.set_target(0.0, 0.0, 0.0);
                cam.set_up(0.0, 1.0, 0.0);
                cam
            }],
            cameras_2d: vec![Camera2D::new()],
            active_3d: 0,
            active_2d: 0,
        }
    }

    pub fn add_camera_3d(&mut self, camera: Camera3D) -> usize {
        self.cameras_3d.push(camera);
        self.cameras_3d.len() - 1
    }

    pub fn add_camera_2d(&mut self, camera: Camera2D) -> usize {
        self.cameras_2d.push(camera);
        self.cameras_2d.len() - 1
    }

    pub fn get_camera_3d(&self, index: usize) -> Option<&Camera3D> {
        self.cameras_3d.get(index)
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取3D相机，仅调用Vec的get方法，逻辑简单无复杂操作
    pub fn get_camera_3d_mut(&mut self, index: usize) -> Option<&mut Camera3D> {
        self.cameras_3d.get_mut(index)
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取可变3D相机，仅调用Vec的get_mut方法，逻辑简单无复杂操作
    pub fn get_camera_2d(&self, index: usize) -> Option<&Camera2D> {
        self.cameras_2d.get(index)
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取2D相机，仅调用Vec的get方法，逻辑简单无复杂操作
    pub fn get_camera_2d_mut(&mut self, index: usize) -> Option<&mut Camera2D> {
        self.cameras_2d.get_mut(index)
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取可变2D相机，仅调用Vec的get_mut方法，逻辑简单无复杂操作
    pub fn active_camera_3d(&self) -> &Camera3D {
        &self.cameras_3d[self.active_3d]
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取激活的3D相机，仅通过索引访问Vec元素，逻辑简单无复杂操作
    pub fn active_camera_3d_mut(&mut self) -> &mut Camera3D {
        &mut self.cameras_3d[self.active_3d]
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取可变激活的3D相机，仅通过索引访问Vec元素，逻辑简单无复杂操作
    pub fn active_camera_2d(&self) -> &Camera2D {
        &self.cameras_2d[self.active_2d]
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取激活的2D相机，仅通过索引访问Vec元素，逻辑简单无复杂操作
    pub fn active_camera_2d_mut(&mut self) -> &mut Camera2D {
        &mut self.cameras_2d[self.active_2d]
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+获取可变激活的2D相机，仅通过索引访问Vec元素，逻辑简单无复杂操作
    pub fn set_active_camera_3d(&mut self, index: usize) -> bool {
        if index < self.cameras_3d.len() {
            self.active_3d = index;
            true
        } else {
            false
        }
    }

    pub fn set_active_camera_2d(&mut self, index: usize) -> bool {
        if index < self.cameras_2d.len() {
            self.active_2d = index;
            true
        } else {
            false
        }
    }
}