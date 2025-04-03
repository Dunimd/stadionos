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
#include "toplevel.h"

void focus_toplevel(struct Onatu_toplevel *toplevel) {
	if (toplevel == NULL) {
		return;
	}
	struct OnatuCompositor *server = toplevel->server;
	struct wlr_seat *seat = server->seat;
	struct wlr_surface *prev_surface = seat->keyboard_state.focused_surface;
	struct wlr_surface *surface = toplevel->xdg_toplevel->base->surface;

	if (prev_surface == surface) {
		return;
	}
	if (prev_surface) {
		struct wlr_xdg_toplevel *prev_toplevel = wlr_xdg_toplevel_try_from_wlr_surface(prev_surface);
		if (prev_toplevel != NULL) {
			wlr_xdg_toplevel_set_activated(prev_toplevel, false);
		}
	}
	struct wlr_keyboard *keyboard = wlr_seat_get_keyboard(seat);
    if (keyboard == NULL) {
        return;
    }
	
	wlr_scene_node_raise_to_top(&toplevel->scene_tree->node);
	wl_list_remove(&toplevel->link);
	wl_list_insert(&server->toplevels, &toplevel->link);
	
	wlr_xdg_toplevel_set_activated(toplevel->xdg_toplevel, true);
	
	if (keyboard != NULL) {
		wlr_seat_keyboard_notify_enter(seat, surface, keyboard->keycodes, keyboard->num_keycodes, &keyboard->modifiers);
	}
}

void process_cursor_move(struct OnatuCompositor *server) {
	struct Onatu_toplevel *toplevel = server->grabbed_toplevel;
	wlr_scene_node_set_position(&toplevel->scene_tree->node,
		server->cursor->x - server->grab_x,
		server->cursor->y - server->grab_y);
}

void xdg_toplevel_map(struct wl_listener *listener, void *data) {
    struct Onatu_toplevel *toplevel = wl_container_of(listener, toplevel, map);
    
    wlr_scene_node_raise_to_top(&toplevel->scene_tree->node);
    wl_list_insert(&toplevel->server->toplevels, &toplevel->link);
    
    focus_toplevel(toplevel);
}

void xdg_toplevel_unmap(struct wl_listener *listener, void *data) {
	struct Onatu_toplevel *toplevel = wl_container_of(listener, toplevel, unmap);

	if (toplevel == toplevel->server->grabbed_toplevel) {
		reset_cursor_mode(toplevel->server);
	}

	wl_list_remove(&toplevel->link);
}

void oxdg_toplevel_destroy(struct wl_listener *listener, void *data) {
	struct Onatu_toplevel *toplevel = wl_container_of(listener, toplevel, destroy);
    struct OnatuCompositor *server = toplevel->server;

    if (server->grabbed_toplevel == toplevel) {
        server->grabbed_toplevel = NULL;
        reset_cursor_mode(server);
    }

    if (toplevel->decoration != NULL) {
        wlr_scene_node_destroy(&toplevel->decoration->node);
        toplevel->decoration = NULL;
    }

	wl_list_remove(&toplevel->map.link);
	wl_list_remove(&toplevel->unmap.link);
	wl_list_remove(&toplevel->commit.link);
	wl_list_remove(&toplevel->destroy.link);
	wl_list_remove(&toplevel->request_move.link);
	wl_list_remove(&toplevel->request_resize.link);
	wl_list_remove(&toplevel->request_maximize.link);
	wl_list_remove(&toplevel->request_fullscreen.link);

	free(toplevel);
}

void process_cursor_resize(struct OnatuCompositor *server) {
    struct Onatu_toplevel *toplevel = server->grabbed_toplevel;
    double border_x = server->cursor->x - server->grab_x;
    double border_y = server->cursor->y - server->grab_y;
    int new_left = server->grab_geobox.x;
    int new_right = server->grab_geobox.x + server->grab_geobox.width;
    int new_top = server->grab_geobox.y;
    int new_bottom = server->grab_geobox.y + server->grab_geobox.height;

    if (server->resize_edges & WLR_EDGE_TOP) {
        new_top = border_y;
        if (new_top >= new_bottom) {
            new_top = new_bottom - 1;
        }
    } else if (server->resize_edges & WLR_EDGE_BOTTOM) {
        new_bottom = border_y;
        if (new_bottom <= new_top) {
            new_bottom = new_top + 1;
        }
    }
    if (server->resize_edges & WLR_EDGE_LEFT) {
        new_left = border_x;
        if (new_left >= new_right) {
            new_left = new_right - 1;
        }
    } else if (server->resize_edges & WLR_EDGE_RIGHT) {
        new_right = border_x;
        if (new_right <= new_left) {
            new_right = new_left + 1;
        }
    }
    
    wlr_scene_node_set_position(&toplevel->scene_tree->node,
        new_left, new_top);

    int new_width = new_right - new_left;
    int new_height = new_bottom - new_top;

    new_width = new_width < 100 ? 100 : new_width;
    new_height = new_height < 50 ? 50 : new_height;

    wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, new_width, new_height);
}

void xdg_toplevel_request_resize(struct wl_listener *listener, void *data) {
    struct wlr_xdg_toplevel_resize_event *event = data;
    struct Onatu_toplevel *toplevel = wl_container_of(listener, toplevel, request_resize);
    begin_interactive(toplevel, ONATU_CURSOR_RESIZE, event->edges);
}

void xdg_toplevel_request_maximize(struct wl_listener *listener, void *data) {
    struct Onatu_toplevel *toplevel = wl_container_of(listener, toplevel, request_maximize);
    struct wlr_xdg_toplevel *xdg_toplevel = toplevel->xdg_toplevel;
    
    wlr_xdg_toplevel_set_maximized(xdg_toplevel, xdg_toplevel->requested.maximized);
    
    if (xdg_toplevel->requested.maximized) {
        struct wlr_output *output = wlr_output_layout_output_at(
            toplevel->server->output_layout, 
            toplevel->scene_tree->node.x,
            toplevel->scene_tree->node.y
        );
        if (output) {
            wlr_xdg_toplevel_set_size(xdg_toplevel, output->width, output->height);
        }
    }

    struct wlr_output *output = wlr_output_layout_output_at(
        toplevel->server->output_layout,
        toplevel->server->cursor->x,
        toplevel->server->cursor->y
    );

    if (!output && !wl_list_empty(&toplevel->server->outputs)) {
        struct Onatu_output *onatu_output = wl_container_of(
            toplevel->server->outputs.prev, onatu_output, link);
        output = onatu_output->wlr_output;
    }

    if (output) {
        wlr_xdg_toplevel_set_size(xdg_toplevel, output->width, output->height);
    }
}

void xdg_toplevel_request_fullscreen(struct wl_listener *listener, void *data) {
	struct Onatu_toplevel *toplevel = wl_container_of(listener, toplevel, request_fullscreen);
	
	if (toplevel->xdg_toplevel->base->initialized) {
		wlr_xdg_surface_schedule_configure(toplevel->xdg_toplevel->base);
	}
}

void xdg_toplevel_commit(struct wl_listener *listener, void *data) {
	struct Onatu_toplevel *toplevel = wl_container_of(listener, toplevel, commit);
}

void xdg_toplevel_request_move(struct wl_listener *listener, void *data) {
    struct Onatu_toplevel *toplevel = wl_container_of(listener, toplevel, request_move);
    begin_interactive(toplevel, ONATU_CURSOR_MOVE, 0);
}
