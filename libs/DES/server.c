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

    if (listen(server->server_fd, MAX_CLIENTS) < 0) {  
        perror("Listen failed");  
        close(server->server_fd);  
        exit(EXIT_FAILURE);  
    }  

    printf("Server is listening on port %d\n", PORT);  
}  

void Sclosexs(TServer *server) {  
    close(server->server_fd);  
    printf("Server closed\n");  
}  

void Dcreate_window(TClient *client, int x, int y, int width, int height) {  
    client->fb_fd = open("/dev/fb0", O_RDWR);  
    if (client->fb_fd == -1) {  
        perror("Error opening framebuffer device");  
        exit(EXIT_FAILURE);  
    }  

    if (ioctl(client->fb_fd, FBIOGET_VSCREENINFO, &client->vinfo)) {  
        perror("Error reading variable information");  
        close(client->fb_fd);  
        exit(EXIT_FAILURE);  
    }  

    int line_length = client->vinfo.xres_virtual * (client->vinfo.bits_per_pixel / 8);  

    client->fb_ptr = mmap(0, client->vinfo.yres_virtual * line_length, PROT_READ | PROT_WRITE, MAP_SHARED, client->fb_fd, 0);  
    if (client->fb_ptr == MAP_FAILED) {  
        perror("Error mapping framebuffer device to memory");  
        close(client->fb_fd);  
        exit(EXIT_FAILURE);  
    }  

    Dclear_window(client, x, y, width, height);  
 
    Ddraw_title_bar(client, "My Custom Window", x, y, width, 20);  
    printf("Custom window created at %d, %d with size %d x %d\n", x, y, width, height);  
}  

void Dclear_window(TClient *client, int x, int y, int width, int height) {  
    unsigned int color = 0x000000;
    for (int i = y; i < y + height; i++) {  
        for (int j = x; j < x + width; j++) {  
            int location = (i * client->vinfo.yres_virtual + j) * (client->vinfo.bits_per_pixel / 8);  
            *((unsigned int *)(client->fb_ptr + location)) = color;  
        }  
    }  
}  

void Ddraw_rectangle(TClient *client, int x, int y, int width, int height, unsigned int color) {  
    for (int i = y; i < y + height; i++) {  
        for (int j = x; j < x + width; j++) {  
            int location = (i * client->vinfo.yres_virtual + j) * (client->vinfo.bits_per_pixel / 8);  
            *((unsigned int *)(client->fb_ptr + location)) = color;  
        }  
    }  
}  

// Draw title bar  
void Ddraw_title_bar(TClient *client, const char* title, int x, int y, int width, int height) {  
    // Draw title bar background  
    Ddraw_rectangle(client, x, y, width, height, 0x333333); // Dark grey for title bar  

    // Print title (this is just a placeholder; real rendering would require font handling)  
    printf("Title: %s\n", title); // No library for font rendering is used here; just logging to console  
}  

// Close window function  
void Dclose_window(TClient *client) {  
    munmap(client->fb_ptr, client->vinfo.yres_virtual * client->vinfo.xres_virtual * (client->vinfo.bits_per_pixel / 8));  
    close(client->fb_fd);  
    printf("Window closed\n");  
}  