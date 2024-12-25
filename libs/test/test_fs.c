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

#include "test.h"

int test_fs() {
    int fd = Sopen("file.txt", O_WRONLY | O_CREAT | O_TRUNC, 0644);
    const char *data = "Hello,GenesisOS!";
    Swrite(fd,data,Sstrlen(data));
    Sclose(fd);

    const char *dir_name = "test_dir";

    if (Smkdir(dir_name, 0755) == -1) {
        Sperror("Failed to create directory");
        return EEXIST;
    }

    TDIR *dir = Sopendir(dir_name);
    if (!dir) {
        Sperror("Failed to open directory");
        return ENOTDIR;
    }

    struct linux_dirent *entry;
    while ((entry = Sreaddir(dir)) != NULL) {
        Sprint("Found entry: %s\n", entry->d_name);
    }

    if (Sclosedir(dir) == -1) {
        Sperror("Failed to close directory");
        return EIO;
    }

    if (Srmdir(dir_name) == -1) {
        Sperror("Failed to remove directory");
        return ENOTEMPTY;
    }

    Sprint("Directory operations completed successfully.\n");
    return SUCCESS;
}
