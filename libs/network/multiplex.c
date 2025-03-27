/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

#include "sys/network.h"
#include "../include/malloc.h"
#include <errno.h>
#include <string.h>
#include <arpa/inet.h>

int Sselect(int nfds, Sfd_set *readfds, Sfd_set *writefds,
           Sfd_set *exceptfds, struct timeval *timeout) {
    fd_set rfds, wfds, efds;
    FD_ZERO(&rfds);
    FD_ZERO(&wfds);
    FD_ZERO(&efds);

    if (readfds) {
        for (int i = 0; i < nfds; i++) {
            if (SFD_ISSET(i, *readfds))
                FD_SET(i, &rfds);
        }
    }

    if (writefds) {
        for (int i = 0; i < nfds; i++) {
            if (SFD_ISSET(i, *writefds))
                FD_SET(i, &wfds);
        }
    }

    if (exceptfds) {
        for (int i = 0; i < nfds; i++) {
            if (SFD_ISSET(i, *exceptfds))
                FD_SET(i, &efds);
        }
    }

    int ret = syscall(SYS_select, nfds, 
                     readfds ? &rfds : NULL,
                     writefds ? &wfds : NULL,
                     exceptfds ? &efds : NULL,
                     timeout);
    if (ret < 0) {
        errno = -ret;
        return -1;
    }

    if (readfds) {
        SFD_ZERO(*readfds);
        for (int i = 0; i < nfds; i++) {
            if (FD_ISSET(i, rfds))
                SFD_SET(i, *readfds);
        }
    }

    if (writefds) {
        SFD_ZERO(*writefds);
        for (int i = 0; i < nfds; i++) {
            if (FD_ISSET(i, wfds))
                SFD_SET(i, *writefds);
        }
    }

    if (exceptfds) {
        SFD_ZERO(*exceptfds);
        for (int i = 0; i < nfds; i++) {
            if (FD_ISSET(i, efds))
                SFD_SET(i, *exceptfds);
        }
    }

    return ret;
}

int Spoll(struct pollfd *fds, nfds_t nfds, int timeout) {
    if (!fds || nfds <= 0) {
        errno = EINVAL;
        return -1;
    }

    int ret = syscall(SYS_poll, fds, nfds, timeout);
    if (ret < 0) {
        errno = -ret;
        return -1;
    }
    return ret;
}

int Sepoll_create(int size) {
    if (size <= 0) {
        errno = EINVAL;
        return -1;
    }

    int ret = syscall(SYS_epoll_create, size);
    if (ret < 0) {
        errno = -ret;
        return -1;
    }
    return ret;
}

int Sepoll_ctl(int epfd, int op, int fd, struct epoll_event *event) {
    if (epfd < 0 || fd < 0) {
        errno = EBADF;
        return -1;
    }

    int ret = syscall(SYS_epoll_ctl, epfd, op, fd, event);
    if (ret < 0) {
        errno = -ret;
        return -1;
    }
    return ret;
}

int Sepoll_wait(int epfd, struct epoll_event *events, int maxevents, int timeout) {
    if (epfd < 0 || maxevents <= 0) {
        errno = EINVAL;
        return -1;
    }

    int ret = syscall(SYS_epoll_wait, epfd, events, maxevents, timeout);
    if (ret < 0) {
        errno = -ret;
        return -1;
    }
    return ret;
}
