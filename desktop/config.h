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

#ifndef EPOCHOS_CONFIG_H
#define EPOCHOS_CONFIG_H

#include <yaml.h>

typedef struct {
    char *background_image;
} CompositorConfig;

CompositorConfig *parse_config(const char *path);
void free_config(CompositorConfig *config);

#endif //EPOCHOS_CONFIG_H