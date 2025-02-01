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
#include <wlr/types/wlr_keyboard.h>
#include <wlr/types/wlr_pointer.h>
#include <wlr/types/wlr_seat.h>
#include <xkbcommon/xkbcommon.h>
#include <stdlib.h>

static void keyboard_key_notify(struct wl_listener *listener, void *data);
static void pointer_motion_notify(struct wl_listener *listener, void *data);

void keyboard_add(struct onatu_compositor *compositor, struct wlr_input_device *device) {
    struct wlr_keyboard *keyboard = wlr_keyboard_from_input_device(device);

    // 设置键盘布局
    struct xkb_context *context = xkb_context_new(XKB_CONTEXT_NO_FLAGS);
    struct xkb_keymap *keymap = xkb_keymap_new_from_names(context, NULL, XKB_KEYMAP_COMPILE_NO_FLAGS);
    wlr_keyboard_set_keymap(keyboard, keymap);
    xkb_keymap_unref(keymap);
    xkb_context_unref(context);

    // 监听键盘事件
    struct wl_listener *listener = calloc(1, sizeof(struct wl_listener));
    listener->notify = keyboard_key_notify;
    wl_signal_add(&keyboard->events.key, listener);

    wlr_seat_set_keyboard(compositor->seat, keyboard);
    wl_list_insert(&compositor->keyboards, &listener->link);
    printf("New keyboard detected: %s\n", device->name);
}

void pointer_add(struct onatu_compositor *compositor, struct wlr_input_device *device) {
    struct wlr_pointer *pointer = wlr_pointer_from_input_device(device);

    // 监听鼠标事件
    struct wl_listener *listener = calloc(1, sizeof(struct wl_listener));
    listener->notify = pointer_motion_notify;
    wl_signal_add(&pointer->events.motion, listener);

    wl_list_insert(&compositor->pointers, &listener->link);
    printf("New pointer detected: %s\n", device->name);
}

static void keyboard_key_notify(struct wl_listener *listener, void *data) {
    (void)listener; // 显式忽略未使用参数
    struct wlr_keyboard_key_event *event = data;
    printf("Key event: keycode=%d, state=%d\n", event->keycode, event->state);
}

static void pointer_motion_notify(struct wl_listener *listener, void *data) {
    (void)listener; // 显式忽略未使用参数
    struct wlr_pointer_motion_event *event = data;
    printf("Pointer motion: dx=%f, dy=%f\n", event->delta_x, event->delta_y);
}