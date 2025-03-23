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

#include "compositor.h"

static struct onatu_compositor *global_compositor = NULL;

/**
 * @brief Handles system signals for graceful shutdown
 * @param signal The signal number received
 * 
 * This function performs the following operations:
 * - Checks if the global compositor instance exists
 * - Prints a message indicating the received signal
 * - Terminates the Wayland display to initiate shutdown
 * 
 * The function is registered to handle SIGINT and SIGTERM signals,
 * allowing the compositor to clean up resources before exiting.
 */
static void handle_signal(int signal) {
    if (global_compositor) {
        printf("Received signal %d, shutting down...\n", signal);
        wl_display_terminate(global_compositor->display);
    }
}

/**
 * @brief Main entry point for the compositor
 * @param argc Number of command-line arguments
 * @param argv Array of command-line arguments
 * @return Exit status of the compositor
 * 
 * This function performs the following operations:
 * - Initializes the compositor structure
 * - Sets up global compositor reference
 * - Registers signal handlers for graceful shutdown
 * - Initializes the compositor
 * - Runs the compositor main loop
 * 
 * The function ignores command-line arguments as they are not currently used.
 */
int main(int argc, char **argv) {
    (void)argc;
    (void)argv;

    struct onatu_compositor compositor = {0};
    global_compositor = &compositor;

    signal(SIGINT, handle_signal);
    signal(SIGTERM, handle_signal);

    compositor_init(&compositor);
    return compositor_run(&compositor);
}
