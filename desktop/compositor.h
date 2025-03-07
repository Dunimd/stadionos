/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of EpochOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

#ifndef EPOCHOS_COMPOSITOR_H
#define EPOCHOS_COMPOSITOR_H

#include <stdio.h>
#include <errno.h>
#include <signal.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/un.h>
#include <sys/socket.h>
#include <wlr/backend.h>
#include <wlr/backend/drm.h>
#include <wlr/backend/multi.h>
#include <wlr/types/wlr_seat.h>
#include <wlr/backend/wayland.h>
#include <wayland-server-core.h>
#include <wlr/backend/session.h>
#include <xkbcommon/xkbcommon.h>
#include <wlr/types/wlr_matrix.h>
#include <wlr/render/allocator.h>
#include <wlr/types/wlr_output.h>
#include <wlr/types/wlr_pointer.h>
#include <wlr/types/wlr_keyboard.h>
#include <wlr/types/wlr_xdg_shell.h>
#include <wlr/render/wlr_renderer.h>
#include <linux/input-event-codes.h>
#include <wlr/types/wlr_input_device.h>

#include "output.h"

#define WORKSPACE_COUNT 4

struct onatu_window;

typedef enum {
    LAYOUT_TILED,
    LAYOUT_STACKED,
    LAYOUT_FLOATING
} WindowLayoutType;

struct onatu_compositor {
    struct wl_display *display;
    struct wlr_backend *backend;
    struct wlr_renderer *renderer;
    struct wlr_allocator *allocator;

    struct wl_listener new_output;
    struct wl_listener new_input;
    struct wl_listener new_xdg_surface;

    struct wlr_seat *seat;
    struct wl_list keyboards;
    struct wl_list pointers;
    struct wl_list outputs;
    struct wl_list windows;
    struct wl_list workspaces[WORKSPACE_COUNT];

    struct wlr_xdg_shell *xdg_shell;

    struct onatu_window *focused_window;
    struct onatu_window *grabbed_window;
    int grab_x, grab_y;
    int cursor_x, cursor_y;

    WindowLayoutType layout_type;
    int current_workspace;
};

struct onatu_window {
    struct wlr_xdg_surface *xdg_surface;
    struct wl_listener destroy;
    struct wl_listener map;
    struct wl_listener commit;
    struct wl_list link;

    bool is_focused;
    bool is_maximized;
    bool is_fullscreen;
    bool is_floating;
    bool is_mapped;
    int x, y;
    int width, height;
    int workspace;

    struct onatu_compositor *compositor;
};

void compositor_init(struct onatu_compositor *compositor);
int compositor_run(struct onatu_compositor *compositor);
void compositor_destroy(struct onatu_compositor *compositor);

void keyboard_add(struct onatu_compositor *compositor, struct wlr_input_device *device);
void pointer_add(struct onatu_compositor *compositor, struct wlr_input_device *device);

void focus_window(struct onatu_compositor *compositor, struct onatu_window *window);
void tile_windows(struct onatu_compositor *compositor);
void stack_windows(struct onatu_compositor *compositor);
void float_window(struct onatu_window *window);
void maximize_window(struct onatu_compositor *compositor, struct onatu_window *window);
void unmaximize_window(struct onatu_window *window);

void handle_window_destroy(struct wl_listener *listener, void *data);
void handle_window_map(struct wl_listener *listener, void *data);
void handle_window_commit(struct wl_listener *listener, void *data);

void update_workspace(struct onatu_compositor *compositor);

#endif // EPOCHOS_COMPOSITOR_H