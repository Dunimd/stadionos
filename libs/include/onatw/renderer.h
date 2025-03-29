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

#ifndef LIBS_ONATW_CONTEXT_H
#define LIBS_ONATW_CONTEXT_H

#include <GLES2/gl2.h>

struct OnatwEglContext {
    EGLDisplay display;
    EGLConfig config;
    EGLContext context;
};

struct OnatwEglContext *OnatwEglInit(struct wl_display *display, struct wl_surface *surface);
void   OnatwClear(float r, float g, float b, float a);
void   OnatwDrawRect(float x, float y, float w, float h, const float color[4]);

#endif //LIBS_ONATW_CONTEXT_H