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
use crate::graphics::color::Color;

/// 2D点
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// 2D矩形
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    pub fn contains(&self, point: Point) -> bool {
        point.x >= self.x && point.x < self.x + self.width &&
        point.y >= self.y && point.y < self.y + self.height
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.width &&
        self.x + self.width > other.x &&
        self.y < other.y + other.height &&
        self.y + self.height > other.y
    }
}

/// 圆形
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    pub center: Point,
    pub radius: f32,
}

impl Circle {
    pub fn new(center: Point, radius: f32) -> Self {
        Self { center, radius }
    }

    pub fn contains(&self, point: Point) -> bool {
        let dx = point.x - self.center.x;
        let dy = point.y - self.center.y;
        dx * dx + dy * dy <= self.radius * self.radius
    }
}

/// 路径段类型
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathSegment {
    MoveTo(Point),
    LineTo(Point),
    QuadTo(Point, Point),  // 控制点, 终点
    CubicTo(Point, Point, Point),  // 控制点1, 控制点2, 终点
    Close,
}

/// 2D路径
#[derive(Debug, Clone, Default)]
pub struct Path {
    segments: Vec<PathSegment>,
}

impl Path {
    pub fn new() -> Self {
        Self { segments: Vec::new() }
    }

    pub fn move_to(&mut self, point: Point) {
        self.segments.push(PathSegment::MoveTo(point));
    }

    pub fn line_to(&mut self, point: Point) {
        self.segments.push(PathSegment::LineTo(point));
    }

    pub fn quad_to(&mut self, control: Point, end: Point) {
        self.segments.push(PathSegment::QuadTo(control, end));
    }

    pub fn cubic_to(&mut self, control1: Point, control2: Point, end: Point) {
        self.segments.push(PathSegment::CubicTo(control1, control2, end));
    }

    pub fn close(&mut self) {
        self.segments.push(PathSegment::Close);
    }

    pub fn add_rect(&mut self, rect: Rect) {
        self.move_to(Point::new(rect.x, rect.y));
        self.line_to(Point::new(rect.x + rect.width, rect.y));
        self.line_to(Point::new(rect.x + rect.width, rect.y + rect.height));
        self.line_to(Point::new(rect.x, rect.y + rect.height));
        self.close();
    }

    pub fn add_circle(&mut self, circle: Circle) {
        // 使用贝塞尔曲线近似圆形
        let k = 0.5522847498;  // 4/3 * tan(pi/8)
        let x = circle.center.x;
        let y = circle.center.y;
        let r = circle.radius;

        self.move_to(Point::new(x + r, y));
        self.cubic_to(
            Point::new(x + r, y + k * r),
            Point::new(x + k * r, y + r),
            Point::new(x, y + r)
        );
        self.cubic_to(
            Point::new(x - k * r, y + r),
            Point::new(x - r, y + k * r),
            Point::new(x - r, y)
        );
        self.cubic_to(
            Point::new(x - r, y - k * r),
            Point::new(x - k * r, y - r),
            Point::new(x, y - r)
        );
        self.cubic_to(
            Point::new(x + k * r, y - r),
            Point::new(x + r, y - k * r),
            Point::new(x + r, y)
        );
        self.close();
    }

    pub fn segments(&self) -> &[PathSegment] {
        &self.segments
    }
}

/// 形状渲染器
pub struct ShapeRenderer {
    fill_color: Color,
    stroke_color: Color,
    stroke_width: f32,
}

impl ShapeRenderer {
    pub fn new() -> Self {
        Self {
            fill_color: Color::rgb(0.0, 0.0, 0.0),
            stroke_color: Color::rgb(0.0, 0.0, 0.0),
            stroke_width: 1.0,
        }
    }

    pub fn fill_color(mut self, color: Color) -> Self {
        self.fill_color = color;
        self
    }

    pub fn stroke_color(mut self, color: Color) -> Self {
        self.stroke_color = color;
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = width;
        self
    }

    // 这里应该实现实际的形状渲染逻辑
    // 暂时用占位符实现
}