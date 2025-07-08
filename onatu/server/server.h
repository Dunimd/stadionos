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

#ifndef ONATU_SERVER_H
#define ONATU_SERVER_H

#include <time.h>
#include <stdio.h>
#include <assert.h>
#include <getopt.h>
#include <stdlib.h>
#include <unistd.h>
#include <stdbool.h>
#include <wlr/backend.h>
#include <wlr/util/log.h>
#include <wlr/types/wlr_seat.h>
#include <wlr/types/wlr_scene.h>
#include <wayland-server-core.h>
#include <xkbcommon/xkbcommon.h>
#include <wlr/types/wlr_output.h>
#include <wlr/types/wlr_cursor.h>
#include <wlr/render/allocator.h>
#include <wlr/types/wlr_pointer.h>
#include <wlr/types/wlr_keyboard.h>
#include <wlr/render/wlr_renderer.h>
#include <wlr/types/wlr_xdg_shell.h>
#include <wlr/types/wlr_compositor.h>
#include <wlr/types/wlr_data_device.h>
#include <wlr/types/wlr_input_device.h>
#include <wlr/types/wlr_output_layout.h>
#include <wlr/types/wlr_subcompositor.h>
#include <wlr/types/wlr_layer_shell_v1.h>
#include <wlr/types/wlr_xcursor_manager.h>
#include <wlr/types/wlr_relative_pointer_v1.h>
#include <wlr/types/wlr_output_management_v1.h>
#include <wlr/types/wlr_pointer_constraints_v1.h>
#include <wlr/types/wlr_foreign_toplevel_management_v1.h>

/* For brevity's sake, struct members are annotated where they are used. */
enum onatu_cursor_mode {
	ONATU_CURSOR_MOVE,
	ONATU_CURSOR_RESIZE,
	ONATU_CURSOR_PASSTHROUGH,
};

struct onatu_server {
	struct wlr_scene *scene;
	struct wlr_backend *backend;
	struct wl_display *wl_display;
	struct wlr_renderer *renderer;
	struct wlr_allocator *allocator;
	struct wlr_scene_output_layout *scene_layout;

	struct wl_list toplevels;
	struct wlr_xdg_shell *xdg_shell;
	struct wl_listener new_xdg_popup;
	struct wl_listener new_xdg_toplevel;

	struct wlr_cursor *cursor;
	struct wl_listener cursor_axis;
	struct wl_listener cursor_frame;
	struct wl_listener cursor_motion;
	struct wl_listener cursor_button;
	struct wlr_xcursor_manager *cursor_mgr;
	struct wl_listener cursor_motion_absolute;

	struct wlr_seat *seat;
	double grab_x, grab_y;
	uint32_t resize_edges;
	struct wl_list keyboards;
	struct wlr_box grab_geobox;
	struct wl_listener new_input;
	struct wl_listener request_cursor;
	enum onatu_cursor_mode cursor_mode;
	struct onatu_toplevel *grabbed_toplevel;
	struct wl_listener request_set_selection;

	struct wl_list outputs;
	struct wl_listener new_output;
	struct wlr_output_layout *output_layout;

	struct wlr_layer_shell_v1 *layer_shell;
	struct wl_listener new_layer_surface;

	struct wlr_pointer_constraints_v1 *pointer_constraints;
	struct wlr_relative_pointer_manager_v1 *relative_pointer_manager;
	struct wlr_foreign_toplevel_manager_v1 *foreign_toplevel_manager;
	struct wlr_output_manager_v1 *output_manager_v1;
};

struct onatu_output {
	struct wl_list link;
	struct wl_listener frame;
	struct wl_listener destroy;
	struct onatu_server *server;
	struct wlr_output *wlr_output;
	struct wl_listener request_state;
};

struct onatu_toplevel {
	struct wl_list link;
	struct wl_listener map;
	struct wl_listener unmap;
	struct wl_listener commit;
	struct wl_listener destroy;
	struct onatu_server *server;
	struct wl_listener request_move;
	struct wl_listener request_resize;
	struct wlr_scene_tree *scene_tree;
	struct wl_listener request_maximize;
	struct wl_listener request_fullscreen;
	struct wlr_xdg_toplevel *xdg_toplevel;
	struct wlr_box saved_geometry;
	int saved_scene_x, saved_scene_y;
	int is_maximized;
	int is_fullscreen;
	int minimized;
	struct wl_listener request_minimize;
	struct wlr_foreign_toplevel_handle_v1 *foreign_toplevel_handle;
};

struct onatu_popup {
	struct wl_listener commit;
	struct wl_listener destroy;
	struct wlr_xdg_popup *xdg_popup;
};

struct onatu_keyboard {
	struct wl_list link;
	struct onatu_server *server;
	struct wlr_keyboard *wlr_keyboard;

	struct wl_listener key;
	struct wl_listener destroy;
	struct wl_listener modifiers;
};

/* Function declarations */
void reset_cursor_mode(struct onatu_server *server);
void process_cursor_move(struct onatu_server *server, uint32_t time);
bool handle_keybinding(struct onatu_server *server, xkb_keysym_t sym);
void process_cursor_resize(struct onatu_server *server, uint32_t time);
void process_cursor_motion(struct onatu_server *server, uint32_t time);
void focus_toplevel(struct onatu_toplevel *toplevel, struct wlr_surface *surface);
void begin_interactive(struct onatu_toplevel *toplevel, enum onatu_cursor_mode mode, uint32_t edges);
struct onatu_toplevel *desktop_toplevel_at(struct onatu_server *server, double lx, double ly, struct wlr_surface **surface, double *sx, double *sy);

/* Server initialization */
int server_init(struct onatu_server *server);
void server_finish(struct onatu_server *server);

/* Output functions */
void output_frame(struct wl_listener *listener, void *data);
void output_destroy(struct wl_listener *listener, void *data);
void server_new_output(struct wl_listener *listener, void *data);
void output_request_state(struct wl_listener *listener, void *data);

/* Input functions */
void server_new_input(struct wl_listener *listener, void *data);
void server_cursor_axis(struct wl_listener *listener, void *data);
void keyboard_handle_key(struct wl_listener *listener, void *data);
void seat_request_cursor(struct wl_listener *listener, void *data);
void server_cursor_frame(struct wl_listener *listener, void *data);
void server_cursor_motion(struct wl_listener *listener, void *data);
void server_cursor_button(struct wl_listener *listener, void *data);
void keyboard_handle_destroy(struct wl_listener *listener, void *data);
void keyboard_handle_modifiers(struct wl_listener *listener, void *data);
void seat_request_set_selection(struct wl_listener *listener, void *data);
void server_cursor_motion_absolute(struct wl_listener *listener, void *data);
void server_new_pointer(struct onatu_server *server, struct wlr_input_device *device);
void server_new_keyboard(struct onatu_server *server, struct wlr_input_device *device);

/* Toplevel functions */
void xdg_toplevel_map(struct wl_listener *listener, void *data);
void xdg_toplevel_unmap(struct wl_listener *listener, void *data);
void xdg_toplevel_commit(struct wl_listener *listener, void *data);
void server_new_xdg_toplevel(struct wl_listener *listener, void *data);
void xdg_toplevel_request_move(struct wl_listener *listener, void *data);
void xdg_toplevel_request_resize(struct wl_listener *listener, void *data);
void xdg_toplevel_destroy_handler(struct wl_listener *listener, void *data);
void xdg_toplevel_request_maximize(struct wl_listener *listener, void *data);
void xdg_toplevel_request_fullscreen(struct wl_listener *listener, void *data);

/* Popup functions */
void xdg_popup_commit(struct wl_listener *listener, void *data);
void server_new_xdg_popup(struct wl_listener *listener, void *data);
void xdg_popup_destroy_handler(struct wl_listener *listener, void *data);

/* Layer Surface functions */
void server_new_layer_surface(struct wl_listener *listener, void *data);

#endif // ONATU_SERVER_H