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

use libm::{cosf, sinf};
use core::ops::{Mul, MulAssign};

/// 2D变换矩阵 (3x3)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform2D {
    m11: f32, m12: f32, m13: f32,
    m21: f32, m22: f32, m23: f32,
    m31: f32, m32: f32, m33: f32,
}

impl Transform2D {
    /// 单位矩阵
    pub const IDENTITY: Self = Self {
        m11: 1.0, m12: 0.0, m13: 0.0,
        m21: 0.0, m22: 1.0, m23: 0.0,
        m31: 0.0, m32: 0.0, m33: 1.0,
    };

    /// 创建新变换矩阵
    pub fn new(
        m11: f32, m12: f32, m13: f32,
        m21: f32, m22: f32, m23: f32,
        m31: f32, m32: f32, m33: f32,
    ) -> Self {
        Self {
            m11, m12, m13,
            m21, m22, m23,
            m31, m32, m33,
        }
    }

    /// 平移变换
    pub fn translate(x: f32, y: f32) -> Self {
        Self {
            m11: 1.0, m12: 0.0, m13: x,
            m21: 0.0, m22: 1.0, m23: y,
            m31: 0.0, m32: 0.0, m33: 1.0,
        }
    }

    /// 旋转变换
    pub fn rotate(angle: f32) -> Self {
        let cos = cosf(angle);
        let sin = sinf(angle);
        Self {
            m11: cos, m12: -sin, m13: 0.0,
            m21: sin, m22: cos, m23: 0.0,
            m31: 0.0, m32: 0.0, m33: 1.0,
        }
    }

    /// 缩放变换
    pub fn scale(sx: f32, sy: f32) -> Self {
        Self {
            m11: sx, m12: 0.0, m13: 0.0,
            m21: 0.0, m22: sy, m23: 0.0,
            m31: 0.0, m32: 0.0, m33: 1.0,
        }
    }

    /// 剪切变换
    pub fn shear(shx: f32, shy: f32) -> Self {
        Self {
            m11: 1.0, m12: shx, m13: 0.0,
            m21: shy, m22: 1.0, m23: 0.0,
            m31: 0.0, m32: 0.0, m33: 1.0,
        }
    }

    /// 获取逆矩阵
    pub fn inverse(&self) -> Option<Self> {
        let det = self.determinant();
        if det.abs() < f32::EPSILON {
            return None;
        }

        let inv_det = 1.0 / det;
        Some(Self {
            m11: (self.m22 * self.m33 - self.m23 * self.m32) * inv_det,
            m12: (self.m13 * self.m32 - self.m12 * self.m33) * inv_det,
            m13: (self.m12 * self.m23 - self.m13 * self.m22) * inv_det,
            m21: (self.m23 * self.m31 - self.m21 * self.m33) * inv_det,
            m22: (self.m11 * self.m33 - self.m13 * self.m31) * inv_det,
            m23: (self.m13 * self.m21 - self.m11 * self.m23) * inv_det,
            m31: (self.m21 * self.m32 - self.m22 * self.m31) * inv_det,
            m32: (self.m12 * self.m31 - self.m11 * self.m32) * inv_det,
            m33: (self.m11 * self.m22 - self.m12 * self.m21) * inv_det,
        })
    }

    /// 计算行列式
    pub fn determinant(&self) -> f32 {
        self.m11 * (self.m22 * self.m33 - self.m23 * self.m32)
        - self.m12 * (self.m21 * self.m33 - self.m23 * self.m31)
        + self.m13 * (self.m21 * self.m32 - self.m22 * self.m31)
    }

    /// 变换点坐标
    pub fn transform_point(&self, x: f32, y: f32) -> (f32, f32) {
        let x_out = self.m11 * x + self.m12 * y + self.m13;
        let y_out = self.m21 * x + self.m22 * y + self.m23;
        let w = self.m31 * x + self.m32 * y + self.m33;
        
        if w.abs() > f32::EPSILON {
            (x_out / w, y_out / w)
        } else {
            (x_out, y_out)
        }
    }

    /// 检查是否为恒等变换
    pub fn is_identity(&self) -> bool {
        (self.m11 - 1.0).abs() < f32::EPSILON &&
        self.m12.abs() < f32::EPSILON &&
        self.m13.abs() < f32::EPSILON &&
        self.m21.abs() < f32::EPSILON &&
        (self.m22 - 1.0).abs() < f32::EPSILON &&
        self.m23.abs() < f32::EPSILON &&
        self.m31.abs() < f32::EPSILON &&
        self.m32.abs() < f32::EPSILON &&
        (self.m33 - 1.0).abs() < f32::EPSILON
    }

    /// 转换为数组表示
    pub fn to_array(&self) -> [f32; 9] {
        [
            self.m11, self.m12, self.m13,
            self.m21, self.m22, self.m23,
            self.m31, self.m32, self.m33,
        ]
    }
}

impl Mul for Transform2D {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            m11: self.m11 * rhs.m11 + self.m12 * rhs.m21 + self.m13 * rhs.m31,
            m12: self.m11 * rhs.m12 + self.m12 * rhs.m22 + self.m13 * rhs.m32,
            m13: self.m11 * rhs.m13 + self.m12 * rhs.m23 + self.m13 * rhs.m33,
            m21: self.m21 * rhs.m11 + self.m22 * rhs.m21 + self.m23 * rhs.m31,
            m22: self.m21 * rhs.m12 + self.m22 * rhs.m22 + self.m23 * rhs.m32,
            m23: self.m21 * rhs.m13 + self.m22 * rhs.m23 + self.m23 * rhs.m33,
            m31: self.m31 * rhs.m11 + self.m32 * rhs.m21 + self.m33 * rhs.m31,
            m32: self.m31 * rhs.m12 + self.m32 * rhs.m22 + self.m33 * rhs.m32,
            m33: self.m31 * rhs.m13 + self.m32 * rhs.m23 + self.m33 * rhs.m33,
        }
    }
}

impl MulAssign for Transform2D {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Default for Transform2D {
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// 2D变换构建器
pub struct TransformBuilder {
    transform: Transform2D,
}

impl TransformBuilder {
    pub fn new() -> Self {
        Self {
            transform: Transform2D::IDENTITY,
        }
    }

    pub fn translate(mut self, x: f32, y: f32) -> Self {
        self.transform = Transform2D::translate(x, y) * self.transform;
        self
    }

    pub fn rotate(mut self, angle: f32) -> Self {
        self.transform = Transform2D::rotate(angle) * self.transform;
        self
    }

    pub fn scale(mut self, sx: f32, sy: f32) -> Self {
        self.transform = Transform2D::scale(sx, sy) * self.transform;
        self
    }

    pub fn build(self) -> Transform2D {
        self.transform
    }
}