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

int main() {
    Sinit_memory_pool(1024 * 1024);
    test_memory_management();
    Scleanup_memory_pool();
    test_stdio();
    test_memory_management();
    test_Smemchr();
    test_Smemcmp();
    test_Smemcpy();
    test_Sstrcat();
    test_Sstrchr();
    test_Sstrcmp();
    test_Sstrlen();
    test_Sctype();
    test_time();
    test_math();
    test_error();
}