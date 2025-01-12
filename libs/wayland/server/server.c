/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of EpochOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

#include "../../include/wayland/server.h"

void Ssowl(struct Tswl *server) {
    server->display = wl_display_create();
    if (!server->display) {
        Sprint("Failed to create Wayland display.\n");
        exit(EXIT_FAILURE);
    }
    Sprint("Wayland server started. Listening for connections...\n");
}

void Sstwl(struct Tswl *server) {
    if (server->display) {
        wl_display_destroy(server->display);
    }
    Sprint("Wayland server stopped.\n");
}

void Sevwl(struct Tswl *server) {
    if (server->display) {
        wl_display_flush_clients(server->display);
    }
}