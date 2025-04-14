# Copyright © 2024-2025 Wenze Wei
#
# This file is part of StadionOS.
#
# This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
# You can obtain a copy of the GPL at
# https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
#
# Software distributed under the License is distributed on an "AS IS" basis,
# WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
# the specific language governing rights and limitations under the License.

cmake_minimum_required(VERSION 3.16)

project(OnatuServer VERSION 0.1 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTORCC ON)

find_package(Qt6 REQUIRED COMPONENTS Gui WaylandCompositor Quick)

qt_standard_project_setup(REQUIRES 6.9)

set(QML_FILES
    qml/Main.qml
    qml/WindowDecoration.qml
)

set(RESOURCE_FILES
    resources/resources.qrc
)

qt_add_executable(OnatuServer
    windowmanager.cpp
    windowmanager.h
    compositor.cpp
    compositor.h
    main.cpp
    ${RESOURCE_FILES}
)

qt_add_qml_module(OnatuServer
    URI Onatu.Compositor
    VERSION 1.0
    QML_FILES ${QML_FILES}
    RESOURCES ${RESOURCE_FILES}
)

set_target_properties(OnatuServer PROPERTIES
    MACOSX_BUNDLE_BUNDLE_VERSION ${PROJECT_VERSION}
    MACOSX_BUNDLE_SHORT_VERSION_STRING ${PROJECT_VERSION_MAJOR}.${PROJECT_VERSION_MINOR}
    MACOSX_BUNDLE TRUE
    WIN32_EXECUTABLE TRUE
)

target_link_libraries(OnatuServer
    PRIVATE
    Qt6::Gui
    Qt6::Quick
    Qt6::WaylandCompositor
    OpenGL::GL
)

include(GNUInstallDirs)
install(TARGETS OnatuServer
    BUNDLE DESTINATION .
    LIBRARY DESTINATION ${CMAKE_INSTALL_LIBDIR}
    RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR}
)
