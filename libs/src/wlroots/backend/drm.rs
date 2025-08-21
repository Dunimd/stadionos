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
use crate::alloc::vec;
use crate::alloc::format;
use crate::alloc::vec::Vec;
use crate::wlroots::{Output, OutputMode};
use crate::alloc::string::{String, ToString};

/// Represents the types of DRM connectors.
#[derive(Debug, Clone, Copy)]
pub enum DrmConnectorType {
    /// Unknown connector type.
    Unknown,
    /// VGA connector.
    VGA,
    /// DVI-I connector.
    DVII,
    /// DVI-D connector.
    DVID,
    /// DVI-A connector.
    DVIA,
    /// Composite video connector.
    Composite,
    /// S-Video connector.
    SVIDEO,
    /// Low Voltage Differential Signaling connector.
    LVDS,
    /// Component video connector.
    Component,
    /// DisplayPort connector.
    DPin,
    /// HDMI connector.
    HDMI,
    /// HDMI Type A connector.
    HDMIA,
    /// HDMI Type B connector.
    HDMIB,
    /// TV connector.
    TV,
    /// Embedded DisplayPort connector.
    Edp,
    /// Virtual connector.
    VIRTUAL,
    /// Display Serial Interface connector.
    DSI,
    /// Digital Pixel Interface connector.
    DPI,
    /// Writeback connector.
    WRITEBACK,
    /// Serial Peripheral Interface connector.
    SPI,
    /// Universal Serial Bus connector.
    USB,
}

/// Represents the information of a DRM mode.
#[derive(Debug, Clone)]
pub struct DrmMode {
    /// Clock frequency in kHz.
    pub clock: u32,
    /// Horizontal display resolution.
    pub hdisplay: u32,
    /// Horizontal sync start position.
    pub hsync_start: u32,
    /// Horizontal sync end position.
    pub hsync_end: u32,
    /// Total horizontal pixels.
    pub htotal: u32,
    /// Horizontal skew.
    pub hskew: u32,
    /// Vertical display resolution.
    pub vdisplay: u32,
    /// Vertical sync start position.
    pub vsync_start: u32,
    /// Vertical sync end position.
    pub vsync_end: u32,
    /// Total vertical pixels.
    pub vtotal: u32,
    /// Vertical scan.
    pub vscan: u32,
    /// Vertical refresh rate in Hz.
    pub vrefresh: u32,
    /// Mode flags.
    pub flags: u32,
    /// Mode type.
    pub type_: u32,
    /// Mode name.
    pub name: String,
}

/// Converts a `DrmMode` to an `OutputMode`.
impl From<DrmMode> for OutputMode {
    /// Converts a `DrmMode` instance to an `OutputMode` instance.
    ///
    /// # Arguments
    ///
    /// * `mode` - The `DrmMode` to convert.
    ///
    /// # Returns
    ///
    /// A new `OutputMode` instance with the converted values.
    fn from(mode: DrmMode) -> Self {
        OutputMode {
            width: mode.hdisplay as i32,
            height: mode.vdisplay as i32,
            refresh: mode.vrefresh as i32,
            // DRM_MODE_TYPE_PREFERRED
            preferred: (mode.type_ & 0x40) != 0, 
        }
    }
}

/// Represents a DRM connector.
#[derive(Debug, Clone)]
pub struct DrmConnector {
    /// Connector ID.
    pub id: u32,
    /// Connector type.
    pub type_: DrmConnectorType,
    /// Connector type ID.
    pub type_id: u32,
    /// Connector state.
    pub state: DrmConnectorState,
    /// Connector name.
    pub name: String,
    /// Physical width in millimeters.
    pub mm_width: u32,
    /// Physical height in millimeters.
    pub mm_height: u32,
    /// Subpixel arrangement.
    pub subpixel: u32,
    /// Supported modes.
    pub modes: Vec<DrmMode>,
    /// Associated encoders.
    pub encoders: Vec<u32>,
    /// Connector properties.
    pub props: Vec<DrmProperty>,
}

/// Represents the state of a DRM connector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DrmConnectorState {
    /// Connector is connected.
    Connected,
    /// Connector is disconnected.
    Disconnected,
    /// Unknown connector state.
    Unknown,
}

/// Represents a DRM property.
#[derive(Debug, Clone)]
pub struct DrmProperty {
    /// Property ID.
    pub id: u32,
    /// Property name.
    pub name: String,
    /// Property flags.
    pub flags: u32,
    /// Property type.
    pub type_: DrmPropertyType,
    /// Property values.
    pub values: Vec<u64>,
}

/// Represents the type of a DRM property.
#[derive(Debug, Clone, Copy)]
pub enum DrmPropertyType {
    /// Range property type.
    Range,
    /// Enum property type.
    Enum,
    /// Blob property type.
    Blob,
    /// Bitmask property type.
    Bitmask,
    /// Object property type.
    Object,
    /// Signed range property type.
    SignedRange,
}

/// Represents the type of a DRM plane.
#[derive(Debug, Clone, Copy)]
pub enum DrmPlaneType {
    /// Overlay plane.
    Overlay,
    /// Primary plane.
    Primary,
    /// Cursor plane.
    Cursor,
}

/// Represents a DRM plane.
#[derive(Debug, Clone)]
pub struct DrmPlane {
    /// Plane ID.
    pub id: u32,
    /// Plane type.
    pub type_: DrmPlaneType,
    /// Possible CRTCs that can use this plane.
    pub possible_crtcs: u32,
    /// Supported formats.
    pub formats: Vec<u32>,
    /// Plane properties.
    pub props: Vec<DrmProperty>,
}

/// Represents a DRM CRTC (Cathode Ray Tube Controller).
#[derive(Debug, Clone)]
pub struct DrmCrtc {
    /// CRTC ID.
    pub id: u32,
    /// X position.
    pub x: u32,
    /// Y position.
    pub y: u32,
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
    /// Whether the mode is valid.
    pub mode_valid: bool,
    /// Current mode.
    pub mode: Option<DrmMode>,
    /// Gamma size.
    pub gamma_size: u32,
    /// CRTC properties.
    pub props: Vec<DrmProperty>,
}

/// Represents a DRM device.
#[derive(Debug)]
pub struct DrmDevice {
    /// File descriptor of the device.
    pub fd: i32,
    /// Device name.
    pub device_name: String,
    /// Driver name.
    pub driver_name: String,
    /// Driver date.
    pub driver_date: String,
    /// Driver description.
    pub driver_desc: String,
    /// Connectors associated with the device.
    pub connectors: Vec<DrmConnector>,
    /// Planes associated with the device.
    pub planes: Vec<DrmPlane>,
    /// CRTCs associated with the device.
    pub crtcs: Vec<DrmCrtc>,
    /// Minimum width supported by the device.
    pub min_width: u32,
    /// Maximum width supported by the device.
    pub max_width: u32,
    /// Minimum height supported by the device.
    pub min_height: u32,
    /// Maximum height supported by the device.
    pub max_height: u32,
}

impl DrmDevice {
    /// Creates a new `DrmDevice` instance.
    ///
    /// This is a mock implementation for DRM device initialization.
    ///
    /// # Arguments
    ///
    /// * `device_path` - The path of the device.
    ///
    /// # Returns
    ///
    /// An `Option` containing the new `DrmDevice` instance, or `None` if initialization fails.
    pub fn new(device_path: &str) -> Option<Self> {
        // Mock DRM device initialization
        Some(Self {
            fd: -1,
            device_name: device_path.to_string(),
            driver_name: "virtio-gpu".to_string(),
            driver_date: "20240101".to_string(),
            driver_desc: "VirtIO GPU".to_string(),
            connectors: Vec::new(),
            planes: Vec::new(),
            crtcs: Vec::new(),
            min_width: 320,
            max_width: 8192,
            min_height: 200,
            max_height: 8192,
        })
    }
    
    /// Scans for available connectors and creates corresponding outputs.
    ///
    /// This is a mock implementation for connector scanning.
    ///
    /// # Returns
    ///
    /// A vector of `Output` instances representing the detected connectors.
    pub fn scan_connectors(&mut self) -> Vec<Output> {
        let mut outputs = Vec::new();
        
        // Mock connector scanning
        let connector = DrmConnector {
            id: 1,
            type_: DrmConnectorType::HDMI,
            type_id: 0,
            state: DrmConnectorState::Connected,
            name: "HDMI-A-1".to_string(),
            mm_width: 480,
            mm_height: 270,
            subpixel: 0,
            modes: vec![
                DrmMode {
                    clock: 148500,
                    hdisplay: 1920,
                    hsync_start: 2008,
                    hsync_end: 2052,
                    htotal: 2200,
                    hskew: 0,
                    vdisplay: 1080,
                    vsync_start: 1084,
                    vsync_end: 1089,
                    vtotal: 1125,
                    vscan: 0,
                    vrefresh: 60,
                    flags: 0x5,
                    type_: 0x40, // DRM_MODE_TYPE_PREFERRED
                    name: "1920x1080@60".to_string(),
                },
                DrmMode {
                    clock: 74250,
                    hdisplay: 1280,
                    hsync_start: 1390,
                    hsync_end: 1420,
                    htotal: 1650,
                    hskew: 0,
                    vdisplay: 720,
                    vsync_start: 725,
                    vsync_end: 730,
                    vtotal: 750,
                    vscan: 0,
                    vrefresh: 60,
                    flags: 0x5,
                    type_: 0x0,
                    name: "1280x720@60".to_string(),
                },
            ],
            encoders: vec![1],
            props: Vec::new(),
        };
        
        let mut output = Output::new(&connector.name);
        output.description = Some(format!("{} {} ({})", 
            self.driver_name, 
            connector.name, 
            match connector.type_ {
                DrmConnectorType::HDMI => "HDMI",
                DrmConnectorType::Edp => "eDP",
                DrmConnectorType::DPin => "DisplayPort",
                _ => "Unknown",
            }
        ));
        
        for mode in &connector.modes {
            output.add_mode(OutputMode::from(mode.clone()));
        }
        
        if let Some(mode) = connector.modes.first() {
            output.set_mode(OutputMode::from(mode.clone()));
        }
        
        outputs.push(output);
        outputs
    }
    
    /// Sets the mode for a given connector.
    ///
    /// This is a mock implementation that always returns `true`.
    ///
    /// # Arguments
    ///
    /// * `_connector` - The connector to set the mode for.
    /// * `_mode` - The mode to set.
    ///
    /// # Returns
    ///
    /// `true` if the mode was set successfully, `false` otherwise.
    pub fn set_mode(&mut self, _connector: &DrmConnector, _mode: &DrmMode) -> bool {
        true // Mock successful mode setting
    }
    
    /// Performs a page flip operation.
    ///
    /// This is a mock implementation that always returns `true`.
    ///
    /// # Arguments
    ///
    /// * `_crtc_id` - The ID of the CRTC to perform the page flip on.
    /// * `_buffer_id` - The ID of the buffer to flip to.
    ///
    /// # Returns
    ///
    /// `true` if the page flip was successful, `false` otherwise.
    pub fn page_flip(&self, _crtc_id: u32, _buffer_id: u32) -> bool {
        true // Mock successful page flip
    }
}

/// Represents a DRM backend.
#[derive(Debug)]
pub struct DrmBackend {
    /// The DRM device associated with the backend.
    pub device: DrmDevice,
    /// The outputs managed by the backend.
    pub outputs: Vec<Output>,
    /// Whether the backend is active.
    pub active: bool,
}

impl DrmBackend {
    /// Creates a new `DrmBackend` instance.
    ///
    /// # Arguments
    ///
    /// * `device_path` - The path of the device to use.
    ///
    /// # Returns
    ///
    /// A new `DrmBackend` instance.
    pub fn new(device_path: &str) -> Self {
        let mut device = DrmDevice::new(device_path).unwrap();
        let outputs = device.scan_connectors();
        
        Self {
            device,
            outputs,
            active: false,
        }
    }
    
    /// Starts the DRM backend.
    ///
    /// # Returns
    ///
    /// `true` if the backend was started successfully.
    pub fn start(&mut self) -> bool {
        self.active = true;
        true
    }
    
    /// Stops the DRM backend.
    pub fn stop(&mut self) {
        self.active = false;
    }
    
    /// Gets a slice of all outputs managed by the backend.
    ///
    /// # Returns
    ///
    /// A slice of `Output` instances.
    pub fn get_outputs(&self) -> &[Output] {
        &self.outputs
    }
    
    /// Gets an output by its name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the output to get.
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
    /// * `name` - The name of the output to get.
    ///
    /// # Returns
    ///
    /// An `Option` containing a mutable reference to the output if found, `None` otherwise.
    pub fn get_output_mut(&mut self, name: &str) -> Option<&mut Output> {
        self.outputs.iter_mut().find(|o| o.name == name)
    }
}

/// Implements the `Backend` trait for `DrmBackend`.
impl Backend for DrmBackend {
    /// Gets the type of the backend.
    ///
    /// # Returns
    ///
    /// The type of the backend as a `BackendType`.
    fn backend_type(&self) -> super::BackendType {
        super::BackendType::Drm
    }
    
    /// Gets a slice of all outputs managed by the backend.
    ///
    /// # Returns
    ///
    /// A slice of `Output` instances.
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