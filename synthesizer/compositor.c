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

#include "compositor.h"
#include "output.h"
#include "animation.h"

static void  handle_new_output(struct wl_listener *listener, void *data);
static void  handle_new_input(struct wl_listener *listener, void *data);
static void  handle_new_xdg_surface(struct wl_listener *listener, void *data);
static void  handle_new_xwayland_surface(struct wl_listener *listener, void *data);
static void  handle_window_destroy(struct wl_listener *listener, void *data);
static void  handle_window_map(struct wl_listener *listener, void *data);
static void  handle_window_commit(struct wl_listener *listener, void *data);
static void  handle_log_event(int fd, uint32_t mask, void *data);
static bool  socket_exists(const char *path);
static char *generate_unique_socket_name(const char *base_name);

/**
 * @brief Checks if a Unix domain socket file exists at the given path
 * @param path The filesystem path to check for socket existence
 * @return true if the socket file exists, false otherwise
 */
 static bool socket_exists(const char *path) {
    return access(path, F_OK) == 0;
}

/**
 * @brief Generates a unique socket path for Wayland display server
 * @param base_name The base name pattern for socket file
 * @return Newly allocated string containing available socket path,
 *         or NULL on memory allocation failure. Caller must free the result.
 * 
 * This function attempts to find an unused socket path by appending numeric
 * suffixes to the base name. It follows XDG_RUNTIME_DIR conventions with
 * fallbacks to /run/user/$UID or /tmp when not set.
 */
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
    char *prev_path = NULL;

    while (1) {
        if (prev_path) {
            free(prev_path);
        }
        prev_path = strdup(socket_path);
        
        if (index == 0) {
            snprintf(socket_path, 512, "%s/%s", runtime_dir, base_name);
        } else {
            snprintf(socket_path, 512, "%s/%s-%d", runtime_dir, base_name, index);
        }

        if (!socket_exists(socket_path)) {
            free(prev_path);
            return socket_path;
        }

        index++;
    }
}

/**
 * @brief Retrieves the singleton instance of the compositor
 * @return Pointer to the global compositor instance
 * 
 * This function provides centralized access to the compositor instance
 * that manages the display server's core functionality.
 */
 struct onatu_compositor *compositor_get_instance() {
    return &global_compositor;
}

/**
 * @brief Initializes workspace system for the compositor
 * @param compositor Pointer to the compositor instance
 * 
 * Creates 4 default workspaces and links them to the compositor.
 * Initializes window lists and sets initial current workspace.
 * Handles memory allocation failures for workspace creation.
 */
void workspace_init(struct onatu_compositor *compositor) {
    wl_list_init(&compositor->workspaces);

    for (int i = 0; i < 4; i++) {
        struct onatu_workspace *workspace = calloc(1, sizeof(struct onatu_workspace));
        if (!workspace) {
            fprintf(stderr, "Failed to allocate workspace\n");
            return;
        }
        workspace->index = i;
        wl_list_init(&workspace->windows);
        wl_list_insert(&compositor->workspaces, &workspace->link);
    }

    compositor->current_workspace = 0;
}

/**
 * @brief Switches active workspace and updates window visibility
 * @param compositor Pointer to the compositor instance
 * @param workspace_index Target workspace index (0-3)
 * 
 * Validates input range, disables all windows in current workspace,
 * then enables windows in the target workspace. Performs scene graph
 * updates atomically for smooth transitions.
 */
void workspace_switch(struct onatu_compositor *compositor, int workspace_index) {
    if (workspace_index < 0 || workspace_index >= 4) {
        fprintf(stderr, "Invalid workspace index\n");
        return;
    }

    struct onatu_workspace *current_workspace = wl_container_of(compositor->workspaces.next, current_workspace, link);
    struct onatu_window *window;
    wl_list_for_each(window, &current_workspace->windows, link) {
        wlr_scene_node_set_enabled(&window->scene_node, false);
    }

    compositor->current_workspace = workspace_index;
    struct onatu_workspace *new_workspace = wl_container_of(compositor->workspaces.next, new_workspace, link);
    for (int i = 0; i < workspace_index; i++) {
        new_workspace = wl_container_of(new_workspace->link.next, new_workspace, link);
    }

    wl_list_for_each(window, &new_workspace->windows, link) {
        wlr_scene_node_set_enabled(&window->scene_node->node, true);
    }
}

/**
 * @brief Adds a window to the specified workspace
 * @param workspace Target workspace to receive the window
 * @param window Window to be added to the workspace
 * 
 * Inserts the window into the workspace's window list for tracking
 * and subsequent rendering/management operations.
 */
void workspace_add_window(struct onatu_workspace *workspace, struct onatu_window *window) {
    wl_list_insert(&workspace->windows, &window->link);
}

/**
 * @brief Removes a window from the specified workspace
 * @param workspace Workspace containing the window to be removed
 * @param window Window to be removed from the workspace
 * 
 * Detaches the window from the workspace's window list, stopping
 * its participation in workspace management and rendering.
 */
void workspace_remove_window(struct onatu_workspace *workspace, struct onatu_window *window) {
    wl_list_remove(&window->link);
}

/**
 * @brief Initializes the compositor's core components
 * @param compositor Pointer to the compositor instance to initialize
 * 
 * Sets up the compositor's essential subsystems including:
 * - Workspace management
 * - XWayland integration
 * - Hardware acceleration detection
 * - Logging system
 * - Window decorations
 * - Scene graph and output layout
 * - Wayland display and backend
 * - Renderer and EGL context
 * 
 * Exits the program if any critical component fails to initialize.
 */
void compositor_init(struct onatu_compositor *compositor) {
    workspace_init(compositor);
    compositor->xwayland = wlr_xwayland_create(compositor->display, compositor->xwm, true);
    wl_signal_add(&compositor->xwayland->events.new_surface, &compositor->new_xwayland_surface);

    if (wlr_renderer_get_drm_format(compositor->renderer, DRM_FORMAT_MOD_LINEAR) == 0) {
        LOG(compositor, "Hardware acceleration unavailable, falling back to software");
        compositor->software_fallback = true;
    }

    compositor->log_monitor = wl_event_loop_add_fd(wl_display_get_event_loop(compositor->display),
        fileno(compositor->log_file), WL_EVENT_READABLE, handle_log_event, compositor);

    struct wlr_xdg_decoration_manager_v1 *decoration_manager = 
        wlr_xdg_decoration_manager_v1_create(compositor->display);
    
    wl_signal_add(&decoration_manager->events.new_toplevel_decoration,
        &compositor->new_decoration);
    compositor->log_file = fopen("/var/log/onatu.log", "a");
    if (!compositor->log_file) {
        fprintf(stderr, "Failed to open log file");
        exit(1);
    }

    compositor->scene = wlr_scene_create();
    compositor->scene_layout = wlr_scene_output_layout_create(compositor->scene);

    compositor->display = wl_display_create();
    if (!compositor->display) {
        LOG(compositor, "FATAL: Failed to create Wayland display");
        exit(1);
    }

    compositor->backend = wlr_multi_backend_create(compositor->display);
    struct wlr_backend *libinput = wlr_libinput_backend_create(compositor->display, compositor->session);
    struct wlr_backend *drm = wlr_drm_backend_create(compositor->display, compositor->session, NULL);
    wlr_multi_backend_add(compositor->backend, libinput);
    wlr_multi_backend_add(compositor->backend, drm);
    if (!compositor->backend) {
        LOG(compositor, "FATAL: Failed to create backend");
        compositor_destroy(compositor);
        exit(1);
    }

    compositor->renderer = wlr_backend_get_renderer(compositor->backend);
    
    EGLint config_attrs[] = {
        EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
        EGL_RED_SIZE, 8,
        EGL_GREEN_SIZE, 8,
        EGL_BLUE_SIZE, 8,
        EGL_ALPHA_SIZE, 8,
        EGL_RENDERABLE_TYPE, EGL_OPENGL_ES2_BIT,
        EGL_NONE
    };

    EGLConfig config;
    EGLint num_config;
    EGLDisplay egl_display = wlr_gles2_renderer_get_egl_display(compositor->renderer);
    eglChooseConfig(egl_display, config_attrs, &config, 1, &num_config);
    
    EGLint ctx_attrs[] = {
        EGL_CONTEXT_CLIENT_VERSION, 2,
        EGL_NONE
    };
    EGLContext egl_ctx = eglCreateContext(egl_display, config, EGL_NO_CONTEXT, ctx_attrs);
    
    wlr_renderer_init_wl_display(compositor->renderer);

    compositor->allocator = wlr_allocator_autocreate(compositor->backend,
        compositor->renderer);
    
    if (!compositor->renderer || !compositor->allocator) {
        fprintf(stderr, "Failed to create renderer or allocator\n");
        compositor_destroy(compositor);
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

    compositor->xdg_shell = wlr_xdg_shell_create(compositor->display, XDG_SHELL_VERSION_STABLE);
    
    compositor->border_rect = wlr_scene_rect_create(&compositor->scene->tree, 8, 8, (float[4]){0.3, 0.5, 0.8, 0.5});
    wlr_scene_node_set_enabled(&compositor->border_rect->node, false);
    compositor->new_xdg_surface.notify = handle_new_xdg_surface;
    wl_signal_add(&compositor->xdg_shell->events.new_surface, &compositor->new_xdg_surface);

    compositor->seat = wlr_seat_create(compositor->display, "seat0");
}

/**
 * @brief Starts the compositor and sets up Wayland display server
 * @param compositor Pointer to the compositor instance to run
 * @return 0 on success, 1 on failure
 * 
 * This function performs the following operations:
 * - Starts the backend
 * - Generates a unique socket path for Wayland display
 * - Sets up UNIX domain socket for Wayland communication
 * - Binds and listens on the socket
 * - Adds the socket to Wayland display
 * - Runs the main event loop
 * 
 * Handles various error conditions and cleans up resources on failure.
 */
int compositor_run(struct onatu_compositor *compositor) {
    if (!wlr_backend_start(compositor->backend)) {
        fprintf(stderr, "Failed to start backend\n");
        return 1;
    }

    char *socket_path __attribute__((cleanup(free))) = generate_unique_socket_name("Onatu");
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

/**
 * @brief Destroys the compositor and releases all associated resources
 * @param compositor Pointer to the compositor instance to destroy
 * 
 * This function performs the following cleanup operations:
 * - Destroys the backend and renderer
 * - Releases the allocator
 * - Destroys the scene graph and output layout
 * - Closes and nullifies the log file
 * - Removes and frees all keyboard and pointer listeners
 * 
 * Ensures proper cleanup of all dynamically allocated resources
 * to prevent memory leaks.
 */
void compositor_destroy(struct onatu_compositor *compositor) {
    if (compositor->backend) {
        wlr_backend_destroy(compositor->backend);
    }
    if (compositor->renderer) {
        wlr_renderer_destroy(compositor->renderer);
    }
    if (compositor->allocator) {
        wlr_allocator_destroy(compositor->allocator);
    }
    if (compositor->scene) {
        wlr_scene_destroy(compositor->scene);
    }
    if (compositor->log_file) {
        fclose(compositor->log_file);
        compositor->log_file = NULL;
    }
    
    if (compositor->scene_layout) {
        wlr_scene_output_layout_destroy(compositor->scene_layout);
    }
    struct wl_listener *listener, *tmp;
    wl_list_for_each_safe(listener, tmp, &compositor->keyboards, link) {
        wl_list_remove(&listener->link);
        free(listener);
    }
    wl_list_for_each_safe(listener, tmp, &compositor->pointers, link) {
        wl_list_remove(&listener->link);
        free(listener);
    }
}

/**
 * @brief Destroys the compositor and releases all associated resources
 * @param compositor Pointer to the compositor instance to destroy
 * 
 * This function performs the following cleanup operations:
 * - Destroys the backend and renderer
 * - Releases the allocator
 * - Destroys the scene graph and output layout
 * - Closes and nullifies the log file
 * - Removes and frees all keyboard and pointer listeners
 * 
 * Ensures proper cleanup of all dynamically allocated resources
 * to prevent memory leaks.
 */
void load_default_theme(WindowTheme *theme) {
    theme->titlebar_height = 30.0f;
    theme->border_width = 2.0f;
    theme->corner_radius = 8.0f;
    theme->shadow_radius = 10.0f;
    theme->shadow_opacity = 0.7f;
    theme->titlebar_color[0] = 0.2f;
    theme->titlebar_color[1] = 0.2f;
    theme->titlebar_color[2] = 0.2f;
    theme->titlebar_color[3] = 1.0f;
    theme->border_color[0] = 0.3f;
    theme->border_color[1] = 0.5f;
    theme->border_color[2] = 0.8f;
    theme->border_color[3] = 0.5f;
    theme->shadow_color[0] = 0.0f;
    theme->shadow_color[1] = 0.0f;
    theme->shadow_color[2] = 0.0f;
    theme->shadow_color[3] = 0.5f;
    theme->blur_enabled = true;
    theme->blur_radius = 5.0f;
}

/**
 * @brief Loads application icon based on application ID
 * @param window Pointer to the window structure to receive the icon
 * @param app_id Application identifier string
 * 
 * This function maps specific application IDs to their corresponding
 * icon paths. If no specific mapping exists, a default icon is used.
 * The icon is then created as a scene image and positioned relative
 * to the window's title bar.
 */
void load_app_icon(struct onatu_window *window, const char *app_id) {
    const char *icon_path = NULL;
    if (strcmp(app_id, "org.example.app1") == 0) {
        icon_path = "/usr/share/icons/app1.png";
    } else if (strcmp(app_id, "org.example.app2") == 0) {
        icon_path = "/usr/share/icons/app2.png";
    } else {
        icon_path = "/usr/share/icons/default.png";
    }

    window->decoration.app_icon = wlr_scene_image_create(&window->compositor->scene->tree, icon_path);
    wlr_scene_node_set_position(&window->decoration.app_icon->node, window->x + 10, window->y - 25);
}

/**
 * @brief Sets up window decorations including titlebar, borders, shadows and buttons
 * @param window Pointer to the window structure to decorate
 * 
 * This function creates and positions all visual elements for window decorations:
 * - Title bar with application icon
 * - Border around the window
 * - Drop shadow effect
 * - Minimize, maximize and close buttons
 * 
 * All elements are created using the scene graph API and positioned relative
 * to the window's coordinates. The decorations use the window's theme settings
 * for colors and dimensions.
 */
void setup_window_decoration(struct onatu_window *window) {
    WindowTheme theme;
    load_default_theme(&theme);
    window->theme = theme;

    window->decoration.titlebar = wlr_scene_rect_create(&window->compositor->scene->tree, window->width, theme.titlebar_height, theme.titlebar_color);
    wlr_scene_node_set_position(&window->decoration.titlebar->node, window->x, window->y - theme.titlebar_height);

    window->decoration.border = wlr_scene_rect_create(&window->compositor->scene->tree, window->width + 2 * theme.border_width, window->height + 2 * theme.border_width, theme.border_color);
    wlr_scene_node_set_position(&window->decoration.border->node, window->x - theme.border_width, window->y - theme.border_width);

    window->decoration.shadow = wlr_scene_rect_create(&window->compositor->scene->tree, window->width + 2 * theme.shadow_radius, window->height + 2 * theme.shadow_radius, theme.shadow_color);
    wlr_scene_node_set_position(&window->decoration.shadow->node, window->x - theme.shadow_radius, window->y - theme.shadow_radius);
    wlr_scene_node_lower_to_bottom(&window->decoration.shadow->node);

    if (window->app_id) {
        load_app_icon(window, window->app_id);
    }

    window->decoration.min_btn = wlr_scene_button_create(&window->compositor->scene->tree, 30, 30, (float[4]){0.0, 1.0, 0.0, 1.0});
    wlr_scene_node_set_position(&window->decoration.min_btn->node, window->x + window->width - 90, window->y - 28);

    window->decoration.max_btn = wlr_scene_button_create(&window->compositor->scene->tree, 30, 30, (float[4]){0.0, 0.0, 1.0, 1.0});
    wlr_scene_node_set_position(&window->decoration.max_btn->node, window->x + window->width - 50, window->y - 28);

    window->decoration.close_btn = wlr_scene_button_create(&window->compositor->scene->tree, 30, 30, (float[4]){1.0, 0.0, 0.0, 1.0});
    wlr_scene_node_set_position(&window->decoration.close_btn->node, window->x + window->width - 10, window->y - 28);
}

/**
 * @brief Handles the creation of a new XDG surface (window)
 * @param listener Wayland listener structure
 * @param data Pointer to the wlr_xdg_surface event data
 * 
 * This function is called when a new XDG surface is created. It:
 * - Verifies the surface is a toplevel window
 * - Allocates and initializes a new window structure
 * - Creates a scene node for the window
 * - Adds a shadow effect
 * - Sets initial window position and state
 * - Adds the window to the compositor's window list
 * - Sets up event handlers for window lifecycle events
 * 
 * If any critical operation fails, the window is cleaned up and the function returns early.
 */
static void handle_new_xdg_surface(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_xdg_surface);
    struct wlr_xdg_surface *xdg_surface = data;

    if (xdg_surface->role != WLR_XDG_SURFACE_ROLE_TOPLEVEL) return;

    struct onatu_window *window = calloc(1, sizeof(struct onatu_window));
    window->xdg_surface = xdg_surface;

    window->scene_node = wlr_scene_surface_create(
        &compositor->scene->tree,
        xdg_surface->surface
    );
    if (!window->scene_node) {
        LOG(compositor, "ERROR: Failed to create scene node for new window");
        free(window);
        return;
    }
    
    struct wlr_scene_rect *shadow = wlr_scene_rect_create(
        compositor->scene,
        10, 10, 0x404040FF);
    wlr_scene_node_lower_to_bottom(&shadow->node);

    wlr_scene_node_set_position(
        window->scene_node,
        compositor->outputs.next ? 0 : 200, 
        compositor->outputs.next ? 0 : 200
    );
    window->is_focused = false;
    window->is_maximized = false;
    window->is_fullscreen = false;
    window->z_index = 0;
    wl_list_insert(&compositor->windows, &window->link);
    wlr_scene_node_raise_to_top(window->scene_node);

    window->destroy.notify = handle_window_destroy;
    wl_signal_add(&xdg_surface->events.destroy, &window->destroy);

    window->map.notify = handle_window_map;
    wl_signal_add(&xdg_surface->surface->events.map, &window->map);

    window->commit.notify = handle_window_commit;
    wl_signal_add(&xdg_surface->surface->events.commit, &window->commit);

    printf("New window created: %p\n", window);

    window->last_commit_time = time(NULL);
    window->render_stats.frames_dropped = 0;
    window->render_stats.average_frametime = 0;
}

/**
 * @brief Handles window destruction event
 * @param listener Wayland listener structure
 * @param data Event data (unused)
 * 
 * This function performs the following cleanup operations:
 * - Removes the window from the compositor's window list
 * - Removes all associated event listeners
 * - Destroys the window's scene node
 * - Frees the window's animation structure
 * - Frees the window structure itself
 * 
 * Ensures all resources associated with the window are properly released
 * to prevent memory leaks.
 */
static void handle_window_destroy(struct wl_listener *listener, void *data) {
    (void)data;
    struct onatu_window *window = wl_container_of(listener, window, destroy);
    wl_list_remove(&window->link);
    wl_list_remove(&window->destroy.link);
    wl_list_remove(&window->map.link);
    wl_list_remove(&window->commit.link);
    printf("Window destroyed: %p\n", window);
    wlr_scene_node_destroy(window->scene_node);
    free(window->animation);
    free(window);
}

/**
 * @brief Handles window mapping event
 * @param listener Wayland listener structure
 * @param data Event data (unused)
 * 
 * This function is called when a window is mapped (made visible). It:
 * - Initializes the window's animation system
 * - Sets initial animation targets to match window's current position and size
 * - Configures the animation update callback
 * - Associates the window as user data for the animation
 * 
 * The animation system allows for smooth transitions when moving or resizing windows.
 */
static void handle_window_map(struct wl_listener *listener, void *data) {
    (void)data;
    struct onatu_window *window = wl_container_of(listener, window, map);
 
    animation_init(&window->animation, 200.0f, EASE_LINEAR);
    window->animation.target_x = window->x;
    window->animation.target_y = window->y;
    window->animation.target_width = window->width;
    window->animation.target_height = window->height;
    window->animation.update_callback = update_window_position;
    window->animation.user_data = window;
    
    printf("Window mapped: %p\n", window);
}

/**
 * @brief Handles window commit event
 * @param listener Wayland listener structure
 * @param data Event data (unused)
 * 
 * This function is called when a window's surface is committed. It:
 * - Updates the window's position and size based on animation state
 * - Sets the scene node position to match animation targets
 * - Adjusts subsurface tree size to match animation dimensions
 * 
 * The commit event indicates that the window's surface has new content
 * ready to be displayed.
 */
static void handle_window_commit(struct wl_listener *listener, void *data) {
    (void)data;
    struct onatu_window *window = wl_container_of(listener, window, commit);

    if (animation_update(&window->animation) == 1) {
        wlr_scene_node_set_position(&window->scene_node->node, 
            window->animation.target_x, window->animation.target_y);
        wlr_scene_subsurface_tree_set_size(window->xdg_surface->surface,
            window->animation.target_width, window->animation.target_height);
    }
    
    printf("Window committed: %p\n", window);
}

/**
 * @brief Renders a single frame of the compositor
 * 
 * This function performs the following operations:
 * - Clears the OpenGL color buffer
 * - Validates shader programs, falls back to software rendering if validation fails
 * - Iterates through all outputs and removes them from the compositor
 * - Destroys the backend and Wayland display
 * 
 * This is the main rendering loop function that handles the visual output
 * of the compositor. It ensures proper cleanup of resources when rendering fails.
 */
void render_frame() {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_output);
    CHECK_GL_ERROR(glClear(GL_COLOR_BUFFER_BIT));
    
    if (!validate_shader_programs()) {
        log_error("Shader program validation failed");
        fallback_to_software_rendering();
        return;
    }
    
    struct onatu_output *output, *tmp_output;
    wl_list_for_each_safe(output, tmp_output, &compositor->outputs, link) {
        wl_list_remove(&output->link);
        free(output);
    }

    wlr_backend_destroy(compositor->backend);
    wl_display_destroy(compositor->display);
}

/**
 * @brief Renders a single frame of the compositor
 * 
 * This function performs the following operations:
 * - Clears the OpenGL color buffer
 * - Validates shader programs, falls back to software rendering if validation fails
 * - Iterates through all outputs and removes them from the compositor
 * - Destroys the backend and Wayland display
 * 
 * This is the main rendering loop function that handles the visual output
 * of the compositor. It ensures proper cleanup of resources when rendering fails.
 */
static void output_configure(struct wlr_output *output, float scale) {
    struct wlr_output_state state;
    wlr_output_state_init(&state);
    wlr_output_state_set_scale(&state, scale);
    wlr_output_commit_state(output, &state);
    wlr_output_state_finish(&state);
}

/**
 * @brief Handles the addition of a new output device
 * @param listener Wayland listener structure
 * @param data Pointer to the wlr_output event data
 * 
 * This function performs the following operations:
 * - Allocates and initializes a new output structure
 * - Sets up the output's compositor reference and layout mode
 * - Marks the output as primary if it's the first output
 * - Initializes the output with the compositor's allocator and renderer
 * - Adds the output to the compositor's output list
 * - Configures the output's layout mode
 * 
 * If output allocation fails, an error message is printed and the function returns early.
 */
static void handle_new_output(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_output);
    struct wlr_output *wlr_output = data;

    struct onatu_output *output = calloc(1, sizeof(struct onatu_output));
    if (!output) {
        fprintf(stderr, "Failed to allocate output\n");
        return;
    }

    output->wlr_output = wlr_output;
    output->compositor = compositor;

    output->layout_mode = OUTPUT_LAYOUT_EXTEND;

    if (wl_list_empty(&compositor->outputs)) {
        output->display_config.primary = true;
    } else {
        output->display_config.primary = false;
    }

    output_init(output, wlr_output, compositor->allocator, compositor->renderer, compositor);
    wl_list_insert(&compositor->outputs, &output->link);

    output_set_layout_mode(output, output->layout_mode);
}

/**
 * @brief Handles the removal of an output device
 * @param listener Wayland listener structure
 * @param data Pointer to the wlr_output event data
 * 
 * This function performs the following operations:
 * - Iterates through all outputs to find the matching one
 * - Removes the output from the compositor's output list
 * - Frees the output structure
 * - If no outputs remain, prints an error message
 * - Otherwise, marks the first remaining output as primary
 * 
 * Ensures proper cleanup of resources when an output is disconnected.
 */
static void handle_output_removed(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, output_removed);
    struct wlr_output *wlr_output = data;

    struct onatu_output *output, *tmp;
    wl_list_for_each_safe(output, tmp, &compositor->outputs, link) {
        if (output->wlr_output == wlr_output) {
            wl_list_remove(&output->link);
            free(output);
            break;
        }
    }

    if (wl_list_empty(&compositor->outputs)) {
        fprintf(stderr, "No outputs connected\n");
    } else {
        struct onatu_output *primary_output = wl_container_of(compositor->outputs.next, primary_output, link);
        primary_output->display_config.primary = true;
    }
}

/**
 * @brief Handles the addition of a new input device
 * @param listener Wayland listener structure
 * @param data Pointer to the wlr_input_device event data
 * 
 * This function performs the following operations:
 * - Identifies the type of input device (keyboard or pointer)
 * - Adds the device to the appropriate input handler
 * - Keyboard devices are handled by keyboard_add()
 * - Pointer devices are handled by pointer_add()
 * - Other input device types are ignored
 * 
 * Ensures proper initialization of input devices and their integration
 * with the compositor's input handling system.
 */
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

/**
 * @brief Sets focus to the specified window
 * @param compositor Pointer to the compositor instance
 * @param window Pointer to the window to focus
 * 
 * This function performs the following operations:
 * - Validates the window and its surface type
 * - Skips if the window is already focused
 * - Clears focus from the previously focused window
 * - Sets the new window as focused
 * - Notifies the seat about the keyboard focus change
 * 
 * Ensures proper focus handling and keyboard input redirection
 * to the newly focused window.
 */
void focus_window(struct onatu_compositor *compositor, struct onatu_window *window) {
    if (window && window->xdg_surface && !wlr_surface_is_xdg_surface(window->xdg_surface->surface)) return;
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

/**
 * @brief Moves a window to the specified position
 * @param window Pointer to the window structure to move
 * @param x New x-coordinate for the window
 * @param y New y-coordinate for the window
 * 
 * This function performs the following operations:
 * - Updates the window's internal position coordinates
 * - Sets the scene node position to match the new coordinates
 * 
 * The position change takes effect immediately without animation.
 */
void compositor_move_window(struct onatu_window *window, int x, int y) {
    window->x = x;
    window->y = y;
    wlr_scene_node_set_position(&window->scene_node->node, x, y);
}

/**
 * @brief Sets the title of a window
 * @param window Pointer to the window structure to modify
 * @param title New title string to set
 * 
 * This function performs the following operations:
 * - Updates the window's title using the Wayland XDG toplevel API
 * - Frees the previous title string if it exists
 * - Duplicates and stores the new title string
 * 
 * The title change is immediately visible in the window's title bar.
 */
void compositor_set_title(struct onatu_window *window, const char *title) {
    wlr_xdg_toplevel_set_title(window->xdg_surface->toplevel, title);
    free(window->title);
    window->title = strdup(title);
}

/**
 * @brief Arranges windows in a tiled layout across all outputs
 * @param compositor Pointer to the compositor instance
 * 
 * This function performs the following operations:
 * - Skips if no windows are present
 * - Iterates through all connected outputs
 * - Calculates window count and optimal grid dimensions
 * - Determines cell size based on output resolution and window count
 * - Positions each window in its corresponding grid cell
 * - Sets window size with small margins
 * - Focuses the first window in the layout
 * 
 * The tiling algorithm creates a grid that approximates a square layout
 * while maintaining equal cell sizes across the output.
 */
void tile_windows(struct onatu_compositor *compositor) {
    if (wl_list_empty(&compositor->windows)) return;

    struct onatu_output *output;
    wl_list_for_each(output, &compositor->outputs, link) {
        int width = output->wlr_output->width;
        int height = output->wlr_output->height;
        
        int window_count = 0;
        struct onatu_window *w;
        wl_list_for_each(w, &compositor->windows, link) window_count++;

        int cols = (int)ceil(sqrt(window_count));
        int rows = (window_count + cols - 1) / cols;
        
        int cell_width = width / cols;
        int cell_height = height / rows;
        
        int i = 0;
        wl_list_for_each(w, &compositor->windows, link) {
            int col = i % cols;
            int row = i / cols;
            
            w->x = output->x + col * cell_width + 5;
            w->y = output->y + row * cell_height + 5;
            wlr_xdg_toplevel_set_size(w->xdg_surface, 
                cell_width - 10, cell_height - 10);
            
            if (i == 0) focus_window(compositor, w);
            i++;
        }
    }
}

/**
 * @brief Arranges windows in a stacked layout
 * @param compositor Pointer to the compositor instance
 * 
 * This function performs the following operations:
 * - Iterates through all windows in the compositor
 * - Positions each window at a fixed x-coordinate with increasing y-offset
 * - Sets a fixed window size for all windows
 * - Increments y-offset for each subsequent window
 * 
 * The stacking layout creates a vertical arrangement of windows
 * with consistent spacing between them.
 */
void stack_windows(struct onatu_compositor *compositor) {
    struct onatu_window *w;
    int y_offset = 50;
    wl_list_for_each(w, &compositor->windows, link) {
        w->x = 50;
        w->y = y_offset;
        wlr_xdg_toplevel_set_size(w->xdg_surface, 600, 400);
        y_offset += 450;
    }
}

/**
 * @brief Sorts windows by their z-index in descending order
 * @param compositor Pointer to the compositor instance
 * 
 * This function performs the following operations:
 * - Collects up to 64 windows into a temporary array
 * - Sorts the windows using bubble sort algorithm based on z-index
 * - Removes all windows from the compositor's window list
 * - Reinserts the windows in sorted order
 * 
 * The sorting ensures that windows with higher z-index values appear
 * earlier in the window list, which typically corresponds to being
 * visually above other windows.
 */
void sort_windows_by_zindex(struct onatu_compositor *compositor) {
    struct onatu_window *windows[64];
    int count = 0;

    struct onatu_window *win;
    wl_list_for_each(win, &compositor->windows, link) {
        if (count < 64) windows[count++] = win;
    }

    for (int i = 0; i < count-1; i++) {
        for (int j = 0; j < count-i-1; j++) {
            if (windows[j]->z_index < windows[j+1]->z_index) {
                struct onatu_window *temp = windows[j];
                windows[j] = windows[j+1];
                windows[j+1] = temp;
            }
        }
    }

    wl_list_remove(&compositor->windows);
    wl_list_init(&compositor->windows);
    for (int i = 0; i < count; i++) {
        wl_list_insert(&compositor->windows, &windows[i]->link);
    }
}

/**
 * @brief Sets a window to floating mode
 * @param window Pointer to the window structure to float
 * 
 * This function performs the following operations:
 * - Marks the window as floating
 * - Defines a default geometry for the floating window
 * - Sets the window size to match the defined geometry
 * - Schedules a configuration update for the window
 * 
 * Floating windows are not affected by tiling or stacking layouts
 * and can be freely moved and resized by the user.
 */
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

/**
 * @brief Maximizes a window to fill the entire screen
 * @param compositor Pointer to the compositor instance
 * @param window Pointer to the window structure to maximize
 * 
 * This function performs the following operations:
 * - Skips maximization if the window is currently animating
 * - Animates the window to the maximized position and size
 * - Marks the window as maximized
 * - Sets the window size to match the compositor's maximum dimensions
 * 
 * The maximization process uses smooth animation for a better user experience.
 */
void maximize_window(struct onatu_compositor *compositor, struct onatu_window *window) {
    if (window->animation.active) return;
    
    composinator_animate_window(window, 0, 0, compositor->max_width, compositor->max_height);
    window->is_maximized = true;
    wlr_xdg_toplevel_set_size(window->xdg_surface->toplevel,
        compositor->max_width,
        compositor->max_height);
}

/**
 * @brief Restores a window from maximized state to normal size
 * @param window Pointer to the window structure to unmaximize
 * 
 * This function performs the following operations:
 * - Skips if the window is not currently maximized
 * - Gets the window's toplevel surface
 * - Sets the toplevel surface to non-maximized state
 * - Updates the window's maximized flag
 * 
 * The window will return to its previous size and position
 * before being maximized.
 */
void unmaximize_window(struct onatu_window *window) {
    if (!window->is_maximized) return;

    struct wlr_xdg_toplevel *toplevel = window->xdg_surface->toplevel;
    wlr_xdg_toplevel_set_maximized(toplevel, false);
    window->is_maximized = false;
}

/**
 * @brief Logs a formatted message to the compositor's log file
 * @param comp Pointer to the compositor instance
 * @param fmt Format string for the log message
 * @param ... Variable arguments for the format string
 * 
 * This function performs the following operations:
 * - Initializes a variable argument list
 * - Writes the formatted message to the log file
 * - Adds a newline character after the message
 * - Cleans up the variable argument list
 * 
 * The log file must be properly initialized before using this function.
 */
void LOG(struct onatu_compositor *comp, const char *fmt, ...) {
    va_list args;
    va_start(args, fmt);
    vfprintf(comp->log_file, fmt, args);
    fprintf(comp->log_file, "\n");
    va_end(args);
}

/**
 * @brief Adds a keyboard device to the compositor
 * @param compositor Pointer to the compositor instance
 * @param device Pointer to the input device structure
 * 
 * This function performs the following operations:
 * - Creates a keyboard object from the input device
 * - Allocates and initializes a keyboard key event listener
 * - Sets up the keyboard key event handler
 * - Allocates and initializes a gesture context
 * - Associates the compositor with the gesture context
 * - Sets the gesture context as user data for the keyboard
 * 
 * The keyboard will now be able to receive and process key events.
 */
void keyboard_add(struct onatu_compositor *compositor, struct wlr_input_device *device) {
    struct wlr_keyboard *keyboard = wlr_keyboard_from_input_device(device);
    
    struct wl_listener *keyboard_key = calloc(1, sizeof(struct wl_listener));
    keyboard_key->notify = handle_keyboard_key;
    wl_signal_add(&keyboard->events.key, keyboard_key);

    struct gesture_context *ctx = calloc(1, sizeof(struct gesture_context));
    ctx->compositor = compositor;
    wlr_keyboard_set_user_data(keyboard, ctx);
}

/**
 * @brief Handles the beginning of a pointer swipe gesture
 * @param listener Wayland listener structure
 * @param data Pointer to the swipe begin event data
 * 
 * This function performs the following operations:
 * - Retrieves the gesture context from the listener
 * - Marks the swipe gesture as active
 * - Stores the number of fingers used in the swipe gesture
 * 
 * The swipe gesture can be used for navigation or other multi-touch interactions.
 */
static void handle_pointer_swipe_begin(struct wl_listener *listener, void *data) {
    struct gesture_context *ctx = wl_container_of(listener, ctx, swipe_begin);
    ctx->gesture_data.swipe.active = true;
    ctx->gesture_data.swipe.fingers = ((struct wlr_pointer_swipe_begin_event*)data)->fingers;
}

/**
 * @brief Handles updates to a pointer pinch gesture
 * @param listener Wayland listener structure
 * @param data Pointer to the pinch update event data
 * 
 * This function performs the following operations:
 * - Retrieves the gesture context from the listener
 * - Extracts the pinch update event data
 * - Compares the new scale factor with the previous value
 * - Calls the zoom gesture handler if the scale has changed
 * 
 * The pinch gesture is typically used for zooming or scaling operations.
 */
static void handle_pointer_pinch_update(struct wl_listener *listener, void *data) {
    struct gesture_context *ctx = wlr_container_of(listener, ctx, pinch_update);
    struct wlr_pointer_pinch_update_event *event = data;
    
    if(ctx->gesture_data.pinch.scale != event->scale) {
        handle_zoom_gesture(ctx->compositor, event->scale);
    }
}

/**
 * @brief Calculates animation interpolation based on easing type
 * @param ease The easing type to use for interpolation
 * @param t Normalized time value (0.0 to 1.0)
 * @return Interpolated value based on easing function
 * 
 * This function implements various easing functions:
 * - EASE_IN_OUT_CUBIC: Smooth cubic acceleration/deceleration
 * - EASE_OUT_BACK: Overshooting cubic easing
 * - Default: Linear interpolation (no easing)
 * 
 * The easing functions provide more natural-looking animations
 * by controlling the rate of change over time.
 */
float animation_interpolate(enum animation_ease ease, float t) {
    switch(ease) {
    case EASE_IN_OUT_CUBIC:
        return t < 0.5 ? 4*t*t*t : 1-pow(-2*t+2,3)/2;
    case EASE_OUT_BACK: {
        float c1 = 1.70158;
        return 1 + c1*pow(t-1,3) + c1*pow(t-1,2);
    }
    default:
        return t;
    }
}

/**
 * @brief Updates the animation state based on physical simulation
 * @param anim Pointer to the animation structure to update
 * @return 1 if animation is still active, 0 if animation has completed
 * 
 * This function implements a spring-damper system to simulate smooth animation:
 * - Uses stiffness and damping constants to control animation behavior
 * - Calculates acceleration based on distance to target and current velocity
 * - Updates velocity and position for both x and y axes
 * - Uses a fixed time step (dt) for consistent animation speed
 * - Returns 1 if the animation is still active (position not yet reached target)
 * - Returns 0 if the animation has completed (position close enough to target)
 * 
 * The spring-damper system provides natural-looking animations with smooth
 * acceleration and deceleration.
 */
int animation_update(struct animation *anim) {
    const float stiffness = 400.0f;
    const float damping = 25.0f;
    const float dt = 0.016f;

    float dx = anim->target_x - anim->x;
    float ax = stiffness * dx - damping * anim->velocity_x;
    anim->velocity_x += ax * dt;
    anim->x += anim->velocity_x * dt;

    float dy = anim->target_y - anim->y;
    float ay = stiffness * dy - damping * anim->velocity_y;
    anim->velocity_y += ay * dt;
    anim->y += anim->velocity_y * dt;

    return fabsf(dx) > 0.1f || fabsf(dy) > 0.1f;
}

static void handle_log_event(int fd, uint32_t mask, void *data) {
    struct onatu_compositor *compositor = (struct onatu_compositor *)data;

    if (mask & WL_EVENT_ERROR) {
        fprintf(stderr, "Error occurred while monitoring log file\n");
        return;
    }

    if (mask & WL_EVENT_HANGUP) {
        fprintf(stderr, "Log file monitoring disconnected\n");
        return;
    }

    char buffer[1024];
    ssize_t bytes_read = read(fd, buffer, sizeof(buffer) - 1);
    if (bytes_read <= 0) {
        if (bytes_read == 0) {
            fprintf(stderr, "Log file monitoring ended\n");
        } else {
            fprintf(stderr, "Failed to read from log file: %s\n", strerror(errno));
        }
        return;
    }

    buffer[bytes_read] = '\0';

    printf("Log: %s\n", buffer);

    if (compositor->log_file) {
        fprintf(compositor->log_file, "%s", buffer);
        fflush(compositor->log_file);
    }
}
