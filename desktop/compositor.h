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

#ifndef EPOCHOS_COMPOSITOR_H
#define EPOCHOS_COMPOSITOR_H

#include <stdlib.h>
#include <unistd.h>
#include <string.h>
#include <signal.h>
#include <libseat.h>
#include <sys/stat.h>
#include <wlr/backend.h>
#include <wlr/util/log.h>
#include <wayland-server.h>
#include <wlr/backend/drm.h>
#include <wlr/types/wlr_seat.h>
#include <wlr/backend/wayland.h>
#include <xkbcommon/xkbcommon.h>
#include <wlr/backend/session.h>
#include <wlr/types/wlr_scene.h>
#include <wlr/backend/headless.h>
#include <wlr/types/wlr_buffer.h>
#include <wlr/render/allocator.h>
#include <wlr/render/wlr_texture.h>
#include <linux/input-event-codes.h>
#include <wlr/types/wlr_xdg_shell.h>
#include <wlr/render/wlr_renderer.h>
#include <wlr/types/wlr_compositor.h>
#include <wlr/types/wlr_output_layout.h>

#include "config.h"

typedef struct {
    struct wl_display *display;
    struct wlr_backend *backend;
    struct wlr_allocator *allocator;
    struct wlr_renderer *renderer;
    struct wlr_scene *scene;
    struct wlr_output_layout *output_layout;
    struct wlr_scene_output_layout *scene_layout;
    struct wlr_xdg_shell *xdg_shell;
    struct wlr_session *session;
    struct wlr_seat *seat;

    struct wlr_keyboard *keyboard;
    struct wlr_input_device *keyboard_device;
    struct wl_listener keyboard_key;
    struct wl_listener keyboard_modifiers;

    struct wl_listener new_output;
    struct wl_listener new_input;

    struct wl_list outputs;
    CompositorConfig *config;  // 直接使用来自config.h的定义
    struct wlr_texture *background_tex;
} TCompositor;

typedef struct {
    struct wlr_output *wlr_output;
    TCompositor *comp;
    struct wlr_scene_output *scene_output;
    struct wl_listener frame;
    // NEW: 链表节点
    struct wl_list link;
} TOutput;

TCompositor* compositor_create();
int compositor_init(TCompositor *comp);
void compositor_destroy(TCompositor *comp);
void handle_new_output(struct wl_listener *listener, void *data);
void handle_new_input(struct wl_listener *listener, void *data);
// NEW: 输出销毁函数声明
void output_destroy(TOutput *output);

#endif //EPOCHOS_COMPOSITOR_H