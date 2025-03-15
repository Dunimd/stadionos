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

#include "../include/string.h"

/**
 * @brief Fill a memory block with a specific value.
 *
 * @param str The memory block to fill.
 * @param c The value to fill with.
 * @param n The number of bytes to fill.
 * @return A pointer to the memory block.
 */
void *Smemset(void *str, int c, size_t n) {
    unsigned char *p = str;
    while (n--) {
        *p++ = (unsigned char)c;
    }
    return str;
}
