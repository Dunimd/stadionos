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
use super::core::{wl_display, wl_client, wl_resource, wl_global, wl_interface};
use crate::alloc::boxed::Box;
use crate::alloc::vec::Vec;

/// Display server state
#[repr(C)]
pub struct wl_display {
    running: bool,
    clients: Vec<*mut wl_client>,
    globals: Vec<*mut wl_global>,
    next_id: u32,
}

/// Client connection state
#[repr(C)]
pub struct wl_client {
    fd: c_int,
    display: *mut wl_display,
    resources: Vec<*mut wl_resource>,
}

/// Global object registration
#[repr(C)]
pub struct wl_global {
    interface: *const wl_interface,
    version: c_int,
    data: *mut c_void,
    bind: extern "C" fn(*mut wl_client, *mut c_void, u32, c_int),
    name: u32,
}

/// Resource object
#[repr(C)]
pub struct wl_resource {
    client: *mut wl_client,
    interface: *const wl_interface,
    version: c_int,
    id: u32,
    user_data: *mut c_void,
}

/// 创建显示对象
#[no_mangle]
pub extern "C" fn wl_display_create() -> *mut wl_display {
    let display = Box::new(wl_display {
        running: false,
        clients: Vec::new(),
        globals: Vec::new(),
        next_id: 1,
    });
    Box::into_raw(display)
}

/// 销毁显示对象
#[no_mangle]
pub extern "C" fn wl_display_destroy(display: *mut wl_display) {
    if !display.is_null() {
        unsafe { drop(Box::from_raw(display)) };
    }
}

/// 运行显示事件循环
#[no_mangle]
pub extern "C" fn wl_display_run(display: *mut wl_display) {
    if display.is_null() {
        return;
    }
    
    let display = unsafe { &mut *display };
    display.running = true;
    
    // 模拟事件循环运行
    while display.running {
        // 在实际实现中，这里会处理事件
        break;
    }
}

/// 终止显示事件循环
#[no_mangle]
pub extern "C" fn wl_display_terminate(display: *mut wl_display) {
    if !display.is_null() {
        unsafe { (*display).running = false };
    }
}

/// 刷新显示客户端
#[no_mangle]
pub extern "C" fn wl_display_flush_clients(display: *mut wl_display) {
    if display.is_null() {
        return;
    }
    
    let display = unsafe { &mut *display };
    // 模拟刷新所有客户端
    for client_ptr in &display.clients {
        if !client_ptr.is_null() {
            // 实际实现中会发送待处理事件
        }
    }
}

/// 创建客户端
#[no_mangle]
pub extern "C" fn wl_client_create(display: *mut wl_display, fd: c_int) -> *mut wl_client {
    if display.is_null() || fd < 0 {
        return ptr::null_mut();
    }
    
    let display = unsafe { &mut *display };
    let client = Box::new(wl_client {
        fd,
        display,
        resources: Vec::new(),
    });
    
    let client_ptr = Box::into_raw(client);
    display.clients.push(client_ptr);
    client_ptr
}

/// 销毁客户端
#[no_mangle]
pub extern "C" fn wl_client_destroy(client: *mut wl_client) {
    if client.is_null() {
        return;
    }
    
    let client = unsafe { &mut *client };
    let display = unsafe { &mut *client.display };
    
    // 从显示客户端列表中移除
    display.clients.retain(|&c| c != client);
    
    // 销毁所有资源
    for resource in &client.resources {
        if !resource.is_null() {
            unsafe { drop(Box::from_raw(*resource)) };
        }
    }
    
    unsafe { drop(Box::from_raw(client)) };
}

/// 获取客户端的显示对象
#[no_mangle]
pub extern "C" fn wl_client_get_display(client: *mut wl_client) -> *mut wl_display {
    if client.is_null() {
        return ptr::null_mut();
    }
    unsafe { (*client).display }
}

/// 添加全局对象
#[no_mangle]
pub extern "C" fn wl_global_create(
    display: *mut wl_display,
    interface: *const wl_interface,
    version: c_int,
    data: *mut c_void,
    bind: extern "C" fn(*mut wl_client, *mut c_void, u32, c_int),
) -> *mut wl_global {
    if display.is_null() || interface.is_null() || version <= 0 {
        return ptr::null_mut();
    }
    
    let display = unsafe { &mut *display };
    let global = Box::new(wl_global {
        interface,
        version,
        data,
        bind,
        name: display.next_id,
    });
    
    display.next_id += 1;
    let global_ptr = Box::into_raw(global);
    display.globals.push(global_ptr);
    global_ptr
}

/// 销毁全局对象
#[no_mangle]
pub extern "C" fn wl_global_destroy(global: *mut wl_global) {
    if global.is_null() {
        return;
    }
    
    let global = unsafe { &mut *global };
    let display = unsafe { &mut *global.bind as *mut wl_display };
    
    // 从全局列表中移除
    if !display.is_null() {
        unsafe { (*display).globals.retain(|&g| g != global) };
    }
    
    unsafe { drop(Box::from_raw(global)) };
}

/// 创建资源
#[no_mangle]
pub extern "C" fn wl_resource_create(
    client: *mut wl_client,
    interface: *const wl_interface,
    version: c_int,
    id: u32,
) -> *mut wl_resource {
    if client.is_null() || interface.is_null() || version <= 0 || id == 0 {
        return ptr::null_mut();
    }
    
    let client = unsafe { &mut *client };
    let resource = Box::new(wl_resource {
        client,
        interface,
        version,
        id,
        user_data: ptr::null_mut(),
    });
    
    let resource_ptr = Box::into_raw(resource);
    client.resources.push(resource_ptr);
    resource_ptr
}

/// 销毁资源
#[no_mangle]
pub extern "C" fn wl_resource_destroy(resource: *mut wl_resource) {
    if resource.is_null() {
        return;
    }
    
    let resource = unsafe { &mut *resource };
    let client = unsafe { &mut *resource.client };
    
    // 从客户端资源列表中移除
    client.resources.retain(|&r| r != resource);
    
    unsafe { drop(Box::from_raw(resource)) };
}

/// 获取资源的客户端
#[no_mangle]
pub extern "C" fn wl_resource_get_client(resource: *mut wl_resource) -> *mut wl_client {
    if resource.is_null() {
        return ptr::null_mut();
    }
    unsafe { (*resource).client }
}

/// 获取资源的ID
#[no_mangle]
pub extern "C" fn wl_resource_get_id(resource: *mut wl_resource) -> u32 {
    if resource.is_null() {
        return 0;
    }
    unsafe { (*resource).id }
}

/// 设置资源的用户数据
#[no_mangle]
pub extern "C" fn wl_resource_set_user_data(resource: *mut wl_resource, data: *mut c_void) {
    if !resource.is_null() {
        unsafe { (*resource).user_data = data };
    }
}

/// 获取资源的用户数据
#[no_mangle]
pub extern "C" fn wl_resource_get_user_data(resource: *mut wl_resource) -> *mut c_void {
    if resource.is_null() {
        return ptr::null_mut();
    }
    unsafe { (*resource).user_data }
}

/// 获取资源的接口
#[no_mangle]
pub extern "C" fn wl_resource_get_interface(resource: *mut wl_resource) -> *const wl_interface {
    if resource.is_null() {
        return ptr::null();
    }
    unsafe { (*resource).interface }