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

#ifndef SCC_VSPRINT_H
#define SCC_VSPRINT_H

#include <stdarg.h>
#include <stddef.h>
#include <math.h>
#include <unistd.h>
#include <stdio.h>
#include <limits.h>
#include <stdint.h>
#include "sys/string.h"
#include <ctype.h> 

int Svsprint(char *buf, const char *fmt, va_list args);

#endif //SCC_VSPRINT_H
