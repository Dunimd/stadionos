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

void testCreateWindow(TGraphicsServer* server) {
    TWindowCreateRequest request;

    request.width = 800;
    request.height = 600;
    strcpy(request.name, "Test Window");
    strcpy(request.bg_color, "white");

    int window_id = createWindow(server, &request);

    if (window_id >= 0) {
        printf("Window successfully created with ID: %d\n", window_id);
    } else {
        printf("Failed to create window.\n");
    }
}

void test_DES() {
    TGraphicsServer* server = Sixserver();
    Ssxserver(server);

    Saxc(server);

    Ssxs(server);
}
