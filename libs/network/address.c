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

int Sinet_pton(int af, const char *src, void *dst) {
    if (af != AF_INET) {
        errno = EAFNOSUPPORT;
        return 0;
    }

    uint8_t *bytes = (uint8_t *)dst;
    int result = sscanf(src, "%hhu.%hhu.%hhu.%hhu", &bytes[0], &bytes[1], &bytes[2], &bytes[3]);
    if (result != 4) {
        return 0;
    }

    return 1;
}

const char *Sinet_ntop(int af, const void *src, char *dst, size_t size) {
    if (af != AF_INET) {
        errno = EAFNOSUPPORT;
        return NULL;
    }

    const uint8_t *bytes = (const uint8_t *)src;
    snprintf(dst, size, "%d.%d.%d.%d", bytes[0], bytes[1], bytes[2], bytes[3]);
    return dst;
}
