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

#include "core/Desktop.h"
#include <QApplication>
#include <wayland-client.h>

int main(int argc, char** argv) {
    qputenv("QT_QPA_PLATFORM", "wayland");
    QApplication app(argc, argv);
    
    wl_display* display = wl_display_connect(nullptr);
    if (!display) {
        qFatal("Failed to connect to Wayland display!");
    }
    
    OnatuDesktop desktop(display);
    desktop.ShowDesktop();
    
    return app.exec();
}
