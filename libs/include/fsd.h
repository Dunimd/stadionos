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

#include <string.h>
#include <fcntl.h> 
#include <unistd.h>
#include <sys/syscall.h>

typedef struct
{
	short 			level;
	unsigned 		flags;
	char 			fd;
	unsigned char 	hold;
	short 			bsize;
	unsigned char 	*buffer;
	unsigned char 	*curp;
	unsigned 		istemp;
	short 			token;
}TFILE;

ssize_t Sread(int fd, void *buf, size_t count);
ssize_t Sopen(const char *pathname, int flags, mode_t mode);
ssize_t Swrite(int fd, const void *buf, size_t count);
int Sclose(int fd);

#endif //LIBS_FSD_H
