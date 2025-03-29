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

#ifndef LIBS_ONATW_SURFACE_H
#define LIBS_ONATW_SURFACE_H

#include <wayland-client-protocol.h>

struct OnatwSurface {
    struct wl_surface *wl_surface;
    struct xdg_surface *xdg_surface;
    struct xdg_toplevel *toplevel;
    
    int width, height;
    uint32_t format;
};

struct OnatwSurface *OnatwSurfaceCreate(struct OnatwContext *ctx, int width, int height, const char *title);
void   OnatwSurfaceCommit(struct OnatwSurface *surface);

#endif //LIBS_ONATW_SURFACE_H