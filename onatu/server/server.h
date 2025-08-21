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
#include <string.h>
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
#include <wlr/types/wlr_scene.h>
#include <wlr/types/wlr_output.h>
#include <wlr/types/wlr_cursor.h>
#include <wlr/render/allocator.h>
#include <wlr/types/wlr_pointer.h>
#include <wlr/types/wlr_keyboard.h>
#include <linux/input-event-codes.h>
#include <wlr/render/wlr_renderer.h>
#include <wlr/types/wlr_xdg_shell.h>
#include <wlr/types/wlr_compositor.h>
#include <wlr/types/wlr_viewporter.h>
#include <wlr/types/wlr_data_device.h>
#include <wlr/types/wlr_input_device.h>
#include <wlr/types/wlr_output_layout.h>
#include <wlr/types/wlr_subcompositor.h>
#include <wlr/types/wlr_text_input_v3.h>
#include <wlr/types/wlr_screencopy_v1.h>
#include <wlr/types/wlr_xdg_foreign_v2.h>
#include <wlr/types/wlr_layer_shell_v1.h>
#include <wlr/types/wlr_data_control_v1.h>
#include <wlr/types/wlr_input_method_v2.h>
#include <wlr/types/wlr_xcursor_manager.h>
#include <wlr/types/wlr_idle_inhibit_v1.h>
#include <wlr/types/wlr_export_dmabuf_v1.h>
#include <wlr/types/wlr_gamma_control_v1.h>
#include <wlr/types/wlr_presentation_time.h>
#include <wlr/types/wlr_xdg_decoration_v1.h>
#include <wlr/types/wlr_xdg_activation_v1.h>
#include <wlr/types/wlr_relative_pointer_v1.h>
#include <wlr/types/wlr_virtual_keyboard_v1.h>
#include <wlr/types/wlr_fractional_scale_v1.h>
#include <wlr/types/wlr_pointer_gestures_v1.h>
#include <wlr/types/wlr_output_management_v1.h>
#include <wlr/types/wlr_xdg_foreign_registry.h>
#include <wlr/types/wlr_primary_selection_v1.h>
#include <wlr/types/wlr_single_pixel_buffer_v1.h>
#include <wlr/types/wlr_pointer_constraints_v1.h>
#include <wlr/types/wlr_output_power_management_v1.h>
#include <wlr/types/wlr_keyboard_shortcuts_inhibit_v1.h>
#include <wlr/types/wlr_foreign_toplevel_management_v1.h>

#define MAX_DESKTOPS 4
#define TITLEBAR_HEIGHT 28
#define DEFAULT_WINDOW_WIDTH 600
#define DEFAULT_WINDOW_HEIGHT 400

enum onatu_cursor_mode {
	ONATU_CURSOR_MOVE,
	ONATU_CURSOR_RESIZE,
	ONATU_CURSOR_PASSTHROUGH,
};

struct onatu_inhibitor {
    struct wl_list link;
    struct wlr_idle_inhibitor_v1 *wlr_inhibitor;
    struct wl_listener destroy;
};


enum layout_mode { LAYOUT_STACK, LAYOUT_TILE, LAYOUT_FLOAT, LAYOUT_MONOCLE };

struct onatu_server {
	struct wlr_scene *scene;
	struct wlr_backend *backend;
	struct wl_display *wl_display;
	struct wlr_renderer *renderer;
	struct wlr_allocator *allocator;
	struct wlr_scene_output_layout *scene_layout;

	// Snap layout overlay (Win+Z)
	struct wlr_scene_tree *snap_overlay;
	struct wlr_scene_rect *snap_rects[3];
	int snap_menu_visible;

	struct wl_list toplevels;
	struct wl_list minimized_toplevels;
	struct wlr_xdg_shell *xdg_shell;
	struct wl_listener new_xdg_popup;
	struct wl_listener new_text_input;
	struct wlr_viewporter *viewporter;
	struct wl_listener new_xdg_toplevel;
	struct wl_listener new_input_method;
	struct wl_listener new_export_dmabuf;
	struct wl_listener new_xdg_decoration;
	struct wl_listener new_virtual_keyboard;
	struct wlr_xdg_foreign_v2 *xdg_foreign_v2;
	struct wlr_presentation *presentation_time;
	struct wlr_xdg_activation_v1 *xdg_activation;
	struct wlr_screencopy_manager_v1 *screencopy_mgr;
	struct wlr_text_input_manager_v3 *text_input_mgr;
	struct wlr_data_control_manager_v1 *data_control_mgr;
	struct wlr_idle_inhibit_manager_v1 *idle_inhibit_mgr;
	struct wlr_input_method_manager_v2 *input_method_mgr;
	struct wlr_pointer_gestures_v1 *pointer_gestures_mgr;
	struct wlr_xdg_foreign_registry *xdg_foreign_registry;
	struct wlr_gamma_control_manager_v1 *gamma_control_mgr;
	struct wlr_export_dmabuf_manager_v1 *export_dmabuf_mgr;
	struct wlr_xdg_decoration_manager_v1 *xdg_decoration_mgr;
	struct wlr_output_power_manager_v1 *output_power_manager_v1;
	struct wlr_virtual_keyboard_manager_v1 *virtual_keyboard_mgr;
	struct wlr_fractional_scale_manager_v1 *fractional_scale_mgr;
	struct wlr_single_pixel_buffer_manager_v1 *single_pixel_buffer_mgr;
	struct wlr_primary_selection_v1_device_manager *primary_selection_mgr;
	struct wlr_keyboard_shortcuts_inhibit_manager_v1 *keyboard_shortcuts_inhibit_mgr;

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

	struct wl_listener new_layer_surface;
	struct wlr_layer_shell_v1 *layer_shell;

	struct wl_list inhibitors;
	struct wl_listener new_inhibitor;
	struct wlr_output_manager_v1 *output_manager_v1;
	struct wlr_pointer_constraints_v1 *pointer_constraints;
	struct wlr_relative_pointer_manager_v1 *relative_pointer_manager;
	struct wlr_foreign_toplevel_manager_v1 *foreign_toplevel_manager;

	struct wl_listener pointer_swipe_end;
	struct wl_listener pointer_pinch_end;
	struct wl_listener pointer_swipe_begin;
	struct wl_listener pointer_pinch_begin;
	struct wl_listener pointer_swipe_update;
	struct wl_listener pointer_pinch_update;

	struct wlr_text_input_v3 *active_text_input;
	struct wlr_input_method_v2 *active_input_method;

	int current_desktop;
	enum layout_mode layout;
	struct wl_list desktops[MAX_DESKTOPS];
	struct onatu_toplevel *last_focused[MAX_DESKTOPS];
};

struct onatu_output {
	struct wl_list link;
	struct wl_listener frame;
	struct wl_listener destroy;
	struct onatu_server *server;
	struct wlr_output *wlr_output;
	struct wl_listener request_state;
};

typedef struct onatu_toplevel {
	struct wl_list link;
	struct wl_listener map;
	struct wl_listener unmap;
	struct wl_listener commit;
	struct wl_listener destroy;
	struct onatu_server *server;
	struct wlr_box saved_geometry;
	struct wl_listener request_move;
	struct wl_listener ack_configure;
	struct wl_listener request_resize;
	struct wl_listener request_maximize;
	struct wl_listener request_minimize;
	struct wl_listener request_fullscreen;

	int configured_width;
	int configured_height;
	uint32_t last_configure_serial;

	struct wlr_scene_tree *scene_tree;
	struct wlr_scene_tree *decoration_tree;
	struct wlr_xdg_toplevel *xdg_toplevel;
	struct wlr_foreign_toplevel_handle_v1 *foreign_toplevel_handle;

	float scale;
	int minimized;
	float opacity;
	int animating;
	int is_maximized;
	int is_fullscreen;
	float scale_speed;
	float target_scale;
	float target_opacity;
	float animation_speed;
	int saved_scene_x, saved_scene_y;
	struct wlr_scene_rect *shadow_rect;
	
	int border_width;
	struct wlr_scene_rect *border_top;
	struct wlr_scene_rect *border_left;
	struct wlr_scene_rect *border_right;
	struct wlr_scene_rect *border_bottom; 
	struct wlr_scene_rect *titlebar_rect;
	
	struct wlr_scene_rect *app_icon_rect;
	char app_id[64];
	
	struct wlr_scene_rect *btn_min_rect;
	struct wlr_scene_rect *btn_max_rect;
	struct wlr_scene_rect *btn_close_rect;
	
	int saved_minimized_scene_x, saved_minimized_scene_y;
	int saved_minimized_width, saved_minimized_height;
	int minimizing;
	int restoring;
	int destroyed; // 1 if destroyed, 0 otherwise
} onatu_toplevel;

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
void move_toplevel_to_desktop(struct onatu_server *server, struct onatu_toplevel *toplevel, int target_desktop);
struct onatu_toplevel *desktop_toplevel_at(struct onatu_server *server, double lx, double ly, struct wlr_surface **surface, double *sx, double *sy);

// Window constraint functions
void constrain_window_position(struct onatu_server *server, struct onatu_toplevel *toplevel, int *x, int *y);
void constrain_window_size(struct onatu_server *server, struct onatu_toplevel *toplevel, int *width, int *height);
struct wlr_box get_usable_output_area(struct onatu_server *server, struct wlr_output *output);

// Window minimize functions
void restore_toplevel(struct onatu_toplevel *toplevel);
void minimize_toplevel(struct onatu_toplevel *toplevel);
void toggle_toplevel_minimize(struct onatu_toplevel *toplevel);
void restore_toplevel_from_maximize(struct onatu_toplevel *toplevel);
void restore_one_minimized(struct onatu_server *server);

void snap_focused_window(struct onatu_server *server, int direction);
void fullscreen_focused_window(struct onatu_server *server);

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
void server_new_inhibitor(struct wl_listener *listener, void *data);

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
void server_new_text_input(struct wl_listener *listener, void *data);
void server_new_input_method(struct wl_listener *listener, void *data);
void server_new_layer_surface(struct wl_listener *listener, void *data);
void server_new_export_dmabuf(struct wl_listener *listener, void *data);
void server_new_xdg_decoration(struct wl_listener *listener, void *data);
void server_new_virtual_keyboard(struct wl_listener *listener, void *data);

void server_new_pointer_swipe_end(struct wl_listener *listener, void *data);
void server_new_pointer_pinch_end(struct wl_listener *listener, void *data);
void server_new_pointer_pinch_begin(struct wl_listener *listener, void *data);
void server_new_pointer_swipe_begin(struct wl_listener *listener, void *data);
void server_new_pointer_swipe_update(struct wl_listener *listener, void *data);
void server_new_pointer_pinch_update(struct wl_listener *listener, void *data);

void arrange_tiled_layout(struct onatu_server *server);
void switch_desktop(struct onatu_server *server, int new_desktop);
void arrange_float_layout(struct onatu_server *server);
void arrange_monocle_layout(struct onatu_server *server);

#endif // ONATU_SERVER_H