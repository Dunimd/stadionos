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

static void keyboard_key_notify(struct wl_listener *listener, void *data) {
    TCompositor *comp = wl_container_of(listener, comp, keyboard_key);
    struct wlr_keyboard_key_event *event = data;
    struct wlr_keyboard *keyboard = comp->keyboard;

    uint32_t modifiers = wlr_keyboard_get_modifiers(keyboard);

    if (event->keycode == KEY_ESC || (modifiers & WLR_MODIFIER_CTRL && event->keycode == KEY_Q)) {
        wlr_log(WLR_INFO, "Exit requested (rendering white background)...");

        struct wlr_output_layout_output *layout_output;
        wl_list_for_each(layout_output, &comp->output_layout->outputs, link) {
            struct wlr_output *wlr_output = layout_output->output;

            if (!wlr_output->enabled) continue;

            if (!wlr_output_attach_render(wlr_output, NULL)) {
                wlr_log(WLR_ERROR, "Failed to attach render buffer");
                continue;
            }

            wlr_renderer_begin(comp->renderer, wlr_output->width, wlr_output->height);
            wlr_renderer_clear(comp->renderer, (float[]){1.0f, 1.0f, 1.0f, 1.0f});
            wlr_renderer_end(comp->renderer);

            if (!wlr_output_commit(wlr_output)) {
                wlr_log(WLR_ERROR, "Failed to commit output");
            }
        }

        usleep(100000);

        wl_display_terminate(comp->display);
    }
}
static void keyboard_modifiers_notify(struct wl_listener *listener, void *data) {
    TCompositor *comp = wl_container_of(listener, comp, keyboard_modifiers);
    wlr_seat_set_keyboard(comp->seat, comp->keyboard);
    (void)data;
}

void handle_new_input(struct wl_listener *listener, void *data) {
    TCompositor *comp = wl_container_of(listener, comp, new_input);
    struct wlr_input_device *device = data;

    switch (device->type) {
        case WLR_INPUT_DEVICE_KEYBOARD: {
            struct wlr_keyboard *keyboard = wlr_keyboard_from_input_device(device);
            comp->keyboard = keyboard;
            comp->keyboard_device = device;

            struct xkb_context *context = xkb_context_new(XKB_CONTEXT_NO_FLAGS);
            struct xkb_keymap *keymap = xkb_keymap_new_from_names(context, NULL, XKB_KEYMAP_COMPILE_NO_FLAGS);
            wlr_keyboard_set_keymap(keyboard, keymap);
            xkb_keymap_unref(keymap);
            xkb_context_unref(context);

            wl_signal_add(&keyboard->events.key, &comp->keyboard_key);
            comp->keyboard_key.notify = keyboard_key_notify;

            wl_signal_add(&keyboard->events.modifiers, &comp->keyboard_modifiers);
            comp->keyboard_modifiers.notify = keyboard_modifiers_notify;

            if (!comp->seat) {
                comp->seat = wlr_seat_create(comp->display, "seat0");
            }
            wlr_seat_set_keyboard(comp->seat, keyboard);
            break;
        }
        default:
            break;
    }
}
