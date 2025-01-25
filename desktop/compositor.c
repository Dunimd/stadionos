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
    if (!comp) return NULL;

    // 1. 创建 Wayland 核心
    comp->display = wl_display_create();
    if (!comp->display) goto error;

    // 2. 创建 backend (正确API用法)
    comp->backend = wlr_backend_autocreate(comp->display, NULL);
    if (!comp->backend) goto error;

    // 3. 创建 renderer 和 allocator
    comp->renderer = wlr_renderer_autocreate(comp->backend);
    comp->allocator = wlr_allocator_autocreate(comp->backend, comp->renderer);
    if (!comp->renderer || !comp->allocator) goto error;

    // 4. 初始化渲染器
    wlr_renderer_init_wl_display(comp->renderer, comp->display);

    // 5. 创建合成器
    comp->compositor = wlr_compositor_create(comp->display, 6, comp->renderer);
    
    // 6. 初始化输出布局
    comp->output_layout = wlr_output_layout_create();
    
    return comp;

error:
    compositor_destroy(comp);
    return NULL;
}

void compositor_destroy(Compositor *comp) {
    if (!comp) return;
    
    if (comp->output_layout) wlr_output_layout_destroy(comp->output_layout);
    if (comp->display) {
        wl_display_destroy_clients(comp->display);
        wl_display_destroy(comp->display);
    }
    free(comp);
}
