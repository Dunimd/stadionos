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
use crate::net::socket::Ipv4Addr;
use crate::net::socket::{SocketAddr, SocketAddrV4};

/// TCP配置
#[derive(Debug, Clone, Copy)]
pub struct TcpConfig {
    pub nodelay: bool,
    pub keepalive: bool,
    pub keepalive_time: u32,
    pub keepalive_interval: u32,
    pub keepalive_probes: u32,
    pub backlog: i32,
    pub recv_buffer_size: usize,
    pub send_buffer_size: usize,
    pub linger: Option<u32>,
}

impl Default for TcpConfig {
    fn default() -> Self {
        TcpConfig {
            nodelay: true,
            keepalive: true,
            keepalive_time: 7200,    // 2小时
            keepalive_interval: 75,   // 75秒
            keepalive_probes: 9,      // 9次探测
            backlog: 128,
            recv_buffer_size: 64 * 1024,  // 64KB
            send_buffer_size: 64 * 1024,  // 64KB
            linger: Some(30),           // 30秒
        }
    }
}

impl From<NetworkConfig> for TcpConfig {
    fn from(config: NetworkConfig) -> Self {
        TcpConfig {
            nodelay: config.nodelay,
            keepalive: config.keepalive,
            keepalive_time: 7200,
            keepalive_interval: 75,
            keepalive_probes: 9,
            backlog: 128,
            recv_buffer_size: config.buffer_size,
            send_buffer_size: config.buffer_size,
            linger: Some(config.timeout.as_secs() as u32),
        }
    }
}

/// TCP监听器
pub struct TcpListener {
    socket: SocketDescriptor,
    config: TcpConfig,
}

impl TcpListener {
    /// 绑定到指定地址
    pub fn bind(addr: SocketAddr) -> Result<Self, SocketError> {
        let config = TcpConfig::default();
        Self::bind_with_config(addr, config)
    }
    
    /// 使用配置绑定到指定地址
    pub fn bind_with_config(addr: SocketAddr, config: TcpConfig) -> Result<Self, SocketError> {
        let socket = SocketUtils::create_socket(
            match addr {
                SocketAddr::V4(_) => AddressFamily::Inet,
                SocketAddr::V6(_) => AddressFamily::Inet6,
            },
            SocketType::Stream,
            0, // IPPROTO_TCP
        )?;

        // 设置 SO_REUSEADDR
        let mut reuse = 1i32.to_ne_bytes();
        SocketUtils::setsockopt(
            socket,
            SocketLevel::Socket,
            SocketOption::ReuseAddr,
            &mut reuse,
        )?;
        
        // 设置 SO_REUSEPORT（如果支持）
        if config.nodelay {
            let mut nodelay = 1i32.to_ne_bytes();
            SocketUtils::setsockopt(
                socket,
                SocketLevel::Tcp,
                SocketOption::NoDelay,
                &mut nodelay,
            )?;
        }
        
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
        SocketUtils::listen(socket, config.backlog)?;

        Ok(TcpListener { socket, config })
    }

    /// 接受连接
    pub fn accept(&self) -> Result<TcpStream, SocketError> {
        let (client_socket, _) = SocketUtils::accept(self.socket)?;
        Ok(TcpStream {
            socket: client_socket,
            config: self.config.clone(),
        })
    }

    /// 获取本地地址
    pub fn local_addr(&self) -> Result<SocketAddr, SocketError> {
        // 简化实现，返回一个占位值
        Ok(SocketAddr::V4(SocketAddrV4::new(
            Ipv4Addr::LOCALHOST,
            0,
        )))
    }

    /// 关闭监听器
    pub fn close(self) -> Result<(), SocketError> {
        SocketUtils::close(self.socket)
    }
}

/// TCP流
pub struct TcpStream {
    socket: SocketDescriptor,
    #[allow(dead_code)]
    config: TcpConfig,
}

impl TcpStream {
    /// 连接到远程地址
    pub fn connect(addr: SocketAddr) -> Result<Self, SocketError> {
        let config = TcpConfig::default();
        Self::connect_with_config(addr, config)
    }
    
    /// 使用配置连接到远程地址
    pub fn connect_with_config(addr: SocketAddr, config: TcpConfig) -> Result<Self, SocketError> {
        let socket = SocketUtils::create_socket(
            match addr {
                SocketAddr::V4(_) => AddressFamily::Inet,
                SocketAddr::V6(_) => AddressFamily::Inet6,
            },
            SocketType::Stream,
            0, // IPPROTO_TCP
        )?;

        // 设置 TCP_NODELAY
        if config.nodelay {
            let mut nodelay = 1i32.to_ne_bytes();
            SocketUtils::setsockopt(
                socket,
                SocketLevel::Tcp,
                SocketOption::NoDelay,
                &mut nodelay,
            )?;
        }
        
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
        
        // 设置SO_KEEPALIVE
        if config.keepalive {
            let mut keepalive = 1i32.to_ne_bytes();
            SocketUtils::setsockopt(
                socket,
                SocketLevel::Socket,
                SocketOption::KeepAlive,
                &mut keepalive,
            )?;
        }

        SocketUtils::connect(socket, &addr)?;

        Ok(TcpStream { socket, config })
    }

    /// 读取数据
    pub fn read(&self, buf: &mut [u8]) -> Result<usize, SocketError> {
        SocketUtils::recv(self.socket, buf, 0)
    }

    /// 写入数据
    pub fn write(&self, buf: &[u8]) -> Result<usize, SocketError> {
        SocketUtils::send(self.socket, buf, 0)
    }

    /// 获取本地地址
    pub fn local_addr(&self) -> Result<SocketAddr, SocketError> {
        // 简化实现
        Ok(SocketAddr::V4(SocketAddrV4::new(
            Ipv4Addr::LOCALHOST,
            0,
        )))
    }

    /// 获取远程地址
    pub fn peer_addr(&self) -> Result<SocketAddr, SocketError> {
        // 简化实现
        Ok(SocketAddr::V4(SocketAddrV4::new(
            Ipv4Addr::LOCALHOST,
            0,
        )))
    }

    /// 设置读取超时
    pub fn set_read_timeout(&self, timeout: Option<core::time::Duration>) -> Result<(), SocketError> {
        if let Some(duration) = timeout {
            let secs = duration.as_secs() as i64;
            let usecs = duration.subsec_micros() as i64;
            let timeval = [secs, usecs];
            let mut buf = [0u8; 16]; // 足够存储timeval
            let buf_len = core::mem::size_of::<[i64; 2]>();
            unsafe {
                core::ptr::copy_nonoverlapping(
                    &timeval as *const _ as *const u8,
                    buf.as_mut_ptr(),
                    buf_len,
                );
            }
            SocketUtils::setsockopt(
                self.socket,
                SocketLevel::Socket,
                SocketOption::RcvTimeout,
                &buf[..buf_len],
            )?;
        }
        Ok(())
    }

    /// 设置写入超时
    pub fn set_write_timeout(&self, timeout: Option<core::time::Duration>) -> Result<(), SocketError> {
        if let Some(duration) = timeout {
            let secs = duration.as_secs() as i64;
            let usecs = duration.subsec_micros() as i64;
            let timeval = [secs, usecs];
            let mut buf = [0u8; 16]; // 足够存储timeval
            let buf_len = core::mem::size_of::<[i64; 2]>();
            unsafe {
                core::ptr::copy_nonoverlapping(
                    &timeval as *const _ as *const u8,
                    buf.as_mut_ptr(),
                    buf_len,
                );
            }
            SocketUtils::setsockopt(
                self.socket,
                SocketLevel::Socket,
                SocketOption::SndTimeout,
                &buf[..buf_len],
            )?;
        }
        Ok(())
    }

    /// 关闭连接
    pub fn close(self) -> Result<(), SocketError> {
        SocketUtils::close(self.socket)
    }
}