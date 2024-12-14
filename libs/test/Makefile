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
CFLAGS = -L ./ -lsys -Wfatal-errors

SRCS = $(wildcard *.c)
OBJS = $(SRCS:.c=.o)

TARGET = test

all: $(TARGET)

$(TARGET): $(OBJS)
	$(CC) -o $@ $^ -L./ -lsys

%.o: %.c
	@$(CC) $(CFLAGS) -c $< -o $@
	@echo "CC $<"

clean:
	@for obj in $(OBJS) $(TARGET); do \
    		rm -f $$obj && echo "CLEAN $$obj"; \
    	done
	@echo "\nDone."

.PHONY: all clean