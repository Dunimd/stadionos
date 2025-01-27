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
    // NEW: 初始化输出链表
    wl_list_init(&comp->outputs);
    return comp;
}

int compositor_init(TCompositor *comp) {
    wlr_log(WLR_DEBUG, "初始化合成器...");

    // 1. 创建 Wayland 显示
    comp->display = wl_display_create();
    if (!comp->display) {
        wlr_log(WLR_ERROR, "[1/8] 无法创建 Wayland 显示");
        goto error;
    }
    wlr_log(WLR_DEBUG, "[1/8] Wayland 显示已创建");

    // 2. 创建会话（Session）并初始化后端
    comp->session = wlr_session_create(comp->display);
    if (!comp->session) {
        wlr_log(WLR_ERROR, "[2/8] 无法创建会话");
        goto error;
    }

    comp->backend = wlr_backend_autocreate(comp->display, comp->session);
    if (!comp->backend) {
        wlr_log(WLR_ERROR, "[2/8] 无法创建后端: 检查显卡驱动或设置 WLR_BACKENDS=wayland");
        goto error;
    }

    // 3. 获取后端名称（用于调试）
    const char *backend_name = "unknown";
    if (wlr_backend_is_wl(comp->backend)) backend_name = "wayland";
    else if (wlr_backend_is_drm(comp->backend)) backend_name = "drm";
    else if (wlr_backend_is_headless(comp->backend)) backend_name = "headless";
    wlr_log(WLR_DEBUG, "[2/8] 后端已创建: %s", backend_name);

    // 4. 初始化渲染器和分配器
    comp->renderer = wlr_renderer_autocreate(comp->backend);
    comp->allocator = wlr_allocator_autocreate(comp->backend, comp->renderer);
    if (!comp->renderer || !comp->allocator) {
        wlr_log(WLR_ERROR, "[3/8] 无法创建渲染器/分配器");
        goto error;
    }
    wlr_renderer_init_wl_display(comp->renderer, comp->display); // 关键：绑定渲染器到 Wayland 显示
    wlr_log(WLR_DEBUG, "[3/8] 渲染器和分配器已初始化");

    // 5. 初始化场景图和输出布局
    comp->scene = wlr_scene_create();
    comp->output_layout = wlr_output_layout_create();
    comp->scene_layout = wlr_scene_attach_output_layout(comp->scene, comp->output_layout);
    wlr_log(WLR_DEBUG, "[4/8] 场景图已初始化");

    // 6. 创建 XDG Shell
    comp->xdg_shell = wlr_xdg_shell_create(comp->display, 6);
    if (!comp->xdg_shell) {
        wlr_log(WLR_ERROR, "[5/8] 无法创建 XDG Shell");
        goto error;
    }
    wlr_log(WLR_DEBUG, "[5/8] XDG Shell 已创建");

    // 7. 注册事件监听器
    wl_signal_add(&comp->backend->events.new_output, &comp->new_output);
    comp->new_output.notify = handle_new_output;
    wl_signal_add(&comp->backend->events.new_input, &comp->new_input);
    comp->new_input.notify = handle_new_input;
    wlr_log(WLR_DEBUG, "[6/8] 事件监听器已注册");

    // 8. 启动后端
    if (!wlr_backend_start(comp->backend)) {
        wlr_log(WLR_ERROR, "[7/8] 无法启动后端: %s (错误: %s)", backend_name, strerror(errno));
        goto error;
    }
    wlr_log(WLR_DEBUG, "[7/8] 后端已启动");

    // 9. 注册必要的全局对象
    wlr_compositor_create(comp->display, 5, comp->renderer);
    wlr_data_device_manager_create(comp->display);
    wlr_log(WLR_DEBUG, "[8/8] 全局对象已注册");

    wlr_log(WLR_INFO, "合成器初始化成功");
    return 0;

    error:
    wlr_log(WLR_ERROR, "初始化失败，正在清理资源...");
    compositor_destroy(comp);
    return -1;
}

void compositor_destroy(TCompositor *comp) {
    if (!comp) return;

    wlr_log(WLR_INFO, "Destroying compositor resources...");

    // NEW: 销毁所有输出
    TOutput *output, *tmp;
    wl_list_for_each_safe(output, tmp, &comp->outputs, link) {
        output_destroy(output);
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
        struct wlr_output_layout_output *layout_output, *tmp;
        wl_list_for_each_safe(layout_output, tmp, &comp->output_layout->outputs, link) {
            wlr_output_destroy(layout_output->output);
        }
        wlr_output_layout_destroy(comp->output_layout);
        comp->output_layout = NULL;
    }

    // NEW: 销毁背景纹理
    if (comp->background_tex) {
        wlr_texture_destroy(comp->background_tex);
        comp->background_tex = NULL;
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

    // NEW: 释放配置
    if (comp->config) {
        free_config(comp->config);
    }

    free(comp);
    wlr_log(WLR_INFO, "************************************Shutting-down Onatu Compositor************************************");
}