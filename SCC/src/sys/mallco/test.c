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

void test_memory_management() {
    printf("测试内存管理...\n");

    void *p1 = Smalloc(100);
    if (p1) printf("分配 100 字节成功\n");
    void *p2 = Smalloc(200);
    if (p2) printf("分配 200 字节成功\n");

    Sfree(p1);
    printf("释放 100 字节\n");

    void *p3 = Srealloc(p2, 300);
    if (p3) printf("重分配为 300 字节成功\n");

    void *p4 = Scalloc(5, 20);
    if (p4) printf("分配 5 个 20 字节成功（清零）\n");

    Sfree(p3);
    Sfree(p4);
    printf("释放所有分配的内存\n");
}

int main() {  
    Sinit_memory_pool(1024 * 1024);  // 初始化 1MB 内存池
    test_memory_management();
    Scleanup_memory_pool();  // 清理内存池
    return 0;
}