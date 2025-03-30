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

#include "../include/onatw/widgets.h"

#include <stdlib.h>
#include <string.h>

static void DrawButton(OnatwWidget* widget, OnatwRenderer* renderer) {
    OnatwButton* button = (OnatwButton*)widget;
    const float color[4] = {0.2f, 0.4f, 0.8f, 1.0f};
    
    GLfloat vertices[] = {
        button->Base.X, button->Base.Y,
        button->Base.X + button->Base.Width, button->Base.Y,
        button->Base.X + button->Base.Width, button->Base.Y + button->Base.Height,
        button->Base.X, button->Base.Y + button->Base.Height
    };
    
    glEnableVertexAttribArray(0);
    glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, 0, vertices);
    glUniform4fv(1, 1, color);
    glDrawArrays(GL_TRIANGLE_FAN, 0, 4);
}

OnatwButton* OnatwButtonCreate(float x, float y, float width, float height, const char* label) {
    OnatwButton* button = calloc(1, sizeof(OnatwButton));
    button->Base.X = x;
    button->Base.Y = y;
    button->Base.Width = width;
    button->Base.Height = height;
    button->Base.Draw = DrawButton;
    return button;
}

void OnatwButtonDestroy(OnatwButton* button) {
    free((void*)button->Label);
    free(button);
}
