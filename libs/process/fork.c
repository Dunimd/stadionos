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

#include "../include/process.h"

/**
 * @brief Creates a new process.
 *
 * This function creates a new process by duplicating the calling process.
 * The new process is a child process and is an exact copy of the calling process except for the process ID.
 *
 * @return pid_t The process ID of the child process, or -1 on error.
 */
pid_t Sfork(void) {
    return syscall(SYS_fork);
}
