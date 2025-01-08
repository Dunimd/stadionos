# Copyright © 2024-2025 Wenze Wei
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
CFLAGS = -I../include -Wfatal-errors

x86_64_target:
	LDFLAGS = -Lwayland/core/x86-64/ -lsys -lffi -lwayland-client -lwayland-egl -lwayland-server -lwayland-cursor -lEGL -lGLESv2

arm_target:
	LDFLAGS = -Lwayland/core/arm/ -lsys -lffi -lwayland-client -lwayland-egl -lwayland-server -lwayland-cursor -lEGL -lGLESv2

SRCS = $(wildcard *.c)
OBJS = $(SRCS:.c=.o)

TARGET = test

all: $(TARGET)

$(TARGET): $(OBJS)
	$(CC) -o $@ $^ $(LDFLAGS)

%.o: %.c
	@$(CC) $(CFLAGS) -c $< -o $@
	@echo "CC $<"

clean:
	@for obj in $(OBJS) $(TARGET); do \
		rm -f $$obj && echo "CLEAN $$obj"; \
	done
	rm -f file.txt
	@echo "\nDone."

.PHONY: all clean
