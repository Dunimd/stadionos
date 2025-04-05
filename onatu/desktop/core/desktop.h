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

#ifndef ONATU_DESKTOP_CORE_H
#define ONATU_DESKTOP_CORE_H

#include <QMainWindow>
#include <wayland-client.h>
#include "protocols/OnatuDesktopClient.h"

class OnatuPanel;

class OnatuDesktop : public QMainWindow {
    Q_OBJECT
public:
    explicit OnatuDesktop(wl_display* display);
    ~OnatuDesktop();

    void ShowDesktop();

signals:
    void PanelReady();

private slots:
    void InitializePanel();

private:
    wl_display* mDisplay;
    wl_registry* mRegistry;
    OnatuDesktopShell* mShell;
    OnatuPanel* mPanel;

    static const wl_registry_listener sRegistryListener;
    static const OnatuDesktopShellListener sShellListener;
};

#endif // ONATU_DESKTOP_CORE_H