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

struct keyboard_listener {
    struct wl_listener key;
    struct wl_listener modifiers;
    struct onatu_compositor *compositor;
    struct wlr_keyboard *keyboard;
    struct wl_list link;
};

struct pointer_listener {
    struct wl_listener motion;
    struct wl_listener button;
    struct wl_listener axis;
    struct onatu_compositor *compositor;
    struct wl_list link;
};

static struct onatu_window *window_at(struct onatu_compositor *compositor, double x, double y) {
    struct onatu_window *window;
    wl_list_for_each_reverse(window, &compositor->windows, link) {
        if (x >= window->x && x <= window->x + window->width &&
            y >= window->y && y <= window->y + window->height) {
            return window;
            }
    }
    return NULL;
}

static void keyboard_modifiers_notify(struct wl_listener *listener, void *data) {
    (void)data;
    struct keyboard_listener *klistener = wl_container_of(listener, klistener, modifiers);
    struct onatu_compositor *compositor = klistener->compositor;
    wlr_seat_set_keyboard(compositor->seat, klistener->keyboard);
    wlr_seat_keyboard_notify_modifiers(compositor->seat, &klistener->keyboard->modifiers);
}

static void pointer_motion_notify(struct wl_listener *listener, void *data) {
    struct pointer_listener *plistener = wl_container_of(listener, plistener, motion);
    struct onatu_compositor *compositor = plistener->compositor;
    struct wlr_pointer_motion_event *event = data;

    compositor->cursor_x += event->delta_x;
    compositor->cursor_y += event->delta_y;

    struct onatu_output *output;
    wl_list_for_each(output, &compositor->outputs, link) {
        if (compositor->cursor_x < 0) compositor->cursor_x = 0;
        if (compositor->cursor_y < 0) compositor->cursor_y = 0;
        if (compositor->cursor_x > output->wlr_output->width)
            compositor->cursor_x = output->wlr_output->width;
        if (compositor->cursor_y > output->wlr_output->height)
            compositor->cursor_y = output->wlr_output->height;
    }

    wlr_seat_pointer_notify_motion(compositor->seat, event->time_msec,
                                  compositor->cursor_x, compositor->cursor_y);
}

static void pointer_button_notify(struct wl_listener *listener, void *data) {
    struct pointer_listener *plistener = wl_container_of(listener, plistener, button);
    struct onatu_compositor *compositor = plistener->compositor;
    struct wlr_pointer_button_event *event = data;

    wlr_seat_pointer_notify_button(compositor->seat, event->time_msec,
                                  event->button, event->state);

    if (event->button == BTN_LEFT && event->state == WLR_BUTTON_PRESSED) {
        struct onatu_window *window = window_at(compositor, compositor->cursor_x, compositor->cursor_y);
        if (window) {
            focus_window(compositor, window);
            compositor->grabbed_window = window;
            compositor->grab_x = compositor->cursor_x - window->x;
            compositor->grab_y = compositor->cursor_y - window->y;
        }
    } else if (event->button == BTN_LEFT && event->state == WLR_BUTTON_RELEASED) {
        compositor->grabbed_window = NULL;
    }
}

static void pointer_axis_notify(struct wl_listener *listener, void *data) {
    struct pointer_listener *plistener = wl_container_of(listener, plistener, axis);
    struct onatu_compositor *compositor = plistener->compositor;
    struct wlr_pointer_axis_event *event = data;

    wlr_seat_pointer_notify_axis(compositor->seat, event->time_msec, event->orientation,
                                event->delta, event->delta_discrete, event->source);
}

static void keyboard_key_notify(struct wl_listener *listener, void *data) {
    struct keyboard_listener *klistener = wl_container_of(listener, klistener, key);
    struct onatu_compositor *compositor = klistener->compositor;
    struct wlr_keyboard_key_event *event = data;

    xkb_keysym_t sym = xkb_state_key_get_one_sym(klistener->keyboard->xkb_state, event->keycode + 8);

    if (event->state == WL_KEYBOARD_KEY_STATE_PRESSED) {
        switch (sym) {
            case XKB_KEY_F4:
                wl_display_terminate(compositor->display);
                break;
            case XKB_KEY_t:
                compositor->layout_type = LAYOUT_TILED;
                tile_windows(compositor);
                break;
            case XKB_KEY_Super_L:
                compositor->current_workspace = (compositor->current_workspace + 1) % WORKSPACE_COUNT;
                update_workspace(compositor);
                break;
        }
    }
}

void keyboard_add(struct onatu_compositor *compositor, struct wlr_input_device *device) {
    struct wlr_keyboard *keyboard = wlr_keyboard_from_input_device(device);

    struct xkb_context *context = xkb_context_new(XKB_CONTEXT_NO_FLAGS);
    struct xkb_keymap *keymap = xkb_keymap_new_from_names(context, NULL, XKB_KEYMAP_COMPILE_NO_FLAGS);
    wlr_keyboard_set_keymap(keyboard, keymap);
    xkb_keymap_unref(keymap);
    xkb_context_unref(context);

    struct keyboard_listener *klistener = calloc(1, sizeof(struct keyboard_listener));
    klistener->compositor = compositor;
    klistener->keyboard = keyboard;

    klistener->key.notify = keyboard_key_notify;
    wl_signal_add(&keyboard->events.key, &klistener->key);

    klistener->modifiers.notify = keyboard_modifiers_notify;
    wl_signal_add(&keyboard->events.modifiers, &klistener->modifiers);

    wlr_seat_set_keyboard(compositor->seat, keyboard);
    wl_list_insert(&compositor->keyboards, &klistener->link);
}

void pointer_add(struct onatu_compositor *compositor, struct wlr_input_device *device) {
    struct wlr_pointer *pointer = wlr_pointer_from_input_device(device);

    struct pointer_listener *plistener = calloc(1, sizeof(struct pointer_listener));
    plistener->compositor = compositor;

    plistener->motion.notify = pointer_motion_notify;
    wl_signal_add(&pointer->events.motion, &plistener->motion);
    plistener->button.notify = pointer_button_notify;
    wl_signal_add(&pointer->events.button, &plistener->button);
    plistener->axis.notify = pointer_axis_notify;
    wl_signal_add(&pointer->events.axis, &plistener->axis);

    wl_list_insert(&compositor->pointers, &plistener->link);
    wlr_seat_set_capabilities(compositor->seat, WL_SEAT_CAPABILITY_POINTER);
}
