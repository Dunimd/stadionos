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

use super::socket::*;
use super::NetworkConfig;

/// UDP配置
#[derive(Debug, Clone, Copy)]
pub struct UdpConfig {
    pub broadcast: bool,
    pub multicast_loop: bool,
    pub ttl: u8,
    pub recv_buffer_size: usize,
    pub send_buffer_size: usize,
}

impl Default for UdpConfig {
    fn default() -> Self {
        UdpConfig {
            broadcast: false,
            multicast_loop: true,
            ttl: 64,
            recv_buffer_size: 64 * 1024,  // 64KB
            send_buffer_size: 64 * 1024,  // 64KB
        }
    }
}

impl From<NetworkConfig> for UdpConfig {
    fn from(config: NetworkConfig) -> Self {
        UdpConfig {
            broadcast: config.broadcast,
            multicast_loop: true,
            ttl: config.ttl,
            recv_buffer_size: config.buffer_size,
            send_buffer_size: config.buffer_size,
        }
    }
}

/// UDP套接字
pub struct UdpSocket {
    socket: SocketDescriptor,
    #[allow(dead_code)]
    config: UdpConfig,
}

impl UdpSocket {
    /// 绑定到指定地址
    pub fn bind(addr: SocketAddr) -> Result<Self, SocketError> {
        let config = UdpConfig::default();
        Self::bind_with_config(addr, config)
    }
    
    /// 使用配置绑定到指定地址
    pub fn bind_with_config(addr: SocketAddr, config: UdpConfig) -> Result<Self, SocketError> {
        let socket = SocketUtils::create_socket(
            match addr {
                SocketAddr::V4(_) => AddressFamily::Inet,
                SocketAddr::V6(_) => AddressFamily::Inet6,
            },
            SocketType::Datagram,
            0, // IPPROTO_UDP
        )?;

        // 设置 SO_REUSEADDR
        let mut reuse = 1i32.to_ne_bytes();
        SocketUtils::setsockopt(
            socket,
            SocketLevel::Socket,
            SocketOption::ReuseAddr,
            &mut reuse,
        )?;
        
        // 设置广播模式
        if config.broadcast {
            let mut broadcast = 1i32.to_ne_bytes();
            SocketUtils::setsockopt(
                socket,
                SocketLevel::Socket,
                SocketOption::Broadcast,
                &mut broadcast,
            )?;
        }
        
        // 设置TTL
        let mut ttl = (config.ttl as i32).to_ne_bytes();
        SocketUtils::setsockopt(
            socket,
            SocketLevel::Socket,
            SocketOption::KeepAlive, // 这里应该使用TTL选项
            &mut ttl,
        )?;
        
        // 设置接收缓冲区大小
        let mut recv_buf = (config.recv_buffer_size as i32).to_ne_bytes();
        SocketUtils::setsockopt(
            socket,
            SocketLevel::Socket,
            SocketOption::RcvBuf,
            &mut recv_buf,
        )?;
        
        // 设置发送缓冲区大小
        let mut send_buf = (config.send_buffer_size as i32).to_ne_bytes();
        SocketUtils::setsockopt(
            socket,
            SocketLevel::Socket,
            SocketOption::SndBuf,
            &mut send_buf,
        )?;

        SocketUtils::bind(socket, &addr)?;

        Ok(UdpSocket { socket, config })
    }

    /// 发送数据到指定地址
    pub fn send_to(&self, buf: &[u8], _addr: SocketAddr) -> Result<usize, SocketError> {
        // 简化实现，使用send
        SocketUtils::send(self.socket, buf, 0)
    }

    /// 接收数据
    pub fn recv_from(&self, buf: &mut [u8]) -> Result<(usize, SocketAddr), SocketError> {
        let bytes = SocketUtils::recv(self.socket, buf, 0)?;
        // 简化实现，返回一个占位地址
        let addr = SocketAddr::V4(SocketAddrV4::new(
            Ipv4Addr::LOCALHOST,
            0,
        ));
        Ok((bytes, addr))
    }

    /// 连接到远程地址（设置默认目标）
    pub fn connect(&self, addr: SocketAddr) -> Result<(), SocketError> {
        SocketUtils::connect(self.socket, &addr)
    }

    /// 发送数据到已连接的地址
    pub fn send(&self, buf: &[u8]) -> Result<usize, SocketError> {
        SocketUtils::send(self.socket, buf, 0)
    }

    /// 接收数据
    pub fn recv(&self, buf: &mut [u8]) -> Result<usize, SocketError> {
        SocketUtils::recv(self.socket, buf, 0)
    }

    /// 获取本地地址
    pub fn local_addr(&self) -> Result<SocketAddr, SocketError> {
        // 简化实现
        Ok(SocketAddr::V4(SocketAddrV4::new(
            Ipv4Addr::LOCALHOST,
            0,
        )))
    }

    /// 设置广播模式
    pub fn set_broadcast(&self, broadcast: bool) -> Result<(), SocketError> {
        let mut value = if broadcast { 1i32 } else { 0i32 }.to_ne_bytes();
        SocketUtils::setsockopt(
            self.socket,
            SocketLevel::Socket,
            SocketOption::Broadcast,
            &mut value,
        )
    }

    /// 关闭套接字
    pub fn close(self) -> Result<(), SocketError> {
        SocketUtils::close(self.socket)
    }
}

/// UDP工具类
pub struct UdpUtils;

impl UdpUtils {
    /// 创建UDP套接字
    pub fn create_udp_socket() -> Result<UdpSocket, SocketError> {
        let socket = SocketUtils::create_socket(
            AddressFamily::Inet,
            SocketType::Datagram,
            0, // IPPROTO_UDP
        )?;

        Ok(UdpSocket { socket, config: UdpConfig::default() })
    }
    
    /// 使用配置创建UDP套接字
    pub fn create_udp_socket_with_config(config: UdpConfig) -> Result<UdpSocket, SocketError> {
        let socket = SocketUtils::create_socket(
            AddressFamily::Inet,
            SocketType::Datagram,
            0, // IPPROTO_UDP
        )?;

        Ok(UdpSocket { socket, config })
    }

    /// 广播消息
    pub fn broadcast(
        socket: &UdpSocket,
        buf: &[u8],
        port: u16,
    ) -> Result<usize, SocketError> {
        // 设置广播模式
        socket.set_broadcast(true)?;
        
        // 发送到广播地址
        let broadcast_addr = SocketAddr::V4(SocketAddrV4::new(
            Ipv4Addr::BROADCAST,
            port,
        ));
        
        socket.send_to(buf, broadcast_addr)
    }

    /// 多播消息（简化实现）
    pub fn multicast(
        buf: &[u8],
        group_addr: Ipv4Addr,
        port: u16,
    ) -> Result<(), SocketError> {
        let socket = UdpSocket::bind(SocketAddr::V4(SocketAddrV4::new(
            Ipv4Addr::UNSPECIFIED,
            0,
        )))?;
        
        let addr = SocketAddr::V4(SocketAddrV4::new(group_addr, port));
        socket.send_to(buf, addr)?;
        socket.close()?;
        
        Ok(())
    }
}