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

#include "sapi.h"
#include "../compositor.h"
#include "../input.h"

static struct onatu_compositor *s_compositor = NULL;

/**
 * @brief Creates a new window with specified dimensions
 * @param width Width of the window in pixels
 * @param height Height of the window in pixels
 * 
 * This function performs the following operations:
 * - Allocates memory for a new window structure
 * - Sets the window's width and height
 * - Adds the window to the compositor's window list
 * 
 * The function is typically called when an application requests to create a new window.
 */
static void sapi_create_window(int width, int height) {
    struct onatu_window *window = calloc(1, sizeof(*window));
    window->width = width;
    window->height = height;
    wl_list_insert(&s_compositor->windows, &window->link);
}

/**
 * @brief Creates a new window with specified dimensions
 * @param width Width of the window in pixels
 * @param height Height of the window in pixels
 * 
 * This function performs the following operations:
 * - Allocates memory for a new window structure
 * - Sets the window's width and height
 * - Adds the window to the compositor's window list
 * 
 * The function is typically called when an application requests to create a new window.
 */
static void draw_rounded_rect(int x, int y, int w, int h, int radius) {
    struct onatu_surface *surf = compositor_get_current_surface();
    if(surf) {
        surf->ops->draw_rounded_rect(surf, x, y, w, h, radius);
    }
}

/**
 * @brief Draws text at specified coordinates
 * @param x X coordinate of the text's starting position
 * @param y Y coordinate of the text's starting position
 * @param text The string to be drawn
 * 
 * This function performs the following operations:
 * - Retrieves the current surface from the compositor
 * - If a valid surface exists, calls its draw_text operation
 * 
 * The function is typically used by applications to render text content on the screen.
 */
static void draw_text(int x, int y, const char* text) {
    struct onatu_surface *surf = compositor_get_current_surface();
    if(surf) {
        surf->ops->draw_text(surf, x, y, text);
    }
}

/**
 * @brief Registers a key event handler
 * @param handler Function pointer to the key event handler
 * 
 * This function performs the following operations:
 * - Stores the provided handler function in the compositor's key_handler field
 * 
 * The function is typically called by applications to handle keyboard input events.
 */
static void sapi_register_key_handler(void (*handler)(int, int)) {
    s_compositor->key_handler = handler;
}

/**
 * @brief Registers a key event handler
 * @param handler Function pointer to the key event handler
 * 
 * This function performs the following operations:
 * - Stores the provided handler function in the compositor's key_handler field
 * 
 * The function is typically called by applications to handle keyboard input events.
 */
static void sapi_init(SAPI *api) {
    memset(api, 0, sizeof(SAPI));
    
    api->create_window = sapi_create_window;
    api->move_window = compositor_move_window;
    api->set_window_title = compositor_set_title;
    api->register_key_handler = sapi_register_key_handler;
    api->begin_frame = compositor_begin_frame;
    api->end_frame = compositor_end_frame;
    api->draw_rounded_rect = draw_rounded_rect;
    api->draw_text = draw_text;
    
    s_compositor = compositor_get_instance();
}
