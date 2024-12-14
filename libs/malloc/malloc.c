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
  
#include "../include/malloc.h"

#define ALIGN(size) (((size) + (sizeof(void *) - 1)) & ~(sizeof(void *) - 1))  

void *Smalloc(size_t size) {  
    if (size == 0) {
        return NULL;
    }

    size = ALIGN(size);
    pthread_mutex_lock(&mutex);

    TBlock *current = head;

    while (current) {
        if (current->free && current->size >= size) {
            current->free = 0;
            if (current->size > size + sizeof(TBlock)) {
                TBlock *new_block = (TBlock *)((char *)current + sizeof(TBlock) + size);
                new_block->size = current->size - size - sizeof(TBlock);
                new_block->next = current->next;
                new_block->free = 1;

                current->size = size;
                current->next = new_block;
            }
            pthread_mutex_unlock(&mutex);
            return (void *)(current + 1);
        }
        current = current->next;
    }

    pthread_mutex_unlock(&mutex);
    errno = ENOMEM;
    return NULL;
}

void Sinit_memory_pool(size_t total_size) {
    head = (TBlock *)malloc(total_size);
    if (!head) {
        errno = ENOMEM;
        return;
    }
    head->size = total_size - sizeof(TBlock);
    head->next = NULL;
    head->free = 1;
}

void Scleanup_memory_pool() {  
    free(head);
    head = NULL;
}