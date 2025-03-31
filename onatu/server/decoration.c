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

#include "decoration.h"
#include <wlr/types/wlr_xdg_decoration_v1.h>

static void handle_new_decoration(struct wl_listener *listener, void *data) {
    struct OnatuCompositor *server = wl_container_of(listener, server, deco_listener);
    struct wlr_xdg_toplevel_decoration_v1 *deco = data;
    
    wlr_xdg_toplevel_decoration_v1_set_mode(deco,
        WLR_XDG_TOPLEVEL_DECORATION_V1_MODE_SERVER_SIDE);
    
    struct wlr_xdg_toplevel *toplevel = deco->toplevel;
    struct Onatu_toplevel *client = toplevel->base->data;
    
    client->decoration = wlr_scene_rect_create(client->scene_tree,
        0, 0, (float[4]){ 0.2f, 0.3f, 0.4f, 1.0f });
    wlr_scene_node_set_position(&client->decoration->node, 0, -30);
}

void setup_decorations(struct OnatuCompositor *server) {
    server->deco_mgr = wlr_xdg_decoration_manager_v1_create(server->wl_display);
    server->deco_listener.notify = handle_new_decoration;
    wl_signal_add(&server->deco_mgr->events.new_toplevel_decoration, &server->deco_listener);
}
