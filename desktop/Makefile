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
CFLAGS ?= -std=gnu11 -Wall -Wextra -Werror
CFLAGS += -DWLR_USE_UNSTABLE
CFLAGS += $(shell pkg-config --cflags wlroots wayland-server xkbcommon libseat)

# Linker flags
LDFLAGS ?=
LIBS = $(shell pkg-config --libs wlroots wayland-server xkbcommon libseat) \
       -lpixman-1 -ludev

# Build targets
OBJS = compositor.o input.o output.o main.o
TARGET = compositor

.PHONY: all clean

all: $(TARGET)

$(TARGET): $(OBJS)
	$(CC) $(LDFLAGS) -o $@ $^ $(LIBS)

%.o: %.c compositor.h
	$(CC) $(CFLAGS) -c -o $@ $<

clean:
	rm -f $(TARGET) $(OBJS)

