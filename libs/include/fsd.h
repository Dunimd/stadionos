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

#ifndef LIBS_FSD_H
#define LIBS_FSD_H

#include <stdint.h>
#include <string.h>
#include <fcntl.h>
#include <unistd.h>
#include <sys/types.h>
#include <sys/syscall.h>
#include <sys/mman.h>
#include "errorr.h"
#include "string.h"
#include "malloc.h"

#ifndef SYS_mmap
#ifdef __x86_64__
    #define SYS_mmap __NR_mmap
#else
    #define SYS_mmap __NR_mmap2
#endif
#endif

#define S_ISREG(m)  (((m) & S_IFMT) == S_IFREG)
#define S_ISDIR(m)  (((m) & S_IFMT) == S_IFDIR)

typedef struct
{
    short 		level;
    unsigned 	flags;
    char 		fd;
    unsigned char 	hold;
    short 		bsize;
    unsigned char 	*buffer;
    unsigned char 	*curp;
    unsigned 	istemp;
    short 		token;
}TFILE;

typedef struct {
    int fd;
    char buf[1024];
    int pos;
} TDIR;

struct Tlinux_dirent {
    uint64_t d_ino;
    uint64_t d_offset;
    unsigned short d_reclen;
    char d_name[];
};

ssize_t     Sread(int fd, void *buf, size_t count);
ssize_t     Sopen(const char *pathname, int flags, mode_t mode);
ssize_t     Swrite(int fd, const void *buf, size_t count);
int 	    Sclose(int fd);
int 	    Smkdir(const char *path, mode_t mode);
int 	    Srmdir(const char *path);
TDIR       *Sopendir(const char *name);
struct      Tlinux_dirent *Sreaddir(TDIR *dirp);
int 	    Sclosedir(TDIR *dirp);
int         Sstat(const char *path, struct stat *buf);
int    	    Sfstat(int fd, struct stat *buf);
const char* Sbasename(const char* path);
char*       Sdirname(const char* path);

#endif //LIBS_FSD_H
