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

#include "../include/onatw/surface.h"

#include <stdlib.h>

static void OnatwXdgSurfaceConfigure(void* data, struct xdg_surface* surface, uint32_t serial) {
    xdg_surface_ack_configure(surface, serial);
}

OnatwSurface* OnatwSurfaceCreate(OnatwContext* ctx, int width, int height, const char* title) {
    OnatwSurface* surf = calloc(1, sizeof(OnatwSurface));
    surf->WlSurface = wl_compositor_create_surface(ctx->Compositor);
    surf->XdgSurface = xdg_wm_base_get_xdg_surface(ctx->XdgWmBase, surf->WlSurface);
    
    static const struct xdg_surface_listener surfaceListener = {
        .configure = OnatwXdgSurfaceConfigure
    };
    xdg_surface_add_listener(surf->XdgSurface, &surfaceListener, NULL);
    
    surf->XdgToplevel = xdg_surface_get_toplevel(surf->XdgSurface);
    xdg_toplevel_set_title(surf->XdgToplevel, title);
    surf->Width = width;
    surf->Height = height;
    
    wl_surface_commit(surf->WlSurface);
    wl_display_roundtrip(ctx->Display);
    return surf;
}

void OnatwSurfaceDestroy(OnatwSurface* surf) {
    xdg_toplevel_destroy(surf->XdgToplevel);
    xdg_surface_destroy(surf->XdgSurface);
    wl_surface_destroy(surf->WlSurface);
    free(surf);
}
