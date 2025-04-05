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

#ifndef ONATU_SERVER_INPUT_H
#define ONATU_SERVER_INPUT_H

#include "seat.h"
#include "popup.h"
#include "output.h"
#include "cursor.h"
#include "toplevel.h"
#include "compositor.h"

void server_new_input(struct wl_listener *listener, void *data);
void server_new_keyboard(struct OnatuCompositor *server, struct wlr_input_device *device);
void server_new_pointer(struct OnatuCompositor *server, struct wlr_input_device *device);
void keyboard_handle_modifiers(struct wl_listener *listener, void *data);
void keyboard_handle_key(struct wl_listener *listener, void *data);
void keyboard_handle_destroy(struct wl_listener *listener, void *data);
bool handle_keybinding(struct OnatuCompositor *server, xkb_keysym_t sym);

#endif //ONATU_SERVER_INPUT_H