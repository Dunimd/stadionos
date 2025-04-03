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

#include "popup.h"

void xdg_popup_commit(struct wl_listener *listener, void *data) {
	struct Onatu_popup *popup = wl_container_of(listener, popup, commit);

	if (popup->xdg_popup->base->initial_commit) {
		wlr_xdg_surface_schedule_configure(popup->xdg_popup->base);
	}
}

void handle_popup_reposition(struct wl_listener *listener, void *data) {
    struct Onatu_popup *popup = wl_container_of(listener, popup, reposition);
    struct wlr_xdg_popup *wlr_popup = popup->xdg_popup;
    
    double sx, sy;
    wlr_xdg_popup_get_position(wlr_popup, &sx, &sy);
    wlr_scene_node_set_position(&popup->scene_tree->node, sx, sy);
}

void oxdg_popup_destroy(struct wl_listener *listener, void *data) {
    struct Onatu_popup *popup = wl_container_of(listener, popup, destroy);

    if (popup->scene_tree) {
        wlr_scene_node_destroy(&popup->scene_tree->node);
        popup->scene_tree = NULL;
    }

    wl_list_remove(&popup->commit.link);
    wl_list_remove(&popup->destroy.link);
    wl_list_remove(&popup->reposition.link);

    free(popup);
}