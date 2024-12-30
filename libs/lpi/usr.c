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

#include "../include/lpi.h"

void Sgusr() {
    const char *key = "usr";

    ssize_t readLen = SXread(CONFIG_USR, key, global_usr, sizeof(global_usr));
    if (readLen < 0) {
        Sprint("读取失败或未找到键: %s。\n", key);
    }
}

void Ssusr( 
