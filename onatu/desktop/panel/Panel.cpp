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

#include "panel/Panel.h"
#include <QAction>
#include <QIcon>

OnatuPanel::OnatuPanel(OnatuPanel* panelProxy, QWidget* parent)
    : QDockWidget("Onatu Panel", parent), mProxy(panelProxy), mToolbar(new QToolBar(this)) {
    
    setFeatures(QDockWidget::NoDockWidgetFeatures);
    setTitleBarWidget(new QWidget());

    mToolbar->setMovable(false);
    QAction* launcher = mToolbar->addAction(QIcon("assets/icons/launcher.svg"), "Launcher");
    connect(launcher, &QAction::triggered, this, &OnatuPanel::HandleLauncherClick);
    
    setWidget(mToolbar);
}

void OnatuPanel::SetPanelPosition(uint32_t position) {
    if (mProxy) {
        OnatuPanel_SetPosition(mProxy, position);
    }
}

void OnatuPanel::HandleLauncherClick() {
    qDebug() << "Launching application...";
}
