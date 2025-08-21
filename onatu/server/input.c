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

#include "server.h"
#include <linux/input-event-codes.h>

void keyboard_handle_modifiers(
		struct wl_listener *listener, void *data) {
	/* This event is raised when a modifier key, such as shift or alt, is
	 * pressed. We simply communicate this to the client. */
	struct onatu_keyboard *keyboard =
		wl_container_of(listener, keyboard, modifiers);
	/*
	 * A seat can only have one keyboard, but this is a limitation of the
	 * Wayland protocol - not wlroots. We assign all connected keyboards to the
	 * same seat. You can swap out the underlying wlr_keyboard like this and
	 * wlr_seat handles this transparently.
	 */
	wlr_seat_set_keyboard(keyboard->server->seat, keyboard->wlr_keyboard);
	/* Send modifiers to the client. */
	wlr_seat_keyboard_notify_modifiers(keyboard->server->seat,
		&keyboard->wlr_keyboard->modifiers);
}

void keyboard_handle_key(
		struct wl_listener *listener, void *data) {
	/* This event is raised when a key is pressed or released. */
	struct onatu_keyboard *keyboard =
		wl_container_of(listener, keyboard, key);
	struct onatu_server *server = keyboard->server;
	struct wlr_keyboard_key_event *event = data;
	struct wlr_seat *seat = server->seat;

	/* Translate libinput keycode -> xkbcommon */
	uint32_t keycode = event->keycode + 8;
	/* Get a list of keysyms based on the keymap for this keyboard */
	const xkb_keysym_t *syms;
	int nsyms = xkb_state_key_get_syms(
			keyboard->wlr_keyboard->xkb_state, keycode, &syms);

	bool handled = false;
	uint32_t modifiers = wlr_keyboard_get_modifiers(keyboard->wlr_keyboard);
	if (event->state == WL_KEYBOARD_KEY_STATE_PRESSED) {
		for (int i = 0; i < nsyms; i++) {
			// Windows风格快捷键处理
			if ((modifiers & WLR_MODIFIER_LOGO) && syms[i] == XKB_KEY_z) {
				handled = handle_keybinding(server, XKB_KEY_z) || handled;
			} else if ((modifiers & WLR_MODIFIER_LOGO) &&
					   (syms[i] == XKB_KEY_Left || syms[i] == XKB_KEY_Right || syms[i] == XKB_KEY_Up || syms[i] == XKB_KEY_Down)) {
				handled = handle_keybinding(server, syms[i]) || handled;
			} else if (syms[i] == XKB_KEY_F11) {
				handled = handle_keybinding(server, XKB_KEY_F11) || handled;
			} else if ((modifiers & WLR_MODIFIER_LOGO) && syms[i] == XKB_KEY_r) {
				handled = handle_keybinding(server, XKB_KEY_r) || handled;
			} else if ((modifiers & WLR_MODIFIER_ALT) && syms[i] == XKB_KEY_r) {
				handled = handle_keybinding(server, XKB_KEY_r) || handled;
			} else {
				// 兼容原有Alt+F2/F3/F4等
				if ((modifiers & WLR_MODIFIER_ALT) || (modifiers & WLR_MODIFIER_LOGO) == 0) {
					handled = handle_keybinding(server, syms[i]) || handled;
				}
			}
		}
	}

	if (!handled) {
		/* Otherwise, we pass it along to the client. */
		wlr_seat_set_keyboard(seat, keyboard->wlr_keyboard);
		wlr_seat_keyboard_notify_key(seat, event->time_msec,
			event->keycode, event->state);
	}
}

void keyboard_handle_destroy(struct wl_listener *listener, void *data) {
	/* This event is raised by the keyboard base wlr_input_device to signal
	 * the destruction of the wlr_keyboard. It will no longer receive events
	 * and should be destroyed.
	 */
	struct onatu_keyboard *keyboard =
		wl_container_of(listener, keyboard, destroy);
	wl_list_remove(&keyboard->modifiers.link);
	wl_list_remove(&keyboard->key.link);
	wl_list_remove(&keyboard->destroy.link);
	wl_list_remove(&keyboard->link);
	free(keyboard);
}

void server_new_keyboard(struct onatu_server *server,
		struct wlr_input_device *device) {
	struct wlr_keyboard *wlr_keyboard = wlr_keyboard_from_input_device(device);

	struct onatu_keyboard *keyboard = calloc(1, sizeof(*keyboard));
	keyboard->server = server;
	keyboard->wlr_keyboard = wlr_keyboard;

	/* We need to prepare an XKB keymap and assign it to the keyboard. This
	 * assumes the defaults (e.g. layout = "us"). */
	struct xkb_context *context = xkb_context_new(XKB_CONTEXT_NO_FLAGS);
	struct xkb_keymap *keymap = xkb_keymap_new_from_names(context, NULL,
		XKB_KEYMAP_COMPILE_NO_FLAGS);

	wlr_keyboard_set_keymap(wlr_keyboard, keymap);
	xkb_keymap_unref(keymap);
	xkb_context_unref(context);
	wlr_keyboard_set_repeat_info(wlr_keyboard, 25, 600);

	/* Here we set up listeners for keyboard events. */
	keyboard->modifiers.notify = keyboard_handle_modifiers;
	wl_signal_add(&wlr_keyboard->events.modifiers, &keyboard->modifiers);
	keyboard->key.notify = keyboard_handle_key;
	wl_signal_add(&wlr_keyboard->events.key, &keyboard->key);
	keyboard->destroy.notify = keyboard_handle_destroy;
	wl_signal_add(&device->events.destroy, &keyboard->destroy);

	wlr_seat_set_keyboard(server->seat, keyboard->wlr_keyboard);

	/* And add the keyboard to our list of keyboards */
	wl_list_insert(&server->keyboards, &keyboard->link);
}

void server_new_pointer(struct onatu_server *server,
		struct wlr_input_device *device) {
	if (!server) {
		wlr_log(WLR_ERROR, "server_new_pointer: server is NULL!");
		return;
	}
	if (!server->cursor) {
		wlr_log(WLR_ERROR, "server_new_pointer: server->cursor is NULL! cursor not initialized properly.");
		return;
	}
	if (!device) {
		wlr_log(WLR_ERROR, "server_new_pointer: device is NULL!");
		return;
	}
	
	/* We don't do anything special with pointers. All of our pointer handling
	 * is proxied through wlr_cursor. On another compositor, you might take this
	 * opportunity to do libinput configuration on the device to set
	 * acceleration, etc. */
	wlr_cursor_attach_input_device(server->cursor, device);
}

void server_new_input(struct wl_listener *listener, void *data) {
	if (!listener || !data) {
		wlr_log(WLR_ERROR, "server_new_input: invalid parameters!");
		return;
	}
	
	struct onatu_server *server =
		wl_container_of(listener, server, new_input);
	if (!server) {
		wlr_log(WLR_ERROR, "server_new_input: server is NULL!");
		return;
	}
	
	struct wlr_input_device *device = data;
	if (!device) {
		wlr_log(WLR_ERROR, "server_new_input: device is NULL!");
		return;
	}
	
	/* This event is raised by the backend when a new input device becomes
	 * available. */
	switch (device->type) {
	case WLR_INPUT_DEVICE_KEYBOARD:
		server_new_keyboard(server, device);
		break;
	case WLR_INPUT_DEVICE_POINTER:
		server_new_pointer(server, device);
		break;
	default:
		break;
	}
	/* We need to let the wlr_seat know what our capabilities are, which is
	 * communiciated to the client. In TinyWL we always have a cursor, even if
	 * there are no pointer devices, so we always include that capability. */
	uint32_t caps = WL_SEAT_CAPABILITY_POINTER;
	if (!wl_list_empty(&server->keyboards)) {
		caps |= WL_SEAT_CAPABILITY_KEYBOARD;
	}
	wlr_seat_set_capabilities(server->seat, caps);
}

void seat_request_cursor(struct wl_listener *listener, void *data) {
	struct onatu_server *server = wl_container_of(
			listener, server, request_cursor);
	/* This event is raised by the seat when a client provides a cursor image */
	struct wlr_seat_pointer_request_set_cursor_event *event = data;
	struct wlr_seat_client *focused_client =
		server->seat->pointer_state.focused_client;
	/* This can be sent by any client, so we check to make sure this one is
	 * actually has pointer focus first. */
	if (focused_client == event->seat_client) {
		/* Once we've vetted the client, we can tell the cursor to use the
		 * provided surface as the cursor image. It will set the hardware cursor
		 * on the output that it's currently on and continue to do so as the
		 * cursor moves between outputs. */
		wlr_cursor_set_surface(server->cursor, event->surface,
				event->hotspot_x, event->hotspot_y);
	}
}

void seat_request_set_selection(struct wl_listener *listener, void *data) {
	/* This event is raised by the seat when a client wants to set the selection,
	 * usually when the user copies something. wlroots allows compositors to
	 * ignore such requests if they so choose, but in tinywl we always honor
	 */
	struct onatu_server *server = wl_container_of(
			listener, server, request_set_selection);
	struct wlr_seat_request_set_selection_event *event = data;
	wlr_seat_set_selection(server->seat, event->source, event->serial);
}

void server_cursor_motion(struct wl_listener *listener, void *data) {
	/* This event is forwarded by the cursor when a pointer emits a _relative_
	 * pointer motion event (i.e. a delta) */
	struct onatu_server *server =
		wl_container_of(listener, server, cursor_motion);
	struct wlr_pointer_motion_event *event = data;
	/* The cursor doesn't move unless we tell it to. The cursor automatically
	 * handles constraining the motion to the output layout, as well as any
	 * special configuration applied for the specific input device which
	 * generated the event. You can pass NULL for the device if you want to move
	 * the cursor around without any input. */
	wlr_cursor_move(server->cursor, &event->pointer->base,
			event->delta_x, event->delta_y);
	process_cursor_motion(server, event->time_msec);
}

void server_cursor_motion_absolute(
		struct wl_listener *listener, void *data) {
	/* This event is forwarded by the cursor when a pointer emits an _absolute_
	 * motion event, from 0..1 on each axis. This happens, for example, when
	 * wlroots is running under a Wayland window rather than KMS+DRM, and you
	 * move the mouse over the window. You could enter the window from any edge,
	 * so we have to warp the mouse there. There is also some hardware which
	 * emits these events. */
	struct onatu_server *server =
		wl_container_of(listener, server, cursor_motion_absolute);
	struct wlr_pointer_motion_absolute_event *event = data;
	wlr_cursor_warp_absolute(server->cursor, &event->pointer->base, event->x,
		event->y);
	process_cursor_motion(server, event->time_msec);
}

void server_cursor_button(struct wl_listener *listener, void *data) {
	struct onatu_server *server = wl_container_of(listener, server, cursor_button);
	struct wlr_pointer_button_event *event = data;
	
	if (!server || !event) {
		wlr_log(WLR_ERROR, "server_cursor_button: server or event is NULL");
		return;
	}

	if (server->current_desktop < 0 || server->current_desktop >= MAX_DESKTOPS) {
		wlr_log(WLR_ERROR, "server_cursor_button: current_desktop out of bounds: %d", server->current_desktop);
		return;
	}

	struct wl_list *desktop_list = &server->desktops[server->current_desktop];
	if (!desktop_list) {
		wlr_log(WLR_ERROR, "server_cursor_button: desktop_list is NULL");
		return;
	}
	
	wlr_seat_pointer_notify_button(server->seat, event->time_msec, event->button, event->state);
	double sx, sy;
	struct wlr_surface *surface = NULL;
	struct onatu_toplevel *toplevel = desktop_toplevel_at(server, server->cursor->x, server->cursor->y, &surface, &sx, &sy);
	
	// Check if the returned toplevel is destroyed
	if (toplevel && toplevel->destroyed) {
		wlr_log(WLR_DEBUG, "server_cursor_button: ignoring destroyed toplevel");
		toplevel = NULL;
		surface = NULL;
	}
	
	if (event->state == WL_POINTER_BUTTON_STATE_RELEASED) {
		reset_cursor_mode(server);
	} else if (event->state == WL_POINTER_BUTTON_STATE_PRESSED) {
		// If we didn't find a toplevel through desktop_toplevel_at, try to find one by checking button areas
		if (!toplevel && event->button == BTN_LEFT) {
			struct onatu_toplevel *iter;
			wl_list_for_each(iter, desktop_list, link) {
				// Skip destroyed toplevels
				if (iter->destroyed || !iter->xdg_toplevel || !iter->xdg_toplevel->base || !iter->scene_tree) {
					continue;
				}
				
				struct wlr_box geo_box;
				wlr_xdg_surface_get_geometry(iter->xdg_toplevel->base, &geo_box);
				double win_x = iter->scene_tree->node.x;
				double win_y = iter->scene_tree->node.y;
				double cursor_x = server->cursor->x - win_x;
				double cursor_y = server->cursor->y - win_y;
				
				// Check if cursor is in the titlebar area (including buttons)
				if (cursor_x >= 0 && cursor_x <= geo_box.width && cursor_y >= -TITLEBAR_HEIGHT && cursor_y <= 0) {
					// Check button areas
					int btn_size = 20;
					int btn_margin = 4;
					int btn_close_x = geo_box.width + 1 - btn_margin - btn_size;
					int btn_max_x   = btn_close_x - btn_margin - btn_size;
					int btn_min_x   = btn_max_x   - btn_margin - btn_size;
					int btn_y = -TITLEBAR_HEIGHT + (TITLEBAR_HEIGHT - btn_size) / 2;
					
					if (cursor_x >= btn_min_x && cursor_x < btn_min_x + btn_size &&
					    cursor_y >= btn_y && cursor_y < btn_y + btn_size) {
						wlr_log(WLR_INFO, "[BTN] Minimize button clicked via fallback detection");
						minimize_toplevel(iter);
						return;
					}
					if (cursor_x >= btn_max_x && cursor_x < btn_max_x + btn_size &&
					    cursor_y >= btn_y && cursor_y < btn_y + btn_size) {
						wlr_log(WLR_INFO, "[BTN] Maximize button clicked via fallback detection, is_maximized=%d", iter->is_maximized);
						xdg_toplevel_request_maximize(&iter->request_maximize, NULL);
						return;
					}
					if (cursor_x >= btn_close_x && cursor_x < btn_close_x + btn_size &&
					    cursor_y >= btn_y && cursor_y < btn_y + btn_size) {
						wlr_log(WLR_INFO, "[BTN] Close button clicked via fallback detection");
						wlr_xdg_toplevel_send_close(iter->xdg_toplevel);
						return;
					}
					
					// If we're in titlebar but not on buttons, allow dragging
					toplevel = iter;
					surface = iter->xdg_toplevel->base->surface;
					break;
				}
			}
		}
		
		focus_toplevel(toplevel, surface);
		if (event->button == BTN_LEFT && toplevel) {
			// Additional safety check for destroyed toplevel
			if (toplevel->destroyed || !toplevel->xdg_toplevel || !toplevel->xdg_toplevel->base || !toplevel->scene_tree) {
				wlr_log(WLR_ERROR, "Invalid toplevel structure, cannot process button press");
				return;
			}
			struct wlr_box geo_box;
			wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
			double win_x = toplevel->scene_tree->node.x;
			double win_y = toplevel->scene_tree->node.y;
			double cursor_x = server->cursor->x - win_x;
			double cursor_y = server->cursor->y - win_y;
			if (cursor_x >= 0 && cursor_x <= geo_box.width && cursor_y >= -TITLEBAR_HEIGHT && cursor_y <= 0) {
				begin_interactive(toplevel, ONATU_CURSOR_MOVE, 0);
			}
			if (toplevel->btn_min_rect && toplevel->btn_max_rect && toplevel->btn_close_rect) {
				int btn_size = 20;
				int btn_margin = 4;
				int btn_close_x = geo_box.width + 1 - btn_margin - btn_size;
				int btn_max_x   = btn_close_x - btn_margin - btn_size;
				int btn_min_x   = btn_max_x   - btn_margin - btn_size;
				int btn_y = -TITLEBAR_HEIGHT + (TITLEBAR_HEIGHT - btn_size) / 2;
				if (cursor_x >= btn_min_x && cursor_x < btn_min_x + btn_size &&
				    cursor_y >= btn_y && cursor_y < btn_y + btn_size) {
					minimize_toplevel(toplevel);
					return;
				}
				if (cursor_x >= btn_max_x && cursor_x < btn_max_x + btn_size &&
				    cursor_y >= btn_y && cursor_y < btn_y + btn_size) {
					wlr_log(WLR_INFO, "[BTN] Maximize button clicked, is_maximized=%d", toplevel->is_maximized);
					// Directly call xdg_toplevel_request_maximize with correct parameters
					xdg_toplevel_request_maximize(&toplevel->request_maximize, NULL);
					return;
				}
				if (cursor_x >= btn_close_x && cursor_x < btn_close_x + btn_size &&
				    cursor_y >= btn_y && cursor_y < btn_y + btn_size) {
					wlr_xdg_toplevel_send_close(toplevel->xdg_toplevel);
					return;
				}
			}
		}
	}
}

void server_cursor_axis(struct wl_listener *listener, void *data) {
	wlr_log(WLR_INFO, "server_cursor_axis called, data=%p", data);
	/* This event is forwarded by the cursor when a pointer emits an axis event,
	 * for example when you move the scroll wheel. */
	struct onatu_server *server =
		wl_container_of(listener, server, cursor_axis);
	struct wlr_pointer_axis_event *event = data;
	/* Notify the client with pointer focus of the axis event. */
	wlr_seat_pointer_notify_axis(server->seat,
			event->time_msec, event->orientation, event->delta,
			event->delta_discrete, event->source, event->relative_direction);
}

void server_cursor_frame(struct wl_listener *listener, void *data) {
	/* This event is forwarded by the cursor when a pointer emits an frame
	 * event. Frame events are sent after regular pointer events to group
	 * multiple events together. For instance, two axis events may happen at the
	 * same time, in which case a frame event won't be sent in between. */
	struct onatu_server *server =
		wl_container_of(listener, server, cursor_frame);
	/* Notify the client with pointer focus of the frame event. */
	wlr_seat_pointer_notify_frame(server->seat);
} 