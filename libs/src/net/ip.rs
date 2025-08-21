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
use crate::net::socket::{Ipv4Addr, Ipv6Addr};

/// IP协议版本
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum IpVersion {
    V4 = 4,
    V6 = 6,
}

/// IP协议类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum IpProtocol {
    Icmp = 1,
    Igmp = 2,
    Tcp = 6,
    Udp = 17,
    Ipv6Icmp = 58,
    Raw = 255,
}

/// IP头部标志
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IpFlags {
    pub df: bool, // Don't Fragment
    pub mf: bool, // More Fragments
}

impl IpFlags {
    pub fn new() -> Self {
        IpFlags { df: false, mf: false }
    }
    
    pub fn from_bits(bits: u16) -> Self {
        IpFlags {
            df: (bits & 0x4000) != 0,
            mf: (bits & 0x2000) != 0,
        }
    }
    
    pub fn to_bits(&self) -> u16 {
        let mut bits = 0;
        if self.df { bits |= 0x4000; }
        if self.mf { bits |= 0x2000; }
        bits
    }
}

/// IPv4头部
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Ipv4Header {
    pub version_ihl: u8,      // 版本(4) + 头部长度
    pub dscp_ecn: u8,         // DSCP + ECN
    pub total_length: u16,    // 总长度
    pub identification: u16,  // 标识
    pub flags_fragment: u16,  // 标志 + 分片偏移
    pub ttl: u8,              // 生存时间
    pub protocol: u8,         // 协议
    pub checksum: u16,        // 校验和
    pub src_addr: u32,        // 源地址
    pub dst_addr: u32,        // 目的地址
}

impl Ipv4Header {
    pub fn new() -> Self {
        Ipv4Header {
            version_ihl: 0x45, // 版本4，头部长度20字节
            dscp_ecn: 0,
            total_length: 20,
            identification: 0,
            flags_fragment: 0,
            ttl: 64,
            protocol: 0,
            checksum: 0,
            src_addr: 0,
            dst_addr: 0,
        }
    }
    
    pub fn set_src(&mut self, addr: Ipv4Addr) {
        self.src_addr = addr.to_u32();
    }
    
    pub fn set_dst(&mut self, addr: Ipv4Addr) {
        self.dst_addr = addr.to_u32();
    }
    
    pub fn get_src(&self) -> Ipv4Addr {
        Ipv4Addr::from_u32(self.src_addr)
    }
    
    pub fn get_dst(&self) -> Ipv4Addr {
        Ipv4Addr::from_u32(self.dst_addr)
    }
    
    pub fn calculate_checksum(&mut self) {
        self.checksum = 0;
        let header = unsafe {
            core::slice::from_raw_parts(
                self as *const _ as *const u16,
                core::mem::size_of::<Ipv4Header>() / 2,
            )
        };
        
        let mut sum: u32 = 0;
        for &word in header {
            sum += word as u32;
        }
        
        while (sum >> 16) != 0 {
            sum = (sum & 0xFFFF) + (sum >> 16);
        }
        
        self.checksum = !sum as u16;
    }
}

/// IPv6头部
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Ipv6Header {
    pub version_tc_flow: u32, // 版本(4) + 流量类别(8) + 流标签(20)
    pub payload_length: u16,  // 负载长度
    pub next_header: u8,      // 下一个头部
    pub hop_limit: u8,        // 跳数限制
    pub src_addr: [u16; 8],   // 源地址
    pub dst_addr: [u16; 8],   // 目的地址
}

impl Ipv6Header {
    pub fn new() -> Self {
        Ipv6Header {
            version_tc_flow: 0x60000000, // 版本6
            payload_length: 0,
            next_header: 0,
            hop_limit: 64,
            src_addr: [0; 8],
            dst_addr: [0; 8],
        }
    }
    
    pub fn set_src(&mut self, addr: Ipv6Addr) {
        self.src_addr = addr.segments;
    }
    
    pub fn set_dst(&mut self, addr: Ipv6Addr) {
        self.dst_addr = addr.segments;
    }
    
    pub fn get_src(&self) -> Ipv6Addr {
        Ipv6Addr::new(self.src_addr)
    }
    
    pub fn get_dst(&self) -> Ipv6Addr {
        Ipv6Addr::new(self.dst_addr)
    }
}

/// IP数据包
pub struct IpPacket {
    pub version: IpVersion,
    pub header: Vec<u8>,
    pub payload: Vec<u8>,
    pub protocol: IpProtocol,
    pub src: IpAddr,
    pub dst: IpAddr,
    pub ttl: u8,
}

/// IP地址枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IpAddr {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}

impl IpAddr {
    pub fn is_loopback(&self) -> bool {
        match self {
            IpAddr::V4(addr) => addr.is_loopback(),
            IpAddr::V6(addr) => addr.is_loopback(),
        }
    }
    
    pub fn is_unspecified(&self) -> bool {
        match self {
            IpAddr::V4(addr) => addr.to_u32() == 0,
            IpAddr::V6(addr) => addr.is_unspecified(),
        }
    }
    
    pub fn is_multicast(&self) -> bool {
        match self {
            IpAddr::V4(addr) => addr.octets[0] >= 224 && addr.octets[0] <= 239,
            IpAddr::V6(addr) => addr.segments[0] & 0xFF00 == 0xFF00,
        }
    }
}

impl From<Ipv4Addr> for IpAddr {
    fn from(addr: Ipv4Addr) -> Self {
        IpAddr::V4(addr)
    }
}

impl From<Ipv6Addr> for IpAddr {
    fn from(addr: Ipv6Addr) -> Self {
        IpAddr::V6(addr)
    }
}