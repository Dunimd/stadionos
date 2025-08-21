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

#![allow(clippy::too_many_arguments)]

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vector3 {
	pub x: f32,
	pub y: f32,
	pub z: f32,
}

impl Vector3 {
	pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
	pub const X: Self = Self { x: 1.0, y: 0.0, z: 0.0 };
	pub const Y: Self = Self { x: 0.0, y: 1.0, z: 0.0 };
	pub const Z: Self = Self { x: 0.0, y: 0.0, z: 1.0 };

	pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }

	pub fn dot(self, rhs: Self) -> f32 { self.x * rhs.x + self.y * rhs.y + self.z * rhs.z }

	pub fn cross(self, rhs: Self) -> Self {
		Self {
			x: self.y * rhs.z - self.z * rhs.y,
			y: self.z * rhs.x - self.x * rhs.z,
			z: self.x * rhs.y - self.y * rhs.x,
		}
	}

	pub fn length(self) -> f32 { libm::sqrtf(self.dot(self)) }

	pub fn normalized(self) -> Self {
		let len = self.length();
		if len == 0.0 { Self::ZERO } else { Self { x: self.x / len, y: self.y / len, z: self.z / len } }
	}
}

impl core::ops::Add for Vector3 {
	type Output = Self;
	fn add(self, rhs: Self) -> Self { Self { x: self.x + rhs.x, y: self.y + rhs.y, z: self.z + rhs.z } }
}

impl core::ops::Sub for Vector3 {
	type Output = Self;
	fn sub(self, rhs: Self) -> Self { Self { x: self.x - rhs.x, y: self.y - rhs.y, z: self.z - rhs.z } }
}

impl core::ops::Mul<f32> for Vector3 {
	type Output = Self;
	fn mul(self, rhs: f32) -> Self { Self { x: self.x * rhs, y: self.y * rhs, z: self.z * rhs } }
}

impl core::ops::Div<f32> for Vector3 {
	type Output = Self;
	fn div(self, rhs: f32) -> Self { Self { x: self.x / rhs, y: self.y / rhs, z: self.z / rhs } }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4 {
	pub m: [[f32; 4]; 4],
}

impl Mat4 {
	pub const IDENTITY: Self = Self { m: [
		[1.0, 0.0, 0.0, 0.0],
		[0.0, 1.0, 0.0, 0.0],
		[0.0, 0.0, 1.0, 0.0],
		[0.0, 0.0, 0.0, 1.0],
	] };

	pub const fn from_rows(m: [[f32; 4]; 4]) -> Self { Self { m } }

	pub fn perspective(fovy_rad: f32, aspect: f32, near: f32, far: f32) -> Self {
		let f = 1.0 / libm::tanf(0.5 * fovy_rad);
		let nf = 1.0 / (near - far);
		Self::from_rows([
			[f / aspect, 0.0, 0.0, 0.0],
			[0.0, f, 0.0, 0.0],
			[0.0, 0.0, (far + near) * nf, -1.0],
			[0.0, 0.0, (2.0 * far * near) * nf, 0.0],
		])
	}

	pub fn orthographic(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self {
		let rl = 1.0 / (right - left);
		let tb = 1.0 / (top - bottom);
		let fn_ = 1.0 / (far - near);
		Self::from_rows([
			[2.0 * rl, 0.0, 0.0, 0.0],
			[0.0, 2.0 * tb, 0.0, 0.0],
			[0.0, 0.0, -2.0 * fn_, 0.0],
			[-(right + left) * rl, -(top + bottom) * tb, -(far + near) * fn_, 1.0],
		])
	}

	pub fn mul(self, rhs: Self) -> Self {
		let mut r = [[0.0; 4]; 4];
		for i in 0..4 {
			for j in 0..4 {
				r[i][j] = self.m[i][0] * rhs.m[0][j]
					+ self.m[i][1] * rhs.m[1][j]
					+ self.m[i][2] * rhs.m[2][j]
					+ self.m[i][3] * rhs.m[3][j];
			}
		}
		Self { m: r }
	}
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Projection {
	Perspective { fovy: f32, aspect: f32, near: f32, far: f32 },
	Orthographic { left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32 },
}

impl Projection {
	pub fn to_matrix(self) -> Mat4 {
		match self {
			Projection::Perspective { fovy, aspect, near, far } => Mat4::perspective(fovy, aspect, near, far),
			Projection::Orthographic { left, right, bottom, top, near, far } => Mat4::orthographic(left, right, bottom, top, near, far),
		}
	}
}