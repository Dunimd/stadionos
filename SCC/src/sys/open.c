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

#include "fsd.h"

ssize_t Sopen(const char *file, int flags, mode_t mode)  
{  
    if (file == NULL){
        return -1;
    }

    ssize_t fd = syscall(SYS_open, file, flags, mode);  

    if (fd == -1) { 
        return -1;
    }  
    
    return fd;
}

FILE *Uopen(const char *filename, const char *mode)
{
	FILE *f;
	int fd;
	int flags;

	if (!strchr("rwa"), *mode){
		return -1;
	}
}
