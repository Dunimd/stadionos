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

#include <wlr/backend.h>
#include <wlr/render/wlr_renderer.h>
#include <wlr/types/wlr_output.h>
#include <wlr/types/wlr_input_device.h>
#include <wlr/types/wlr_keyboard.h>
#include <wlr/types/wlr_pointer.h>
#include <wlr/types/wlr_seat.h>
#include <wayland-server-core.h>
#include "output.h"

struct onatu_compositor {
    struct wl_display *display;
    struct wlr_backend *backend;
    struct wlr_renderer *renderer;
    struct wlr_allocator *allocator;

    struct wl_listener new_output;
    struct wl_listener new_input;

    struct wlr_seat *seat;
    struct wl_list keyboards;
    struct wl_list pointers;

    struct wl_list outputs;
};

void compositor_init(struct onatu_compositor *compositor);
int compositor_run(struct onatu_compositor *compositor);
void compositor_destroy(struct onatu_compositor *compositor);

void keyboard_add(struct onatu_compositor *compositor, struct wlr_input_device *device);
void pointer_add(struct onatu_compositor *compositor, struct wlr_input_device *device);

#endif //EPOCHOS_COMPOSITOR_H