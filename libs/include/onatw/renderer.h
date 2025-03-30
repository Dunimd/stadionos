/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

#ifndef LIBS_ONATW_RENDERER_H
#define LIBS_ONATW_RENDERER_H

#include <EGL/egl.h>
#include <GLES2/gl2.h>
#include <wayland-client.h>

typedef struct OnatwWidget OnatwWidget;

typedef struct {
    EGLDisplay Display;
    EGLConfig Config;
    EGLContext Context;
    EGLSurface Surface;
    int Width;
    int Height;
} OnatwRenderer;

OnatwRenderer* OnatwRendererCreate(struct wl_display* display, struct wl_surface* surface, int width, int height);
void OnatwRendererBeginFrame(OnatwRenderer* renderer);
void OnatwRendererEndFrame(OnatwRenderer* renderer);
void OnatwRendererDestroy(OnatwRenderer* renderer);

#endif //LIBS_ONATW_RENDERER_H