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
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_output);

    if (event->state == WL_KEYBOARD_KEY_STATE_PRESSED) {
        switch (event->keycode) {
            case KEY_F4:
                wl_display_terminate(compositor->display);
                break;
            case KEY_T:
                compositor->layout_type = LAYOUT_TILED;
                tile_windows(compositor);
                break;
            case KEY_S:
                compositor->layout_type = LAYOUT_STACKED;
                stack_windows(compositor);
                break;
            case KEY_F:
                if (compositor->focused_window) {
                    float_window(compositor->focused_window);
                }
                break;
           
        }
    }
}

static void pointer_motion_notify(struct wl_listener *listener, void *data) {
    // 暂时未实现的功能
}
