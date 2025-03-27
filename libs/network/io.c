/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

#include "sys/network.h"
#include "../include/malloc.h"
#include <errno.h>
#include <string.h>
#include <arpa/inet.h>

ssize_t Ssend(int sockfd, const void *buf, size_t len, int flags) {
    if (sockfd < 0) {
        errno = EBADF;
        return -1;
    }
    
    ssize_t ret = syscall(SYS_send, sockfd, buf, len, flags);
    if (ret < 0) {
        errno = -ret;
        return -1;
    }
    return ret;
}

ssize_t Srecv(int sockfd, void *buf, size_t len, int flags) {
    if (sockfd < 0) {
        errno = EBADF;
        return -1;
    }
    
    ssize_t ret = syscall(SYS_recv, sockfd, buf, len, flags);
    if (ret < 0) {
        errno = -ret;
        return -1;
    }
    return ret;
}
