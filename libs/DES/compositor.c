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

#include "../include/DES.h"

static void handle_new_xdg_surface(struct wl_listener *listener, void *data) {
    struct wlr_xdg_surface *xdg_surface = data;
    if (xdg_surface->role != WLR_XDG_SURFACE_ROLE_TOPLEVEL) {
        return;
    }

    // 为新的XDG顶层窗口创建场景树节点
    struct Tcompositor *compositor = wl_container_of(listener, compositor, new_xdg_surface);
    struct wlr_scene_tree *tree = wlr_scene_tree_create(wlr_scene_get_root(compositor->scene));
    struct wlr_scene_xdg_surface *scene_xdg_surface = wlr_scene_xdg_surface_create(tree, xdg_surface);
}

// 初始化合成器
void sway_compositor_init(struct Tcompositor *compositor) {
    // 创建Wayland显示对象
    compositor->display = wl_display_create();
    if (!compositor->display) {
        fprintf(stderr, "Failed to create Wayland display\n");
        exit(EXIT_FAILURE);
    }

    // 初始化后端
    compositor->backend = wlr_backend_autocreate(compositor->display);
    if (!compositor->backend) {
        fprintf(stderr, "Failed to create backend\n");
        exit(EXIT_FAILURE);
    }

    // 获取渲染器
    compositor->renderer = wlr_backend_get_renderer(compositor->backend);
    if (!compositor->renderer) {
        fprintf(stderr, "Failed to get renderer\n");
        exit(EXIT_FAILURE);
    }

    // 初始化场景树
    compositor->scene = wlr_scene_create(compositor->renderer);
    if (!compositor->scene) {
        fprintf(stderr, "Failed to create scene\n");
        exit(EXIT_FAILURE);
    }

    // 初始化XDG shell
    compositor->xdg_shell = wlr_xdg_shell_create(compositor->display, 3);
    if (!compositor->xdg_shell) {
        fprintf(stderr, "Failed to create XDG shell\n");
        exit(EXIT_FAILURE);
    }

    // 监听新的XDG表面事件
    static struct wl_listener new_xdg_surface;
    new_xdg_surface.notify = handle_new_xdg_surface;
    wl_signal_add(&compositor->xdg_shell->events.new_surface, &new_xdg_surface);
    compositor->new_xdg_surface = new_xdg_surface;
}

// 运行合成器
void sway_compositor_run(struct Tcompositor *compositor) {
    // 启动后端
    if (!wlr_backend_start(compositor->backend)) {
        fprintf(stderr, "Failed to start backend\n");
        exit(EXIT_FAILURE);
    }

    // 启动Wayland显示循环
    wl_display_run(compositor->display);
}

// 清理合成器资源
void sway_compositor_finish(struct Tcompositor *compositor) {
    // 销毁XDG shell
    wlr_xdg_shell_destroy(compositor->xdg_shell);
    // 销毁场景树
    wlr_scene_destroy(compositor->scene);
    // 停止后端
    wlr_backend_destroy(compositor->backend);
    // 销毁Wayland显示对象
    wl_display_destroy(compositor->display);
}