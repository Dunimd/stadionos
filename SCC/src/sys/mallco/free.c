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
    if (!ptr) return;  // Check for NULL pointer  

    pthread_mutex_lock(&mutex);  // Lock for thread safety  
    Block *block_to_free = (Block *)ptr - 1;  // Get the block header  
    total_allocated -= block_to_free->size;  // Update allocated memory  
    block_to_free->free = 1;  // Mark block as free  

    // Coalesce adjacent free blocks  
    Block *current = head;  
    while (current) {  
        if (current->free && current->next && current->next->free) {  
            // Merge with next block  
            current->size += sizeof(Block) + current->next->size;  
            current->next = current->next->next;  // Remove next block  
        } else {  
            current = current->next;  // Move to the next block  
        }  
    }  
    pthread_mutex_unlock(&mutex);  // Unlock after freeing  
}