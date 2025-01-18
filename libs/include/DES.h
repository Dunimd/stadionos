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
#include <pthread.h>
#include <GLFW/glfw3.h>

#define PORT 8083
#define MAX_CLIENTS 10
#define BUFFER_SIZE 1024

typedef struct {
    int id;
    int sockfd;
} TClient;

typedef struct {
    int server_sockfd;
    TClient clients[MAX_CLIENTS];
    int client_count;
    pthread_mutex_t mutex;
} TServer;

TServer *server;

void  Dinitsx();
void  Dclosesx();
void  Dstartsx();
void *Dhandlecx(void *arg);
void  Dacceptcx();
void  Dinitcx(TClient *client);
int   Dconnectsx(TClient *client, const char *ip, int port);
void  Ddisconnectsx(TClient *client);

#endif //LIBS_DES_H
