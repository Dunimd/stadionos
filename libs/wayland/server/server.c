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

#include "../../include/wayland/server.h"

struct Twserver server;
struct wl_listener client_created_listener;

int Tinitsw() {
    server.display = wl_display_create();
    if (!server.display) {
        Sprint("Failed to create display\n");
        return -1;
    }

    server.event_loop = wl_display_get_event_loop(server.display);

    wl_list_init(&server.clients);
    wl_list_init(&server.surfaces);

    return 0;
}

static void Tccw(struct wl_listener *listener, void *data) {
    struct wl_client *client = (struct wl_client *)data;
    struct Tclient *new_client = malloc(sizeof(struct Tclient));
    if (!new_client) {
        Sprint("Unable to allocate memory for Tclient\n");
        return;
    }
    new_client->client = client;

    wl_list_insert(&server.clients, &new_client->link);

    printf("New client connected\n");
}

static void Tdcw(struct wl_client *client) {
    struct Tclient *c, *tmp;
    wl_list_for_each_safe(c, tmp, &server.clients, link) {
        if (c->client == client) {
            wl_list_remove(&c->link);
            free(c);
            break;
        }
    }
    Sprint("Client disconnected\n");
}

static void Tcsw(struct wl_client *client, struct wl_resource *resource) {
    struct Tsurface *new_surface = malloc(sizeof(struct Tsurface));
    new_surface->resource = resource;

    new_surface->egl_display = eglGetDisplay(EGL_DEFAULT_DISPLAY);
    eglInitialize(new_surface->egl_display, 0, 0);

    EGLConfig config;
    EGLint num_config;
    eglChooseConfig(new_surface->egl_display, NULL, &config, 1, &num_config);

    new_surface->egl_context = eglCreateContext(new_surface->egl_display, config, EGL_NO_CONTEXT, NULL);

    wl_list_insert(&server.surfaces, &new_surface->link);
}

static void Tkiw(struct wl_listener *listener, void *data) {
    struct wl_keyboard_event *event = data;
}

static void Tpiw(struct wl_listener *listener, void *data) {
    struct wl_pointer_event *event = data;
}

int Trsw() {
    struct wl_listener wl_listener = {
            .notify = Tccw
    };
    struct wl_listener client_destroyed_listener = {
            .notify = Tdcw
    };

    wl_display_add_client_created_listener(server.display, &client_created_listener);
    wl_display_add_destroy_listener(server.display, &wl_listener); // 正确数量的参数

    wl_display_run(server.display);

    return 0;
}