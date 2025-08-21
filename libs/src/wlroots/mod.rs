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

use crate::alloc::vec::Vec;
use crate::alloc::string::{String, ToString};
use crate::alloc::sync::Arc;
use core::sync::atomic::{AtomicBool, Ordering};



pub mod backend;
pub mod protocol;
pub mod types;
pub mod util;
pub mod render;
pub mod compositor;

// Re-export compositor types
pub use self::compositor::{Compositor, CompositorConfig, CompositorInfo};

/// Surface state tracking.
/// 
/// This struct holds the state information of a surface, including buffer, damage region,
/// and other rendering-related properties.
#[derive(Debug, Clone)]
pub struct SurfaceState {
    /// The buffer associated with the surface.
    pub buffer: Option<Buffer>,
    /// The damaged region of the surface.
    pub damage: Region,
    /// The opaque region of the surface.
    pub opaque: Region,
    /// The input region of the surface.
    pub input: Region,
    /// The transform applied to the surface.
    pub transform: Transform,
    /// The scale factor of the surface.
    pub scale: i32,
    /// The width of the surface.
    pub width: i32,
    /// The height of the surface.
    pub height: i32,
    /// The frame callbacks associated with the surface.
    pub frame_callbacks: Vec<Callback>,
}

/// Implements the `Default` trait for `SurfaceState`.
/// 
/// Returns a new `SurfaceState` with default values.
impl Default for SurfaceState {
    fn default() -> Self {
        Self {
            buffer: None,
            damage: Region::new(),
            opaque: Region::new(),
            input: Region::new(),
            transform: Transform::Normal,
            scale: 1,
            width: 0,
            height: 0,
            frame_callbacks: Vec::new(),
        }
    }
}

/// Surface role definition.
/// 
/// This struct defines the role of a surface, including callback functions for various events.
#[derive(Debug)]
pub struct SurfaceRole {
    /// The name of the surface role.
    pub name: &'static str,
    /// Indicates whether the surface has no object.
    pub no_object: bool,
    /// The callback function to be called when the client commits the surface.
    pub client_commit: Option<fn(&mut Surface)>,
    /// The callback function to be called when the surface is committed.
    pub commit: Option<fn(&mut Surface)>,
    /// The callback function to be called when the surface is mapped.
    pub map: Option<fn(&mut Surface)>,
    /// The callback function to be called when the surface is unmapped.
    pub unmap: Option<fn(&mut Surface)>,
    /// The callback function to be called when the surface is destroyed.
    pub destroy: Option<fn(&mut Surface)>,
}

/// Core surface.
/// 
/// This struct represents the core surface, containing its state, pending state,
/// mapping status, role, and associated outputs.
#[derive(Debug, Clone)]
pub struct Surface {
    /// The current state of the surface.
    pub state: SurfaceState,
    /// The pending state of the surface.
    pub pending: SurfaceState,
    /// Indicates whether the surface is mapped.
    pub mapped: bool,
    /// The role of the surface.
    pub role: Option<&'static SurfaceRole>,
    /// The outputs associated with the surface.
    pub outputs: Vec<String>,
}

impl Surface {
    /// Creates a new `Surface` with default values.
    /// 
    /// # Returns
    /// A new `Surface` instance with default values.
    pub fn new() -> Self {
        Self {
            state: SurfaceState::default(),
            pending: SurfaceState::default(),
            mapped: false,
            role: None,
            outputs: Vec::new(),
        }
    }

    /// Commits the pending state to the current state of the surface.
    /// 
    /// If the surface has a role and a commit callback, it will be called.
    /// If the surface is not mapped and has a map callback, it will be called after committing.
    pub fn commit(&mut self) {
        if let Some(role) = self.role {
            if let Some(commit_fn) = role.commit {
                commit_fn(self);
            }
        }
        
        self.state = self.pending.clone();
        self.pending = SurfaceState::default();
        
        if !self.mapped {
            self.mapped = true;
            if let Some(role) = self.role {
                if let Some(map_fn) = role.map {
                    map_fn(self);
                }
            }
        }
    }

    /// Sets the role of the surface.
    /// 
    /// # Arguments
    /// * `role` - The surface role to set.
    pub fn set_role(&mut self, role: &'static SurfaceRole) {
        self.role = Some(role);
    }

    /// Clears the role of the surface.
    pub fn clear_role(&mut self) {
        self.role = None;
        self.mapped = false;
    }

    /// Adds an output to the surface's associated outputs.
    /// 
    /// # Arguments
    /// * `output_name` - The name of the output to add.
    pub fn add_output(&mut self, output_name: &str) {
        if !self.outputs.contains(&output_name.to_string()) {
            self.outputs.push(output_name.to_string());
        }
    }

    /// Removes an output from the surface's associated outputs.
    /// 
    /// # Arguments
    /// * `output_name` - The name of the output to remove.
    pub fn remove_output(&mut self, output_name: &str) {
        self.outputs.retain(|name| name != output_name);
    }

    /// Checks if the surface has a specific role.
    /// 
    /// # Arguments
    /// * `role_name` - The name of the role to check.
    /// 
    /// # Returns
    /// `true` if the surface has the specified role, `false` otherwise.
    pub fn has_role(&self, role_name: &str) -> bool {
        self.role.map_or(false, |role| role.name == role_name)
    }

    /// Gets the surface dimensions.
    /// 
    /// # Returns
    /// A tuple containing the width and height of the surface.
    pub fn dimensions(&self) -> (i32, i32) {
        (self.state.width, self.state.height)
    }

    /// Checks if the surface is visible.
    /// 
    /// # Returns
    /// `true` if the surface is mapped and has a buffer, `false` otherwise.
    pub fn is_visible(&self) -> bool {
        self.mapped && self.state.buffer.is_some() && self.state.width > 0 && self.state.height > 0
    }

    /// Damages the entire surface.
    pub fn damage_whole(&mut self) {
        self.pending.damage.add_rect(0, 0, self.state.width, self.state.height);
    }

    /// Damages a specific region of the surface.
    /// 
    /// # Arguments
    /// * `x` - The x-coordinate of the damaged region.
    /// * `y` - The y-coordinate of the damaged region.
    /// * `width` - The width of the damaged region.
    /// * `height` - The height of the damaged region.
    pub fn damage_region(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.pending.damage.add_rect(x, y, width, height);
    }

    /// Sets the buffer for the surface.
    /// 
    /// # Arguments
    /// * `buffer` - The buffer to set.
    pub fn set_buffer(&mut self, buffer: Option<Buffer>) {
        self.pending.buffer = buffer;
        if let Some(ref buf) = self.pending.buffer {
            self.pending.width = buf.width;
            self.pending.height = buf.height;
        }
    }

    /// Sets the scale factor for the surface.
    /// 
    /// # Arguments
    /// * `scale` - The scale factor to set.
    pub fn set_scale(&mut self, scale: i32) {
        self.pending.scale = scale.max(1);
    }

    /// Sets the transform for the surface.
    /// 
    /// # Arguments
    /// * `transform` - The transform to set.
    pub fn set_transform(&mut self, transform: Transform) {
        self.pending.transform = transform;
    }
}

/// Output mode information.
/// 
/// This struct holds the information about an output mode, including resolution, refresh rate,
/// and whether it is the preferred mode.
#[derive(Debug, Clone, Copy)]
pub struct OutputMode {
    /// The width of the output mode.
    pub width: i32,
    /// The height of the output mode.
    pub height: i32,
    /// The refresh rate of the output mode in millihertz.
    pub refresh: i32, // mHz
    /// Indicates whether this is the preferred output mode.
    pub preferred: bool,
}

#[derive(Debug, Clone)]
pub struct OutputEvents {
    pub damage: Option<fn(&Output, &Region)>,
    pub frame: Option<fn(&Output)>,
}

impl Default for OutputEvents {
    fn default() -> Self {
        Self { damage: None, frame: None }
    }
}

#[derive(Debug, Clone)]
pub struct OutputState {
    pub enabled: bool,
    pub scale: f32,
    pub transform: Transform,
    pub adaptive_sync: bool,
    pub pending_damage: Region,
    pub pending_buffer: Option<Buffer>,
}

impl Default for OutputState {
    fn default() -> Self {
        Self {
            enabled: false,
            scale: 1.0,
            transform: Transform::Normal,
            adaptive_sync: false,
            pending_damage: Region::new(),
            pending_buffer: None,
        }
    }
}

/// Core output.
/// 
/// This struct represents the core output, containing its name, description, supported modes,
/// and current state.
#[derive(Debug)]
pub struct Output {
    /// The name of the output.
    pub name: String,
    /// The description of the output.
    pub description: Option<String>,
    /// The manufacturer of the output.
    pub make: Option<String>,
    /// The model of the output.
    pub model: Option<String>,
    /// The serial number of the output.
    pub serial: Option<String>,
    /// The supported output modes.
    pub modes: Vec<OutputMode>,
    /// The current output mode.
    pub current_mode: Option<OutputMode>,
    /// The current width of the output.
    pub width: i32,
    /// The current height of the output.
    pub height: i32,
    /// The current refresh rate of the output in millihertz.
    pub refresh: i32,
    /// The current state of the output.
    pub state: OutputState,
    /// Indicates whether the output needs a new frame.
    pub needs_frame: bool,
    /// Indicates whether a frame is pending for the output.
    pub frame_pending: bool,
    pub events: OutputEvents,
    /// Active gamma LUT size (entries)
    pub gamma_size: u32,
    /// Active gamma LUT
    pub active_gamma: Option<Vec<u16>>,
    /// Pending gamma LUT for next commit
    pub pending_gamma: Option<Vec<u16>>,
    /// Cursor state with float scale
    pub cursor: CursorState,
    /// Present feedback info
    pub present: PresentFeedback,
}

impl Output {
    /// Creates a new `Output` with the given name.
    /// 
    /// # Arguments
    /// * `name` - The name of the output.
    /// 
    /// # Returns
    /// A new `Output` instance with the given name and default values.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            description: None,
            make: None,
            model: None,
            serial: None,
            modes: Vec::new(),
            current_mode: None,
            width: 0,
            height: 0,
            refresh: 0,
            state: OutputState::default(),
            needs_frame: false,
            frame_pending: false,
            events: OutputEvents::default(),
            gamma_size: 0,
            active_gamma: None,
            pending_gamma: None,
            cursor: CursorState::default(),
            present: PresentFeedback::default(),
        }
    }

    /// Adds a new output mode to the output.
    /// 
    /// # Arguments
    /// * `mode` - The output mode to add.
    pub fn add_mode(&mut self, mode: OutputMode) {
        self.modes.push(mode);
    }

    /// Sets the current output mode.
    /// 
    /// Updates the width, height, and refresh rate of the output to match the given mode.
    /// 
    /// # Arguments
    /// * `mode` - The output mode to set as the current mode.
    pub fn set_mode(&mut self, mode: OutputMode) {
        self.current_mode = Some(mode);
        self.width = mode.width;
        self.height = mode.height;
        self.refresh = mode.refresh;
    }

    /// Enables the output.
    pub fn enable(&mut self) {
        self.state.enabled = true;
    }

    /// Disables the output.
    pub fn disable(&mut self) {
        self.state.enabled = false;
    }

    /// Checks if the output is enabled.
    /// 
    /// # Returns
    /// `true` if the output is enabled, `false` otherwise.
    pub fn is_enabled(&self) -> bool {
        self.state.enabled
    }

    /// Sets the scale factor for the output.
    /// 
    /// # Arguments
    /// * `scale` - The scale factor to set.
    pub fn set_scale(&mut self, scale: f32) {
        self.state.scale = scale.max(1.0);
    }

    /// Gets the scale factor of the output.
    /// 
    /// # Returns
    /// The scale factor of the output.
    pub fn scale(&self) -> f32 {
        self.state.scale
    }

    /// Sets the transform for the output.
    /// 
    /// # Arguments
    /// * `transform` - The transform to set.
    pub fn set_transform(&mut self, transform: Transform) {
        self.state.transform = transform;
    }

    /// Gets the transform of the output.
    /// 
    /// # Returns
    /// The transform of the output.
    pub fn transform(&self) -> Transform {
        self.state.transform
    }

    /// Enables adaptive sync for the output.
    pub fn enable_adaptive_sync(&mut self) {
        self.state.adaptive_sync = true;
    }

    /// Disables adaptive sync for the output.
    pub fn disable_adaptive_sync(&mut self) {
        self.state.adaptive_sync = false;
    }

    /// Checks if adaptive sync is enabled for the output.
    /// 
    /// # Returns
    /// `true` if adaptive sync is enabled, `false` otherwise.
    pub fn has_adaptive_sync(&self) -> bool {
        self.state.adaptive_sync
    }

    /// Damages the entire output.
    pub fn damage_whole(&mut self) {
        self.state.damage.add_rect(0, 0, self.width, self.height);
    }

    /// Damages a specific region of the output.
    /// 
    /// # Arguments
    /// * `x` - The x-coordinate of the damaged region.
    /// * `y` - The y-coordinate of the damaged region.
    /// * `width` - The width of the damaged region.
    /// * `height` - The height of the damaged region.
    pub fn damage_region(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.state.damage.add_rect(x, y, width, height);
    }

    /// Sets the buffer for the output.
    /// 
    /// # Arguments
    /// * `buffer` - The buffer to set.
    pub fn set_buffer(&mut self, buffer: Option<Buffer>) {
        self.state.buffer = buffer;
    }

    /// Gets the current buffer of the output.
    /// 
    /// # Returns
    /// A reference to the current buffer, or `None` if no buffer is set.
    pub fn buffer(&self) -> Option<&Buffer> {
        self.state.buffer.as_ref()
    }

    /// Gets the preferred mode of the output.
    /// 
    /// # Returns
    /// The preferred output mode, or `None` if no modes are available.
    pub fn preferred_mode(&self) -> Option<OutputMode> {
        self.modes.iter().find(|mode| mode.preferred).copied()
    }

    /// Gets the current resolution of the output.
    /// 
    /// # Returns
    /// A tuple containing the width and height of the output.
    pub fn resolution(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    /// Checks if the output has a valid mode set.
    /// 
    /// # Returns
    /// `true` if a current mode is set, `false` otherwise.
    pub fn has_mode(&self) -> bool {
        self.current_mode.is_some()
    }

    /// Marks the output as needing a new frame.
    pub fn schedule_frame(&mut self) {
        self.needs_frame = true;
    }

    /// Clears the frame pending flag.
    pub fn clear_frame_pending(&mut self) {
        self.frame_pending = false;
    }

    /// Sets the frame pending flag.
    pub fn set_frame_pending(&mut self) {
        self.frame_pending = true;
    }

    /// Clears the needs frame flag.
    pub fn clear_needs_frame(&mut self) {
        self.needs_frame = false;
    }

    /// Gets the physical size of the output in millimeters.
    /// 
    /// # Returns
    /// A tuple containing the width and height in millimeters.
    pub fn physical_size(&self) -> (i32, i32) {
        // Default implementation assumes 96 DPI
        let dpi = 96.0;
        let width_mm = (self.width as f32 / dpi * 25.4) as i32;
        let height_mm = (self.height as f32 / dpi * 25.4) as i32;
        (width_mm, height_mm)
    }

    /// Configure gamma LUT size (must match pending LUT length on commit)
    pub fn set_gamma_size(&mut self, size: u32) { self.gamma_size = size; }

    /// Stage a gamma LUT for next commit
    pub fn set_gamma_lut_pending(&mut self, lut: Vec<u16>) -> bool {
        if self.gamma_size == 0 || lut.len() as u32 != self.gamma_size { return false; }
        self.pending_gamma = Some(lut);
        true
    }

    /// Access active gamma LUT
    pub fn gamma_lut(&self) -> Option<&[u16]> { self.active_gamma.as_deref() }

    /// Cursor APIs (float scale per 0.19 expectations)
    pub fn set_cursor_scale(&mut self, scale: f32) { self.cursor.scale = if scale > 0.0 { scale } else { 1.0 }; }
    pub fn set_cursor_position(&mut self, x: f32, y: f32) { self.cursor.x = x; self.cursor.y = y; }
    pub fn show_cursor(&mut self) { self.cursor.visible = true; }
    pub fn hide_cursor(&mut self) { self.cursor.visible = false; }

    /// Present feedback getters
    pub fn frame_sequence(&self) -> u64 { self.present.frame_seq }
    pub fn last_present_time_ns(&self) -> u64 { self.present.last_present_ns }

    /// Test whether the current pending state can be committed (wlroots 0.19 style)
    pub fn test(&self) -> bool {
        // Minimal rules: must be enabled and have a mode; if buffer set, it must be valid
        if !self.state.enabled || self.current_mode.is_none() {
            return false;
        }
        if let Some(ref buf) = self.state.pending_buffer {
            if !buf.is_valid() { return false; }
        }
        if let Some(ref lut) = self.pending_gamma {
            if self.gamma_size == 0 || lut.len() as u32 != self.gamma_size { return false; }
        }
        true
    }

    /// Commit the pending state to the output (wlroots 0.19 style)
    pub fn commit(&mut self) -> bool {
        if !self.test() { return false; }
        // Emit damage event before applying
        if let Some(cb) = self.events.damage { cb(self, &self.state.pending_damage); }
        // Apply buffer (no real scanout here)
        if let Some(_buf) = self.state.pending_buffer.take() {
            // Present would happen here
        }
        // Apply gamma
        if let Some(lut) = self.pending_gamma.take() { self.active_gamma = Some(lut); }
        // Clear pending damage
        self.state.pending_damage.clear();
        // Update present feedback (simulate monotonic advance)
        self.present.frame_seq = self.present.frame_seq.wrapping_add(1);
        self.present.last_present_ns = self.present.last_present_ns.saturating_add(16_666_667);
        // Mark frame done
        self.frame_pending = false;
        if let Some(cb) = self.events.frame { cb(self); }
        true
    }

    /// Schedule damage to be applied on next commit
    pub fn damage_region(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.state.pending_damage.add_rect(x, y, width, height);
    }

    /// Queue a buffer for next commit
    pub fn set_buffer(&mut self, buffer: Option<Buffer>) {
        self.state.pending_buffer = buffer;
    }
}

/// Buffer abstraction.
/// 
/// This struct represents a buffer, containing its dimensions, format, and data pointer.
#[derive(Debug, Clone)]
pub struct Buffer {
    /// The width of the buffer.
    pub width: i32,
    /// The height of the buffer.
    pub height: i32,
    /// The format of the buffer.
    pub format: u32,
    /// A pointer to the buffer data.
    pub data: *mut u8,
    /// The size of the buffer data in bytes.
    pub size: usize,
    /// Optional DMABUF metadata when imported from dmabuf
    pub dmabuf: Option<DmabufMeta>,
    /// Lock count for readers of the buffer (lock/unlock semantics)
    lock_count: core::cell::Cell<u32>,
}

impl Buffer {
    /// Creates a new `Buffer` with the given parameters.
    /// 
    /// # Arguments
    /// * `width` - The width of the buffer.
    /// * `height` - The height of the buffer.
    /// * `format` - The format of the buffer.
    /// * `data` - A pointer to the buffer data.
    /// * `size` - The size of the buffer data in bytes.
    /// 
    /// # Returns
    /// A new `Buffer` instance with the given parameters.
    pub fn new(width: i32, height: i32, format: u32, data: *mut u8, size: usize) -> Self {
        Self {
            width,
            height,
            format,
            data,
            size,
            dmabuf: None,
            lock_count: core::cell::Cell::new(0),
        }
    }

    /// Construct a buffer from DMABUF metadata (no direct CPU pointer)
    pub fn from_dmabuf(meta: DmabufMeta) -> Self {
        Self {
            width: meta.width,
            height: meta.height,
            format: meta.fourcc,
            data: core::ptr::null_mut(),
            size: 0,
            dmabuf: Some(meta),
            lock_count: core::cell::Cell::new(0),
        }
    }

    /// Returns true if this buffer originates from DMABUF
    pub fn is_dmabuf(&self) -> bool { self.dmabuf.is_some() }

    /// Locks the buffer for reading (increments lock counter)
    pub fn lock(&self) { let c = self.lock_count.get(); self.lock_count.set(c.saturating_add(1)); }

    /// Unlocks the buffer (decrements lock counter)
    pub fn unlock(&self) { let c = self.lock_count.get(); self.lock_count.set(c.saturating_sub(1)); }

    /// Current lock count
    pub fn lock_count(&self) -> u32 { self.lock_count.get() }

    /// Gets the pixel format of the buffer.
    /// 
    /// # Returns
    /// The pixel format as a string.
    pub fn format_name(&self) -> &'static str {
        match self.format {
            0x34325241 => "RGBA8888",
            0x34324142 => "BGRA8888",
            0x34324752 => "RGB888",
            0x36314752 => "RGB565",
            0x20203841 => "A8",
            0x2020384C => "L8",
            _ => "Unknown",
        }
    }

    /// Calculates the stride (bytes per row) of the buffer.
    /// 
    /// # Returns
    /// The stride in bytes.
    pub fn stride(&self) -> usize {
        let bpp = match self.format {
            0x34325241 | 0x34324142 => 4, // RGBA8888, BGRA8888
            0x34324752 => 3,             // RGB888
            0x36314752 => 2,             // RGB565
            0x20203841 | 0x2020384C => 1, // A8, L8
            _ => 4,
        };
        (self.width as usize * bpp + 3) & !3 // Align to 4 bytes
    }

    /// Calculates the total size needed for the buffer.
    /// 
    /// # Returns
    /// The total size in bytes.
    pub fn calculate_size(&self) -> usize {
        self.stride() * self.height as usize
    }

    /// Checks if the buffer is valid.
    /// 
    /// # Returns
    /// `true` if the buffer dimensions and data are valid, `false` otherwise.
    pub fn is_valid(&self) -> bool {
        self.width > 0 && self.height > 0 && !self.data.is_null() && self.size > 0
    }

    /// Gets a pointer to a specific pixel in the buffer.
    /// 
    /// # Arguments
    /// * `x` - The x-coordinate of the pixel.
    /// * `y` - The y-coordinate of the pixel.
    /// 
    /// # Returns
    /// A pointer to the pixel data, or `null` if out of bounds.
    pub fn pixel_at(&self, x: i32, y: i32) -> *mut u8 {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return core::ptr::null_mut();
        }
        let stride = self.stride();
        unsafe { self.data.add(y as usize * stride + (x as usize * 4)) }
    }

    /// Clears the buffer with a specific color.
    /// 
    /// # Arguments
    /// * `color` - The color to clear with (RGBA format).
    pub fn clear(&mut self, color: [u8; 4]) {
        if !self.is_valid() {
            return;
        }
        let stride = self.stride();
        let row_size = (self.width as usize * 4).min(stride);
        
        unsafe {
            for y in 0..self.height {
                let row_ptr = self.data.add(y as usize * stride);
                for x in 0..row_size / 4 {
                    let pixel_ptr = row_ptr.add(x * 4);
                    core::ptr::write(pixel_ptr, color[0]);
                    core::ptr::write(pixel_ptr.add(1), color[1]);
                    core::ptr::write(pixel_ptr.add(2), color[2]);
                    core::ptr::write(pixel_ptr.add(3), color[3]);
                }
            }
        }
    }

    /// Copies data from another buffer.
    /// 
    /// # Arguments
    /// * `src` - The source buffer.
    /// * `src_x` - The x-coordinate in the source buffer.
    /// * `src_y` - The y-coordinate in the source buffer.
    /// * `dst_x` - The x-coordinate in the destination buffer.
    /// * `dst_y` - The y-coordinate in the destination buffer.
    /// * `width` - The width of the region to copy.
    /// * `height` - The height of the region to copy.
    /// 
    /// # Returns
    /// `true` if the copy was successful, `false` otherwise.
    pub fn copy_from(&mut self, src: &Buffer, src_x: i32, src_y: i32, dst_x: i32, dst_y: i32, width: i32, height: i32) -> bool {
        if !self.is_valid() || !src.is_valid() {
            return false;
        }

        let src_stride = src.stride();
        let dst_stride = self.stride();
        let bpp = 4; // Assuming RGBA format

        // Clamp coordinates to valid ranges
        let src_x = src_x.max(0).min(src.width - 1);
        let src_y = src_y.max(0).min(src.height - 1);
        let dst_x = dst_x.max(0).min(self.width - 1);
        let dst_y = dst_y.max(0).min(self.height - 1);
        let width = width.min(src.width - src_x).min(self.width - dst_x);
        let height = height.min(src.height - src_y).min(self.height - dst_y);

        if width <= 0 || height <= 0 {
            return false;
        }

        unsafe {
            for y in 0..height {
                let src_row = src.data.add((src_y + y) as usize * src_stride + (src_x as usize * bpp));
                let dst_row = self.data.add((dst_y + y) as usize * dst_stride + (dst_x as usize * bpp));
                core::ptr::copy_nonoverlapping(src_row, dst_row, (width as usize * bpp).min(dst_stride));
            }
        }

        true
    }
}

/// Region for damage tracking.
/// 
/// This struct represents a region composed of rectangles, used for tracking damaged areas.
#[derive(Debug, Clone)]
pub struct Region {
    /// The rectangles that make up the region.
    pub rectangles: Vec<Rectangle>,
}

impl Region {
    /// Creates a new empty `Region`.
    /// 
    /// # Returns
    /// A new `Region` instance with an empty list of rectangles.
    pub fn new() -> Self {
        Self {
            rectangles: Vec::new(),
        }
    }

    /// Adds a new rectangle to the region.
    /// 
    /// # Arguments
    /// * `x` - The x-coordinate of the rectangle.
    /// * `y` - The y-coordinate of the rectangle.
    /// * `width` - The width of the rectangle.
    /// * `height` - The height of the rectangle.
    pub fn add_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.rectangles.push(Rectangle { x, y, width, height });
    }

    /// Clears all rectangles from the region.
    pub fn clear(&mut self) {
        self.rectangles.clear();
    }

    /// Checks if the region is empty.
    /// 
    /// # Returns
    /// `true` if the region contains no rectangles, `false` otherwise.
    pub fn is_empty(&self) -> bool {
        self.rectangles.is_empty()
    }

    /// Gets the bounding box of the region.
    /// 
    /// # Returns
    /// The bounding rectangle that contains all rectangles in the region.
    pub fn bounding_box(&self) -> Rectangle {
        if self.rectangles.is_empty() {
            return Rectangle { x: 0, y: 0, width: 0, height: 0 };
        }

        let mut min_x = i32::MAX;
        let mut min_y = i32::MAX;
        let mut max_x = i32::MIN;
        let mut max_y = i32::MIN;

        for rect in &self.rectangles {
            min_x = min_x.min(rect.x);
            min_y = min_y.min(rect.y);
            max_x = max_x.max(rect.x + rect.width);
            max_y = max_y.max(rect.y + rect.height);
        }

        Rectangle {
            x: min_x,
            y: min_y,
            width: max_x - min_x,
            height: max_y - min_y,
        }
    }

    /// Calculates the area of the region.
    /// 
    /// # Returns
    /// The total area covered by all rectangles in the region.
    pub fn area(&self) -> i32 {
        self.rectangles.iter().map(|rect| rect.width * rect.height).sum()
    }

    /// Checks if a point is within the region.
    /// 
    /// # Arguments
    /// * `x` - The x-coordinate of the point.
    /// * `y` - The y-coordinate of the point.
    /// 
    /// # Returns
    /// `true` if the point is within any rectangle in the region, `false` otherwise.
    pub fn contains_point(&self, x: i32, y: i32) -> bool {
        self.rectangles.iter().any(|rect| {
            x >= rect.x && x < rect.x + rect.width &&
            y >= rect.y && y < rect.y + rect.height
        })
    }

    /// Checks if this region intersects with another rectangle.
    /// 
    /// # Arguments
    /// * `rect` - The rectangle to check intersection with.
    /// 
    /// # Returns
    /// `true` if the region intersects with the rectangle, `false` otherwise.
    pub fn intersects(&self, rect: &Rectangle) -> bool {
        self.rectangles.iter().any(|r| {
            r.x < rect.x + rect.width &&
            r.x + r.width > rect.x &&
            r.y < rect.y + rect.height &&
            r.y + r.height > rect.y
        })
    }

    /// Translates all rectangles in the region by the given offset.
    /// 
    /// # Arguments
    /// * `dx` - The x offset to translate by.
    /// * `dy` - The y offset to translate by.
    pub fn translate(&mut self, dx: i32, dy: i32) {
        for rect in &mut self.rectangles {
            rect.x += dx;
            rect.y += dy;
        }
    }

    /// Scales all rectangles in the region by the given factor.
    /// 
    /// # Arguments
    /// * `scale` - The scale factor to apply.
    pub fn scale(&mut self, scale: f32) {
        if scale <= 0.0 {
            return;
        }
        
        for rect in &mut self.rectangles {
            rect.x = (rect.x as f32 * scale) as i32;
            rect.y = (rect.y as f32 * scale) as i32;
            rect.width = (rect.width as f32 * scale) as i32;
            rect.height = (rect.height as f32 * scale) as i32;
        }
    }

    /// Gets the number of rectangles in the region.
    /// 
    /// # Returns
    /// The count of rectangles.
    pub fn len(&self) -> usize {
        self.rectangles.len()
    }

    /// Checks if the region is valid (all rectangles have positive dimensions).
    /// 
    /// # Returns
    /// `true` if all rectangles have positive width and height, `false` otherwise.
    pub fn is_valid(&self) -> bool {
        self.rectangles.iter().all(|rect| rect.width > 0 && rect.height > 0)
    }

    /// Merges overlapping rectangles in the region.
    pub fn optimize(&mut self) {
        // Simple optimization: remove empty rectangles
        self.rectangles.retain(|rect| rect.width > 0 && rect.height > 0);
    }
}

/// Represents a rectangle with x, y coordinates, width and height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    /// The x-coordinate of the rectangle.
    pub x: i32,
    /// The y-coordinate of the rectangle.
    pub y: i32,
    /// The width of the rectangle.
    pub width: i32,
    /// The height of the rectangle.
    pub height: i32,
}

impl Rectangle {
    /// Creates a new rectangle.
    /// 
    /// # Arguments
    /// * `x` - The x-coordinate.
    /// * `y` - The y-coordinate.
    /// * `width` - The width.
    /// * `height` - The height.
    /// 
    /// # Returns
    /// A new rectangle with the given dimensions.
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self { x, y, width, height }
    }

    /// Creates a rectangle from two points.
    /// 
    /// # Arguments
    /// * `x1` - The x-coordinate of the first point.
    /// * `y1` - The y-coordinate of the first point.
    /// * `x2` - The x-coordinate of the second point.
    /// * `y2` - The y-coordinate of the second point.
    /// 
    /// # Returns
    /// A rectangle that encompasses both points.
    pub fn from_points(x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
        let x = x1.min(x2);
        let y = y1.min(y2);
        let width = (x2 - x1).abs();
        let height = (y2 - y1).abs();
        Self { x, y, width, height }
    }

    /// Checks if this rectangle intersects with another.
    /// 
    /// # Arguments
    /// * `other` - The other rectangle to check against.
    /// 
    /// # Returns
    /// `true` if the rectangles intersect, `false` otherwise.
    pub fn intersects(&self, other: &Rectangle) -> bool {
        self.x < other.x + other.width &&
        self.x + self.width > other.x &&
        self.y < other.y + other.height &&
        self.y + self.height > other.y
    }

    /// Checks if this rectangle contains a point.
    /// 
    /// # Arguments
    /// * `px` - The x-coordinate of the point.
    /// * `py` - The y-coordinate of the point.
    /// 
    /// # Returns
    /// `true` if the point is within the rectangle, `false` otherwise.
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.width &&
        py >= self.y && py < self.y + self.height
    }

    /// Checks if this rectangle contains another rectangle.
    /// 
    /// # Arguments
    /// * `other` - The other rectangle to check.
    /// 
    /// # Returns
    /// `true` if this rectangle fully contains the other, `false` otherwise.
    pub fn contains_rect(&self, other: &Rectangle) -> bool {
        other.x >= self.x &&
        other.x + other.width <= self.x + self.width &&
        other.y >= self.y &&
        other.y + other.height <= self.y + self.height
    }

    /// Calculates the intersection of this rectangle with another.
    /// 
    /// # Arguments
    /// * `other` - The other rectangle.
    /// 
    /// # Returns
    /// The intersection rectangle, or `None` if they don't intersect.
    pub fn intersection(&self, other: &Rectangle) -> Option<Rectangle> {
        if !self.intersects(other) {
            return None;
        }

        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let right = (self.x + self.width).min(other.x + other.width);
        let bottom = (self.y + self.height).min(other.y + other.height);

        Some(Rectangle {
            x,
            y,
            width: right - x,
            height: bottom - y,
        })
    }

    /// Calculates the union of this rectangle with another.
    /// 
    /// # Arguments
    /// * `other` - The other rectangle.
    /// 
    /// # Returns
    /// The smallest rectangle that contains both rectangles.
    pub fn union(&self, other: &Rectangle) -> Rectangle {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        let right = (self.x + self.width).max(other.x + other.width);
        let bottom = (self.y + self.height).max(other.y + other.height);

        Rectangle {
            x,
            y,
            width: right - x,
            height: bottom - y,
        }
    }

    /// Translates the rectangle by the given offset.
    /// 
    /// # Arguments
    /// * `dx` - The x offset to translate by.
    /// * `dy` - The y offset to translate by.
    pub fn translate(&mut self, dx: i32, dy: i32) {
        self.x += dx;
        self.y += dy;
    }

    /// Scales the rectangle by the given factor.
    /// 
    /// # Arguments
    /// * `scale` - The scale factor to apply.
    pub fn scale(&mut self, scale: f32) {
        if scale <= 0.0 {
            return;
        }
        self.x = (self.x as f32 * scale) as i32;
        self.y = (self.y as f32 * scale) as i32;
        self.width = (self.width as f32 * scale) as i32;
        self.height = (self.height as f32 * scale) as i32;
    }

    /// Gets the area of the rectangle.
    /// 
    /// # Returns
    /// The area (width * height).
    pub fn area(&self) -> i32 {
        self.width * self.height
    }

    /// Gets the center point of the rectangle.
    /// 
    /// # Returns
    /// A tuple containing the center x and y coordinates.
    pub fn center(&self) -> (i32, i32) {
        (self.x + self.width / 2, self.y + self.height / 2)
    }

    /// Checks if the rectangle is empty (zero width or height).
    /// 
    /// # Returns
    /// `true` if the rectangle has zero width or height, `false` otherwise.
    pub fn is_empty(&self) -> bool {
        self.width <= 0 || self.height <= 0
    }

    /// Inflates the rectangle by the given amount.
    /// 
    /// # Arguments
    /// * `dx` - The amount to inflate horizontally.
    /// * `dy` - The amount to inflate vertically.
    pub fn inflate(&mut self, dx: i32, dy: i32) {
        self.x -= dx;
        self.y -= dy;
        self.width += dx * 2;
        self.height += dy * 2;
    }

    /// Deflates the rectangle by the given amount.
    /// 
    /// # Arguments
    /// * `dx` - The amount to deflate horizontally.
    /// * `dy` - The amount to deflate vertically.
    pub fn deflate(&mut self, dx: i32, dy: i32) {
        self.inflate(-dx, -dy);
    }
}

/// Transform enum.
/// 
/// Defines the possible transformations that can be applied to a surface or output.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u32)]
pub enum Transform {
    /// No transformation.
    Normal = 0,
    /// Rotated 90 degrees clockwise.
    Rot90 = 1,
    /// Rotated 180 degrees clockwise.
    Rot180 = 2,
    /// Rotated 270 degrees clockwise.
    Rot270 = 3,
    /// Flipped horizontally.
    Flipped = 4,
    /// Flipped horizontally and rotated 90 degrees clockwise.
    Flipped90 = 5,
    /// Flipped horizontally and rotated 180 degrees clockwise.
    Flipped180 = 6,
    /// Flipped horizontally and rotated 270 degrees clockwise.
    Flipped270 = 7,
}

impl Transform {
    /// Gets the inverse transformation.
    /// 
    /// # Returns
    /// The inverse transformation.
    pub fn inverse(&self) -> Self {
        match self {
            Transform::Normal => Transform::Normal,
            Transform::Rot90 => Transform::Rot270,
            Transform::Rot180 => Transform::Rot180,
            Transform::Rot270 => Transform::Rot90,
            Transform::Flipped => Transform::Flipped,
            Transform::Flipped90 => Transform::Flipped270,
            Transform::Flipped180 => Transform::Flipped180,
            Transform::Flipped270 => Transform::Flipped90,
        }
    }

    /// Gets the transformation matrix for this transform.
    /// 
    /// # Returns
    /// A 3x3 transformation matrix as a flat array.
    pub fn matrix(&self) -> [f32; 9] {
        match self {
            Transform::Normal => [
                1.0, 0.0, 0.0,
                0.0, 1.0, 0.0,
                0.0, 0.0, 1.0,
            ],
            Transform::Rot90 => [
                0.0, -1.0, 0.0,
                1.0, 0.0, 0.0,
                0.0, 0.0, 1.0,
            ],
            Transform::Rot180 => [
                -1.0, 0.0, 0.0,
                0.0, -1.0, 0.0,
                0.0, 0.0, 1.0,
            ],
            Transform::Rot270 => [
                0.0, 1.0, 0.0,
                -1.0, 0.0, 0.0,
                0.0, 0.0, 1.0,
            ],
            Transform::Flipped => [
                -1.0, 0.0, 0.0,
                0.0, 1.0, 0.0,
                0.0, 0.0, 1.0,
            ],
            Transform::Flipped90 => [
                0.0, -1.0, 0.0,
                -1.0, 0.0, 0.0,
                0.0, 0.0, 1.0,
            ],
            Transform::Flipped180 => [
                1.0, 0.0, 0.0,
                0.0, -1.0, 0.0,
                0.0, 0.0, 1.0,
            ],
            Transform::Flipped270 => [
                0.0, 1.0, 0.0,
                1.0, 0.0, 0.0,
                0.0, 0.0, 1.0,
            ],
        }
    }

    /// Gets the rotation angle in degrees.
    /// 
    /// # Returns
    /// The rotation angle in degrees.
    pub fn angle(&self) -> f32 {
        match self {
            Transform::Normal => 0.0,
            Transform::Rot90 => 90.0,
            Transform::Rot180 => 180.0,
            Transform::Rot270 => 270.0,
            Transform::Flipped => 0.0,
            Transform::Flipped90 => 90.0,
            Transform::Flipped180 => 180.0,
            Transform::Flipped270 => 270.0,
        }
    }

    /// Checks if this transformation includes a flip.
    /// 
    /// # Returns
    /// `true` if the transformation includes a horizontal flip, `false` otherwise.
    pub fn is_flipped(&self) -> bool {
        match self {
            Transform::Flipped | Transform::Flipped90 | Transform::Flipped180 | Transform::Flipped270 => true,
            _ => false,
        }
    }

    /// Gets the next transformation in the sequence.
    /// 
    /// # Returns
    /// The next transformation.
    pub fn next(&self) -> Self {
        match self {
            Transform::Normal => Transform::Rot90,
            Transform::Rot90 => Transform::Rot180,
            Transform::Rot180 => Transform::Rot270,
            Transform::Rot270 => Transform::Normal,
            Transform::Flipped => Transform::Flipped90,
            Transform::Flipped90 => Transform::Flipped180,
            Transform::Flipped180 => Transform::Flipped270,
            Transform::Flipped270 => Transform::Flipped,
        }
    }

    /// Gets the previous transformation in the sequence.
    /// 
    /// # Returns
    /// The previous transformation.
    pub fn prev(&self) -> Self {
        match self {
            Transform::Normal => Transform::Rot270,
            Transform::Rot90 => Transform::Normal,
            Transform::Rot180 => Transform::Rot90,
            Transform::Rot270 => Transform::Rot180,
            Transform::Flipped => Transform::Flipped270,
            Transform::Flipped90 => Transform::Flipped,
            Transform::Flipped180 => Transform::Flipped90,
            Transform::Flipped270 => Transform::Flipped180,
        }
    }

    /// Applies the transformation to coordinates.
    /// 
    /// # Arguments
    /// * `width` - The width of the surface.
    /// * `height` - The height of the surface.
    /// * `x` - The x coordinate to transform.
    /// * `y` - The y coordinate to transform.
    /// 
    /// # Returns
    /// The transformed coordinates.
    pub fn apply(&self, width: i32, height: i32, x: i32, y: i32) -> (i32, i32) {
        match self {
            Transform::Normal => (x, y),
            Transform::Rot90 => (height - y - 1, x),
            Transform::Rot180 => (width - x - 1, height - y - 1),
            Transform::Rot270 => (y, width - x - 1),
            Transform::Flipped => (width - x - 1, y),
            Transform::Flipped90 => (y, x),
            Transform::Flipped180 => (x, height - y - 1),
            Transform::Flipped270 => (height - y - 1, width - x - 1),
        }
    }

    /// Gets the transformed size.
    /// 
    /// # Arguments
    /// * `width` - The original width.
    /// * `height` - The original height.
    /// 
    /// # Returns
    /// The transformed size.
    pub fn size(&self, width: i32, height: i32) -> (i32, i32) {
        match self {
            Transform::Normal | Transform::Rot180 | Transform::Flipped | Transform::Flipped180 => (width, height),
            Transform::Rot90 | Transform::Rot270 | Transform::Flipped90 | Transform::Flipped270 => (height, width),
        }
    }
}

/// Frame callback.
/// Represents a callback that can be triggered on frame events.
pub struct Callback {
    /// The callback function.
    pub func: Arc<dyn Fn() + Send + Sync>,
    /// Whether the callback is active.
    pub active: bool,
}

impl core::fmt::Debug for Callback {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Callback")
            .field("active", &self.active)
            .finish_non_exhaustive()
    }
}

impl Clone for Callback {
    fn clone(&self) -> Self {
        Self {
            func: self.func.clone(),
            active: self.active,
        }
    }
}

impl Callback {
    /// Creates a new callback.
    /// 
    /// # Arguments
    /// * `func` - The callback function.
    /// 
    /// # Returns
    /// A new callback instance.
    pub fn new<F>(func: F) -> Self
    where
        F: Fn() + Send + Sync + 'static,
    {
        Self {
            func: Arc::new(func),
            active: true,
        }
    }

    /// Creates a new inactive callback.
    /// 
    /// # Arguments
    /// * `func` - The callback function.
    /// 
    /// # Returns
    /// A new inactive callback instance.
    pub fn new_inactive<F>(func: F) -> Self
    where
        F: Fn() + Send + Sync + 'static,
    {
        Self {
            func: Arc::new(func),
            active: false,
        }
    }

    /// Activates the callback.
    pub fn activate(&mut self) {
        self.active = true;
    }

    /// Deactivates the callback.
    pub fn deactivate(&mut self) {
        self.active = false;
    }

    /// Checks if the callback is active.
    /// 
    /// # Returns
    /// `true` if the callback is active, `false` otherwise.
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Triggers the callback if active.
    pub fn trigger(&self) {
        if self.active {
            (self.func)();
        }
    }

    /// Triggers the callback regardless of active state.
    pub fn force_trigger(&self) {
        (self.func)();
    }

    /// Creates a callback that triggers only once.
    /// 
    /// # Arguments
    /// * `func` - The callback function.
    /// 
    /// # Returns
    /// A new callback instance that will deactivate after first trigger.
    pub fn once<F>(func: F) -> Self
    where
        F: Fn() + Send + Sync + 'static,
    {
        let triggered = Arc::new(AtomicBool::new(false));
        let triggered_clone = triggered.clone();
        
        Self {
            func: Arc::new(move || {
                if !triggered_clone.load(Ordering::Acquire) {
                    triggered_clone.store(true, Ordering::Release);
                    func();
                }
            }),
            active: true,
        }
    }

    /// Creates a debounced callback (simplified version).
    /// 
    /// # Arguments
    /// * `func` - The callback function.
    /// * `delay_ms` - The debounce delay in milliseconds.
    /// 
    /// # Returns
    /// A new callback instance with debouncing.
    pub fn debounced<F>(func: F, _delay_ms: u64) -> Self
    where
        F: Fn() + Send + Sync + 'static,
    {
        // Simplified version - no actual debouncing for now
        Self::new(func)
    }

    /// Creates a throttled callback (simplified version).
    /// 
    /// # Arguments
    /// * `func` - The callback function.
    /// * `interval_ms` - The throttle interval in milliseconds.
    /// 
    /// # Returns
    /// A new callback instance with throttling.
    pub fn throttled<F>(func: F, _interval_ms: u64) -> Self
    where
        F: Fn() + Send + Sync + 'static,
    {
        // Simplified version - no actual throttling for now
        Self::new(func)
    }

    /// Creates a callback that triggers with a delay (simplified version).
    /// 
    /// # Arguments
    /// * `func` - The callback function.
    /// * `delay_ms` - The delay in milliseconds.
    /// 
    /// # Returns
    /// A new callback instance with delay.
    pub fn delayed<F>(func: F, _delay_ms: u64) -> Self
    where
        F: Fn() + Send + Sync + 'static,
    {
        // Simplified version - no actual delay for now
        Self::new(func)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CursorState {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub visible: bool,
}

impl Default for CursorState {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, scale: 1.0, visible: true }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PresentFeedback {
    pub frame_seq: u64,
    pub last_present_ns: u64,
}

impl Default for PresentFeedback {
    fn default() -> Self {
        Self { frame_seq: 0, last_present_ns: 0 }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DmabufPlane {
    pub fd: i32,
    pub offset: u32,
    pub stride: u32,
}

#[derive(Debug, Clone)]
pub struct DmabufMeta {
    pub fourcc: u32,
    pub width: i32,
    pub height: i32,
    pub modifier_hi: u32,
    pub modifier_lo: u32,
    pub planes: Vec<DmabufPlane>,
}

// Export core types
pub use self::backend::*;
pub use self::types::*;