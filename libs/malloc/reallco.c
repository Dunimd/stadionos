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

void *Srealloc(void *ptr, size_t new_size) {  
    if (!ptr) {
        return Smalloc(new_size);
    }

    size_t old_size = ((TBlock *)ptr - 1)->size;
    if (new_size <= old_size) {
        return ptr;
    }

    void *new_ptr = Smalloc(new_size);
    if (!new_ptr) {
        return NULL;
    }

    Smemcpy(new_ptr, ptr, old_size);
    Sfree(ptr);

    return new_ptr;
}
