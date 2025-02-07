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
static void pointer_motion_notify(struct wl_listener *listener, void *data);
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

    struct wl_listener *button_listener = calloc(1, sizeof(struct wl_listener));
    button_listener->notify = pointer_button_notify;
    wl_signal_add(&pointer->events.button, button_listener);

    wl_list_insert(&compositor->pointers, &listener->link);
    wl_list_insert(&compositor->pointers, &button_listener->link);
    printf("New pointer detected: %s\n", device->name);
}

static void keyboard_key_notify(struct wl_listener *listener, void *data) {
    struct wlr_keyboard_key_event *event = data;
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_output);

    struct wlr_surface *focus_surface = compositor->seat->keyboard_state.focused_surface;
    if (focus_surface) {
        wlr_seat_keyboard_notify_key(compositor->seat, event->time_msec, event->keycode, event->state);
    }
}

static void pointer_motion_notify(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_input);
    struct wlr_pointer_motion_event *event = data;

    wlr_cursor_move(compositor->cursor, event->device, event->delta_x, event->delta_y);

    double cursor_x, cursor_y;
    wlr_cursor_get_position(compositor->cursor, &cursor_x, &cursor_y);
    wlr_seat_pointer_notify_motion(compositor->seat, event->time_msec, cursor_x, cursor_y);
}

static void pointer_button_notify(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_input);
    struct wlr_pointer_button_event *event = data;

    if (event->state == WLR_BUTTON_PRESSED) {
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