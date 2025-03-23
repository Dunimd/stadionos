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

#ifndef STADIONOS_ANIMATION_H
#define STADIONOS_ANIMATION_H

#include <stdint.h>
#include <time.h>

#include <GLES2/gl2.h>
#include <GLES2/gl2ext.h>

typedef enum {
    EASE_LINEAR,
    EASE_OUT_QUAD,
    EASE_IN_OUT_CUBIC
} EaseType;

typedef struct {
    int32_t start_time;
    float duration;
    EaseType ease_type;
    GLuint shader_program;
    GLint matrix_uniform;
    GLint progress_uniform;
    float transform_matrix[4][4];
    int (*update_callback)(void*, float, float, float, float, void*);
    void* user_data;
    int start_x, start_y;
    int target_x, target_y;
    int start_width, start_height;
    int target_width, target_height;
} WindowAnimation;

uint32_t animation_get_time();
void     animation_init(WindowAnimation* anim, float duration_ms, EaseType ease_type);
int      animation_update(WindowAnimation* anim);
float    animation_calculate_ease(EaseType type, float progress);

#endif // STADIONOS_ANIMATION_H