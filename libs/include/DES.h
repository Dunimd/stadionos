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
#include <fcntl.h>  
#include <linux/fb.h>  
#include <sys/ioctl.h>  
#include <sys/mman.h>  
#include <arpa/inet.h> 

#define PORT 8045
#define MAX_CLIENTS 5  

typedef struct {  
    int server_fd;  
    struct sockaddr_in addr;  
} TServer;  

typedef struct {  
    int fb_fd;  
    struct fb_var_screeninfo vinfo;  
    void *fb_ptr;  
} TClient;  

void Sinitxs(TServer *server);  
void Sclosexs(TServer *server);  

void Dcreate_window(TClient *client, int x, int y, int width, int height);  
void Dclear_window(TClient *client, int x, int y, int width, int height);  
void Ddraw_rectangle(TClient *client, int x, int y, int width, int height, unsigned int color);  
void Ddraw_title_bar(TClient *client, const char* title, int x, int y, int width, int height);  
void Dclose_window(TClient *client);  

#endif //LIBS_DES_H
