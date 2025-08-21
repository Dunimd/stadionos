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
use crate::net::socket::Ipv4Addr;

/// ICMP类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum IcmpType {
    EchoReply = 0,
    DestinationUnreachable = 3,
    SourceQuench = 4,
    Redirect = 5,
    EchoRequest = 8,
    TimeExceeded = 11,
    ParameterProblem = 12,
    Timestamp = 13,
    TimestampReply = 14,
    InfoRequest = 15,
    InfoReply = 16,
}

/// ICMPv6类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Icmpv6Type {
    DestinationUnreachable = 1,
    PacketTooBig = 2,
    TimeExceeded = 3,
    ParameterProblem = 4,
    EchoRequest = 128,
    EchoReply = 129,
    RouterSolicitation = 133,
    RouterAdvertisement = 134,
    NeighborSolicitation = 135,
    NeighborAdvertisement = 136,
}

/// ICMP头部
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct IcmpHeader {
    pub icmp_type: u8,
    pub code: u8,
    pub checksum: u16,
    pub rest: u32,
}

impl IcmpHeader {
    pub fn new(icmp_type: IcmpType) -> Self {
        IcmpHeader {
            icmp_type: icmp_type as u8,
            code: 0,
            checksum: 0,
            rest: 0,
        }
    }
    
    pub fn calculate_checksum(&mut self, data: &[u8]) {
        let mut sum: u32 = 0;
        
        // 计算ICMP头部校验和
        let header = unsafe {
            core::slice::from_raw_parts(
                self as *const _ as *const u16,
                core::mem::size_of::<IcmpHeader>() / 2,
            )
        };
        
        for &word in header {
            sum += word as u32;
        }
        
        // 计算数据校验和
        let data_words = unsafe {
            core::slice::from_raw_parts(
                data.as_ptr() as *const u16,
                data.len() / 2,
            )
        };
        
        for &word in data_words {
            sum += word as u32;
        }
        
        if data.len() % 2 != 0 {
            sum += (data[data.len() - 1] as u16) as u32;
        }
        
        while (sum >> 16) != 0 {
            sum = (sum & 0xFFFF) + (sum >> 16);
        }
        
        self.checksum = !sum as u16;
    }
}

/// ICMP数据包
pub struct IcmpPacket {
    pub header: IcmpHeader,
    pub payload: Vec<u8>,
    pub src_addr: Ipv4Addr,
    pub dst_addr: Ipv4Addr,
}

impl IcmpPacket {
    pub fn new(icmp_type: IcmpType, src: Ipv4Addr, dst: Ipv4Addr) -> Self {
        IcmpPacket {
            header: IcmpHeader::new(icmp_type),
            payload: Vec::new(),
            src_addr: src,
            dst_addr: dst,
        }
    }
    
    pub fn set_payload(&mut self, data: &[u8]) {
        self.payload = data.to_vec();
    }
    
    pub fn finalize(&mut self) {
        self.header.calculate_checksum(&self.payload);
    }
}

/// ICMP Socket
pub struct IcmpSocket {
    #[allow(dead_code)]
    socket_fd: i32,
    bound_addr: Option<Ipv4Addr>,
}

impl IcmpSocket {
    pub fn new() -> Result<Self, ()> {
        Ok(IcmpSocket {
            socket_fd: 0, // 简化实现
            bound_addr: None,
        })
    }
    
    pub fn bind(&mut self, addr: Ipv4Addr) -> Result<(), ()> {
        self.bound_addr = Some(addr);
        Ok(())
    }
    
    pub fn send(&self, packet: &IcmpPacket) -> Result<usize, ()> {
        // 简化实现：直接发送
        Ok(packet.payload.len() + core::mem::size_of::<IcmpHeader>())
    }
    
 pub fn recv(&self, _buf: &mut [u8]) -> Result<IcmpPacket, ()> {
        // 简化实现：返回测试数据
        let packet = IcmpPacket::new(
            IcmpType::EchoReply,
            Ipv4Addr::new(127, 0, 0, 1),
            Ipv4Addr::new(127, 0, 0, 1),
        );
        Ok(packet)
    }
    
    pub fn close(&self) -> Result<(), ()> {
        Ok(())
    }
}

/// Ping工具
pub struct Ping {
    socket: IcmpSocket,
    #[allow(dead_code)]
    timeout: u32,
    #[allow(dead_code)]
    count: u32,
}

impl Ping {
    pub fn new(timeout: u32, count: u32) -> Result<Self, ()> {
        Ok(Ping {
            socket: IcmpSocket::new()?,
            timeout,
            count,
        })
    }
    
    pub fn ping(&self, addr: Ipv4Addr) -> Result<PingResult, ()> {
        let mut packet = IcmpPacket::new(
            IcmpType::EchoRequest,
            Ipv4Addr::new(0, 0, 0, 0), // 本地地址
            addr,
        );
        
        // 设置payload为时间戳
        let timestamp = crate::rt::time::TimeUtils::timestamp_ns();
        packet.set_payload(&timestamp.to_le_bytes());
        packet.finalize();
        
        let start = crate::rt::time::TimeUtils::timestamp_ns();
        self.socket.send(&packet)?;
        
        let response = self.socket.recv(&mut [0u8; 1024])?;
        let end = crate::rt::time::TimeUtils::timestamp_ns();
        
        Ok(PingResult {
            addr: response.src_addr,
            bytes: response.payload.len() + core::mem::size_of::<IcmpHeader>(),
            time: (end - start) / 1_000_000, // 转换为毫秒
            ttl: 64, // 简化实现
        })
    }
}

/// Ping结果
#[derive(Debug, Clone)]
pub struct PingResult {
    pub addr: Ipv4Addr,
    pub bytes: usize,
    pub time: u64,
    pub ttl: u8,
}

/// Traceroute工具
pub struct Traceroute {
    #[allow(dead_code)]
    socket: IcmpSocket,
    #[allow(dead_code)]
    max_hops: u8,
    #[allow(dead_code)]
    timeout: u32,
}

impl Traceroute {
    pub fn new(max_hops: u8, timeout: u32) -> Result<Self, ()> {
        Ok(Traceroute {
            socket: IcmpSocket::new()?,
            max_hops,
            timeout,
        })
    }
    
    pub fn trace(&self, addr: Ipv4Addr) -> Result<Vec<TracerouteHop>, ()> {
        let mut hops = Vec::new();
        
        for ttl in 1..=self.max_hops {
            let mut packet = IcmpPacket::new(
                IcmpType::EchoRequest,
                Ipv4Addr::new(0, 0, 0, 0),
                addr,
            );
            
            packet.finalize();
            
            // 这里应该设置TTL并发送
            // 简化实现：模拟返回每个跳点的结果
            let hop = TracerouteHop {
                hop: ttl,
                addr: Ipv4Addr::new(192, 168, 1, ttl as u8),
                time: ttl as u64 * 10,
            };
            
            let should_break = hop.addr == addr;
            hops.push(hop);
            
            if should_break {
                break;
            }
        }
        
        Ok(hops)
    }
}

/// Traceroute跳点
#[derive(Debug, Clone)]
pub struct TracerouteHop {
    pub hop: u8,
    pub addr: Ipv4Addr,
    pub time: u64,
}