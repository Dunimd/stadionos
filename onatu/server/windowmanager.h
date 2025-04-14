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

#ifndef WINDOWMANAGER_H
#define WINDOWMANAGER_H

#include <QDebug>
#include <QObject>
#include <QQuickView>
#include <QQmlEngine>
#include <QQmlContext>
#include <QtWaylandCompositor/QWaylandSurface>

class QQuickView;
class QWaylandQuickItem;
class OnatuCompositor;

class WindowManager : public QObject
{
    Q_OBJECT
    Q_PROPERTY(int windowCount READ windowCount NOTIFY windowCountChanged)
public:
    explicit WindowManager(QQuickView *view, OnatuCompositor *compositor, QObject *parent = nullptr);
    void addClientWindow(QWaylandSurface *surface);
    int windowCount() const { return m_windows.count(); }
    Q_INVOKABLE void createWindowDecoration(QWaylandQuickItem *clientItem);
    Q_INVOKABLE void removeWindowDecoration(QWaylandQuickItem *clientItem);

public slots:
    void raiseWindow(QWaylandQuickItem *window);
    void setFocusWindow(QWaylandQuickItem *window);
    bool isValidFocusTarget(QWaylandQuickItem *window) const;

private:
    QQuickView *m_view;
    OnatuCompositor *m_compositor;
    QList<QWaylandQuickItem*> m_windows;
    QWaylandQuickItem *m_focusedWindow = nullptr;

signals:
    void windowCountChanged(int count);
    void windowRaised(QWaylandQuickItem *window);
    void focusChanged(QWaylandQuickItem *window);
    void decorationCreated(QWaylandQuickItem *clientItem);
};

#endif // WINDOWMANAGER_H
