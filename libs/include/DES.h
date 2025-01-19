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
#include <string.h>
#include <unistd.h>
#include <arpa/inet.h>
#include <sys/socket.h>
#include <X11/Xlib.h>
#include <GL/gl.h>
#include <GL/glx.h>

#define PORT 8045
#define BUFFER_SIZE 1024

typedef struct {
    int server_fd;
    struct sockaddr_in addr;
    Display *display;
    Window window;
} TServer;

typedef struct {
    Display *display;
    Window window;
    GLXContext glContext;
} TClient;

void Sinitxs(TServer *server);
void Sclosexs(TServer *server);
void Dcreate_window(TClient *client);
void Ddraw_rectangle(TClient *client, int x, int y, int width, int height);
void Dclear_screen(TClient *client);

#endif //LIBS_DES_H
