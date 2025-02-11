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

#include "graphics.h"
#include "compositor.h"

void draw_rect(struct wlr_renderer *renderer, int x, int y, int width, int height, float color[4]) {
    wlr_render_rect(renderer, &(struct wlr_box){x, y, width, height}, color);
}

void draw_text(struct wlr_renderer *renderer, const char *text, int x, int y, float scale) {
    // 实现文本渲染（需要字体支持）
}

void set_window_position(struct onatu_window *window, int x, int y) {
    if (window->xdg_surface->role == WLR_XDG_SURFACE_ROLE_TOPLEVEL) {
        wlr_xdg_toplevel_set_position(window->xdg_surface, x, y);
    }
}

void resize_window(struct onatu_window *window, int width, int height) {
    if (window->xdg_surface->role == WLR_XDG_SURFACE_ROLE_TOPLEVEL) {
        wlr_xdg_toplevel_set_size(window->xdg_surface, width, height);
    }
}

void register_custom_render_callback(void (*callback)(struct wlr_output *output)) {
    // 注册自定义渲染回调
}