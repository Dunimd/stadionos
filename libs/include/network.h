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

#ifndef LIBS_NETWORK_H
#define LIBS_NETWORK_H

#include <stdint.h>

#define SOCK_STREAM 1
#define SOCK_DGRAM  2
#define AF_INET     2
#define PF_INET     AF_INET
#define AF_INET6    10
#define PF_INET6    AF_INET6
#define O_NONBLOCK  04000
#define SFD_ZERO(set) memset(&(set), 0, sizeof(Sfd_set))
#define SFD_SET(fd, set) ((set).bits[(fd)/32] |= (1 << ((fd) % 32)))
#define SFD_ISSET(fd, set) ((set).bits[(fd)/32] & (1 << ((fd) % 32)))
#define POLLIN     0x001
#define POLLPRI    0x002
#define POLLOUT    0x004
#define POLLERR    0x008
#define POLLHUP    0x010
#define POLLNVAL   0x020
#define EPOLL_CTL_ADD 1
#define EPOLL_CTL_DEL 2
#define EPOLL_CTL_MOD 3
#define EPOLLIN     0x001
#define EPOLLPRI    0x002
#define EPOLLOUT    0x004
#define EPOLLERR    0x008
#define EPOLLHUP    0x010
#define EPOLLET     0x80000000


struct in_addr {
    uint32_t s_addr;
};

struct sockaddr {
    unsigned short sa_family;
    char sa_data[14];
};

struct sockaddr_in {
    short          sin_family;
    unsigned short sin_port;
    struct in_addr sin_addr;
    char           sin_zero[8];
};

struct in6_addr {
    uint8_t s6_addr[16];
};

struct sockaddr_in6 {
    short          sin6_family;
    unsigned short sin6_port;
    uint32_t       sin6_flowinfo;
    struct in6_addr sin6_addr;
    uint32_t       sin6_scope_id;
};

typedef struct {
    uint32_t bits[4];
} Sfd_set;

struct pollfd {
    int fd;
    short events;
    short revents;
};

typedef union epoll_data {
    void *ptr;
    int fd;
    uint32_t u32;
    uint64_t u64;
} epoll_data_t;

struct epoll_event {
    uint32_t events;
    epoll_data_t data;
};

int             Ssocket(int domain, int type, int protocol);
int             Sbind(int sockfd, const struct sockaddr *addr, socklen_t addrlen);
int             Slisten(int sockfd, int backlog);
int             Saccept(int sockfd, struct sockaddr *addr, socklen_t *addrlen);
int             Sinet_pton(int af, const char *src, void *dst);
const char     *Sinet_ntop(int af, const void *src, char *dst, size_t size);
struct hostent *Sgethostbyname(const char *name);
struct hostent *Sgethostbyaddr(const void *addr, socklen_t len, int type);
int             Sgetaddrinfo(const char *node, const char *service, const struct addrinfo *hints, struct addrinfo **res);
void            Sfreeaddrinfo(struct addrinfo *ai);
int             Sconnect(int sockfd, const struct sockaddr *addr, socklen_t addrlen);
int             Ssetsockopt(int sockfd, int level, int optname, const void *optval, socklen_t optlen);
int             Sgetsockopt(int sockfd, int level, int optname, void *optval, socklen_t *optlen);
ssize_t         Ssend(int sockfd, const void *buf, size_t len, int flags);
ssize_t         Srecv(int sockfd, void *buf, size_t len, int flags);
int             Sselect(int nfds, Sfd_set *readfds, Sfd_set *writefds, Sfd_set *exceptfds, struct timeval *timeout);
int             Spoll(struct pollfd *fds, nfds_t nfds, int timeout);
int             Sepoll_create(int size);
int             Sepoll_ctl(int epfd, int op, int fd, struct epoll_event *event);
int             Sepoll_wait(int epfd, struct epoll_event *events, int maxevents, int timeout);

#endif // LIBS_NETWORK_H