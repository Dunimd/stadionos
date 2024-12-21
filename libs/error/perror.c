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

#include "../include/error.h"

void Sperror(const char *s) {
    Sprint("%s: ", s);
    Spperror(Ssetr());
}

void Spperror(int err) {
    switch (err) {
        case EPERM:
            Sprint("Operation not permitted");
            break;
        case ENOENT:
            Sprint("No such file or directory");
            break;
        case ESRCH:

    }
}