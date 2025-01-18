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

TGraphicsServer* Sixserver() {
    TGraphicsServer* server = (TGraphicsServer*)malloc(sizeof(TGraphicsServer));
    if (!server) {
        perror("Failed to allocate memory for server");
        exit(EXIT_FAILURE);
    }

    server->display = XOpenDisplay(NULL);
    if (!server->display) {
        fprintf(stderr, "Cannot open display\n");
        exit(EXIT_FAILURE);
    }

    server->screen = DefaultScreen(server->display);

    server->server_socket = socket(AF_INET, SOCK_STREAM, 0);
    if (server->server_socket == -1) {
        perror("Could not create socket");
        exit(EXIT_FAILURE);
    }

    int opt = 1;
    if (setsockopt(server->server_socket, SOL_SOCKET, SO_REUSEADDR | SO_REUSEPORT, &opt, sizeof(opt))) {
        perror("setsockopt");
        exit(EXIT_FAILURE);
    }

    struct sockaddr_in server_addr;
    server_addr.sin_family = AF_INET;
    server_addr.sin_addr.s_addr = INADDR_ANY;
    server_addr.sin_port = htons(PORT);

    if (bind(server->server_socket, (struct sockaddr*)&server_addr, sizeof(server_addr)) < 0) {
        perror("Bind failed");
        exit(EXIT_FAILURE);
    }

    server->is_running = 1;
    server->window_count = 0;
    server->next_id = 0;
    return server;
}

int createWindow(TGraphicsServer* server, const TWindowCreateRequest* request) {
    if (server->window_count >= MAX_WINDOWS) {
        fprintf(stderr, "Maximum window limit reached.\n");
        return -1;
    }

    int window_id = server->next_id++;

    server->windows[window_id].id = window_id;
    server->windows[window_id].width = request->width;
    server->windows[window_id].height = request->height;

    server->windows[window_id].window = XCreateSimpleWindow(
            server->display,
            RootWindow(server->display, server->screen),
            0, 0, request->width, request->height, 1,
            BlackPixel(server->display, server->screen),
            WhitePixel(server->display, server->screen)
    );

    if (!server->windows[window_id].window) {
        fprintf(stderr, "Failed to create window\n");
        return -1;
    }

    XSetWindowBackground(server->display, server->windows[window_id].window, WhitePixel(server->display, server->screen)); // 设置背景色
    XSelectInput(server->display, server->windows[window_id].window,
                 ExposureMask | KeyPressMask | ButtonPressMask | ButtonReleaseMask | PointerMotionMask);
    XMapWindow(server->display, server->windows[window_id].window);

    server->window_count++;

    char windowInfo[100];
    snprintf(windowInfo, sizeof(windowInfo), "Window Created: ID %d, Size %d x %d, Name: %s", window_id, request->width, request->height, request->name);
    Ssdata(server, windowInfo);

    printf("%s\n", windowInfo);  // 输出窗口创建信息
    return window_id;
}

void Ssdata(TGraphicsServer* server, const char* data) {
    if (send(server->client_socket, data, strlen(data), 0) < 0) {
        perror("Failed to send data to client");
    }
}

void Ssxserver(TGraphicsServer* server) {
    listen(server->server_socket, 3);
    printf("Server listening on port %d...\n", PORT);
}

void Saxc(TGraphicsServer* server) {
    printf("Waiting for client connection...\n");
    struct sockaddr_in client_addr;
    socklen_t addr_len = sizeof(client_addr);

    server->client_socket = accept(server->server_socket, (struct sockaddr*)&client_addr, &addr_len);
    if (server->client_socket < 0) {
        perror("Client accept failed");
        exit(EXIT_FAILURE);
    }

    printf("Client connected: %d\n", server->client_socket);

    char buffer[MAX_BUFFER] = {0};
    int bytes = recv(server->client_socket, buffer, sizeof(buffer) - 1, 0);
    if (bytes > 0) {
        buffer[bytes] = '\0';
        printf("Received from client: %s\n", buffer);
    }
}

void Scxs(TGraphicsServer* server) {
    for (int i = 0; i < server->window_count; i++) {
        XDestroyWindow(server->display, server->windows[i].window);
    }
    if (server->client_socket > 0) {
        close(server->client_socket);
    }
    close(server->server_socket);
    XCloseDisplay(server->display);
    free(server);
    printf("Server shut down.\n");
}

void Ssxs(TGraphicsServer* server) {
    Scxs(server);
}

void SeventLoop(TGraphicsServer* server) {
    XEvent event;
    while (server->is_running) {
        XNextEvent(server->display, &event);
        switch (event.type) {
            case Expose:
                for (int i = 0; i < server->window_count; i++) {
                    if (event.xexpose.window == server->windows[i].window) {
                        XClearWindow(server->display, server->windows[i].window);
                        XDrawString(server->display, server->windows[i].window,
                                    DefaultGC(server->display, server->screen),
                                    10, 20, "Hello, World!", strlen("Hello, World!"));
                    }
                }
                break;
            case KeyPress:
                printf("Key pressed in window ID: %ld\n", event.xkey.window);
                break;
            case ButtonPress:
                printf("Mouse button pressed in window ID: %ld\n", event.xbutton.window);
                break;
            default:
                break;
        }
    }
}
