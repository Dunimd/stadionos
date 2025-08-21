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

use libm::sqrtf;
use super::matrix::Mat4;
use super::vector::{Vec2, Vec3};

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
        Rect { x, y, width, height }
    }

    pub fn from_origin(width: f32, height: f32) -> Self {
        Rect::new(0.0, 0.0, width, height)
    }

    pub fn left(&self) -> f32 {
        self.x
    }

    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    pub fn top(&self) -> f32 {
        self.y
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    pub fn center(&self) -> Vec2 {
        Vec2::new(self.x + self.width * 0.5, self.y + self.height * 0.5)
    }

    pub fn size(&self) -> Vec2 {
        Vec2::new(self.width, self.height)
    }

    pub fn contains(&self, point: Vec2) -> bool {
        point.x >= self.left() && point.x <= self.right() &&
        point.y >= self.top() && point.y <= self.bottom()
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.left() < other.right() && self.right() > other.left() &&
        self.top() < other.bottom() && self.bottom() > other.top()
    }

    pub fn intersection(&self, other: &Rect) -> Option<Rect> {
        let left = self.left().max(other.left());
        let right = self.right().min(other.right());
        let top = self.top().max(other.top());
        let bottom = self.bottom().min(other.bottom());

        if left < right && top < bottom {
            Some(Rect::new(left, top, right - left, bottom - top))
        } else {
            None
        }
    }

    pub fn union(&self, other: &Rect) -> Rect {
        let left = self.left().min(other.left());
        let right = self.right().max(other.right());
        let top = self.top().min(other.top());
        let bottom = self.bottom().max(other.bottom());

        Rect::new(left, top, right - left, bottom - top)
    }
}

/// 3D包围盒
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AABB3D {
    pub min: Vec3,
    pub max: Vec3,
}

impl AABB3D {
    pub fn new(min: Vec3, max: Vec3) -> Self {
        AABB3D { min, max }
    }

    pub fn from_center_size(center: Vec3, size: Vec3) -> Self {
        let half_size = size * 0.5;
        AABB3D {
            min: center - half_size,
            max: center + half_size,
        }
    }

    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }

    pub fn contains(&self, point: Vec3) -> bool {
        point.x >= self.min.x && point.x <= self.max.x &&
        point.y >= self.min.y && point.y <= self.max.y &&
        point.z >= self.min.z && point.z <= self.max.z
    }

    pub fn intersects(&self, other: &AABB3D) -> bool {
        self.min.x <= other.max.x && self.max.x >= other.min.x &&
        self.min.y <= other.max.y && self.max.y >= other.min.y &&
        self.min.z <= other.max.z && self.max.z >= other.min.z
    }

    pub fn transform(&self, transform: &Mat4) -> AABB3D {
        let corners = [
            Vec3::new(self.min.x, self.min.y, self.min.z),
            Vec3::new(self.max.x, self.min.y, self.min.z),
            Vec3::new(self.min.x, self.max.y, self.min.z),
            Vec3::new(self.max.x, self.max.y, self.min.z),
            Vec3::new(self.min.x, self.min.y, self.max.z),
            Vec3::new(self.max.x, self.min.y, self.max.z),
            Vec3::new(self.min.x, self.max.y, self.max.z),
            Vec3::new(self.max.x, self.max.y, self.max.z),
        ];

        let mut transformed_corners = [Vec3::ZERO; 8];
        for (i, corner) in corners.iter().enumerate() {
            transformed_corners[i] = transform.transform_point(*corner);
        }

        let mut min = transformed_corners[0];
        let mut max = transformed_corners[0];

        for corner in &transformed_corners[1..] {
            min.x = min.x.min(corner.x);
            min.y = min.y.min(corner.y);
            min.z = min.z.min(corner.z);
            max.x = max.x.max(corner.x);
            max.y = max.y.max(corner.y);
            max.z = max.z.max(corner.z);
        }

        AABB3D::new(min, max)
    }
}

/// 3D球体
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f32) -> Self {
        Sphere { center, radius }
    }

    pub fn contains(&self, point: Vec3) -> bool {
        (point - self.center).length_squared() <= self.radius * self.radius
    }

    pub fn intersects(&self, other: &Sphere) -> bool {
        let distance = (self.center - other.center).length_squared();
        let radius_sum = self.radius + other.radius;
        distance <= radius_sum * radius_sum
    }

    pub fn intersects_aabb(&self, aabb: &AABB3D) -> bool {
        let closest_point = Vec3 {
            x: self.center.x.clamp(aabb.min.x, aabb.max.x),
            y: self.center.y.clamp(aabb.min.y, aabb.max.y),
            z: self.center.z.clamp(aabb.min.z, aabb.max.z),
        };

        (closest_point - self.center).length_squared() <= self.radius * self.radius
    }
}

/// 3D平面
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    pub normal: Vec3,
    pub distance: f32,
}

impl Plane {
    pub fn new(normal: Vec3, distance: f32) -> Self {
        let normalized = normal.normalize();
        Plane {
            normal: normalized,
            distance: distance / normal.length(),
        }
    }

    pub fn from_point_normal(point: Vec3, normal: Vec3) -> Self {
        let normalized = normal.normalize();
        Plane {
            normal: normalized,
            distance: -point.dot(normalized),
        }
    }

    pub fn distance_to_point(&self, point: Vec3) -> f32 {
        self.normal.dot(point) + self.distance
    }

    pub fn signed_distance_to_point(&self, point: Vec3) -> f32 {
        self.normal.dot(point) + self.distance
    }

    pub fn is_point_in_front(&self, point: Vec3) -> bool {
        self.distance_to_point(point) > 0.0
    }

    pub fn intersects_sphere(&self, sphere: &Sphere) -> bool {
        let distance = self.distance_to_point(sphere.center).abs();
        distance <= sphere.radius
    }

    pub fn intersects_aabb(&self, aabb: &AABB3D) -> bool {
        let center = aabb.center();
        let extent = aabb.size() * 0.5;
        
        let r = extent.x * self.normal.x.abs() + 
                extent.y * self.normal.y.abs() + 
                extent.z * self.normal.z.abs();
        
        let distance = self.distance_to_point(center);
        distance.abs() <= r
    }
}

/// 射线
#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Ray {
            origin,
            direction: direction.normalize(),
        }
    }

    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + self.direction * t
    }

    pub fn intersects_sphere(&self, sphere: &Sphere) -> Option<f32> {
        let oc = self.origin - sphere.center;
        let a = 1.0;
        let b = 2.0 * oc.dot(self.direction);
        let c = oc.dot(oc) - sphere.radius * sphere.radius;
        let discriminant = b * b - 4.0 * a * c;

        if discriminant < 0.0 {
            return None;
        }

        let t = (-b - sqrtf(discriminant)) / (2.0 * a);
        if t >= 0.0 {
            Some(t)
        } else {
            let t = (-b + sqrtf(discriminant)) / (2.0 * a);
            if t >= 0.0 {
                Some(t)
            } else {
                None
            }
        }
    }

    pub fn intersects_aabb(&self, aabb: &AABB3D) -> Option<f32> {
        let mut tmin = f32::NEG_INFINITY;
        let mut tmax = f32::INFINITY;

        for i in 0..3 {
            let coord = match i {
                0 => self.direction.x,
                1 => self.direction.y,
                2 => self.direction.z,
                _ => 0.0,
            };
            let inv_d = 1.0 / coord;
            
            let min_coord = match i {
                0 => aabb.min.x,
                1 => aabb.min.y,
                2 => aabb.min.z,
                _ => 0.0,
            };
            let max_coord = match i {
                0 => aabb.max.x,
                1 => aabb.max.y,
                2 => aabb.max.z,
                _ => 0.0,
            };
            let origin_coord = match i {
                0 => self.origin.x,
                1 => self.origin.y,
                2 => self.origin.z,
                _ => 0.0,
            };
            
            let t1 = (min_coord - origin_coord) * inv_d;
            let t2 = (max_coord - origin_coord) * inv_d;

            let (t1, t2) = if inv_d < 0.0 { (t2, t1) } else { (t1, t2) };

            tmin = tmin.max(t1);
            tmax = tmax.min(t2);

            if tmin > tmax {
                return None;
            }
        }

        if tmin >= 0.0 {
            Some(tmin)
        } else if tmax >= 0.0 {
            Some(tmax)
        } else {
            None
        }
    }

    pub fn intersects_plane(&self, plane: &Plane) -> Option<f32> {
        let denom = plane.normal.dot(self.direction);
        
        if denom.abs() < f32::EPSILON {
            return None;
        }

        let t = -(plane.normal.dot(self.origin) + plane.distance) / denom;
        
        if t >= 0.0 {
            Some(t)
        } else {
            None
        }
    }
}