/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

#include "../include/onatw/context.h"
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <wayland-client-protocol.h>
#include <wayland-client.h>

static void OnatwRegistryGlobalHandler(void *data, struct wl_registry *registry, uint32_t id, 
                                      const char *interface, uint32_t version) {
    OnatwContext *ctx = data;
    
    if (strcmp(interface, "wl_compositor") == 0) {
        ctx->Compositor = wl_registry_bind(registry, id, &wl_compositor_interface, 4); // 匹配头文件的大写成员名
    }
    else if (strcmp(interface, "wl_shm") == 0) {
        // ctx->shm = wl_registry_bind(registry, id, &wl_shm_interface, 1);
    }
    else if (strcmp(interface, "xdg_wm_base") == 0) {
        ctx->XdgWmBase = wl_registry_bind(registry, id, &xdg_wm_base_interface, 1);
    }
}

static const struct wl_registry_listener registry_listener = {
    .global = OnatwRegistryGlobalHandler,
    .global_remove = NULL,
};

OnatwContext *OnatwContextCreate(const char *display_name) {
    OnatwContext *ctx = calloc(1, sizeof(*ctx));
    if (!ctx) return NULL;

    ctx->Display = wl_display_connect(display_name);
    if (!ctx->Display) goto error;

    ctx->Registry = wl_display_get_registry(ctx->Display);
    if (!ctx->Registry) goto error;

    wl_registry_add_listener(ctx->Registry, &registry_listener, ctx);
    wl_display_roundtrip(ctx->Display);

    if (!ctx->Compositor || !ctx->XdgWmBase) {
        fprintf(stderr, "Missing required Wayland interfaces\n");
        goto error;
    }

    return ctx;

error:
    OnatwContextDestroy(ctx);
    return NULL;
}

void OnatwContextDestroy(OnatwContext *ctx) {
    if (!ctx) return;
    
    if (ctx->XdgWmBase) xdg_wm_base_destroy(ctx->XdgWmBase);
    // if (ctx->shm) wl_shm_destroy(ctx->shm);
    if (ctx->Compositor) wl_compositor_destroy(ctx->Compositor);
    if (ctx->Registry) wl_registry_destroy(ctx->Registry);
    if (ctx->Display) wl_display_disconnect(ctx->Display);
    
    free(ctx);
}
