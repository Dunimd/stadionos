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

static bool socket_exists(const char *path) {
    return access(path, F_OK) == 0;
}

static char *generate_unique_socket_name(const char *base_name) {
    const char *runtime_dir = getenv("XDG_RUNTIME_DIR");
    if (!runtime_dir) {
        runtime_dir = "/run/user";
        char user_runtime_dir[256];
        snprintf(user_runtime_dir, sizeof(user_runtime_dir), "%s/%d", runtime_dir, getuid());

        if (access(user_runtime_dir, F_OK) == 0) {
            runtime_dir = user_runtime_dir;
            fprintf(stderr, "XDG_RUNTIME_DIR is not set, using fallback directory: %s\n", runtime_dir);
        } else {
            runtime_dir = "/tmp";
            fprintf(stderr, "XDG_RUNTIME_DIR is not set and /run/user/%d does not exist, using fallback directory: %s\n", getuid(), runtime_dir);
        }
    }

    char *socket_path = malloc(512);
    if (!socket_path) {
        fprintf(stderr, "Failed to allocate memory for socket path\n");
        return NULL;
    }

    int index = 0;
    while (1) {
        if (index == 0) {
            snprintf(socket_path, 512, "%s/%s", runtime_dir, base_name);
        } else {
            snprintf(socket_path, 512, "%s/%s-%d", runtime_dir, base_name, index);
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
    wl_list_init(&compositor->windows);

    compositor->new_output.notify = handle_new_output;
    wl_signal_add(&compositor->backend->events.new_output, &compositor->new_output);

    compositor->new_input.notify = handle_new_input;
    wl_signal_add(&compositor->backend->events.new_input, &compositor->new_input);

    compositor->xdg_shell = wlr_xdg_shell_create(compositor->display, 3);
    compositor->new_xdg_surface.notify = handle_new_xdg_surface;
    wl_signal_add(&compositor->xdg_shell->events.new_surface, &compositor->new_xdg_surface);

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

static void handle_new_xdg_surface(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_xdg_surface);
    struct wlr_xdg_surface *xdg_surface = data;

    if (xdg_surface->role != WLR_XDG_SURFACE_ROLE_TOPLEVEL) return;

    struct onatu_window *window = calloc(1, sizeof(struct onatu_window));
    window->xdg_surface = xdg_surface;
    window->is_focused = false;
    window->is_maximized = false;
    window->is_fullscreen = false;
    wl_list_insert(&compositor->windows, &window->link);

    window->destroy.notify = handle_window_destroy;
    wl_signal_add(&xdg_surface->events.destroy, &window->destroy);

    window->map.notify = handle_window_map;
    wl_signal_add(&xdg_surface->surface->events.map, &window->map);

    window->commit.notify = handle_window_commit;
    wl_signal_add(&xdg_surface->surface->events.commit, &window->commit);

    printf("New window created: %p\n", window);
}

static void handle_window_destroy(struct wl_listener *listener, void *data) {
    (void)data;
    struct onatu_window *window = wl_container_of(listener, window, destroy);
    wl_list_remove(&window->link);
    printf("Window destroyed: %p\n", window);
    free(window);
}

static void handle_window_map(struct wl_listener *listener, void *data) {
    (void)data;
    struct onatu_window *window = wl_container_of(listener, window, map);
    printf("Window mapped: %p\n", window);
}

static void handle_window_commit(struct wl_listener *listener, void *data) {
    (void)data;
    struct onatu_window *window = wl_container_of(listener, window, commit);
    printf("Window committed: %p\n", window);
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

    output_init(output, wlr_output, compositor->allocator, compositor->renderer, compositor);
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

void focus_window(struct onatu_compositor *compositor, struct onatu_window *window) {
    if (compositor->focused_window == window) return;

    if (compositor->focused_window) {
        compositor->focused_window->is_focused = false;
    }

    compositor->focused_window = window;
    window->is_focused = true;

    struct wlr_keyboard *keyboard = wlr_seat_get_keyboard(compositor->seat);
    if (keyboard) {
        wlr_seat_keyboard_notify_enter(compositor->seat, window->xdg_surface->surface,
                                      keyboard->keycodes, keyboard->num_keycodes, &keyboard->modifiers);
    }
}

void tile_windows(struct onatu_compositor *compositor) {
    struct onatu_output *output = wl_container_of(compositor->outputs.next, output, link);
    if (!output) return;

    int width = output->wlr_output->width;
    int height = output->wlr_output->height;

    int window_count = 0;
    struct onatu_window *window;
    wl_list_for_each(window, &compositor->windows, link) {
        if (!window->is_floating) {
            window_count++;
        }
    }

    if (window_count == 0) return;

    int tile_width = width / window_count;
    int x = 0;

    wl_list_for_each(window, &compositor->windows, link) {
        if (!window->is_floating) {
            struct wlr_box geometry = {
                .x = x,
                .y = 0,
                .width = tile_width,
                .height = height,
            };
            wlr_xdg_toplevel_set_size(window->xdg_surface->toplevel, geometry.width, geometry.height);
            wlr_xdg_surface_schedule_configure(window->xdg_surface);
            x += tile_width;
        }
    }
}

void stack_windows(struct onatu_compositor *compositor) {
    struct onatu_output *output = wl_container_of(compositor->outputs.next, output, link);
    if (!output) return;

    int width = output->wlr_output->width;
    int height = output->wlr_output->height;

    int x = 0, y = 0;
    int stack_height = height / 2;

    struct onatu_window *window;
    wl_list_for_each(window, &compositor->windows, link) {
        if (!window->is_floating) {
            struct wlr_box geometry = {
                .x = x,
                .y = y,
                .width = width,
                .height = stack_height,
            };
            wlr_xdg_toplevel_set_size(window->xdg_surface->toplevel, geometry.width, geometry.height);
            wlr_xdg_surface_schedule_configure(window->xdg_surface);
            y += stack_height;
        }
    }
}

void float_window(struct onatu_window *window) {
    window->is_floating = true;

    struct wlr_box geometry = {
        .x = 100,
        .y = 100,
        .width = 400,
        .height = 300,
    };
    wlr_xdg_toplevel_set_size(window->xdg_surface->toplevel, geometry.width, geometry.height);
    wlr_xdg_surface_schedule_configure(window->xdg_surface);
}

void maximize_window(struct onatu_compositor *compositor, struct onatu_window *window) {
    if (window->is_maximized) return;

    struct onatu_output *output = wl_container_of(compositor->outputs.next, output, link);
    if (output) {
        struct wlr_xdg_toplevel *toplevel = window->xdg_surface->toplevel;
        wlr_xdg_toplevel_set_maximized(toplevel, true);
        window->is_maximized = true;
    }
}

void unmaximize_window(struct onatu_window *window) {
    if (!window->is_maximized) return;

    struct wlr_xdg_toplevel *toplevel = window->xdg_surface->toplevel;
    wlr_xdg_toplevel_set_maximized(toplevel, false);
    window->is_maximized = false;
}
