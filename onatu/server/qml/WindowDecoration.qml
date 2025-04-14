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

import QtQuick 2.15
import QtQuick.Controls 2.15

Rectangle {
    id: windowDecoration
    objectName: "windowDecoration"
    property var clientItem

    width: clientItem ? clientItem.width : 0
    height: 30
    color: "#3A3A4A"
    radius: 4
    visible: clientItem && clientItem.surface

    DragHandler {
        target: null
        onActiveChanged: if (active) {
            windowManager.startMoveWindow(clientItem)
        } else {
            windowManager.endMoveWindow()
        }
    }

    Text {
        anchors.left: parent.left
        anchors.leftMargin: 10
        anchors.verticalCenter: parent.verticalCenter
        text: clientItem && clientItem.surface ?
              (clientItem.surface.client.processName || "Unknown Window") : ""
        color: "white"
    }

    Button {
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        width: 30
        height: 30
        text: "×"
        onClicked: {
            if (clientItem && clientItem.surface && clientItem.surface.client) {
                if (clientItem.surface.resourceMap["xdg_surface"]) {
                    var xdgSurface = clientItem.surface.resourceMap["xdg_surface"][0]
                    if (xdgSurface.sendClose) {
                        xdgSurface.sendClose()
                    }
                }
            }
        }
    }
    Connections {
        target: clientItem
        function onWidthChanged() { windowDecoration.width = clientItem.width }
    }
}
