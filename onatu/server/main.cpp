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
#include "windowmanager.h"
#include <QDir>
#include <QGuiApplication>
#include <QtQuick/QQuickView>
#include <QtWaylandCompositor/QWaylandOutput>

int main(int argc, char *argv[]) {
    qDebug() << "Available resources:" << QDir(":/").entryList();
    qDebug() << "QML files:" << QDir(":/qml").entryList();

    QGuiApplication app(argc, argv);
    qputenv("QT_LOGGING_RULES", "qt.waylandcompositor.debug=true");

    OnatuCompositor compositor;
    if (!compositor.initialize()) return -1;

    QQuickView qmlView;

    WindowManager windowManager(&qmlView, &compositor);
    qmlView.rootContext()->setContextProperty("windowManager", &windowManager);

    qmlView.setSource(QUrl("qrc:/Main.qml"));
    qmlView.show();

    QObject::connect(&compositor, &QWaylandCompositor::surfaceCreated,
                     &windowManager, &WindowManager::addClientWindow);

    QWaylandOutput *output = new QWaylandOutput(&compositor, &qmlView);
    QWaylandOutputMode mode(qmlView.size(), 60000);
    output->addMode(mode);
    output->setCurrentMode(mode);
    output->setWindow(&qmlView);

    return app.exec();
}
