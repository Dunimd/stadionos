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

#ifndef LIBS_SERVER_H
#define LIBS_SERVER_H

#if __x86_64__
#include "./core/x86-64/wayland-server-core.h"
#include "./core/x86-64/wayland-server.h"
#include "./core/x86-64/wayland-util.h"
#elif __arm__
#include "./core/arm/wayland-server-core.h"
#include "./core/arm/wayland-server.h"
#include "./core/arm/wayland-util.h"
#endif

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <errno.h>

#include "../print.h"

struct Tswl {
    struct wl_display *display;
};

void Ssowl(struct Tswl *server);
void Sstwl(struct Tswl *server);
void Sevwl(struct Tswl *server);

#endif //LIBS_SERVER_H
