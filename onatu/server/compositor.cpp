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

#include "compositor.h"
#include <QDebug>

OnatuCompositor::OnatuCompositor(QObject *parent)
    : QWaylandCompositor(parent)
    , m_xdgShell(this)
{
}

bool OnatuCompositor::initialize()
{
    setSocketName("onatu-1");
    create();
    if (socketName().isEmpty()) {
        qCritical("Failed to create compositor socket");
        return false;
    }
    qDebug() << "Compositor initialized on socket:" << socketName();
    return true;
}
