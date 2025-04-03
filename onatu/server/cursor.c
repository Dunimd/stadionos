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
#include "cursor.h"

void reset_cursor_mode(struct OnatuCompositor *server) {
	server->cursor_mode = ONATU_CURSOR_PASSTHROUGH;
	server->grabbed_toplevel = NULL;
}

void begin_interactive(struct Onatu_toplevel *toplevel, enum Onatu_cursor_mode mode, uint32_t edges) {
    struct OnatuCompositor *server = toplevel->server;

    server->grabbed_toplevel = toplevel;
    server->cursor_mode = mode;

    struct wlr_box geo_box;
    wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);

    if (mode == ONATU_CURSOR_MOVE) {
        server->grab_x = server->cursor->x - geo_box.x;
        server->grab_y = server->cursor->y - geo_box.y;
    } else {
        double border_x = geo_box.x + ((edges & WLR_EDGE_RIGHT) ? geo_box.width : 0);
        double border_y = geo_box.y + ((edges & WLR_EDGE_BOTTOM) ? geo_box.height : 0);
        
        server->grab_x = server->cursor->x - border_x;
        server->grab_y = server->cursor->y - border_y;

        server->grab_geobox = geo_box;
        server->resize_edges = edges;
    }
}

void process_cursor_motion(struct OnatuCompositor *server, uint32_t time) {
    if (server->cursor_mode == ONATU_CURSOR_MOVE) {
        process_cursor_move(server);
        return;
    }
    else if (server->cursor_mode == ONATU_CURSOR_RESIZE) {
        process_cursor_resize(server);
        return;
    }

    double sx, sy;
    struct wlr_surface *surface = NULL;
    struct Onatu_toplevel *toplevel = desktop_toplevel_at(
        server, 
        server->cursor->x, 
        server->cursor->y, 
        &surface, 
        &sx, 
        &sy
    );

    if (!toplevel) {
        wlr_cursor_set_xcursor(server->cursor, 
            server->cursor_mgr, 
            "default"
        );
    } else if (toplevel->xdg_toplevel != NULL && toplevel->xdg_toplevel->base != NULL) {
        wlr_xdg_surface_schedule_configure(
            toplevel->xdg_toplevel->base
        );
    }

    struct wlr_seat *seat = server->seat;
    if (surface) {
        wlr_seat_pointer_notify_enter(seat, surface, sx, sy);
        wlr_seat_pointer_notify_motion(seat, time, sx, sy);
    } else {
        wlr_seat_pointer_clear_focus(seat);
    }
}

void server_cursor_motion(struct wl_listener *listener, void *data) {
	struct OnatuCompositor *server = wl_container_of(listener, server, cursor_motion);
	struct wlr_pointer_motion_event *event = data;
	
	wlr_cursor_move(server->cursor, &event->pointer->base,
			event->delta_x, event->delta_y);
	process_cursor_motion(server, event->time_msec);
}

void server_cursor_motion_absolute(struct wl_listener *listener, void *data) {
	struct OnatuCompositor *server = wl_container_of(listener, server, cursor_motion_absolute);
	struct wlr_pointer_motion_absolute_event *event = data;
	wlr_cursor_warp_absolute(server->cursor, &event->pointer->base, event->x,
		event->y);
	process_cursor_motion(server, event->time_msec);
}

void server_cursor_button(struct wl_listener *listener, void *data) {
	struct OnatuCompositor *server = wl_container_of(listener, server, cursor_button);
	struct wlr_pointer_button_event *event = data;
	
	wlr_seat_pointer_notify_button(server->seat, event->time_msec, event->button, event->state);
	
	if (event->state == WL_POINTER_BUTTON_STATE_RELEASED) {
		reset_cursor_mode(server);
	} else {
		double sx, sy;
		struct wlr_surface *surface = NULL;
		struct Onatu_toplevel *toplevel = desktop_toplevel_at(server, server->cursor->x, server->cursor->y, &surface, &sx, &sy);
		focus_toplevel(toplevel);
	}
}

void server_cursor_axis(struct wl_listener *listener, void *data) {
	struct OnatuCompositor *server = wl_container_of(listener, server, cursor_axis);
	struct wlr_pointer_axis_event *event = data;
	
	wlr_seat_pointer_notify_axis(server->seat, event->time_msec, event->orientation, event->delta, event->delta_discrete, event->source, event->relative_direction);
}

void server_cursor_frame(struct wl_listener *listener, void *data) {
	struct OnatuCompositor *server = wl_container_of(listener, server, cursor_frame);
		
	wlr_seat_pointer_notify_frame(server->seat);
}
