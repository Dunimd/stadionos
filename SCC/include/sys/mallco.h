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

#ifndef SCC_MALLCO_H
#define SCC_MALLCO_H

#include <stdlib.h>
#include <stdio.h>
#include <errno.h>  
#include <pthread.h>  
#include "sys/string.h" 

#define ALIGNMENT 16

typedef struct Block {  
    size_t size;         // Size of the block  
    struct Block *next;  // Pointer to the next block  
    int free;           // Free flag  
} Block;  

static Block *head = NULL;  
static size_t total_allocated = 0; // Track total allocated memory  
static pthread_mutex_t mutex = PTHREAD_MUTEX_INITIALIZER; // Mutex for thread safety  

size_t ALIGN(size_t size);
// Memory pool management functions  
void   Sinit_memory_pool(size_t total_size);
void   Scleanup_memory_pool();
void   Scleanup_memory_pool();

// Memory allocation functions  
void  *Smalloc(size_t size);
void   Sfree(void *ptr);
void  *Scalloc(size_t num, size_t size);
void  *Srealloc(void *ptr, size_t new_size);
int    Serror();

// Memory manipulation functions  
void  *Smemcpy(void *dest, const void *src, size_t n);
void  *Smemmove(void *dest, const void *src, size_t n);
int    Smemcmp(const void *str1, const void *str2, size_t n);
void  *Smemset(void *s, int c, size_t n);
void  *Smemchr(const void *s, int c, size_t n);


#endif //SCC_MALLCO_H
