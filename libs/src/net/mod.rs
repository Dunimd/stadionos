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

pub mod socket;
pub mod tcp;
pub mod udp;
pub mod dns;
pub mod http;
pub mod quic;
pub mod icmp;
pub mod ip;
pub mod route;
pub mod buffer;
pub mod async_io;

// 重新导出核心类型
pub use socket::{AddressFamily, SocketType, SocketLevel, SocketOption, Ipv4Addr, Ipv6Addr, SocketAddrV4, SocketAddrV6, SocketAddr, SocketError, SocketDescriptor, SocketUtils, NetworkConfig, ProtocolType};

use alloc::string::String;

// 协议实现
pub use udp::{UdpSocket, UdpConfig};
pub use tcp::{TcpListener, TcpStream, TcpConfig};
pub use buffer::{NetworkBuffer, BufferPool, ZeroCopyBuffer};
pub use icmp::{IcmpSocket, IcmpPacket, IcmpType, Icmpv6Type};
pub use route::{RouteTable, RouteEntry, RouteMetric, RouteType};
pub use async_io::{AsyncRead, AsyncWrite, AsyncSocket, PollEvent};
pub use ip::{IpProtocol, IpPacket, Ipv4Header, Ipv6Header, IpVersion};
pub use quic::{QuicConnection, QuicStream, QuicConfig, QuicListener, QuicClient};
pub use dns::{DnsResolver, DnsRecord, DnsRecordType, DnsError, DnsClass, DnsConfig, DnsCacheEntry};
pub use http::{HttpClient, HttpServer, HttpRequest, HttpResponse, HttpMethod, HttpStatus, HttpVersion, HttpHeaders, WebSocket, HttpConfig};

/// 初始化网络模块
pub fn init_network() {
    // 初始化DNS解析器
    dns::init_dns_resolver();
    
    // 初始化路由表
    route::init_route_table();
    
    // 初始化缓冲区池
    buffer::init_buffer_pool();
    
    // 初始化异步IO系统
    async_io::init_async_io();
    
    // 初始化QUIC协议栈
    quic::init_quic_stack();
    
    // 注册网络设备
    register_network_devices();
}

/// 注册网络设备
fn register_network_devices() {
    // 这里可以注册以太网、WiFi、蓝牙等网络设备
    // 实际实现会在设备管理模块中完成
}

/// 网络统计信息
#[derive(Debug, Clone, Copy)]
pub struct NetworkStats {
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub packets_sent: u64,
    pub packets_received: u64,
    pub errors: u64,
    pub dropped: u64,
}

impl NetworkStats {
    pub fn new() -> Self {
        NetworkStats {
            bytes_sent: 0,
            bytes_received: 0,
            packets_sent: 0,
            packets_received: 0,
            errors: 0,
            dropped: 0,
        }
    }
    
    pub fn reset(&mut self) {
        *self = NetworkStats::new();
    }
}

/// 全局网络管理器
pub struct NetworkManager {
    stats: NetworkStats,
    config: NetworkConfig,
}

impl NetworkManager {
    pub fn new() -> Self {
        NetworkManager {
            stats: NetworkStats::new(),
            config: NetworkConfig::default(),
        }
    }
    
    pub fn get_stats(&self) -> NetworkStats {
        self.stats
    }
    
    pub fn update_config(&mut self, config: NetworkConfig) {
        self.config = config;
    }
    
    pub fn get_config(&self) -> NetworkConfig {
        self.config
    }
}

/// 网络工具类
pub struct NetworkUtils;

impl NetworkUtils {
    /// 检查端口是否可用
    pub fn is_port_available(port: u16) -> bool {
        // 简化实现：假设端口可用
        port > 1024 && port < 65535
    }

    /// 获取本地主机名
    pub fn get_hostname() -> Result<String, SocketError> {
        // 简化实现
        Ok(String::from("localhost"))
    }

    /// 获取本地IP地址
    pub fn get_local_ip() -> Result<Ipv4Addr, SocketError> {
        // 简化实现
        Ok(Ipv4Addr::LOCALHOST)
    }

    /// 检查网络连接
    pub fn check_connection(_addr: SocketAddr, _timeout: core::time::Duration) -> bool {
        // 简化实现：假设连接成功
        true
    }
}

// C兼容的网络API
#[no_mangle]
pub extern "C" fn stadion_socket(family: i32, socket_type: i32, protocol: i32) -> i32 {
    let socket = match SocketUtils::create_socket(
        AddressFamily::from_raw(family as u16),
        SocketType::from_raw(socket_type as u32),
        protocol,
    ) {
        Ok(s) => s.raw(),
        Err(e) => e as i32,
    };
    socket
}

#[no_mangle]
pub extern "C" fn stadion_bind(sockfd: i32, addr: *const u8, _addrlen: u32) -> i32 {
    if addr.is_null() {
        return SocketError::InvalidArgument as i32;
    }

    // 简化实现：假设是IPv4地址
    let Some(socket) = SocketDescriptor::new(sockfd) else {
        return SocketError::BadFileDescriptor as i32;
    };
    
    let v4_addr = unsafe { *(addr as *const SocketAddrV4) };
    let socket_addr = SocketAddr::V4(v4_addr);

    match SocketUtils::bind(socket, &socket_addr) {
        Ok(_) => 0,
        Err(e) => e as i32,
    }
}

#[no_mangle]
pub extern "C" fn stadion_listen(sockfd: i32, backlog: i32) -> i32 {
    let Some(socket) = SocketDescriptor::new(sockfd) else {
        return SocketError::BadFileDescriptor as i32;
    };
    
    match SocketUtils::listen(socket, backlog) {
        Ok(_) => 0,
        Err(e) => e as i32,
    }
}

#[no_mangle]
pub extern "C" fn stadion_accept(sockfd: i32, _addr: *mut u8, _addrlen: *mut u32) -> i32 {
    let Some(socket) = SocketDescriptor::new(sockfd) else {
        return SocketError::BadFileDescriptor as i32;
    };
    
    match SocketUtils::accept(socket) {
        Ok((client_socket, _)) => client_socket.raw(),
        Err(e) => e as i32,
    }
}

#[no_mangle]
pub extern "C" fn stadion_connect(sockfd: i32, addr: *const u8, _addrlen: u32) -> i32 {
    if addr.is_null() {
        return SocketError::InvalidArgument as i32;
    }

    let Some(socket) = SocketDescriptor::new(sockfd) else {
        return SocketError::BadFileDescriptor as i32;
    };
    
    // 简化实现：假设是IPv4地址
    let v4_addr = unsafe { *(addr as *const SocketAddrV4) };
    let socket_addr = SocketAddr::V4(v4_addr);

    match SocketUtils::connect(socket, &socket_addr) {
        Ok(_) => 0,
        Err(e) => e as i32,
    }
}

#[no_mangle]
pub extern "C" fn stadion_send(sockfd: i32, buf: *const u8, len: usize, flags: i32) -> i32 {
    if buf.is_null() {
        return SocketError::InvalidArgument as i32;
    }

    let Some(socket) = SocketDescriptor::new(sockfd) else {
        return SocketError::BadFileDescriptor as i32;
    };
    
    let buffer = unsafe { core::slice::from_raw_parts(buf, len) };
    
    match SocketUtils::send(socket, buffer, flags) {
        Ok(bytes) => bytes as i32,
        Err(e) => e as i32,
    }
}

#[no_mangle]
pub extern "C" fn stadion_recv(sockfd: i32, buf: *mut u8, len: usize, flags: i32) -> i32 {
    if buf.is_null() {
        return SocketError::InvalidArgument as i32;
    }

    let Some(socket) = SocketDescriptor::new(sockfd) else {
        return SocketError::BadFileDescriptor as i32;
    };
    
    let buffer = unsafe { core::slice::from_raw_parts_mut(buf, len) };
    
    match SocketUtils::recv(socket, buffer, flags) {
        Ok(bytes) => bytes as i32,
        Err(e) => e as i32,
    }
}



/// 网络模块初始化（避免与外部同名符号冲突）
pub fn init_network_module() {
    // TODO: Implement network initialization
}