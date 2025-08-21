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

use core::f32;
use core::f64;
use super::Rectangle;

/// Box utilities, representing a rectangular area in a 2D plane.
#[derive(Debug, Clone, Copy)]
pub struct Box {
    /// The x-coordinate of the top-left corner of the box.
    pub x: i32,
    /// The y-coordinate of the top-left corner of the box.
    pub y: i32,
    /// The width of the box.
    pub width: i32,
    /// The height of the box.
    pub height: i32,
}

impl Box {
    /// Creates a new `Box` instance.
    ///
    /// # Arguments
    ///
    /// * `x` - The x-coordinate of the top-left corner.
    /// * `y` - The y-coordinate of the top-left corner.
    /// * `width` - The width of the box.
    /// * `height` - The height of the box.
    ///
    /// # Returns
    ///
    /// A new `Box` instance with the specified coordinates and dimensions.
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Creates a new box at origin with given dimensions.
    pub fn from_size(width: i32, height: i32) -> Self {
        Self::new(0, 0, width, height)
    }

    /// Creates a new box from a rectangle.
    pub fn from_rect(rect: &Rectangle) -> Self {
        Self::new(rect.x as i32, rect.y as i32, rect.width as i32, rect.height as i32)
    }

    /// Checks if a given point is inside the box.
    ///
    /// # Arguments
    ///
    /// * `px` - The x-coordinate of the point.
    /// * `py` - The y-coordinate of the point.
    ///
    /// # Returns
    ///
    /// `true` if the point is inside the box, `false` otherwise.
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.width &&
        py >= self.y && py < self.y + self.height
    }

    /// Checks if this box intersects with another box.
    ///
    /// # Arguments
    ///
    /// * `other` - A reference to another `Box` instance.
    ///
    /// # Returns
    ///
    /// `true` if the two boxes intersect, `false` otherwise.
    pub fn intersects(&self, other: &Box) -> bool {
        self.x < other.x + other.width &&
        self.x + self.width > other.x &&
        self.y < other.y + other.height &&
        self.y + self.height > other.y
    }

    /// Computes the union of this box and another box.
    ///
    /// # Arguments
    ///
    /// * `other` - A reference to another `Box` instance.
    ///
    /// # Returns
    ///
    /// A new `Box` instance that represents the union of the two boxes.
    pub fn union(&self, other: &Box) -> Box {
        let x1 = self.x.min(other.x);
        let y1 = self.y.min(other.y);
        let x2 = (self.x + self.width).max(other.x + other.width);
        let y2 = (self.y + self.height).max(other.y + other.height);
        Box::new(x1, y1, x2 - x1, y2 - y1)
    }

    /// Computes the intersection of this box and another box.
    pub fn intersection(&self, other: &Box) -> Option<Box> {
        let x1 = self.x.max(other.x);
        let y1 = self.y.max(other.y);
        let x2 = (self.x + self.width).min(other.x + other.width);
        let y2 = (self.y + self.height).min(other.y + other.height);

        if x1 < x2 && y1 < y2 {
            Some(Box::new(x1, y1, x2 - x1, y2 - y1))
        } else {
            None
        }
    }

    /// Gets the area of the box.
    pub fn area(&self) -> i32 {
        self.width * self.height
    }

    /// Checks if the box is empty.
    pub fn is_empty(&self) -> bool {
        self.width <= 0 || self.height <= 0
    }

    /// Gets the center point of the box.
    pub fn center(&self) -> (i32, i32) {
        (self.x + self.width / 2, self.y + self.height / 2)
    }

    /// Gets the right edge coordinate.
    pub fn right(&self) -> i32 {
        self.x + self.width
    }

    /// Gets the bottom edge coordinate.
    pub fn bottom(&self) -> i32 {
        self.y + self.height
    }

    /// Translates the box by the given delta.
    pub fn translate(&mut self, dx: i32, dy: i32) {
        self.x += dx;
        self.y += dy;
    }

    /// Scales the box by the given factors.
    pub fn scale(&mut self, sx: i32, sy: i32) {
        self.width *= sx;
        self.height *= sy;
    }

    /// Inflates the box by the given amount on all sides.
    pub fn inflate(&mut self, amount: i32) {
        self.x -= amount;
        self.y -= amount;
        self.width += 2 * amount;
        self.height += 2 * amount;
    }

    /// Deflates the box by the given amount on all sides.
    pub fn deflate(&mut self, amount: i32) {
        self.inflate(-amount);
    }

    /// Converts the box to a rectangle.
    pub fn to_rect(&self) -> Rectangle {
        Rectangle::new(self.x, self.y, self.width, self.height)
    }
}

/// Point utilities, representing a point in a 2D plane.
#[derive(Debug, Clone, Copy)]
pub struct Point {
    /// The x-coordinate of the point.
    pub x: f64,
    /// The y-coordinate of the point.
    pub y: f64,
}

impl Point {
    /// Creates a new `Point` instance.
    ///
    /// # Arguments
    ///
    /// * `x` - The x-coordinate of the point.
    /// * `y` - The y-coordinate of the point.
    ///
    /// # Returns
    ///
    /// A new `Point` instance with the specified coordinates.
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Creates a new point at origin.
    pub fn origin() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    /// Sets the coordinates of the point.
    pub fn set(&mut self, x: f64, y: f64) {
        self.x = x;
        self.y = y;
    }

    /// Gets the x-coordinate.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// Gets the y-coordinate.
    pub fn y(&self) -> f64 {
        self.y
    }

    /// Sets the x-coordinate.
    pub fn set_x(&mut self, x: f64) {
        self.x = x;
    }

    /// Sets the y-coordinate.
    pub fn set_y(&mut self, y: f64) {
        self.y = y;
    }

    /// Translates the point by the given delta.
    pub fn translate(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }

    /// Checks if the point is at the origin.
    pub fn is_origin(&self) -> bool {
        self.x == 0.0 && self.y == 0.0
    }

    /// Computes the squared distance to another point (faster, no sqrt).
    pub fn distance_squared_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }

    /// Computes the distance between this point and another point using the Babylonian method.
    ///
    /// # Arguments
    ///
    /// * `other` - A reference to another `Point` instance.
    ///
    /// # Returns
    ///
    /// The distance between the two points.
    pub fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let sum = dx * dx + dy * dy;
        // If the sum is negative (shouldn't happen in theory), return 0.
        if sum < 0.0 {
            0.0
        } else {
            let mut guess = sum / 2.0;
            // Iterate 10 times to approximate the square root.
            for _ in 0..10 {
                guess = (guess + sum / guess) / 2.0;
            }
            guess
        }
    }

    /// Computes the Manhattan distance to another point.
    pub fn manhattan_distance_to(&self, other: &Point) -> f64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    /// Creates a vector from this point to another point.
    pub fn vector_to(&self, other: &Point) -> (f64, f64) {
        (other.x - self.x, other.y - self.y)
    }

    /// Scales the point coordinates.
    pub fn scale(&mut self, factor: f64) {
        self.x *= factor;
        self.y *= factor;
    }

    /// Checks if this point is equal to another within epsilon.
    pub fn equals(&self, other: &Point, epsilon: f64) -> bool {
        (self.x - other.x).abs() < epsilon && (self.y - other.y).abs() < epsilon
    }

    /// Converts the point to a tuple.
    pub fn to_tuple(&self) -> (f64, f64) {
        (self.x, self.y)
    }

    /// Creates a point from a tuple.
    pub fn from_tuple((x, y): (f64, f64)) -> Self {
        Self { x, y }
    }
}

/// Size utilities, representing the dimensions of a 2D object.
#[derive(Debug, Clone, Copy)]
pub struct Size {
    /// The width of the object.
    pub width: i32,
    /// The height of the object.
    pub height: i32,
}

impl Size {
    /// Creates a new `Size` instance.
    ///
    /// # Arguments
    ///
    /// * `width` - The width of the object.
    /// * `height` - The height of the object.
    ///
    /// # Returns
    ///
    /// A new `Size` instance with the specified dimensions.
    pub fn new(width: i32, height: i32) -> Self {
        Self { width, height }
    }

    /// Creates a square size.
    pub fn square(size: i32) -> Self {
        Self::new(size, size)
    }

    /// Gets the width.
    pub fn width(&self) -> i32 {
        self.width
    }

    /// Gets the height.
    pub fn height(&self) -> i32 {
        self.height
    }

    /// Sets the width.
    pub fn set_width(&mut self, width: i32) {
        self.width = width;
    }

    /// Sets the height.
    pub fn set_height(&mut self, height: i32) {
        self.height = height;
    }

    /// Computes the area of the object.
    ///
    /// # Returns
    ///
    /// The area of the object, calculated as width * height.
    pub fn area(&self) -> i32 {
        self.width * self.height
    }

    /// Checks if the size is empty.
    ///
    /// A size is considered empty if its width or height is less than or equal to 0.
    ///
    /// # Returns
    ///
    /// `true` if the size is empty, `false` otherwise.
    pub fn is_empty(&self) -> bool {
        self.width <= 0 || self.height <= 0
    }

    /// Checks if the size is square.
    pub fn is_square(&self) -> bool {
        self.width == self.height
    }

    /// Gets the aspect ratio.
    pub fn aspect_ratio(&self) -> f64 {
        if self.height == 0 {
            0.0
        } else {
            self.width as f64 / self.height as f64
        }
    }

    /// Scales the size by the given factor.
    pub fn scale(&mut self, factor: i32) {
        self.width *= factor;
        self.height *= factor;
    }

    /// Scales the size by the given factors.
    pub fn scale_xy(&mut self, sx: i32, sy: i32) {
        self.width *= sx;
        self.height *= sy;
    }

    /// Checks if this size contains another size.
    pub fn contains(&self, other: &Size) -> bool {
        self.width >= other.width && self.height >= other.height
    }

    /// Gets the perimeter.
    pub fn perimeter(&self) -> i32 {
        2 * (self.width + self.height)
    }

    /// Gets the maximum dimension.
    pub fn max_dimension(&self) -> i32 {
        self.width.max(self.height)
    }

    /// Gets the minimum dimension.
    pub fn min_dimension(&self) -> i32 {
        self.width.min(self.height)
    }

    /// Creates a size from a tuple.
    pub fn from_tuple((width, height): (i32, i32)) -> Self {
        Self { width, height }
    }

    /// Converts the size to a tuple.
    pub fn to_tuple(&self) -> (i32, i32) {
        (self.width, self.height)
    }
}

/// Transform utilities, representing a 2D transformation matrix.
#[derive(Debug, Clone, Copy)]
pub struct Transform {
    /// A 3x3 matrix representing the transformation.
    pub matrix: [[f32; 3]; 3],
}

impl Transform {
    /// Creates an identity transformation matrix.
    ///
    /// The identity matrix represents no transformation.
    ///
    /// # Returns
    ///
    /// A new `Transform` instance with the identity matrix.
    pub fn identity() -> Self {
        Self {
            matrix: [
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
            ],
        }
    }

    /// Creates a translation transformation matrix.
    ///
    /// # Arguments
    ///
    /// * `x` - The translation along the x-axis.
    /// * `y` - The translation along the y-axis.
    ///
    /// # Returns
    ///
    /// A new `Transform` instance with the translation matrix.
    pub fn translate(x: f32, y: f32) -> Self {
        Self {
            matrix: [
                [1.0, 0.0, x],
                [0.0, 1.0, y],
                [0.0, 0.0, 1.0],
            ],
        }
    }

    /// Creates a scaling transformation matrix.
    ///
    /// # Arguments
    ///
    /// * `sx` - The scaling factor along the x-axis.
    /// * `sy` - The scaling factor along the y-axis.
    ///
    /// # Returns
    ///
    /// A new `Transform` instance with the scaling matrix.
    pub fn scale(sx: f32, sy: f32) -> Self {
        Self {
            matrix: [
                [sx, 0.0, 0.0],
                [0.0, sy, 0.0],
                [0.0, 0.0, 1.0],
            ],
        }
    }

    /// Creates a rotation transformation matrix using Taylor series approximation for cos and sin.
    ///
    /// # Arguments
    ///
    /// * `angle` - The rotation angle in radians.
    ///
    /// # Returns
    ///
    /// A new `Transform` instance with the rotation matrix.
    pub fn rotate(angle: f32) -> Self {
        // Use Taylor series to approximate cos and sin.
        let angle = angle % (2.0 * 3.141592653589793);
        let cos = 1.0 - angle * angle / 2.0 + angle * angle * angle * angle / 24.0;
        let sin = angle - angle * angle * angle / 6.0 + angle * angle * angle * angle * angle / 120.0;
        Self {
            matrix: [
                [cos, -sin, 0.0],
                [sin, cos, 0.0],
                [0.0, 0.0, 1.0],
            ],
        }
    }

    /// Multiplies this transformation matrix with another transformation matrix.
    ///
    /// # Arguments
    ///
    /// * `other` - A reference to another `Transform` instance.
    ///
    /// # Returns
    ///
    /// A new `Transform` instance representing the result of the matrix multiplication.
    pub fn multiply(&self, other: &Transform) -> Transform {
        let mut result = Transform::identity();
        for i in 0..3 {
            for j in 0..3 {
                result.matrix[i][j] = 0.0;
                for k in 0..3 {
                    result.matrix[i][j] += self.matrix[i][k] * other.matrix[k][j];
                }
            }
        }
        result
    }
}



/// Addon system for extending objects.
pub struct Addon {
    /// The owner of the addon.
    pub owner: u32,
    /// A pointer to the addon data.
    pub data: *mut u8,
}

impl Addon {
    /// Creates a new `Addon` instance.
    ///
    /// # Arguments
    ///
    /// * `owner` - The owner of the addon.
    /// * `data` - A pointer to the addon data.
    ///
    /// # Returns
    ///
    /// A new `Addon` instance with the specified owner and data.
    pub fn new(owner: u32, data: *mut u8) -> Self {
        Self { owner, data }
    }
}

/// Log utilities, representing different log levels.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub enum LogLevel {
    /// No logging.
    Silent = 0,
    /// Error level logging.
    Error = 1,
    /// Info level logging.
    Info = 2,
    /// Debug level logging.
    Debug = 3,
    /// General log level.
    Log = 4,
}

impl LogLevel {
    /// Logs a message at the current log level.
    ///
    /// # Arguments
    ///
    /// * `message` - The message to be logged.
    pub fn log(&self, message: &str) {
        match self {
            LogLevel::Error => println!("[ERROR] {}", message),
            LogLevel::Info => println!("[INFO] {}", message),
            LogLevel::Debug => println!("[DEBUG] {}", message),
            LogLevel::Log => println!("[LOG] {}", message),
            LogLevel::Silent => {},
        }
    }
}

/// Time utilities, representing a point in time with seconds and nanoseconds.
#[derive(Debug, Clone, Copy)]
pub struct Timespec {
    /// The number of seconds.
    pub tv_sec: i64,
    /// The number of nanoseconds.
    pub tv_nsec: i64,
}

impl Timespec {
    /// Creates a new `Timespec` instance.
    ///
    /// # Arguments
    ///
    /// * `tv_sec` - The number of seconds.
    /// * `tv_nsec` - The number of nanoseconds.
    ///
    /// # Returns
    ///
    /// A new `Timespec` instance with the specified seconds and nanoseconds.
    pub fn new(tv_sec: i64, tv_nsec: i64) -> Self {
        Self { tv_sec, tv_nsec }
    }

    /// Creates a `Timespec` instance representing zero time.
    ///
    /// # Returns
    ///
    /// A new `Timespec` instance with both seconds and nanoseconds set to 0.
    pub fn zero() -> Self {
        Self { tv_sec: 0, tv_nsec: 0 }
    }

    /// Checks if the `Timespec` instance represents zero time.
    ///
    /// # Returns
    ///
    /// `true` if both seconds and nanoseconds are 0, `false` otherwise.
    pub fn is_zero(&self) -> bool {
        self.tv_sec == 0 && self.tv_nsec == 0
    }
}