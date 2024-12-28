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

/**
 * @brief Writes data to a file descriptor.
 *
 * This function writes up to 'count' bytes from 'buf' to the file descriptor 'fd'.
 * It performs error checking on 'count', 'fd', and 'buf' to ensure they are valid.
 *
 * @param fd The file descriptor to write to.
 * @param buf The buffer containing the data to write.
 * @param count The number of bytes to write.
 * @return ssize_t The number of bytes written, or -1 on error.
 */
ssize_t Swrite(int fd, const void *buf, size_t count) {  
    if (count == 0)
        return 0;

    if (fd < 0)
        return -1;
 
    if (buf == NULL)
        return -1;

    ssize_t bytes_written = syscall(SYS_write, fd, buf, count);  

    if (bytes_written == -1)
        return -1;

    return bytes_written;
} 