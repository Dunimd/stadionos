/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

use alloc::vec::Vec;
use crate::math::{Vec3};
use crate::graphics::{Color, Vertex};
use crate::graphics::renderer::Renderer;

/// 调试绘制类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugDrawType {
    Line,
    Rectangle,
    Circle,
    Cross,
    Arrow,
    Grid,
    Text,
}

/// 调试绘制项
#[derive(Debug, Clone)]
pub struct DebugDrawItem {
    pub draw_type: DebugDrawType,
    pub position: Vec3,
    pub end_position: Vec3,
    pub color: Color,
    pub size: f32,
    pub duration: f32,
    pub depth_test: bool,
}

impl DebugDrawItem {
    pub fn new(draw_type: DebugDrawType, position: Vec3, color: Color) -> Self {
        Self {
            draw_type,
            position,
            end_position: position,
            color,
            size: 1.0,
            duration: 0.0,
            depth_test: true,
        }
    }

    pub fn with_end_position(mut self, end_position: Vec3) -> Self {
        self.end_position = end_position;
        self
    }

    pub fn with_size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn with_duration(mut self, duration: f32) -> Self {
        self.duration = duration;
        self
    }

    pub fn without_depth_test(mut self) -> Self {
        self.depth_test = false;
        self
    }
}

/// 调试渲染器
pub struct DebugRenderer {
    items: Vec<DebugDrawItem>,
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    enabled: bool,
    line_width: f32,
    point_size: f32,
}

impl DebugRenderer {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            vertices: Vec::with_capacity(1024),
            indices: Vec::with_capacity(1024),
            enabled: true,
            line_width: 1.0,
            point_size: 4.0,
        }
    }

    pub fn enable(&mut self) {
        self.enabled = true;
    }

    pub fn disable(&mut self) {
        self.enabled = false;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_line_width(&mut self, width: f32) {
        self.line_width = width.max(0.1);
    }

    pub fn set_point_size(&mut self, size: f32) {
        self.point_size = size.max(1.0);
    }

    pub fn draw_line(&mut self, start: Vec3, end: Vec3, color: Color) {
        let item = DebugDrawItem::new(DebugDrawType::Line, start, color)
            .with_end_position(end);
        self.items.push(item);
    }

    pub fn draw_ray(&mut self, origin: Vec3, direction: Vec3, length: f32, color: Color) {
        let end = origin + direction * length;
        self.draw_line(origin, end, color);
    }

    pub fn draw_rectangle(&mut self, center: Vec3, width: f32, height: f32, color: Color) {
        let item = DebugDrawItem::new(DebugDrawType::Rectangle, center, color)
            .with_size(width)
            .with_end_position(Vec3::new(center.x + width, center.y + height, center.z));
        self.items.push(item);
    }

    pub fn draw_box(&mut self, min: Vec3, max: Vec3, color: Color) {
        // 绘制12条边
        let corners = [
            Vec3::new(min.x, min.y, min.z),
            Vec3::new(max.x, min.y, min.z),
            Vec3::new(max.x, max.y, min.z),
            Vec3::new(min.x, max.y, min.z),
            Vec3::new(min.x, min.y, max.z),
            Vec3::new(max.x, min.y, max.z),
            Vec3::new(max.x, max.y, max.z),
            Vec3::new(min.x, max.y, max.z),
        ];

        // 底面
        self.draw_line(corners[0], corners[1], color);
        self.draw_line(corners[1], corners[2], color);
        self.draw_line(corners[2], corners[3], color);
        self.draw_line(corners[3], corners[0], color);

        // 顶面
        self.draw_line(corners[4], corners[5], color);
        self.draw_line(corners[5], corners[6], color);
        self.draw_line(corners[6], corners[7], color);
        self.draw_line(corners[7], corners[4], color);

        // 垂直边
        self.draw_line(corners[0], corners[4], color);
        self.draw_line(corners[1], corners[5], color);
        self.draw_line(corners[2], corners[6], color);
        self.draw_line(corners[3], corners[7], color);
    }

    pub fn draw_circle(&mut self, center: Vec3, radius: f32, color: Color, segments: u32) {
        let item = DebugDrawItem::new(DebugDrawType::Circle, center, color)
            .with_size(radius)
            .with_duration(segments as f32);
        self.items.push(item);
    }

    pub fn draw_sphere(&mut self, center: Vec3, radius: f32, color: Color) {
        // 简化的球体线框
        self.draw_circle(center, radius, color, 32);
        
        let offset = Vec3::new(0.0, radius, 0.0);
        self.draw_circle(center + offset, radius, color, 32);
        
        let offset = Vec3::new(0.0, 0.0, radius);
        self.draw_circle(center + offset, radius, color, 32);
    }

    pub fn draw_cross(&mut self, position: Vec3, size: f32, color: Color) {
        let item = DebugDrawItem::new(DebugDrawType::Cross, position, color)
            .with_size(size);
        self.items.push(item);
    }

    pub fn draw_grid(&mut self, center: Vec3, size: f32, divisions: u32, color: Color) {
        let item = DebugDrawItem::new(DebugDrawType::Grid, center, color)
            .with_size(size)
            .with_duration(divisions as f32);
        self.items.push(item);
    }

    pub fn draw_arrow(&mut self, start: Vec3, end: Vec3, color: Color) {
        let item = DebugDrawItem::new(DebugDrawType::Arrow, start, color)
            .with_end_position(end);
        self.items.push(item);
    }

    pub fn draw_normal(&mut self, position: Vec3, normal: Vec3, length: f32, color: Color) {
        self.draw_arrow(position, position + normal * length, color);
    }

    pub fn draw_frustum(&mut self, fov: f32, aspect: f32, near: f32, far: f32, color: Color) {
        let tan_half_fov = (fov * 0.5) * 1.732; // 近似tan(60°)
        let near_height = near * tan_half_fov;
        let near_width = near_height * aspect;
        let far_height = far * tan_half_fov;
        let far_width = far_height * aspect;

        let near_center = Vec3::new(0.0, 0.0, -near);
        let far_center = Vec3::new(0.0, 0.0, -far);

        // 近平面
        let near_tl = near_center + Vec3::new(-near_width, near_height, 0.0);
        let near_tr = near_center + Vec3::new(near_width, near_height, 0.0);
        let near_bl = near_center + Vec3::new(-near_width, -near_height, 0.0);
        let near_br = near_center + Vec3::new(near_width, -near_height, 0.0);

        // 远平面
        let far_tl = far_center + Vec3::new(-far_width, far_height, 0.0);
        let far_tr = far_center + Vec3::new(far_width, far_height, 0.0);
        let far_bl = far_center + Vec3::new(-far_width, -far_height, 0.0);
        let far_br = far_center + Vec3::new(far_width, -far_height, 0.0);

        // 近平面
        self.draw_line(near_tl, near_tr, color);
        self.draw_line(near_tr, near_br, color);
        self.draw_line(near_br, near_bl, color);
        self.draw_line(near_bl, near_tl, color);

        // 远平面
        self.draw_line(far_tl, far_tr, color);
        self.draw_line(far_tr, far_br, color);
        self.draw_line(far_br, far_bl, color);
        self.draw_line(far_bl, far_tl, color);

        // 连接线
        self.draw_line(near_tl, far_tl, color);
        self.draw_line(near_tr, far_tr, color);
        self.draw_line(near_bl, far_bl, color);
        self.draw_line(near_br, far_br, color);
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.vertices.clear();
        self.indices.clear();
    }

    pub fn render(&mut self, _renderer: &mut Renderer) {
        if !self.enabled {
            return;
        }

        // 暂时禁用debug渲染功能
        // self.vertices.clear();
        // self.indices.clear();

        // for item in &self.items {
        //     self.render_item(item);
        // }
    }

    #[allow(dead_code)]
    fn render_item(&mut self, item: &DebugDrawItem) {
        match item.draw_type {
            DebugDrawType::Line => self.render_line(item),
            DebugDrawType::Rectangle => self.render_rectangle(item),
            DebugDrawType::Circle => self.render_circle(item),
            DebugDrawType::Cross => self.render_cross(item),
            DebugDrawType::Grid => self.render_grid(item),
            DebugDrawType::Arrow => self.render_arrow(item),
            _ => {}
        }
    }

    fn render_line(&mut self, item: &DebugDrawItem) {
        let start_index = self.vertices.len() as u32;
        
        self.vertices.push(Vertex {
            position: [item.position.x, item.position.y, item.position.z],
            normal: [0.0, 0.0, 1.0],
            color: [item.color.r, item.color.g, item.color.b, item.color.a],
            tex_coord: [0.0, 0.0],
        });
        
        self.vertices.push(Vertex {
            position: [item.end_position.x, item.end_position.y, item.end_position.z],
            normal: [0.0, 0.0, 1.0],
            color: [item.color.r, item.color.g, item.color.b, item.color.a],
            tex_coord: [0.0, 0.0],
        });

        self.indices.push(start_index);
        self.indices.push(start_index + 1);
    }

    fn render_rectangle(&mut self, item: &DebugDrawItem) {
        let center = item.position;
        let width = item.size;
        let height = item.end_position.y - item.position.y;
        
        let half_width = width * 0.5;
        let half_height = height * 0.5;

        let corners = [
            Vec3::new(center.x - half_width, center.y - half_height, center.z),
            Vec3::new(center.x + half_width, center.y - half_height, center.z),
            Vec3::new(center.x + half_width, center.y + half_height, center.z),
            Vec3::new(center.x - half_width, center.y + half_height, center.z),
        ];

        let start_index = self.vertices.len() as u32;
        
        for corner in &corners {
            self.vertices.push(Vertex {
                position: [corner.x, corner.y, corner.z],
                normal: [0.0, 0.0, 1.0],
                color: [item.color.r, item.color.g, item.color.b, item.color.a],
                tex_coord: [0.0, 0.0],
            });
        }

        // 绘制边框
        for i in 0..4 {
            self.indices.push(start_index + i);
            self.indices.push(start_index + ((i + 1) % 4));
        }
    }

    fn render_circle(&mut self, item: &DebugDrawItem) {
        let center = item.position;
        let radius = item.size;
        let segments = item.duration as u32;
        
        let start_index = self.vertices.len() as u32;
        
        for i in 0..segments {
            let angle = (i as f32 / segments as f32) * core::f32::consts::PI * 2.0;
            let x = center.x + (1.0 - angle * angle * 0.5) * radius; // 近似cos
            let y = center.y + (angle - angle * angle * angle * 0.1667) * radius; // 近似sin
            
            self.vertices.push(Vertex {
                position: [x, y, center.z],
                normal: [0.0, 0.0, 1.0],
                color: [item.color.r, item.color.g, item.color.b, item.color.a],
                tex_coord: [0.0, 0.0],
            });
            
            if i > 0 {
                self.indices.push(start_index + i - 1);
                self.indices.push(start_index + i);
            }
        }
        
        // 闭合圆
        if segments > 0 {
            self.indices.push(start_index + segments - 1);
            self.indices.push(start_index);
        }
    }

    fn render_cross(&mut self, item: &DebugDrawItem) {
        let center = item.position;
        let size = item.size * 0.5;
        
        // 水平线
        self.render_line(&DebugDrawItem::new(DebugDrawType::Line, 
            Vec3::new(center.x - size, center.y, center.z), item.color)
            .with_end_position(Vec3::new(center.x + size, center.y, center.z)));
            
        // 垂直线
        self.render_line(&DebugDrawItem::new(DebugDrawType::Line, 
            Vec3::new(center.x, center.y - size, center.z), item.color)
            .with_end_position(Vec3::new(center.x, center.y + size, center.z)));
    }

    fn render_grid(&mut self, item: &DebugDrawItem) {
        let center = item.position;
        let size = item.size;
        let divisions = item.duration as u32;
        
        let half_size = size * 0.5;
        let step = size / divisions as f32;
        
        // 绘制水平线
        for i in 0..=divisions {
            let y = center.y - half_size + i as f32 * step;
            self.render_line(&DebugDrawItem::new(DebugDrawType::Line, 
                Vec3::new(center.x - half_size, y, center.z), item.color)
                .with_end_position(Vec3::new(center.x + half_size, y, center.z)));
        }
        
        // 绘制垂直线
        for i in 0..=divisions {
            let x = center.x - half_size + i as f32 * step;
            self.render_line(&DebugDrawItem::new(DebugDrawType::Line, 
                Vec3::new(x, center.y - half_size, center.z), item.color)
                .with_end_position(Vec3::new(x, center.y + half_size, center.z)));
        }
    }

    fn render_arrow(&mut self, item: &DebugDrawItem) {
        // 简化为线段
        self.render_line(item);
    }
}