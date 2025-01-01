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

MALLOC_DIR  = malloc
STDIO_DIR   = stdio
STRING_DIR  = string
TIME_DIR    = time
MATH_DIR    = math
ERROR_DIR   = error
FS_DIR      = fs
PROCESS_DIR = process
LPI_DIR     = lpi

MALLOC_SRCS  = $(wildcard $(MALLOC_DIR)/*.c)
STDIO_SRCS   = $(wildcard $(STDIO_DIR)/*.c)
STRING_SRCS  = $(wildcard $(STRING_DIR)/*.c)
TIME_SRCS    = $(wildcard $(TIME_DIR)/*.c)
ERROR_SRCS   = $(wildcard $(ERROR_DIR)/*.c)
MATH_SRCS    = $(wildcard $(MATH_DIR)/*.c)
FS_SRCS      = $(wildcard $(FS_DIR)/*.c)
PROCESS_SRCS = $(wildcard $(PROCESS_DIR)/*.c)
LPI_SRCS     = $(wildcard $(LPI_DIR)/*.c)

SRCS = $(MALLOC_SRCS) $(STDIO_SRCS) $(STRING_SRCS) $(TIME_SRCS) $(ERROR_SRCS) $(MATH_SRCS) $(FS_SRCS) $(PROCESS_SRCS) $(LPI_SRCS)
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
