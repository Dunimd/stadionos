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

static void output_frame_notify(struct wl_listener *listener, void *data) {
    (void)data;
    struct onatu_output *output = wl_container_of(listener, output, frame);
    struct wlr_renderer *renderer = output->compositor->renderer;

    wlr_output_make_current(output->wlr_output, NULL);
    wlr_renderer_begin(renderer, output->wlr_output->width, output->wlr_output->height);

    float color[4] = {0.1f, 0.1f, 0.1f, 1.0f};
    wlr_renderer_clear(renderer, color);

    struct onatu_window *window;
    wl_list_for_each_reverse(window, &output->compositor->windows, link) {
        if (!window->is_mapped || !window->xdg_surface->surface->mapped) continue;

        struct wlr_surface *surface = window->xdg_surface->surface;
        struct wlr_texture *texture = wlr_surface_get_texture(surface);
        if (!texture) continue;

        struct wlr_box box = {
            .x = window->x,
            .y = window->y,
            .width = surface->current.width,
            .height = surface->current.height
        };

        float matrix[9];
        wlr_matrix_project_box(matrix, &box, WL_OUTPUT_TRANSFORM_NORMAL, 0, output->wlr_output->transform_matrix);

        wlr_render_texture(renderer, texture, matrix, box.x, box.y, 1.0f);

        if (window->is_focused) {
            float border_color[4] = {0.3f, 0.6f, 1.0f, 1.0f};
            wlr_render_rect(renderer, &box, border_color, matrix);
        }
    }

    wlr_renderer_end(renderer);
    wlr_output_commit(output->wlr_output);
}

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
