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

#ifndef ONATU_DESKTOP_PANEL_H
#define ONATU_DESKTOP_PANEL_H

#include <QDockWidget>
#include <QToolBar>
#include "../core/protocols/OnatuDesktopClient.h"

class OnatuPanel : public QDockWidget {
    Q_OBJECT
public:
    explicit OnatuPanel(OnatuPanel* panelProxy, QWidget* parent = nullptr);
    
    void SetPanelPosition(uint32_t position);

private:
    QToolBar* mToolbar;
    OnatuPanel* mProxy;

private slots:
    void HandleLauncherClick();
};

#endif // ONATU_DESKTOP_PANEL_H