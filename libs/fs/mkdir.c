/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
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
 * @brief Creates a directory.
 *
 * This function creates a directory with the given 'path' and 'mode'.
 *
 * @param path The path of the directory to create.
 * @param mode The permissions for the new directory.
 * @return int 0 on success, or -1 on error.
 */
int Smkdir(const char *path, mode_t mode) {
    return syscall(SYS_mkdir, path, mode);
}
