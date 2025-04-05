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

CC = gcc

CFLAGS += $(shell pkg-config --cflags wlroots-0.18) 
LDFLAGS += $(shell pkg-config --libs wlroots-0.18 wayland-server xkbcommon libdisplay-info) -lQt6WaylandClient -lQt6Core

CFLAGS += -I/usr/include/wayland

CFLAGS += -std=c11 -Wall -Wextra -Wno-unused-parameter -g \
          -DWLR_USE_UNSTABLE \
          -D_POSIX_C_SOURCE=200112L \
          -Wno-declaration-after-statement

SRCS = compositor.c cursor.c init.c input.c output.c popup.c seat.c toplevel.c decoration.c
TARGET = OnatuServer

all: $(TARGET)

$(TARGET): $(SRCS)
	$(CC) $(CFLAGS) $^ -o $@ $(LDFLAGS) -lm -lrt

clean:
	rm -f $(TARGET)

.PHONY: all clean