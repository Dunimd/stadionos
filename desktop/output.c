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

#include "output.h"
#include <wlr/render/allocator.h>
#include <wlr/render/wlr_renderer.h>
#include <wlr/util/log.h>
#include <stdio.h>

static void output_frame_notify(struct wl_listener *listener, void *data);

void output_init(struct onatu_output *output, struct wlr_output *wlr_output, 
                 struct wlr_allocator *allocator, struct wlr_renderer *renderer) {
    output->wlr_output = wlr_output;

    if (!wlr_output_init_render(wlr_output, allocator, renderer)) {
        wlr_log(WLR_ERROR, "Failed to initialize output renderer");
        return;
    }

    struct wlr_output_mode *mode = wlr_output_preferred_mode(wlr_output);
    if (mode) {
        wlr_output_set_mode(wlr_output, mode);
        wlr_output_commit(wlr_output);
    }

    output->frame.notify = output_frame_notify;
    wl_signal_add(&wlr_output->events.frame, &output->frame);
    wlr_output_create_global(wlr_output);
    printf("Output initialized: %s\n", wlr_output->name);
}

static void output_frame_notify(struct wl_listener *listener, void *data) {
    (void)data;
    struct onatu_output *output = wl_container_of(listener, output, frame);
    struct wlr_output *wlr_output = output->wlr_output;

    // 使用正确的渲染器对象
    struct wlr_renderer *renderer = output->compositor->renderer;

    wlr_output_attach_render(wlr_output, NULL);
    wlr_renderer_begin(renderer, wlr_output->width, wlr_output->height);

    float color[4] = {0.2f, 0.2f, 0.2f, 1.0f};
    wlr_renderer_clear(renderer, color);

    wlr_renderer_end(renderer);
    wlr_output_commit(wlr_output);
}