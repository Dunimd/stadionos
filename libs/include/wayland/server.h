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

#ifndef LIBS_SERVER_H
#define LIBS_SERVER_H

#if __x86_64__
#include "core/x86-64/wayland-server-core.h"
#include "core/x86-64/wayland-server.h"
#include "core/x86-64/wayland-util.h"
#elif __arm__
#include "core/arm/wayland-server-core.h"
#include "core/arm/wayland-server.h"
#include "core/arm/wayland-util.h"
#endif

#include <EGL/egl.h>
#include <GLES2/gl2.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#include "../print.h"

struct Twserver {
    struct wl_display *display;
    struct wl_event_loop *event_loop;

    struct wl_list clients;
    struct wl_list surfaces;
};

struct Tclient {
    struct wl_client *client;
    struct wl_resource *surface;
    struct wl_list link;
};


struct Tsurface {
    struct wl_resource *resource;
    struct wl_list link;

    EGLDisplay egl_display;
    EGLSurface egl_surface;
    EGLContext egl_context;
};

int Tinitsw();
static void Tccw(struct wl_listener *listener, void *data);
static void Tdcw(struct wl_client *client);
static void Tcsw(struct wl_client *client, struct wl_resource *resource);
static void Tkiw(struct wl_listener *listener, void *data);
static void Tpiw(struct wl_listener *listener, void *data);
int Trsw();
#endif //LIBS_SERVER_H
