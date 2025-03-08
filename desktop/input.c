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

static void keyboard_key_notify(struct wl_listener *listener, void *data);
static void pointer_button_notify(struct wl_listener *listener, void *data);

void keyboard_add(struct onatu_compositor *compositor, struct wlr_input_device *device) {
    struct wlr_keyboard *keyboard = wlr_keyboard_from_input_device(device);

    struct xkb_context *context = xkb_context_new(XKB_CONTEXT_NO_FLAGS);
    struct xkb_keymap *keymap = xkb_keymap_new_from_names(context, NULL, XKB_KEYMAP_COMPILE_NO_FLAGS);
    wlr_keyboard_set_keymap(keyboard, keymap);
    xkb_keymap_unref(keymap);
    xkb_context_unref(context);

    struct wl_listener *listener = calloc(1, sizeof(struct wl_listener));
    listener->notify = keyboard_key_notify;
    wl_signal_add(&keyboard->events.key, listener);

    wlr_seat_set_keyboard(compositor->seat, keyboard);
    wl_list_insert(&compositor->keyboards, &listener->link);
    printf("New keyboard detected: %s\n", device->name);
}

void pointer_add(struct onatu_compositor *compositor, struct wlr_input_device *device) {
    struct wlr_pointer *pointer = wlr_pointer_from_input_device(device);

    struct wl_listener *listener = calloc(1, sizeof(struct wl_listener));
    listener->notify = pointer_motion_notify;
    wl_signal_add(&pointer->events.motion, listener);

    wl_list_insert(&compositor->pointers, &listener->link);
    printf("New pointer detected: %s\n", device->name);
}

static void keyboard_key_notify(struct wl_listener *listener, void *data) {
    struct wlr_keyboard_key_event *event = data;
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_input);
    struct key_binding *active_bindings = NULL;
    size_t binding_count = 0;
    load_keybindings(&active_bindings, &binding_count);

    for (size_t i = 0; i < binding_count; i++) {
        if (event->keycode == active_bindings[i].keycode && 
            (modifiers & MOD_MASK) == active_bindings[i].modifiers) {
            active_bindings[i].handler(compositor);
            return;
        }
    }
}

static void pointer_button_notify(struct wl_listener *listener, void *data) {
    struct wlr_pointer_button_event *event = data;
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_input);
    
    if (event->state == WLR_BUTTON_PRESSED) {
        if (compositor->grabbed_window && 
            event->x >= compositor->grabbed_window->x &&
            event->x <= compositor->grabbed_window->x + 400 &&
            event->y >= compositor->grabbed_window->y - 30 &&
            event->y <= compositor->grabbed_window->y) {
            compositor->grabbed_window->is_dragging = true;
        }
    } else {
        if (compositor->grabbed_window) {
            compositor->grabbed_window->is_dragging = false;
        }
    }
}

static void pointer_motion_notify(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_input);
    struct wlr_pointer_motion_event *event = data;
    const double ACCELERATION_FACTOR = 0.15;

    if (compositor->grabbed_window) {
        compositor->grabbed_window->xdg_surface->surface->current.committed |= WLR_SURFACE_STATE_BUFFER;
        wlr_xdg_toplevel_set_position(compositor->grabbed_window->xdg_surface,
            event->delta_x + compositor->grabbed_window->x,
            event->delta_y + compositor->grabbed_window->y);
    }
    wlr_cursor_move(compositor->cursor, &event->pointer->base, 
        event->delta_x * ACCELERATION_FACTOR, 
        event->delta_y * ACCELERATION_FACTOR);
    wlr_seat_pointer_notify_motion(compositor->seat, event->time_msec, 
        compositor->cursor->x, compositor->cursor->y);

    struct onatu_window *window;
    wl_list_for_each_reverse(window, &compositor->windows, link) {
        if (wlr_surface_accepts_input(window->xdg_surface->surface)) {
            double sx, sy;
            if (wlr_surface_point_accepts_input(window->xdg_surface->surface,
                    compositor->cursor->x - window->x,
                    compositor->cursor->y - window->y,
                    &sx, &sy)) {
                focus_window(compositor, window);
                wlr_seat_pointer_notify_enter(compositor->seat, window->xdg_surface->surface, sx, sy);
                return;
            }
        }
    }
    wlr_seat_pointer_notify_clear_focus(compositor->seat);

    if (compositor->focused_window) {
        struct wlr_surface *surface = compositor->focused_window->xdg_surface->surface;
        wlr_seat_pointer_notify_enter(compositor->seat, surface, 
            compositor->cursor->x, compositor->cursor->y);
    }
}

static void load_keybindings(struct key_binding **bindings, size_t *count) {
    static struct key_binding defaults[] = {
        {KEY_F4, MOD_NONE, exit_compositor},
        {KEY_T, MOD_CTRL, toggle_tiling},
        {KEY_S, MOD_CTRL, toggle_stacking},
        {KEY_Q, MOD_ALT, close_window},
        {KEY_F, MOD_CTRL|MOD_SHIFT, toggle_floating}
    };
    *bindings = defaults;
    *count = sizeof(defaults)/sizeof(defaults[0]);
}

static void handle_scale_gesture(double ratio);

static void handle_touch_down(struct wl_listener *listener, void *data) {
    struct wlr_touch_down_event *event = data;
    
    struct touch_point *point = calloc(1, sizeof(*point));
    if (!point) {
        LOG(compositor, "ERROR: Failed to allocate touch point");
        return;
    }
    
    point->id = event->touch_id;
    point->current_x = event->x;
    point->current_y = event->y;
    clock_gettime(CLOCK_MONOTONIC, &point->start_time);
}

static void detect_gesture(struct touch_point *points, int count, double last_distance) {
    if (count == 2) {
        double dx = points[1].current_x - points[0].current_x;
        double dy = points[1].current_y - points[0].current_y;
        double distance = sqrt(dx*dx + dy*dy);
        
        if (fabs(distance - last_distance) > 5.0) {
            handle_scale_gesture(distance / last_distance);
        }
    }
}

static void pointer_motion_notify(struct wl_listener *listener, void *data) {
    if (compositor->grabbed_window && compositor->grabbed_window->is_dragging) {
        compositor->grabbed_window->x += event->delta_x;
        compositor->grabbed_window->y += event->delta_y;
        
        wlr_xdg_toplevel_set_position(compositor->grabbed_window->xdg_surface, 
            compositor->grabbed_window->x, compositor->grabbed_window->y);
        wlr_scene_node_set_position(&compositor->grabbed_window->titlebar->node,
            compositor->grabbed_window->x, compositor->grabbed_window->y - 30);
    }
}
