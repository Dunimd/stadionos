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

#include <X11/Xlib.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/socket.h>
#include <arpa/inet.h>

#define PORT        8380
#define MAX_BUFFER  1024
#define MAX_WINDOWS 10

typedef struct {
    int width;
    int height;
    char name[50];
    char bg_color[20];
} TWindowCreateRequest;

typedef struct {
    int id;
    int width;
    int height;
    Window window;
    char name[50];
} TGraphicsWindow;

typedef struct {
    Display *display;
    int screen;
    int server_socket;
    int client_socket;
    TGraphicsWindow windows[MAX_WINDOWS];
    int window_count;
    int next_id;
    int is_running;
} TGraphicsServer;

TGraphicsServer* Sixserver();
int createWindow(TGraphicsServer* server, const TWindowCreateRequest* request);
void Ssdata(TGraphicsServer* server, const char* data);
void Ssxserver(TGraphicsServer* server);
void Saxc(TGraphicsServer* server);
void Scxs(TGraphicsServer* server);
void Ssxs(TGraphicsServer* server);
void SeventLoop(TGraphicsServer* server);

#endif //LIBS_DES_H
