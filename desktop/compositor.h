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
#include <wlr/render/allocator.h>
#include <wlr/types/wlr_output.h>
#include <wlr/util/log.h>
#include <wlr/render/wlr_renderer.h>
#include <wlr/types/wlr_compositor.h>
#include <stdlib.h>
#include <wlr/types/wlr_output_layout.h>
#include <wlr/types/wlr_output.h>

// 前置声明
struct wl_display;
struct wlr_compositor;
struct wlr_backend;

typedef struct {
    struct wl_display *display;
    struct wlr_backend *backend;
    struct wlr_allocator *allocator;
    struct wlr_renderer *renderer;
    struct wlr_compositor *compositor;
    struct wlr_output_layout *output_layout;
    struct wl_listener new_output;
} Compositor;

typedef struct {
    struct wlr_output *wlr_output;
    struct wl_listener frame;
    struct wl_listener destroy;
} Output;

Compositor* compositor_create();
void compositor_destroy(Compositor *comp);
void output_init(Output *out, struct wlr_output *wlr_out, Compositor *comp);
void output_deinit(Output *out);

#endif