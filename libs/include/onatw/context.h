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

#ifndef LIBS_ONATW_CONTEXT_H
#define LIBS_ONATW_CONTEXT_H

#include "xdg-shell-client-protocol.h"

#include <wayland-client.h>

typedef struct {
    struct wl_display *Display;
    struct wl_registry *Registry;
    struct wl_compositor *Compositor;
    struct xdg_wm_base *XdgWmBase;
} OnatwContext;

void OnatwContextDestroy(OnatwContext *ctx);
OnatwContext *OnatwContextCreate(const char *display_name);

#endif //LIBS_ONATW_CONTEXT_H