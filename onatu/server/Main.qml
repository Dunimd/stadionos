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

import QtQuick
import QtWayland.Compositor

Item {
    width: 1280
    height: 720

    Rectangle {
        anchors.fill: parent
        color: "#1E1E2E"
        Text {
            anchors.centerIn: parent
            text: qsTr("🚀 Onatu 桌面环境已启动\n") +
                  qsTr("窗口数: ") + windowManager.windowCount
            color: "white"
            font.pixelSize: 28
            horizontalAlignment: Text.AlignHCenter
        }
    }

    Item {
        id: clientWindows
        objectName: "clientWindows"
        anchors.fill: parent
        anchors.margins: 20
    }

    MouseArea {
        anchors.fill: parent
        onClicked: windowManager.setFocusWindow(null)
    }
}
