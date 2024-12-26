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

#include "../include/fsd.h"

#ifdef __x86_64__
    #define SYS_MMAP SYS_mmap
#else
    #define SYS_MMAP SYS_mmap2
#endif

TDIR *Sopendir(const char *name) {
    TDIR *dir = (TDIR *)syscall(SYS_mmap, 0, sizeof(TDIR), PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    if (!dir) {
        return NULL;
    }

    dir->fd = syscall(SYS_open, name, O_RDONLY | O_DIRECTORY);
    if (dir->fd < 0) {
        syscall(SYS_munmap, dir, sizeof(TDIR));
        return NULL;
    }

    dir->pos = 0;
    return dir;
}
