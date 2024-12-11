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

#define ALIGN(size) (((size) + (sizeof(void *) - 1)) & ~(sizeof(void *) - 1))  

void *Smalloc(size_t size) {  
    if (size == 0) {
        return NULL;
    }

    size = ALIGN(size);  // 确保大小对齐
    pthread_mutex_lock(&mutex);  // 加锁确保线程安全

    Block *current = head;

    while (current) {
        // 如果找到空闲块
        if (current->free && current->size >= size) {
            current->free = 0;  // 将其标记为已分配
            // 如果剩余空间足够，则拆分块
            if (current->size > size + sizeof(Block)) {
                Block *new_block = (Block *)((char *)current + sizeof(Block) + size);
                new_block->size = current->size - size - sizeof(Block);
                new_block->next = current->next;
                new_block->free = 1;

                current->size = size;  // 调整当前块大小
                current->next = new_block;  // 链接新块
            }
            pthread_mutex_unlock(&mutex);  // 解锁
            return (void *)(current + 1);  // 返回用户可用块的指针
        }
        current = current->next;
    }

    pthread_mutex_unlock(&mutex);  // 解锁
    errno = ENOMEM;  // 设置内存错误
    return NULL;  // 未找到合适的块
}

void Sinit_memory_pool(size_t total_size) {
    head = (Block *)malloc(total_size);
    if (!head) {
        errno = ENOMEM;
        return;
    }
    head->size = total_size - sizeof(Block);
    head->next = NULL;
    head->free = 1;  // The whole block is initially free
}

void Scleanup_memory_pool() {  
    free(head);  // 释放内存池
    head = NULL; // 重置头指针
}