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

use core::ptr;
use libc::{c_char, c_int, c_void};
use super::core::{wl_interface, wl_message};
use crate::alloc::boxed::Box;
use crate::alloc::vec::Vec;

/// Wayland display connection state
#[repr(C)]
pub struct wl_display {
    fd: c_int,
    connected: bool,
    error: c_int,
}

/// Wayland proxy object
#[repr(C)]
pub struct wl_proxy {
    id: u32,
    interface: *const wl_interface,
    user_data: *mut c_void,
    version: u32,
}

/// Wayland event queue
#[repr(C)]
pub struct wl_event_queue {
    events: Vec<WaylandEvent>,
}

#[derive(Debug)]
struct WaylandEvent {
    #[allow(dead_code)]
    object_id: u32,
    #[allow(dead_code)]
    opcode: u16,
    #[allow(dead_code)]
    data: Vec<u8>,
}

/// Callback function type
/// Wayland dispatcher function type
pub type WlDispatcherFunc = extern "C" fn(*const c_void, *mut c_void, u32, *const wl_message) -> c_int;

/// Connect to the display server.
///
/// # Arguments
/// * `name` - A pointer to the name of the display server to connect to.
///
/// # Returns
/// A pointer to the `wl_display` object if successful, or a null pointer otherwise.
#[no_mangle]
pub extern "C" fn wl_display_connect(name: *const c_char) -> *mut wl_display {
    let _display_name = if name.is_null() {
        ":0"
    } else {
        unsafe { core::ffi::CStr::from_ptr(name).to_str().unwrap_or(":0") }
    };
    
    // 模拟连接到Wayland显示服务器
    let display = Box::new(wl_display {
        fd: 1, // 模拟文件描述符
        connected: true,
        error: 0,
    });
    
    Box::into_raw(display)
}

/// Disconnect from the display server.
///
/// # Arguments
/// * `display` - A pointer to the `wl_display` object to disconnect.
/// 销毁显示对象
#[no_mangle]
pub extern "C" fn wl_display_disconnect(display: *mut wl_display) {
    if !display.is_null() {
        unsafe { drop(Box::from_raw(display)) };
    }
}

/// Get the file descriptor of the display.
///
/// # Arguments
/// * `display` - A pointer to the `wl_display` object.
///
/// # Returns
/// The file descriptor of the display if successful, or -1 otherwise.
#[no_mangle]
pub extern "C" fn wl_display_get_fd(display: *mut wl_display) -> c_int {
    if display.is_null() {
        return -1;
    }
    unsafe { (*display).fd }
}

/// Dispatch display events.
///
/// # Arguments
/// * `display` - A pointer to the `wl_display` object.
///
/// # Returns
/// 0 on success.
#[no_mangle]
pub extern "C" fn wl_display_dispatch(display: *mut wl_display) -> c_int {
    if display.is_null() {
        return -1;
    }
    
    // 模拟事件分发
    let display = unsafe { &mut *display };
    if !display.connected {
        return -1;
    }
    
    0
}

/// Poll display events.
///
/// # Arguments
/// * `display` - A pointer to the `wl_display` object.
///
/// # Returns
/// 0 on success.
#[no_mangle]
pub extern "C" fn wl_display_roundtrip(display: *mut wl_display) -> c_int {
    if display.is_null() {
        return -1;
    }
    
    // 模拟roundtrip同步
    let display = unsafe { &mut *display };
    if !display.connected {
        return -1;
    }
    
    0
}

/// Create a proxy object.
///
/// # Arguments
/// * `factory` - A pointer to the proxy factory.
/// * `interface` - A pointer to the interface of the proxy object.
///
/// # Returns
/// A pointer to the newly created proxy object if successful, or a null pointer otherwise.
#[no_mangle]
pub extern "C" fn wl_proxy_create(
    _factory: *mut wl_proxy,
    interface: *const wl_interface,
) -> *mut wl_proxy {
    if interface.is_null() {
        return ptr::null_mut();
    }
    
    static mut NEXT_ID: u32 = 1;
    let id = unsafe {
        let current = NEXT_ID;
        NEXT_ID += 1;
        current
    };
    
    let proxy = Box::new(wl_proxy {
        id,
        interface,
        user_data: ptr::null_mut(),
        version: 1,
    });
    
    Box::into_raw(proxy)
}

/// Destroy a proxy object.
///
/// # Arguments
/// * `proxy` - A pointer to the proxy object to destroy.
/// 销毁代理对象
#[no_mangle]
pub extern "C" fn wl_proxy_destroy(proxy: *mut wl_proxy) {
    if !proxy.is_null() {
        unsafe { drop(Box::from_raw(proxy)) };
    }
}

/// Add a listener to a proxy object.
///
/// # Arguments
/// * `proxy` - A pointer to the proxy object.
/// * `implementation` - A pointer to the implementation function.
/// * `data` - A pointer to the user data.
///
/// # Returns
/// 0 on success.
#[no_mangle]
pub extern "C" fn wl_proxy_add_listener(
    proxy: *mut wl_proxy,
    _implementation: *mut extern "C" fn(),
    data: *mut c_void,
) -> c_int {
    if proxy.is_null() {
        return -1;
    }
    
    let proxy = unsafe { &mut *proxy };
    proxy.user_data = data;
    0
}

/// Get the user data of a proxy object.
///
/// # Arguments
/// * `proxy` - A pointer to the proxy object.
///
/// # Returns
/// A pointer to the user data if successful, or a null pointer otherwise.
#[no_mangle]
pub extern "C" fn wl_proxy_get_user_data(proxy: *mut wl_proxy) -> *mut c_void {
    if proxy.is_null() {
        return ptr::null_mut();
    }
    unsafe { (*proxy).user_data }
}

/// Set the user data of a proxy object.
///
/// # Arguments
/// * `proxy` - A pointer to the proxy object.
/// * `data` - A pointer to the user data to set.
#[no_mangle]
pub extern "C" fn wl_proxy_set_user_data(proxy: *mut wl_proxy, data: *mut c_void) {
    if !proxy.is_null() {
        unsafe { (*proxy).user_data = data };
    }
}

/// Get the ID of a proxy object.
///
/// # Arguments
/// * `proxy` - A pointer to the proxy object.
///
/// # Returns
/// The ID of the proxy object, or 0 if not available.
#[no_mangle]
pub extern "C" fn wl_proxy_get_id(proxy: *mut wl_proxy) -> u32 {
    if proxy.is_null() {
        return 0;
    }
    unsafe { (*proxy).id }
}

/// Get the class name of a proxy object.
///
/// # Arguments
/// * `proxy` - A pointer to the proxy object.
///
/// # Returns
/// A pointer to the class name if successful, or a null pointer otherwise.
#[no_mangle]
pub extern "C" fn wl_proxy_get_class(proxy: *mut wl_proxy) -> *const c_char {
    if proxy.is_null() || unsafe { (*proxy).interface }.is_null() {
        return ptr::null();
    }
    
    unsafe { (*(*proxy).interface).name }
}