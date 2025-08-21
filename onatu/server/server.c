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

static void show_snap_overlay(struct onatu_server *server);
static void hide_snap_overlay(struct onatu_server *server);

void arrange_tiled_layout(struct onatu_server *server) {
    int count = 0;
    struct onatu_toplevel *toplevel;
    wl_list_for_each(toplevel, &server->desktops[server->current_desktop], link) {
        if (!toplevel->destroyed) count++;
    }
    if (count == 0) return;

    int output_count = 0;
    struct onatu_output *output;
    wl_list_for_each(output, &server->outputs, link) {
        output_count++;
    }
    if (output_count == 0) return;

    int base = count / output_count;
    int extra = count % output_count;
    int win_index = 0;
    struct onatu_toplevel *windows[count];
    wl_list_for_each(toplevel, &server->desktops[server->current_desktop], link) {
        if (!toplevel->destroyed) {
            windows[win_index++] = toplevel;
        }
    }

    win_index = 0;
    wl_list_for_each(output, &server->outputs, link) {
        struct wlr_box box;
        wlr_output_layout_get_box(server->output_layout, output->wlr_output, &box);
        int n = base + (extra > 0 ? 1 : 0);
        if (extra > 0) extra--;
        if (n == 0) continue;
        int cols = (n > 1) ? 2 : 1;
        int rows = (n + 1) / 2;
        for (int i = 0; i < n; ++i) {
            struct onatu_toplevel *toplevel = windows[win_index++];
            int x = box.x + (i % cols) * (box.width / cols);
            int y = box.y + (i / cols) * (box.height / rows);
            int w = box.width / cols;
            int h = box.height / rows;
        wlr_scene_node_set_position(&toplevel->scene_tree->node, x, y);
        if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, x, y);
        wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, w, h);
        }
    }
}

void arrange_float_layout(struct onatu_server *server) {
    int x = 100, y = 100;
    int step = 40;
    struct onatu_toplevel *toplevel;
    wl_list_for_each(toplevel, &server->desktops[server->current_desktop], link) {
        if (toplevel->destroyed) continue;
        wlr_scene_node_set_enabled(&toplevel->scene_tree->node, true);
        wlr_scene_node_set_position(&toplevel->scene_tree->node, x, y);
        if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, x, y);
        wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, 800, 600);
        x += step; y += step;
    }
}

void arrange_monocle_layout(struct onatu_server *server) {
    struct onatu_toplevel *toplevel;
    int first = 1;
    struct wlr_box box = {0, 0, 1920, 1080};
    wl_list_for_each(toplevel, &server->desktops[server->current_desktop], link) {
        if (toplevel->destroyed) continue;
        if (first) {
            wlr_scene_node_set_enabled(&toplevel->scene_tree->node, true);
            wlr_scene_node_set_position(&toplevel->scene_tree->node, box.x, box.y);
            if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, box.x, box.y);
            wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, box.width, box.height);
            first = 0;
        } else {
            wlr_scene_node_set_enabled(&toplevel->scene_tree->node, false);
        }
    }
}

void move_toplevel_to_desktop(struct onatu_server *server, struct onatu_toplevel *toplevel, int target_desktop) {
    if (target_desktop < 0 || target_desktop >= MAX_DESKTOPS) return;
    if (wl_list_empty(&server->desktops[target_desktop])) {
        // nothing to do
    }
    wl_list_remove(&toplevel->link);
    wl_list_insert(&server->desktops[target_desktop], &toplevel->link);
    if (target_desktop != server->current_desktop) {
        wlr_scene_node_set_enabled(&toplevel->scene_tree->node, false);
    } else {
        wlr_scene_node_set_enabled(&toplevel->scene_tree->node, true);
        focus_toplevel(toplevel, toplevel->xdg_toplevel->base->surface);
    }
}

void switch_desktop(struct onatu_server *server, int new_desktop) {
    if (new_desktop == server->current_desktop) return;
    struct onatu_toplevel *toplevel;
    struct wlr_surface *focused_surface = server->seat->keyboard_state.focused_surface;
    wl_list_for_each(toplevel, &server->desktops[server->current_desktop], link) {
        // Skip destroyed toplevels
        if (toplevel->destroyed) {
            continue;
        }
        if (toplevel->xdg_toplevel->base->surface == focused_surface) {
            server->last_focused[server->current_desktop] = toplevel;
            break;
        }
    }
    wl_list_for_each(toplevel, &server->desktops[server->current_desktop], link) {
        // Skip destroyed toplevels
        if (toplevel->destroyed) {
            continue;
        }
        wlr_scene_node_set_enabled(&toplevel->scene_tree->node, false);
    }
    wl_list_for_each(toplevel, &server->desktops[new_desktop], link) {
        // Skip destroyed toplevels
        if (toplevel->destroyed) {
            continue;
        }
        wlr_scene_node_set_enabled(&toplevel->scene_tree->node, true);
    }
    server->current_desktop = new_desktop;
    if (server->layout == LAYOUT_TILE) {
        arrange_tiled_layout(server);
    }
    struct onatu_toplevel *last = server->last_focused[new_desktop];
    if (last && !last->destroyed) {
        focus_toplevel(last, last->xdg_toplevel->base->surface);
    } else {
        if (!wl_list_empty(&server->desktops[new_desktop])) {
            wl_list_for_each(toplevel, &server->desktops[new_desktop], link) {
                // Skip destroyed toplevels
                if (toplevel->destroyed) {
                    continue;
                }
                focus_toplevel(toplevel, toplevel->xdg_toplevel->base->surface);
                break;
            }
        }
	}
}

bool handle_keybinding(struct onatu_server *server, xkb_keysym_t sym) {
    static int snap_menu_active = 0;
	switch (sym) {
    case XKB_KEY_z:
        wlr_log(WLR_INFO, "[WIN+Z] Show snap layout menu");
        show_snap_overlay(server);
        snap_menu_active = 1;
		break;
    case XKB_KEY_1:
    case XKB_KEY_2:
    case XKB_KEY_3:
        if (snap_menu_active) {
            if (sym == XKB_KEY_1) {
                wlr_log(WLR_INFO, "[WIN+Z] 选择布局1: 平铺");
                server->layout = LAYOUT_TILE;
                arrange_tiled_layout(server);
            } else if (sym == XKB_KEY_2) {
                wlr_log(WLR_INFO, "[WIN+Z] 选择布局2: 浮动");
                server->layout = LAYOUT_FLOAT;
                arrange_float_layout(server);
            } else if (sym == XKB_KEY_3) {
                wlr_log(WLR_INFO, "[WIN+Z] 选择布局3: 单窗口全屏");
                server->layout = LAYOUT_MONOCLE;
                arrange_monocle_layout(server);
            }
            hide_snap_overlay(server);
            snap_menu_active = 0;
		break;
		} else {
            // 兼容 Alt+1/2/3 切换桌面
            switch_desktop(server, sym - XKB_KEY_1);
		break;
        }
	case XKB_KEY_F2:
        server->layout = LAYOUT_TILE;
			arrange_tiled_layout(server);
        break;
    case XKB_KEY_F3:
        server->layout = LAYOUT_FLOAT;
        arrange_float_layout(server);
        break;
    case XKB_KEY_F4:
        server->layout = LAYOUT_MONOCLE;
        arrange_monocle_layout(server);
        break;
    case XKB_KEY_Left:
        wlr_log(WLR_INFO, "[WIN+←] Snap window to left");
        snap_focused_window(server, 0);
        break;
    case XKB_KEY_Right:
        wlr_log(WLR_INFO, "[WIN+→] Snap window to right");
        snap_focused_window(server, 1);
        break;
    case XKB_KEY_Up:
        wlr_log(WLR_INFO, "[WIN+↑] Snap window to top");
        snap_focused_window(server, 2);
        break;
    case XKB_KEY_Down:
        wlr_log(WLR_INFO, "[WIN+↓] Snap window to bottom");
        snap_focused_window(server, 3);
		break;
	case XKB_KEY_F11:
        wlr_log(WLR_INFO, "[F11] Fullscreen focused window");
        fullscreen_focused_window(server);
		break;
    case XKB_KEY_r:
        // ALT+R 或 WIN+R 由上层组合键过滤后传入时，用于恢复一个最小化窗口（便于测试）
        wlr_log(WLR_INFO, "[Restore] Try restore one minimized window");
        restore_one_minimized(server);
        break;
    case XKB_KEY_4:
		switch_desktop(server, sym - XKB_KEY_1);
		break;
	default:
		return false;
	}
	return true;
}

void reset_cursor_mode(struct onatu_server *server) {
	/* Reset the cursor mode to passthrough. */
	server->cursor_mode = ONATU_CURSOR_PASSTHROUGH;
	server->grabbed_toplevel = NULL;
}

void process_cursor_move(struct onatu_server *server, uint32_t time) {
	/* Move the grabbed toplevel to the new position. */
	struct onatu_toplevel *toplevel = server->grabbed_toplevel;
	
	// Check if toplevel is destroyed
	if (!toplevel || toplevel->destroyed) {
		wlr_log(WLR_DEBUG, "process_cursor_move: toplevel is destroyed, resetting cursor mode");
		reset_cursor_mode(server);
		return;
	}
	
	int new_x = server->cursor->x - server->grab_x;
	int new_y = server->cursor->y - server->grab_y;
	
	// Apply window constraints
	constrain_window_position(server, toplevel, &new_x, &new_y);
	
	wlr_scene_node_set_position(&toplevel->scene_tree->node, new_x, new_y);
	if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, new_x, new_y);
}

void process_cursor_resize(struct onatu_server *server, uint32_t time) {
	/*
	 * Resizing the grabbed toplevel can be a little bit complicated, because we
	 * could be resizing from any corner or edge. This not only resizes the
	 * toplevel on one or two axes, but can also move the toplevel if you resize
	 * from the top or left edges (or top-left corner).
	 *
	 * Note that some shortcuts are taken here. In a more fleshed-out
	 * compositor, you'd wait for the client to prepare a buffer at the new
	 * size, then commit any movement that was prepared.
	 */
	struct onatu_toplevel *toplevel = server->grabbed_toplevel;
	
	// Check if toplevel is destroyed
	if (!toplevel || toplevel->destroyed) {
		wlr_log(WLR_DEBUG, "process_cursor_resize: toplevel is destroyed, resetting cursor mode");
		reset_cursor_mode(server);
		return;
	}
	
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

	struct wlr_box geo_box;
	wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
	
	// Calculate new position and size
	int new_x = new_left - geo_box.x;
	int new_y = new_top - geo_box.y;
	int new_width = new_right - new_left;
	int new_height = new_bottom - new_top;
	
	// Apply window constraints
	constrain_window_position(server, toplevel, &new_x, &new_y);
	constrain_window_size(server, toplevel, &new_width, &new_height);
	
	wlr_scene_node_set_position(&toplevel->scene_tree->node, new_x, new_y);
	if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, new_x, new_y);
	wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, new_width, new_height);
}

void process_cursor_motion(struct onatu_server *server, uint32_t time) {
	/* If the mode is non-passthrough, delegate to those functions. */
	if (server->cursor_mode == ONATU_CURSOR_MOVE) {
		process_cursor_move(server, time);
		return;
	} else if (server->cursor_mode == ONATU_CURSOR_RESIZE) {
		process_cursor_resize(server, time);
		return;
	}

	/* Otherwise, find the toplevel under the pointer and send the event along. */
	double sx, sy;
	struct wlr_seat *seat = server->seat;
	struct wlr_surface *surface = NULL;
	struct onatu_toplevel *toplevel = desktop_toplevel_at(server,
			server->cursor->x, server->cursor->y, &surface, &sx, &sy);
	
	// Check if the returned toplevel is destroyed
	if (toplevel && toplevel->destroyed) {
		wlr_log(WLR_DEBUG, "process_cursor_motion: ignoring destroyed toplevel");
		toplevel = NULL;
		surface = NULL;
	}
	
	if (!toplevel) {
		/* If there's no toplevel under the cursor, set the cursor image to a
		 * default. This is what makes the cursor image appear when you move it
		 * around the screen, not over any toplevels. */
		wlr_cursor_set_xcursor(server->cursor, server->cursor_mgr, "default");
	}
	if (surface) {
		/*
		 * Send pointer enter and motion events.
		 *
		 * The enter event gives the surface "pointer focus", which is distinct
		 * from keyboard focus. You get pointer focus by moving the pointer over
		 * a window.
		 *
		 * Note that wlroots will avoid sending duplicate enter/motion events if
		 * the surface has already has pointer focus or if the client is already
		 * aware of the coordinates passed.
		 */
		wlr_seat_pointer_notify_enter(seat, surface, sx, sy);
		wlr_seat_pointer_notify_motion(seat, time, sx, sy);
	} else {
		/* Clear pointer focus so future button events and such are not sent to
		 * the last client to have the cursor over it. */
		wlr_seat_pointer_clear_focus(seat);
	}
}

struct onatu_toplevel *desktop_toplevel_at(
		struct onatu_server *server, double lx, double ly,
		struct wlr_surface **surface, double *sx, double *sy) {
	/* This returns the topmost node in the scene at the given layout coords.
	 * We only care about surface nodes as we are specifically looking for a
	 * surface in the surface tree of a onatu_toplevel. */
	struct wlr_scene_node *node = wlr_scene_node_at(
		&server->scene->tree.node, lx, ly, sx, sy);
	if (node == NULL || node->type != WLR_SCENE_NODE_BUFFER) {
		return NULL;
	}
	struct wlr_scene_buffer *scene_buffer = wlr_scene_buffer_from_node(node);
	struct wlr_scene_surface *scene_surface =
		wlr_scene_surface_try_from_buffer(scene_buffer);
	if (!scene_surface) {
		return NULL;
	}

	*surface = scene_surface->surface;
	/* Find the node corresponding to the onatu_toplevel at the root of this
	 * surface tree, it is the only one for which we set the data field. */
	struct wlr_scene_tree *tree = node->parent;
	while (tree != NULL && tree->node.data == NULL) {
		tree = tree->node.parent;
	}
	return tree->node.data;
}

void begin_interactive(struct onatu_toplevel *toplevel,
		enum onatu_cursor_mode mode, uint32_t edges) {
	/* This function sets up an interactive move or resize operation, where the
	 * compositor stops propegating pointer events to clients and instead
	 * consumes them itself, to move or resize windows. */
	
	if (!toplevel || toplevel->destroyed || !toplevel->server || !toplevel->xdg_toplevel || 
	    !toplevel->xdg_toplevel->base || !toplevel->scene_tree) {
		wlr_log(WLR_ERROR, "begin_interactive: invalid toplevel structure");
		return;
	}
	
	struct onatu_server *server = toplevel->server;
	struct wlr_surface *focused_surface =
		server->seat->pointer_state.focused_surface;
	
	if (focused_surface != NULL) {
	if (toplevel->xdg_toplevel->base->surface !=
			wlr_surface_get_root_surface(focused_surface)) {
		/* Deny move/resize requests from unfocused clients. */
		return;
	}
	}
	
	server->grabbed_toplevel = toplevel;
	server->cursor_mode = mode;

	if (mode == ONATU_CURSOR_MOVE) {
		if (toplevel->is_maximized) {
			extern void restore_toplevel_from_maximize(struct onatu_toplevel *toplevel);
			restore_toplevel_from_maximize(toplevel);
		}
		server->grab_x = server->cursor->x - toplevel->scene_tree->node.x;
		server->grab_y = server->cursor->y - toplevel->scene_tree->node.y;
	} else {
		struct wlr_box geo_box;
		wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);

		double border_x = (toplevel->scene_tree->node.x + geo_box.x) +
			((edges & WLR_EDGE_RIGHT) ? geo_box.width : 0);
		double border_y = (toplevel->scene_tree->node.y + geo_box.y) +
			((edges & WLR_EDGE_BOTTOM) ? geo_box.height : 0);
		server->grab_x = server->cursor->x - border_x;
		server->grab_y = server->cursor->y - border_y;

		server->grab_geobox = geo_box;
		server->grab_geobox.x += toplevel->scene_tree->node.x;
		server->grab_geobox.y += toplevel->scene_tree->node.y;

		server->resize_edges = edges;
	}
}

void server_new_layer_surface(struct wl_listener *listener, void *data) {
	struct onatu_server *server = wl_container_of(listener, server, new_layer_surface);
	struct wlr_layer_surface_v1 *layer_surface = data;

	wlr_log(WLR_INFO, "New layer surface: namespace=%s layer=%d", layer_surface->namespace, layer_surface->pending.layer);

	// Here we simply map the layer surface to the scene root node. Layered management can be refined later.
	wlr_scene_layer_surface_v1_create(&server->scene->tree, layer_surface);
}

int server_init(struct onatu_server *server) {
	wlr_log(WLR_INFO, "server_init: starting initialization");
	
	/* The Wayland display is managed by libwayland. It handles accepting
	 * clients from the Unix socket, manging Wayland globals, and so on. */
	server->wl_display = wl_display_create();
	if (!server->wl_display) {
		wlr_log(WLR_ERROR, "server_init: failed to create wl_display");
		return 1;
	}
	wlr_log(WLR_INFO, "server_init: wl_display created successfully");
	
	/* The backend is a wlroots feature which abstracts the underlying input and
	 * output hardware. The autocreate option will choose the most suitable
	 * backend based on the current environment, such as opening an X11 window
	 * if an X11 server is running. */
	server->backend = wlr_backend_autocreate(wl_display_get_event_loop(server->wl_display), NULL);
	if (server->backend == NULL) {
		wlr_log(WLR_ERROR, "failed to create wlr_backend");
		return 1;
	}
	wlr_log(WLR_INFO, "server_init: backend created successfully");

	/* Autocreates a renderer, either Pixman, GLES2 or Vulkan for us. The user
	 * can also specify a renderer using the WLR_RENDERER env var.
	 * The renderer is responsible for defining the various pixel formats it
	 * supports for shared memory, this configures that for clients. */
	server->renderer = wlr_renderer_autocreate(server->backend);
	if (server->renderer == NULL) {
		wlr_log(WLR_ERROR, "failed to create wlr_renderer");
		return 1;
	}
	wlr_log(WLR_INFO, "server_init: renderer created successfully");

	wlr_renderer_init_wl_display(server->renderer, server->wl_display);

	/* Autocreates an allocator for us.
	 * The allocator is the bridge between the renderer and the backend. It
	 * handles the buffer creation, allowing wlroots to render onto the
	 * screen */
	server->allocator = wlr_allocator_autocreate(server->backend,
		server->renderer);
	if (server->allocator == NULL) {
		wlr_log(WLR_ERROR, "failed to create wlr_allocator");
		return 1;
	}
	wlr_log(WLR_INFO, "server_init: allocator created successfully");

	/* This creates some hands-off wlroots interfaces. The compositor is
	 * necessary for clients to allocate surfaces, the subcompositor allows to
	 * assign the role of subsurfaces to surfaces and the data device manager
	 * handles the clipboard. Each of these wlroots interfaces has room for you
	 * to dig your fingers in and play with their behavior if you want. Note that
	 * the clients cannot set the selection directly without compositor approval,
	 * see the handling of the request_set_selection event below.*/
	wlr_compositor_create(server->wl_display, 5, server->renderer);
	wlr_subcompositor_create(server->wl_display);
	wlr_data_device_manager_create(server->wl_display);
	wlr_log(WLR_INFO, "server_init: compositor interfaces created successfully");

	/* Creates an output layout, which a wlroots utility for working with an
	 * arrangement of screens in a physical layout. */
	server->output_layout = wlr_output_layout_create(server->wl_display);
	if (!server->output_layout) {
		wlr_log(WLR_ERROR, "server_init: failed to create output_layout");
		return 1;
	}
	wlr_log(WLR_INFO, "server_init: output_layout created successfully");

	/* Configure a listener to be notified when new outputs are available on the
	 * backend. */
	wl_list_init(&server->outputs);
	server->new_output.notify = server_new_output;
	wl_signal_add(&server->backend->events.new_output, &server->new_output);
	wlr_log(WLR_INFO, "server_init: output listener configured");

	/* Create a scene graph. This is a wlroots abstraction that handles all
	 * rendering and damage tracking. All the compositor author needs to do
	 * is add things that should be rendered to the scene graph at the proper
	 * positions and then call wlr_scene_output_commit() to render a frame if
	 * necessary.
	 */
	server->scene = wlr_scene_create();
	if (!server->scene) {
		wlr_log(WLR_ERROR, "server_init: failed to create scene");
		return 1;
	}
	server->scene_layout = wlr_scene_attach_output_layout(server->scene, server->output_layout);
	// Create snap overlay tree (invisible by default)
	server->snap_overlay = wlr_scene_tree_create(&server->scene->tree);
	server->snap_menu_visible = 0;
	for (int i = 0; i < 3; ++i) server->snap_rects[i] = NULL;
	wlr_log(WLR_INFO, "server_init: scene created successfully");

	/* Set up xdg-shell version 3. The xdg-shell is a Wayland protocol which is
	 * used for application windows. For more detail on shells, refer to
	 * https://drewdevault.com/2018/07/29/Wayland-shells.html.
	 */
	wl_list_init(&server->toplevels);
	wl_list_init(&server->minimized_toplevels);
	server->xdg_shell = wlr_xdg_shell_create(server->wl_display, 3);
	if (!server->xdg_shell) {
		wlr_log(WLR_ERROR, "server_init: failed to create xdg_shell");
		return 1;
	}
	server->new_xdg_toplevel.notify = server_new_xdg_toplevel;
	wl_signal_add(&server->xdg_shell->events.new_toplevel, &server->new_xdg_toplevel);
	server->new_xdg_popup.notify = server_new_xdg_popup;
	wl_signal_add(&server->xdg_shell->events.new_popup, &server->new_xdg_popup);
	wlr_log(WLR_INFO, "server_init: xdg_shell created successfully");

	/*
	 * Creates a cursor, which is a wlroots utility for tracking the cursor
	 * image shown on screen.
	 */
	server->cursor = wlr_cursor_create();
	if (!server->cursor) {
		wlr_log(WLR_ERROR, "server_init: failed to create cursor");
		return 1;
	}
	wlr_cursor_attach_output_layout(server->cursor, server->output_layout);
	wlr_log(WLR_INFO, "server_init: cursor created successfully");

	/* Creates an xcursor manager, another wlroots utility which loads up
	 * Xcursor themes to source cursor images from and makes sure that cursor
	 * images are available at all scale factors on the screen (necessary for
	 * HiDPI support). */
	server->cursor_mgr = wlr_xcursor_manager_create(NULL, 24);
	if (!server->cursor_mgr) {
		wlr_log(WLR_ERROR, "server_init: failed to create cursor_mgr");
		return 1;
	}
	wlr_log(WLR_INFO, "server_init: cursor_mgr created successfully");

	/*
	 * wlr_cursor *only* displays an image on screen. It does not move around
	 * when the pointer moves. However, we can attach input devices to it, and
	 * it will generate aggregate events for all of them. In these events, we
	 * can choose how we want to process them, forwarding them to clients and
	 * moving the cursor around. More detail on this process is described in
	 * https://drewdevault.com/2018/07/17/Input-handling-in-wlroots.html.
	 *
	 * And more comments are sprinkled throughout the notify functions above.
	 */
	server->cursor_mode = ONATU_CURSOR_PASSTHROUGH;
	server->cursor_motion.notify = server_cursor_motion;
	wl_signal_add(&server->cursor->events.motion, &server->cursor_motion);
	server->cursor_motion_absolute.notify = server_cursor_motion_absolute;
	wl_signal_add(&server->cursor->events.motion_absolute,
			&server->cursor_motion_absolute);
	server->cursor_button.notify = server_cursor_button;
	wl_signal_add(&server->cursor->events.button, &server->cursor_button);
	server->cursor_axis.notify = server_cursor_axis;
	wl_signal_add(&server->cursor->events.axis, &server->cursor_axis);
	server->cursor_frame.notify = server_cursor_frame;
	wl_signal_add(&server->cursor->events.frame, &server->cursor_frame);
	wlr_log(WLR_INFO, "server_init: cursor event listeners configured");

	/*
	 * Configures a seat, which is a single "seat" at which a user sits and
	 * operates the computer. This conceptually includes up to one keyboard,
	 * pointer, touch, and drawing tablet device. We also rig up a listener to
	 * let us know when new input devices are available on the backend.
	 */
	wl_list_init(&server->keyboards);
	server->new_input.notify = server_new_input;
	wl_signal_add(&server->backend->events.new_input, &server->new_input);
	server->seat = wlr_seat_create(server->wl_display, "seat0");
	if (!server->seat) {
		wlr_log(WLR_ERROR, "server_init: failed to create seat");
		return 1;
	}
	server->request_cursor.notify = seat_request_cursor;
	wl_signal_add(&server->seat->events.request_set_cursor,
			&server->request_cursor);
	server->request_set_selection.notify = seat_request_set_selection;
	wl_signal_add(&server->seat->events.request_set_selection,
			&server->request_set_selection);
	wlr_log(WLR_INFO, "server_init: seat created and configured successfully");

	/* Add a Unix socket to the Wayland display. */
	const char *socket = wl_display_add_socket_auto(server->wl_display);
	if (!socket) {
		wlr_backend_destroy(server->backend);
		return 1;
	}
	wlr_log(WLR_INFO, "server_init: wayland socket created: %s", socket);

	/* Start the backend. This will enumerate outputs and inputs, become the DRM
	 * master, etc */
	if (!wlr_backend_start(server->backend)) {
		wlr_backend_destroy(server->backend);
		wl_display_destroy(server->wl_display);
		return 1;
	}
	wlr_log(WLR_INFO, "server_init: backend started successfully");

	/* Register the layer-shell protocol */
	server->layer_shell = wlr_layer_shell_v1_create(server->wl_display, 3);
	server->new_layer_surface.notify = server_new_layer_surface;
	wl_signal_add(&server->layer_shell->events.new_surface, &server->new_layer_surface);
	wlr_log(WLR_INFO, "server_init: layer_shell created successfully");

	// Register pointer-constraints/relative-pointer protocols
	server->pointer_constraints = wlr_pointer_constraints_v1_create(server->wl_display);
	if (!server->pointer_constraints) {
		wlr_log(WLR_ERROR, "server_init: failed to create pointer_constraints");
	} else {
		wlr_log(WLR_INFO, "server_init: pointer_constraints created successfully");
	}
	server->relative_pointer_manager = wlr_relative_pointer_manager_v1_create(server->wl_display);
	if (!server->relative_pointer_manager) {
		wlr_log(WLR_ERROR, "server_init: failed to create relative_pointer_manager");
	} else {
		wlr_log(WLR_INFO, "server_init: relative_pointer_manager created successfully");
	}

	// Create foreign-toplevel-management protocol object
	server->foreign_toplevel_manager = wlr_foreign_toplevel_manager_v1_create(server->wl_display);
	if (!server->foreign_toplevel_manager) {
		wlr_log(WLR_ERROR, "server_init: failed to create foreign_toplevel_manager");
	} else {
		wlr_log(WLR_INFO, "server_init: foreign_toplevel_manager created successfully");
	}

	// Create output-management protocol object
	server->output_manager_v1 = wlr_output_manager_v1_create(server->wl_display);
	if (!server->output_manager_v1) {
		wlr_log(WLR_ERROR, "server_init: failed to create output_manager_v1");
	} else {
		wlr_log(WLR_INFO, "server_init: output_manager_v1 created successfully");
	}

	server->xdg_decoration_mgr = wlr_xdg_decoration_manager_v1_create(server->wl_display);
	if (!server->xdg_decoration_mgr) {
		wlr_log(WLR_ERROR, "server_init: failed to create xdg_decoration_mgr");
	} else {
		wlr_log(WLR_INFO, "server_init: xdg_decoration_mgr created successfully");
	}

	server->text_input_mgr = wlr_text_input_manager_v3_create(server->wl_display);

	server->new_text_input.notify = server_new_text_input;
	wl_signal_add(&server->text_input_mgr->events.text_input, &server->new_text_input);
	wlr_log(WLR_INFO, "server_init: text_input_mgr created successfully");

	server->input_method_mgr = wlr_input_method_manager_v2_create(server->wl_display);

	server->new_input_method.notify = server_new_input_method;
	wl_signal_add(&server->input_method_mgr->events.input_method, &server->new_input_method);
	wlr_log(WLR_INFO, "server_init: input_method_mgr created successfully");

	server->virtual_keyboard_mgr = wlr_virtual_keyboard_manager_v1_create(server->wl_display);
	if (!server->virtual_keyboard_mgr) {
		wlr_log(WLR_ERROR, "server_init: failed to create virtual_keyboard_mgr");
	} else {
		wlr_log(WLR_INFO, "server_init: virtual_keyboard_mgr created successfully");
	}

	server->xdg_activation = wlr_xdg_activation_v1_create(server->wl_display);
	if (!server->xdg_activation) {
		wlr_log(WLR_ERROR, "server_init: failed to create xdg_activation");
	} else {
		wlr_log(WLR_INFO, "server_init: xdg_activation created successfully");
	}

	server->export_dmabuf_mgr = wlr_export_dmabuf_manager_v1_create(server->wl_display);
	if (!server->export_dmabuf_mgr) {
		wlr_log(WLR_ERROR, "server_init: failed to create export_dmabuf_mgr");
	} else {
		wlr_log(WLR_INFO, "server_init: export_dmabuf_mgr created successfully");
	}

	wlr_log(WLR_INFO, "server_init: about to create xdg_foreign_v2");
	wlr_log(WLR_INFO, "server_init: wl_display pointer: %p", (void*)server->wl_display);
	
	server->xdg_foreign_registry = wlr_xdg_foreign_registry_create(server->wl_display);
	if (!server->xdg_foreign_registry) {
		wlr_log(WLR_ERROR, "server_init: failed to create xdg_foreign_registry");
		return 1;
	}
	wlr_log(WLR_INFO, "server_init: xdg_foreign_registry created successfully");
	
	server->xdg_foreign_v2 = wlr_xdg_foreign_v2_create(server->wl_display, server->xdg_foreign_registry);
	wlr_log(WLR_INFO, "server_init: xdg_foreign_v2_create returned: %p", (void*)server->xdg_foreign_v2);
	if (!server->xdg_foreign_v2) {
		wlr_log(WLR_ERROR, "server_init: failed to create xdg_foreign_v2");
		return 1;
	}
	wlr_log(WLR_INFO, "server_init: xdg_foreign_v2 created successfully");

	// 创建 idle-inhibit-v1 协议对象
	server->idle_inhibit_mgr = wlr_idle_inhibit_v1_create(server->wl_display);
	wlr_log(WLR_INFO, "server_init: idle_inhibit_mgr created successfully");
	wl_list_init(&server->inhibitors);
	server->new_inhibitor.notify = server_new_inhibitor;
	wl_signal_add(&server->idle_inhibit_mgr->events.new_inhibitor, &server->new_inhibitor);

	server->keyboard_shortcuts_inhibit_mgr = wlr_keyboard_shortcuts_inhibit_v1_create(server->wl_display);
	wlr_log(WLR_INFO, "server_init: keyboard_shortcuts_inhibit_mgr created successfully");

	server->presentation_time = wlr_presentation_create(server->wl_display, server->backend);
	if (!server->presentation_time) {
		wlr_log(WLR_ERROR, "server_init: failed to create presentation_time");
	} else {
		wlr_log(WLR_INFO, "server_init: presentation_time created successfully");
	}

	server->viewporter = wlr_viewporter_create(server->wl_display);
	if (!server->viewporter) {
		wlr_log(WLR_ERROR, "server_init: failed to create viewporter");
	} else {
		wlr_log(WLR_INFO, "server_init: viewporter created successfully");
	}

	server->primary_selection_mgr = wlr_primary_selection_v1_device_manager_create(server->wl_display);
	if (!server->primary_selection_mgr) {
		wlr_log(WLR_ERROR, "server_init: failed to create primary_selection_mgr");
	} else {
		wlr_log(WLR_INFO, "server_init: primary_selection_mgr created successfully");
	}

	server->fractional_scale_mgr = wlr_fractional_scale_manager_v1_create(server->wl_display, 1);
	if (!server->fractional_scale_mgr) {
		wlr_log(WLR_ERROR, "server_init: failed to create fractional_scale_mgr");
	} else {
		wlr_log(WLR_INFO, "server_init: fractional_scale_mgr created successfully");
	}

	server->pointer_gestures_mgr = wlr_pointer_gestures_v1_create(server->wl_display);
	wlr_log(WLR_INFO, "server_init: pointer_gestures_mgr created successfully");

	server->single_pixel_buffer_mgr = wlr_single_pixel_buffer_manager_v1_create(server->wl_display);
	if (!server->single_pixel_buffer_mgr) {
		wlr_log(WLR_ERROR, "server_init: failed to create single_pixel_buffer_mgr");
	} else {
		wlr_log(WLR_INFO, "server_init: single_pixel_buffer_mgr created successfully");
	}

	server->gamma_control_mgr = wlr_gamma_control_manager_v1_create(server->wl_display);
	if (!server->gamma_control_mgr) {
		wlr_log(WLR_ERROR, "server_init: failed to create gamma_control_mgr");
	} else {
		wlr_log(WLR_INFO, "server_init: gamma_control_mgr created successfully");
	}

	server->screencopy_mgr = wlr_screencopy_manager_v1_create(server->wl_display);
	if (!server->screencopy_mgr) {
		wlr_log(WLR_ERROR, "server_init: failed to create screencopy_mgr");
	} else {
		wlr_log(WLR_INFO, "server_init: screencopy_mgr created successfully");
	}

	server->data_control_mgr = wlr_data_control_manager_v1_create(server->wl_display);
	if (!server->data_control_mgr) {
		wlr_log(WLR_ERROR, "server_init: failed to create data_control_mgr");
	} else {
		wlr_log(WLR_INFO, "server_init: data_control_mgr created successfully");
	}

	server->output_power_manager_v1 = wlr_output_power_manager_v1_create(server->wl_display);
	if (!server->output_power_manager_v1) {
		wlr_log(WLR_ERROR, "server_init: failed to create output_power_manager_v1");
	} else {
		wlr_log(WLR_INFO, "server_init: output_power_manager_v1 created successfully");
	}

	wlr_log(WLR_INFO, "server_init: initialization completed successfully");
	return 0;
}

void server_new_xdg_decoration(struct wl_listener *listener, void *data) {
    struct onatu_server *server = wl_container_of(listener, server, new_xdg_decoration);
    struct wlr_xdg_toplevel_decoration_v1 *decoration = data;
    wlr_xdg_toplevel_decoration_v1_set_mode(decoration, WLR_XDG_TOPLEVEL_DECORATION_V1_MODE_SERVER_SIDE);
}

static struct wlr_text_input_v3 *g_active_text_input = NULL;
static struct wlr_input_method_v2 *g_active_input_method = NULL;

static void handle_text_input_commit(struct wl_listener *listener, void *data) {
    struct wlr_text_input_v3 *text_input = data;
    g_active_text_input = text_input;
}

static void handle_input_method_commit(struct wl_listener *listener, void *data) {
    struct wlr_input_method_v2 *input_method = data;
    g_active_input_method = input_method;
}

static void handle_text_input_destroy(struct wl_listener *listener, void *data) {
    struct wlr_text_input_v3 *text_input = data;
    if (g_active_text_input == text_input) {
        g_active_text_input = NULL;
    }
}

static void handle_input_method_destroy(struct wl_listener *listener, void *data) {
    struct wlr_input_method_v2 *input_method = data;
    if (g_active_input_method == input_method) {
        g_active_input_method = NULL;
    }
}

void server_new_text_input(struct wl_listener *listener, void *data) {
    struct onatu_server *server = wl_container_of(listener, server, new_text_input);
    struct wlr_text_input_v3 *text_input = data;
    wlr_log(WLR_INFO, "New text input v3 client connected");

    static struct wl_listener commit_listener;
    commit_listener.notify = handle_text_input_commit;
    wl_signal_add(&text_input->events.commit, &commit_listener);

    static struct wl_listener destroy_listener;
    destroy_listener.notify = handle_text_input_destroy;
    wl_signal_add(&text_input->events.destroy, &destroy_listener);
}

void server_new_input_method(struct wl_listener *listener, void *data) {
    struct onatu_server *server = wl_container_of(listener, server, new_input_method);
    struct wlr_input_method_v2 *input_method = data;
    wlr_log(WLR_INFO, "New input method v2 connected");

    static struct wl_listener commit_listener;
    commit_listener.notify = handle_input_method_commit;
    wl_signal_add(&input_method->events.commit, &commit_listener);

    static struct wl_listener destroy_listener;
    destroy_listener.notify = handle_input_method_destroy;
    wl_signal_add(&input_method->events.destroy, &destroy_listener);
}

void server_new_virtual_keyboard(struct wl_listener *listener, void *data) {
    struct onatu_server *server = wl_container_of(listener, server, new_virtual_keyboard);
    struct wlr_virtual_keyboard_v1 *keyboard = data;
    
    wlr_log(WLR_INFO, "New virtual keyboard connected");

    wlr_seat_set_keyboard(server->seat, &keyboard->keyboard);
}

void server_new_export_dmabuf(struct wl_listener *listener, void *data) {
    struct onatu_server *server = wl_container_of(listener, server, new_export_dmabuf);
    (void)data;
    
    wlr_log(WLR_INFO, "New export dmabuf client connected");
}

void inhibitor_destroy(struct wl_listener *listener, void *data) {
    struct onatu_inhibitor *inhibitor = wl_container_of(listener, inhibitor, destroy);
    wl_list_remove(&inhibitor->link);
    wl_list_remove(&inhibitor->destroy.link);
    free(inhibitor);
}

void server_new_inhibitor(struct wl_listener *listener, void *data) {
    struct onatu_server *server = wl_container_of(listener, server, new_inhibitor);
    struct wlr_idle_inhibitor_v1 *wlr_inhibitor = data;

    struct onatu_inhibitor *inhibitor = calloc(1, sizeof(struct onatu_inhibitor));
    inhibitor->wlr_inhibitor = wlr_inhibitor;
    inhibitor->destroy.notify = inhibitor_destroy;
    wl_signal_add(&wlr_inhibitor->events.destroy, &inhibitor->destroy);

    wl_list_insert(&server->inhibitors, &inhibitor->link);

    wlr_log(WLR_INFO, "New idle inhibitor created: %p", wlr_inhibitor);
}

bool is_idle_inhibited(struct onatu_server *server) {
    return !wl_list_empty(&server->inhibitors);
}

void server_finish(struct onatu_server *server) {
	/* Once wl_display_run returns, we destroy all clients then shut down the
	 * server. */
	wl_display_destroy_clients(server->wl_display);
	wlr_scene_node_destroy(&server->scene->tree.node);
	wlr_xcursor_manager_destroy(server->cursor_mgr);
	wlr_cursor_destroy(server->cursor);
	wlr_allocator_destroy(server->allocator);
	wlr_renderer_destroy(server->renderer);
	wlr_backend_destroy(server->backend);
	wl_display_destroy(server->wl_display);
} 

void focus_toplevel(struct onatu_toplevel *toplevel, struct wlr_surface *surface) {
    /* Note: this function only deals with keyboard focus. */
    if (toplevel == NULL || toplevel->minimized || toplevel->destroyed) {
        return;
    }
    struct onatu_server *server = toplevel->server;
    struct wlr_seat *seat = server->seat;
    struct wlr_surface *prev_surface = seat->keyboard_state.focused_surface;
    if (prev_surface == surface) {
        /* Don't re-focus an already focused surface. */
        return;
    }
    if (prev_surface) {
        struct wlr_xdg_toplevel *prev_toplevel =
            wlr_xdg_toplevel_try_from_wlr_surface(prev_surface);
        if (prev_toplevel != NULL) {
            wlr_xdg_toplevel_set_activated(prev_toplevel, false);
        }
    }
    struct wlr_keyboard *keyboard = wlr_seat_get_keyboard(seat);
    /* Move the toplevel to the front */
    wlr_scene_node_raise_to_top(&toplevel->scene_tree->node);
    if (toplevel->decoration_tree) wlr_scene_node_raise_to_top(&toplevel->decoration_tree->node);
    /* Activate the new surface */
    wlr_xdg_toplevel_set_activated(toplevel->xdg_toplevel, true);

    // Animation: fade in + scale up on focus (Windows 11 style)
    toplevel->opacity = 0.7f;
    toplevel->animating = 1;
    toplevel->target_opacity = 1.0f;
    toplevel->animation_speed = 0.08f;
    toplevel->scale = 0.96f;
    toplevel->target_scale = 1.0f;
    toplevel->scale_speed = 0.05f;

    if (keyboard != NULL) {
        wlr_seat_keyboard_notify_enter(seat, toplevel->xdg_toplevel->base->surface,
            keyboard->keycodes, keyboard->num_keycodes, &keyboard->modifiers);
    }
} 

// Window constraint functions implementation
struct wlr_box get_usable_output_area(struct onatu_server *server, struct wlr_output *output) {
	struct wlr_box output_box;
	wlr_output_layout_get_box(server->output_layout, output, &output_box);
	
	// Reserve some space for panels/status bars (optional)
	// For now, we use the full output area
	return output_box;
}

void constrain_window_position(struct onatu_server *server, struct onatu_toplevel *toplevel, int *x, int *y) {
	if (!toplevel || toplevel->destroyed || !toplevel->xdg_toplevel || !toplevel->xdg_toplevel->base) {
		return;
	}
	
	struct wlr_box geo_box;
	wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
	
	// Find the output that contains the window center
	double win_cx = *x + geo_box.x + geo_box.width / 2.0;
	double win_cy = *y + geo_box.y + geo_box.height / 2.0;
	struct wlr_output *output = wlr_output_layout_output_at(server->output_layout, win_cx, win_cy);
	
	if (!output) {
		// If no output found, use the first available output
		struct onatu_output *onatu_output;
		wl_list_for_each(onatu_output, &server->outputs, link) {
			output = onatu_output->wlr_output;
			break;
		}
		if (!output) {
			return; // No outputs available
		}
	}
	
	struct wlr_box usable_area = get_usable_output_area(server, output);
	
	// Calculate minimum and maximum allowed positions
	int min_x = usable_area.x;
	int min_y = usable_area.y;
	int max_x = usable_area.x + usable_area.width - geo_box.width;
	int max_y = usable_area.y + usable_area.height - geo_box.height;
	
	// Ensure window has at least some visible area
	int min_visible_width = 100;
	int min_visible_height = 50;
	
	if (geo_box.width > min_visible_width) {
		max_x = usable_area.x + usable_area.width - min_visible_width;
	}
	if (geo_box.height > min_visible_height) {
		max_y = usable_area.y + usable_area.height - min_visible_height;
	}
	
	// Apply constraints
	if (*x < min_x) *x = min_x;
	if (*y < min_y) *y = min_y;
	if (*x > max_x) *x = max_x;
	if (*y > max_y) *y = max_y;
}

void constrain_window_size(struct onatu_server *server, struct onatu_toplevel *toplevel, int *width, int *height) {
	if (!toplevel || toplevel->destroyed || !toplevel->xdg_toplevel || !toplevel->xdg_toplevel->base) {
		return;
	}
	
	struct wlr_box geo_box;
	wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
	
	// Find the output that contains the window center
	double win_cx = toplevel->scene_tree->node.x + geo_box.x + geo_box.width / 2.0;
	double win_cy = toplevel->scene_tree->node.y + geo_box.y + geo_box.height / 2.0;
	struct wlr_output *output = wlr_output_layout_output_at(server->output_layout, win_cx, win_cy);
	
	if (!output) {
		// If no output found, use the first available output
		struct onatu_output *onatu_output;
		wl_list_for_each(onatu_output, &server->outputs, link) {
			output = onatu_output->wlr_output;
			break;
		}
		if (!output) {
			return; // No outputs available
		}
	}
	
	struct wlr_box usable_area = get_usable_output_area(server, output);
	
	// Calculate available space for the window
	int available_width = usable_area.width;
	int available_height = usable_area.height;
	
	// Set minimum and maximum size constraints
	int min_width = 100;
	int min_height = 50;
	int max_width = available_width;
	int max_height = available_height;
	
	// Apply constraints
	if (*width < min_width) *width = min_width;
	if (*height < min_height) *height = min_height;
	if (*width > max_width) *width = max_width;
	if (*height > max_height) *height = max_height;
} 

void snap_focused_window(struct onatu_server *server, int direction) {
    // direction: 0=left, 1=right, 2=top, 3=bottom
    struct wlr_surface *focused_surface = server->seat->keyboard_state.focused_surface;
    if (!focused_surface) return;
    struct onatu_toplevel *toplevel = NULL;
    wl_list_for_each(toplevel, &server->desktops[server->current_desktop], link) {
        if (!toplevel->destroyed && toplevel->xdg_toplevel->base->surface == focused_surface) {
            break;
        }
    }
    if (!toplevel || toplevel->destroyed) return;
    struct wlr_box box = get_usable_output_area(server, wlr_output_layout_output_at(server->output_layout, toplevel->scene_tree->node.x, toplevel->scene_tree->node.y));
    int x = box.x, y = box.y, w = box.width, h = box.height;
    switch (direction) {
        case 0: // left
            w /= 2;
            break;
        case 1: // right
            x += w/2; w /= 2;
            break;
        case 2: // top
            h /= 2;
            break;
        case 3: // bottom
            y += h/2; h /= 2;
            break;
    }
    wlr_scene_node_set_position(&toplevel->scene_tree->node, x, y);
    if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, x, y);
    wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, w, h);
}

void fullscreen_focused_window(struct onatu_server *server) {
    struct wlr_surface *focused_surface = server->seat->keyboard_state.focused_surface;
    if (!focused_surface) return;
    struct onatu_toplevel *toplevel = NULL;
    wl_list_for_each(toplevel, &server->desktops[server->current_desktop], link) {
        if (!toplevel->destroyed && toplevel->xdg_toplevel->base->surface == focused_surface) {
            break;
        }
    }
    if (!toplevel || toplevel->destroyed) return;
    struct wlr_box box = get_usable_output_area(server, wlr_output_layout_output_at(server->output_layout, toplevel->scene_tree->node.x, toplevel->scene_tree->node.y));
    wlr_scene_node_set_position(&toplevel->scene_tree->node, box.x, box.y);
    if (toplevel->decoration_tree) wlr_scene_node_set_position(&toplevel->decoration_tree->node, box.x, box.y);
    wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, box.width, box.height);
} 

static void show_snap_overlay(struct onatu_server *server) {
    struct onatu_output *out;
    if (wl_list_empty(&server->outputs)) return;
    out = wl_container_of(server->outputs.next, out, link);
    struct wlr_box box;
    wlr_output_layout_get_box(server->output_layout, out->wlr_output, &box);
    float bg_dim[4] = {0.1f, 0.1f, 0.1f, 0.25f};
    float sel[4] = {0.2f, 0.6f, 1.0f, 0.35f};
    // Clear previous
    for (int i = 0; i < 3; ++i) {
        if (server->snap_rects[i]) {
            wlr_scene_node_destroy(&server->snap_rects[i]->node);
            server->snap_rects[i] = NULL;
        }
    }
    // Background dim
    struct wlr_scene_rect *dim = wlr_scene_rect_create(server->snap_overlay, box.width, box.height, bg_dim);
    wlr_scene_node_set_position(&dim->node, box.x, box.y);
    // Three options: left-half, right-half, full
    int pad = 10;
    int w = (box.width - pad*4) / 3;
    int h = box.height - pad*2;
    for (int i = 0; i < 3; ++i) {
        server->snap_rects[i] = wlr_scene_rect_create(server->snap_overlay, w, h, sel);
        int rx = box.x + pad + i*(w+pad);
        int ry = box.y + pad;
        wlr_scene_node_set_position(&server->snap_rects[i]->node, rx, ry);
    }
    wlr_scene_node_set_enabled(&server->snap_overlay->node, true);
    server->snap_menu_visible = 1;
}

static void hide_snap_overlay(struct onatu_server *server) {
    if (!server->snap_menu_visible) return;
    wlr_scene_node_set_enabled(&server->snap_overlay->node, false);
    for (int i = 0; i < 3; ++i) {
        if (server->snap_rects[i]) {
            wlr_scene_node_destroy(&server->snap_rects[i]->node);
            server->snap_rects[i] = NULL;
        }
    }
    server->snap_menu_visible = 0;
} 

void restore_one_minimized(struct onatu_server *server) {
    if (wl_list_empty(&server->minimized_toplevels)) {
        wlr_log(WLR_INFO, "No minimized window to restore");
        return;
    }
    struct onatu_toplevel *minimized = wl_container_of(server->minimized_toplevels.next, minimized, link);
    if (minimized && minimized->minimized && !minimized->destroyed) {
        wlr_log(WLR_INFO, "Restoring minimized window via restore_one_minimized");
        restore_toplevel(minimized);
    }
} 