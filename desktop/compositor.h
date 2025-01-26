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

#include <stdlib.h>
#include <wlr/backend.h>
#include <wlr/render/allocator.h>
#include <wlr/render/wlr_renderer.h>
#include <wlr/types/wlr_output_layout.h>
#include <wlr/types/wlr_compositor.h>
#include <wlr/types/wlr_scene.h>
#include <wlr/types/wlr_xdg_shell.h>
#include <wlr/util/log.h>
#include <wayland-server.h>
#include <libseat.h>
#include <xkbcommon/xkbcommon.h>
#include <wlr/types/wlr_seat.h>
#include <wlr/backend/session.h>
#include <linux/input-event-codes.h>
#include <unistd.h>

typedef struct compositor {
    // Core components
    struct wl_display *display;
    struct wlr_backend *backend;
    struct wlr_allocator *allocator;
    struct wlr_renderer *renderer;
    struct wlr_scene *scene;
    struct wlr_output_layout *output_layout;
    struct wlr_scene_output_layout *scene_layout;
    struct wlr_xdg_shell *xdg_shell;
    struct wlr_session *session;
    struct wlr_seat *seat;

    // Input handling
    struct wlr_keyboard *keyboard;
    struct wlr_input_device *keyboard_device;
    struct wl_listener keyboard_key;
    struct wl_listener keyboard_modifiers;

    // Hardware events
    struct wl_listener new_output;
    struct wl_listener new_input;
} Compositor;

typedef struct {
    struct wlr_output *wlr_output;
    Compositor *comp;
    struct wlr_scene_output *scene_output;
    struct wl_listener frame;
} Output;

Compositor* compositor_create();
int compositor_init(Compositor *comp);
void compositor_destroy(Compositor *comp);
void handle_new_output(struct wl_listener *listener, void *data);
void handle_new_input(struct wl_listener *listener, void *data);

#endif