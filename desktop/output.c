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
#include "compositor.h"
#include "graphics.h"

static void output_frame_notify(struct wl_listener *listener, void *data);

void output_init(struct onatu_output *output, struct wlr_output *wlr_output,
                 struct wlr_allocator *allocator, struct wlr_renderer *renderer,
                 struct onatu_compositor *compositor) {
    output->wlr_output = wlr_output;
    output->compositor = compositor;

    if (!wlr_output_init_render(wlr_output, allocator, renderer)) {
        wlr_log(WLR_ERROR, "Failed to initialize output renderer");
        return;
    }

    struct wlr_output_mode *mode = wlr_output_preferred_mode(wlr_output);
    if (mode) {
        wlr_output_set_mode(wlr_output, mode);
        wlr_output_enable(wlr_output, true);
    } else {
        wlr_log(WLR_ERROR, "No preferred mode found");
        return;
    }

    output->frame.notify = output_frame_notify;
    wl_signal_add(&wlr_output->events.frame, &output->frame);
}

static void output_frame_notify(struct wl_listener *listener, void *data) {
    (void)data; // Mark data as unused
    struct onatu_output *output = wl_container_of(listener, output, frame);
    struct wlr_renderer *renderer = output->compositor->renderer;

    bool success = wlr_output_attach_render(output->wlr_output, NULL);
    if (!success) {
        wlr_log(WLR_ERROR, "Failed to attach renderer");
        return;
    }

    wlr_renderer_begin(renderer, output->wlr_output->width, output->wlr_output->height);

    float clear_color[4] = {0.0f, 0.0f, 0.0f, 1.0f};
    wlr_renderer_clear(renderer, clear_color);

    struct onatu_window *window;
    wl_list_for_each(window, &output->compositor->windows, link) {
        if (window == output->active_window) {
            float highlight[4] = {1.0f, 0.0f, 0.0f, 1.0f}; // 红色高亮
            float identity_matrix[9] = {
                1.0f, 0.0f, 0.0f,
                0.0f, 1.0f, 0.0f,
                0.0f, 0.0f, 1.0f
            }; // 单位矩阵作为投影矩阵

            wlr_render_rect(renderer, &(struct wlr_box){
                .x = 0,
                .y = 0,
                .width = window->width + 10,
                .height = window->height + 10
            }, highlight, identity_matrix);
        }

        if (window->texture) {
            wlr_render_texture(renderer, window->texture, NULL, 0, 0, 1.0f);
        }
    }

    wlr_renderer_end(renderer);
    wlr_output_commit(output->wlr_output);
}
