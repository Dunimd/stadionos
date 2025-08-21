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

use super::Output;
use crate::alloc::format;
use crate::alloc::string::String;
use crate::alloc::vec::Vec;

pub mod drm;
pub mod wayland;

pub use drm::DrmBackend;
pub use wayland::WaylandBackend;

/// Represents the types of backends (excluding X11).
#[derive(Debug, Clone, Copy)]
pub enum BackendType {
    /// Headless backend used for testing purposes.
    Headless,
    /// Wayland backend.
    Wayland,
    /// DRM (Direct Rendering Manager) backend.
    Drm,
}

/// Represents a headless backend for testing.
#[derive(Debug)]
pub struct HeadlessBackend {
    /// List of outputs associated with the headless backend.
    pub outputs: Vec<Output>,
    /// Indicates whether the backend is active.
    pub active: bool,
}

impl HeadlessBackend {
    /// Creates a new instance of `HeadlessBackend`.
    ///
    /// # Returns
    /// A new `HeadlessBackend` instance with an empty list of outputs and inactive state.
    pub fn new() -> Self {
        Self {
            outputs: Vec::new(),
            active: false,
        }
    }
    
    /// Adds a new output to the headless backend.
    ///
    /// # Arguments
    /// * `name` - The name of the output.
    /// * `width` - The width of the output mode.
    /// * `height` - The height of the output mode.
    /// * `refresh` - The refresh rate of the output mode.
    ///
    /// # Returns
    /// A mutable reference to the newly added output.
    pub fn add_output(&mut self, name: &str, width: i32, height: i32, refresh: i32) -> &mut Output {
        let mut output = Output::new(name);
        // Create a new output mode with the specified parameters and mark it as preferred.
        let mode = super::OutputMode {
            width,
            height,
            refresh,
            preferred: true,
        };
        output.add_mode(mode);
        output.set_mode(mode);
        self.outputs.push(output);
        self.outputs.last_mut().unwrap()
    }
    
    /// Starts the headless backend, setting its state to active.
    pub fn start(&mut self) {
        self.active = true;
    }
    
    /// Stops the headless backend, setting its state to inactive.
    pub fn stop(&mut self) {
        self.active = false;
    }

    /// Removes an output by name.
    ///
    /// # Arguments
    /// * `name` - The name of the output to remove.
    ///
    /// # Returns
    /// `true` if the output was removed, `false` otherwise.
    pub fn remove_output(&mut self, name: &str) -> bool {
        let len_before = self.outputs.len();
        self.outputs.retain(|output| output.name != name);
        self.outputs.len() < len_before
    }

    /// Gets the number of outputs.
    ///
    /// # Returns
    /// The number of outputs.
    pub fn output_count(&self) -> usize {
        self.outputs.len()
    }

    /// Checks if an output exists.
    ///
    /// # Arguments
    /// * `name` - The name of the output.
    ///
    /// # Returns
    /// `true` if the output exists, `false` otherwise.
    pub fn has_output(&self, name: &str) -> bool {
        self.outputs.iter().any(|output| output.name == name)
    }

    /// Gets an output by name.
    ///
    /// # Arguments
    /// * `name` - The name of the output.
    ///
    /// # Returns
    /// An optional reference to the output.
    pub fn get_output(&self, name: &str) -> Option<&Output> {
        self.outputs.iter().find(|output| output.name == name)
    }

    /// Gets a mutable reference to an output by name.
    ///
    /// # Arguments
    /// * `name` - The name of the output.
    ///
    /// # Returns
    /// An optional mutable reference to the output.
    pub fn get_output_mut(&mut self, name: &str) -> Option<&mut Output> {
        self.outputs.iter_mut().find(|output| output.name == name)
    }

    /// Clears all outputs.
    pub fn clear_outputs(&mut self) {
        self.outputs.clear();
    }

    /// Creates a default output.
    ///
    /// # Returns
    /// A mutable reference to the newly added output.
    pub fn add_default_output(&mut self) -> &mut Output {
        self.add_output("headless-0", 1920, 1080, 60)
    }

    /// Creates multiple default outputs.
    ///
    /// # Arguments
    /// * `count` - The number of outputs to create.
    pub fn add_default_outputs(&mut self, count: usize) {
        for i in 0..count {
            self.add_output(
                &format!("headless-{}", i),
                1920 + (i as i32 * 100),
                1080 + (i as i32 * 50),
                60,
            );
        }
    }

    /// Toggles the active state.
    pub fn toggle(&mut self) {
        self.active = !self.active;
    }

    /// Restarts the backend.
    pub fn restart(&mut self) {
        self.stop();
        self.start();
    }

    /// Gets the names of all outputs.
    ///
    /// # Returns
    /// A vector of output names.
    pub fn output_names(&self) -> Vec<String> {
        self.outputs.iter().map(|output| output.name.clone()).collect()
    }
}

/// Defines a trait for backend implementations to achieve polymorphic behavior.
pub trait Backend {
    /// Gets the type of the backend.
    ///
    /// # Returns
    /// The `BackendType` representing the type of the backend.
    fn backend_type(&self) -> BackendType;
    
    /// Gets a slice of outputs associated with the backend.
    ///
    /// # Returns
    /// A slice of `Output` instances.
    fn get_outputs(&self) -> &[Output];
    
    /// Checks if the backend is active.
    ///
    /// # Returns
    /// `true` if the backend is active, `false` otherwise.
    fn is_active(&self) -> bool;
}

impl Backend for HeadlessBackend {
    /// Gets the type of the headless backend.
    ///
    /// # Returns
    /// `BackendType::Headless`.
    fn backend_type(&self) -> BackendType {
        BackendType::Headless
    }
    
    /// Gets a slice of outputs associated with the headless backend.
    ///
    /// # Returns
    /// A slice of `Output` instances.
    fn get_outputs(&self) -> &[Output] {
        &self.outputs
    }
    
    /// Checks if the headless backend is active.
    ///
    /// # Returns
    /// `true` if the backend is active, `false` otherwise.
    fn is_active(&self) -> bool {
        self.active
    }
}