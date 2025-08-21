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

#include "server.h"
#include <wlr/types/wlr_scene.h>
#include <wlr/types/wlr_output_layout.h>
#include <wlr/types/wlr_foreign_toplevel_management_v1.h>
#include <wlr/types/wlr_xdg_shell.h>

void generate_app_icon_color(const char *app_id, float *color) {
	if (!app_id || strlen(app_id) == 0) {
		color[0] = 0.6f;  // R
		color[1] = 0.6f;  // G
		color[2] = 0.6f;  // B
		color[3] = 1.0f;  // A
		return;
	}
	
	unsigned int hash = 0;
	for (int i = 0; app_id[i] != '\0'; i++) {
		hash = hash * 31 + app_id[i];
	}
	
	float hue = (hash % 360) / 360.0f;
	float saturation = 0.7f + 0.2f * ((hash >> 8) % 100) / 100.0f;
	float value = 0.8f + 0.2f * ((hash >> 16) % 100) / 100.0f;
	
	float c = value * saturation;
	float x = c * (1.0f - fabsf(fmodf(hue * 6.0f, 2.0f) - 1.0f));
	float m = value - c;
	
	float r, g, b;
	if (hue < 1.0f/6.0f) {
		r = c; g = x; b = 0;
	} else if (hue < 2.0f/6.0f) {
		r = x; g = c; b = 0;
	} else if (hue < 3.0f/6.0f) {
		r = 0; g = c; b = x;
	} else if (hue < 4.0f/6.0f) {
		r = 0; g = x; b = c;
	} else if (hue < 5.0f/6.0f) {
		r = x; g = 0; b = c;
	} else {
		r = c; g = 0; b = x;
	}
	
	color[0] = r + m;
	color[1] = g + m;
	color[2] = b + m;
	color[3] = 1.0f;
}

void xdg_toplevel_map(struct wl_listener *listener, void *data) {
	/* Called when the surface is mapped, or ready to display on-screen. */
	struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, map);

	toplevel->opacity = 0.0f;
	toplevel->animating = 1;
	toplevel->target_opacity = 1.0f;
	toplevel->animation_speed = 0.08f; // ~12 frames fade in
	toplevel->scale = 0.96f;
	toplevel->target_scale = 1.0f;
	toplevel->scale_speed = 0.05f; // ~8 frames scale up

	wl_list_remove(&toplevel->link);
	wl_list_insert(&toplevel->server->desktops[toplevel->server->current_desktop], &toplevel->link);

	focus_toplevel(toplevel, toplevel->xdg_toplevel->base->surface);

	struct wlr_output *main_output = NULL;
	struct onatu_output *output;
	wl_list_for_each(output, &toplevel->server->outputs, link) {
		main_output = output->wlr_output;
		break;
	}
	if (main_output) {
		struct wlr_box output_box;
		wlr_output_layout_get_box(toplevel->server->output_layout, main_output, &output_box);
		struct wlr_box geo_box;
		wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
		int win_w = geo_box.width > 0 ? geo_box.width : DEFAULT_WINDOW_WIDTH;
		int win_h = geo_box.height > 0 ? geo_box.height : DEFAULT_WINDOW_HEIGHT;
		int pos_x = output_box.x + (output_box.width - win_w) / 2;
		int pos_y = output_box.y + (output_box.height - win_h) / 2;
		
		// Apply window constraints to ensure the window is within screen bounds
		constrain_window_position(toplevel->server, toplevel, &pos_x, &pos_y);
		
		wlr_scene_node_set_position(&toplevel->scene_tree->node, pos_x, pos_y);
		if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, pos_x, pos_y);
	}
}

void xdg_toplevel_unmap(struct wl_listener *listener, void *data) {
	/* Called when the surface is unmapped, and should no longer be shown. */
	struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, unmap);

	// Start fade out + scale down animation (Windows 11 style)
	toplevel->animating = 1;
	toplevel->target_opacity = 0.0f;
	toplevel->animation_speed = 0.08f;
	toplevel->target_scale = 0.96f;
	toplevel->scale_speed = 0.05f;

	/* Reset the cursor mode if the grabbed toplevel was unmapped. */
	if (toplevel == toplevel->server->grabbed_toplevel) {
		reset_cursor_mode(toplevel->server);
	}

	// wl_list_remove(&toplevel->link);
}

void xdg_toplevel_commit(struct wl_listener *listener, void *data) {
	/* Called when a new surface state is committed. */
	struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, commit);
	
	// Safety check
	if (!toplevel || !toplevel->xdg_toplevel || !toplevel->xdg_toplevel->base) {
		wlr_log(WLR_ERROR, "Invalid toplevel structure in commit");
		return;
	}
	
	if (toplevel->xdg_toplevel->base->initial_commit) {
		/* When an xdg_surface performs an initial commit, the compositor must
		 * reply with a configure so the client can map the surface. Set default size
		 * instead of 0,0 to let the client use our preferred dimensions. */
		wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT);
	}
	
	// Update border positions and sizes when window size changes
	struct wlr_box geo_box;
	wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
	
	if (geo_box.width > 0 && geo_box.height > 0) {
		// Update titlebar size and position
		if (toplevel->titlebar_rect) {
			wlr_scene_node_set_position(&toplevel->titlebar_rect->node, -toplevel->border_width, -TITLEBAR_HEIGHT);
			wlr_scene_rect_set_size(toplevel->titlebar_rect, geo_box.width + 2 * toplevel->border_width, TITLEBAR_HEIGHT);
		}
		
		// Update border sizes and positions
		if (toplevel->border_top) {
			wlr_scene_rect_set_size(toplevel->border_top, geo_box.width, toplevel->border_width);
		}
		if (toplevel->border_bottom) {
			wlr_scene_rect_set_size(toplevel->border_bottom, geo_box.width, toplevel->border_width);
			wlr_scene_node_set_position(&toplevel->border_bottom->node, 0, geo_box.height);
		}
		if (toplevel->border_left) {
			wlr_scene_rect_set_size(toplevel->border_left, toplevel->border_width, geo_box.height);
		}
		if (toplevel->border_right) {
			wlr_scene_rect_set_size(toplevel->border_right, toplevel->border_width, geo_box.height);
			wlr_scene_node_set_position(&toplevel->border_right->node, geo_box.width, 0);
		}
		
		// Update app icon position
		if (toplevel->app_icon_rect) {
			int icon_size = 18;
			int icon_margin = 4;
			wlr_scene_node_set_position(&toplevel->app_icon_rect->node, 
				icon_margin - 1, -TITLEBAR_HEIGHT + (TITLEBAR_HEIGHT - icon_size) / 2);
		}
		
		// Update button positions and sizes
		if (toplevel->btn_min_rect && toplevel->btn_max_rect && toplevel->btn_close_rect) {
			int btn_margin = 4;
			int btn_size = TITLEBAR_HEIGHT - 2 * btn_margin;
			int btn_close_x = geo_box.width + 1 - btn_margin - btn_size;
			int btn_max_x   = btn_close_x - btn_margin - btn_size;
			int btn_min_x   = btn_max_x   - btn_margin - btn_size;
			int btn_y = -TITLEBAR_HEIGHT + (TITLEBAR_HEIGHT - btn_size) / 2;
			
			wlr_scene_rect_set_size(toplevel->btn_min_rect, btn_size, btn_size);
			wlr_scene_rect_set_size(toplevel->btn_max_rect, btn_size, btn_size);
			wlr_scene_rect_set_size(toplevel->btn_close_rect, btn_size, btn_size);
			wlr_scene_node_set_position(&toplevel->btn_min_rect->node, btn_min_x, btn_y);
			wlr_scene_node_set_position(&toplevel->btn_max_rect->node, btn_max_x, btn_y);
			wlr_scene_node_set_position(&toplevel->btn_close_rect->node, btn_close_x, btn_y);
		}
	}
}

void xdg_toplevel_destroy_handler(struct wl_listener *listener, void *data) {
	/* Called when the xdg_toplevel is destroyed. */
	struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, destroy);

	if (!toplevel) {
		wlr_log(WLR_ERROR, "Null pointer in destroy handler");
		return;
	}

	// Set destroyed flag immediately to prevent use-after-free in other handlers
	toplevel->destroyed = 1;

	// Get title before any potential cleanup
	const char *title = "Unknown";
	if (toplevel && toplevel->xdg_toplevel && toplevel->xdg_toplevel->title) {
		title = toplevel->xdg_toplevel->title;
	}
	
	wlr_log(WLR_INFO, "Destroying toplevel: %s", title);

	// Remove all listeners
	wl_list_remove(&toplevel->map.link);
	wl_list_remove(&toplevel->unmap.link);
	wl_list_remove(&toplevel->commit.link);
	wl_list_remove(&toplevel->destroy.link);
	wl_list_remove(&toplevel->request_move.link);
	wl_list_remove(&toplevel->request_resize.link);
	wl_list_remove(&toplevel->request_maximize.link);
	wl_list_remove(&toplevel->request_fullscreen.link);
	wl_list_remove(&toplevel->request_minimize.link);
	wl_list_remove(&toplevel->ack_configure.link);

	// Remove from any lists it might be in
	wl_list_remove(&toplevel->link);

	// Destroy foreign toplevel handle
	if (toplevel->foreign_toplevel_handle) {
		wlr_foreign_toplevel_handle_v1_destroy(toplevel->foreign_toplevel_handle);
		toplevel->foreign_toplevel_handle = NULL;
	}

	if (toplevel->scene_tree) {
		wlr_scene_node_destroy(&toplevel->scene_tree->node);
		toplevel->scene_tree = NULL;
	}
	if (toplevel->decoration_tree) {
		wlr_scene_node_destroy(&toplevel->decoration_tree->node);
		toplevel->decoration_tree = NULL;
	}

	// Clear references to scene objects (they will be destroyed with scene_tree)
	toplevel->border_top = NULL;
	toplevel->border_bottom = NULL;
	toplevel->border_left = NULL;
	toplevel->border_right = NULL;
	toplevel->titlebar_rect = NULL;
	toplevel->app_icon_rect = NULL;
	toplevel->btn_min_rect = NULL;
	toplevel->btn_max_rect = NULL;
	toplevel->btn_close_rect = NULL;

	// Clear focus references
	for (int i = 0; i < MAX_DESKTOPS; ++i) {
		if (toplevel->server->last_focused[i] == toplevel) {
			toplevel->server->last_focused[i] = NULL;
		}
	}

	// Clear grabbed toplevel if this is the one being grabbed
	if (toplevel->server->grabbed_toplevel == toplevel) {
		toplevel->server->grabbed_toplevel = NULL;
		toplevel->server->cursor_mode = ONATU_CURSOR_PASSTHROUGH;
	}

	wlr_log(WLR_INFO, "Toplevel destroyed successfully");
	free(toplevel);
}

void xdg_toplevel_request_move(
		struct wl_listener *listener, void *data) {
	/* This event is raised when a client would like to begin an interactive
	 * move, typically because the user clicked on their client-side
	 * decorations. Note that a more sophisticated compositor should check the
	 * provided serial against a list of button press serials sent to this
	 * client, to prevent the client from requesting this whenever they want. */
	struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, request_move);
	begin_interactive(toplevel, ONATU_CURSOR_MOVE, 0);
}

void xdg_toplevel_request_resize(
		struct wl_listener *listener, void *data) {
	/* This event is raised when a client would like to begin an interactive
	 * resize, typically because the user clicked on their client-side
	 * decorations. Note that a more sophisticated compositor should check the
	 * provided serial against a list of button press serials sent to this
	 * client, to prevent the client from requesting this whenever they want. */
	struct wlr_xdg_toplevel_resize_event *event = data;
	struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, request_resize);
	begin_interactive(toplevel, ONATU_CURSOR_RESIZE, event->edges);
}

void xdg_toplevel_request_maximize(struct wl_listener *listener, void *data) {
    struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, request_maximize);
    struct onatu_server *server = toplevel ? toplevel->server : NULL;
    if (!toplevel || !toplevel->scene_tree || !toplevel->decoration_tree || !toplevel->xdg_toplevel) {
        wlr_log(WLR_ERROR, "Null pointer in maximize");
        return;
    }
    if (toplevel->is_maximized) {
        restore_toplevel_from_maximize(toplevel);
    } else {
        // 只在未最大化时保存原始位置和大小
        struct wlr_box geo_box;
        wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
        toplevel->saved_geometry = geo_box;
        toplevel->saved_scene_x = toplevel->scene_tree->node.x;
        toplevel->saved_scene_y = toplevel->scene_tree->node.y;
        if (toplevel->saved_geometry.width <= 0) toplevel->saved_geometry.width = DEFAULT_WINDOW_WIDTH;
        if (toplevel->saved_geometry.height <= 0) toplevel->saved_geometry.height = DEFAULT_WINDOW_HEIGHT;
        if (toplevel->saved_scene_x < 0) toplevel->saved_scene_x = 0;
        if (toplevel->saved_scene_y < 0) toplevel->saved_scene_y = 0;
        struct wlr_output *output = NULL;
        struct onatu_output *onatu_output;
        wl_list_for_each(onatu_output, &server->outputs, link) {
            output = onatu_output->wlr_output;
            break;
        }
        if (output) {
            struct wlr_box output_box;
            wlr_output_layout_get_box(server->output_layout, output, &output_box);
            int total_border_width = toplevel->border_width * 2;
            int total_titlebar_height = TITLEBAR_HEIGHT;
            int max_x = output_box.x + toplevel->border_width;
            int max_y = output_box.y + TITLEBAR_HEIGHT + toplevel->border_width;
            int content_width = output_box.width - total_border_width;
            int content_height = output_box.height - total_titlebar_height - toplevel->border_width * 2;
            if (content_width <= 0) content_width = DEFAULT_WINDOW_WIDTH;
            if (content_height <= 0) content_height = DEFAULT_WINDOW_HEIGHT;
            wlr_scene_node_set_position(&toplevel->scene_tree->node, max_x, max_y);
            if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, max_x, max_y);
            wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, content_width, content_height);
            if (toplevel->titlebar_rect) {
                wlr_scene_rect_set_size(toplevel->titlebar_rect, content_width, TITLEBAR_HEIGHT);
            }
            if (toplevel->border_top) {
                wlr_scene_rect_set_size(toplevel->border_top, content_width, toplevel->border_width);
            }
            if (toplevel->border_bottom) {
                wlr_scene_rect_set_size(toplevel->border_bottom, content_width, toplevel->border_width);
                wlr_scene_node_set_position(&toplevel->border_bottom->node, 0, content_height);
            }
            if (toplevel->border_left) {
                wlr_scene_rect_set_size(toplevel->border_left, toplevel->border_width, content_height);
            }
            if (toplevel->border_right) {
                wlr_scene_rect_set_size(toplevel->border_right, toplevel->border_width, content_height);
                wlr_scene_node_set_position(&toplevel->border_right->node, content_width, 0);
            }
            if (toplevel->btn_min_rect && toplevel->btn_max_rect && toplevel->btn_close_rect) {
                int btn_size = 22;
                int btn_margin = 4;
                int btn_close_x = content_width - btn_margin - btn_size;
                int btn_max_x   = btn_close_x - btn_margin - btn_size;
                int btn_min_x   = btn_max_x   - btn_margin - btn_size;
                int btn_y = -TITLEBAR_HEIGHT + (TITLEBAR_HEIGHT - btn_size) / 2;
                wlr_scene_node_set_position(&toplevel->btn_min_rect->node, btn_min_x, btn_y);
                wlr_scene_node_set_position(&toplevel->btn_max_rect->node, btn_max_x, btn_y);
                wlr_scene_node_set_position(&toplevel->btn_close_rect->node, btn_close_x, btn_y);
            }
            wlr_log(WLR_INFO, "Window maximized: %s to %dx%d at (%d,%d) (titlebar=%d, border=%d)",
                toplevel->xdg_toplevel->title ? toplevel->xdg_toplevel->title : "Unknown",
                content_width, content_height, max_x, max_y, TITLEBAR_HEIGHT, toplevel->border_width);
        } else {
            wlr_scene_node_set_position(&toplevel->scene_tree->node, 0, 0);
            if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, 0, 0);
            wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT);
            wlr_log(WLR_INFO, "Window maximized (no output): %s",
                toplevel->xdg_toplevel->title ? toplevel->xdg_toplevel->title : "Unknown");
        }
        toplevel->is_maximized = 1;
    }
    wlr_xdg_surface_schedule_configure(toplevel->xdg_toplevel->base);
    wlr_foreign_toplevel_handle_v1_set_maximized(toplevel->foreign_toplevel_handle, toplevel->is_maximized);
    wlr_log(WLR_DEBUG, "Maximize request completed: is_maximized=%d", toplevel->is_maximized);
    focus_toplevel(toplevel, toplevel->xdg_toplevel->base->surface);
}

void xdg_toplevel_request_fullscreen(struct wl_listener *listener, void *data) {
	struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, request_fullscreen);
	struct onatu_server *server = toplevel->server;
	struct wlr_box geo_box;
	wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
	if (!toplevel->is_fullscreen) {
		toplevel->saved_geometry = geo_box;
		toplevel->saved_scene_x = toplevel->scene_tree->node.x;
		toplevel->saved_scene_y = toplevel->scene_tree->node.y;
		double win_cx = toplevel->scene_tree->node.x + geo_box.x + geo_box.width/2.0;
		double win_cy = toplevel->scene_tree->node.y + geo_box.y + geo_box.height/2.0;
		struct wlr_output *output = NULL;
		struct wlr_box output_box = {0};
		output = wlr_output_layout_output_at(server->output_layout, win_cx, win_cy);
		if (output) {
			wlr_output_layout_get_box(server->output_layout, output, &output_box);
			wlr_scene_node_set_position(&toplevel->scene_tree->node, output_box.x, output_box.y);
			if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, output_box.x, output_box.y);
			wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, output_box.width, output_box.height);
			
			// Hide decorations in fullscreen mode
			if (toplevel->decoration_tree) {
				wlr_scene_node_set_enabled(&toplevel->decoration_tree->node, false);
			}
		}
		toplevel->is_fullscreen = 1;
	} else {
		wlr_scene_node_set_position(&toplevel->scene_tree->node, toplevel->saved_scene_x, toplevel->saved_scene_y);
		if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, toplevel->saved_scene_x, toplevel->saved_scene_y);
		wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, toplevel->saved_geometry.width, toplevel->saved_geometry.height);
		
		// Show decorations when exiting fullscreen
		if (toplevel->decoration_tree) {
			wlr_scene_node_set_enabled(&toplevel->decoration_tree->node, true);
		}
		
		toplevel->is_fullscreen = 0;
	}
	wlr_xdg_surface_schedule_configure(toplevel->xdg_toplevel->base);
	wlr_foreign_toplevel_handle_v1_set_fullscreen(toplevel->foreign_toplevel_handle, toplevel->is_fullscreen);
}

static void xdg_toplevel_request_minimize(struct wl_listener *listener, void *data) {
	struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, request_minimize);
	toggle_toplevel_minimize(toplevel);
}

void toggle_toplevel_minimize(struct onatu_toplevel *toplevel) {
	if (!toplevel) return;
	
	wlr_log(WLR_INFO, "toggle_toplevel_minimize: toplevel=%p, minimized=%d", toplevel, toplevel->minimized);
	
	if (toplevel->minimized) {
		wlr_log(WLR_INFO, "toggle_toplevel_minimize: executing restore_toplevel");
		restore_toplevel(toplevel);
	} else {
		wlr_log(WLR_INFO, "toggle_toplevel_minimize: executing minimize_toplevel");
		minimize_toplevel(toplevel);
	}
}

void minimize_toplevel(struct onatu_toplevel *toplevel) {
	if (!toplevel || !toplevel->scene_tree || !toplevel->decoration_tree || !toplevel->xdg_toplevel) {
		wlr_log(WLR_ERROR, "Null pointer in minimize");
		return;
	}
	if (toplevel->minimized) {
		wlr_log(WLR_DEBUG, "Window is already minimized");
		return;
	}
	struct onatu_server *server = toplevel->server;
	struct wlr_box geo_box;
	wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
	// Save current state
	toplevel->saved_minimized_scene_x = toplevel->scene_tree->node.x;
	toplevel->saved_minimized_scene_y = toplevel->scene_tree->node.y;
	toplevel->saved_minimized_width = geo_box.width > 0 ? geo_box.width : DEFAULT_WINDOW_WIDTH;
	toplevel->saved_minimized_height = geo_box.height > 0 ? geo_box.height : DEFAULT_WINDOW_HEIGHT;
	if (toplevel->saved_minimized_scene_x < 0) toplevel->saved_minimized_scene_x = 0;
	if (toplevel->saved_minimized_scene_y < 0) toplevel->saved_minimized_scene_y = 0;
	// Set minimized state
	toplevel->minimized = 1;
	wlr_foreign_toplevel_handle_v1_set_minimized(toplevel->foreign_toplevel_handle, toplevel->minimized);
	wl_list_remove(&toplevel->link);
	wl_list_insert(&server->minimized_toplevels, &toplevel->link);
	wlr_scene_node_set_enabled(&toplevel->scene_tree->node, false);
	wlr_scene_node_set_enabled(&toplevel->decoration_tree->node, false);
	struct wlr_surface *prev_surface = server->seat->keyboard_state.focused_surface;
	if (prev_surface == toplevel->xdg_toplevel->base->surface) {
		wlr_seat_keyboard_clear_focus(server->seat);
	}
	wlr_log(WLR_INFO, "Window minimized: %s", toplevel->xdg_toplevel->title ? toplevel->xdg_toplevel->title : "Unknown");
}

void restore_toplevel(struct onatu_toplevel *toplevel) {
	if (!toplevel || !toplevel->scene_tree || !toplevel->decoration_tree || !toplevel->xdg_toplevel) {
		wlr_log(WLR_ERROR, "Null pointer in restore_minimized");
		return;
	}
	if (!toplevel->minimized) {
		wlr_log(WLR_DEBUG, "Window is not minimized, cannot restore");
		return;
	}
	struct onatu_server *server = toplevel->server;
	wlr_scene_node_set_enabled(&toplevel->scene_tree->node, true);
	wlr_scene_node_set_enabled(&toplevel->decoration_tree->node, true);
	// Restore saved values
	int restore_x = toplevel->saved_minimized_scene_x;
	int restore_y = toplevel->saved_minimized_scene_y;
	int restore_width = toplevel->saved_minimized_width;
	int restore_height = toplevel->saved_minimized_height;
	if (restore_x < 0) restore_x = 0;
	if (restore_y < 0) restore_y = 0;
	if (restore_width <= 0) restore_width = DEFAULT_WINDOW_WIDTH;
	if (restore_height <= 0) restore_height = DEFAULT_WINDOW_HEIGHT;
	wlr_scene_node_set_position(&toplevel->scene_tree->node, restore_x, restore_y);
	if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, restore_x, restore_y);
	wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, restore_width, restore_height);
	// Clear minimized state
	toplevel->minimized = 0;
	// Ensure is_maximized is cleared when restoring
	toplevel->is_maximized = 0;
	wlr_foreign_toplevel_handle_v1_set_minimized(toplevel->foreign_toplevel_handle, toplevel->minimized);
	wlr_foreign_toplevel_handle_v1_set_maximized(toplevel->foreign_toplevel_handle, toplevel->is_maximized);
	wlr_xdg_surface_schedule_configure(toplevel->xdg_toplevel->base);
	wl_list_remove(&toplevel->link);
	wl_list_insert(&server->desktops[server->current_desktop], &toplevel->link);
	focus_toplevel(toplevel, toplevel->xdg_toplevel->base->surface);
	wlr_log(WLR_INFO, "Window restored: %s to %dx%d at (%d,%d)", 
		toplevel->xdg_toplevel->title ? toplevel->xdg_toplevel->title : "Unknown",
		restore_width, restore_height, restore_x, restore_y);
}

void restore_toplevel_from_maximize(struct onatu_toplevel *toplevel) {
    if (!toplevel) return;
    int restore_width = toplevel->saved_geometry.width > 0 ? toplevel->saved_geometry.width : DEFAULT_WINDOW_WIDTH;
    int restore_height = toplevel->saved_geometry.height > 0 ? toplevel->saved_geometry.height : DEFAULT_WINDOW_HEIGHT;
    int restore_x = toplevel->saved_scene_x >= 0 ? toplevel->saved_scene_x : 0;
    int restore_y = toplevel->saved_scene_y >= 0 ? toplevel->saved_scene_y : 0;
    wlr_scene_node_set_position(&toplevel->scene_tree->node, restore_x, restore_y);
    if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, restore_x, restore_y);
    wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, restore_width, restore_height);
    if (toplevel->titlebar_rect) {
        wlr_scene_rect_set_size(toplevel->titlebar_rect, restore_width, TITLEBAR_HEIGHT);
    }
    if (toplevel->border_top) {
        wlr_scene_rect_set_size(toplevel->border_top, restore_width, toplevel->border_width);
    }
    if (toplevel->border_bottom) {
        wlr_scene_rect_set_size(toplevel->border_bottom, restore_width, toplevel->border_width);
        wlr_scene_node_set_position(&toplevel->border_bottom->node, 0, restore_height);
    }
    if (toplevel->border_left) {
        wlr_scene_rect_set_size(toplevel->border_left, toplevel->border_width, restore_height);
    }
    if (toplevel->border_right) {
        wlr_scene_rect_set_size(toplevel->border_right, toplevel->border_width, restore_height);
        wlr_scene_node_set_position(&toplevel->border_right->node, restore_width, 0);
    }
    if (toplevel->btn_min_rect && toplevel->btn_max_rect && toplevel->btn_close_rect) {
        int btn_margin = 4;
        int btn_size = TITLEBAR_HEIGHT - 2 * btn_margin;
        int btn_close_x = restore_width - btn_margin - btn_size;
        int btn_max_x   = btn_close_x - btn_margin - btn_size;
        int btn_min_x   = btn_max_x   - btn_margin - btn_size;
        int btn_y = -TITLEBAR_HEIGHT + (TITLEBAR_HEIGHT - btn_size) / 2;
        wlr_scene_rect_set_size(toplevel->btn_min_rect, btn_size, btn_size);
        wlr_scene_rect_set_size(toplevel->btn_max_rect, btn_size, btn_size);
        wlr_scene_rect_set_size(toplevel->btn_close_rect, btn_size, btn_size);
        wlr_scene_node_set_position(&toplevel->btn_min_rect->node, btn_min_x, btn_y);
        wlr_scene_node_set_position(&toplevel->btn_max_rect->node, btn_max_x, btn_y);
        wlr_scene_node_set_position(&toplevel->btn_close_rect->node, btn_close_x, btn_y);
    }
    toplevel->is_maximized = 0;
    wlr_xdg_surface_schedule_configure(toplevel->xdg_toplevel->base);
    wlr_foreign_toplevel_handle_v1_set_maximized(toplevel->foreign_toplevel_handle, toplevel->is_maximized);
    wlr_log(WLR_INFO, "Window unmaximized (from drag): %s to %dx%d at (%d,%d)",
        toplevel->xdg_toplevel->title ? toplevel->xdg_toplevel->title : "Unknown",
        restore_width, restore_height, restore_x, restore_y);
}

void xdg_toplevel_ack_configure(struct wl_listener *listener, void *data) {
    struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, ack_configure);
    uint32_t serial = *(uint32_t *)data;
    toplevel->last_configure_serial = serial;
    
    wlr_log(WLR_DEBUG, "Ack configure: serial=%u, toplevel=%p", serial, toplevel);
}

void server_new_xdg_toplevel(struct wl_listener *listener, void *data) {
	/* This event is raised when a client creates a new toplevel (application window). */
	struct onatu_server *server = wl_container_of(listener, server, new_xdg_toplevel);
	struct wlr_xdg_toplevel *xdg_toplevel = data;

	/* Allocate a tinywl_toplevel for this surface */
	struct onatu_toplevel *toplevel = calloc(1, sizeof(*toplevel));
	toplevel->server = server;
	toplevel->xdg_toplevel = xdg_toplevel;
	toplevel->scene_tree =
		wlr_scene_xdg_surface_create(&toplevel->server->scene->tree, xdg_toplevel->base);
	toplevel->scene_tree->node.data = toplevel;
	xdg_toplevel->base->data = toplevel->scene_tree;

	// Create a separate scene tree for decorations (titlebar and borders)
	toplevel->decoration_tree = wlr_scene_tree_create(&toplevel->server->scene->tree);
	toplevel->decoration_tree->node.data = toplevel;

	toplevel->opacity = 1.0f;
	toplevel->scale = 1.0f;
	toplevel->target_opacity = 1.0f;
	toplevel->target_scale = 1.0f;
	toplevel->animation_speed = 0.08f;
	toplevel->scale_speed = 0.05f;
	toplevel->animating = 0;
	toplevel->minimized = 0;
	toplevel->minimizing = 0;
	toplevel->restoring = 0;
	toplevel->is_maximized = 0;
	toplevel->is_fullscreen = 0;

	float border_color[4] = {1.0f, 1.0f, 1.0f, 0.85f};
	int border_width = 2;
	toplevel->border_width = border_width;
	
	// Get initial window size for proper border/titlebar sizing
	struct wlr_box geo_box = {0, 0, DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT};
	if (toplevel->xdg_toplevel && toplevel->xdg_toplevel->base) {
		wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
	}
	int initial_width = geo_box.width > 0 ? geo_box.width : DEFAULT_WINDOW_WIDTH;
	int initial_height = geo_box.height > 0 ? geo_box.height : DEFAULT_WINDOW_HEIGHT;
	
	// Create borders with proper initial sizes
	// Top border
	if (toplevel->border_top) wlr_scene_node_destroy(&toplevel->border_top->node);
	toplevel->border_top = wlr_scene_rect_create(toplevel->decoration_tree, initial_width, border_width, border_color);
	wlr_scene_node_set_position(&toplevel->border_top->node, 0, -border_width);
	
	// Bottom border  
	if (toplevel->border_bottom) wlr_scene_node_destroy(&toplevel->border_bottom->node);
	toplevel->border_bottom = wlr_scene_rect_create(toplevel->decoration_tree, initial_width, border_width, border_color);
	wlr_scene_node_set_position(&toplevel->border_bottom->node, 0, initial_height);
	
	// Left border
	if (toplevel->border_left) wlr_scene_node_destroy(&toplevel->border_left->node);
	toplevel->border_left = wlr_scene_rect_create(toplevel->decoration_tree, border_width, initial_height, border_color);
	wlr_scene_node_set_position(&toplevel->border_left->node, -border_width, 0);
	
	// Right border
	if (toplevel->border_right) wlr_scene_node_destroy(&toplevel->border_right->node);
	toplevel->border_right = wlr_scene_rect_create(toplevel->decoration_tree, border_width, initial_height, border_color);
	wlr_scene_node_set_position(&toplevel->border_right->node, initial_width, 0);

	// Create titlebar with proper initial size
	float titlebar_bg[4] = {0.95f, 0.97f, 1.0f, 0.92f};
	struct wlr_scene_rect *titlebar_rect = wlr_scene_rect_create(toplevel->decoration_tree, initial_width + 2 * border_width, TITLEBAR_HEIGHT, titlebar_bg);
	wlr_scene_node_set_position(&titlebar_rect->node, -border_width, -TITLEBAR_HEIGHT);
	toplevel->titlebar_rect = titlebar_rect;
	
	// Debug: Log titlebar creation
	wlr_log(WLR_INFO, "Created titlebar: width=%d, height=%d, pos=(0, %d)", 
		initial_width, TITLEBAR_HEIGHT, -TITLEBAR_HEIGHT);
	
	const char *app_id = xdg_toplevel->app_id;
	if (app_id) {
		strncpy(toplevel->app_id, app_id, sizeof(toplevel->app_id) - 1);
		toplevel->app_id[sizeof(toplevel->app_id) - 1] = '\0';
	} else {
		strcpy(toplevel->app_id, "unknown");
	}
	
	int icon_size = 18;
	int icon_margin = 4;
	float icon_color[4];
	generate_app_icon_color(toplevel->app_id, icon_color);
	toplevel->app_icon_rect = wlr_scene_rect_create(toplevel->decoration_tree, icon_size, icon_size, icon_color);
	wlr_scene_node_set_position(&toplevel->app_icon_rect->node, 
		icon_margin, -TITLEBAR_HEIGHT + (TITLEBAR_HEIGHT - icon_size) / 2);
	
	int btn_margin = 4;
	int btn_size = TITLEBAR_HEIGHT - 2 * btn_margin;
	float btn_min_color[4]   = {0.75f, 0.75f, 0.75f, 1.0f};
	float btn_max_color[4]   = {0.75f, 0.75f, 0.75f, 1.0f};
	float btn_close_color[4] = {0.95f, 0.25f, 0.25f, 1.0f};
	
	// Use the initial width we calculated earlier
	int btn_y = -TITLEBAR_HEIGHT + (TITLEBAR_HEIGHT - btn_size) / 2;
	int btn_close_x = initial_width - btn_margin - btn_size;
	int btn_max_x   = btn_close_x - btn_margin - btn_size;
	int btn_min_x   = btn_max_x   - btn_margin - btn_size;
	
	toplevel->btn_min_rect = wlr_scene_rect_create(toplevel->decoration_tree, btn_size, btn_size, btn_min_color);
	wlr_scene_node_set_position(&toplevel->btn_min_rect->node, btn_min_x, btn_y);
	toplevel->btn_max_rect = wlr_scene_rect_create(toplevel->decoration_tree, btn_size, btn_size, btn_max_color);
	wlr_scene_node_set_position(&toplevel->btn_max_rect->node, btn_max_x, btn_y);
	toplevel->btn_close_rect = wlr_scene_rect_create(toplevel->decoration_tree, btn_size, btn_size, btn_close_color);
	wlr_scene_node_set_position(&toplevel->btn_close_rect->node, btn_close_x, btn_y);


	/* Listen to the various events it can emit */
	toplevel->map.notify = xdg_toplevel_map;
	wl_signal_add(&xdg_toplevel->base->surface->events.map, &toplevel->map);
	toplevel->unmap.notify = xdg_toplevel_unmap;
	wl_signal_add(&xdg_toplevel->base->surface->events.unmap, &toplevel->unmap);
	toplevel->commit.notify = xdg_toplevel_commit;
	wl_signal_add(&xdg_toplevel->base->surface->events.commit, &toplevel->commit);

	toplevel->destroy.notify = xdg_toplevel_destroy_handler;
	wl_signal_add(&xdg_toplevel->events.destroy, &toplevel->destroy);

	/* cotd */
	toplevel->request_move.notify = xdg_toplevel_request_move;
	wl_signal_add(&xdg_toplevel->events.request_move, &toplevel->request_move);
	toplevel->request_resize.notify = xdg_toplevel_request_resize;
	wl_signal_add(&xdg_toplevel->events.request_resize, &toplevel->request_resize);
	toplevel->request_maximize.notify = xdg_toplevel_request_maximize;
	wl_signal_add(&xdg_toplevel->events.request_maximize, &toplevel->request_maximize);
	toplevel->request_fullscreen.notify = xdg_toplevel_request_fullscreen;
	wl_signal_add(&xdg_toplevel->events.request_fullscreen, &toplevel->request_fullscreen);
	toplevel->request_minimize.notify = xdg_toplevel_request_minimize;
	wl_signal_add(&xdg_toplevel->events.request_minimize, &toplevel->request_minimize);

	toplevel->ack_configure.notify = xdg_toplevel_ack_configure;
	wl_signal_add(&xdg_toplevel->base->events.ack_configure, &toplevel->ack_configure);

	// Create foreign_toplevel_handle
	toplevel->foreign_toplevel_handle = wlr_foreign_toplevel_handle_v1_create(server->foreign_toplevel_manager);
	// Set initial title/app_id
	const char *title = xdg_toplevel->title;
	if (title) {
		wlr_foreign_toplevel_handle_v1_set_title(toplevel->foreign_toplevel_handle, title);
	}
	if (xdg_toplevel->app_id) {
		wlr_foreign_toplevel_handle_v1_set_app_id(toplevel->foreign_toplevel_handle, xdg_toplevel->app_id);
	}
	// Set initial state
	wlr_foreign_toplevel_handle_v1_set_activated(toplevel->foreign_toplevel_handle, true);
	wlr_foreign_toplevel_handle_v1_set_maximized(toplevel->foreign_toplevel_handle, toplevel->is_maximized);
	wlr_foreign_toplevel_handle_v1_set_minimized(toplevel->foreign_toplevel_handle, toplevel->minimized);
	wlr_foreign_toplevel_handle_v1_set_fullscreen(toplevel->foreign_toplevel_handle, toplevel->is_fullscreen);

	struct wlr_output *main_output = NULL;
	struct onatu_output *output;
	wl_list_for_each(output, &server->outputs, link) {
		main_output = output->wlr_output;
		break;
	}
	if (main_output) {
		struct wlr_box output_box;
		wlr_output_layout_get_box(server->output_layout, main_output, &output_box);
		struct wlr_box geo_box = {0, 0, DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT};
		if (toplevel->xdg_toplevel && toplevel->xdg_toplevel->base) {
			wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
		}
		int win_w = geo_box.width > 0 ? geo_box.width : DEFAULT_WINDOW_WIDTH;
		int win_h = geo_box.height > 0 ? geo_box.height : DEFAULT_WINDOW_HEIGHT;
		int pos_x = output_box.x + (output_box.width - win_w) / 2;
		int pos_y = output_box.y + (output_box.height - win_h) / 2;
		
		// Apply window constraints to ensure the window is within screen bounds
		constrain_window_position(server, toplevel, &pos_x, &pos_y);
		
		wlr_scene_node_set_position(&toplevel->scene_tree->node, pos_x, pos_y);
		if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, pos_x, pos_y);
	}
	wl_list_insert(&server->desktops[server->current_desktop], &toplevel->link);
} 