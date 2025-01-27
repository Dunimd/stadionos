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

#include "config.h"
#include "compositor.h"

CompositorConfig *parse_config(const char *path) {
    FILE *fh = fopen(path, "r");
    if (!fh) {
        wlr_log(WLR_ERROR, "Failed to open config file: %s", path);
        return NULL;
    }

    yaml_parser_t parser;
    yaml_event_t event;
    CompositorConfig *config = calloc(1, sizeof(CompositorConfig));
    if (!config) {
        wlr_log(WLR_ERROR, "Failed to allocate memory for config");
        fclose(fh);
        return NULL;
    }

    if (!yaml_parser_initialize(&parser)) {
        wlr_log(WLR_ERROR, "Failed to initialize yaml parser");
        fclose(fh);
        free(config);
        return NULL;
    }
    yaml_parser_set_input_file(&parser, fh);

    int key = 0;
    bool parse_success = true;
    while (parse_success) {
        if (!yaml_parser_parse(&parser, &event)) {
            wlr_log(WLR_ERROR, "Failed to parse yaml event");
            parse_success = false;
            break;
        }

        if (event.type == YAML_SCALAR_EVENT) {
            if (!key) {
                // 只解析 background_image 字段
                if (strcmp((char*)event.data.scalar.value, "background_image") == 0) {
                    key = 1;
                }
            } else {
                // 检查 strdup 是否成功
                char *temp = strdup((char*)event.data.scalar.value);
                if (!temp) {
                    wlr_log(WLR_ERROR, "Failed to allocate memory for background_image");
                    parse_success = false;
                    break;
                }
                config->background_image = temp;
                key = 0;
                wlr_log(WLR_INFO, "Hello!"); // 只在成功解析到背景图片路径时输出
            }
        }

        if (event.type == YAML_STREAM_END_EVENT) {
            parse_success = false;
            break;
        }

        yaml_event_delete(&event);
    }

    yaml_event_delete(&event); // 确保最后一个事件被释放
    yaml_parser_delete(&parser);
    fclose(fh);

    if (!parse_success) {
        // 释放已经分配的内存
        free(config->background_image);
        free(config);
        return NULL;
    }

    return config;
}

void free_config(CompositorConfig *config) {
    if (config->background_image) free(config->background_image);
    free(config);
}
