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

#include "animation.h"

#include <math.h> 

/**
 * @brief Gets the current time in milliseconds
 * @return Current time in milliseconds since an unspecified starting point
 * 
 * This function performs the following operations:
 * - Retrieves the current time using timespec_get()
 * - Converts the time to milliseconds by combining seconds and nanoseconds
 * 
 * The function is typically used for animation timing calculations.
 */
uint32_t animation_get_time() {
    struct timespec ts;
    timespec_get(&ts, 0);
    return (ts.tv_sec * 1000) + (ts.tv_nsec / 1000000);
}

/**
 * @brief Initializes a window animation
 * @param anim Pointer to the WindowAnimation structure to initialize
 * @param duration_ms Duration of the animation in milliseconds
 * @param ease_type Type of easing function to use for the animation
 * 
 * This function performs the following operations:
 * - Sets the animation start time to the current time
 * - Ensures the duration is at least 1000ms if invalid
 * - Validates and sets the easing function type
 * - Stores the duration and easing type in the animation structure
 * 
 * The function should be called before starting any window animation.
 */
void animation_init(WindowAnimation* anim, float duration_ms, EaseType ease_type) {
    anim->start_time = (int32_t)(animation_get_time());
    if (duration_ms <= 0) {
        duration_ms = 1000.0f;
    }
    if (ease_type < EASE_LINEAR || ease_type > EASE_IN_OUT_QUAD) {
        ease_type = EASE_LINEAR;
    }
    anim->duration = duration_ms;
    anim->ease_type = ease_type;
}

/**
 * @brief Updates the state of a window animation
 * @param anim Pointer to the WindowAnimation structure to update
 * @return 1 if animation is complete, 0 otherwise
 * 
 * This function performs the following operations:
 * - Calculates elapsed time since animation start
 * - Computes animation progress based on elapsed time and duration
 * - Applies easing function to the progress value
 * - If an update callback is registered:
 *   * Sets up OpenGL shader program and uniforms
 *   * Calls the callback with interpolated position and size values
 * 
 * The function should be called repeatedly until it returns 1 to complete the animation.
 */
int animation_update(WindowAnimation* anim) {
    float current = animation_get_time();
    float elapsed = current - (float)anim->start_time;
    float progress = elapsed / anim->duration;
    
    if (progress >= 1.0f) {
        return 1;
    }
    
    progress = animation_calculate_ease(anim->ease_type, progress);
    
    if (anim->update_callback) {
        struct {
            float m[4][4];
        } current_matrix;
        glUseProgram(anim->shader_program);
        glUniformMatrix4fv(anim->matrix_uniform, 1, GL_FALSE, (GLfloat*)&anim->transform_matrix);
        glUniform1f(anim->progress_uniform, progress);
        
        return anim->update_callback(anim->user_data, 
            anim->start_x + (anim->target_x - anim->start_x) * progress,
            anim->start_y + (anim->target_y - anim->start_y) * progress,
            anim->start_width + (anim->target_width - anim->start_width) * progress,
            anim->start_height + (anim->target_height - anim->start_height) * progress,
            &current_matrix);
    }
    return 0;
}

/**
 * @brief Calculates the eased progress value for an animation
 * @param type Type of easing function to apply
 * @param progress Current linear progress value (0.0 to 1.0)
 * @return Eased progress value based on the specified easing function
 * 
 * This function performs the following operations:
 * - Applies linear easing if EASE_LINEAR is specified
 * - Applies quadratic easing for EASE_OUT_QUAD
 * - Applies cubic easing for EASE_IN_OUT_CUBIC
 * - Returns the original progress value for unknown easing types
 * 
 * The function is used internally by animation_update() to apply
 * non-linear timing to animations.
 */
float animation_calculate_ease(EaseType type, float progress) {
    switch(type) {
        case EASE_LINEAR:
            return progress;
        case EASE_OUT_QUAD:
            return 1.0f - (1.0f - progress) * (1.0f - progress);
        case EASE_IN_OUT_CUBIC:
            return progress < 0.5f ? 4 * progress * progress * progress : 1 - pow(-2 * progress + 2, 3) / 2;
        default:
            return progress;
    }
}
