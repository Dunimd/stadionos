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

#ifndef ONATU_SERVER_CURSOR_H
#define ONATU_SERVER_CURSOR_H

#include <time.h>
#include <stdint.h>

#include "seat.h"
#include "popup.h"
#include "input.h"
#include "output.h"
#include "toplevel.h"

void reset_cursor_mode(struct OnatuCompositor *server);
void begin_interactive(struct Onatu_toplevel *toplevel, enum Onatu_cursor_mode mode, uint32_t edges);
void process_cursor_motion(struct OnatuCompositor *server, uint32_t time);
void server_cursor_motion(struct wl_listener *listener, void *data);
void server_cursor_motion_absolute(struct wl_listener *listener, void *data);
void server_cursor_button(struct wl_listener *listener, void *data);
void server_cursor_axis(struct wl_listener *listener, void *data);
void server_cursor_frame(struct wl_listener *listener, void *data);

#endif //ONATU_SERVER_CURSOR_H