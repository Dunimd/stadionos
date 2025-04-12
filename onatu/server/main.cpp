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

#include <QGuiApplication>
#include <QtWaylandCompositor/QWaylandCompositor>
#include <QtWaylandCompositor/QWaylandSurface>
#include <QtWaylandCompositor/QWaylandClient>
#include <QWindow>
#include <QDebug>
#include <QtQuick/QQuickView>
#include <QtQml/QQmlEngine>
#include <QtWaylandCompositor/QWaylandOutput>
#include <QtWaylandCompositor/QWaylandOutputMode>

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);

    qputenv("QT_LOGGING_RULES", "qt.waylandcompositor.debug=true");

    QWaylandCompositor compositor;

    compositor.setSocketName("onatu-1");
    if (compositor.socketName().isEmpty()) {
        qCritical("Failed to set socket name. Another compositor may be running.");
        return -1;
    }
    qDebug() << "Compositor socket name:" << compositor.socketName();

    compositor.create();
    if (!compositor.isCreated()) {
        qCritical("Failed to create compositor instance.");
        return -1;
    }

    // 创建QQuickView的正确方式
    QQuickView qmlView;  // 将View改为QQuickView
    qmlView.setSource(QUrl::fromLocalFile("Main.qml"));
    qmlView.setResizeMode(QQuickView::SizeRootObjectToView);
    qmlView.setTitle("Onatu Desktop");
    qmlView.show();

    // 创建输出并设置模式
    QWaylandOutput *output = new QWaylandOutput(&compositor);  // 直接创建QWaylandOutput实例
    QWaylandOutputMode mode(qmlView.size(), 60000); // 60Hz 刷新率
    output->addMode(mode);
    output->setCurrentMode(mode);
    output->setWindow(&qmlView);

    // 保持窗口尺寸同步
    auto updateOutputSize = [&](){
        QWaylandOutputMode newMode(qmlView.size(), 60000);
        output->addMode(newMode);
        output->setCurrentMode(newMode);
    };

    QObject::connect(&qmlView, &QQuickView::widthChanged, updateOutputSize);
    QObject::connect(&qmlView, &QQuickView::heightChanged, updateOutputSize);

    QObject::connect(&compositor, &QWaylandCompositor::surfaceCreated,
                     [](QWaylandSurface* surface) {
                         if (!surface || !surface->client()) {
                             qWarning() << "Received invalid surface or client";
                             return;
                         }

                         qDebug() << "New client connected";
                         qDebug() << "Client ID:" << surface->client();

                         // 处理surface更新
                         QObject::connect(surface, &QWaylandSurface::damaged,
                                          [](){ qDebug() << "Surface content updated"; });
                     });

    qDebug() << "Compositor running successfully";
    return app.exec();
}
