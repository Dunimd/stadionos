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

int Sstat(const char *path, struct stat *buf) {
    if (!path || !buf) {
        return -EINVAL;
    }

    struct Tinode *inode = NULL;
    for (int i = 0; i < dentry_count; i++) {
        if (strcmp(root_directory[i].name, path) == 0) {
            inode = root_directory[i].inode;
            break;
        }
    }

    if (!inode) {
        return -ENOENT;
    }

    return Sinode_to_stat(inode, buf);
}