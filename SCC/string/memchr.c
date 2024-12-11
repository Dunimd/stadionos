/*
 * Copyright (c) 2024 Wenze Wei
 *
 * This file is part of GenesisOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

#include "string.h"

#include <stddef.h>  // size_t

void *Smemchr(const void *str, int c, size_t n) {
    if (str == NULL || n == 0) {
        return NULL; // 对空指针或长度为0进行检查
    }

    const unsigned char *s = (const unsigned char *)str; // 安全转换

    while (n--) {
        if (*s == (unsigned char)c) {
            return (void *)s; // 找到字符，返回指针
        }
        s++;
    }

    return NULL; // 没有找到字符，返回 NULL
}