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
    struct wl_resource *resource = wl_resource_create(client, &wl_compositor_interface, version, id);
    if (!resource) {
        fprintf(stderr, "Failed to create wl_compositor resource\n");
    }
}

void shm_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    struct wl_resource *resource = wl_resource_create(client, &wl_shm_interface, version, id);
    if (!resource) {
        fprintf(stderr, "Failed to create wl_shm resource\n");
    }
}

void registry_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    struct wl_resource *resource = wl_resource_create(client, &wl_registry_interface, version, id);
    if (!resource) {
        fprintf(stderr, "Failed to create wl_registry resource\n");
    }
}

void seat_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    struct wl_resource *resource = wl_resource_create(client, &wl_seat_interface, version, id);
    if (!resource) {
        fprintf(stderr, "Failed to create wl_seat resource\n");
    }
}

void output_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    struct wl_resource *resource = wl_resource_create(client, &wl_output_interface, version, id);
    if (!resource) {
        fprintf(stderr, "Failed to create wl_output resource\n");
    }
}

void shell_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    struct wl_resource *resource = wl_resource_create(client, &wl_shell_interface, version, id);
    if (!resource) {
        fprintf(stderr, "Failed to create wl_shell resource\n");
    }
}

void pointer_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    struct wl_resource *resource = wl_resource_create(client, &wl_pointer_interface, version, id);
    if (!resource) {
        fprintf(stderr, "Failed to create wl_pointer resource\n");
    }
}

void keyboard_bind(struct wl_client *client, void *data, uint32_t version, uint32_t id) {
    struct wl_resource *resource = wl_resource_create(client, &wl_keyboard_interface, version, id);
    if (!resource) {
        fprintf(stderr, "Failed to create wl_keyboard resource\n");
    }
}

void Ssdwl() {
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
    Ssdwl();
    server->display = wl_display_create();
    if (!server->display) {
        fprintf(stderr, "Failed to create Wayland display\n");
        exit(EXIT_FAILURE);
    }

    const char *socket_name = "Onatu-server";
    if (wl_display_add_socket(server->display, socket_name) != 0) {
        fprintf(stderr, "Failed to add socket: %s\n", socket_name);
        wl_display_destroy(server->display);
        exit(EXIT_FAILURE);
    }

    if (!wl_global_create(server->display, &wl_registry_interface, 1, NULL, registry_bind)) {
        fprintf(stderr, "Failed to create wl_registry interface\n");
        wl_display_destroy(server->display);
        exit(EXIT_FAILURE);
    }

    if (!wl_global_create(server->display, &wl_compositor_interface, 3, NULL, compositor_bind)) {
        fprintf(stderr, "Failed to create wl_compositor interface\n");
        wl_display_destroy(server->display);
        exit(EXIT_FAILURE);
    }

    if (!wl_global_create(server->display, &wl_shm_interface, 1, NULL, shm_bind)) {
        fprintf(stderr, "Failed to create wl_shm interface\n");
        wl_display_destroy(server->display);
        exit(EXIT_FAILURE);
    }

    if (!wl_global_create(server->display, &wl_seat_interface, 1, NULL, seat_bind)) {
        fprintf(stderr, "Failed to create wl_seat interface\n");
        wl_display_destroy(server->display);
        exit(EXIT_FAILURE);
    }

    if (!wl_global_create(server->display, &wl_output_interface, 1, NULL, output_bind)) {
        fprintf(stderr, "Failed to create wl_output interface\n");
        wl_display_destroy(server->display);
        exit(EXIT_FAILURE);
    }

    if (!wl_global_create(server->display, &wl_shell_interface, 1, NULL, shell_bind)) {
        fprintf(stderr, "Failed to create wl_shell interface\n");
        wl_display_destroy(server->display);
        exit(EXIT_FAILURE);
    }

    if (!wl_global_create(server->display, &wl_pointer_interface, 1, NULL, pointer_bind)) {
        fprintf(stderr, "Failed to create wl_pointer interface\n");
        wl_display_destroy(server->display);
        exit(EXIT_FAILURE);
    }

    if (!wl_global_create(server->display, &wl_keyboard_interface, 1, NULL, keyboard_bind)) {
        fprintf(stderr, "Failed to create wl_keyboard interface\n");
        wl_display_destroy(server->display);
        exit(EXIT_FAILURE);
    }

    printf("Wayland server '%s' started on socket '%s'\n", "Onatu", socket_name);

    while (true) {
        if (wl_display_dispatch(server->display) < 0) {
            fprintf(stderr, "Error dispatching Wayland display: %s (errno: %d)\n", strerror(errno), errno);
            break;
        }
        wl_display_flush_clients(server->display);
        fprintf(stderr, "Wayland display dispatched successfully\n");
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