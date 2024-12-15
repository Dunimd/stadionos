# Copyright (c) 2024 Wenze Wei
#
# This file is part of GenesisOS.
#
# This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
# You can obtain a copy of the GPL at
# https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
#
# Software distributed under the License is distributed on an "AS IS" basis,
# WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
# the specific language governing rights and limitations under the License.

CC = gcc
CFLAGS = -g -fPIC -Wfatal-errors

MALLOC_DIR = malloc
STDIO_DIR = stdio
STRING_DIR = string
TIME_DIR = time

MALLOC_SRCS = $(wildcard $(MALLOC_DIR)/*.c)
STDIO_SRCS = $(wildcard $(STDIO_DIR)/*.c)
STRING_SRCS = $(wildcard $(STRING_DIR)/*.c)
TIME_SRCS = $(wildcard $(TIME_DIR)/*.c)

SRCS = $(MALLOC_SRCS) $(STDIO_SRCS) $(STRING_SRCS)
OBJS = $(SRCS:.c=.o)

TARGET = libsys.a

all: $(TARGET)

$(TARGET): $(OBJS)
	@ar rcs $@ $^
	@echo "\nDone."

%.o: %.c
	@$(CC) $(CFLAGS) -c $< -o $@
	@echo "CC $<"

clean:
	@for obj in $(OBJS) $(TARGET); do \
		rm -f $$obj && echo "CLEAN $$obj"; \
	done
	@echo "\nDone."

.PHONY: all clean