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

#ifndef LIBS_DES_H
#define LIBS_DES_H

#include <wayland-server.h>
#include <wlr/config.h>
#include <wlr/backend.h>
#include <wlr/render/wlr_renderer.h>
#include <wlr/types/wlr_scene.h>
#include <wlr/types/wlr_xdg_shell.h>

struct Tcompositor {
    struct wl_display *display;
    struct wlr_backend *backend;
    struct wlr_renderer *renderer;
    struct wlr_scene *scene;
    struct wlr_xdg_shell *xdg_shell;
};

void sway_compositor_init(struct Tcompositor *compositor);
// 运行合成器
void sway_compositor_run(struct Tcompositor *compositor);
// 清理合成器资源
void sway_compositor_finish(struct Tcompositor *compositor);

#endif //LIBS_DES_H