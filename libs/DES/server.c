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

#include "../include/DES.h"

void Sinitxs(TServer *server) {
    server->server_fd = socket(AF_INET, SOCK_STREAM, 0);
    if (server->server_fd < 0) {
        perror("Socket creation failed");
        exit(EXIT_FAILURE);
    }

    server->addr.sin_family = AF_INET;
    server->addr.sin_addr.s_addr = INADDR_ANY;
    server->addr.sin_port = htons(PORT);

    if (bind(server->server_fd, (struct sockaddr *)&server->addr, sizeof(server->addr)) < 0) {
        perror("Bind failed");
        close(server->server_fd);
        exit(EXIT_FAILURE);
    }

    if (listen(server->server_fd, 5) < 0) {
        perror("Listen failed");
        close(server->server_fd);
        exit(EXIT_FAILURE);
    }

    server->display = NULL;
    printf("Server is listening on port %d\n", PORT);
}

void Sclosexs(TServer *server) {
    close(server->server_fd);
    printf("Server closed\n");
}

void Dcreate_window(TClient *client) {
    client->display = XOpenDisplay(NULL);
    if (!client->display) {
        perror("XOpenDisplay failed");
        exit(EXIT_FAILURE);
    }

    int screen = DefaultScreen(client->display);
    client->window = XCreateSimpleWindow(client->display, RootWindow(client->display, screen),
                                         0, 0, 800, 600, 1,
                                         BlackPixel(client->display, screen),
                                         WhitePixel(client->display, screen));

    XMapWindow(client->display, client->window);
    XFlush(client->display);

    static int visualAttribs[] = {GLX_X_RENDERABLE, True,
                                  GLX_DRAWABLE_TYPE, GLX_WINDOW_BIT,
                                  GLX_RENDER_TYPE, GLX_RGBA_BIT,
                                  GLX_DOUBLEBUFFER, True,
                                  GLX_RED_SIZE, 8,
                                  GLX_GREEN_SIZE, 8,
                                  GLX_BLUE_SIZE, 8,
                                  GLX_ALPHA_SIZE, 8,
                                  None};
    int fbCount;
    GLXFBConfig *fbConfigs = glXChooseFBConfig(client->display, screen, visualAttribs, &fbCount);
    GLXFBConfig fbConfig = fbConfigs[0];
    client->glContext = glXCreateNewContext(client->display, fbConfig, GLX_RGBA_TYPE, 0, True);
    glXMakeCurrent(client->display, client->window, client->glContext);

    printf("OpenGL window created\n");
}

void Dclear_screen(TClient *client) {
    glClearColor(1.0, 1.0, 1.0, 1.0);
    glClear(GL_COLOR_BUFFER_BIT);
}

void Ddraw_rectangle(TClient *client, int x, int y, int width, int height) {
    glBegin(GL_QUADS);
    glColor3f(0.0, 0.0, 1.0); // 矩形颜色为蓝色
    glVertex2f(x, y);
    glVertex2f(x + width, y);
    glVertex2f(x + width, y + height);
    glVertex2f(x, y + height);
    glEnd();
    glXSwapBuffers(client->display, client->window);
}