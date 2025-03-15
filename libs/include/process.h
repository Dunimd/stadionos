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

#ifndef LIBS_PROCESS_H
#define LIBS_PROCESS_H

#include <unistd.h>
#include <sys/types.h>
#include <sys/syscall.h>

pid_t Sfork(void);
pid_t Swait(int *status);
int   Sexec(const char *filename, char *const argv[]);

#endif //LIBS_PROCESS_H
