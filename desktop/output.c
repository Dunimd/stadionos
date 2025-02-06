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

static void output_frame_notify(struct wl_listener *listener, void *data);

void output_init(struct onatu_output *output, struct wlr_output *wlr_output,
                 struct wlr_allocator *allocator, struct wlr_renderer *renderer) {
    output->wlr_output = wlr_output;

    if (!wlr_backend_is_drm(wlr_output->backend)) {
        wlr_log(WLR_ERROR, "Non-DRM output detected, skipping format setup");
        return;
    }

    wlr_output_set_render_format(wlr_output, DRM_FORMAT_XRGB8888);

    struct wlr_output_mode *mode = wlr_output_preferred_mode(wlr_output);
    if (mode) {
        wlr_output_set_mode(wlr_output, mode);
        wlr_output_enable(wlr_output, true);

        if (!wlr_output_test(wlr_output)) {
            wlr_log(WLR_ERROR, "Output mode test failed");
            return;
        }
    } else {
        wlr_log(WLR_ERROR, "No preferred mode found");
        return;
    }

    if (!wlr_output_init_render(wlr_output, allocator, renderer)) {
        wlr_log(WLR_ERROR, "Failed to initialize output renderer");
        return;
    }

    if (!wlr_output_commit(wlr_output)) {
        wlr_log(WLR_ERROR, "Failed to commit output configuration");
        return;
    }

    output->frame.notify = output_frame_notify;
    wl_signal_add(&wlr_output->events.frame, &output->frame);
    wlr_output_create_global(wlr_output);
    printf("Output initialized: %s\n", wlr_output->name);
}

static void output_frame_notify(struct wl_listener *listener, void *data __attribute__((unused))) {
    struct onatu_output *output = wl_container_of(listener, output, frame);
    struct wlr_output *wlr_output = output->wlr_output;
    struct wlr_renderer *renderer = output->compositor->renderer;

    wlr_output_attach_render(wlr_output, NULL);
    wlr_renderer_begin(renderer, wlr_output->width, wlr_output->height);

    // 清屏
    float color[4] = {0.2f, 0.2f, 0.2f, 1.0f};
    wlr_renderer_clear(renderer, color);

    // 绘制任务栏
    float taskbar_color[4] = {0.1f, 0.1f, 0.1f, 1.0f};
    struct wlr_box taskbar_box = {
        .x = 0,
        .y = wlr_output->height - 30,
        .width = wlr_output->width,
        .height = 30
    };
    wlr_renderer_scissor(renderer, &taskbar_box);
    wlr_renderer_clear(renderer, taskbar_color);

    // 渲染所有窗口
    struct onatu_window *window;
    wl_list_for_each(window, &output->compositor->windows, link) {
        if (window->xdg_surface->surface->mapped) {
            // 动态获取窗口的位置和大小
            window->x = window->xdg_surface->surface->current.x;
            window->y = window->xdg_surface->surface->current.y;
            int width = window->xdg_surface->surface->current.width;
            int height = window->xdg_surface->surface->current.height;

            struct wlr_box box = {
                .x = window->x,
                .y = window->y,
                .width = width,
                .height = height,
            };

            struct wlr_texture *texture = wlr_surface_get_texture(window->xdg_surface->surface);
            if (texture) {
                float projection[9] = {
                    1.0f, 0.0f, 0.0f,
                    0.0f, 1.0f, 0.0f,
                    0.0f, 0.0f, 1.0f
                };
                wlr_render_texture(renderer, texture, projection, box.x, box.y, 1.0f);
            }
        }
    }

    wlr_renderer_end(renderer);
    wlr_output_commit(wlr_output);
}
