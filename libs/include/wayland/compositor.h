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

#ifndef LIBS_COMPOSITOR_H
#define LIBS_COMPOSITOR_H

#if __x86_64__
#include "./core/x86-64/wayland-client.h"
#include "./core/x86-64/wayland-server.h"
#include "./core/x86-64/wayland-egl.h"
#elif __arm__
#include "./core/arm/wayland-client.h"
#include "./core/arm/wayland-server.h"
#include "./core/arm/wayland-egl.h"
#endif


#include "../print.h"

struct Tcompositor {
    struct wl_display *display;
    struct wl_compositor *compositor;
    struct wl_surface *surface;
};

struct compositor *compositor_create();
void   compositor_destroy(struct compositor *c);
void   compositor_run(struct compositor *c);
void   compositor_render(struct compositor *c);
#endif //LIBS_COMPOSITOR_H
