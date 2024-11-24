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

#include <stdio.h>  
#include <stdlib.h>  
#include "malloc.h" // 你的内存管理库的头文件  

void test_malloc() {  
    printf("Testing S_malloc...\n");  
    void *ptr = Smalloc(50);  
    if (ptr == NULL) {  
        printf("S_malloc failed with error: %d\n", Serror());  
    } else {  
        printf("S_malloc succeeded: %p\n", ptr);  
        Sfree(ptr); // 释放内存  
    }  
}  

void test_calloc() {  
    printf("Testing S_calloc...\n");  
    void *ptr = Scalloc(5, sizeof(int)); // 为5个整数分配内存  
    if (ptr == NULL) {  
        printf("S_calloc failed with error: %d\n", Serror());  
    } else {  
        printf("S_calloc succeeded: %p\n", ptr);  
        Sfree(ptr); // 释放内存  
    }  
}  

void test_realloc() {  
    printf("Testing S_realloc...\n");  
    void *ptr = Smalloc(50);  
    ptr = Srealloc(ptr, 100); // 扩大内存块  
    if (ptr == NULL) {  
        printf("S_realloc failed with error: %d\n", Serror());  
    } else {  
        printf("S_realloc succeeded: %p\n", ptr);  
        Sfree(ptr); // 释放内存  
    }  
}  

void test_free() {  
    printf("Testing S_free...\n");  
    void *ptr = Smalloc(50);  
    Sfree(ptr);  
    printf("S_free succeeded, memory freed.\n");  
}  

void test_error_handling() {  
    printf("Testing error handling...\n");  
    void *ptr = Smalloc(0); // 分配0字节会导致错误  
    if (ptr == NULL) {  
        printf("S_malloc(0) failed with error: %d\n", Serror());  
    }  
}  

int main() {  
    test_malloc();  
    test_calloc();  
    test_realloc();  
    test_free();  
    test_error_handling();  
    return 0;  
}