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

// Allocate memory and initialize to zero  
void *Scalloc(size_t num, size_t size) {  
    size_t total_size = num * size;  
    void *ptr = Smalloc(total_size);  
    if (ptr) {  
        Smemset(ptr, 0, total_size);  // Initialize allocated memory to zero  
    }  
    return ptr;  
}