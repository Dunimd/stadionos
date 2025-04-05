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

#ifndef ONATU_SERVER_POPUP_H
#define ONATU_SERVER_POPUP_H

#include "seat.h"
#include "input.h"
#include "output.h"
#include "cursor.h"
#include "toplevel.h"
#include "compositor.h"

void xdg_popup_commit(struct wl_listener *listener, void *data);
void oxdg_popup_destroy(struct wl_listener *listener, void *data);
void handle_popup_reposition(struct wl_listener *listener, void *data);

#endif //ONATU_SERVER_POPUP_H