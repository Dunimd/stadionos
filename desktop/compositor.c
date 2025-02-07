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
static void handle_new_xdg_surface(struct wl_listener *listener, void *data);
static void handle_window_destroy(struct wl_listener *listener, void *data);
static void handle_window_map(struct wl_listener *listener, void *data);
static void handle_window_commit(struct wl_listener *listener, void *data);
static void handle_pointer_button(struct wl_listener *listener, void *data);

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

    compositor->cursor = wlr_cursor_create();
    if (!compositor->cursor) {
        fprintf(stderr, "Failed to create cursor\n");
        exit(1);
    }

    compositor->output_layout = wlr_output_layout_create();
    if (!compositor->output_layout) {
        fprintf(stderr, "Failed to create output layout\n");
        exit(1);
}

wlr_cursor_attach_output_layout(compositor->cursor, compositor->output_layout);

    wl_list_init(&compositor->keyboards);
    wl_list_init(&compositor->pointers);
    wl_list_init(&compositor->outputs);
    wl_list_init(&compositor->windows);

    compositor->new_output.notify = handle_new_output;
    wl_signal_add(&compositor->backend->events.new_output, &compositor->new_output);

    compositor->new_input.notify = handle_new_input;
    wl_signal_add(&compositor->backend->events.new_input, &compositor->new_input);

    compositor->xdg_shell = wlr_xdg_shell_create(compositor->display, 3);
    compositor->new_xdg_surface.notify = handle_new_xdg_surface;
    wl_signal_add(&compositor->xdg_shell->events.new_surface, &compositor->new_xdg_surface);

    compositor->seat = wlr_seat_create(compositor->display, "seat0");

    compositor->layer_shell = wlr_layer_shell_v1_create(compositor->display, 3);
    if (!compositor->layer_shell) {
        fprintf(stderr, "Failed to create layer shell\n");
        exit(1);
    }

    compositor->decoration_manager = wlr_xdg_decoration_manager_v1_create(compositor->display);
    if (!compositor->decoration_manager) {
        fprintf(stderr, "Failed to create xdg decoration manager\n");
        exit(1);
    }

    compositor->data_device_manager = wlr_data_device_manager_create(compositor->display);
    if (!compositor->data_device_manager) {
        fprintf(stderr, "Failed to create data device manager\n");
        exit(1);
    }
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

static void handle_new_xdg_surface(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_xdg_surface);
    struct wlr_xdg_surface *xdg_surface = data;

    if (xdg_surface->role != WLR_XDG_SURFACE_ROLE_TOPLEVEL) return;

    struct onatu_window *window = calloc(1, sizeof(struct onatu_window));
    window->xdg_surface = xdg_surface;
    wl_list_insert(&compositor->windows, &window->link);

    window->destroy.notify = handle_window_destroy;
    wl_signal_add(&xdg_surface->events.destroy, &window->destroy);

    window->map.notify = handle_window_map;
    wl_signal_add(&xdg_surface->surface->events.map, &window->map);

    window->commit.notify = handle_window_commit;
    wl_signal_add(&xdg_surface->surface->events.commit, &window->commit);

    printf("New window created: %p\n", window);
}

static void handle_window_destroy(struct wl_listener *listener, void *data __attribute__((unused))) {
    struct onatu_window *window = wl_container_of(listener, window, destroy);
    wl_list_remove(&window->link);
    printf("Window destroyed: %p\n", window);
    free(window);
}

static void handle_window_map(struct wl_listener *listener, void *data) {
    struct onatu_window *window = wl_container_of(listener, window, map);
    window->x = 100;
    window->y = 100;
    printf("Window mapped: %p\n", window);
}

static void handle_window_commit(struct wl_listener *listener, void *data __attribute__((unused))) {
    struct onatu_window *window = wl_container_of(listener, window, commit);
    printf("Window committed: %p\n", window);
}

static void handle_pointer_button(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_input);
    struct wlr_pointer_button_event *event = data;

    if (event->state == WLR_BUTTON_PRESSED) {
        double sx, sy;
        struct wlr_surface *surface = NULL;
        struct onatu_window *window = NULL;

        wl_list_for_each(window, &compositor->windows, link) {
            if (window->xdg_surface->surface->mapped) {
                struct wlr_box box = {
                    .x = window->x,
                    .y = window->y,
                    .width = window->xdg_surface->surface->current.width,
                    .height = window->xdg_surface->surface->current.height,
                };
                if (wlr_box_contains_point(&box, compositor->cursor->x, compositor->cursor->y)) {
                    surface = window->xdg_surface->surface;
                    break;
                }
            }
        }

        if (surface) {
            wlr_seat_pointer_notify_enter(compositor->seat, surface, compositor->cursor->x, compositor->cursor->y);
            wlr_seat_pointer_notify_button(compositor->seat, event->time_msec, event->button, event->state);
            wlr_seat_keyboard_notify_enter(compositor->seat, surface, NULL, 0, NULL);
        }
    }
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
