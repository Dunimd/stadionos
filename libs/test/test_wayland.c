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

void test_wayland_server() {
    if (Tinitsw() != 0)
        return -1;

    return Trsw();
}

void test_wayland_client() {
    struct compositor *c = compositor_create();

    printf("Compositor created successfully\n");

    compositor_run(c);

    compositor_render(c);

    compositor_destroy(c);
    printf("Compositor destroyed successfully\n");

}