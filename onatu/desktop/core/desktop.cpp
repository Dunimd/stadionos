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
#include "panel/Panel.h"

const wl_registry_listener OnatuDesktop::sRegistryListener = {
    [](void* data, wl_registry* registry, uint32_t id,
       const char* interface, uint32_t version) {
        auto* desktop = static_cast<OnatuDesktop*>(data);
        if (strcmp(interface, "OnatuDesktopShell") == 0) {
            desktop->mShell = static_cast<OnatuDesktopShell*>(
                wl_registry_bind(registry, id, &OnatuDesktopShell_interface, 1));
            OnatuDesktopShell_add_listener(desktop->mShell, &sShellListener, desktop);
        }
    },
    nullptr
};

const OnatuDesktopShellListener OnatuDesktop::sShellListener = {
    [](void* data, OnatuDesktopShell* shell, OnatuPanel* panel) {
        auto* desktop = static_cast<OnatuDesktop*>(data);
        desktop->mPanel = new OnatuPanel(panel, desktop);
        emit desktop->PanelReady();
    }
};

OnatuDesktop::OnatuDesktop(wl_display* display) 
    : mDisplay(display), mRegistry(nullptr), mShell(nullptr), mPanel(nullptr) {
    
    mRegistry = wl_display_get_registry(mDisplay);
    wl_registry_add_listener(mRegistry, &sRegistryListener, this);
    wl_display_roundtrip(mDisplay);
    
    connect(this, &OnatuDesktop::PanelReady, this, &OnatuDesktop::InitializePanel);
}

void OnatuDesktop::ShowDesktop() {
    showFullScreen();
    if (mShell) {
        OnatuDesktopShell_SetBackground(mShell, nullptr);
    }
}

void OnatuDesktop::InitializePanel() {
    if (mPanel) {
        addDockWidget(Qt::BottomDockWidgetArea, mPanel);
    }
}
