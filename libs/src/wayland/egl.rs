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

use libc::{c_int, c_void};
use core::ptr;
use super::core::{wl_egl_window, wl_egl_display};

/// Represents an EGL surface.
#[repr(C)]
pub struct wl_egl_surface {
    _private: [u8; 0],
}

/// wl_egl_window structure
#[repr(C)]
pub struct wl_egl_window {
    surface: *mut c_void,
    width: c_int,
    height: c_int,
}

/// Creates a new EGL window.
///
/// # Arguments
///
/// * `surface` - A pointer to the surface.
/// * `width` - The width of the window.
/// * `height` - The height of the window.
///
/// # Returns
///
/// A pointer to the newly created EGL window, or a null pointer if creation fails.
#[no_mangle]
pub extern "C" fn wl_egl_window_create(
    surface: *mut c_void,
    width: c_int,
    height: c_int,
) -> *mut wl_egl_window {
    if surface.is_null() || width <= 0 || height <= 0 {
        return ptr::null_mut();
    }
    
    let window = Box::new(wl_egl_window {
        surface,
        width,
        height,
    });
    
    Box::into_raw(window)
}

/// Destroys an EGL window.
///
/// # Arguments
///
/// * `window` - A pointer to the EGL window to be destroyed.
#[no_mangle]
pub extern "C" fn wl_egl_window_destroy(window: *mut wl_egl_window) {
    if !window.is_null() {
        unsafe { drop(Box::from_raw(window)) };
    }
}

/// Resizes an EGL window.
///
/// # Arguments
///
/// * `window` - A pointer to the EGL window to be resized.
/// * `width` - The new width of the window.
/// * `height` - The new height of the window.
/// * `dx` - The horizontal offset.
/// * `dy` - The vertical offset.
#[no_mangle]
pub extern "C" fn wl_egl_window_resize(
    window: *mut wl_egl_window,
    width: c_int,
    height: c_int,
    dx: c_int,
    dy: c_int,
) {
    if window.is_null() || width <= 0 || height <= 0 {
        return;
    }
    
    unsafe {
        (*window).width = width;
        (*window).height = height;
    }
}

/// Gets the EGL display.
///
/// # Arguments
///
/// * `_display` - A pointer to the display.
///
/// # Returns
///
/// A pointer to the EGL display, or a null pointer if the operation fails.
#[no_mangle]
pub extern "C" fn wl_egl_get_display(_display: *mut c_void) -> *mut wl_egl_display {
    ptr::null_mut()
}

/// Creates an EGL surface.
///
/// # Arguments
///
/// * `_window` - A pointer to the EGL window.
/// * `_config` - A pointer to the EGL configuration.
///
/// # Returns
///
/// A pointer to the newly created EGL surface, or a null pointer if creation fails.
#[no_mangle]
pub extern "C" fn wl_egl_create_surface(
    _window: *mut wl_egl_window,
    _config: *mut c_void,
) -> *mut wl_egl_surface {
    ptr::null_mut()
}

/// Destroys an EGL surface.
///
/// # Arguments
///
/// * `_surface` - A pointer to the EGL surface to be destroyed.
#[no_mangle]
pub extern "C" fn wl_egl_destroy_surface(_surface: *mut wl_egl_surface) {}