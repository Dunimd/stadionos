/*!
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

#![allow(static_mut_refs)]

use alloc::vec::Vec;
use alloc::boxed::Box;
use core::sync::atomic::{AtomicBool, Ordering};
use crate::wayland::protocol::{wl_message, WaylandProtocol};
use crate::wayland::ObjectId;
use crate::wayland::protocol::WaylandError;

/// Defines the wlroots extension protocols.
pub mod wlroots {
    /// Defines the layer shell protocol.
    pub mod layer_shell {
        /// The name of the layer shell interface.
        pub const INTERFACE_NAME: &'static str = "zwlr_layer_shell_v1";
        /// The version of the layer shell protocol.
        pub const VERSION: u32 = 4;
    }
    
    /// Defines the output management protocol.
    pub mod output_management {
        /// The name of the output management interface.
        pub const INTERFACE_NAME: &'static str = "zwlr_output_manager_v1";
        /// The version of the output management protocol.
        pub const VERSION: u32 = 4;
    }
    
    /// Defines the screencopy protocol.
    pub mod screencopy {
        /// The name of the screencopy interface.
        pub const INTERFACE_NAME: &'static str = "zwlr_screencopy_manager_v1";
        /// The version of the screencopy protocol.
        pub const VERSION: u32 = 3;
    }
    
    /// Defines the data control protocol.
    pub mod data_control {
        /// The name of the data control interface.
        pub const INTERFACE_NAME: &'static str = "zwlr_data_control_manager_v1";
        /// The version of the data control protocol.
        pub const VERSION: u32 = 2;
    }
}

/// Predefined wlroots messages for layer shell methods.
pub const LAYER_SHELL_METHODS: [wl_message; 1] = [
    wl_message {
        // Name of the layer shell method
        name: b"get_layer_surface\0".as_ptr(),
        // Signature of the layer shell method
        signature: b"nosou\0".as_ptr(),
        // Types of the layer shell method, set to null
        types: core::ptr::null(),
    },
];

/// Predefined wlroots messages for layer shell events.
pub const LAYER_SHELL_EVENTS: [wl_message; 0] = [];

/// Predefined wlroots messages for output management methods.
pub const OUTPUT_MANAGEMENT_METHODS: [wl_message; 1] = [
    wl_message {
        // Name of the output management method
        name: b"create_configuration\0".as_ptr(),
        // Signature of the output management method
        signature: b"n\0".as_ptr(),
        // Types of the output management method, set to null
        types: core::ptr::null(),
    },
];

/// Predefined wlroots messages for output management events.
pub const OUTPUT_MANAGEMENT_EVENTS: [wl_message; 0] = [];

/// Predefined wlroots messages for screencopy methods.
pub const SCREENCOPY_METHODS: [wl_message; 2] = [
    wl_message {
        // Name of the screencopy method
        name: b"capture_output\0".as_ptr(),
        // Signature of the screencopy method
        signature: b"no?o\0".as_ptr(),
        // Types of the screencopy method, set to null
        types: core::ptr::null(),
    },
    wl_message {
        // Name of the screencopy method
        name: b"capture_output_region\0".as_ptr(),
        // Signature of the screencopy method
        signature: b"no?oiiii\0".as_ptr(),
        // Types of the screencopy method, set to null
        types: core::ptr::null(),
    },
];

/// Predefined wlroots messages for screencopy events.
pub const SCREENCOPY_EVENTS: [wl_message; 0] = [];

/// Predefined wlroots messages for data control methods.
pub const DATA_CONTROL_METHODS: [wl_message; 2] = [
    wl_message {
        // Name of the data control method
        name: b"create_data_source\0".as_ptr(),
        // Signature of the data control method
        signature: b"n\0".as_ptr(),
        // Types of the data control method, set to null
        types: core::ptr::null(),
    },
    wl_message {
        // Name of the data control method
        name: b"get_data_device\0".as_ptr(),
        // Signature of the data control method
        signature: b"no\0".as_ptr(),
        // Types of the data control method, set to null
        types: core::ptr::null(),
    },
];

/// Predefined wlroots messages for data control events.
pub const DATA_CONTROL_EVENTS: [wl_message; 0] = [];

/// Implements the layer shell protocol.
struct LayerShellProtocol;

impl WaylandProtocol for LayerShellProtocol {
    /// Retrieves the name of the protocol.
    fn name(&self) -> &'static str {
        wlroots::layer_shell::INTERFACE_NAME
    }
    
    /// Retrieves the version of the protocol.
    fn version(&self) -> u32 {
        wlroots::layer_shell::VERSION
    }
    
    /// Retrieves the methods of the protocol.
    fn methods(&self) -> &'static [wl_message] {
        &LAYER_SHELL_METHODS
    }
    
    /// Retrieves the events of the protocol.
    fn events(&self) -> &'static [wl_message] {
        &LAYER_SHELL_EVENTS
    }
    
    /// Handles a protocol request.
    fn handle_request(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Implement actual request handling
        Ok(())
    }
    
    /// Sends a protocol event.
    fn send_event(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Implement actual event sending
        Ok(())
    }
}

/// Implements the output management protocol.
struct OutputManagementProtocol;

impl WaylandProtocol for OutputManagementProtocol {
    /// Retrieves the name of the protocol.
    fn name(&self) -> &'static str {
        wlroots::output_management::INTERFACE_NAME
    }
    
    /// Retrieves the version of the protocol.
    fn version(&self) -> u32 {
        wlroots::output_management::VERSION
    }
    
    /// Retrieves the methods of the protocol.
    fn methods(&self) -> &'static [wl_message] {
        &OUTPUT_MANAGEMENT_METHODS
    }
    
    /// Retrieves the events of the protocol.
    fn events(&self) -> &'static [wl_message] {
        &OUTPUT_MANAGEMENT_EVENTS
    }
    
    /// Handles a protocol request.
    fn handle_request(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Implement actual request handling
        Ok(())
    }
    
    /// Sends a protocol event.
    fn send_event(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Implement actual event sending
        Ok(())
    }
}

/// Implements the screencopy protocol.
struct ScreencopyProtocol;

impl WaylandProtocol for ScreencopyProtocol {
    /// Retrieves the name of the protocol.
    fn name(&self) -> &'static str {
        wlroots::screencopy::INTERFACE_NAME
    }
    
    /// Retrieves the version of the protocol.
    fn version(&self) -> u32 {
        wlroots::screencopy::VERSION
    }
    
    /// Retrieves the methods of the protocol.
    fn methods(&self) -> &'static [wl_message] {
        &SCREENCOPY_METHODS
    }
    
    /// Retrieves the events of the protocol.
    fn events(&self) -> &'static [wl_message] {
        &SCREENCOPY_EVENTS
    }
    
    /// Handles a protocol request.
    fn handle_request(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Implement actual request handling
        Ok(())
    }
    
    /// Sends a protocol event.
    fn send_event(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Implement actual event sending
        Ok(())
    }
}

/// Implements the data control protocol.
struct DataControlProtocol;

impl WaylandProtocol for DataControlProtocol {
    /// Retrieves the name of the protocol.
    fn name(&self) -> &'static str {
        wlroots::data_control::INTERFACE_NAME
    }
    
    /// Retrieves the version of the protocol.
    fn version(&self) -> u32 {
        wlroots::data_control::VERSION
    }
    
    /// Retrieves the methods of the protocol.
    fn methods(&self) -> &'static [wl_message] {
        &DATA_CONTROL_METHODS
    }
    
    /// Retrieves the events of the protocol.
    fn events(&self) -> &'static [wl_message] {
        &DATA_CONTROL_EVENTS
    }
    
    /// Handles a protocol request.
    fn handle_request(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Implement actual request handling
        Ok(())
    }
    
    /// Sends a protocol event.
    fn send_event(&self, _object_id: ObjectId, _opcode: u16, _args: &[u8]) -> Result<(), WaylandError> {
        // Implement actual event sending
        Ok(())
    }
}

/// Registry for wlroots extension protocols.
pub struct WlrootsProtocolRegistry {
    /// Vector storing protocol implementations.
    protocols: Vec<Box<dyn WaylandProtocol>>,
}

impl WlrootsProtocolRegistry {
    /// Creates a new protocol registry.
    pub fn new() -> Self {
        let mut registry = Self {
            protocols: Vec::new(),
        };
        
        // Register wlroots extension protocols
        registry.register(Box::new(LayerShellProtocol));
        registry.register(Box::new(OutputManagementProtocol));
        registry.register(Box::new(ScreencopyProtocol));
        registry.register(Box::new(DataControlProtocol));
        
        registry
    }
    
    /// Registers a protocol to the registry.
    ///
    /// # Arguments
    ///
    /// * `protocol` - A boxed protocol implementation.
    pub fn register(&mut self, protocol: Box<dyn WaylandProtocol>) {
        self.protocols.push(protocol);
    }
    
    /// Gets a protocol by its name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the protocol to retrieve.
    ///
    /// # Returns
    ///
    /// An `Option` containing a reference to the protocol if found, `None` otherwise.
    #[allow(dead_code)]
    pub fn get_protocol(&self, name: &str) -> Option<&dyn WaylandProtocol> {
        self.protocols.iter()
            .find(|p| p.name() == name)
            .map(|p| &**p)
    }
    
    /// Lists all registered protocols.
    ///
    /// # Returns
    ///
    /// A vector containing the names of all registered protocols.
    #[allow(dead_code)]
    pub fn list_protocols(&self) -> Vec<&'static str> {
        self.protocols.iter()
            .map(|p| p.name())
            .collect()
    }
}

// Use atomic operations to ensure thread safety
static WLROOTS_REGISTRY_INIT: AtomicBool = AtomicBool::new(false);
static mut WLROOTS_REGISTRY: Option<WlrootsProtocolRegistry> = None;

/// Gets the global wlroots protocol registry.
///
/// This function initializes the registry if it hasn't been initialized yet.
///
/// # Returns
///
/// A reference to the global wlroots protocol registry.
#[allow(static_mut_refs)]
pub fn get_wlroots_registry() -> &'static WlrootsProtocolRegistry {
    if !WLROOTS_REGISTRY_INIT.load(Ordering::Acquire) {
        let mut registry = WlrootsProtocolRegistry::new();
        
        // Register protocols
        registry.register(Box::new(LayerShellProtocol));
        registry.register(Box::new(OutputManagementProtocol));
        registry.register(Box::new(ScreencopyProtocol));
        registry.register(Box::new(DataControlProtocol));
        
        unsafe {
            if !WLROOTS_REGISTRY_INIT.swap(true, Ordering::AcqRel) {
                WLROOTS_REGISTRY = Some(registry);
            }
        }
    }
    
    unsafe { 
        match &WLROOTS_REGISTRY {
            Some(registry) => registry,
            None => core::hint::unreachable_unchecked(),
        }
    }
}

/// Gets a list of all available protocols.
///
/// # Returns
///
/// A vector containing the names of all available protocols.
pub fn get_all_protocols() -> Vec<&'static str> {
    let registry = get_wlroots_registry();
    registry.list_protocols()
}

/// Gets the version of a specified protocol.
///
/// # Arguments
///
/// * `name` - The name of the protocol to get the version of.
///
/// # Returns
///
/// An `Option` containing the version number of the protocol if found, `None` otherwise.
pub fn get_protocol_version(name: &str) -> Option<u32> {
    let registry = get_wlroots_registry();
    registry.get_protocol(name).map(|p| p.version())
}