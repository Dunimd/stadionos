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

ARCH := $(shell uname -m)
CC = gcc
CFLAGS = -g -fPIC -Wfatal-errors -Wno-error=unused-function -DWLR_USE_UNSTABLE \
         -I/usr/include/pixman-1
LDFLAGS =
LIBS = -lwayland-server -lwlroots -lwayland-cursor -lwayland-egl -lxkbcommon -lpixman-1 -lm -lyaml

SRC_DIRS = ./
SRCS = $(shell find $(SRC_DIRS) -path ./stb -prune -o -name "*.c" -print)
OBJS = $(SRCS:.c=.o)

TARGET = compositor

all: $(TARGET)

$(TARGET): $(OBJS)
	@echo "LINK  $@"
	@$(CC) $(LDFLAGS) -o $@ $^ $(LIBS)
	@echo "\nBuild complete. Output: $(TARGET)"

%.o: %.c
	@echo "CC    $<"
	@$(CC) $(CFLAGS) -c $< -o $@

clean:
	@echo "CLEAN objects and binary"
	@rm -f $(OBJS) $(TARGET)
	@echo "\nClean complete."

.PHONY: all clean