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

#include "compositor.h"
#include "output.h"

static void handle_new_output(struct wl_listener *listener, void *data);
static void handle_new_input(struct wl_listener *listener, void *data);

static bool socket_exists(const char *path) {
    return access(path, F_OK) == 0;
}

static char *generate_unique_socket_name(const char *base_name) {
    const char *runtime_dir = getenv("XDG_RUNTIME_DIR");
    if (!runtime_dir) {
        fprintf(stderr, "XDG_RUNTIME_DIR is not set\n");
        return NULL;
    }

    char *socket_path = malloc(256);
    if (!socket_path) {
        fprintf(stderr, "Failed to allocate memory for socket path\n");
        return NULL;
    }

    int index = 0;
    while (1) {
        if (index == 0) {
            snprintf(socket_path, 256, "%s/%s", runtime_dir, base_name);
        } else {
            snprintf(socket_path, 256, "%s/%s-%d", runtime_dir, base_name, index);
        }

        if (!socket_exists(socket_path)) {
            return socket_path;
        }

        index++;
    }
}

void compositor_init(struct onatu_compositor *compositor) {
    compositor->display = wl_display_create();
    if (!compositor->display) {
        fprintf(stderr, "Failed to create Wayland display\n");
        exit(1);
    }

    compositor->backend = wlr_backend_autocreate(compositor->display, NULL);
    if (!compositor->backend) {
        fprintf(stderr, "Failed to create backend\n");
        exit(1);
    }

    compositor->renderer = wlr_renderer_autocreate(compositor->backend);
    compositor->allocator = wlr_allocator_autocreate(compositor->backend, compositor->renderer);
    if (!compositor->renderer || !compositor->allocator) {
        fprintf(stderr, "Failed to create renderer or allocator\n");
        exit(1);
    }

    if (!wlr_renderer_init_wl_display(compositor->renderer, compositor->display)) {
        fprintf(stderr, "Failed to initialize renderer with Wayland display\n");
        exit(1);
    }

    wl_list_init(&compositor->keyboards);
    wl_list_init(&compositor->pointers);
    wl_list_init(&compositor->outputs);

    compositor->new_output.notify = handle_new_output;
    wl_signal_add(&compositor->backend->events.new_output, &compositor->new_output);

    compositor->new_input.notify = handle_new_input;
    wl_signal_add(&compositor->backend->events.new_input, &compositor->new_input);

    compositor->seat = wlr_seat_create(compositor->display, "seat0");
}

int compositor_run(struct onatu_compositor *compositor) {
    if (!wlr_backend_start(compositor->backend)) {
        fprintf(stderr, "Failed to start backend\n");
        return 1;
    }

    char *socket_path = generate_unique_socket_name("Onatu");
    if (!socket_path) {
        fprintf(stderr, "Failed to generate unique socket name\n");
        return 1;
    }

    const char *socket_name = strrchr(socket_path, '/') + 1;
    if (setenv("WAYLAND_DISPLAY", socket_name, 1) != 0) {
        fprintf(stderr, "Failed to set WAYLAND_DISPLAY\n");
        free(socket_path);
        return 1;
    }

    unlink(socket_path);

    int sockfd = socket(AF_UNIX, SOCK_STREAM, 0);
    if (sockfd < 0) {
        fprintf(stderr, "Failed to create socket: %s\n", strerror(errno));
        free(socket_path);
        return 1;
    }

    struct sockaddr_un addr;
    memset(&addr, 0, sizeof(addr));
    addr.sun_family = AF_UNIX;
    strncpy(addr.sun_path, socket_path, sizeof(addr.sun_path) - 1);

    if (bind(sockfd, (struct sockaddr *)&addr, sizeof(addr)) < 0) {
        fprintf(stderr, "Failed to bind socket: %s\n", strerror(errno));
        close(sockfd);
        free(socket_path);
        return 1;
    }

    if (listen(sockfd, 5) < 0) {
        fprintf(stderr, "Failed to listen on socket: %s\n", strerror(errno));
        close(sockfd);
        free(socket_path);
        return 1;
    }

    if (wl_display_add_socket_fd(compositor->display, sockfd) < 0) {
        fprintf(stderr, "Failed to add socket to Wayland display\n");
        close(sockfd);
        free(socket_path);
        return 1;
    }

    printf("Onatu is running on WAYLAND_DISPLAY=%s\n", socket_name);
    wl_display_run(compositor->display);

    close(sockfd);
    free(socket_path);
    return 0;
}

void compositor_destroy(struct onatu_compositor *compositor) {
    struct onatu_output *output, *tmp_output;
    wl_list_for_each_safe(output, tmp_output, &compositor->outputs, link) {
        wl_list_remove(&output->link);
        free(output);
    }

    wlr_backend_destroy(compositor->backend);
    wl_display_destroy(compositor->display);
}

static void handle_new_output(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_output);
    struct wlr_output *wlr_output = data;

    struct onatu_output *output = calloc(1, sizeof(struct onatu_output));
    if (!output) {
        fprintf(stderr, "Failed to allocate output\n");
        return;
    }

    output_init(output, wlr_output, compositor->allocator, compositor->renderer);
    output->compositor = compositor;

    wl_list_insert(&compositor->outputs, &output->link);
}

static void handle_new_input(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_input);
    struct wlr_input_device *device = data;

    switch (device->type) {
        case WLR_INPUT_DEVICE_KEYBOARD:
            keyboard_add(compositor, device);
            break;
        case WLR_INPUT_DEVICE_POINTER:
            pointer_add(compositor, device);
            break;
        default:
            break;
    }
}
