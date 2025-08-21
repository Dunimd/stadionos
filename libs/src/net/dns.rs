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

use alloc::vec;
use alloc::format;
use alloc::vec::Vec;
use core::time::Duration;
use alloc::string::{String, ToString};
use crate::net::socket::{SocketAddr, NetworkConfig};
use crate::net::socket::{Ipv4Addr, Ipv6Addr, SocketAddrV4, SocketAddrV6};

/// DNS配置
#[derive(Debug, Clone)]
pub struct DnsConfig {
    pub servers: Vec<SocketAddr>,
    pub timeout: core::time::Duration,
    pub max_cache_size: usize,
    pub enable_cache: bool,
    pub enable_dnssec: bool,
}

impl Default for DnsConfig {
    fn default() -> Self {
          DnsConfig {
              servers: vec![
                  SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(8, 8, 8, 8), 53)),
                  SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(8, 8, 4, 4), 53)),
                  SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::new([0x2001, 0x4860, 0x4860, 0, 0, 0, 0, 0x8888]), 53)),
                   SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::new([0x2001, 0x4860, 0x4860, 0, 0, 0, 0, 0x8844]), 53)),
              ],
              timeout: Duration::from_secs(5),
              max_cache_size: 1000,
              enable_cache: true,
              enable_dnssec: false,
          }
      }
}

impl From<NetworkConfig> for DnsConfig {
    fn from(config: NetworkConfig) -> Self {
        DnsConfig {
            servers: vec![
                SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(8, 8, 8, 8), 53)),
                SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(8, 8, 4, 4), 53)),
            ],
            timeout: config.timeout,
            max_cache_size: 1000,
            enable_cache: true,
            enable_dnssec: false,
        }
    }
}

/// DNS记录类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum DnsRecordType {
    A = 1,      // A记录 (IPv4地址)
    Aaaa = 28,  // AAAA记录 (IPv6地址)
    Cname = 5,  // CNAME记录
    Mx = 15,    // MX记录 (邮件交换)
    Ns = 2,     // NS记录 (名称服务器)
    Ptr = 12,   // PTR记录 (反向解析)
    Soa = 6,    // SOA记录 (起始授权机构)
    Txt = 16,   // TXT记录 (文本)
    Srv = 33,   // SRV记录 (服务定位)
    Afsdb = 18, // AFSDB记录 (AFS数据库)
    Caa = 257,  // CAA记录 (证书颁发机构授权)
}

/// DNS类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum DnsClass {
    In = 1,     // Internet
    Ch = 3,     // Chaos
    Hs = 4,     // Hesiod
}

/// DNS查询标志
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DnsQueryFlags {
    pub recursion_desired: bool,
    pub checking_disabled: bool,
    pub authentic_data: bool,
}

impl DnsQueryFlags {
    pub fn new() -> Self {
        DnsQueryFlags {
            recursion_desired: true,
            checking_disabled: false,
            authentic_data: false,
        }
    }
}

/// DNS资源记录
#[derive(Debug, Clone)]
pub struct DnsRecord {
    pub name: String,
    pub record_type: DnsRecordType,
    pub class: DnsClass,
    pub ttl: u32,
    pub data: Vec<u8>,
}

impl DnsRecord {
    pub fn new(name: String, record_type: DnsRecordType, class: DnsClass, ttl: u32, data: Vec<u8>) -> Self {
        DnsRecord {
            name,
            record_type,
            class,
            ttl,
            data,
        }
    }

    /// 获取A记录数据
    pub fn as_a_record(&self) -> Option<Ipv4Addr> {
        if self.record_type == DnsRecordType::A && self.data.len() == 4 {
            let addr = u32::from_be_bytes([
                self.data[0], self.data[1], self.data[2], self.data[3],
            ]);
            Some(Ipv4Addr::from_u32(addr))
        } else {
            None
        }
    }

    /// 获取AAAA记录数据
    pub fn as_aaaa_record(&self) -> Option<Ipv6Addr> {
        if self.record_type == DnsRecordType::Aaaa && self.data.len() == 16 {
            let mut segments = [0u16; 8];
            for i in 0..8 {
                segments[i] = u16::from_be_bytes([
                    self.data[i * 2], self.data[i * 2 + 1],
                ]);
            }
            Some(Ipv6Addr::new(segments))
        } else {
            None
        }
    }

    /// 获取CNAME记录数据
    pub fn as_cname_record(&self) -> Option<String> {
        if self.record_type == DnsRecordType::Cname {
            // 简化实现：假设数据是UTF-8字符串
            core::str::from_utf8(&self.data).ok().map(|s| s.to_string())
        } else {
            None
        }
    }
}

/// DNS缓存条目
#[derive(Debug, Clone)]
pub struct DnsCacheEntry {
    pub records: Vec<DnsRecord>,
    pub timestamp: core::time::Duration,
    pub ttl: u32,
}

/// DNS解析器
pub struct DnsResolver {
    servers: Vec<SocketAddr>,
    timeout: core::time::Duration,
    config: DnsConfig,
    cache: alloc::collections::BTreeMap<String, DnsCacheEntry>,
}

impl DnsResolver {
    pub fn new() -> Self {
        let config = DnsConfig::default();
        Self::with_config(config)
    }
    
    pub fn with_config(config: DnsConfig) -> Self {
        DnsResolver {
            servers: config.servers.clone(),
            timeout: config.timeout,
            config,
            cache: alloc::collections::BTreeMap::new(),
        }
    }

    /// 添加DNS服务器
    pub fn add_server(&mut self, server: SocketAddr) {
        self.servers.push(server);
    }

    /// 设置超时时间
    pub fn set_timeout(&mut self, timeout: core::time::Duration) {
        self.timeout = timeout;
    }

    /// 检查缓存
    fn check_cache(&self, name: &str, record_type: DnsRecordType) -> Option<Vec<DnsRecord>> {
        if !self.config.enable_cache {
            return None;
        }
        
        let key = format!("{}:{}", name, record_type as u16);
        if let Some(entry) = self.cache.get(&key) {
            let now = Duration::from_millis(0); // 简化时间获取
            if now < entry.timestamp + Duration::from_secs(entry.ttl as u64) {
                return Some(entry.records.clone());
            }
        }
        None
    }
    
    /// 添加到缓存
    fn add_to_cache(&mut self, name: &str, record_type: DnsRecordType, records: &[DnsRecord]) {
        if !self.config.enable_cache || records.is_empty() {
            return;
        }
        
        let key = format!("{}:{}", name, record_type as u16);
        let ttl = records.iter().map(|r| r.ttl).min().unwrap_or(300);
        let entry = DnsCacheEntry {
            records: records.to_vec(),
            timestamp: core::time::Duration::from_millis(0), // 简化时间获取
            ttl,
        };
        
        if self.cache.len() >= self.config.max_cache_size {
            // 简单的LRU策略：移除最旧的条目
            if let Some(oldest_key) = self.cache.keys().next().cloned() {
                self.cache.remove(&oldest_key);
            }
        }
        
        self.cache.insert(key, entry);
    }

    /// 解析域名
    pub fn resolve(&mut self, name: &str, record_type: DnsRecordType) -> Result<Vec<DnsRecord>, DnsError> {
        // 首先检查缓存
        if let Some(cached) = self.check_cache(name, record_type) {
            return Ok(cached);
        }
        
        // 简化实现：返回模拟数据
        let mut records = Vec::new();
        
        match record_type {
            DnsRecordType::A => {
                // 模拟A记录
                records.push(DnsRecord::new(
                    name.to_string(),
                    DnsRecordType::A,
                    DnsClass::In,
                    300,
                    vec![93, 184, 216, 34], // example.com
                ));
            }
            DnsRecordType::Aaaa => {
                // 模拟AAAA记录
                let mut ipv6_data = vec![0u8; 16];
                ipv6_data[10..16].copy_from_slice(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
                records.push(DnsRecord::new(
                    name.to_string(),
                    DnsRecordType::Aaaa,
                    DnsClass::In,
                    300,
                    ipv6_data,
                ));
            }
            DnsRecordType::Cname => {
                // 模拟CNAME记录
                let cname = format!("{}.example.com.", name);
                records.push(DnsRecord::new(
                    name.to_string(),
                    DnsRecordType::Cname,
                    DnsClass::In,
                    300,
                    cname.into_bytes(),
                ));
            }
            DnsRecordType::Srv => {
                // 模拟SRV记录
                let mut srv_data = vec![0u8; 6];
                srv_data[0..2].copy_from_slice(&(10u16).to_be_bytes()); // priority
                srv_data[2..4].copy_from_slice(&(5u16).to_be_bytes()); // weight
                srv_data[4..6].copy_from_slice(&(443u16).to_be_bytes()); // port
                records.push(DnsRecord::new(
                    name.to_string(),
                    DnsRecordType::Srv,
                    DnsClass::In,
                    300,
                    srv_data,
                ));
            }
            _ => {
                // 其他记录类型返回空
            }
        }

        if records.is_empty() {
            Err(DnsError::NotFound)
        } else {
            // 添加到缓存
            self.add_to_cache(name, record_type, &records);
            Ok(records)
        }
    }

    /// 解析IPv4地址
    pub fn resolve_ipv4(&mut self, name: &str) -> Result<Vec<Ipv4Addr>, DnsError> {
        let records = self.resolve(name, DnsRecordType::A)?;
        let mut addresses = Vec::new();
        
        for record in records {
            if let Some(addr) = record.as_a_record() {
                addresses.push(addr);
            }
        }
        
        if addresses.is_empty() {
            Err(DnsError::NotFound)
        } else {
            Ok(addresses)
        }
    }

    /// 解析IPv6地址
    pub fn resolve_ipv6(&mut self, name: &str) -> Result<Vec<Ipv6Addr>, DnsError> {
        let records = self.resolve(name, DnsRecordType::Aaaa)?;
        let mut addresses = Vec::new();
        
        for record in records {
            if let Some(addr) = record.as_aaaa_record() {
                addresses.push(addr);
            }
        }
        
        if addresses.is_empty() {
            Err(DnsError::NotFound)
        } else {
            Ok(addresses)
        }
    }

    /// 解析所有地址
    pub fn resolve_all(&mut self, name: &str) -> Result<Vec<SocketAddr>, DnsError> {
        let mut addresses = Vec::new();
        
        // 先解析IPv4
        if let Ok(ipv4_addrs) = self.resolve_ipv4(name) {
            for addr in ipv4_addrs {
                addresses.push(SocketAddr::V4(SocketAddrV4::new(addr, 80)));
            }
        }
        
        // 再解析IPv6
        if let Ok(ipv6_addrs) = self.resolve_ipv6(name) {
            for addr in ipv6_addrs {
                addresses.push(SocketAddr::V6(SocketAddrV6::new(addr, 80)));
            }
        }
        
        if addresses.is_empty() {
            Err(DnsError::NotFound)
        } else {
            Ok(addresses)
        }
    }

    /// 反向DNS解析
    pub fn reverse_lookup(&self, addr: SocketAddr) -> Result<String, DnsError> {
        // 简化实现：返回模拟数据
        match addr {
            SocketAddr::V4(v4_addr) => {
                let ip = v4_addr.ip();
                Ok(format!("{}.{}.{}.{}.in-addr.arpa.", 
                    ip.octets[3], ip.octets[2], ip.octets[1], ip.octets[0]))
            }
            SocketAddr::V6(v6_addr) => {
                let segments = v6_addr.ip().segments;
                let mut reverse = String::new();
                for &segment in segments.iter().rev() {
                    let bytes = segment.to_be_bytes();
                    for &byte in bytes.iter().rev() {
                        reverse.push_str(&format!("{:02x}.", byte));
                    }
                }
                reverse.push_str("ip6.arpa.");
                Ok(reverse)
            }
        }
    }
}

/// DNS错误类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DnsError {
    NotFound,
    Timeout,
    ServerFailure,
    FormatError,
    Refused,
    NetworkError,
}

impl DnsError {
    pub fn description(&self) -> &'static str {
        match self {
            DnsError::NotFound => "DNS record not found",
            DnsError::Timeout => "DNS query timeout",
            DnsError::ServerFailure => "DNS server failure",
            DnsError::FormatError => "DNS format error",
            DnsError::Refused => "DNS query refused",
            DnsError::NetworkError => "Network error",
        }
    }
}

/// 全局DNS解析器实例
pub static mut DNS_RESOLVER: Option<DnsResolver> = None;

/// 初始化DNS解析器
pub fn init_dns_resolver() {
    unsafe {
        core::ptr::write(&raw mut DNS_RESOLVER, Some(DnsResolver::new()));
    }
}

/// 使用配置初始化DNS解析器
pub fn init_dns_resolver_with_config(config: DnsConfig) {
    unsafe {
        core::ptr::write(&raw mut DNS_RESOLVER, Some(DnsResolver::with_config(config)));
    }
}

/// 获取DNS解析器
pub fn get_dns_resolver() -> &'static mut DnsResolver {
    unsafe {
        let resolver_ptr = &raw mut DNS_RESOLVER;
        if resolver_ptr.read().is_none() {
            init_dns_resolver();
        }
        core::ptr::addr_of_mut!(DNS_RESOLVER).as_mut().unwrap().as_mut().unwrap()
    }
}

/// 解析域名到IPv4地址
#[no_mangle]
pub extern "C" fn stadion_dns_resolve_ipv4(name: *const u8, addr: *mut u32) -> i32 {
    if name.is_null() || addr.is_null() {
        return -1;
    }

    let name_str = unsafe {
        let c_str = core::ffi::CStr::from_ptr(name as *const i8);
        match c_str.to_str() {
            Ok(s) => s,
            Err(_) => return -1,
        }
    };

    let resolver = get_dns_resolver();
    match resolver.resolve_ipv4(name_str) {
        Ok(addresses) => {
            if !addresses.is_empty() {
                unsafe {
                    *addr = addresses[0].to_u32();
                }
                0
            } else {
                -1
            }
        }
        Err(_) => -1,
    }
}

/// 解析域名到IPv6地址
#[no_mangle]
pub extern "C" fn stadion_dns_resolve_ipv6(name: *const u8, addr: *mut u16) -> i32 {
    if name.is_null() || addr.is_null() {
        return -1;
    }

    let name_str = unsafe {
        let c_str = core::ffi::CStr::from_ptr(name as *const i8);
        match c_str.to_str() {
            Ok(s) => s,
            Err(_) => return -1,
        }
    };

    let resolver = get_dns_resolver();
    match resolver.resolve_ipv6(name_str) {
        Ok(addresses) => {
            if !addresses.is_empty() {
                unsafe {
                    let segments = addresses[0].segments;
                    for i in 0..8 {
                        *addr.add(i) = segments[i];
                    }
                }
                0
            } else {
                -1
            }
        }
        Err(_) => -1,
    }
}