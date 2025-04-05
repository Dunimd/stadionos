# Copyright 2024-2025 Wenze Wei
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

CXX := g++
MOC := moc-qt6
WAYLAND_SCANNER := wayland-scanner

TARGET := OnatuDesktop
PROTOCOL := protocols/OnatuShell.xml
PROTOCOL_GEN_DIR := core/protocols

SRC_DIRS := core panel
MOC_DIR := moc

SOURCES := $(shell find $(SRC_DIRS) -name '*.cpp')
MOC_SRCS := $(patsubst %.h, $(MOC_DIR)/%.moc.cpp, $(shell find $(SRC_DIRS) -name '*.h'))
OBJECTS := $(SOURCES:.cpp=.o) $(MOC_SRCS:.cpp=.o)

QT_FLAGS := $(shell pkg-config --cflags Qt6Core Qt6Gui Qt6Widgets)
WAYLAND_FLAGS := $(shell pkg-config --cflags wayland-client)
INCLUDES := -I. -Icore $(QT_FLAGS) $(WAYLAND_FLAGS)
LIBS := $(shell pkg-config --libs Qt6Core Qt6Gui Qt6Widgets wayland-client)
CXXFLAGS := -std=c++17 -fPIC $(INCLUDES)

.PHONY: all clean run

all: protocol-gen $(TARGET)

$(TARGET): $(OBJECTS) main.o
	$(CXX) $^ -o $@ $(LIBS)

protocol-gen:
	@mkdir -p $(PROTOCOL_GEN_DIR)
	$(WAYLAND_SCANNER) client-header $(PROTOCOL) $(PROTOCOL_GEN_DIR)/OnatuShellClient.h
	$(WAYLAND_SCANNER) private-code $(PROTOCOL) $(PROTOCOL_GEN_DIR)/OnatuShellImpl.c
	sed -i 's/_//g' $(PROTOCOL_GEN_DIR)/*

$(MOC_DIR)/%.moc.cpp: %.h
	@mkdir -p $(dir $@)
	$(MOC) $< -o $@

%.o: %.cpp
	$(CXX) $(CXXFLAGS) -c $< -o $@

clean:
	rm -rf $(MOC_DIR)
	find . -name '*.o' -delete
	rm -f $(TARGET)
	rm -f $(PROTOCOL_GEN_DIR)/*

run: all
	./$(TARGET)