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

Compositor* compositor_create() {
    Compositor *comp = calloc(1, sizeof(Compositor));
    if (!comp) {
        wlr_log(WLR_ERROR, "Failed to allocate compositor");
        return NULL;
    }
    return comp;
}

int compositor_init(Compositor *comp) {
    // 1. Initialize Wayland display
    comp->display = wl_display_create();
    if (!comp->display) {
        wlr_log(WLR_ERROR, "Failed to create Wayland display");
        goto error;
    }

    // 2. Auto-create backend with session
    comp->backend = wlr_backend_autocreate(comp->display, &comp->session);
    if (!comp->backend) {
        wlr_log(WLR_ERROR, "Failed to create backend");
        goto error;
    }

    // 3. Initialize rendering stack
    comp->renderer = wlr_renderer_autocreate(comp->backend);
    comp->allocator = wlr_allocator_autocreate(comp->backend, comp->renderer);
    if (!comp->renderer || !comp->allocator) {
        wlr_log(WLR_ERROR, "Failed to initialize rendering stack");
        goto error;
    }

    // 4. Create scene graph
    comp->scene = wlr_scene_create();
    comp->output_layout = wlr_output_layout_create();
    comp->scene_layout = wlr_scene_attach_output_layout(comp->scene, comp->output_layout);

    // 5. Initialize XDG shell
    comp->xdg_shell = wlr_xdg_shell_create(comp->display, 6);
    if (!comp->xdg_shell) {
        wlr_log(WLR_ERROR, "Failed to create XDG shell");
        goto error;
    }

    // 6. Register hardware event listeners
    wl_signal_add(&comp->backend->events.new_output, &comp->new_output);
    comp->new_output.notify = handle_new_output;

    wl_signal_add(&comp->backend->events.new_input, &comp->new_input);
    comp->new_input.notify = handle_new_input;

    // 7. Start backend
    if (!wlr_backend_start(comp->backend)) {
        wlr_log(WLR_ERROR, "Failed to start backend");
        goto error;
    }

    return 0;

    error:
    compositor_destroy(comp);
    return -1;
}

void compositor_destroy(Compositor *comp) {
    if (!comp) return;

    wlr_log(WLR_INFO, "Destroying compositor resources...");

    // 1. 销毁所有场景输出（Scene Outputs）
    if (comp->scene) {
        struct wlr_scene_output *scene_output, *tmp;
        wl_list_for_each_safe(scene_output, tmp, &comp->scene->outputs, link) {
            wlr_scene_output_destroy(scene_output);
        }
    }

    // 2. 销毁场景图（Scene Graph）
    if (comp->scene) {
        wlr_scene_node_destroy(&comp->scene->tree.node); // 销毁根节点
        comp->scene = NULL;
    }

    // 3. 销毁输出布局（Output Layout）
    if (comp->output_layout) {
        struct wlr_output_layout_output *layout_output, *tmp;
        wl_list_for_each_safe(layout_output, tmp, &comp->output_layout->outputs, link) {
            wlr_output_destroy(layout_output->output);
        }
        wlr_output_layout_destroy(comp->output_layout);
        comp->output_layout = NULL;
    }

    // 4. 销毁XDG Shell（无需手动调用 wlr_xdg_shell_destroy）
    // wlroots 0.17.1 中，销毁 display 时会自动清理 xdg_shell
    if (comp->xdg_shell) {
        comp->xdg_shell = NULL; // 仅置空指针
    }

    // 5. 销毁其他资源
    if (comp->seat) wlr_seat_destroy(comp->seat);
    if (comp->allocator) wlr_allocator_destroy(comp->allocator);
    if (comp->renderer) wlr_renderer_destroy(comp->renderer);
    if (comp->backend) wlr_backend_destroy(comp->backend);
    if (comp->session) wlr_session_destroy(comp->session);
    if (comp->display) {
        wl_display_destroy_clients(comp->display);
        wl_display_destroy(comp->display); // 自动触发 xdg_shell 的清理
    }

    free(comp);
    wlr_log(WLR_INFO, "Compositor shutdown complete");
}