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

use core::mem;
use core::time::Duration;
use crate::sys::syscall as sys;

/// 地址族
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum AddressFamily {
    Unspecified = 0,
    Inet = 2,      // AF_INET
    Inet6 = 10,    // AF_INET6
    Unix = 1,      // AF_UNIX
    Netlink = 16,  // AF_NETLINK
    Packet = 17,   // AF_PACKET
}

impl AddressFamily {
    pub fn from_raw(value: u16) -> Self {
        match value {
            2 => AddressFamily::Inet,
            10 => AddressFamily::Inet6,
            1 => AddressFamily::Unix,
            16 => AddressFamily::Netlink,
            17 => AddressFamily::Packet,
            _ => AddressFamily::Unspecified,
        }
    }
}

/// 套接字类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum SocketType {
    Stream = 1,    // SOCK_STREAM
    Datagram = 2,  // SOCK_DGRAM
    Raw = 3,       // SOCK_RAW
    SeqPacket = 5, // SOCK_SEQPACKET
}

impl SocketType {
    pub fn from_raw(value: u32) -> Self {
        match value {
            1 => SocketType::Stream,
            2 => SocketType::Datagram,
            3 => SocketType::Raw,
            5 => SocketType::SeqPacket,
            _ => SocketType::Stream,
        }
    }
}

/// 套接字选项级别
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SocketLevel {
    Socket = 1,    // SOL_SOCKET
    Tcp = 6,       // IPPROTO_TCP
    Udp = 17,      // IPPROTO_UDP
    Ip = 0,        // IPPROTO_IP
    Ipv6 = 41,     // IPPROTO_IPV6
}

/// 套接字选项
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SocketOption {
    ReuseAddr = 2,     // SO_REUSEADDR
    ReusePort = 15,    // SO_REUSEPORT
    KeepAlive = 9,     // SO_KEEPALIVE
    Broadcast = 6,     // SO_BROADCAST
    Linger = 13,       // SO_LINGER
    SndBuf = 7,        // SO_SNDBUF
    RcvBuf = 8,        // SO_RCVBUF
    SndTimeout = 21,   // SO_SNDTIMEO
    RcvTimeout = 20,   // SO_RCVTIMEO
    Error = 4,         // SO_ERROR
    NoDelay = 1,       // TCP_NODELAY
    QuickAck = 12,     // TCP_QUICKACK
    Cork = 3,          // TCP_CORK
    Syncnt = 100,      // TCP_SYNCNT
    DeferAccept = 101, // TCP_DEFER_ACCEPT
}

/// 网络配置
#[derive(Debug, Clone, Copy)]
pub struct NetworkConfig {
    pub buffer_size: usize,
    pub timeout: Duration,
    pub keepalive: bool,
    pub nodelay: bool,
    pub reuse_addr: bool,
    pub reuse_port: bool,
    pub broadcast: bool,
    pub ttl: u8,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        NetworkConfig {
            buffer_size: 64 * 1024, // 64KB
            timeout: Duration::from_secs(30),
            keepalive: true,
            nodelay: false,
            reuse_addr: true,
            reuse_port: false,
            broadcast: false,
            ttl: 64,
        }
    }
}

/// 协议类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ProtocolType {
    Tcp = 6,   // IPPROTO_TCP
    Udp = 17,  // IPPROTO_UDP
    Icmp = 1,  // IPPROTO_ICMP
    Raw = 255, // IPPROTO_RAW
}

/// IPv4地址
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ipv4Addr {
    pub octets: [u8; 4],
}

impl Ipv4Addr {
    pub const LOCALHOST: Ipv4Addr = Ipv4Addr { octets: [127, 0, 0, 1] };
    pub const UNSPECIFIED: Ipv4Addr = Ipv4Addr { octets: [0, 0, 0, 0] };
    pub const BROADCAST: Ipv4Addr = Ipv4Addr { octets: [255, 255, 255, 255] };

    pub fn new(a: u8, b: u8, c: u8, d: u8) -> Self {
        Ipv4Addr { octets: [a, b, c, d] }
    }

    pub fn from_u32(addr: u32) -> Self {
        Ipv4Addr {
            octets: [
                (addr >> 24) as u8,
                (addr >> 16) as u8,
                (addr >> 8) as u8,
                addr as u8,
            ],
        }
    }

    pub fn to_u32(&self) -> u32 {
        ((self.octets[0] as u32) << 24)
            | ((self.octets[1] as u32) << 16)
            | ((self.octets[2] as u32) << 8)
            | (self.octets[3] as u32)
    }

    pub fn is_loopback(&self) -> bool {
        self.octets[0] == 127
    }

    pub fn is_private(&self) -> bool {
        match self.octets[0] {
            10 => true,
            172 => self.octets[1] >= 16 && self.octets[1] < 32,
            192 => self.octets[1] == 168,
            _ => false,
        }
    }
}

/// IPv6地址
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ipv6Addr {
    pub segments: [u16; 8],
}

impl Ipv6Addr {
    pub const LOCALHOST: Ipv6Addr = Ipv6Addr {
        segments: [0, 0, 0, 0, 0, 0, 0, 1],
    };
    pub const UNSPECIFIED: Ipv6Addr = Ipv6Addr {
        segments: [0, 0, 0, 0, 0, 0, 0, 0],
    };

    pub fn new(segments: [u16; 8]) -> Self {
        Ipv6Addr { segments }
    }

    pub fn is_loopback(&self) -> bool {
        self.segments == [0, 0, 0, 0, 0, 0, 0, 1]
    }

    pub fn is_unspecified(&self) -> bool {
        self.segments == [0, 0, 0, 0, 0, 0, 0, 0]
    }
}

/// Socket地址 - IPv4
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SocketAddrV4 {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: u32,
    pub sin_zero: [u8; 8],
}

impl SocketAddrV4 {
    pub fn new(ip: Ipv4Addr, port: u16) -> Self {
        SocketAddrV4 {
            sin_family: AddressFamily::Inet as u16,
            sin_port: port.to_be(),
            sin_addr: ip.to_u32(),
            sin_zero: [0; 8],
        }
    }

    pub fn ip(&self) -> Ipv4Addr {
        Ipv4Addr::from_u32(self.sin_addr)
    }

    pub fn port(&self) -> u16 {
        u16::from_be(self.sin_port)
    }
}

/// Socket地址 - IPv6
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SocketAddrV6 {
    pub sin6_family: u16,
    pub sin6_port: u16,
    pub sin6_flowinfo: u32,
    pub sin6_addr: [u16; 8],
    pub sin6_scope_id: u32,
}

impl SocketAddrV6 {
    pub fn new(ip: Ipv6Addr, port: u16) -> Self {
        SocketAddrV6 {
            sin6_family: AddressFamily::Inet6 as u16,
            sin6_port: port.to_be(),
            sin6_flowinfo: 0,
            sin6_addr: ip.segments,
            sin6_scope_id: 0,
        }
    }

    pub fn ip(&self) -> Ipv6Addr {
        Ipv6Addr::new(self.sin6_addr)
    }

    pub fn port(&self) -> u16 {
        u16::from_be(self.sin6_port)
    }
}

/// 通用Socket地址
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketAddr {
    V4(SocketAddrV4),
    V6(SocketAddrV6),
}

impl SocketAddr {
    pub fn new_v4(ip: Ipv4Addr, port: u16) -> Self {
        SocketAddr::V4(SocketAddrV4::new(ip, port))
    }

    pub fn new_v6(ip: Ipv6Addr, port: u16) -> Self {
        SocketAddr::V6(SocketAddrV6::new(ip, port))
    }

    pub fn port(&self) -> u16 {
        match self {
            SocketAddr::V4(addr) => addr.port(),
            SocketAddr::V6(addr) => addr.port(),
        }
    }

    pub fn is_ipv4(&self) -> bool {
        matches!(self, SocketAddr::V4(_))
    }

    pub fn is_ipv6(&self) -> bool {
        matches!(self, SocketAddr::V6(_))
    }
}

/// 套接字错误码
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SocketError {
    Success = 0,
    BadFileDescriptor = -9,
    AddressInUse = -98,
    AddressNotAvailable = -99,
    NetworkUnreachable = -101,
    ConnectionRefused = -111,
    ConnectionReset = -104,
    ConnectionAborted = -103,
    ConnectionTimedOut = -110,
    HostUnreachable = -113,
    WouldBlock = -11,
    InvalidArgument = -22,
    NoBufferSpace = -105,
    OperationNotSupported = -95,
}

/// 套接字描述符
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SocketDescriptor(pub i32);

impl SocketDescriptor {
    pub fn new(fd: i32) -> Option<Self> {
        if fd >= 0 {
            Some(SocketDescriptor(fd))
        } else {
            None
        }
    }

    pub fn raw(&self) -> i32 {
        self.0
    }

    pub fn close(&self) -> Result<(), SocketError> {
        let result = unsafe { sys::sys_close(self.0) };
        if result == 0 {
            Ok(())
        } else {
            Err(SocketError::from_raw(result as isize))
        }
    }
}

impl SocketError {
    pub fn from_raw(error: isize) -> Self {
        match error {
            -9 => SocketError::BadFileDescriptor,
            -98 => SocketError::AddressInUse,
            -99 => SocketError::AddressNotAvailable,
            -101 => SocketError::NetworkUnreachable,
            -111 => SocketError::ConnectionRefused,
            -104 => SocketError::ConnectionReset,
            -103 => SocketError::ConnectionAborted,
            -110 => SocketError::ConnectionTimedOut,
            -113 => SocketError::HostUnreachable,
            -11 => SocketError::WouldBlock,
            -22 => SocketError::InvalidArgument,
            -105 => SocketError::NoBufferSpace,
            -95 => SocketError::OperationNotSupported,
            _ => SocketError::InvalidArgument,
        }
    }
}

/// 套接字工具类
pub struct SocketUtils;

impl SocketUtils {
    /// 创建套接字
    pub fn create_socket(
        family: AddressFamily,
        socket_type: SocketType,
        protocol: i32,
    ) -> Result<SocketDescriptor, SocketError> {
        let fd = unsafe {
            sys::sys_socket(family as i32, socket_type as i32, protocol)
        };
        
        if fd >= 0 {
            Ok(SocketDescriptor(fd))
        } else {
            Err(SocketError::from_raw(fd as isize))
        }
    }

    /// 绑定套接字到地址
    pub fn bind(
        socket: SocketDescriptor,
        addr: &SocketAddr,
    ) -> Result<(), SocketError> {
        let result = match addr {
            SocketAddr::V4(addr) => unsafe {
                sys::sys_bind(
                    socket.raw(),
                    addr as *const _ as *const _,
                    mem::size_of::<SocketAddrV4>() as u32,
                )
            },
            SocketAddr::V6(addr) => unsafe {
                sys::sys_bind(
                    socket.raw(),
                    addr as *const _ as *const _,
                    mem::size_of::<SocketAddrV6>() as u32,
                )
            },
        };

        if result == 0 {
            Ok(())
        } else {
            Err(SocketError::from_raw(result as isize))
        }
    }

    /// 监听连接
    pub fn listen(socket: SocketDescriptor, backlog: i32) -> Result<(), SocketError> {
        let result = unsafe { sys::sys_listen(socket.raw(), backlog) };
        if result == 0 {
            Ok(())
        } else {
            Err(SocketError::from_raw(result as isize))
        }
    }

    /// 接受连接
    pub fn accept(
        socket: SocketDescriptor,
    ) -> Result<(SocketDescriptor, SocketAddr), SocketError> {
        let mut addr: SocketAddrV4 = unsafe { mem::zeroed() };
        let mut addr_len = mem::size_of::<SocketAddrV4>() as u32;
        
        let fd = unsafe {
            sys::sys_accept(
                socket.raw(),
                &mut addr as *mut _ as *mut _,
                &mut addr_len,
            )
        };

        if fd >= 0 {
            Ok((SocketDescriptor(fd), SocketAddr::V4(addr)))
        } else {
            Err(SocketError::from_raw(fd as isize))
        }
    }

    /// 连接到远程地址
    pub fn connect(
        socket: SocketDescriptor,
        addr: &SocketAddr,
    ) -> Result<(), SocketError> {
        let result = match addr {
            SocketAddr::V4(addr) => unsafe {
                sys::sys_connect(
                    socket.raw(),
                    addr as *const _ as *const _,
                    mem::size_of::<SocketAddrV4>() as u32,
                )
            },
            SocketAddr::V6(addr) => unsafe {
                sys::sys_connect(
                    socket.raw(),
                    addr as *const _ as *const _,
                    mem::size_of::<SocketAddrV6>() as u32,
                )
            },
        };

        if result == 0 {
            Ok(())
        } else {
            Err(SocketError::from_raw(result as isize))
        }
    }

    /// 设置套接字选项
    pub fn setsockopt(
        socket: SocketDescriptor,
        level: SocketLevel,
        option: SocketOption,
        value: &[u8],
    ) -> Result<(), SocketError> {
        let result = unsafe {
            sys::sys_setsockopt(
                socket.raw(),
                level as i32,
                option as i32,
                value.as_ptr() as *const _,
                value.len() as u32,
            )
        };

        if result == 0 {
            Ok(())
        } else {
            Err(SocketError::from_raw(result as isize))
        }
    }

    /// 获取套接字选项
    pub fn getsockopt(
        socket: SocketDescriptor,
        level: SocketLevel,
        option: SocketOption,
        value: &mut [u8],
    ) -> Result<(), SocketError> {
        let mut opt_len = value.len() as u32;
        let result = unsafe {
            sys::sys_getsockopt(
                socket.raw(),
                level as i32,
                option as i32,
                value.as_mut_ptr() as *mut _,
                &mut opt_len,
            )
        };

        if result == 0 {
            Ok(())
        } else {
            Err(SocketError::from_raw(result as isize))
        }
    }

    /// 发送数据
    pub fn send(
        socket: SocketDescriptor,
        buffer: &[u8],
        flags: i32,
    ) -> Result<usize, SocketError> {
        let result = unsafe {
            sys::sys_send(
                socket.raw(),
                buffer.as_ptr() as *const _,
                buffer.len(),
                flags,
            )
        };

        if result >= 0 {
            Ok(result as usize)
        } else {
            Err(SocketError::from_raw(result as isize))
        }
    }

    /// 接收数据
    pub fn recv(
        socket: SocketDescriptor,
        buffer: &mut [u8],
        flags: i32,
    ) -> Result<usize, SocketError> {
        let result = unsafe {
            sys::sys_recv(
                socket.raw(),
                buffer.as_mut_ptr() as *mut _,
                buffer.len(),
                flags,
            )
        };

        if result >= 0 {
            Ok(result as usize)
        } else {
            Err(SocketError::from_raw(result as isize))
        }
    }

    /// 关闭套接字
    pub fn close(socket: SocketDescriptor) -> Result<(), SocketError> {
        socket.close()
    }
}