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

#include "windowmanager.h"
#include "compositor.h"
#include <QTimer>
#include <QQuickItem>
#include <QtWaylandCompositor/QWaylandQuickItem>

WindowManager::WindowManager(QQuickView *view, OnatuCompositor *compositor, QObject *parent)
    : QObject(parent)
    , m_view(view)
    , m_compositor(compositor)
{
}

void WindowManager::addClientWindow(QWaylandSurface *surface)
{
    if (!surface) return;

    QQuickItem* container = m_view->rootObject()->findChild<QQuickItem*>("clientWindows");
    if (!container) {
        qWarning("Client windows container not found");
        return;
    }

    QWaylandQuickItem *clientItem = new QWaylandQuickItem(container);
    clientItem->setSurface(surface);
    clientItem->setPosition(QPointF(100 * m_windows.count(), 100));
    clientItem->setSize(surface->destinationSize());
    clientItem->setEnabled(true);
    clientItem->setFocus(true);
    clientItem->setTouchEventsEnabled(true);
    clientItem->setAcceptedMouseButtons(Qt::AllButtons);

    QTimer::singleShot(100, this, [this, clientItem]() {
        if (clientItem && clientItem->surface()) {
            createWindowDecoration(clientItem);
        }
    });

    connect(surface, &QWaylandSurface::destinationSizeChanged, [=](){
        clientItem->setSize(surface->destinationSize());
    });

    connect(surface, &QWaylandSurface::destroyed, clientItem, &QObject::deleteLater);

    m_windows.append(clientItem);
    emit windowCountChanged(m_windows.count());
}


void WindowManager::raiseWindow(QWaylandQuickItem *window)
{
    if (!window || !m_windows.contains(window)) return;
    m_windows.removeOne(window);
    m_windows.append(window);
    window->setZ(m_windows.count());
    emit windowRaised(window);
}

void WindowManager::setFocusWindow(QWaylandQuickItem *window)
{
    if (!m_compositor || !m_compositor->seat()) {
        qWarning() << "Compositor or seat not initialized!";
        return;
    }

    if (!isValidFocusTarget(window) && window != nullptr) {
        qWarning() << "非法焦点目标:" << window;
        return;
    }

    if (m_focusedWindow == window) return;

    if (m_focusedWindow && m_focusedWindow->surface() &&
        m_focusedWindow->surface()->client())
    {
        m_compositor->seat()->setKeyboardFocus(nullptr);
    }

    m_focusedWindow = window;
    if (window && window->surface() && window->surface()->client()) {
        if (!m_compositor->seat()->setKeyboardFocus(window->surface())) {
            qWarning() << "Failed to set keyboard focus!";
        }
        raiseWindow(window);
    } else if (window) {
        qWarning() << "Window surface not ready for focus:" << window;
    }

    emit focusChanged(window);
}

void WindowManager::createWindowDecoration(QWaylandQuickItem *clientItem)
{
    if (!clientItem || !m_view) return;

    if (!m_view->engine()) {
        qWarning() << "QML engine not ready!";
        return;
    }

    QQmlComponent component(m_view->engine(), QUrl("qrc:/WindowDecoration.qml"));
    if (component.status() == QQmlComponent::Error) {
        qWarning() << "Component error:" << component.errorString();
        return;
    }

    QObject *decorationObj = component.create();
    QQuickItem *decoration = qobject_cast<QQuickItem*>(decorationObj);

    if (decoration) {
        decoration->setParentItem(clientItem);
        decoration->setProperty("clientItem", QVariant::fromValue(clientItem));
        decoration->setZ(1);
        emit decorationCreated(clientItem);
    } else {
        qWarning() << "Failed to create window decoration";
        delete decorationObj;
    }
}

void WindowManager::removeWindowDecoration(QWaylandQuickItem *clientItem)
{
    if (!clientItem) return;

    QQuickItem *decoration = clientItem->findChild<QQuickItem*>("windowDecoration");
    if (decoration) {
        decoration->deleteLater();
    }
}

bool WindowManager::isValidFocusTarget(QWaylandQuickItem *window) const
{
    return window &&
           window->surface() &&
           window->surface()->client() &&
           m_windows.contains(window);
}
