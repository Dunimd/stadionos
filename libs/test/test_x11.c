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

#include "test.h"

void test_x11() {
    if (connect_to_x11() == 0) {
        printf("成功连接到 X11 服务器\n");  

        close_x11();  
        printf("成功关闭 X11 连接\n");  
    } else {  
        printf("无法连接到 X11 服务器\n");  
    }  
}