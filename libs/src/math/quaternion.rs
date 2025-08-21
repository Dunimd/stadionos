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

use super::vector::Vec3;
use super::matrix::Mat3;
use libm::{cosf, sinf, acosf, sqrtf};

/// 四元数
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quat {
    pub const IDENTITY: Quat = Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
    pub const ZERO: Quat = Quat { x: 0.0, y: 0.0, z: 0.0, w: 0.0 };

    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Quat { x, y, z, w }
    }

    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Self {
        let half_angle = angle * 0.5;
        let sin_half = sinf(half_angle);
        let normalized_axis = axis.normalize();
        
        Quat {
            x: normalized_axis.x * sin_half,
            y: normalized_axis.y * sin_half,
            z: normalized_axis.z * sin_half,
            w: cosf(half_angle),
        }
    }

    pub fn from_euler(pitch: f32, yaw: f32, roll: f32) -> Self {
        let (sp, sy, sr) = (sinf(pitch), sinf(yaw), sinf(roll));
        let (cp, cy, cr) = (cosf(pitch), cosf(yaw), cosf(roll));

        Quat {
            x: sr * cp * cy - cr * sp * sy,
            y: cr * sp * cy + sr * cp * sy,
            z: cr * cp * sy - sr * sp * cy,
            w: cr * cp * cy + sr * sp * sy,
        }
    }

    pub fn identity() -> Self {
        Quat::IDENTITY
    }

    pub fn length(&self) -> f32 {
        sqrtf(self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w)
    }

    pub fn length_squared(&self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w
    }

    pub fn normalize(&self) -> Quat {
        let len = self.length();
        if len > f32::EPSILON {
            Quat {
                x: self.x / len,
                y: self.y / len,
                z: self.z / len,
                w: self.w / len,
            }
        } else {
            Quat::IDENTITY
        }
    }

    pub fn conjugate(&self) -> Quat {
        Quat {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }

    pub fn inverse(&self) -> Quat {
        let len_sq = self.length_squared();
        if len_sq > f32::EPSILON {
            self.conjugate() / len_sq
        } else {
            Quat::IDENTITY
        }
    }

    pub fn dot(&self, other: &Quat) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    pub fn rotate_vector(&self, vector: Vec3) -> Vec3 {
        let q_vec = Vec3::new(self.x, self.y, self.z);
        let uv = q_vec.cross(vector);
        let uuv = q_vec.cross(uv);
        
        vector + uv * (2.0 * self.w) + uuv * 2.0
    }

    pub fn to_mat3(&self) -> Mat3 {
        let xx = self.x * self.x;
        let yy = self.y * self.y;
        let zz = self.z * self.z;
        let ww = self.w * self.w;
        let xy = self.x * self.y;
        let xz = self.x * self.z;
        let xw = self.x * self.w;
        let yz = self.y * self.z;
        let yw = self.y * self.w;
        let zw = self.z * self.w;

        Mat3 {
            m: [
                [ww + xx - yy - zz, 2.0 * (xy - zw), 2.0 * (xz + yw)],
                [2.0 * (xy + zw), ww - xx + yy - zz, 2.0 * (yz - xw)],
                [2.0 * (xz - yw), 2.0 * (yz + xw), ww - xx - yy + zz],
            ],
        }
    }

    pub fn lerp(&self, other: &Quat, t: f32) -> Quat {
        Quat {
            x: self.x + (other.x - self.x) * t,
            y: self.y + (other.y - self.y) * t,
            z: self.z + (other.z - self.z) * t,
            w: self.w + (other.w - self.w) * t,
        }
    }

    pub fn slerp(&self, other: &Quat, t: f32) -> Quat {
        let mut dot = self.dot(other);
        
        // 确保我们总是在最短路径上插值
        let mut other = *other;
        if dot < 0.0 {
            dot = -dot;
            other = Quat {
                x: -other.x,
                y: -other.y,
                z: -other.z,
                w: -other.w,
            };
        }

        const DOT_THRESHOLD: f32 = 0.9995;
        if dot > DOT_THRESHOLD {
            // 如果四元数太接近，使用线性插值
            return self.lerp(&other, t).normalize();
        }

        let theta_0 = acosf(dot);
        let theta = theta_0 * t;
        let sin_theta = sinf(theta);
        let sin_theta_0 = sinf(theta_0);

        let s0 = sinf((1.0 - t) * theta_0) / sin_theta_0;
        let s1 = sin_theta / sin_theta_0;

        Quat {
            x: self.x * s0 + other.x * s1,
            y: self.y * s0 + other.y * s1,
            z: self.z * s0 + other.z * s1,
            w: self.w * s0 + other.w * s1,
        }
    }
}

impl core::ops::Add for Quat {
    type Output = Quat;

    fn add(self, other: Quat) -> Quat {
        Quat {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
            w: self.w + other.w,
        }
    }
}

impl core::ops::Sub for Quat {
    type Output = Quat;

    fn sub(self, other: Quat) -> Quat {
        Quat {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
            w: self.w - other.w,
        }
    }
}

impl core::ops::Mul for Quat {
    type Output = Quat;

    fn mul(self, other: Quat) -> Quat {
        Quat {
            x: self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            y: self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z: self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
        }
    }
}

impl core::ops::Mul<f32> for Quat {
    type Output = Quat;

    fn mul(self, scalar: f32) -> Quat {
        Quat {
            x: self.x * scalar,
            y: self.y * scalar,
            z: self.z * scalar,
            w: self.w * scalar,
        }
    }
}

impl core::ops::Div<f32> for Quat {
    type Output = Quat;

    fn div(self, scalar: f32) -> Quat {
        Quat {
            x: self.x / scalar,
            y: self.y / scalar,
            z: self.z / scalar,
            w: self.w / scalar,
        }
    }
}