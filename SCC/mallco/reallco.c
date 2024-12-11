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
   
#include "mallco.h"

// Reallocate memory block  
void *Srealloc(void *ptr, size_t new_size) {  
    if (!ptr) {
        return Smalloc(new_size);  // 如果指针为空，分配新内存
    }

    size_t old_size = ((Block *)ptr - 1)->size;  // 获取老块大小
    if (new_size <= old_size) {
        return ptr;  // 当前块足够大，无需重新分配
    }

    void *new_ptr = Smalloc(new_size);
    if (!new_ptr) {
        return NULL;  // 分配失败
    }

    Smemcpy(new_ptr, ptr, old_size);  // 仅拷贝老块中的内容
    Sfree(ptr);  // 释放旧块

    return new_ptr;  // 返回新块指针
}
