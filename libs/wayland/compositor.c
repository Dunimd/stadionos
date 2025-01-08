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

#include "../include/wayland/compositor.h"
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <EGL/egl.h>
#include <GLES2/gl2.h>

struct compositor {
    struct wl_display *display;
    struct wl_compositor *compositor;
    struct wl_surface *surface;
    EGLDisplay egl_display;
    EGLContext egl_context;
    EGLSurface egl_window_surface;
};

// 回调函数，处理全局对象的注册和注销
static void registry_handle_global(void *data, struct wl_registry *registry, uint32_t id, const char *interface, uint32_t version) {
    struct compositor *c = data;
    if (strcmp(interface, "wl_compositor") == 0) {
        c->compositor = wl_registry_bind(registry, id, &wl_compositor_interface, 1);
    }
}

static void registry_handle_global_remove(void *data, struct wl_registry *registry, uint32_t id) {
    // 可以在这里处理全局对象的注销事件
}

static const struct wl_registry_listener registry_listener = {
        .global = registry_handle_global,
        .global_remove = registry_handle_global_remove,
};

struct compositor *compositor_create() {
    struct compositor *c = malloc(sizeof(struct compositor));
    if (!c) {
        fprintf(stderr, "Failed to allocate compositor.\n");
        return NULL;
    }

    c->display = wl_display_connect(NULL);
    if (!c->display) {
        fprintf(stderr, "Failed to connect to Wayland display.\n");
        free(c);
        return NULL;
    }

    struct wl_registry *registry = wl_display_get_registry(c->display);
    wl_registry_add_listener(registry, &registry_listener, c);
    wl_display_roundtrip(c->display);

    if (!c->compositor) {
        fprintf(stderr, "Failed to bind wl_compositor.\n");
        wl_registry_destroy(registry);
        wl_display_disconnect(c->display);
        free(c);
        return NULL;
    }

    wl_registry_destroy(registry);

    c->surface = wl_compositor_create_surface(c->compositor);

    c->egl_display = eglGetDisplay((EGLNativeDisplayType)c->display);
    if (eglInitialize(c->egl_display, NULL, NULL) == EGL_FALSE) {
        fprintf(stderr, "Failed to initialize EGL.\n");
        wl_surface_destroy(c->surface);
        wl_display_disconnect(c->display);
        free(c);
        return NULL;
    }

    EGLint config_attribs[] = {
            EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
            EGL_RED_SIZE, 8,
            EGL_GREEN_SIZE, 8,
            EGL_BLUE_SIZE, 8,
            EGL_ALPHA_SIZE, 8,
            EGL_RENDERABLE_TYPE, EGL_OPENGL_ES2_BIT,
            EGL_NONE
    };

    EGLConfig egl_config;
    EGLint num_configs;
    if (eglChooseConfig(c->egl_display, config_attribs, &egl_config, 1, &num_configs) == EGL_FALSE) {
        fprintf(stderr, "Failed to choose EGL config.\n");
        eglTerminate(c->egl_display);
        wl_surface_destroy(c->surface);
        wl_display_disconnect(c->display);
        free(c);
        return NULL;
    }

    c->egl_window_surface = eglCreateWindowSurface(c->egl_display, egl_config, (EGLNativeWindowType)c->surface, NULL);
    if (c->egl_window_surface == EGL_NO_SURFACE) {
        fprintf(stderr, "Failed to create EGL window surface.\n");
        eglTerminate(c->egl_display);
        wl_surface_destroy(c->surface);
        wl_display_disconnect(c->display);
        free(c);
        return NULL;
    }

    EGLint context_attribs[] = {
            EGL_CONTEXT_CLIENT_VERSION, 2,
            EGL_NONE
    };
    c->egl_context = eglCreateContext(c->egl_display, egl_config, EGL_NO_CONTEXT, context_attribs);
    if (c->egl_context == EGL_NO_CONTEXT) {
        fprintf(stderr, "Failed to create EGL context.\n");
        eglDestroySurface(c->egl_display, c->egl_window_surface);
        eglTerminate(c->egl_display);
        wl_surface_destroy(c->surface);
        wl_display_disconnect(c->display);
        free(c);
        return NULL;
    }

    eglMakeCurrent(c->egl_display, c->egl_window_surface, c->egl_window_surface, c->egl_context);

    return c;
}

void compositor_run(struct compositor *c) {
    while (1) {
        compositor_render(c);
        wl_display_dispatch(c->display);
    }
}

void compositor_render(struct compositor *c) {
    glClearColor(0.2f, 0.4f, 0.6f, 1.0f);
    glClear(GL_COLOR_BUFFER_BIT);
    eglSwapBuffers(c->egl_display, c->egl_window_surface);
}

void compositor_destroy(struct compositor *c) {
    if (c) {
        eglMakeCurrent(c->egl_display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
        eglDestroySurface(c->egl_display, c->egl_window_surface);
        eglDestroyContext(c->egl_display, c->egl_context);
        eglTerminate(c->egl_display);
        wl_surface_destroy(c->surface);
        wl_display_disconnect(c->display);
        free(c);
    }
}

