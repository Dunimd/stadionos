/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of EpochOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

#ifndef LIBS_LPI_H
#define LIBS_LPI_H

#include "./errorr.h"
#include "./fsd.h"
#include "./malloc.h"
#include "./math.h"
#include "./print.h"
#include "./process.h"
#include "./string.h"
#include "./time.h"

#define GLOBAL_BUFFER_SIZE 1024
#define CONFIG_USR "./usr.cof"
#define USR Sgusr()

ssize_t Srcof(const char *file, const char *key, void *buf,size_t bufsize);
int     Swcof(const char *file, const char *key, const char *value);
char*   Sgusr();

#endif //LIBS_LPI_H
