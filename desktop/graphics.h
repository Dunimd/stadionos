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

#ifndef EPOCHOS_GRAPHICS_H
#define EPOCHOS_GRAPHICS_H

#include "compositor.h"

void draw_rect(struct wlr_renderer *renderer, int x, int y, int width, int height, float color[4]);
void draw_text(struct wlr_renderer *renderer, const char *text, int x, int y, float scale);

void set_window_position(struct onatu_window *window, int x, int y);
void resize_window(struct onatu_window *window, int width, int height);

void register_custom_render_callback(void (*callback)(struct wlr_output *output));

#endif // EPOCHOS_GRAPHICS_H