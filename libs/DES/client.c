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

void Dinitcx(TClient *client) {
    client->id = -1;
    client->sockfd = -1;
}

int Dconnectsx(TClient *client, const char *ip, int port) {
    client->sockfd = socket(AF_INET, SOCK_STREAM, 0);
    if (client->sockfd < 0) {
        perror("Socket creation failed");
        return -1;
    }

    struct sockaddr_in server_addr;
    memset(&server_addr, 0, sizeof(server_addr));
    server_addr.sin_family = AF_INET;
    server_addr.sin_addr.s_addr = inet_addr(ip);
    server_addr.sin_port = htons(port);

    if (connect(client->sockfd, (struct sockaddr *)&server_addr, sizeof(server_addr)) < 0) {
        perror("Connect failed");
        close(client->sockfd);
        client->sockfd = -1;
        return -1;
    }

    char buffer[BUFFER_SIZE];
    memset(buffer, 0, BUFFER_SIZE);
    read(client->sockfd, buffer, BUFFER_SIZE - 1);
    sscanf(buffer, "Client ID: %d\n", &client->id);

    printf("Connected to server. Client ID: %d\n", client->id);
    return 0;
}

void Ddisconnectsx(TClient *client) {
    if (client->sockfd >= 0) {
        close(client->sockfd);
        client->sockfd = -1;
        client->id = -1;
    }
}

