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
  
#include "malloc.h"  

// Memory copy  
void *Smemcpy(void *dest, const void *src, size_t n) {  
    char *d = dest;  
    const char *s = src;  
    while (n--) {  
        *d++ = *s++;  
    }  
    return dest;  
}  

// Memory move  
void *Smemmove(void *dest, const void *src, size_t n) {  
    char *d = dest;  
    const char *s = src;  
    if (d < s) {  
        while (n--) {  
            *d++ = *s++;  
        }  
    } else {  
        d += n;  
        s += n;  
        while (n--) {  
            *(--d) = *(--s);  
        }  
    }  
    return dest;  
}  

// Memory compare  
int Smemcmp(const void *str1, const void *str2, size_t n) {  
    const unsigned char *s1 = str1;  
    const unsigned char *s2 = str2;  
    for (size_t i = 0; i < n; i++) {  
        if (s1[i] != s2[i]) {  
            return s1[i] - s2[i];  
        }  
    }  
    return 0;  
}  

// Memory set  
void *Smemset(void *s, int c, size_t n) {  
    unsigned char *p = s;  
    while (n--) {  
        *p++ = (unsigned char)c;  
    }  
    return s;  
}  

// Memory character search  
void *Smemchr(const void *s, int c, size_t n) {  
    const unsigned char *p = s;  
    while (n--) {  
        if (*p == (unsigned char)c) {  
            return (void *)p;  
        }  
        p++;  
    }  
    return NULL;  
}
