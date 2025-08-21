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
use crate::wlroots::{Buffer, Region};
use crate::alloc::string::{String, ToString};


/// Seat structure for input handling
pub struct Seat {
    /// The name of the seat.
    pub name: String,
    /// The capabilities of the seat.
    pub capabilities: u32,
    /// The keyboards associated with the seat.
    pub keyboards: Vec<Keyboard>,
    /// The pointers associated with the seat.
    pub pointers: Vec<Pointer>,
    /// The touch devices associated with the seat.
    pub touch: Vec<Touch>,
}

/// Creates a new `Seat` instance.
///
/// # Arguments
///
/// * `name` - The name of the seat.
impl Seat {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            capabilities: 0,
            keyboards: Vec::new(),
            pointers: Vec::new(),
            touch: Vec::new(),
        }
    }

    /// Adds a keyboard to the seat.
    pub fn add_keyboard(&mut self, keyboard: Keyboard) {
        self.keyboards.push(keyboard);
        self.capabilities |= 1;
    }

    /// Adds a pointer to the seat.
    pub fn add_pointer(&mut self, pointer: Pointer) {
        self.pointers.push(pointer);
        self.capabilities |= 2;
    }

    /// Adds a touch device to the seat.
    pub fn add_touch(&mut self, touch: Touch) {
        self.touch.push(touch);
        self.capabilities |= 4;
    }

    /// Removes a keyboard by index.
    pub fn remove_keyboard(&mut self, index: usize) -> Option<Keyboard> {
        if index < self.keyboards.len() {
            let keyboard = self.keyboards.remove(index);
            if self.keyboards.is_empty() {
                self.capabilities &= !1;
            }
            Some(keyboard)
        } else {
            None
        }
    }

    /// Removes a pointer by index.
    pub fn remove_pointer(&mut self, index: usize) -> Option<Pointer> {
        if index < self.pointers.len() {
            let pointer = self.pointers.remove(index);
            if self.pointers.is_empty() {
                self.capabilities &= !2;
            }
            Some(pointer)
        } else {
            None
        }
    }

    /// Removes a touch device by index.
    pub fn remove_touch(&mut self, index: usize) -> Option<Touch> {
        if index < self.touch.len() {
            let touch = self.touch.remove(index);
            if self.touch.is_empty() {
                self.capabilities &= !4;
            }
            Some(touch)
        } else {
            None
        }
    }

    /// Gets the number of keyboards.
    pub fn keyboard_count(&self) -> usize {
        self.keyboards.len()
    }

    /// Gets the number of pointers.
    pub fn pointer_count(&self) -> usize {
        self.pointers.len()
    }

    /// Gets the number of touch devices.
    pub fn touch_count(&self) -> usize {
        self.touch.len()
    }

    /// Checks if the seat has keyboard capability.
    pub fn has_keyboard(&self) -> bool {
        (self.capabilities & 1) != 0
    }

    /// Checks if the seat has pointer capability.
    pub fn has_pointer(&self) -> bool {
        (self.capabilities & 2) != 0
    }

    /// Checks if the seat has touch capability.
    pub fn has_touch(&self) -> bool {
        (self.capabilities & 4) != 0
    }

    /// Gets the seat name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Renames the seat.
    pub fn rename(&mut self, new_name: &str) {
        self.name = new_name.to_string();
    }

    /// Clears all devices.
    pub fn clear_devices(&mut self) {
        self.keyboards.clear();
        self.pointers.clear();
        self.touch.clear();
        self.capabilities = 0;
    }

    /// Gets a keyboard by index.
    pub fn get_keyboard(&self, index: usize) -> Option<&Keyboard> {
        self.keyboards.get(index)
    }

    /// Gets a mutable keyboard by index.
    pub fn get_keyboard_mut(&mut self, index: usize) -> Option<&mut Keyboard> {
        self.keyboards.get_mut(index)
    }

    /// Gets a pointer by index.
    pub fn get_pointer(&self, index: usize) -> Option<&Pointer> {
        self.pointers.get(index)
    }

    /// Gets a mutable pointer by index.
    pub fn get_pointer_mut(&mut self, index: usize) -> Option<&mut Pointer> {
        self.pointers.get_mut(index)
    }

    /// Gets a touch device by index.
    pub fn get_touch(&self, index: usize) -> Option<&Touch> {
        self.touch.get(index)
    }

    /// Gets a mutable touch device by index.
    pub fn get_touch_mut(&mut self, index: usize) -> Option<&mut Touch> {
        self.touch.get_mut(index)
    }
}

/// Keyboard device
pub struct Keyboard {
    /// The keymap of the keyboard.
    pub keymap: Vec<u8>,
    /// The repeat rate and delay of the keyboard. (rate, delay)
    pub repeat_info: (i32, i32),
    /// The modifiers of the keyboard.
    pub modifiers: KeyboardModifiers,
}

impl Keyboard {
    /// Creates a new keyboard with default values.
    pub fn new() -> Self {
        Self {
            keymap: Vec::new(),
            repeat_info: (25, 600),
            modifiers: KeyboardModifiers::new(),
        }
    }

    /// Sets the keymap from a byte array.
    pub fn set_keymap(&mut self, keymap: Vec<u8>) {
        self.keymap = keymap;
    }

    /// Gets the keymap as a slice.
    pub fn keymap(&self) -> &[u8] {
        &self.keymap
    }

    /// Sets the repeat rate and delay.
    pub fn set_repeat_info(&mut self, rate: i32, delay: i32) {
        self.repeat_info = (rate, delay);
    }

    /// Gets the repeat rate.
    pub fn repeat_rate(&self) -> i32 {
        self.repeat_info.0
    }

    /// Gets the repeat delay.
    pub fn repeat_delay(&self) -> i32 {
        self.repeat_info.1
    }

    /// Gets the current modifiers.
    pub fn modifiers(&self) -> &KeyboardModifiers {
        &self.modifiers
    }

    /// Gets the mutable modifiers.
    pub fn modifiers_mut(&mut self) -> &mut KeyboardModifiers {
        &mut self.modifiers
    }

    /// Checks if the keymap is empty.
    pub fn has_keymap(&self) -> bool {
        !self.keymap.is_empty()
    }

    /// Clears the keymap.
    pub fn clear_keymap(&mut self) {
        self.keymap.clear();
    }

    /// Gets the keymap size.
    pub fn keymap_size(&self) -> usize {
        self.keymap.len()
    }
}

/// Keyboard modifiers state
#[derive(Debug, Clone, Copy)]
pub struct KeyboardModifiers {
    /// The depressed modifiers.
    pub depressed: u32,
    /// The latched modifiers.
    pub latched: u32,
    /// The locked modifiers.
    pub locked: u32,
    /// The modifier group.
    pub group: u32,
}

impl KeyboardModifiers {
    /// Creates a new modifiers state with all values set to 0.
    pub fn new() -> Self {
        Self {
            depressed: 0,
            latched: 0,
            locked: 0,
            group: 0,
        }
    }

    /// Sets the depressed modifiers.
    pub fn set_depressed(&mut self, depressed: u32) {
        self.depressed = depressed;
    }

    /// Sets the latched modifiers.
    pub fn set_latched(&mut self, latched: u32) {
        self.latched = latched;
    }

    /// Sets the locked modifiers.
    pub fn set_locked(&mut self, locked: u32) {
        self.locked = locked;
    }

    /// Sets the modifier group.
    pub fn set_group(&mut self, group: u32) {
        self.group = group;
    }

    /// Gets the depressed modifiers.
    pub fn depressed(&self) -> u32 {
        self.depressed
    }

    /// Gets the latched modifiers.
    pub fn latched(&self) -> u32 {
        self.latched
    }

    /// Gets the locked modifiers.
    pub fn locked(&self) -> u32 {
        self.locked
    }

    /// Gets the modifier group.
    pub fn group(&self) -> u32 {
        self.group
    }

    /// Checks if any modifier is active.
    pub fn is_empty(&self) -> bool {
        self.depressed == 0 && self.latched == 0 && self.locked == 0 && self.group == 0
    }

    /// Resets all modifiers to 0.
    pub fn clear(&mut self) {
        self.depressed = 0;
        self.latched = 0;
        self.locked = 0;
        self.group = 0;
    }

    /// Checks if a specific modifier is active.
    pub fn has_modifier(&self, modifier: u32) -> bool {
        (self.depressed & modifier) != 0 ||
        (self.latched & modifier) != 0 ||
        (self.locked & modifier) != 0
    }

    /// Gets the effective modifiers (depressed | latched | locked).
    pub fn effective(&self) -> u32 {
        self.depressed | self.latched | self.locked
    }
}

/// Pointer device
pub struct Pointer {
    /// The x-coordinate of the pointer.
    pub x: f64,
    /// The y-coordinate of the pointer.
    pub y: f64,
    /// The buttons of the pointer.
    pub buttons: Vec<u32>,
}

impl Pointer {
    /// Creates a new pointer at position (0, 0).
    pub fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            buttons: Vec::new(),
        }
    }

    /// Creates a new pointer at the specified position.
    pub fn at(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            buttons: Vec::new(),
        }
    }

    /// Sets the pointer position.
    pub fn set_position(&mut self, x: f64, y: f64) {
        self.x = x;
        self.y = y;
    }

    /// Gets the pointer position.
    pub fn position(&self) -> (f64, f64) {
        (self.x, self.y)
    }

    /// Gets the x-coordinate.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// Gets the y-coordinate.
    pub fn y(&self) -> f64 {
        self.y
    }

    /// Moves the pointer by the given delta.
    pub fn move_by(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }

    /// Presses a button (adds it if not already pressed).
    pub fn press_button(&mut self, button: u32) {
        if !self.buttons.contains(&button) {
            self.buttons.push(button);
        }
    }

    /// Releases a button (removes it if pressed).
    pub fn release_button(&mut self, button: u32) {
        if let Some(pos) = self.buttons.iter().position(|&b| b == button) {
            self.buttons.remove(pos);
        }
    }

    /// Checks if a button is pressed.
    pub fn is_button_pressed(&self, button: u32) -> bool {
        self.buttons.contains(&button)
    }

    /// Gets the number of pressed buttons.
    pub fn pressed_buttons_count(&self) -> usize {
        self.buttons.len()
    }

    /// Clears all pressed buttons.
    pub fn clear_buttons(&mut self) {
        self.buttons.clear();
    }

    /// Gets all pressed buttons.
    pub fn pressed_buttons(&self) -> &[u32] {
        &self.buttons
    }

    /// Checks if any button is pressed.
    pub fn has_any_button_pressed(&self) -> bool {
        !self.buttons.is_empty()
    }

    /// Calculates the distance from another pointer.
    pub fn distance_to(&self, other: &Pointer) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let sum = dx * dx + dy * dy;
        // Babylonian method for square root approximation
        if sum <= 0.0 {
            0.0
        } else {
            let mut guess = sum / 2.0;
            for _ in 0..10 {
                guess = (guess + sum / guess) / 2.0;
            }
            guess
        }
    }

    /// Checks if the pointer is at the origin.
    pub fn is_at_origin(&self) -> bool {
        self.x == 0.0 && self.y == 0.0
    }

    /// Resets the pointer to origin.
    pub fn reset(&mut self) {
        self.x = 0.0;
        self.y = 0.0;
        self.buttons.clear();
    }
}

/// Touch device
pub struct Touch {
    /// The touch slots of the touch device.
    pub slots: Vec<TouchSlot>,
}

impl Touch {
    /// Creates a new touch device with no slots.
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
        }
    }

    /// Adds a new touch slot.
    pub fn add_slot(&mut self, slot: TouchSlot) {
        self.slots.push(slot);
    }

    /// Removes a touch slot by ID.
    pub fn remove_slot(&mut self, id: i32) -> Option<TouchSlot> {
        if let Some(pos) = self.slots.iter().position(|s| s.id == id) {
            Some(self.slots.remove(pos))
        } else {
            None
        }
    }

    /// Gets a touch slot by ID.
    pub fn get_slot(&self, id: i32) -> Option<&TouchSlot> {
        self.slots.iter().find(|s| s.id == id)
    }

    /// Gets a mutable touch slot by ID.
    pub fn get_slot_mut(&mut self, id: i32) -> Option<&mut TouchSlot> {
        self.slots.iter_mut().find(|s| s.id == id)
    }

    /// Gets the number of touch slots.
    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    /// Checks if any touch slot is active (down).
    pub fn has_active_touch(&self) -> bool {
        self.slots.iter().any(|s| s.down)
    }

    /// Gets all active touch slots.
    pub fn active_slots(&self) -> Vec<&TouchSlot> {
        self.slots.iter().filter(|s| s.down).collect()
    }

    /// Clears all touch slots.
    pub fn clear_slots(&mut self) {
        self.slots.clear();
    }

    /// Updates a touch slot position.
    pub fn update_slot_position(&mut self, id: i32, x: f64, y: f64) -> bool {
        if let Some(slot) = self.get_slot_mut(id) {
            slot.x = x;
            slot.y = y;
            true
        } else {
            false
        }
    }

    /// Sets a touch slot as down.
    pub fn set_slot_down(&mut self, id: i32, down: bool) -> bool {
        if let Some(slot) = self.get_slot_mut(id) {
            slot.down = down;
            true
        } else {
            false
        }
    }

    /// Gets the bounding box of all active touches.
    pub fn bounding_box(&self) -> Option<((f64, f64), (f64, f64))> {
        let active = self.active_slots();
        if active.is_empty() {
            return None;
        }

        let min_x = active.iter().map(|s| s.x).fold(f64::INFINITY, f64::min);
        let max_x = active.iter().map(|s| s.x).fold(f64::NEG_INFINITY, f64::max);
        let min_y = active.iter().map(|s| s.y).fold(f64::INFINITY, f64::min);
        let max_y = active.iter().map(|s| s.y).fold(f64::NEG_INFINITY, f64::max);

        Some(((min_x, min_y), (max_x, max_y)))
    }
}

/// Touch slot information
#[derive(Debug, Clone, Copy)]
pub struct TouchSlot {
    /// The ID of the touch slot.
    pub id: i32,
    /// The x-coordinate of the touch point.
    pub x: f64,
    /// The y-coordinate of the touch point.
    pub y: f64,
    /// Whether the touch point is down.
    pub down: bool,
}

impl TouchSlot {
    /// Creates a new touch slot.
    pub fn new(id: i32, x: f64, y: f64) -> Self {
        Self {
            id,
            x,
            y,
            down: false,
        }
    }

    /// Creates a new touch slot that is already down.
    pub fn down(id: i32, x: f64, y: f64) -> Self {
        Self {
            id,
            x,
            y,
            down: true,
        }
    }

    /// Sets the position of the touch slot.
    pub fn set_position(&mut self, x: f64, y: f64) {
        self.x = x;
        self.y = y;
    }

    /// Gets the position of the touch slot.
    pub fn position(&self) -> (f64, f64) {
        (self.x, self.y)
    }

    /// Sets the down state.
    pub fn set_down(&mut self, down: bool) {
        self.down = down;
    }

    /// Checks if the touch is down.
    pub fn is_down(&self) -> bool {
        self.down
    }

    /// Gets the ID of the touch slot.
    pub fn id(&self) -> i32 {
        self.id
    }

    /// Calculates the distance to another touch slot.
    pub fn distance_to(&self, other: &TouchSlot) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let sum = dx * dx + dy * dy;
        // Babylonian method for square root approximation
        if sum <= 0.0 {
            0.0
        } else {
            let mut guess = sum / 2.0;
            for _ in 0..10 {
                guess = (guess + sum / guess) / 2.0;
            }
            guess
        }
    }

    /// Moves the touch slot by the given delta.
    pub fn move_by(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }

    /// Checks if this touch slot is at the same position as another.
    pub fn is_at(&self, x: f64, y: f64) -> bool {
        (self.x - x).abs() < f64::EPSILON && (self.y - y).abs() < f64::EPSILON
    }
}

/// XDG shell toplevel
pub struct XdgToplevel {
    /// The title of the toplevel surface.
    pub title: Option<String>,
    /// The application ID of the toplevel surface.
    pub app_id: Option<String>,
    /// Whether the toplevel surface is maximized.
    pub maximized: bool,
    /// Whether the toplevel surface is minimized.
    pub minimized: bool,
    /// Whether the toplevel surface is fullscreen.
    pub fullscreen: bool,
    /// The parent ID of the toplevel surface.
    pub parent: Option<u32>,
}

/// Creates a new `XdgToplevel` instance with default values.
impl XdgToplevel {
    pub fn new() -> Self {
        Self {
            title: None,
            app_id: None,
            maximized: false,
            minimized: false,
            fullscreen: false,
            parent: None,
        }
    }

    /// Sets the title of the toplevel.
    pub fn set_title(&mut self, title: &str) {
        self.title = Some(title.to_string());
    }

    /// Clears the title.
    pub fn clear_title(&mut self) {
        self.title = None;
    }

    /// Gets the title if set.
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// Sets the application ID.
    pub fn set_app_id(&mut self, app_id: &str) {
        self.app_id = Some(app_id.to_string());
    }

    /// Clears the application ID.
    pub fn clear_app_id(&mut self) {
        self.app_id = None;
    }

    /// Gets the application ID if set.
    pub fn app_id(&self) -> Option<&str> {
        self.app_id.as_deref()
    }

    /// Sets the maximized state.
    pub fn set_maximized(&mut self, maximized: bool) {
        self.maximized = maximized;
    }

    /// Checks if maximized.
    pub fn is_maximized(&self) -> bool {
        self.maximized
    }

    /// Sets the minimized state.
    pub fn set_minimized(&mut self, minimized: bool) {
        self.minimized = minimized;
    }

    /// Checks if minimized.
    pub fn is_minimized(&self) -> bool {
        self.minimized
    }

    /// Sets the fullscreen state.
    pub fn set_fullscreen(&mut self, fullscreen: bool) {
        self.fullscreen = fullscreen;
    }

    /// Checks if fullscreen.
    pub fn is_fullscreen(&self) -> bool {
        self.fullscreen
    }

    /// Sets the parent ID.
    pub fn set_parent(&mut self, parent: u32) {
        self.parent = Some(parent);
    }

    /// Clears the parent ID.
    pub fn clear_parent(&mut self) {
        self.parent = None;
    }

    /// Gets the parent ID if set.
    pub fn parent(&self) -> Option<u32> {
        self.parent
    }

    /// Checks if this is a child window.
    pub fn has_parent(&self) -> bool {
        self.parent.is_some()
    }

    /// Toggles the maximized state.
    pub fn toggle_maximized(&mut self) {
        self.maximized = !self.maximized;
    }

    /// Toggles the minimized state.
    pub fn toggle_minimized(&mut self) {
        self.minimized = !self.minimized;
    }

    /// Toggles the fullscreen state.
    pub fn toggle_fullscreen(&mut self) {
        self.fullscreen = !self.fullscreen;
    }

    /// Checks if the window is in any special state.
    pub fn is_in_special_state(&self) -> bool {
        self.maximized || self.minimized || self.fullscreen
    }

    /// Resets all states to default.
    pub fn reset_states(&mut self) {
        self.maximized = false;
        self.minimized = false;
        self.fullscreen = false;
    }
}

/// Layer shell layer types
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub enum LayerShellLayer {
    /// Background layer
    Background = 0,
    /// Bottom layer
    Bottom = 1,
    /// Top layer
    Top = 2,
    /// Overlay layer
    Overlay = 3,
}

/// Layer surface
pub struct LayerSurface {
    /// The layer of the layer surface.
    pub layer: LayerShellLayer,
    /// The namespace of the layer surface.
    pub namespace: Option<String>,
    /// The anchor of the layer surface.
    pub anchor: u32,
    /// The exclusive zone of the layer surface.
    pub exclusive_zone: i32,
    /// The margin of the layer surface. (left, right, top, bottom)
    pub margin: (i32, i32, i32, i32),
    /// The keyboard interactivity of the layer surface.
    pub keyboard_interactivity: u32,
}

/// Creates a new `LayerSurface` instance with default values.
impl LayerSurface {
    pub fn new() -> Self {
        Self {
            layer: LayerShellLayer::Top,
            namespace: None,
            anchor: 0,
            exclusive_zone: 0,
            margin: (0, 0, 0, 0),
            keyboard_interactivity: 0,
        }
    }

    /// Sets the layer.
    pub fn set_layer(&mut self, layer: LayerShellLayer) {
        self.layer = layer;
    }

    /// Gets the current layer.
    pub fn layer(&self) -> LayerShellLayer {
        self.layer
    }

    /// Sets the namespace.
    pub fn set_namespace(&mut self, namespace: &str) {
        self.namespace = Some(namespace.to_string());
    }

    /// Clears the namespace.
    pub fn clear_namespace(&mut self) {
        self.namespace = None;
    }

    /// Gets the namespace if set.
    pub fn namespace(&self) -> Option<&str> {
        self.namespace.as_deref()
    }

    /// Sets the anchor.
    pub fn set_anchor(&mut self, anchor: u32) {
        self.anchor = anchor;
    }

    /// Gets the anchor.
    pub fn anchor(&self) -> u32 {
        self.anchor
    }

    /// Sets the exclusive zone.
    pub fn set_exclusive_zone(&mut self, zone: i32) {
        self.exclusive_zone = zone;
    }

    /// Gets the exclusive zone.
    pub fn exclusive_zone(&self) -> i32 {
        self.exclusive_zone
    }

    /// Sets the margin.
    pub fn set_margin(&mut self, left: i32, right: i32, top: i32, bottom: i32) {
        self.margin = (left, right, top, bottom);
    }

    /// Gets the margin.
    pub fn margin(&self) -> (i32, i32, i32, i32) {
        self.margin
    }

    /// Sets the keyboard interactivity.
    pub fn set_keyboard_interactivity(&mut self, interactivity: u32) {
        self.keyboard_interactivity = interactivity;
    }

    /// Gets the keyboard interactivity.
    pub fn keyboard_interactivity(&self) -> u32 {
        self.keyboard_interactivity
    }

    /// Checks if the layer surface has a namespace.
    pub fn has_namespace(&self) -> bool {
        self.namespace.is_some()
    }

    /// Checks if the layer surface is anchored to the left.
    pub fn is_anchored_left(&self) -> bool {
        (self.anchor & 1) != 0
    }

    /// Checks if the layer surface is anchored to the right.
    pub fn is_anchored_right(&self) -> bool {
        (self.anchor & 2) != 0
    }

    /// Checks if the layer surface is anchored to the top.
    pub fn is_anchored_top(&self) -> bool {
        (self.anchor & 4) != 0
    }

    /// Checks if the layer surface is anchored to the bottom.
    pub fn is_anchored_bottom(&self) -> bool {
        (self.anchor & 8) != 0
    }

    /// Checks if the layer surface has exclusive zone.
    pub fn has_exclusive_zone(&self) -> bool {
        self.exclusive_zone != 0
    }

    /// Checks if the layer surface has keyboard interactivity.
    pub fn has_keyboard_interactivity(&self) -> bool {
        self.keyboard_interactivity != 0
    }

    /// Resets all properties to default.
    pub fn reset(&mut self) {
        self.layer = LayerShellLayer::Top;
        self.namespace = None;
        self.anchor = 0;
        self.exclusive_zone = 0;
        self.margin = (0, 0, 0, 0);
        self.keyboard_interactivity = 0;
    }
}

/// Data device manager
pub struct DataDeviceManager {
    /// The current selection.
    pub selection: Option<DataSource>,
    /// The current primary selection.
    pub primary_selection: Option<DataSource>,
}

/// Creates a new `DataDeviceManager` instance with default values.
impl DataDeviceManager {
    pub fn new() -> Self {
        Self {
            selection: None,
            primary_selection: None,
        }
    }

    /// Sets the current selection.
    pub fn set_selection(&mut self, source: DataSource) {
        self.selection = Some(source);
    }

    /// Clears the current selection.
    pub fn clear_selection(&mut self) {
        self.selection = None;
    }

    /// Gets the current selection.
    pub fn selection(&self) -> Option<&DataSource> {
        self.selection.as_ref()
    }

    /// Takes the current selection.
    pub fn take_selection(&mut self) -> Option<DataSource> {
        self.selection.take()
    }

    /// Sets the primary selection.
    pub fn set_primary_selection(&mut self, source: DataSource) {
        self.primary_selection = Some(source);
    }

    /// Clears the primary selection.
    pub fn clear_primary_selection(&mut self) {
        self.primary_selection = None;
    }

    /// Gets the primary selection.
    pub fn primary_selection(&self) -> Option<&DataSource> {
        self.primary_selection.as_ref()
    }

    /// Takes the primary selection.
    pub fn take_primary_selection(&mut self) -> Option<DataSource> {
        self.primary_selection.take()
    }

    /// Checks if there is a selection.
    pub fn has_selection(&self) -> bool {
        self.selection.is_some()
    }

    /// Checks if there is a primary selection.
    pub fn has_primary_selection(&self) -> bool {
        self.primary_selection.is_some()
    }

    /// Clears all selections.
    pub fn clear_all(&mut self) {
        self.selection = None;
        self.primary_selection = None;
    }

    /// Checks if any selection exists.
    pub fn has_any_selection(&self) -> bool {
        self.selection.is_some() || self.primary_selection.is_some()
    }
}

/// Data source for clipboard
pub struct DataSource {
    /// The MIME types supported by the data source.
    pub mime_types: Vec<String>,
    /// The actions supported by the data source.
    pub actions: u32,
}

impl DataSource {
    /// Creates a new data source with no MIME types and no actions.
    pub fn new() -> Self {
        Self {
            mime_types: Vec::new(),
            actions: 0,
        }
    }

    /// Adds a MIME type.
    pub fn add_mime_type(&mut self, mime_type: &str) {
        if !self.mime_types.contains(&mime_type.to_string()) {
            self.mime_types.push(mime_type.to_string());
        }
    }

    /// Removes a MIME type.
    pub fn remove_mime_type(&mut self, mime_type: &str) {
        if let Some(pos) = self.mime_types.iter().position(|m| m == mime_type) {
            self.mime_types.remove(pos);
        }
    }

    /// Checks if a MIME type is supported.
    pub fn supports_mime_type(&self, mime_type: &str) -> bool {
        self.mime_types.contains(&mime_type.to_string())
    }

    /// Gets all MIME types.
    pub fn mime_types(&self) -> &[String] {
        &self.mime_types
    }

    /// Gets the number of MIME types.
    pub fn mime_type_count(&self) -> usize {
        self.mime_types.len()
    }

    /// Clears all MIME types.
    pub fn clear_mime_types(&mut self) {
        self.mime_types.clear();
    }

    /// Sets the supported actions.
    pub fn set_actions(&mut self, actions: u32) {
        self.actions = actions;
    }

    /// Gets the supported actions.
    pub fn actions(&self) -> u32 {
        self.actions
    }

    /// Checks if an action is supported.
    pub fn supports_action(&self, action: u32) -> bool {
        (self.actions & action) != 0
    }

    /// Adds an action.
    pub fn add_action(&mut self, action: u32) {
        self.actions |= action;
    }

    /// Removes an action.
    pub fn remove_action(&mut self, action: u32) {
        self.actions &= !action;
    }

    /// Checks if any MIME type is supported.
    pub fn has_mime_types(&self) -> bool {
        !self.mime_types.is_empty()
    }

    /// Checks if any action is supported.
    pub fn has_actions(&self) -> bool {
        self.actions != 0
    }

    /// Clears all actions.
    pub fn clear_actions(&mut self) {
        self.actions = 0;
    }

    /// Resets the data source to initial state.
    pub fn reset(&mut self) {
        self.mime_types.clear();
        self.actions = 0;
    }
}

/// Presentation time protocol
#[derive(Debug, Clone, Copy)]
pub struct PresentationFeedback {
    /// The ID of the surface.
    pub surface_id: u32,
    /// The seconds part of the timestamp.
    pub tv_sec: u64,
    /// The nanoseconds part of the timestamp.
    pub tv_nsec: u32,
    /// The refresh rate.
    pub refresh: u32,
    /// The sequence number.
    pub seq: u64,
    /// The flags.
    pub flags: u32,
}

/// Output power management
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub enum OutputPowerMode {
    /// Power off mode
    Off = 0,
    /// Power on mode
    On = 1,
}

/// Screencopy protocol
pub struct ScreencopyFrame {
    /// The buffer of the screencopy frame.
    pub buffer: Option<Buffer>,
    /// The damage region of the screencopy frame.
    pub damage: Region,
    /// Whether the frame includes damage information.
    pub with_damage: bool,
}

/// Creates a new `ScreencopyFrame` instance with default values.
impl ScreencopyFrame {
    pub fn new() -> Self {
        Self {
            buffer: None,
            damage: Region::new(),
            with_damage: false,
        }
    }
}