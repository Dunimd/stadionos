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
#define STB_IMAGE_IMPLEMENTATION
#include "./stb/stb_image.h"

void output_destroy(TOutput *output) {
    if (!output) return;

    wl_list_remove(&output->frame.link);
    if (output->scene_output) {
        wlr_scene_output_destroy(output->scene_output);
    }
    if (output->comp->output_layout && output->wlr_output) {
        wlr_output_layout_remove(output->comp->output_layout, output->wlr_output);
    }
    free(output);
}

static void output_frame_notify(struct wl_listener *listener, void *data) {
    TOutput *output = wl_container_of(listener, output, frame);
    struct wlr_output *wlr_output = output->wlr_output;
    struct wlr_renderer *renderer = output->comp->renderer;

    wlr_log(WLR_DEBUG, "Rendering frame for output: %s", wlr_output->name);

    if (!wlr_output_attach_render(wlr_output, NULL)) {
        wlr_log(WLR_ERROR, "Failed to attach render buffer");
        return;
    }

    wlr_renderer_begin(renderer, wlr_output->width, wlr_output->height);

    // 定义投影矩阵（单位矩阵）
    float projection[9] = {
            1.0f, 0.0f, 0.0f,
            0.0f, 1.0f, 0.0f,
            0.0f, 0.0f, 1.0f
    };

    // 清空背景为黑色
    wlr_renderer_clear(renderer, (float[]){0.0f, 0.0f, 0.0f, 1.0f});

    // 渲染背景纹理（如果存在）
    if (output->comp->background_tex) {
        wlr_log(WLR_DEBUG, "Rendering background texture");
        wlr_render_texture(renderer, output->comp->background_tex, projection, 0, 0, 1.0f);
    }

    wlr_renderer_end(renderer);

    if (!wlr_output_commit(wlr_output)) {
        wlr_log(WLR_ERROR, "Failed to commit output");
    } else {
        wlr_log(WLR_DEBUG, "Frame committed successfully");
    }
}

static void create_background(TCompositor *comp, struct wlr_output *output) {
    if (!comp->config || !comp->config->background_image) {
        // 默认白色背景
        struct wlr_scene_rect *bg = wlr_scene_rect_create(
                &comp->scene->tree,
                output->width,
                output->height,
                (float[]){1.0f, 1.0f, 1.0f, 1.0f}
        );
        wlr_scene_node_set_position(&bg->node, 0, 0);
        return;
    }

    // 加载背景图片
    int width, height, channels;
    unsigned char *data = stbi_load(comp->config->background_image, &width, &height, &channels, 4);
    if (!data) {
        wlr_log(WLR_ERROR, "Failed to load background: %s", comp->config->background_image);
        // 加载失败时，创建白色背景
        struct wlr_scene_rect *bg = wlr_scene_rect_create(
                &comp->scene->tree,
                output->width,
                output->height,
                (float[]){1.0f, 1.0f, 1.0f, 1.0f}
        );
        wlr_scene_node_set_position(&bg->node, 0, 0);
        return;
    }

    // 创建纹理
    struct wlr_texture *tex = wlr_texture_from_pixels(
            comp->renderer,
            WL_SHM_FORMAT_ARGB8888,
            width * 4,
            width,
            height,
            data
    );
    stbi_image_free(data);

    if (tex) {
        comp->background_tex = tex;
        wlr_log(WLR_INFO, "Background texture created");
    } else {
        wlr_log(WLR_ERROR, "Failed to create background texture");
        // 创建白色背景作为回退
        struct wlr_scene_rect *bg = wlr_scene_rect_create(
                &comp->scene->tree,
                output->width,
                output->height,
                (float[]){1.0f, 1.0f, 1.0f, 1.0f}
        );
        wlr_scene_node_set_position(&bg->node, 0, 0);
    }
}

void handle_new_output(struct wl_listener *listener, void *data) {
    TCompositor *comp = wl_container_of(listener, comp, new_output);
    struct wlr_output *wlr_output = data;

    TOutput *output = calloc(1, sizeof(TOutput));
    if (!output) {
        wlr_log(WLR_ERROR, "无法分配输出内存");
        return;
    }
    output->comp = comp;
    output->wlr_output = wlr_output;

    // 初始化输出渲染
    if (!wlr_output_init_render(wlr_output, comp->allocator, comp->renderer)) {
        wlr_log(WLR_ERROR, "无法初始化输出渲染");
        goto error;
    }

    // 启用输出并提交默认设置（适配 wlroots 0.17.1）
    wlr_output_enable(wlr_output, true);
    if (!wlr_output_commit(wlr_output)) {
        wlr_log(WLR_ERROR, "无法提交默认输出设置");
        goto error;
    }

    // 将输出添加到布局
    struct wlr_output_layout_output *layout_output = wlr_output_layout_add_auto(comp->output_layout, wlr_output);
    if (!layout_output) {
        wlr_log(WLR_ERROR, "无法将输出添加到布局");
        goto error;
    }

    // 创建场景输出
    output->scene_output = wlr_scene_output_create(comp->scene, wlr_output);
    wlr_scene_output_layout_add_output(comp->scene_layout, layout_output, output->scene_output);

    // 创建背景（适配配置）
    create_background(comp, wlr_output);

    // 监听帧事件
    wl_signal_add(&wlr_output->events.frame, &output->frame);
    output->frame.notify = output_frame_notify;

    // 将输出添加到链表
    wl_list_insert(&comp->outputs, &output->link);
    wlr_log(WLR_INFO, "新输出已添加: %s", wlr_output->name);
    return;

    error:
    output_destroy(output);
}
