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

#ifndef LIBS_ONATW_EVENTS_H
#define LIBS_ONATW_EVENTS_H

#include <stdint.h>
#include <wayland-client.h>

typedef struct OnatwEvent OnatwEvent;
typedef void (*OnatwEventCallback)(const struct OnatwEvent* event, void* userData);

typedef enum {
    OnatwEventTypePointerMotion,
    OnatwEventTypePointerButton,
    OnatwEventTypeKeyPress
} OnatwEventType;

struct OnatwEvent {
    OnatwEventType Type;
    union {
        struct {
            float X, Y;
            uint32_t Button;
            uint32_t State;
        } Pointer;
        struct {
            uint32_t Keycode;
            uint32_t State;
        } Keyboard;
    };
};

void OnatwEventsInitialize(struct wl_seat* seat);
void OnatwSetEventCallback(OnatwEventCallback callback, void* userData);

#endif //LIBS_ONATW_EVENTS_H