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

#ifndef EPOCHOS_OUTPUT_H
#define EPOCHOS_OUTPUT_H

#include <stdio.h>
#include <drm_fourcc.h>
#include <wlr/util/log.h>
#include <wlr/render/egl.h>
#include <wlr/backend/drm.h>
#include <wlr/types/wlr_output.h>
#include <wlr/render/allocator.h>
#include <wlr/render/wlr_renderer.h>

#include "compositor.h"

struct onatu_output {
    struct wlr_output *wlr_output;
    struct wl_listener frame;
    struct wl_list link;
    struct onatu_compositor *compositor;
    struct onatu_window *active_window;
};

void output_init(struct onatu_output *output, struct wlr_output *wlr_output,
                 struct wlr_allocator *allocator, struct wlr_renderer *renderer,
                 struct onatu_compositor *compositor);

#endif // EPOCHOS_OUTPUT_H