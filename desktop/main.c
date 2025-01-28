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
#include <stdio.h>

static TCompositor *global_comp = NULL;

static void handle_signal(int sig) {
    if (global_comp) {
        wlr_log(WLR_INFO, "Received signal %d, exiting...", sig);
        wl_display_terminate(global_comp->display);
    }
}

int main(int argc, char *argv[]) {
    // 禁用输出缓冲，确保日志实时打印
    setvbuf(stdout, NULL, _IONBF, 0);
    setenv("WLR_LOGS", "debug", 1); // 强制启用所有调试日志

    // 检查用户权限
    if (getuid() == 0) {
        wlr_log(WLR_ERROR, "请勿以 root 用户运行！切换到普通用户。");
        return 1;
    }

    // 设置 XDG_RUNTIME_DIR
    if (getenv("XDG_RUNTIME_DIR") == NULL) {
        char runtime_dir[256];
        snprintf(runtime_dir, sizeof(runtime_dir), "/run/user/%d", getuid());
        if (mkdir(runtime_dir, 0700) == -1 && errno != EEXIST) {
            wlr_log(WLR_ERROR, "无法创建 XDG_RUNTIME_DIR: %s", strerror(errno));
            return 1;
        }
        setenv("XDG_RUNTIME_DIR", runtime_dir, 1);
        wlr_log(WLR_INFO, "自动设置 XDG_RUNTIME_DIR 为 %s", runtime_dir);
    }

    // 初始化日志系统
    wlr_log_init(WLR_DEBUG, NULL);
    wlr_log(WLR_INFO, "************************************启动 Onatu 合成器************************************");

    // 加载配置
    const char *config_path = "/home/mf2024/epochos/desktop/config.yaml";
    CompositorConfig *config = parse_config(config_path);
    if (!config) {
        wlr_log(WLR_INFO, "使用默认配置（无背景图片）");
        config = calloc(1, sizeof(CompositorConfig));
        if (!config) {
            wlr_log(WLR_ERROR, "无法分配默认配置内存");
            return 1;
        }
    }

    // 创建合成器实例
    TCompositor *comp = compositor_create();
    if (!comp) {
        wlr_log(WLR_ERROR, "无法创建合成器");
        free_config(config);
        return 1;
    }
    comp->config = config;

    // 初始化合成器
    if (compositor_init(comp) != 0) {
        wlr_log(WLR_ERROR, "合成器初始化失败");
        compositor_destroy(comp);
        return 1;
    }

    // 创建 Wayland Socket
    const char *socket = wl_display_add_socket_auto(comp->display);
    if (!socket) {
        wlr_log(WLR_ERROR, "无法创建 Wayland Socket: %s", strerror(errno));
        compositor_destroy(comp);
        return 1;
    }
    wlr_log(WLR_INFO, "Wayland Socket 已创建: %s", socket);

    // 注册信号处理
    signal(SIGINT, handle_signal);
    signal(SIGTERM, handle_signal);

    // 进入主事件循环
    wlr_log(WLR_INFO, "进入主事件循环...");
    wl_display_run(comp->display);

    // 清理资源
    compositor_destroy(comp);
    wlr_log(WLR_INFO, "合成器已关闭");
    return 0;
}