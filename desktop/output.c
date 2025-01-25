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

static void on_frame(struct wl_listener *listener, void *data) {
    Output *out = wl_container_of(listener, out, frame);
    struct wlr_output *wlr_output = out->wlr_output;

    // 正确传递参数（state 和 timer 设为 NULL，buffer_age 可选）
    struct wlr_render_pass *pass = wlr_output_begin_render_pass(
        wlr_output,
        NULL,    // state（使用当前输出状态）
        NULL,    // buffer_age（不需要缓冲区年龄信息）
        NULL     // timer（不需要渲染计时）
    );

    if (!pass) return;

    // 绘制背景
    wlr_render_pass_add_rect(pass, &(struct wlr_render_rect_options){
        .box = {0, 0, wlr_output->width, wlr_output->height},
        .color = {0.2f, 0.2f, 0.4f, 1.0f}
    });

    wlr_render_pass_submit(pass);
}

static void on_destroy(struct wl_listener *listener, void *data) {
    Output *out = wl_container_of(listener, out, destroy);
    output_deinit(out);
}

void output_init(Output *out, struct wlr_output *wlr_out, Compositor *comp) {
    out->wlr_output = wlr_out;
    
    // 初始化输出渲染
    if (!wlr_output_init_render(wlr_out, comp->allocator, comp->renderer)) {
        wlr_log(WLR_ERROR, "无法初始化输出渲染");
        return;
    }

    // 绑定事件监听
    out->frame.notify = on_frame;
    wl_signal_add(&wlr_out->events.frame, &out->frame);
    
    out->destroy.notify = on_destroy;
    wl_signal_add(&wlr_out->events.destroy, &out->destroy);

    // 配置输出模式
    struct wlr_output_mode *mode = wlr_output_preferred_mode(wlr_out);
    if (mode) {
        wlr_output_set_mode(wlr_out, mode);
        wlr_output_enable(wlr_out, true);
        if (!wlr_output_commit(wlr_out)) {
            wlr_log(WLR_ERROR, "提交输出配置失败");
        }
    }

    // 添加到布局
    wlr_output_layout_add_auto(comp->output_layout, wlr_out);
}

void output_deinit(Output *out) {
    if (!out) return;
    wl_list_remove(&out->frame.link);
    wl_list_remove(&out->destroy.link);
    free(out);
}