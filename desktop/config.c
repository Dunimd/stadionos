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
    if (!fh) return NULL;

    yaml_parser_t parser;
    yaml_event_t event;
    CompositorConfig *config = calloc(1, sizeof(CompositorConfig));

    if (!yaml_parser_initialize(&parser)) {
        fclose(fh);
        return NULL;
    }
    yaml_parser_set_input_file(&parser, fh);

    int key = 0;
    while (1) {
        if (!yaml_parser_parse(&parser, &event)) break;
        if (event.type == YAML_SCALAR_EVENT) {
            if (!key) {
                // 只解析 background_image 字段
                if (strcmp((char*)event.data.scalar.value, "background_image") == 0) {
                    key = 1;
                }
            } else {
                config->background_image = strdup((char*)event.data.scalar.value);
                key = 0;
            }
        }
        yaml_event_delete(&event);
        if (event.type == YAML_STREAM_END_EVENT) break;
    }

    yaml_parser_delete(&parser);
    fclose(fh);
    return config;
}

void free_config(CompositorConfig *config) {
    if (config->background_image) free(config->background_image);
    free(config);
}
