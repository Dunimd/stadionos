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

void Dinitsx() {
    server = (TServer *)malloc(sizeof(TServer));
    if (!server) {
        perror("Memory allocation failed");
        exit(1);
    }
    server->server_sockfd = -1;
    server->client_count = 0;
    pthread_mutex_init(&server->mutex, NULL);
}

void Dclosesx() {
    for (int i = 0; i < server->client_count; i++) {
        close(server->clients[i].sockfd);
    }
    close(server->server_sockfd);
    free(server);
    pthread_mutex_destroy(&server->mutex);
}

void Dstartsx() {
    server->server_sockfd = socket(AF_INET, SOCK_STREAM, 0);
    if (server->server_sockfd < 0) {
        perror("Socket creation failed");
        exit(1);
    }

    struct sockaddr_in server_addr;
    memset(&server_addr, 0, sizeof(server_addr));
    server_addr.sin_family = AF_INET;
    server_addr.sin_addr.s_addr = INADDR_ANY;
    server_addr.sin_port = htons(PORT);

    if (bind(server->server_sockfd, (struct sockaddr *)&server_addr, sizeof(server_addr)) < 0) {
        perror("Bind failed");
        exit(1);
    }

    if (listen(server->server_sockfd, MAX_CLIENTS) < 0) {
        perror("Listen failed");
        exit(1);
    }

    printf("Server listening on port %d\n", PORT);
}

void *Dhandlecx(void *arg) {
    int client_sockfd = *(int *)arg;
    free(arg);

    char buffer[BUFFER_SIZE];
    int id = -1;

    while (1) {
        memset(buffer, 0, BUFFER_SIZE);
        int bytes_read = read(client_sockfd, buffer, BUFFER_SIZE - 1);
        if (bytes_read <= 0) {
        }

        if (id == -1) {
            pthread_mutex_lock(&server->mutex);
            id = server->client_count++;
            server->clients[id].id = id;
            server->clients[id].sockfd = client_sockfd;
            pthread_mutex_unlock(&server->mutex);

            char response[100];
            snprintf(response, sizeof(response), "Client ID: %d\n", id);
            write(client_sockfd, response, strlen(response));
        } else {
            printf("Client %d: %s\n", id, buffer);
            write(client_sockfd, buffer, strlen(buffer));
        }
    }

    pthread_mutex_lock(&server->mutex);
    for (int i = 0; i < server->client_count; i++) {
        if (server->clients[i].id == id) {
            close(server->clients[i].sockfd);
            memmove(&server->clients[i], &server->clients[i + 1], (server->client_count - i - 1) * sizeof(TClient));
            server->client_count--;
            break;
        }
    }
    pthread_mutex_unlock(&server->mutex);

    printf("Client %d disconnected\n", id);
    return NULL;
}

void Dacceptcx() {
    while (1) {
        struct sockaddr_in client_addr;
        socklen_t client_len = sizeof(client_addr);
        int client_sockfd = accept(server->server_sockfd, (struct sockaddr *)&client_addr, &client_len);
        if (client_sockfd < 0) {
            perror("Accept failed");
            continue;
        }

        if (server->client_count >= MAX_CLIENTS) {
            close(client_sockfd);
            continue;
        }

        int *pclient = malloc(sizeof(int));
        *pclient = client_sockfd;
        pthread_t thread_id;
        pthread_create(&thread_id, NULL, Dhandlecx, pclient);
        pthread_detach(thread_id); 
    }
}