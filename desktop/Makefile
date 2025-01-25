# Copyright 2024-2025 Wenze Wei
#
# This file is part of EpochOS.
#
# This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
# You can obtain a copy of the GPL at
# https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
#
# Software distributed under the License is distributed on an "AS IS" basis,
# WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
# the specific language governing rights and limitations under the License.

CC = gcc
CFLAGS = $(shell pkg-config --cflags wlroots wayland-server) -DWLR_USE_UNSTABLE
LIBS = $(shell pkg-config --libs wlroots wayland-server) -lpixman-1 -lm -I/usr/include/pixman-1 -lwayland-server -lwlroots -lEGL -lGLESv2 -lpixman-1 -lxkbcommon -linput -ludev $(pkg-config --cflags --libs wlroots wayland-server) 
OBJS = compositor.o output.o main.o

all: compositor

compositor: $(OBJS)
	$(CC) -o $@ $^ $(LIBS)

%.o: %.c compositor.h
	$(CC) -c $(CFLAGS) -o $@ $<

clean:
	rm -f compositor *.o
