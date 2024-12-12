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
CFLAGS = -Wall -I ./ -g

SRCS =  memcmp.c  memmove.c  strcat.c  strcmp.c   strcpy.c   strerror.c  strnact.c  strncpy.c  strrchr.c  strstr.c  \
		strxfrm.c memchr.c   memcpy.c  memset.c   strchr.c   strcoll.c   strcspn.c  strlen.c   strncmp.c  strpbrk.c \
		strspn.c  strtok.c   ctype.c   test.c
OBJS = $(SRCS:.c=.o)  

TARGET = test  

all: $(TARGET)  

$(TARGET): $(OBJS)  
	$(CC) -o $@ $^  

%.o: %.c  
	$(CC) $(CFLAGS) -c $< -o $@  

clean:  
	rm -f $(OBJS) $(TARGET)  

.PHONY: all clean  
