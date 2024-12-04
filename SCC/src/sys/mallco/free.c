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

// Free the allocated memory block  
void Sfree(void *ptr) {  
    if (!ptr) {
        return;  // 空指针返回
    }

    pthread_mutex_lock(&mutex);  // 加锁
    Block *block_to_free = (Block *)ptr - 1;  // 获取块头

    block_to_free->free = 1;  // 将块标记为空闲

    // 合并空闲块
    Block *current = head;
    while (current) {
        if (current->free) {
            // 如果当前块是空闲块且下一个块也是空闲块
            if (current->next && current->next->free) {
                current->size += sizeof(Block) + current->next->size;  // 合并大小
                current->next = current->next->next;  // 跳过下一个空闲块
            } else {
                current = current->next;  // 移动到下一个块
            }
        } else {
            current = current->next;  // 移动到下一个块
        }
    }

    pthread_mutex_unlock(&mutex);  // 解锁
}