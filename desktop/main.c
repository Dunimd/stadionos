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

#include "compositor.h"

static void handle_new_output(struct wl_listener *listener, void *data) {
    Compositor *comp = wl_container_of(listener, comp, new_output);
    struct wlr_output *output = data;
    Output *out = malloc(sizeof(Output));
    output_init(out, output, comp);
}

int main(int argc, char *argv[]) {
    wlr_log_init(WLR_DEBUG, NULL);

    Compositor *comp = compositor_create();
    if (!comp) return 1;

    // 绑定输出监听器
    struct wl_listener output_listener = {.notify = handle_new_output};
    wl_signal_add(&comp->backend->events.new_output, &output_listener);

    // 启动服务
    const char *socket = wl_display_add_socket_auto(comp->display);
    if (!wlr_backend_start(comp->backend)) {
        compositor_destroy(comp);
        return 1;
    }

    wlr_log(WLR_INFO, "Running on WAYLAND_DISPLAY=%s", socket);
    wl_display_run(comp->display);

    compositor_destroy(comp);
    return 0;
}