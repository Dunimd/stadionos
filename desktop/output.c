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

#include "compositor.h"

static void output_frame_notify(struct wl_listener *listener, void *data) {
    Output *output = wl_container_of(listener, output, frame);
    struct wlr_output *wlr_output = output->wlr_output;

    // 显式标记未使用的参数（避免编译器警告）
    (void)data;  // 关键修复

    // 后续渲染逻辑保持不变
    if (!wlr_output_attach_render(wlr_output, NULL)) {
        wlr_log(WLR_ERROR, "Failed to attach render buffer");
        return;
    }

    float color[4] = {1.0f, 1.0f, 1.0f, 1.0f};
    wlr_renderer_begin(output->comp->renderer, wlr_output->width, wlr_output->height);
    wlr_renderer_clear(output->comp->renderer, color);
    wlr_renderer_end(output->comp->renderer);

    if (!wlr_scene_output_commit(output->scene_output, NULL)) {
        wlr_log(WLR_ERROR, "Failed to commit scene output");
        wlr_output_rollback(wlr_output);
        return;
    }
}

void handle_new_output(struct wl_listener *listener, void *data) {
    Compositor *comp = wl_container_of(listener, comp, new_output);
    struct wlr_output *wlr_output = data;

    Output *output = calloc(1, sizeof(Output));
    output->comp = comp;
    output->wlr_output = wlr_output;

    if (!wlr_output_init_render(wlr_output, comp->allocator, comp->renderer)) {
        wlr_log(WLR_ERROR, "Failed to initialize output rendering");
        free(output);
        return;
    }

    struct wlr_output_layout_output *layout_output = wlr_output_layout_add_auto(comp->output_layout, wlr_output);
    if (!layout_output) {
        wlr_log(WLR_ERROR, "Failed to add output to layout");
        free(output);
        return;
    }

    output->scene_output = wlr_scene_output_create(comp->scene, wlr_output);
    wlr_scene_output_layout_add_output(comp->scene_layout, layout_output, output->scene_output);

    struct wlr_output_mode *mode = wlr_output_preferred_mode(wlr_output);
    if (mode) {
        wlr_output_set_mode(wlr_output, mode);
        wlr_output_commit(wlr_output);
    }

    wl_signal_add(&wlr_output->events.frame, &output->frame);
    output->frame.notify = output_frame_notify;
}