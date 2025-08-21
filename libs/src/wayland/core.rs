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

use libc::{c_char, c_int, c_void};

/// Wayland object interface
#[repr(C)]
pub struct wl_interface {
    /// The name of the interface
    pub name: *const c_char,
    /// The version of the interface
    pub version: c_int,
    /// The number of methods in the interface
    pub method_count: c_int,
    /// Pointer to the methods of the interface
    pub methods: *const wl_message,
    /// The number of events in the interface
    pub event_count: c_int,
    /// Pointer to the events of the interface
    pub events: *const wl_message,
}

/// Wayland message
#[repr(C)]
pub struct wl_message {
    /// The name of the message
    pub name: *const c_char,
    /// The signature of the message
    pub signature: *const c_char,
    /// Pointer to the types of the message
    pub types: *const *const wl_interface,
}

/// Wayland listener
#[repr(C)]
pub struct wl_listener {
    /// Link to the next and previous listeners in the list
    pub link: wl_list,
    /// Callback function to be notified when an event occurs
    pub notify: Option<extern "C" fn(*mut wl_listener, *mut c_void)>,
}

/// Wayland linked list
#[repr(C)]
pub struct wl_list {
    /// Pointer to the previous element in the list
    pub prev: *mut wl_list,
    /// Pointer to the next element in the list
    pub next: *mut wl_list,
}

/// Wayland display
#[repr(C)]
pub struct wl_display {
    _private: [u8; 0],
}

/// Wayland client
#[repr(C)]
pub struct wl_client {
    _private: [u8; 0],
}

/// Wayland resource
#[repr(C)]
pub struct wl_resource {
    _private: [u8; 0],
}

/// Wayland global object
#[repr(C)]
pub struct wl_global {
    _private: [u8; 0],
}

/// Wayland callback
#[repr(C)]
pub struct wl_callback {
    _private: [u8; 0],
}

/// Wayland EGL window
#[repr(C)]
pub struct wl_egl_window {
    _private: [u8; 0],
}

/// Wayland EGL display
#[repr(C)]
pub struct wl_egl_display {
    _private: [u8; 0],
}

/// Initialize a linked list.
///
/// # Safety
/// This function is unsafe because it deals with raw pointers.
///
/// # Arguments
/// * `list` - A mutable pointer to the linked list to be initialized.
#[inline]
pub unsafe fn wl_list_init(list: *mut wl_list) {
    (*list).prev = list;
    (*list).next = list;
}

/// Insert an element into the linked list.
///
/// # Safety
/// This function is unsafe because it deals with raw pointers.
///
/// # Arguments
/// * `list` - A mutable pointer to the list where the element will be inserted.
/// * `elm` - A mutable pointer to the element to be inserted.
#[inline]
pub unsafe fn wl_list_insert(list: *mut wl_list, elm: *mut wl_list) {
    (*elm).prev = list;
    (*elm).next = (*list).next;
    (*(*list).next).prev = elm;
    (*list).next = elm;
}

/// Remove an element from the linked list.
///
/// # Safety
/// This function is unsafe because it deals with raw pointers.
///
/// # Arguments
/// * `elm` - A mutable pointer to the element to be removed.
#[inline]
pub unsafe fn wl_list_remove(elm: *mut wl_list) {
    (*(*elm).prev).next = (*elm).next;
    (*(*elm).next).prev = (*elm).prev;
}

/// Check if a linked list is empty.
///
/// # Safety
/// This function is unsafe because it deals with raw pointers.
///
/// # Arguments
/// * `list` - A constant pointer to the linked list to be checked.
///
/// # Returns
/// `true` if the list is empty, `false` otherwise.
#[inline]
pub unsafe fn wl_list_empty(list: *const wl_list) -> bool {
    (*list).next == list as *mut wl_list
}

/// Get the pointer to the containing struct.
///
/// # Safety
/// This function is unsafe because it deals with raw pointers and performs pointer arithmetic.
///
/// # Type Parameters
/// * `T` - The type of the containing struct.
///
/// # Arguments
/// * `ptr` - A constant pointer to the `wl_list` member.
/// * `sample` - A constant pointer to a sample of type `T`.
/// * `member` - A constant pointer to the `wl_list` member within the sample.
///
/// # Returns
/// A mutable pointer to the containing struct of type `T`.
#[inline]
pub unsafe fn wl_container_of<T>(ptr: *const wl_list, sample: *const T, member: *const wl_list) -> *mut T {
    let offset = (member as usize) - (sample as usize);
    (ptr as *mut u8).offset(-(offset as isize)) as *mut T
}

/// Traverse a linked list.
///
/// This macro iterates over all elements in a linked list.
///
/// # Macro Parameters
/// * `$pos` - The identifier to use as the current position in the loop.
/// * `$head` - The expression representing the head of the linked list.
/// * `$member` - The identifier of the `wl_list` member in the struct type.
/// * `$type` - The type of the struct contained in the linked list.
#[macro_export]
macro_rules! wl_list_for_each {
    ($pos:ident, $head:expr, $member:ident, $type:ty) => {
        let mut $pos = unsafe { $crate::wayland::core::wl_container_of(
            (*$head).next,
            core::ptr::null::<$type>(),
                &core::mem::MaybeUninit::<$type>::uninit().$member as *const _
        ) };
        while (unsafe { &(*$pos).$member } as *const _) != $head {
            // Process the element
            $pos = unsafe { $crate::wayland::core::wl_container_of(
                (*&(*$pos).$member).next,
                core::ptr::null::<$type>(),
                &core::mem::MaybeUninit::<$type>::uninit().$member as *const _
            ) };
        }
    };
}

// Implement Sync and Send for raw pointer types
unsafe impl Sync for wl_interface {}
unsafe impl Send for wl_interface {}
unsafe impl Sync for wl_message {}
unsafe impl Send for wl_message {}
unsafe impl Sync for wl_list {}
unsafe impl Send for wl_list {}
unsafe impl Sync for wl_listener {}
unsafe impl Send for wl_listener {}
unsafe impl Sync for wl_resource {}
unsafe impl Send for wl_resource {}
unsafe impl Sync for wl_client {}
unsafe impl Send for wl_client {}
unsafe impl Sync for wl_display {}
unsafe impl Send for wl_display {}
unsafe impl Sync for wl_global {}
unsafe impl Send for wl_global {}
unsafe impl Sync for wl_callback {}
unsafe impl Send for wl_callback {}