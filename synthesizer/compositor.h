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

#ifndef STADIONOS_COMPOSITOR_H
#define STADIONOS_COMPOSITOR_H

#include <math.h>
#include <time.h>
#include <stdio.h>
#include <errno.h>
#include <signal.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/un.h>
#include <EGL/egl.h>
#include <GLES2/gl2.h>
#include <drm_fourcc.h>
#include <wlr/config.h>
#include <sys/socket.h>
#include <wlr/backend.h>
#include <wlr/util/log.h>
#include <wlr/xwayland.h>
#include <wlr/backend/drm.h>
#include <wlr/backend/multi.h>
#include <wlr/types/wlr_seat.h>
#include <wlr/types/wlr_scene.h>
#include <wlr/backend/wayland.h>
#include <wayland-server-core.h>
#include <wlr/backend/session.h>
#include <xkbcommon/xkbcommon.h>
#include <wlr/types/wlr_touch.h>
#include <wlr/types/wlr_matrix.h>
#include <wlr/render/allocator.h>
#include <wlr/types/wlr_output.h>
#include <wlr/types/wlr_cursor.h>
#include <wlr/types/wlr_pointer.h>
#include <wlr/types/wlr_surface.h>
#include <wlr/types/wlr_keyboard.h>
#include <wlr/types/wlr_xdg_shell.h>
#include <wlr/render/wlr_renderer.h>
#include <linux/input-event-codes.h>
#include <wlr/types/wlr_input_device.h>
#include <wlr/types/wlr_xdg_decoration_v1.h>

#include "output.h"
#include "animation.h"

struct onatu_compositor {
    struct wl_display *display;
    struct wlr_backend *backend;
    struct wlr_renderer *renderer;
    struct wlr_allocator *allocator;
    struct wlr_scene *scene;
    struct wlr_scene_output_layout *scene_layout;
    struct wlr_output_layout *output_layout;
    struct wl_list outputs;
    struct wl_list keyboards;
    struct wl_list pointers;
    struct wl_list windows;
    struct wlr_seat *seat;
    struct wlr_cursor *cursor;
    struct wlr_xdg_shell *xdg_shell;
    struct wlr_xwayland *xwayland;
    struct wl_listener new_output;
    struct wl_listener new_input;
    struct wl_listener new_xdg_surface;
    struct wl_listener new_xwayland_surface;
    struct wl_listener output_removed;
    struct wl_listener new_decoration;
    struct wlr_scene_rect *border_rect;
    struct wlr_scene_rect *titlebar_bg;
    struct wlr_scene_button *close_btn;
    struct wl_listener titlebar_button_press;
    struct onatu_window *focused_window;
    struct onatu_output *focused_output;
    struct onatu_workspace *current_workspace;
    struct wl_list workspaces;
    int max_height;
    int total_width;
    int max_width;
    int max_z_index;
    bool software_fallback;
    FILE *log_file;
    struct wl_event_loop *log_monitor;
    uint32_t color_correction_lut[256];
    void (*key_handler)(xkb_keycode_t, uint32_t);
    void (*pointer_handler)(int, int, int);
    enum layout_mode current_layout;
    xkb_keycode_t last_keycode;
};

extern struct onatu_compositor global_compositor;

enum layout_mode {
    LAYOUT_TILED,
    LAYOUT_STACKED,
    LAYOUT_FLOAT
};

typedef enum {
    LAYOUT_FLOATING
} WindowLayoutType;

struct gesture_context {
    struct onatu_compositor *compositor;
    struct {
        bool active;
        int fingers;
    } gesture_data;
};

typedef struct {
    float titlebar_height; 
    float border_width;
    float corner_radius;
    float shadow_radius;
    float shadow_opacity;
    float titlebar_color[4];
    float border_color[4];
    float shadow_color[4];
    bool blur_enabled;
    float blur_radius;
} WindowTheme;

typedef struct {
    struct wlr_scene_rect *titlebar;
    struct wlr_scene_rect *border;
    struct wlr_scene_rect *shadow;
    struct wlr_scene_button *min_btn;
    struct wlr_scene_button *max_btn;
    struct wlr_scene_button *close_btn;
    struct wlr_scene_image *app_icon;
} WindowDecoration;

typedef struct onatu_workspace {
    struct wl_list windows;
    int index; 
    struct wl_list link;
} onatu_workspace;

typedef struct onatu_window {
    int z_index;
    struct wlr_xdg_surface *xdg_surface;
    struct wlr_scene_node *scene_node;
    bool is_focused;
    bool is_maximized;
    bool is_fullscreen;
    struct {
        bool active;
        float progress;
        int target_x, target_y;
        int target_width, target_height;
        uint32_t start_time;
    } animation;
    struct wl_list link;
    struct wl_listener destroy;
    struct wl_listener map;
    struct wl_listener commit;
    bool is_floating;
    int x, y;
    int width, height;
    char *title;
    struct onatu_compositor *compositor;
    time_t last_commit_time;
    struct {
        int frames_dropped;
        float average_frametime;
    } render_stats;
    WindowDecoration decoration;
    WindowTheme theme;
    char *app_id;
} onatu_window;

void compositor_init(struct onatu_compositor *compositor);
int  compositor_run(struct onatu_compositor *compositor);
void compositor_destroy(struct onatu_compositor *compositor);
void keyboard_add(struct onatu_compositor *compositor, struct wlr_input_device *device);
void pointer_add(struct onatu_compositor *compositor, struct wlr_input_device *device);
void focus_window(struct onatu_compositor *compositor, struct onatu_window *window);
void tile_windows(struct onatu_compositor *compositor);
void stack_windows(struct onatu_compositor *compositor);
void float_window(struct onatu_window *window);
void maximize_window(struct onatu_compositor *compositor, struct onatu_window *window);
void unmaximize_window(struct onatu_window *window);
void workspace_init(struct onatu_compositor *compositor);
void workspace_switch(struct onatu_compositor *compositor, int workspace_index);
void workspace_add_window(struct onatu_workspace *workspace, struct onatu_window *window);
void workspace_remove_window(struct onatu_workspace *workspace, struct onatu_window *window);
void setup_window_decoration(struct onatu_window *window);
void apply_window_theme(struct onatu_window *window, WindowTheme *theme);
void load_default_theme(WindowTheme *theme);
void load_theme_from_file(WindowTheme *theme, const char *file_path);
void draw_rounded_rect(struct wlr_renderer *renderer, int x, int y, int width, int height, float radius);
void apply_blur_effect(struct wlr_renderer *renderer, int x, int y, int width, int height, float radius);
void load_app_icon(struct onatu_window *window, const char *app_id);

#endif // STADIONOS_COMPOSITOR_H