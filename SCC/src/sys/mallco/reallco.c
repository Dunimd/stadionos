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
    if (!ptr) return Smalloc(new_size);  // If pointer is NULL, allocate new block  

    Block *block_to_realloc = (Block *)ptr - 1;  

    if (block_to_realloc->size >= new_size) {  
        return ptr;  // No need to reallocate  
    }  

    void *new_ptr = Smalloc(new_size);  // Allocate new block  
    if (new_ptr) {  
        Smemcpy(new_ptr, ptr, block_to_realloc->size);  // Copy old data to new block  
        Sfree(ptr);  // Free old block  
    }  
    return new_ptr;  
}