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

CFLAGS = -std=c11 -Wall -Wextra -Wno-unused-parameter -g \
         -I. \
         -I/usr/include/wlroots-0.18 \
         -I/usr/include/pixman-1 \
         -I/usr/include/libinput \
         -I/usr/include/wayland \
         -I/usr/include/xkbcommon \
         -DWLR_USE_UNSTABLE \
         -D_POSIX_C_SOURCE=200112L \
         -Wno-declaration-after-statement

LDFLAGS = -L/usr/lib/aarch64-linux-gnu \
          -lwlroots-0.18 \
          -lwayland-server \
          -lpixman-1 \
          -lxkbcommon \
          -linput \
          -lseat \
          -lm \
          -lrt

SRCS = \
    compositor.c \
    cursor.c \
    init.c \
    input.c \
    output.c \
    popup.c \
    seat.c \
    toplevel.c

TARGET = onatu

all: $(TARGET)

$(TARGET): $(SRCS)
	$(CC) $(CFLAGS) $^ -o $@ $(LDFLAGS)

clean:
	rm -f $(TARGET)

.PHONY: all clean