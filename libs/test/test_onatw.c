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

#include "test.h"
#include <unistd.h>

int test_onatw() {
    OnatwContext* ctx = OnatwContextCreate(NULL);
    OnatwSurface* surf = OnatwSurfaceCreate(ctx, 800, 600, "Simple Window");
    OnatwRenderer* renderer = OnatwRendererCreate(ctx->Display, surf->WlSurface, 800, 600);
    
    for (int i = 0; i < 60; ++i) {
        OnatwRendererBeginFrame(renderer);
        OnatwRendererEndFrame(renderer);
        usleep(16666);
    }
    
    OnatwRendererDestroy(renderer);
    OnatwSurfaceDestroy(surf);
    OnatwContextDestroy(ctx);

    return 0;
}
