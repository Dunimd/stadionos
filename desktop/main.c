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
#include <signal.h>
#include <sys/stat.h>

static Compositor *global_comp = NULL;

static void handle_signal(int sig) {
    if (global_comp) {
        wlr_log(WLR_INFO, "Received signal %d, exiting...", sig);
        wl_display_terminate(global_comp->display);
    }
}

int main(int argc, char *argv[]) {
    (void)argc;
    (void)argv;

    // 修复1：使用标准 XDG_RUNTIME_DIR 路径
    if (getenv("XDG_RUNTIME_DIR") == NULL) {
        char runtime_dir[256];
        snprintf(runtime_dir, sizeof(runtime_dir), "/run/user/%d", getuid());

        // 修复2：处理目录创建失败
        if (mkdir(runtime_dir, 0700) == -1 && errno != EEXIST) {
            wlr_log(WLR_ERROR, "Failed to create XDG_RUNTIME_DIR: %s", strerror(errno));
            return 1;
        }

        setenv("XDG_RUNTIME_DIR", runtime_dir, 1);
        wlr_log(WLR_INFO, "Auto-set XDG_RUNTIME_DIR to %s", runtime_dir);
    }

    // 修复3：二次检查环境变量
    const char *runtime_dir = getenv("XDG_RUNTIME_DIR");
    if (runtime_dir == NULL) {
        wlr_log(WLR_ERROR, "XDG_RUNTIME_DIR still not set after auto-config");
        return 1;
    }

    wlr_log_init(WLR_DEBUG, NULL);
    wlr_log(WLR_INFO, "Starting compositor...");

    Compositor *comp = compositor_create();
    if (!comp || compositor_init(comp) != 0) {
        wlr_log(WLR_ERROR, "Compositor initialization failed");
        compositor_destroy(comp);
        return 1;
    }

    const char *socket = wl_display_add_socket_auto(comp->display);
    if (!socket) {
        wlr_log(WLR_ERROR, "Failed to create Wayland socket (XDG_RUNTIME_DIR=%s)",
                runtime_dir); // 使用已检查的变量
        compositor_destroy(comp);
        return 1;
    }
    wlr_log(WLR_INFO, "Wayland socket: %s", socket);

    global_comp = comp;
    signal(SIGINT, handle_signal);
    signal(SIGTERM, handle_signal);

    wl_display_run(comp->display);
    compositor_destroy(comp);
    return 0;
}
