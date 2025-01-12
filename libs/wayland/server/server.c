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

void compositor_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    wl_resource_create(client, &wl_compositor_interface, version, id);
}

void shm_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    wl_resource_create(client, &wl_shm_interface, version, id);
}

void registry_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    wl_resource_create(client, &wl_registry_interface, version, id);
}

void seat_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    wl_resource_create(client, &wl_seat_interface, version, id);
}

void output_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    wl_resource_create(client, &wl_output_interface, version, id);
}

void shell_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    wl_resource_create(client, &wl_shell_interface, version, id);
}

void pointer_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    wl_resource_create(client, &wl_pointer_interface, version, id);
}

void keyboard_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    wl_resource_create(client, &wl_keyboard_interface, version, id);
}

void Ssuwl() {
    const char *runtime_dir = "/run/user/";
    char path[256];
    snprintf(path, sizeof(path), "%s%d", runtime_dir, getuid());

    struct stat st;
    if (stat(path, &st) != 0) {
        if (mkdir(path, 0700) == -1) {
            perror("Failed to create XDG_RUNTIME_DIR");
            exit(EXIT_FAILURE);
        }
    }

    if (setenv("XDG_RUNTIME_DIR", path, 1) != 0) {
        perror("Failed to set XDG_RUNTIME_DIR");
        exit(EXIT_FAILURE);
    }
}


void Ssowl(struct Tswl *server) {
    Ssuwl();
    server->display = wl_display_create();
    if (!server->display) exit(EXIT_FAILURE);

    const char *socket_name = "Onatu-server";

    if (wl_display_add_socket(server->display, socket_name) != 0) {
        wl_display_destroy(server->display);
        exit(EXIT_FAILURE);
    }

    wl_global_create(server->display, &wl_registry_interface, 1, NULL, registry_bind);
    wl_global_create(server->display, &wl_compositor_interface, 3, NULL, compositor_bind);
    wl_global_create(server->display, &wl_shm_interface, 1, NULL, shm_bind);
    wl_global_create(server->display, &wl_seat_interface, 1, NULL, seat_bind);
    wl_global_create(server->display, &wl_output_interface, 1, NULL, output_bind);
    wl_global_create(server->display, &wl_shell_interface, 1, NULL, shell_bind);
    wl_global_create(server->display, &wl_pointer_interface, 1, NULL, pointer_bind);
    wl_global_create(server->display, &wl_keyboard_interface, 1, NULL, keyboard_bind);

    printf("Wayland server '%s' started on socket '%s'\n", "Onatu", socket_name);

    while (true) {
        if (wl_display_dispatch(server->display) < 0) {
            fprintf(stderr, "Error dispatching Wayland display\n");
            break;
        }
        wl_display_flush_clients(server->display);
    }

    wl_display_destroy(server->display);
    server->display = NULL;
    printf("Wayland server stopped.\n");
}

void Sstwl(struct Tswl *server) {
    if (server->display) {
        wl_display_flush_clients(server->display);
        wl_display_destroy(server->display);
        server->display = NULL;
    }
    printf("Wayland server stopped.\n");
}

void Sevwl(struct Tswl *server) {
    if (server->display) {
        wl_display_flush_clients(server->display);
    }
}