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

#include "../include/onatw/renderer.h"

#include <stdlib.h>

static const EGLint configAttribs[] = {
    EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
    EGL_RED_SIZE, 8,
    EGL_GREEN_SIZE, 8,
    EGL_BLUE_SIZE, 8,
    EGL_ALPHA_SIZE, 8,
    EGL_RENDERABLE_TYPE, EGL_OPENGL_ES2_BIT,
    EGL_NONE
};

OnatwRenderer* OnatwRendererCreate(struct wl_display* display, struct wl_surface* surface, int width, int height) {
    OnatwRenderer* renderer = calloc(1, sizeof(OnatwRenderer));
    
    renderer->Display = eglGetDisplay((EGLNativeDisplayType)display);
    eglInitialize(renderer->Display, NULL, NULL);
    
    EGLint numConfigs;
    eglChooseConfig(renderer->Display, configAttribs, &renderer->Config, 1, &numConfigs);
    
    renderer->Context = eglCreateContext(renderer->Display, renderer->Config,
                                       EGL_NO_CONTEXT, (const EGLint[]){EGL_CONTEXT_CLIENT_VERSION, 2, EGL_NONE});
    
    renderer->Surface = eglCreateWindowSurface(renderer->Display, renderer->Config,
                                             (EGLNativeWindowType)surface, NULL);
    
    eglMakeCurrent(renderer->Display, renderer->Surface, renderer->Surface, renderer->Context);
    glViewport(0, 0, width, height);
    renderer->Width = width;
    renderer->Height = height;
    
    return renderer;
}

void OnatwRendererBeginFrame(OnatwRenderer* renderer) {
    glClearColor(0.1f, 0.1f, 0.1f, 1.0f);
    glClear(GL_COLOR_BUFFER_BIT);
}

void OnatwRendererEndFrame(OnatwRenderer* renderer) {
    eglSwapBuffers(renderer->Display, renderer->Surface);
}

void OnatwRendererDestroy(OnatwRenderer* renderer) {
    eglDestroySurface(renderer->Display, renderer->Surface);
    eglDestroyContext(renderer->Display, renderer->Context);
    eglTerminate(renderer->Display);
    free(renderer);
}
