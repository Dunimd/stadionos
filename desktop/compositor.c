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

TCompositor* compositor_create() {
    TCompositor *comp = calloc(1, sizeof(TCompositor));
    if (!comp) {
        wlr_log(WLR_ERROR, "Failed to allocate compositor");
        return NULL;
    }
    return comp;
}

int compositor_init(TCompositor *comp) {
    comp->display = wl_display_create();
    if (!comp->display) {
        wlr_log(WLR_ERROR, "Failed to create Wayland display");
        goto error;
    }

    comp->backend = wlr_backend_autocreate(comp->display, &comp->session);
    if (!comp->backend) {
        wlr_log(WLR_ERROR, "Failed to create backend");
        goto error;
    }

    comp->renderer = wlr_renderer_autocreate(comp->backend);
    comp->allocator = wlr_allocator_autocreate(comp->backend, comp->renderer);
    if (!comp->renderer || !comp->allocator) {
        wlr_log(WLR_ERROR, "Failed to initialize rendering stack");
        goto error;
    }

    comp->scene = wlr_scene_create();
    comp->output_layout = wlr_output_layout_create();
    comp->scene_layout = wlr_scene_attach_output_layout(comp->scene, comp->output_layout);

    comp->xdg_shell = wlr_xdg_shell_create(comp->display, 6);
    if (!comp->xdg_shell) {
        wlr_log(WLR_ERROR, "Failed to create XDG shell");
        goto error;
    }

    wl_signal_add(&comp->backend->events.new_output, &comp->new_output);
    comp->new_output.notify = handle_new_output;

    wl_signal_add(&comp->backend->events.new_input, &comp->new_input);
    comp->new_input.notify = handle_new_input;

    if (!wlr_backend_start(comp->backend)) {
        wlr_log(WLR_ERROR, "Failed to start backend");
        goto error;
    }

    return 0;

    error:
    compositor_destroy(comp);
    return -1;
}

void compositor_destroy(TCompositor *comp) {
    if (!comp) return;

    wlr_log(WLR_INFO, "Destroying compositor resources...");

    struct wlr_output_layout_output *layout_output, *tmp;
    wl_list_for_each_safe(layout_output, tmp, &comp->output_layout->outputs, link) {
        struct wlr_output *wlr_output = layout_output->output;

        if (!wlr_output->enabled) continue;

        if (!wlr_output_attach_render(wlr_output, NULL)) {
            wlr_log(WLR_ERROR, "Failed to attach render buffer");
            continue;
        }

        wlr_renderer_begin(comp->renderer, wlr_output->width, wlr_output->height);
        wlr_renderer_clear(comp->renderer, (float[]){1.0f, 1.0f, 1.0f, 1.0f});
        wlr_renderer_end(comp->renderer);

        if (!wlr_output_commit(wlr_output)) {
            wlr_log(WLR_ERROR, "Failed to commit output");
        }
    }

    if (comp->scene) {
        struct wlr_scene_output *scene_output, *tmp;
        wl_list_for_each_safe(scene_output, tmp, &comp->scene->outputs, link) {
            wlr_scene_output_destroy(scene_output);
        }
    }

    if (comp->scene) {
        wlr_scene_node_destroy(&comp->scene->tree.node);
        comp->scene = NULL;
    }

    if (comp->output_layout) {
        wl_list_for_each_safe(layout_output, tmp, &comp->output_layout->outputs, link) {
            wlr_output_destroy(layout_output->output);
        }
        wlr_output_layout_destroy(comp->output_layout);
        comp->output_layout = NULL;
    }

    if (comp->xdg_shell) comp->xdg_shell = NULL;
    if (comp->seat) wlr_seat_destroy(comp->seat);
    if (comp->allocator) wlr_allocator_destroy(comp->allocator);
    if (comp->renderer) wlr_renderer_destroy(comp->renderer);
    if (comp->backend) wlr_backend_destroy(comp->backend);
    if (comp->session) wlr_session_destroy(comp->session);
    if (comp->display) {
        wl_display_destroy_clients(comp->display);
        wl_display_destroy(comp->display);
    }

    free(comp);
    wlr_log(WLR_INFO, "************************************Shutting-down Onatu Compositor************************************");
}