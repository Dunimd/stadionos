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

#ifndef ONATU_SERVER_COMPOSITOR_H
#define ONATU_SERVER_COMPOSITOR_H

#include <time.h>
#include <stdio.h>
#include <unistd.h>
#include <stdlib.h>
#include <assert.h>
#include <getopt.h>
#include <stdbool.h>
#include <wlr/backend.h>
#include <wlr/util/log.h>
#include <wlr/types/wlr_seat.h>
#include <wayland-server-core.h>
#include <xkbcommon/xkbcommon.h>
#include <wlr/types/wlr_scene.h>
#include <wayland-server-core.h>
#include <wlr/types/wlr_cursor.h>
#include <wlr/render/allocator.h>
#include <wlr/types/wlr_output.h>
#include <wlr/types/wlr_pointer.h>
#include <wlr/types/wlr_keyboard.h>
#include <wlr/types/wlr_xdg_shell.h>
#include <wlr/render/wlr_renderer.h>
#include <wlr/types/wlr_compositor.h>
#include <wlr/types/wlr_data_device.h>
#include <wlr/types/wlr_input_device.h>
#include <wlr/types/wlr_output_layout.h>
#include <wlr/types/wlr_subcompositor.h>
#include <wlr/types/wlr_xcursor_manager.h>
#include <wlr/types/wlr_input_method_v2.h>
#include <wlr/types/wlr_xdg_decoration_v1.h>
#include <wlr/types/wlr_virtual_keyboard_v1.h>

#include "seat.h"
#include "popup.h"
#include "input.h"
#include "output.h"
#include "cursor.h"
#include "toplevel.h"

enum Onatu_cursor_mode {
	ONATU_CURSOR_PASSTHROUGH,
	ONATU_CURSOR_MOVE,
	ONATU_CURSOR_RESIZE,
};

typedef struct OnatuCompositor OnatuCompositor;
typedef struct OnatuToplevel OnatuToplevel;
typedef struct OnatuOutput OnatuOutput;
typedef struct OnatuKeyboard OnatuKeyboard;

struct OnatuCompositor {
	struct wl_display *wl_display;
	struct wlr_backend *backend;
	struct wlr_renderer *renderer;
	struct wlr_allocator *allocator;
	struct wlr_scene *scene;
	struct wlr_scene_output_layout *scene_layout;

	struct wlr_xdg_shell *xdg_shell;
	struct wl_listener new_xdg_toplevel;
	struct wl_listener new_xdg_popup;
	struct wl_list toplevels;

	struct wlr_cursor *cursor;
	struct wlr_xcursor_manager *cursor_mgr;
	struct wl_listener cursor_motion;
	struct wl_listener cursor_motion_absolute;
	struct wl_listener cursor_button;
	struct wl_listener cursor_axis;
	struct wl_listener cursor_frame;

	struct wlr_seat *seat;
	struct wl_listener new_input;
	struct wl_listener request_cursor;
	struct wl_listener request_set_selection;
	struct wl_list keyboards;
	enum   Onatu_cursor_mode cursor_mode;
	struct Onatu_toplevel *grabbed_toplevel;
	double grab_x, grab_y;
	struct wlr_box grab_geobox;
	uint32_t resize_edges;

	struct wlr_output_layout *output_layout;
	struct wl_list outputs;
	struct wl_listener new_output;

	struct wlr_xdg_decoration_manager_v1 *xdg_decoration_mgr;
	struct wlr_xdg_decoration_manager_v1 *deco_mgr;
	struct wlr_xdg_output_manager_v1 *xdg_output_mgr;
	struct wlr_input_method_manager_v2 *input_method_mgr;
    struct wlr_virtual_keyboard_manager_v1 *virtual_keyboard_mgr;
	struct wl_listener deco_listener;
};

struct Onatu_output {
	struct wl_list link;
	struct OnatuCompositor *server;
	struct wlr_output *wlr_output;
	struct wl_listener frame;
	struct wl_listener request_state;
	struct wl_listener destroy;
};

struct Onatu_toplevel {
	struct wl_list link;
	struct OnatuCompositor *server;
	struct wlr_xdg_toplevel *xdg_toplevel;
	struct wlr_scene_tree *scene_tree;
	struct wl_listener map;
	struct wl_listener unmap;
	struct wl_listener commit;
	struct wl_listener destroy;
	struct wl_listener request_move;
	struct wl_listener request_resize;
	struct wl_listener request_maximize;
	struct wl_listener request_fullscreen;
	struct wlr_scene_rect *decoration;
	struct wl_listener destroy_listener;
};

struct Onatu_popup {
	struct wlr_xdg_popup *xdg_popup;
	struct wlr_scene_tree *scene_tree;
	struct wl_listener commit;
	struct wl_listener destroy;
	struct wl_listener reposition;
};

struct Onatu_keyboard {
	struct wl_list link;
	struct OnatuCompositor *server;
	struct wlr_keyboard *wlr_keyboard;

	struct wl_listener modifiers;
	struct wl_listener key;
	struct wl_listener destroy;
};

void server_new_xdg_toplevel(struct wl_listener *listener, void *data);
void server_new_xdg_popup(struct wl_listener *listener, void *data);
struct Onatu_toplevel *desktop_toplevel_at(struct OnatuCompositor *server, double lx, double ly, struct wlr_surface **surface, double *sx, double *sy);

#endif //ONATU_SERVER_COMPOSITOR_H