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

int test_stdio() {
    Sprint("Hello,my name is %s,I'm %d year olds \n","Alice",16);
    int fd = Sopen("file.txt", O_WRONLY | O_CREAT | O_TRUNC, 0644);
    const char *data = "Hello,GenesisOS!";
    Swrite(fd,data,Sstrlen(data));
    Sclose(fd);
    return 0;
}
