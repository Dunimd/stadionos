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
 * @brief Find the first occurrence of any character in a string that is also present in another string.
 *
 * @param str1 The string to search.
 * @param str2 The string containing the characters to search for.
 * @return A pointer to the first occurrence, or NULL if not found.
 */
char *Sstrpbrk(const char *str1, const char *str2) {
    const char *p;  
    while (*str1) {  
        for (p = str2; *p; p++) {  
            if (*str1 == *p)
                return (char *)str1;
        }  
        str1++;  
    }  
    return NULL;
}
