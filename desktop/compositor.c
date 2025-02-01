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
#include <stdlib.h>
#include <stdio.h>
#include <wlr/backend/session.h>
#include <wlr/render/allocator.h>
#include <wlr/backend/multi.h>
#include <wlr/backend/drm.h>
#include <wlr/backend/wayland.h>
#include <unistd.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <errno.h>
#include <string.h>
#include "output.h"

static void handle_new_output(struct wl_listener *listener, void *data);
static void handle_new_input(struct wl_listener *listener, void *data);

// 检查套接字文件是否已存在
static bool socket_exists(const char *path) {
    return access(path, F_OK) == 0;
}

// 动态生成唯一的套接字名称
static char *generate_unique_socket_name(const char *base_name) {
    const char *runtime_dir = getenv("XDG_RUNTIME_DIR");
    if (!runtime_dir) {
        fprintf(stderr, "XDG_RUNTIME_DIR is not set\n");
        return NULL;
    }

    char *socket_path = malloc(256);
    if (!socket_path) {
        fprintf(stderr, "Failed to allocate memory for socket path\n");
        return NULL;
    }

    int index = 0;
    while (1) {
        if (index == 0) {
            snprintf(socket_path, 256, "%s/%s", runtime_dir, base_name);
        } else {
            snprintf(socket_path, 256, "%s/%s-%d", runtime_dir, base_name, index);
        }

        if (!socket_exists(socket_path)) {
            return socket_path;
        }

        index++;
    }
}

void compositor_init(struct onatu_compositor *compositor) {
    compositor->display = wl_display_create();
    if (!compositor->display) {
        fprintf(stderr, "Failed to create Wayland display\n");
        exit(1);
    }

    // 强制使用 DRM 后端
    struct wlr_session *session = wlr_session_create(compositor->display);
    if (!session) {
        fprintf(stderr, "Failed to create DRM session\n");
        exit(1);
    }

    // 创建多后端
    compositor->backend = wlr_multi_backend_create(compositor->display);
    if (!compositor->backend) {
        fprintf(stderr, "Failed to create multi backend\n");
        exit(1);
    }

    // 添加 DRM 后端
    // 修改 wlr_drm_backend_create 函数调用，传入正确的参数
    struct wlr_backend *drm_backend = wlr_drm_backend_create(compositor->display, session, NULL, NULL);
    if (!drm_backend) {
        fprintf(stderr, "Failed to create DRM backend\n");
        exit(1);
    }
    wlr_multi_backend_add(compositor->backend, drm_backend);

    // 添加 Wayland 后端
    // 修改 wlr_wl_backend_create 函数调用，传入正确的参数
    struct wlr_backend *wayland_backend = wlr_wl_backend_create(compositor->display, NULL);
    if (!wayland_backend) {
        fprintf(stderr, "Failed to create Wayland backend\n");
        exit(1);
    }
    wlr_multi_backend_add(compositor->backend, wayland_backend);

    // 创建渲染器和分配器
    compositor->renderer = wlr_renderer_autocreate(compositor->backend);
    compositor->allocator = wlr_allocator_autocreate(compositor->backend, compositor->renderer);
    if (!compositor->renderer || !compositor->allocator) {
        fprintf(stderr, "Failed to create renderer or allocator\n");
        exit(1);
    }

    wlr_renderer_init_wl_display(compositor->renderer, compositor->display);

    // 初始化输入和输出列表
    wl_list_init(&compositor->keyboards);
    wl_list_init(&compositor->pointers);
    wl_list_init(&compositor->outputs);

    // 监听新输出和输入设备
    compositor->new_output.notify = handle_new_output;
    wl_signal_add(&compositor->backend->events.new_output, &compositor->new_output);

    compositor->new_input.notify = handle_new_input;
    wl_signal_add(&compositor->backend->events.new_input, &compositor->new_input);

    // 创建 seat
    compositor->seat = wlr_seat_create(compositor->display, "seat0");
}

int compositor_run(struct onatu_compositor *compositor) {
    if (!wlr_backend_start(compositor->backend)) {
        fprintf(stderr, "Failed to start backend\n");
        return 1;
    }

    // 动态生成唯一的套接字名称
    char *socket_path = generate_unique_socket_name("Onatu");
    if (!socket_path) {
        fprintf(stderr, "Failed to generate unique socket name\n");
        return 1;
    }

    // 设置 WAYLAND_DISPLAY 环境变量
    const char *socket_name = strrchr(socket_path, '/') + 1;
    if (setenv("WAYLAND_DISPLAY", socket_name, 1) != 0) {
        fprintf(stderr, "Failed to set WAYLAND_DISPLAY environment variable\n");
        free(socket_path);
        return 1;
    }

    // 删除已存在的套接字文件（确保安全）
    unlink(socket_path);

    // 创建 UNIX 域套接字
    int sockfd = socket(AF_UNIX, SOCK_STREAM, 0);
    if (sockfd < 0) {
        fprintf(stderr, "Failed to create socket: %s\n", strerror(errno));
        free(socket_path);
        return 1;
    }

    // 绑定套接字到文件路径
    struct sockaddr_un addr;
    memset(&addr, 0, sizeof(addr));
    addr.sun_family = AF_UNIX;
    strncpy(addr.sun_path, socket_path, sizeof(addr.sun_path) - 1);

    if (bind(sockfd, (struct sockaddr *)&addr, sizeof(addr)) < 0) {
        fprintf(stderr, "Failed to bind socket: %s\n", strerror(errno));
        close(sockfd);
        free(socket_path);
        return 1;
    }

    // 监听套接字
    if (listen(sockfd, 5) < 0) {
        fprintf(stderr, "Failed to listen on socket: %s\n", strerror(errno));
        close(sockfd);
        free(socket_path);
        return 1;
    }

    // 将套接字添加到 Wayland 显示服务器
    if (wl_display_add_socket_fd(compositor->display, sockfd) < 0) {
        fprintf(stderr, "Failed to add socket to Wayland display\n");
        close(sockfd);
        free(socket_path);
        return 1;
    }

    printf("Onatu is running on WAYLAND_DISPLAY=%s\n", socket_name);
    wl_display_run(compositor->display);

    // 关闭套接字并释放内存
    close(sockfd);
    free(socket_path);
    return 0;
}

void compositor_destroy(struct onatu_compositor *compositor) {
    // 清理输出
    struct onatu_output *output, *tmp_output;
    wl_list_for_each_safe(output, tmp_output, &compositor->outputs, link) {
        wl_list_remove(&output->link);
        free(output);
    }

    // 清理其他资源
    wlr_backend_destroy(compositor->backend);
    wl_display_destroy(compositor->display);
}

static void handle_new_output(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_output);
    struct wlr_output *wlr_output = data;

    // 创建并初始化输出
    struct onatu_output *output = calloc(1, sizeof(struct onatu_output));
    if (!output) {
        fprintf(stderr, "Failed to allocate output\n");
        return;
    }

    output_init(output, wlr_output, compositor->allocator, compositor->renderer);
    output->compositor = compositor;

    // 将输出添加到列表
    wl_list_insert(&compositor->outputs, &output->link);
}

static void handle_new_input(struct wl_listener *listener, void *data) {
    struct onatu_compositor *compositor = wl_container_of(listener, compositor, new_input);
    struct wlr_input_device *device = data;

    switch (device->type) {
    case WLR_INPUT_DEVICE_KEYBOARD:
        keyboard_add(compositor, device);
        break;
    case WLR_INPUT_DEVICE_POINTER:
        pointer_add(compositor, device);
        break;
    default:
        break;
    }
}