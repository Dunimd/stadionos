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
    size = ALIGN(size);  // Ensure size is aligned  
    pthread_mutex_lock(&mutex);  // Lock for thread safety  

    Block *current = head;  

    while (current) {  
        if (current->free && current->size >= size) {  
            current->free = 0;  // Mark block as allocated  
            total_allocated += size;  // Track allocated memory  

            // Split block if there's enough space left  
            if (current->size > size + sizeof(Block)) {  
                Block *new_block = (Block *)((char *)current + sizeof(Block) + size);  
                new_block->size = current->size - size - sizeof(Block);  
                new_block->next = current->next;  
                new_block->free = 1;  

                current->size = size;  // Resize current block  
                current->next = new_block;  // Link new block  
            }  

            pthread_mutex_unlock(&mutex);  // Unlock before returning  
            return (void *)(current + 1);  // Return pointer to the usable memory  
        }  

        current = current->next;  
    }  

    pthread_mutex_unlock(&mutex);  // Unlock before returning  
    errno = ENOMEM;  // Set error if no suitable block found  
    return NULL;  // No suitable block found  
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
    free(head);  // Free the entire memory pool  
    head = NULL;  
    total_allocated = 0;  
}