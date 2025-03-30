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

#ifndef LIBS_ONATW_CONTEXT_H
#define LIBS_ONATW_CONTEXT_H

#include "renderer.h"

typedef struct OnatwWidget OnatwWidget;
typedef struct OnatwEvent OnatwEvent;

struct OnatwWidget {
    float X;
    float Y;
    float Width;
    float Height;
    void (*Draw)(OnatwWidget* widget, OnatwRenderer* renderer);
    void (*HandleEvent)(OnatwWidget* widget, const OnatwEvent* event);
};

typedef struct {
    OnatwWidget Base;
    const char* Label;
    void (*OnClick)(void* userData);
    void* UserData;
} OnatwButton;

OnatwButton* OnatwButtonCreate(float x, float y, float width, float height, const char* label);
void OnatwButtonDestroy(OnatwButton* button);

#endif //LIBS_ONATW_CONTEXT_H