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

use super::Backend;
use crate::alloc::vec::Vec;
use crate::alloc::string::{String, ToString};
use crate::wlroots::{Output, OutputMode, Surface};

/// Information about a Wayland output.
#[derive(Debug, Clone)]
pub struct WaylandOutputInfo {
    /// The name of the output.
    pub name: String,
    /// The description of the output.
    pub description: String,
    /// The manufacturer of the output.
    pub manufacturer: String,
    /// The model of the output.
    pub model: String,
    /// The serial number of the output.
    pub serial_number: String,
    /// The physical width of the output in millimeters.
    pub physical_width: i32,
    /// The physical height of the output in millimeters.
    pub physical_height: i32,
    /// The available output modes.
    pub modes: Vec<OutputMode>,
    /// The current output mode.
    pub current_mode: OutputMode,
    /// The scale factor of the output.
    pub scale: i32,
    /// The transform of the output.
    pub transform: u32,
}

/// A Wayland input device.
#[derive(Debug, Clone)]
pub struct WaylandInputDevice {
    /// The name of the input device.
    pub name: String,
    /// The ID of the input device.
    pub id: u32,
    /// The capabilities of the input device.
    pub capabilities: u32,
}

/// The Wayland backend.
#[derive(Debug)]
pub struct WaylandBackend {
    /// The name of the display.
    pub display_name: String,
    /// The list of outputs.
    pub outputs: Vec<Output>,
    /// The list of surfaces.
    pub surfaces: Vec<Surface>,
    /// The list of input devices.
    pub input_devices: Vec<WaylandInputDevice>,
    /// Indicates whether the backend is active.
    pub active: bool,
    /// The scale factor of the backend.
    pub scale: f32,
}

impl WaylandBackend {
    /// Creates a new Wayland backend instance.
    ///
    /// # Arguments
    ///
    /// * `display_name` - The name of the display.
    ///
    /// # Returns
    ///
    /// A new `WaylandBackend` instance.
    pub fn new(display_name: &str) -> Self {
        Self {
            display_name: display_name.to_string(),
            outputs: Vec::new(),
            surfaces: Vec::new(),
            input_devices: Vec::new(),
            active: false,
            scale: 1.0,
        }
    }
    
    /// Simulates connecting to the Wayland display server.
    ///
    /// Adds a default output after connecting.
    ///
    /// # Returns
    ///
    /// `true` if the connection is successful.
    pub fn connect(&mut self) -> bool {
        // Simulate connecting to the Wayland display server.
        self.active = true;
        
        // Add a default output.
        let mut output = Output::new("wl_output-0");
        output.description = Some("Wayland nested output".to_string());
        output.make = Some("StadionOS".to_string());
        output.model = Some("Wayland Backend".to_string());
        output.serial = Some("1".to_string());
        
        // Create a 1920x1080 60Hz output mode.
        let mode = OutputMode {
            width: 1920,
            height: 1080,
            refresh: 60000, // 60Hz in mHz
            preferred: true,
        };
        
        output.add_mode(mode);
        output.set_mode(mode);
        self.outputs.push(output);
        
        true
    }
    
    /// Disconnects from the Wayland display server.
    pub fn disconnect(&mut self) {
        self.active = false;
    }
    
    /// Adds a new output based on the provided information.
    ///
    /// # Arguments
    ///
    /// * `info` - Information about the output to be added.
    ///
    /// # Returns
    ///
    /// A mutable reference to the newly added output.
    pub fn add_output(&mut self, info: WaylandOutputInfo) -> &mut Output {
        let mut output = Output::new(&info.name);
        output.description = Some(info.description);
        output.make = Some(info.manufacturer);
        output.model = Some(info.model);
        output.serial = Some(info.serial_number);
        
        // Add all available modes to the output.
        for mode in info.modes {
            output.add_mode(mode);
        }
        
        output.set_mode(info.current_mode);
        self.outputs.push(output);
        self.outputs.last_mut().unwrap()
    }
    
    /// Removes an output by its name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the output to be removed.
    ///
    /// # Returns
    ///
    /// `true` if the output is successfully removed, `false` otherwise.
    pub fn remove_output(&mut self, name: &str) -> bool {
        if let Some(index) = self.outputs.iter().position(|o| o.name == name) {
            self.outputs.remove(index);
            true
        } else {
            false
        }
    }
    
    /// Gets all outputs.
    ///
    /// # Returns
    ///
    /// A slice of all outputs.
    pub fn get_outputs(&self) -> &[Output] {
        &self.outputs
    }
    
    /// Gets an output by its name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the output to retrieve.
    ///
    /// # Returns
    ///
    /// An `Option` containing a reference to the output if found, `None` otherwise.
    pub fn get_output(&self, name: &str) -> Option<&Output> {
        self.outputs.iter().find(|o| o.name == name)
    }
    
    /// Gets a mutable reference to an output by its name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the output to retrieve.
    ///
    /// # Returns
    ///
    /// An `Option` containing a mutable reference to the output if found, `None` otherwise.
    pub fn get_output_mut(&mut self, name: &str) -> Option<&mut Output> {
        self.outputs.iter_mut().find(|o| o.name == name)
    }
    
    /// Adds an input device.
    ///
    /// # Arguments
    ///
    /// * `device` - The input device to be added.
    pub fn add_input_device(&mut self, device: WaylandInputDevice) {
        self.input_devices.push(device);
    }
    
    /// Removes an input device by its ID.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the input device to be removed.
    ///
    /// # Returns
    ///
    /// `true` if the input device is successfully removed, `false` otherwise.
    pub fn remove_input_device(&mut self, id: u32) -> bool {
        if let Some(index) = self.input_devices.iter().position(|d| d.id == id) {
            self.input_devices.remove(index);
            true
        } else {
            false
        }
    }
    
    /// Sets the scale factor of the backend.
    ///
    /// # Arguments
    ///
    /// * `scale` - The new scale factor.
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }
    
    /// Gets the scale factor of the backend.
    ///
    /// # Returns
    ///
    /// The current scale factor.
    pub fn get_scale(&self) -> f32 {
        self.scale
    }
}

impl Backend for WaylandBackend {
    /// Gets the type of the backend.
    ///
    /// # Returns
    ///
    /// The backend type, which is `BackendType::Wayland` in this case.
    fn backend_type(&self) -> super::BackendType {
        super::BackendType::Wayland
    }
    
    /// Gets all outputs.
    ///
    /// # Returns
    ///
    /// A slice of all outputs.
    fn get_outputs(&self) -> &[Output] {
        &self.outputs
    }
    
    /// Checks if the backend is active.
    ///
    /// # Returns
    ///
    /// `true` if the backend is active, `false` otherwise.
    fn is_active(&self) -> bool {
        self.active
    }
}