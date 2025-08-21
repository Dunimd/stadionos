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

struct output_layout_config {
    char name[64];
    int x, y;
    int width, height;
    int refresh;
};

static struct output_layout_config g_output_layouts[] = {
    {"HDMI-A-1", 0, 0, 1920, 1080, 60},
    {"DP-1", 1920, 0, 1920, 1080, 60},
};
static int g_output_layout_count = 2;

static struct output_layout_config *find_output_layout(const char *name) {
    for (int i = 0; i < g_output_layout_count; ++i) {
        if (strcmp(g_output_layouts[i].name, name) == 0) {
            return &g_output_layouts[i];
        }
    }
    return NULL;
}

bool set_output_mode(struct wlr_output *wlr_output, int width, int height, int refresh) {
    struct wlr_output_mode *best = NULL;
    wl_list_for_each(best, &wlr_output->modes, link) {
        if (best->width == width && best->height == height &&
            (refresh == 0 || best->refresh == refresh * 1000)) {
            break;
        }
    }
    if (!best) return false;
    struct wlr_output_state state;
    wlr_output_state_init(&state);
    wlr_output_state_set_enabled(&state, true);
    wlr_output_state_set_mode(&state, best);
    bool ok = wlr_output_commit_state(wlr_output, &state);
    wlr_output_state_finish(&state);
    return ok;
}

void output_frame(struct wl_listener *listener, void *data) {
	/* This function is called every time an output is ready to display a frame,
	 * generally at the output's refresh rate (e.g. 60Hz). */
	struct onatu_output *output = wl_container_of(listener, output, frame);
	struct wlr_scene *scene = output->server->scene;

	// Animate all toplevels (including minimized ones)
	struct onatu_toplevel *toplevel, *tmp;
	wl_list_for_each_safe(toplevel, tmp, &output->server->toplevels, link) {
		if (toplevel->animating) {
			float delta_opacity = toplevel->target_opacity - toplevel->opacity;
			float delta_scale = toplevel->target_scale - toplevel->scale;
			int done = 1;
			if (fabsf(delta_opacity) >= 0.01f) {
				toplevel->opacity += (delta_opacity > 0 ? 1 : -1) * toplevel->animation_speed;
				if ((delta_opacity > 0 && toplevel->opacity > toplevel->target_opacity) ||
				    (delta_opacity < 0 && toplevel->opacity < toplevel->target_opacity)) {
					toplevel->opacity = toplevel->target_opacity;
				}
				done = 0;
			}
			if (fabsf(delta_scale) >= 0.005f) {
				toplevel->scale += (delta_scale > 0 ? 1 : -1) * toplevel->scale_speed;
				if ((delta_scale > 0 && toplevel->scale > toplevel->target_scale) ||
				    (delta_scale < 0 && toplevel->scale < toplevel->target_scale)) {
					toplevel->scale = toplevel->target_scale;
				}
				done = 0;
			}
			
			if (done) {
				toplevel->animating = 0;
				// Clear state flags when animation completes
				if (toplevel->minimizing) {
					toplevel->minimizing = 0;
					wlr_scene_node_set_enabled(&toplevel->scene_tree->node, false);
				}
				if (toplevel->restoring) {
					toplevel->restoring = 0;
				}
			}
		}
		// Update shadow rect to follow window
		if (toplevel->shadow_rect) {
			struct wlr_box geo_box;
			wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
			int shadow_offset = 12;
			// int shadow_radius = 24;
			int shadow_x = geo_box.x - shadow_offset;
			int shadow_y = geo_box.y - shadow_offset;
			int shadow_w = geo_box.width + 2 * shadow_offset;
			int shadow_h = geo_box.height + 2 * shadow_offset;
			wlr_scene_node_set_position(&toplevel->shadow_rect->node, shadow_x, shadow_y);
			wlr_scene_rect_set_size(toplevel->shadow_rect, shadow_w, shadow_h);
		}
		// Remove node if animation finished and opacity is 0 (for close/minimize)
		if (!toplevel->animating && toplevel->opacity <= 0.01f && !toplevel->minimized) {
			wl_list_remove(&toplevel->link);
			wlr_scene_node_set_enabled(&toplevel->scene_tree->node, false);
		}
	}

	// Also animate minimized toplevels
	wl_list_for_each_safe(toplevel, tmp, &output->server->minimized_toplevels, link) {
		if (toplevel->animating) {
			float delta_opacity = toplevel->target_opacity - toplevel->opacity;
			float delta_scale = toplevel->target_scale - toplevel->scale;
			int done = 1;
			if (fabsf(delta_opacity) >= 0.01f) {
				toplevel->opacity += (delta_opacity > 0 ? 1 : -1) * toplevel->animation_speed;
				if ((delta_opacity > 0 && toplevel->opacity > toplevel->target_opacity) ||
				    (delta_opacity < 0 && toplevel->opacity < toplevel->target_opacity)) {
					toplevel->opacity = toplevel->target_opacity;
				}
				done = 0;
			}
			if (fabsf(delta_scale) >= 0.005f) {
				toplevel->scale += (delta_scale > 0 ? 1 : -1) * toplevel->scale_speed;
				if ((delta_scale > 0 && toplevel->scale > toplevel->target_scale) ||
				    (delta_scale < 0 && toplevel->scale < toplevel->target_scale)) {
					toplevel->scale = toplevel->target_scale;
				}
				done = 0;
			}
			
			if (done) {
				toplevel->animating = 0;
				// Clear state flags when animation completes
				if (toplevel->minimizing) {
					toplevel->minimizing = 0;
					wlr_scene_node_set_enabled(&toplevel->scene_tree->node, false);
				}
				if (toplevel->restoring) {
					toplevel->restoring = 0;
				}
			}
		}
		// Update shadow rect to follow window
		if (toplevel->shadow_rect) {
			struct wlr_box geo_box;
			wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
			int shadow_offset = 12;
			// int shadow_radius = 24;
			int shadow_x = geo_box.x - shadow_offset;
			int shadow_y = geo_box.y - shadow_offset;
			int shadow_w = geo_box.width + 2 * shadow_offset;
			int shadow_h = geo_box.height + 2 * shadow_offset;
			wlr_scene_node_set_position(&toplevel->shadow_rect->node, shadow_x, shadow_y);
			wlr_scene_rect_set_size(toplevel->shadow_rect, shadow_w, shadow_h);
		}
	}

	struct wlr_scene_output *scene_output = wlr_scene_get_scene_output(
		scene, output->wlr_output);

	/* Render the scene if needed and commit the output */
	wlr_scene_output_commit(scene_output, NULL);

	struct timespec now;
	clock_gettime(CLOCK_MONOTONIC, &now);
	wlr_scene_output_send_frame_done(scene_output, &now);
}

void output_request_state(struct wl_listener *listener, void *data) {
	/* This function is called when the backend requests a new state for
	 * the output. For example, Wayland and X11 backends request a new mode
	 * when the output window is resized. */
	struct onatu_output *output = wl_container_of(listener, output, request_state);
	const struct wlr_output_event_request_state *event = data;
	wlr_output_commit_state(output->wlr_output, event->state);
}

void output_destroy(struct wl_listener *listener, void *data) {
	struct onatu_output *output = wl_container_of(listener, output, destroy);
	struct onatu_server *server = output->server;

	// Get the remaining output (if any)
	struct onatu_output *other_output = NULL;
	struct onatu_output *tmp;
	wl_list_for_each(tmp, &server->outputs, link) {
		if (tmp != output) {
			other_output = tmp;
			break;
		}
	}

	if (other_output) {
		// For all windows on this output, migrate them to the other output
		struct onatu_toplevel *toplevel;
		wl_list_for_each(toplevel, &server->toplevels, link) {
			struct wlr_box geo_box;
			wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
			double win_cx = toplevel->scene_tree->node.x + geo_box.x + geo_box.width/2.0;
			double win_cy = toplevel->scene_tree->node.y + geo_box.y + geo_box.height/2.0;
			struct wlr_output *cur_output = wlr_output_layout_output_at(server->output_layout, win_cx, win_cy);
			if (cur_output == output->wlr_output) {
				// Migrate to the center of the other output
				struct wlr_box other_box;
				wlr_output_layout_get_box(server->output_layout, other_output->wlr_output, &other_box);
				wlr_scene_node_set_position(&toplevel->scene_tree->node,
					other_box.x + (other_box.width - geo_box.width)/2,
					other_box.y + (other_box.height - geo_box.height)/2);
				if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node,
					other_box.x + (other_box.width - geo_box.width)/2,
					other_box.y + (other_box.height - geo_box.height)/2);
			}
		}
	}

	wl_list_remove(&output->frame.link);
	wl_list_remove(&output->request_state.link);
	wl_list_remove(&output->destroy.link);
	wl_list_remove(&output->link);
	free(output);
}

void server_new_output(struct wl_listener *listener, void *data) {
    struct onatu_server *server = wl_container_of(listener, server, new_output);
    struct wlr_output *wlr_output = data;

    wlr_log(WLR_INFO, "[output] New output: %s, make: %s, model: %s, phys: %dx%dmm", wlr_output->name, wlr_output->make, wlr_output->model, wlr_output->phys_width, wlr_output->phys_height);

    wlr_output_init_render(wlr_output, server->allocator, server->renderer);

    struct wlr_output_state state;
    wlr_output_state_init(&state);
    wlr_output_state_set_enabled(&state, true);

    struct output_layout_config *layout = find_output_layout(wlr_output->name);
    struct wlr_output_mode *mode = NULL;
    if (layout) {
        wl_list_for_each(mode, &wlr_output->modes, link) {
            if (mode->width == layout->width && mode->height == layout->height &&
                (layout->refresh == 0 || mode->refresh == layout->refresh * 1000)) {
                break;
            }
        }
        if (mode) {
            wlr_output_state_set_mode(&state, mode);
        }
    } else {
        mode = wlr_output_preferred_mode(wlr_output);
        if (mode) {
            wlr_output_state_set_mode(&state, mode);
        }
    }

    wlr_output_commit_state(wlr_output, &state);
    wlr_output_state_finish(&state);

    struct onatu_output *output = calloc(1, sizeof(*output));
    output->wlr_output = wlr_output;
    output->server = server;

    output->frame.notify = output_frame;
    wl_signal_add(&wlr_output->events.frame, &output->frame);
    output->request_state.notify = output_request_state;
    wl_signal_add(&wlr_output->events.request_state, &output->request_state);
    output->destroy.notify = output_destroy;
    wl_signal_add(&wlr_output->events.destroy, &output->destroy);

    wl_list_insert(&server->outputs, &output->link);

    struct wlr_output_layout_output *l_output = wlr_output_layout_add(server->output_layout, wlr_output, layout ? layout->x : 0, layout ? layout->y : 0);
    struct wlr_scene_output *scene_output = wlr_scene_output_create(server->scene, wlr_output);
    wlr_scene_output_layout_add_output(server->scene_layout, l_output, scene_output);

    wlr_log(WLR_INFO, "[output] Output %s added at (%d,%d), mode: %dx%d@%dHz", wlr_output->name, layout ? layout->x : 0, layout ? layout->y : 0, mode ? mode->width : 0, mode ? mode->height : 0, mode ? mode->refresh/1000 : 0);
}

bool set_named_output_mode(const char *name, int width, int height, int refresh) {
    struct onatu_output *output;
    struct onatu_server *server = NULL;
    wl_list_for_each(output, &server->outputs, link) {
        if (strcmp(output->wlr_output->name, name) == 0) {
            return set_output_mode(output->wlr_output, width, height, refresh);
        }
    }
    return false;
} 