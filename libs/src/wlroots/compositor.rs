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
use crate::alloc::boxed::Box;
use crate::alloc::string::{String, ToString};

use crate::wlroots::{
    backend::{Backend, BackendType, DrmBackend, WaylandBackend, HeadlessBackend},
    render::{Renderer, RendererFactory, RendererType},
    Surface, Seat,
};

/// Compositor configuration
#[derive(Debug, Clone)]
pub struct CompositorConfig {
    /// Type of the backend
    pub backend_type: BackendType,
    /// Type of the renderer
    pub renderer_type: Option<RendererType>,
    /// Name of the display
    pub display_name: Option<String>,
    /// Path of the DRM device
    pub drm_device: Option<String>,
    /// Width of the compositor
    pub width: u32,
    /// Height of the compositor
    pub height: u32,
    /// Title of the compositor
    pub title: String,
}

impl Default for CompositorConfig {
    /// Returns the default configuration for the compositor.
    fn default() -> Self {
        Self {
            backend_type: BackendType::Headless,
            renderer_type: None,
            display_name: None,
            drm_device: None,
            width: 1920,
            height: 1080,
            title: "StadionOS Compositor".to_string(),
        }
    }
}

/// Main compositor structure
pub struct Compositor {
    /// Backend of the compositor
    pub backend: Box<dyn Backend>,
    /// Renderer of the compositor
    pub renderer: Box<dyn Renderer>,
    /// List of seats
    pub seats: Vec<Seat>,
    /// List of surfaces
    pub surfaces: Vec<Surface>,
    /// Whether the compositor is active
    pub active: bool,
    /// Configuration of the compositor
    pub config: CompositorConfig,
}

impl Compositor {
    /// Creates a new compositor instance.
    ///
    /// # Arguments
    ///
    /// * `config` - Configuration for the compositor.
    ///
    /// # Returns
    ///
    /// A `Result` containing the new compositor instance or an error message.
    pub fn new(config: CompositorConfig) -> Result<Self, String> {
        let (backend, renderer) = Self::create_backend_and_renderer(&config)?;
        
        Ok(Self {
            backend,
            renderer,
            seats: Vec::new(),
            surfaces: Vec::new(),
            active: false,
            config,
        })
    }
    
    /// Creates a backend and a renderer based on the given configuration.
    ///
    /// # Arguments
    ///
    /// * `config` - Configuration for the compositor.
    ///
    /// # Returns
    ///
    /// A `Result` containing the backend and renderer or an error message.
    fn create_backend_and_renderer(config: &CompositorConfig) -> Result<(Box<dyn Backend>, Box<dyn Renderer>), String> {
        let backend = match config.backend_type {
            BackendType::Headless => {
                let mut backend = HeadlessBackend::new();
                backend.add_output("headless-0", config.width as i32, config.height as i32, 60000);
                backend.start();
                Box::new(backend) as Box<dyn Backend>
            }
            BackendType::Wayland => {
                let display_name = config.display_name.as_deref().unwrap_or("wayland-0");
                let mut backend = WaylandBackend::new(display_name);
                if !backend.connect() {
                    return Err("Failed to connect to Wayland display".to_string());
                }
                Box::new(backend) as Box<dyn Backend>
            }
            BackendType::Drm => {
                let device = config.drm_device.as_deref().unwrap_or("/dev/dri/card0");
                let mut backend = DrmBackend::new(device);
                backend.start();
                Box::new(backend) as Box<dyn Backend>
            }
        };
        
        let renderer = if let Some(renderer_type) = config.renderer_type {
            RendererFactory::create(renderer_type)
        } else {
            RendererFactory::auto_detect()
        };
        
        Ok((backend, renderer))
    }
    
    /// Starts the compositor.
    ///
    /// # Errors
    ///
    /// Returns an error if the compositor is already active or if frame initialization fails.
    pub fn start(&mut self) -> Result<(), String> {
        if self.active {
            return Err("Compositor already active".to_string());
        }
        
        self.active = true;
        
        // Initialize the renderer
        let outputs = self.backend.get_outputs();
        if let Some(output) = outputs.first() {
            if !self.renderer.begin_frame(output) {
                return Err("Failed to begin frame".to_string());
            }
            if !self.renderer.end_frame(output) {
                return Err("Failed to end frame".to_string());
            }
        }
        
        Ok(())
    }
    
    /// Stops the compositor.
    pub fn stop(&mut self) {
        self.active = false;
    }
    
    /// Adds a new seat to the compositor.
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the seat to add.
    ///
    /// # Returns
    ///
    /// A mutable reference to the newly added seat.
    pub fn add_seat(&mut self, name: &str) -> &mut Seat {
        let seat = Seat::new(name);
        self.seats.push(seat);
        self.seats.last_mut().unwrap()
    }
    
    /// Gets a seat by its name.
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the seat to get.
    ///
    /// # Returns
    ///
    /// An immutable reference to the seat if found, `None` otherwise.
    pub fn get_seat(&self, name: &str) -> Option<&Seat> {
        self.seats.iter().find(|s| s.name == name)
    }
    
    /// Gets a mutable seat by its name.
    ///
    /// # Arguments
    ///
    /// * `name` - Name of the seat to get.
    ///
    /// # Returns
    ///
    /// A mutable reference to the seat if found, `None` otherwise.
    pub fn get_seat_mut(&mut self, name: &str) -> Option<&mut Seat> {
        self.seats.iter_mut().find(|s| s.name == name)
    }
    
    /// Adds a surface to the compositor.
    ///
    /// # Arguments
    ///
    /// * `surface` - Surface to add.
    pub fn add_surface(&mut self, surface: Surface) {
        self.surfaces.push(surface);
    }
    
    /// Removes a surface by its ID.
    ///
    /// # Note
    ///
    /// Currently disabled. Waiting for the complete implementation.
    ///
    /// # Arguments
    ///
    /// * `_id` - ID of the surface to remove.
    ///
    /// # Returns
    ///
    /// `false` as the removal is currently disabled.
    pub fn remove_surface(&mut self, _id: u32) -> bool {
        // Temporarily disable ID-based removal, waiting for the complete implementation
        false
    }
    
    /// Renders a frame for all outputs.
    ///
    /// # Errors
    ///
    /// Returns an error if the compositor is not active or if frame rendering fails.
    pub fn render_frame(&mut self) -> Result<(), String> {
        if !self.active {
            return Err("Compositor not active".to_string());
        }

        let surfaces = self.surfaces.clone();

        // Render all outputs
        for output in self.backend.get_outputs() {
            // Begin rendering the frame
            if !self.renderer.begin_frame(output) {
                return Err("Failed to begin frame".to_string());
            }

            // Render all surfaces
            for surface in &surfaces {
                if surface.mapped {
                    if !self.renderer.render_surface(surface, 0, 0) {
                        return Err("Failed to render surface".to_string());
                    }
                }
            }

            // End rendering the frame
            if !self.renderer.end_frame(output) {
                return Err("Failed to end frame".to_string());
            }
        }

        Ok(())
    }
    
    /// Handles input events.
    ///
    /// # Note
    ///
    /// This is a placeholder implementation. The actual implementation will depend on the specific event loop.
    ///
    /// # Returns
    ///
    /// Always returns `Ok(())` in the current implementation.
    pub fn handle_input(&mut self) -> Result<(), String> {
        // Input events can be handled here
        // The actual implementation will depend on the specific event loop
        Ok(())
    }
    
    /// Gets information about the compositor.
    ///
    /// # Returns
    ///
    /// A `CompositorInfo` struct containing information about the compositor.
    pub fn get_info(&self) -> CompositorInfo {
        CompositorInfo {
            backend_type: self.backend.backend_type(),
            renderer_type: self.renderer.renderer_type(),
            active: self.active,
            outputs: self.backend.get_outputs().len(),
            surfaces: self.surfaces.len(),
            seats: self.seats.len(),
        }
    }
}

/// Compositor information
#[derive(Debug, Clone)]
pub struct CompositorInfo {
    /// Type of the backend
    pub backend_type: BackendType,
    /// Type of the renderer
    pub renderer_type: RendererType,
    /// Whether the compositor is active
    pub active: bool,
    /// Number of outputs
    pub outputs: usize,
    /// Number of surfaces
    pub surfaces: usize,
    /// Number of seats
    pub seats: usize,
}

/// Convenience creation functions
impl Compositor {
    /// Creates a headless compositor for testing purposes.
    ///
    /// # Arguments
    ///
    /// * `width` - Width of the compositor.
    /// * `height` - Height of the compositor.
    ///
    /// # Returns
    ///
    /// A `Result` containing the new headless compositor instance or an error message.
    pub fn headless(width: u32, height: u32) -> Result<Self, String> {
        let config = CompositorConfig {
            backend_type: BackendType::Headless,
            width,
            height,
            ..Default::default()
        };
        Self::new(config)
    }
    
    /// Creates a nested Wayland compositor.
    ///
    /// # Arguments
    ///
    /// * `display` - Name of the display to connect to.
    ///
    /// # Returns
    ///
    /// A `Result` containing the new nested Wayland compositor instance or an error message.
    pub fn nested(display: &str) -> Result<Self, String> {
        let config = CompositorConfig {
            backend_type: BackendType::Wayland,
            display_name: Some(display.to_string()),
            ..Default::default()
        };
        Self::new(config)
    }
    
    /// Creates a DRM compositor.
    ///
    /// # Arguments
    ///
    /// * `device` - Path of the DRM device to use.
    ///
    /// # Returns
    ///
    /// A `Result` containing the new DRM compositor instance or an error message.
    pub fn drm(device: &str) -> Result<Self, String> {
        let config = CompositorConfig {
            backend_type: BackendType::Drm,
            drm_device: Some(device.to_string()),
            ..Default::default()
        };
        Self::new(config)
    }
}