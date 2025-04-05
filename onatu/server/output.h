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

#ifndef ONATU_SERVER_OUTPUT_H
#define ONATU_SERVER_OUTPUT_H

#include <time.h>
#include <wlr/types/wlr_xdg_output_v1.h>

#include "seat.h"
#include "popup.h"
#include "input.h"
#include "cursor.h"
#include "toplevel.h"
#include "compositor.h"

void server_new_output(struct wl_listener *listener, void *data);
void output_destroy(struct wl_listener *listener, void *data);
void output_frame(struct wl_listener *listener, void *data);
void output_request_state(struct wl_listener *listener, void *data);

#endif //ONATU_SERVER_OUTPUT_H