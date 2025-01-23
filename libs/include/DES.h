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

#ifndef LIBS_DES_H
#define LIBS_DES_H

#include <stdio.h>
#include <stdlib.h>
#include <wlr/backend.h>  
#include <wlr/types/wlr_compositor.h>  
#include <wlr/types/wlr_output.h>  
#include <wlr/util/log.h>  
#include <wlr/backend/session.h>   
#include <wlr/types/wlr_input_device.h> 
#include <wayland-server.h>
#include <wlr/backend/drm.h>

struct compositor {  
    struct wlr_backend *backend;  
    struct wlr_compositor *compositor;  
    struct wl_display *display;
    struct wlr_session *session;
};

struct compositor* compositor_init();  
void compositor_run(struct compositor *comp);  
void compositor_destroy(struct compositor *comp);  

#endif //LIBS_DES_H