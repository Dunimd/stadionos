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

pub mod macros;
pub mod helpers;

pub struct RingBuffer<'a, T> {
	buffer: &'a mut [T],
	head: usize,
	tail: usize,
	len: usize,
}

impl<'a, T: Copy> RingBuffer<'a, T> {
	pub fn new(storage: &'a mut [T]) -> Self {
		Self { buffer: storage, head: 0, tail: 0, len: 0 }
	}

	pub fn capacity(&self) -> usize { self.buffer.len() }
	pub fn len(&self) -> usize { self.len }
	pub fn is_empty(&self) -> bool { self.len == 0 }
	pub fn is_full(&self) -> bool { self.len == self.buffer.len() }

	pub fn push(&mut self, value: T) -> Result<(), ()> {
		if self.is_full() { return Err(()); }
		self.buffer[self.head] = value;
		self.head = (self.head + 1) % self.buffer.len();
		self.len += 1;
		Ok(())
	}

	pub fn pop(&mut self) -> Option<T> {
		if self.is_empty() { return None; }
		let v = self.buffer[self.tail];
		self.tail = (self.tail + 1) % self.buffer.len();
		self.len -= 1;
		Some(v)
	}
}