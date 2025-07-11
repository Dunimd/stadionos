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

#define TITLEBAR_HEIGHT 36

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

	wl_list_insert(&toplevel->server->desktops[toplevel->server->current_desktop], &toplevel->link);

	focus_toplevel(toplevel, toplevel->xdg_toplevel->base->surface);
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
	if (toplevel->xdg_toplevel->base->initial_commit) {
		/* When an xdg_surface performs an initial commit, the compositor must
		 * reply with a configure so the client can map the surface. tinywl
		 * configures the xdg_toplevel with 0,0 size to let the client pick the
		 * dimensions itself. */
		wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, 0, 0);
	}
	
	// Update border positions and sizes when window size changes
	struct wlr_box geo_box;
	wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
	
	if (geo_box.width > 0) {
		wlr_scene_rect_set_size(toplevel->titlebar_rect, geo_box.width, TITLEBAR_HEIGHT);
		wlr_scene_rect_set_size(toplevel->border_top, geo_box.width, toplevel->border_width);
		wlr_scene_rect_set_size(toplevel->border_bottom, geo_box.width, toplevel->border_width);
		wlr_scene_node_set_position(&toplevel->border_bottom->node, 0, geo_box.height);
		wlr_scene_rect_set_size(toplevel->border_left, toplevel->border_width, geo_box.height);
		wlr_scene_rect_set_size(toplevel->border_right, toplevel->border_width, geo_box.height);
		wlr_scene_node_set_position(&toplevel->border_right->node, geo_box.width, 0);
	}
	// 在 xdg_toplevel_commit 里，确保标题栏与内容区左右对齐
	if (geo_box.width > 0) {
		wlr_scene_node_set_position(&toplevel->titlebar_rect->node, 0, -TITLEBAR_HEIGHT);
		wlr_scene_rect_set_size(toplevel->titlebar_rect, geo_box.width, TITLEBAR_HEIGHT);
	}
	// 在 xdg_toplevel_commit 里，标题栏左右各多出1px
	if (geo_box.width > 0) {
		wlr_scene_node_set_position(&toplevel->titlebar_rect->node, -1, -TITLEBAR_HEIGHT);
		wlr_scene_rect_set_size(toplevel->titlebar_rect, geo_box.width + 2, TITLEBAR_HEIGHT);
	}
	struct wlr_output *main_output = NULL;
	struct onatu_server *server = toplevel->server;
	struct onatu_output *output;
	wl_list_for_each(output, &server->outputs, link) {
		main_output = output->wlr_output;
		break;
	}
	if (main_output) {
		struct wlr_box output_box;
		wlr_output_layout_get_box(server->output_layout, main_output, &output_box);
		int win_w = geo_box.width > 0 ? geo_box.width : 400;
		int win_h = geo_box.height > 0 ? geo_box.height : 300;
		int pos_x = output_box.x + (output_box.width - win_w) / 2;
		int pos_y = output_box.y + (output_box.height - win_h) / 2;
		wlr_scene_node_set_position(&toplevel->scene_tree->node, pos_x, pos_y);
	}
}

void xdg_toplevel_destroy_handler(struct wl_listener *listener, void *data) {
	/* Called when the xdg_toplevel is destroyed. */
	struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, destroy);

	wl_list_remove(&toplevel->map.link);
	wl_list_remove(&toplevel->unmap.link);
	wl_list_remove(&toplevel->commit.link);
	wl_list_remove(&toplevel->destroy.link);
	wl_list_remove(&toplevel->request_move.link);
	wl_list_remove(&toplevel->request_resize.link);
	wl_list_remove(&toplevel->request_maximize.link);
	wl_list_remove(&toplevel->request_fullscreen.link);
	wl_list_remove(&toplevel->ack_configure.link);

	if (toplevel->foreign_toplevel_handle) {
		wlr_foreign_toplevel_handle_v1_destroy(toplevel->foreign_toplevel_handle);
		toplevel->foreign_toplevel_handle = NULL;
	}

	// Clean up border resources (they will be automatically destroyed with scene_tree)
	toplevel->border_top = NULL;
	toplevel->border_bottom = NULL;
	toplevel->border_left = NULL;
	toplevel->border_right = NULL;
	toplevel->titlebar_rect = NULL;

	for (int i = 0; i < MAX_DESKTOPS; ++i) {
		if (toplevel->server->last_focused[i] == toplevel) {
			toplevel->server->last_focused[i] = NULL;
		}
	}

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
	struct onatu_server *server = toplevel->server;
	struct wlr_box geo_box;
	wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
	if (!toplevel->is_maximized) {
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
			wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, output_box.width, output_box.height);
		}
		toplevel->is_maximized = 1;
	} else {
		wlr_scene_node_set_position(&toplevel->scene_tree->node, toplevel->saved_scene_x, toplevel->saved_scene_y);
		wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, toplevel->saved_geometry.width, toplevel->saved_geometry.height);
		toplevel->is_maximized = 0;
	}
	wlr_xdg_surface_schedule_configure(toplevel->xdg_toplevel->base);
	wlr_foreign_toplevel_handle_v1_set_maximized(toplevel->foreign_toplevel_handle, toplevel->is_maximized);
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
			wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, output_box.width, output_box.height);
		}
		toplevel->is_fullscreen = 1;
	} else {
		wlr_scene_node_set_position(&toplevel->scene_tree->node, toplevel->saved_scene_x, toplevel->saved_scene_y);
		wlr_xdg_toplevel_set_size(toplevel->xdg_toplevel, toplevel->saved_geometry.width, toplevel->saved_geometry.height);
		toplevel->is_fullscreen = 0;
	}
	wlr_xdg_surface_schedule_configure(toplevel->xdg_toplevel->base);
	wlr_foreign_toplevel_handle_v1_set_fullscreen(toplevel->foreign_toplevel_handle, toplevel->is_fullscreen);
}

static void xdg_toplevel_request_minimize(struct wl_listener *listener, void *data) {
	struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, request_minimize);
	if (!toplevel->minimized) {
		toplevel->minimized = 1;
		wlr_scene_node_set_enabled(&toplevel->scene_tree->node, false);
	}
	wlr_foreign_toplevel_handle_v1_set_minimized(toplevel->foreign_toplevel_handle, toplevel->minimized);
}

void xdg_toplevel_ack_configure(struct wl_listener *listener, void *data) {
    struct onatu_toplevel *toplevel = wl_container_of(listener, toplevel, ack_configure);
    uint32_t serial = *(uint32_t *)data;
    toplevel->last_configure_serial = serial;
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

	// 设置白色边框，宽度为1px
	// 替换原有 blue_color 和 border_width
	float border_color[4] = {1.0f, 1.0f, 1.0f, 0.85f}; // 白色，85%不透明
	int border_width = 1;
	toplevel->border_width = border_width;
	// Top border
	if (toplevel->border_top) wlr_scene_node_destroy(&toplevel->border_top->node);
	toplevel->border_top = wlr_scene_rect_create(toplevel->scene_tree, 1, border_width, border_color);
	wlr_scene_node_set_position(&toplevel->border_top->node, 0, -border_width);
	// Bottom border  
	if (toplevel->border_bottom) wlr_scene_node_destroy(&toplevel->border_bottom->node);
	toplevel->border_bottom = wlr_scene_rect_create(toplevel->scene_tree, 1, border_width, border_color);
	wlr_scene_node_set_position(&toplevel->border_bottom->node, 0, 0);
	// Left border
	if (toplevel->border_left) wlr_scene_node_destroy(&toplevel->border_left->node);
	toplevel->border_left = wlr_scene_rect_create(toplevel->scene_tree, border_width, 1, border_color);
	wlr_scene_node_set_position(&toplevel->border_left->node, -border_width, 0);
	// Right border
	if (toplevel->border_right) wlr_scene_node_destroy(&toplevel->border_right->node);
	toplevel->border_right = wlr_scene_rect_create(toplevel->scene_tree, border_width, 1, border_color);
	wlr_scene_node_set_position(&toplevel->border_right->node, 0, 0);

	// 在 server_new_xdg_toplevel 创建窗口时，scene_tree 下添加标题栏节点
	// 标题栏高度
	// 创建标题栏rect
	float titlebar_bg[4] = {0.95f, 0.97f, 1.0f, 0.92f}; // Win11风格淡蓝白
	struct wlr_scene_rect *titlebar_rect = wlr_scene_rect_create(toplevel->scene_tree, 1, TITLEBAR_HEIGHT, titlebar_bg);
	wlr_scene_node_set_position(&titlebar_rect->node, 0, -TITLEBAR_HEIGHT);
	toplevel->titlebar_rect = titlebar_rect;
	// 标题栏圆角、阴影、渐变等可后续用自定义渲染节点实现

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
	const char *app_id = xdg_toplevel->app_id;
	if (app_id) {
		wlr_foreign_toplevel_handle_v1_set_app_id(toplevel->foreign_toplevel_handle, app_id);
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
		struct wlr_box geo_box = {0, 0, 400, 300};
		if (toplevel->xdg_toplevel && toplevel->xdg_toplevel->base) {
			wlr_xdg_surface_get_geometry(toplevel->xdg_toplevel->base, &geo_box);
		}
		int win_w = geo_box.width > 0 ? geo_box.width : 400;
		int win_h = geo_box.height > 0 ? geo_box.height : 300;
		int pos_x = output_box.x + (output_box.width - win_w) / 2;
		int pos_y = output_box.y + (output_box.height - win_h) / 2;
		wlr_scene_node_set_position(&toplevel->scene_tree->node, pos_x, pos_y);
	}
	wl_list_insert(&server->desktops[server->current_desktop], &toplevel->link);
} 