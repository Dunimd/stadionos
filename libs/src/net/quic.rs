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

use alloc::vec::Vec;
use crate::net::socket::SocketAddr;

/// QUIC配置
#[derive(Debug, Clone, Copy)]
pub struct QuicConfig {
    pub max_streams: u32,
    pub max_stream_data: u32,
    pub max_data: u32,
    pub idle_timeout: u32,
    pub handshake_timeout: u32,
    pub enable_0rtt: bool,
    pub enable_gso: bool,
}

impl Default for QuicConfig {
    fn default() -> Self {
        QuicConfig {
            max_streams: 100,
            max_stream_data: 1024 * 1024, // 1MB
            max_data: 16 * 1024 * 1024,   // 16MB
            idle_timeout: 30_000,         // 30秒
            handshake_timeout: 10_000,   // 10秒
            enable_0rtt: true,
            enable_gso: true,
        }
    }
}

/// QUIC连接状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuicConnectionState {
    Initial,
    Handshake,
    Established,
    Closing,
    Draining,
    Closed,
}

/// QUIC流类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuicStreamType {
    ClientBidi,
    ServerBidi,
    ClientUni,
    ServerUni,
}

/// QUIC连接
#[derive(Clone)]
pub struct QuicConnection {
    state: QuicConnectionState,
    #[allow(dead_code)]
    config: QuicConfig,
    local_addr: SocketAddr,
    remote_addr: SocketAddr,
    streams: Vec<QuicStream>,
    next_stream_id: u64,
}

impl QuicConnection {
    pub fn new(
        local_addr: SocketAddr,
        remote_addr: SocketAddr,
        config: QuicConfig,
    ) -> Self {
        QuicConnection {
            state: QuicConnectionState::Initial,
            config,
            local_addr,
            remote_addr,
            streams: Vec::new(),
            next_stream_id: 0,
        }
    }
    
    pub fn state(&self) -> QuicConnectionState {
        self.state
    }
    
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }
    
    pub fn remote_addr(&self) -> SocketAddr {
        self.remote_addr
    }
    
    pub fn open_stream(&mut self, stream_type: QuicStreamType) -> Result<QuicStream, ()> {
        let stream_id = self.next_stream_id;
        self.next_stream_id += 1;
        
        let stream = QuicStream::new(stream_id, stream_type);
        self.streams.push(stream.clone());
        
        Ok(stream)
    }
    
    pub fn close(&mut self) {
        self.state = QuicConnectionState::Closing;
    }
    
    pub fn is_established(&self) -> bool {
        self.state == QuicConnectionState::Established
    }
}

/// QUIC流
#[derive(Debug, Clone)]
pub struct QuicStream {
    id: u64,
    stream_type: QuicStreamType,
    state: QuicStreamState,
    read_buffer: Vec<u8>,
    write_buffer: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuicStreamState {
    Idle,
    Open,
    HalfClosedLocal,
    HalfClosedRemote,
    Closed,
}

impl QuicStream {
    pub fn new(id: u64, stream_type: QuicStreamType) -> Self {
        QuicStream {
            id,
            stream_type,
            state: QuicStreamState::Idle,
            read_buffer: Vec::new(),
            write_buffer: Vec::new(),
        }
    }
    
    pub fn id(&self) -> u64 {
        self.id
    }
    
    pub fn stream_type(&self) -> QuicStreamType {
        self.stream_type
    }
    
    pub fn state(&self) -> QuicStreamState {
        self.state
    }
    
    pub fn write(&mut self, data: &[u8]) -> Result<usize, ()> {
        if self.state == QuicStreamState::Closed {
            return Err(());
        }
        
        self.write_buffer.extend_from_slice(data);
        Ok(data.len())
    }
    
    pub fn read(&mut self, buf: &mut [u8]) -> Result<usize, ()> {
        let len = core::cmp::min(buf.len(), self.read_buffer.len());
        buf[..len].copy_from_slice(&self.read_buffer[..len]);
        self.read_buffer.drain(..len);
        Ok(len)
    }
    
    pub fn close(&mut self) {
        self.state = QuicStreamState::Closed;
    }
}

/// QUIC监听器
pub struct QuicListener {
    addr: SocketAddr,
    config: QuicConfig,
    connections: Vec<QuicConnection>,
}

impl QuicListener {
    pub fn bind(addr: SocketAddr, config: QuicConfig) -> Result<Self, ()> {
        Ok(QuicListener {
            addr,
            config,
            connections: Vec::new(),
        })
    }
    
    pub fn accept(&mut self) -> Result<QuicConnection, ()> {
        // 简化实现：创建新连接
        let conn = QuicConnection::new(
            self.addr,
            crate::net::socket::SocketAddr::V4(crate::net::socket::SocketAddrV4::new(
                crate::net::socket::Ipv4Addr::new(127, 0, 0, 1),
                12345,
            )),
            self.config,
        );
        
        self.connections.push(conn.clone());
        Ok(conn)
    }
    
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }
}

/// QUIC客户端
pub struct QuicClient {
    config: QuicConfig,
}

impl QuicClient {
    pub fn new(config: QuicConfig) -> Self {
        QuicClient { config }
    }
    
    pub fn connect(&self, addr: crate::net::socket::SocketAddr) -> Result<QuicConnection, ()> {
        Ok(QuicConnection::new(
            crate::net::socket::SocketAddr::V4(crate::net::socket::SocketAddrV4::new(
                crate::net::socket::Ipv4Addr::new(0, 0, 0, 0),
                0,
            )),
            addr,
            self.config,
        ))
    }
}

/// 初始化QUIC协议栈
pub fn init_quic_stack() {
    // 初始化QUIC全局状态
    // 实际实现会初始化TLS、拥塞控制等
}