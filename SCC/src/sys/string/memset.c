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

#include <stddef.h>  // for size_t  
#include <stdint.h>  // for uint32_t, uint64_t  

void *memset(void *dest, int c, size_t n) {  
    unsigned char *s = dest; // 将目标指针转换为 unsigned char 指针  
    size_t k;  

    // 如果 n 为 0，直接返回 dest  
    if (n == 0) return dest;  

    // 填充头部字节  
    while (n > 0 && (uintptr_t)s % sizeof(uint32_t) != 0) {  
        *s++ = (unsigned char)c; // 填充每一个字节  
        n--;  
    }  

    // 使用 uint32_t 进行批量写入  
    uint32_t c32 = ((uint32_t)-1) / 255 * (unsigned char)c; // 生成要填充的 32 位值  

    while (n >= 4) {  
        *(uint32_t *)s = c32;  
        s += 4;    // 移动指针到下一个 4 字节的地址  
        n -= 4;    // 减少 n  
    }  
    
    // 处理剩余的字节  
    while (n > 0) {  
        *s++ = (unsigned char)c; // 填充剩余的字节  
        n--;  
    }  

    return dest; // 返回目标指针  
}