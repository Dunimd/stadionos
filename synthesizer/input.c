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
static void pointer_motion_notify(struct wl_listener *listener, void *data);
static void load_keybindings(struct key_binding **bindings, size_t *count);
static void handle_scale_gesture(double ratio);
static void handle_touch_down(struct wl_listener *listener, void *data);
static void detect_gesture(struct touch_point *points, int count, double last_distance);
 
static void handle_titlebar_button(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, titlebar_button_press);
    if (compositor->focused_window) {
        compositor->close_window(compositor->focused_window);
    }
}
 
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

void setup_window_decoration(struct onatu_window *window) {
    window->compositor->titlebar_bg = wlr_scene_rect_create(
        window->compositor->scene, 400, 30, (float[4]){0.2, 0.2, 0.2, 1.0});
    wlr_scene_node_set_position(&window->compositor->titlebar_bg->node, window->x, window->y - 30);

    window->compositor->close_btn = wlr_scene_button_create(
        window->compositor->scene, 30, 30, (float[4]){1.0, 0.0, 0.0, 1.0});
    wlr_scene_node_set_position(&window->compositor->close_btn->node, window->x + 370, window->y - 28);

    window->compositor->titlebar_button_press.notify = handle_titlebar_button;
    wl_signal_add(&window->compositor->close_btn->events.click,
        &window->compositor->titlebar_button_press);
}

void sapi_register_pointer_handler(void (*handler)(int, int, int)) {
    s_compositor->pointer_handler = handler;
}

void pointer_add(struct onatu_compositor *compositor, struct wlr_input_device *device) {
    struct wlr_pointer *pointer = wlr_pointer_from_input_device(device);

    struct wl_listener *listener = calloc(1, sizeof(struct wl_listener));
    listener->notify = pointer_motion_notify;
    wl_signal_add(&pointer->events.motion, listener);

    wl_list_insert(&compositor->pointers, &listener->link);

    if (compositor->focused_window) {
        setup_window_decoration(compositor->focused_window);
    }
    printf("New pointer detected: %s\n", device->name);
}

static void sapi_key_handler(struct wl_listener *listener, void *data) {
    struct wlr_keyboard_key_event *event = data;
    if (s_compositor->key_handler) {
        s_compositor->key_handler(event->keycode, wlr_keyboard_get_modifiers(s_compositor->keyboard));
    }
}

static void keyboard_key_notify(struct wl_listener *listener, void *data) {
    if (modifiers == WLR_MODIFIER_LOGO && keycode == KEY_ENTER) {
        compositor->current_layout = 
            (compositor->current_layout == LAYOUT_TILED) ? 
            LAYOUT_FLOAT : LAYOUT_TILED;
        arrange_windows(compositor);
    }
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
        if (compositor->grabbed_window) {
            int border_margin = 5;
            int window_right = compositor->grabbed_window->x + compositor->grabbed_window->width;
            int window_bottom = compositor->grabbed_window->y + compositor->grabbed_window->height;

            if (event->x >= window_right - border_margin) {
                compositor->grabbed_window->resize_edge = RESIZE_RIGHT;
            } else if (event->x <= compositor->grabbed_window->x + border_margin) {
                compositor->grabbed_window->resize_edge = RESIZE_LEFT;
            } else if (event->y >= window_bottom - border_margin) {
                compositor->grabbed_window->resize_edge = RESIZE_BOTTOM;
            } else if (event->y <= compositor->grabbed_window->y + border_margin) {
                compositor->grabbed_window->resize_edge = RESIZE_TOP;
            } else {
                compositor->grabbed_window->resize_edge = RESIZE_NONE;
            }

            compositor->grabbed_window->resizing = 
                (compositor->grabbed_window->resize_edge != RESIZE_NONE);
        }

        if (compositor->grabbed_window && 
            event->x >= compositor->grabbed_window->x &&
            event->x <= compositor->grabbed_window->x + compositor->grabbed_window->width &&
            event->y >= compositor->grabbed_window->y - 30 &&
            event->y <= compositor->grabbed_window->y) {
            compositor->grabbed_window->is_dragging = true;
            compositor->grabbed_window->resizing = false;
        }
    } else {
        if (compositor->grabbed_window && compositor->grabbed_window->resizing) {
            int dx = event->delta_x * ACCELERATION_FACTOR;
            int dy = event->delta_y * ACCELERATION_FACTOR;
            
            switch (compositor->grabbed_window->resize_edge) {
                case RESIZE_LEFT:
                    compositor->grabbed_window->x += dx;
                    compositor->grabbed_window->width -= dx;
                    break;
                case RESIZE_RIGHT:
                    compositor->grabbed_window->width += dx;
                    break;
                case RESIZE_TOP:
                    compositor->grabbed_window->y += dy;
                    compositor->grabbed_window->height -= dy;
                    break;
                case RESIZE_BOTTOM:
                    compositor->grabbed_window->height += dy;
                    break;
                default: break;
            }
            
            wlr_xdg_toplevel_set_size(compositor->grabbed_window->xdg_surface,
                compositor->grabbed_window->width,
                compositor->grabbed_window->height);
             
            wlr_scene_node_set_position(&compositor->grabbed_window->titlebar_bg->node,
                compositor->grabbed_window->x, compositor->grabbed_window->y - 30);
        } else if (compositor->grabbed_window) {
            compositor->grabbed_window->is_dragging = false;
        }
    }
}

static void sapi_pointer_handler(struct wl_listener *listener, void *data) {
    struct wlr_pointer_motion_event *event = data;
    if (s_compositor->pointer_handler) {
        s_compositor->pointer_handler(event->delta_x, event->delta_y, 0);
    }
}

static void pointer_motion_notify(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_input);
    struct wlr_pointer_motion_event *event = data;
    const double ACCELERATION_FACTOR = 0.15;

    if (compositor->grabbed_window && compositor->grabbed_window->resizing) {
        int dx = event->delta_x * ACCELERATION_FACTOR;
        int dy = event->delta_y * ACCELERATION_FACTOR;
        
        switch (compositor->grabbed_window->resize_edge) {
            case RESIZE_LEFT:
                compositor->grabbed_window->x += dx;
                compositor->grabbed_window->width -= dx;
                break;
            case RESIZE_RIGHT:
                compositor->grabbed_window->width += dx;
                break;
            case RESIZE_TOP:
                compositor->grabbed_window->y += dy;
                compositor->grabbed_window->height -= dy;
                break;
            case RESIZE_BOTTOM:
                compositor->grabbed_window->height += dy;
                break;
            default: break;
        }
        
        wlr_xdg_toplevel_set_size(compositor->grabbed_window->xdg_surface,
            compositor->grabbed_window->width,
            compositor->grabbed_window->height);
        
        wlr_scene_node_set_position(&compositor->grabbed_window->titlebar_bg->node,
            compositor->grabbed_window->x, compositor->grabbed_window->y - 30);
    } else if (compositor->grabbed_window) {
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

static void handle_scale_gesture(double ratio) {
}
 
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
case KEY_EVENT:
    {
        SynthCommand cmd = {
            .type = INPUT_EVENT,
            .input_event = {
                .type = KEYBOARD_EVENT,
                .keycode = event->keycode,
                .state = event->state
            }
        };
        sapi_bridge_liulifx(&cmd);
    }
    break;
case MOUSE_EVENT:
    {
        SynthCommand cmd = {
            .type = INPUT_EVENT,
            .input_event = {
                .type = MOUSE_EVENT,
                .position = event->position,
                .button_state = event->button_state
            }
        };
        sapi_bridge_liulifx(&cmd);
    }
    break;
