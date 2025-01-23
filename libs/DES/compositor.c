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

struct compositor* compositor_init() {  
    struct compositor *comp = malloc(sizeof(struct compositor));  
    if (!comp) {  
        wlr_log(WLR_ERROR, "Failed to allocate memory for compositor");  
        return NULL;  
    }  

    // 初始化日志  
    wlr_log_init(WLR_INFO, NULL);  

    // 创建Wayland显示  
    comp->display = wl_display_create();  
    if (!comp->display) {  
        wlr_log(WLR_ERROR, "Failed to create Wayland display");  
        free(comp);  
        return NULL;  
    }  

    // 创建会话  
    comp->session = wlr_session_create(comp->display);  
    if (!comp->session) {  
        wlr_log(WLR_ERROR, "Failed to create session");  
        wl_display_destroy(comp->display);  
        free(comp);  
        return NULL;  
    }  

    // 初始化后端  
    comp->backend = wlr_backend_autocreate(comp->display, comp->session);  
    if (!comp->backend) {  
        wlr_log(WLR_ERROR, "Failed to create backend");  
        wl_display_destroy(comp->display);  
        wlr_session_destroy(comp->session);  
        free(comp);  
        return NULL;  
    }  

    // 创建渲染器  
    struct wlr_renderer *renderer = wlr_renderer_autocreate(comp->backend);  
    if (!renderer) {  
        wlr_log(WLR_ERROR, "Failed to create renderer");  
        wlr_backend_destroy(comp->backend);  
        wl_display_destroy(comp->display);  
        wlr_session_destroy(comp->session);  
        free(comp);  
        return NULL;  
    }  

    // 获取合成器版本，通常使用WLR_COMPOSITOR_VERSION或来自display的版本  
    uint32_t version = 1; // 根据实际要求可以选择适当的版本号  

    // 初始化合成器  
    comp->compositor = wlr_compositor_create(comp->display, version, renderer);  
    if (!comp->compositor) {  
        wlr_log(WLR_ERROR, "Failed to create compositor");  
        wlr_renderer_destroy(renderer);  
        wlr_backend_destroy(comp->backend);  
        wl_display_destroy(comp->display);  
        wlr_session_destroy(comp->session);  
        free(comp);  
        return NULL;  
    }  

    // 销毁渲染器在合成器初始化后不再需要  
    wlr_renderer_destroy(renderer); // 这里使用了合成器内部的渲染器  

    return comp;  
}  

// 运行合成器  
void compositor_run(struct compositor *comp) {  
    if (!comp) {  
        wlr_log(WLR_ERROR, "Compositor is NULL");  
        return;  
    }  

    // 启动后端  
    if (!wlr_backend_start(comp->backend)) {  
        wlr_log(WLR_ERROR, "Failed to start backend");  
        return;  
    }  

    // 处理事件循环  
    while (true) {  
        wl_display_flush_clients(comp->display); // 刷新Wayland显示  
        wl_display_dispatch_pending(comp->display); // 处理待处理的请求  
    }  
}  

// 销毁合成器  
void compositor_destroy(struct compositor *comp) {  
    if (!comp) {  
        return;  
    }  

    // 销毁合成器和后端  
    if (comp->compositor) {  
        wlr_compositor_destroy(comp->compositor);  
    }  

    if (comp->backend) {  
        wlr_backend_destroy(comp->backend);  
    }  

    if (comp->session) {  
        wlr_session_destroy(comp->session);  
    }  

    if (comp->display) {  
        wl_display_destroy(comp->display);  
    }  

    free(comp);  
} 