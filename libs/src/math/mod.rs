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

pub mod vector;
pub mod matrix;
pub mod quaternion;
pub mod geometry;
pub mod random;
pub mod interpolation;

// 重新导出核心类型
pub use interpolation::*;
pub use quaternion::Quat;
pub use matrix::{Mat3, Mat4};
pub use vector::{Vec2, Vec3, Vec4};
pub use geometry::{Rect, AABB3D, Sphere, Plane};
pub use random::{rand_int, rand_float, rand_bool, rand_color, rand_vec2, rand_vec3};