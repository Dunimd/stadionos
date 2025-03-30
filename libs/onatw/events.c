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

#include "../include/onatw/events.h"

#include <stdio.h>

static OnatwEventCallback GlobalEventCallback = NULL;
static void* UserData = NULL;

static void OnatwPointerMotionHandler(void *data, struct wl_pointer *wl_pointer, uint32_t time, wl_fixed_t surface_x, wl_fixed_t surface_y) {
    OnatwEvent event = {
        .Type = OnatwEventTypePointerMotion,
        .Pointer = {
            .X = wl_fixed_to_double(surface_x),
            .Y = wl_fixed_to_double(surface_y),
            .Button = 0,
            .State = 0
        }
    };
    if (GlobalEventCallback) {
        GlobalEventCallback(&event, UserData);
    }
}

static struct wl_pointer_listener pointerListener = {
    .motion = OnatwPointerMotionHandler,
};

void OnatwEventsInitialize(struct wl_seat* seat) {
    struct wl_pointer* pointer = wl_seat_get_pointer(seat);
    wl_pointer_add_listener(pointer, &pointerListener, NULL);
}

void OnatwSetEventCallback(OnatwEventCallback callback, void* userData) {
    GlobalEventCallback = callback;
    UserData = userData;
}