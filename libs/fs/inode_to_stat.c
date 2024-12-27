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

static int Sinode_to_stat(struct Tinode *inode, struct stat *buf) {
    if (!inode || !buf) {
        return -EINVAL;
    }

    buf->st_ino = inode->i_ino;
    buf->st_mode = inode->i_mode;
    buf->st_nlink = inode->i_nlink;
    buf->st_uid = inode->i_uid;
    buf->st_gid = inode->i_gid;
    buf->st_size = inode->i_size;
    buf->st_atime = inode->i_atime.tv_sec;
    buf->st_mtime = inode->i_mtime.tv_sec;
    buf->st_ctime = inode->i_ctime.tv_sec;
    buf->st_blksize = inode->i_blksize;
    buf->st_blocks = inode->i_blocks;

    return 0;
}