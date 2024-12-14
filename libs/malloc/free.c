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

void Sfree(void *ptr) {  
    if (!ptr) {
        return;
    }

    pthread_mutex_lock(&mutex);
    TBlock *block_to_free = (TBlock *)ptr - 1;

    block_to_free->free = 1;

    TBlock *current = head;
    while (current) {
        if (current->free) {
            if (current->next && current->next->free) {
                current->size += sizeof(TBlock) + current->next->size;
                current->next = current->next->next;
            } else {
                current = current->next;
            }
        } else {
            current = current->next;
        }
    }

    pthread_mutex_unlock(&mutex);
}