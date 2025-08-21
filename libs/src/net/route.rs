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
use crate::net::ip::IpAddr;
use crate::net::socket::Ipv4Addr;
use alloc::collections::BTreeMap;

/// 路由度量
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RouteMetric {
    pub hop_count: u32,
    pub bandwidth: u64,
    pub delay: u32,
    pub reliability: u8,
    pub load: u8,
    pub mtu: u32,
}

impl RouteMetric {
    pub fn new() -> Self {
        RouteMetric {
            hop_count: 1,
            bandwidth: 1000_000_000, // 1Gbps
            delay: 0,
            reliability: 255,
            load: 1,
            mtu: 1500,
        }
    }
    
    pub fn cost(&self) -> u32 {
        self.hop_count * 10 + self.delay + (self.load as u32) * 5
    }
}

/// 路由类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteType {
    Direct,
    Static,
    Dynamic,
    Default,
    Host,
    Network,
}

/// 路由表条目
#[derive(Debug, Clone)]
pub struct RouteEntry {
    pub destination: IpAddr,
    pub netmask: u32,
    pub gateway: Option<IpAddr>,
    pub interface: u32,
    pub metric: RouteMetric,
    pub route_type: RouteType,
    pub flags: u32,
}

impl RouteEntry {
    pub fn new(
        destination: IpAddr,
        netmask: u32,
        gateway: Option<IpAddr>,
        interface: u32,
    ) -> Self {
        RouteEntry {
            destination,
            netmask,
            gateway,
            interface,
            metric: RouteMetric::new(),
            route_type: RouteType::Static,
            flags: 0,
        }
    }
    
    pub fn matches(&self, addr: &IpAddr) -> bool {
        match (self.destination, *addr) {
            (IpAddr::V4(dest), IpAddr::V4(addr)) => {
                let dest_net = dest.to_u32() & self.netmask;
                let addr_net = addr.to_u32() & self.netmask;
                dest_net == addr_net
            }
            (IpAddr::V6(dest), IpAddr::V6(addr)) => {
                // IPv6路由匹配逻辑
                dest.segments[0] == addr.segments[0] &&
                dest.segments[1] == addr.segments[1]
            }
            _ => false,
        }
    }
    
    pub fn is_default(&self) -> bool {
        match self.destination {
            IpAddr::V4(addr) => addr.to_u32() == 0,
            IpAddr::V6(addr) => addr.is_unspecified(),
        }
    }
}

/// 路由表
pub struct RouteTable {
    entries: BTreeMap<IpAddr, RouteEntry>,
    default_route: Option<RouteEntry>,
}

impl RouteTable {
    pub fn new() -> Self {
        RouteTable {
            entries: BTreeMap::new(),
            default_route: None,
        }
    }
    
    pub fn add_route(&mut self, entry: RouteEntry) {
        if entry.is_default() {
            self.default_route = Some(entry);
        } else {
            self.entries.insert(entry.destination, entry);
        }
    }
    
    pub fn remove_route(&mut self, destination: &IpAddr) -> Option<RouteEntry> {
        self.entries.remove(destination)
    }
    
    pub fn find_route(&self, addr: &IpAddr) -> Option<&RouteEntry> {
        // 查找最长前缀匹配
        let mut best_match = None;
        let mut best_mask = 0;
        
        for entry in self.entries.values() {
            if entry.matches(addr) && entry.netmask > best_mask {
                best_match = Some(entry);
                best_mask = entry.netmask;
            }
        }
        
        best_match.or(self.default_route.as_ref())
    }
    
    pub fn get_routes(&self) -> Vec<&RouteEntry> {
        self.entries.values().collect()
    }
    
    pub fn clear(&mut self) {
        self.entries.clear();
        self.default_route = None;
    }
    
    pub fn size(&self) -> usize {
        self.entries.len()
    }
}

/// 路由缓存
pub struct RouteCache {
    cache: BTreeMap<IpAddr, RouteEntry>,
    max_size: usize,
}

impl RouteCache {
    pub fn new(max_size: usize) -> Self {
        RouteCache {
            cache: BTreeMap::new(),
            max_size,
        }
    }
    
    pub fn get(&self, addr: &IpAddr) -> Option<&RouteEntry> {
        self.cache.get(addr)
    }
    
    pub fn put(&mut self, addr: IpAddr, entry: RouteEntry) {
        if self.cache.len() >= self.max_size {
            // LRU淘汰策略
            if let Some(oldest) = self.cache.keys().next().cloned() {
                self.cache.remove(&oldest);
            }
        }
        self.cache.insert(addr, entry);
    }
    
    pub fn clear(&mut self) {
        self.cache.clear();
    }
    
    pub fn size(&self) -> usize {
        self.cache.len()
    }
}

/// 全局路由表
static mut ROUTE_TABLE: Option<RouteTable> = None;
static mut ROUTE_CACHE: Option<RouteCache> = None;

/// 初始化路由表
pub fn init_route_table() {
    unsafe {
        core::ptr::write(&raw mut ROUTE_TABLE, Some(RouteTable::new()));
        core::ptr::write(&raw mut ROUTE_CACHE, Some(RouteCache::new(1024)));
        
        // 添加本地环回路由
        let loopback = RouteEntry::new(
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            0xFF000000, // 255.0.0.0
            None,
            1, // lo接口
        );
        
        let table_ptr = &raw mut ROUTE_TABLE;
        if let Some(table) = table_ptr.read().as_mut() {
            table.add_route(loopback);
        }
        
        // 添加本地网络路由
        let local = RouteEntry::new(
            IpAddr::V4(Ipv4Addr::new(192, 168, 1, 0)),
            0xFFFFFF00, // 255.255.255.0
            None,
            2, // eth0接口
        );
        
        let table_ptr = &raw mut ROUTE_TABLE;
        if let Some(table) = table_ptr.read().as_mut() {
            table.add_route(local);
        }
    }
}

/// 查找路由
pub fn find_route(addr: &IpAddr) -> Option<RouteEntry> {
    unsafe {
        // 先检查缓存
        if let Some(Some(cache)) = core::ptr::addr_of_mut!(ROUTE_CACHE).as_mut().map(|c| c.as_ref()) {
            if let Some(entry) = cache.get(addr) {
                return Some(entry.clone());
            }
        }
        
        // 再查路由表
        if let Some(Some(table)) = core::ptr::addr_of_mut!(ROUTE_TABLE).as_mut().map(|t| t.as_ref()) {
            if let Some(entry) = table.find_route(addr) {
                let entry = entry.clone();
                
                // 缓存结果
                if let Some(Some(cache)) = core::ptr::addr_of_mut!(ROUTE_CACHE).as_mut().map(|c| c.as_mut()) {
                    cache.put(*addr, entry.clone());
                }
                
                return Some(entry);
            }
        }
        
        None
    }
}

/// 添加路由
pub fn add_route(entry: RouteEntry) {
    unsafe {
        if let Some(Some(table)) = core::ptr::addr_of_mut!(ROUTE_TABLE).as_mut().map(|t| t.as_mut()) {
            table.add_route(entry);
        }
    }
}

/// 删除路由
pub fn remove_route(destination: &IpAddr) -> Option<RouteEntry> {
    unsafe {
        if let Some(Some(table)) = core::ptr::addr_of_mut!(ROUTE_TABLE).as_mut().map(|t| t.as_mut()) {
            table.remove_route(destination)
        } else {
            None
        }
    }
}