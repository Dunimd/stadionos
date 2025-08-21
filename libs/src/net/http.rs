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

use alloc::format;
use alloc::vec::Vec;
use alloc::boxed::Box;
use crate::net::tcp::TcpStream;
use crate::net::dns::DnsResolver;
use alloc::collections::BTreeMap;
use crate::net::socket::NetworkConfig;
use alloc::string::{String, ToString};

/// HTTP方法
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Head,
    Options,
    Patch,
    Trace,
    Connect,
}

impl HttpMethod {
    pub fn from_str(method: &str) -> Option<Self> {
        match method.to_uppercase().as_str() {
            "GET" => Some(Self::Get),
            "POST" => Some(Self::Post),
            "PUT" => Some(Self::Put),
            "DELETE" => Some(Self::Delete),
            "HEAD" => Some(Self::Head),
            "OPTIONS" => Some(Self::Options),
            "PATCH" => Some(Self::Patch),
            "TRACE" => Some(Self::Trace),
            "CONNECT" => Some(Self::Connect),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Head => "HEAD",
            Self::Options => "OPTIONS",
            Self::Patch => "PATCH",
            Self::Trace => "TRACE",
            Self::Connect => "CONNECT",
        }
    }
}

/// HTTP版本
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpVersion {
    Http10,
    Http11,
    Http2,
    Http3,
}

impl HttpVersion {
    pub fn from_str(version: &str) -> Option<Self> {
        match version {
            "HTTP/1.0" => Some(Self::Http10),
            "HTTP/1.1" => Some(Self::Http11),
            "HTTP/2" => Some(Self::Http2),
            "HTTP/3" => Some(Self::Http3),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Http10 => "HTTP/1.0",
            Self::Http11 => "HTTP/1.1",
            Self::Http2 => "HTTP/2",
            Self::Http3 => "HTTP/3",
        }
    }
}

/// HTTP状态码
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpStatus {
    // 1xx Informational
    Continue = 100,
    SwitchingProtocols = 101,
    Processing = 102,
    EarlyHints = 103,

    // 2xx Success
    Ok = 200,
    Created = 201,
    Accepted = 202,
    NonAuthoritativeInfo = 203,
    NoContent = 204,
    ResetContent = 205,
    PartialContent = 206,
    MultiStatus = 207,
    AlreadyReported = 208,
    ImUsed = 226,

    // 3xx Redirection
    MultipleChoices = 300,
    MovedPermanently = 301,
    Found = 302,
    SeeOther = 303,
    NotModified = 304,
    UseProxy = 305,
    TemporaryRedirect = 307,
    PermanentRedirect = 308,

    // 4xx Client Error
    BadRequest = 400,
    Unauthorized = 401,
    PaymentRequired = 402,
    Forbidden = 403,
    NotFound = 404,
    MethodNotAllowed = 405,
    NotAcceptable = 406,
    ProxyAuthRequired = 407,
    RequestTimeout = 408,
    Conflict = 409,
    Gone = 410,
    LengthRequired = 411,
    PreconditionFailed = 412,
    PayloadTooLarge = 413,
    UriTooLong = 414,
    UnsupportedMediaType = 415,
    RangeNotSatisfiable = 416,
    ExpectationFailed = 417,
    ImATeapot = 418,
    MisdirectedRequest = 421,
    UnprocessableEntity = 422,
    Locked = 423,
    FailedDependency = 424,
    TooEarly = 425,
    UpgradeRequired = 426,
    PreconditionRequired = 428,
    TooManyRequests = 429,
    RequestHeaderFieldsTooLarge = 431,
    UnavailableForLegalReasons = 451,

    // 5xx Server Error
    InternalServerError = 500,
    NotImplemented = 501,
    BadGateway = 502,
    ServiceUnavailable = 503,
    GatewayTimeout = 504,
    HttpVersionNotSupported = 505,
    VariantAlsoNegotiates = 506,
    InsufficientStorage = 507,
    LoopDetected = 508,
    NotExtended = 510,
    NetworkAuthenticationRequired = 511,
}

impl HttpStatus {
    pub fn from_code(code: u16) -> Option<Self> {
        match code {
            100 => Some(Self::Continue),
            101 => Some(Self::SwitchingProtocols),
            102 => Some(Self::Processing),
            103 => Some(Self::EarlyHints),
            200 => Some(Self::Ok),
            201 => Some(Self::Created),
            202 => Some(Self::Accepted),
            203 => Some(Self::NonAuthoritativeInfo),
            204 => Some(Self::NoContent),
            205 => Some(Self::ResetContent),
            206 => Some(Self::PartialContent),
            207 => Some(Self::MultiStatus),
            208 => Some(Self::AlreadyReported),
            226 => Some(Self::ImUsed),
            300 => Some(Self::MultipleChoices),
            301 => Some(Self::MovedPermanently),
            302 => Some(Self::Found),
            303 => Some(Self::SeeOther),
            304 => Some(Self::NotModified),
            305 => Some(Self::UseProxy),
            307 => Some(Self::TemporaryRedirect),
            308 => Some(Self::PermanentRedirect),
            400 => Some(Self::BadRequest),
            401 => Some(Self::Unauthorized),
            402 => Some(Self::PaymentRequired),
            403 => Some(Self::Forbidden),
            404 => Some(Self::NotFound),
            405 => Some(Self::MethodNotAllowed),
            406 => Some(Self::NotAcceptable),
            407 => Some(Self::ProxyAuthRequired),
            408 => Some(Self::RequestTimeout),
            409 => Some(Self::Conflict),
            410 => Some(Self::Gone),
            411 => Some(Self::LengthRequired),
            412 => Some(Self::PreconditionFailed),
            413 => Some(Self::PayloadTooLarge),
            414 => Some(Self::UriTooLong),
            415 => Some(Self::UnsupportedMediaType),
            416 => Some(Self::RangeNotSatisfiable),
            417 => Some(Self::ExpectationFailed),
            418 => Some(Self::ImATeapot),
            421 => Some(Self::MisdirectedRequest),
            422 => Some(Self::UnprocessableEntity),
            423 => Some(Self::Locked),
            424 => Some(Self::FailedDependency),
            425 => Some(Self::TooEarly),
            426 => Some(Self::UpgradeRequired),
            428 => Some(Self::PreconditionRequired),
            429 => Some(Self::TooManyRequests),
            431 => Some(Self::RequestHeaderFieldsTooLarge),
            451 => Some(Self::UnavailableForLegalReasons),
            500 => Some(Self::InternalServerError),
            501 => Some(Self::NotImplemented),
            502 => Some(Self::BadGateway),
            503 => Some(Self::ServiceUnavailable),
            504 => Some(Self::GatewayTimeout),
            505 => Some(Self::HttpVersionNotSupported),
            506 => Some(Self::VariantAlsoNegotiates),
            507 => Some(Self::InsufficientStorage),
            508 => Some(Self::LoopDetected),
            510 => Some(Self::NotExtended),
            511 => Some(Self::NetworkAuthenticationRequired),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Continue => "Continue",
            Self::SwitchingProtocols => "Switching Protocols",
            Self::Processing => "Processing",
            Self::EarlyHints => "Early Hints",
            Self::Ok => "OK",
            Self::Created => "Created",
            Self::Accepted => "Accepted",
            Self::NonAuthoritativeInfo => "Non-Authoritative Information",
            Self::NoContent => "No Content",
            Self::ResetContent => "Reset Content",
            Self::PartialContent => "Partial Content",
            Self::MultiStatus => "Multi-Status",
            Self::AlreadyReported => "Already Reported",
            Self::ImUsed => "IM Used",
            Self::MultipleChoices => "Multiple Choices",
            Self::MovedPermanently => "Moved Permanently",
            Self::Found => "Found",
            Self::SeeOther => "See Other",
            Self::NotModified => "Not Modified",
            Self::UseProxy => "Use Proxy",
            Self::TemporaryRedirect => "Temporary Redirect",
            Self::PermanentRedirect => "Permanent Redirect",
            Self::BadRequest => "Bad Request",
            Self::Unauthorized => "Unauthorized",
            Self::PaymentRequired => "Payment Required",
            Self::Forbidden => "Forbidden",
            Self::NotFound => "Not Found",
            Self::MethodNotAllowed => "Method Not Allowed",
            Self::NotAcceptable => "Not Acceptable",
            Self::ProxyAuthRequired => "Proxy Authentication Required",
            Self::RequestTimeout => "Request Timeout",
            Self::Conflict => "Conflict",
            Self::Gone => "Gone",
            Self::LengthRequired => "Length Required",
            Self::PreconditionFailed => "Precondition Failed",
            Self::PayloadTooLarge => "Payload Too Large",
            Self::UriTooLong => "URI Too Long",
            Self::UnsupportedMediaType => "Unsupported Media Type",
            Self::RangeNotSatisfiable => "Range Not Satisfiable",
            Self::ExpectationFailed => "Expectation Failed",
            Self::ImATeapot => "I'm a teapot",
            Self::MisdirectedRequest => "Misdirected Request",
            Self::UnprocessableEntity => "Unprocessable Entity",
            Self::Locked => "Locked",
            Self::FailedDependency => "Failed Dependency",
            Self::TooEarly => "Too Early",
            Self::UpgradeRequired => "Upgrade Required",
            Self::PreconditionRequired => "Precondition Required",
            Self::TooManyRequests => "Too Many Requests",
            Self::RequestHeaderFieldsTooLarge => "Request Header Fields Too Large",
            Self::UnavailableForLegalReasons => "Unavailable For Legal Reasons",
            Self::InternalServerError => "Internal Server Error",
            Self::NotImplemented => "Not Implemented",
            Self::BadGateway => "Bad Gateway",
            Self::ServiceUnavailable => "Service Unavailable",
            Self::GatewayTimeout => "Gateway Timeout",
            Self::HttpVersionNotSupported => "HTTP Version Not Supported",
            Self::VariantAlsoNegotiates => "Variant Also Negotiates",
            Self::InsufficientStorage => "Insufficient Storage",
            Self::LoopDetected => "Loop Detected",
            Self::NotExtended => "Not Extended",
            Self::NetworkAuthenticationRequired => "Network Authentication Required",
        }
    }
}

/// HTTP头部
#[derive(Debug, Clone)]
pub struct HttpHeaders {
    headers: BTreeMap<String, String>,
}

impl HttpHeaders {
    pub fn new() -> Self {
        Self {
            headers: BTreeMap::new(),
        }
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.headers.insert(key.to_lowercase(), value.to_string());
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.headers.get(&key.to_lowercase()).map(|s| s.as_str())
    }

    pub fn remove(&mut self, key: &str) {
        self.headers.remove(&key.to_lowercase());
    }

    pub fn contains(&self, key: &str) -> bool {
        self.headers.contains_key(&key.to_lowercase())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.headers.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    pub fn len(&self) -> usize {
        self.headers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.headers.is_empty()
    }
}

/// HTTP请求
#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub url: String,
    pub version: HttpVersion,
    pub headers: HttpHeaders,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn new(method: HttpMethod, url: &str) -> Self {
        Self {
            method,
            url: url.to_string(),
            version: HttpVersion::Http11,
            headers: HttpHeaders::new(),
            body: Vec::new(),
        }
    }

    pub fn get(url: &str) -> Self {
        Self::new(HttpMethod::Get, url)
    }

    pub fn post(url: &str) -> Self {
        Self::new(HttpMethod::Post, url)
    }

    pub fn put(url: &str) -> Self {
        Self::new(HttpMethod::Put, url)
    }

    pub fn delete(url: &str) -> Self {
        Self::new(HttpMethod::Delete, url)
    }

    pub fn set_header(&mut self, key: &str, value: &str) -> &mut Self {
        self.headers.set(key, value);
        self
    }

    pub fn set_body(&mut self, body: &[u8]) -> &mut Self {
        self.body = body.to_vec();
        self
    }

    pub fn set_json_body(&mut self, json: &str) -> &mut Self {
        self.set_header("Content-Type", "application/json");
        self.set_body(json.as_bytes())
    }

    pub fn set_form_body(&mut self, data: &[(&str, &str)]) -> &mut Self {
        self.set_header("Content-Type", "application/x-www-form-urlencoded");
        let form_data = data.iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("&");
        self.set_body(form_data.as_bytes())
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut request = String::new();
        
        // 请求行
        request.push_str(self.method.as_str());
        request.push(' ');
        request.push_str(&self.url);
        request.push(' ');
        request.push_str(self.version.as_str());
        request.push_str("\r\n");

        // 头部
        for (key, value) in self.headers.iter() {
            request.push_str(key);
            request.push_str(": ");
            request.push_str(value);
            request.push_str("\r\n");
        }

        // 内容长度
        if !self.body.is_empty() {
            request.push_str("Content-Length: ");
            request.push_str(&self.body.len().to_string());
            request.push_str("\r\n");
        }

        request.push_str("\r\n");

        // 请求体
        let mut bytes = request.into_bytes();
        bytes.extend_from_slice(&self.body);
        
        bytes
    }
}

/// HTTP响应
#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub version: HttpVersion,
    pub status: HttpStatus,
    pub headers: HttpHeaders,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub fn new(status: HttpStatus) -> Self {
        Self {
            version: HttpVersion::Http11,
            status,
            headers: HttpHeaders::new(),
            body: Vec::new(),
        }
    }

    pub fn ok() -> Self {
        Self::new(HttpStatus::Ok)
    }

    pub fn not_found() -> Self {
        Self::new(HttpStatus::NotFound)
    }

    pub fn internal_error() -> Self {
        Self::new(HttpStatus::InternalServerError)
    }

    pub fn set_header(&mut self, key: &str, value: &str) -> &mut Self {
        self.headers.set(key, value);
        self
    }

    pub fn set_body(&mut self, body: &[u8]) -> &mut Self {
        self.body = body.to_vec();
        self
    }

    pub fn set_json_body(&mut self, json: &str) -> &mut Self {
        self.set_header("Content-Type", "application/json");
        self.set_body(json.as_bytes())
    }

    pub fn set_text_body(&mut self, text: &str) -> &mut Self {
        self.set_header("Content-Type", "text/plain; charset=utf-8");
        self.set_body(text.as_bytes())
    }

    pub fn set_html_body(&mut self, html: &str) -> &mut Self {
        self.set_header("Content-Type", "text/html; charset=utf-8");
        self.set_body(html.as_bytes())
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, &'static str> {
        let text = core::str::from_utf8(data).map_err(|_| "Invalid UTF-8")?;
        let mut lines = text.lines();

        // 解析状态行
        let status_line = lines.next().ok_or("Missing status line")?;
        let parts: Vec<&str> = status_line.split_whitespace().collect();
        if parts.len() < 3 {
            return Err("Invalid status line");
        }

        let version = HttpVersion::from_str(parts[0]).ok_or("Invalid HTTP version")?;
        let status_code: u16 = parts[1].parse().map_err(|_| "Invalid status code")?;
        let status = HttpStatus::from_code(status_code).ok_or("Invalid status code")?;

        // 解析头部
        let mut headers = HttpHeaders::new();

        for line in lines {
            if line.is_empty() {
                break;
            }

            if let Some(colon_pos) = line.find(':') {
                let key = &line[..colon_pos].trim();
                let value = &line[colon_pos + 1..].trim();
                headers.set(key, value);
            }
        }

        // 解析body
        let body_start_pos = text.find("\r\n\r\n").unwrap_or(text.len()) + 4;
        let body = data[body_start_pos..].to_vec();

        Ok(Self {
            version,
            status,
            headers,
            body,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut response = String::new();
        
        // 状态行
        response.push_str(self.version.as_str());
        response.push(' ');
        response.push_str(&(self.status as u16).to_string());
        response.push(' ');
        response.push_str(self.status.as_str());
        response.push_str("\r\n");

        // 头部
        for (key, value) in self.headers.iter() {
            response.push_str(key);
            response.push_str(": ");
            response.push_str(value);
            response.push_str("\r\n");
        }

        // 内容长度
        if !self.body.is_empty() {
            response.push_str("Content-Length: ");
            response.push_str(&self.body.len().to_string());
            response.push_str("\r\n");
        }

        response.push_str("\r\n");

        // 响应体
        let mut bytes = response.into_bytes();
        bytes.extend_from_slice(&self.body);
        
        bytes
    }

    pub fn json(&self) -> Result<&str, &'static str> {
        core::str::from_utf8(&self.body).map_err(|_| "Invalid UTF-8")
    }

    pub fn text(&self) -> Result<&str, &'static str> {
        core::str::from_utf8(&self.body).map_err(|_| "Invalid UTF-8")
    }
}

/// HTTP配置
#[derive(Debug, Clone)]
pub struct HttpConfig {
    pub timeout: u64,
    pub max_redirects: u32,
    pub user_agent: String,
    pub enable_compression: bool,
    pub enable_cookies: bool,
    pub enable_http2: bool,
    pub enable_http3: bool,
    pub max_connections: usize,
    pub keep_alive: bool,
    pub max_pool_size: usize,
}

impl Default for HttpConfig {
    fn default() -> Self {
        HttpConfig {
            timeout: 30,
            max_redirects: 5,
            user_agent: "StadionOS-HttpClient/1.0".to_string(),
            enable_compression: true,
            enable_cookies: true,
            enable_http2: true,
            enable_http3: false,
            max_connections: 100,
            keep_alive: true,
            max_pool_size: 10,
        }
    }
}

impl From<NetworkConfig> for HttpConfig {
    fn from(config: NetworkConfig) -> Self {
        HttpConfig {
            timeout: config.timeout.as_secs(),
            max_redirects: 5,
            user_agent: "StadionOS-HttpClient/1.0".to_string(),
            enable_compression: true,
            enable_cookies: true,
            enable_http2: true,
            enable_http3: false,
            max_connections: 100,
            keep_alive: true,
            max_pool_size: 10,
        }
    }
}

/// HTTP客户端
pub struct HttpClient {
    config: HttpConfig,
    headers: HttpHeaders,
    #[allow(dead_code)]
    connection_pool: alloc::collections::BTreeMap<String, Vec<TcpStream>>,
}

impl HttpClient {
    pub fn new() -> Self {
        let config = HttpConfig::default();
        Self::with_config(config)
    }
    
    pub fn with_config(config: HttpConfig) -> Self {
        Self {
            config,
            headers: HttpHeaders::new(),
            connection_pool: alloc::collections::BTreeMap::new(),
        }
    }

    pub fn set_timeout(&mut self, seconds: u64) -> &mut Self {
        self.config.timeout = seconds;
        self
    }

    pub fn set_user_agent(&mut self, agent: &str) -> &mut Self {
        self.config.user_agent = agent.to_string();
        self
    }
    
    pub fn enable_compression(&mut self, enable: bool) -> &mut Self {
        self.config.enable_compression = enable;
        self
    }
    
    pub fn enable_cookies(&mut self, enable: bool) -> &mut Self {
        self.config.enable_cookies = enable;
        self
    }
    
    pub fn enable_http2(&mut self, enable: bool) -> &mut Self {
        self.config.enable_http2 = enable;
        self
    }
    
    pub fn enable_http3(&mut self, enable: bool) -> &mut Self {
        self.config.enable_http3 = enable;
        self
    }

    pub fn set_header(&mut self, key: &str, value: &str) -> &mut Self {
        self.headers.set(key, value);
        self
    }

    pub fn get(&mut self, url: &str) -> HttpRequest {
        let mut request = HttpRequest::get(url);
        request.set_header("User-Agent", &self.config.user_agent);
        
        if self.config.enable_compression {
            request.set_header("Accept-Encoding", "gzip, deflate");
        }
        
        for (key, value) in self.headers.iter() {
            request.set_header(key, value);
        }
        
        request
    }

    pub fn post(&mut self, url: &str) -> HttpRequest {
        let mut request = HttpRequest::post(url);
        request.set_header("User-Agent", &self.config.user_agent);
        
        for (key, value) in self.headers.iter() {
            request.set_header(key, value);
        }
        
        request
    }

    pub fn put(&mut self, url: &str) -> HttpRequest {
        let mut request = HttpRequest::put(url);
        request.set_header("User-Agent", &self.config.user_agent);
        
        for (key, value) in self.headers.iter() {
            request.set_header(key, value);
        }
        
        request
    }

    pub fn delete(&mut self, url: &str) -> HttpRequest {
        let mut request = HttpRequest::delete(url);
        request.set_header("User-Agent", &self.config.user_agent);
        
        for (key, value) in self.headers.iter() {
            request.set_header(key, value);
        }
        
        request
    }

    pub fn send(&mut self, request: &HttpRequest) -> Result<HttpResponse, &'static str> {
        // 解析URL
        let (host, port, _path) = self.parse_url(&request.url)?;
        
        // 解析主机名
        let mut resolver = DnsResolver::new();
        let records = resolver.resolve(&host, crate::net::dns::DnsRecordType::A).map_err(|_| "DNS resolution failed")?;
        let ip = if let Some(record) = records.first() {
            if let Some(addr) = record.as_a_record() {
                // 使用自定义的SocketAddr类型
                crate::net::socket::SocketAddr::V4(crate::net::socket::SocketAddrV4::new(addr, port))
            } else {
                return Err("Invalid DNS record");
            }
        } else {
            return Err("No DNS records found");
        };
        
        // 建立连接
        let stream = TcpStream::connect(ip).map_err(|_| "Connection failed")?;
        
        // 发送请求
        let request_bytes = request.to_bytes();
        let _ = stream.write(&request_bytes);
        
        // 接收响应
        let mut buffer = [0u8; 4096];
        let mut response_data = Vec::new();
        
        loop {
            let bytes_read = stream.read(&mut buffer).unwrap_or(0);
            if bytes_read == 0 {
                break;
            }
            response_data.extend_from_slice(&buffer[..bytes_read]);
            
            // 检查是否收到完整的HTTP响应
            if self.is_complete_response(&response_data) {
                break;
            }
        }
        
        HttpResponse::from_bytes(&response_data)
    }

    fn parse_url(&self, url: &str) -> Result<(String, u16, String), &'static str> {
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err("Invalid URL scheme");
        }

        let url = url.trim_start_matches("http://").trim_start_matches("https://");
        let slash_pos = url.find('/').unwrap_or(url.len());
        
        let host_port = &url[..slash_pos];
        let path = if slash_pos < url.len() {
            &url[slash_pos..]
        } else {
            "/"
        };

        let colon_pos = host_port.find(':');
        let (host, port) = match colon_pos {
            Some(pos) => (
                host_port[..pos].to_string(),
                host_port[pos + 1..].parse().unwrap_or(80),
            ),
            None => (host_port.to_string(), 80),
        };

        Ok((host, port, path.to_string()))
    }

    fn is_complete_response(&self, data: &[u8]) -> bool {
        if let Ok(text) = core::str::from_utf8(data) {
            text.contains("\r\n\r\n")
        } else {
            false
        }
    }
}

/// HTTP服务器
pub struct HttpServer {
    port: u16,
    routes: BTreeMap<String, Box<dyn Fn(HttpRequest) -> HttpResponse + Send + Sync>>,
    middleware: Vec<Box<dyn Fn(&HttpRequest) -> Option<HttpResponse> + Send + Sync>>,
}

impl HttpServer {
    pub fn new(port: u16) -> Self {
        Self {
            port,
            routes: BTreeMap::new(),
            middleware: Vec::new(),
        }
    }

    pub fn add_route<F>(&mut self, path: &str, handler: F)
    where
        F: Fn(HttpRequest) -> HttpResponse + 'static + Send + Sync,
    {
        self.routes.insert(path.to_string(), Box::new(handler));
    }

    pub fn add_middleware<F>(&mut self, middleware: F)
    where
        F: Fn(&HttpRequest) -> Option<HttpResponse> + 'static + Send + Sync,
    {
        self.middleware.push(Box::new(middleware));
    }

    pub fn serve_static(&mut self, path: &str, _directory: &str) {
        let path = path.to_string();
        
        self.add_route(&path, move |_request| {
            let mut response = HttpResponse::ok();
            response.set_header("Content-Type", "text/plain");
            response.set_body(b"Static file serving not implemented");
            response
        });
    }

    pub fn start(&self) -> Result<(), &'static str> {
        use crate::net::tcp::TcpListener;
        
        let addr = crate::net::socket::SocketAddr::V4(crate::net::socket::SocketAddrV4::new(
            crate::net::socket::Ipv4Addr::new(0, 0, 0, 0),
            self.port,
        ));
        let listener = TcpListener::bind(addr)
            .map_err(|_| "Failed to bind to port")?;
        
        loop {
            let stream = listener.accept().map_err(|_| "Accept failed")?;
            
            // 处理请求
            self.handle_connection(stream);
        }
    }

    fn handle_connection(&self, stream: TcpStream) {
        let mut buffer = [0u8; 4096];
        
        match stream.read(&mut buffer) {
            Ok(bytes_read) if bytes_read > 0 => {
                let request_data = &buffer[..bytes_read];
                
                if let Ok(request) = HttpRequest::from_bytes(request_data) {
                    let response = self.process_request(request);
                    let response_bytes = response.to_bytes();
                    
                    let _ = stream.write(&response_bytes);
                }
            }
            _ => {}
        }
    }

    fn process_request(&self, request: HttpRequest) -> HttpResponse {
        // 执行中间件
        for middleware in &self.middleware {
            if let Some(response) = middleware(&request) {
                return response;
            }
        }

        // 查找路由
        for (path, handler) in &self.routes {
            if request.url.starts_with(path) {
                return handler(request);
            }
        }

        // 404 Not Found
        HttpResponse::not_found()
    }
}

impl HttpRequest {
    pub fn from_bytes(data: &[u8]) -> Result<Self, &'static str> {
        let text = core::str::from_utf8(data).map_err(|_| "Invalid UTF-8")?;
        let mut lines = text.lines();

        // 解析请求行
        let request_line = lines.next().ok_or("Missing request line")?;
        let parts: Vec<&str> = request_line.split_whitespace().collect();
        if parts.len() != 3 {
            return Err("Invalid request line");
        }

        let method = HttpMethod::from_str(parts[0]).ok_or("Invalid HTTP method")?;
        let url = parts[1].to_string();
        let version = HttpVersion::from_str(parts[2]).ok_or("Invalid HTTP version")?;

        // 解析头部
        let mut headers = HttpHeaders::new();

        for line in lines {
            if line.is_empty() {
                break;
            }

            if let Some(colon_pos) = line.find(':') {
                let key = &line[..colon_pos].trim();
                let value = &line[colon_pos + 1..].trim();
                headers.set(key, value);
            }
        }

        // 解析body
        let body_start_pos = text.find("\r\n\r\n").unwrap_or(text.len()) + 4;
        let body = data[body_start_pos..].to_vec();

        Ok(Self {
            method,
            url,
            version,
            headers,
            body,
        })
    }
}

/// WebSocket支持
pub struct WebSocket {
    #[allow(dead_code)]
    stream: TcpStream,
    #[allow(dead_code)]
    state: WebSocketState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebSocketState {
    Connecting,
    Open,
    Closing,
    Closed,
}

impl WebSocket {
    pub fn new(stream: TcpStream) -> Self {
        Self {
            stream,
            state: WebSocketState::Connecting,
        }
    }

    pub fn accept(&mut self) -> Result<(), &'static str> {
        // WebSocket握手处理
        self.state = WebSocketState::Open;
        Ok(())
    }

    pub fn send(&mut self, _message: &str) -> Result<(), &'static str> {
        // WebSocket消息发送
        Ok(())
    }

    pub fn recv(&mut self) -> Result<String, &'static str> {
        // WebSocket消息接收
        Ok(String::new())
    }

    pub fn close(&mut self) {
        self.state = WebSocketState::Closed;
    }
}

/// Cookie管理
#[derive(Debug, Clone)]
pub struct Cookie {
    pub name: String,
    pub value: String,
    pub domain: Option<String>,
    pub path: Option<String>,
    pub expires: Option<u64>,
    pub secure: bool,
    pub http_only: bool,
}

impl Cookie {
    pub fn new(name: &str, value: &str) -> Self {
        Self {
            name: name.to_string(),
            value: value.to_string(),
            domain: None,
            path: None,
            expires: None,
            secure: false,
            http_only: false,
        }
    }

    pub fn to_string(&self) -> String {
        let mut cookie = format!("{}={}", self.name, self.value);
        
        if let Some(ref domain) = self.domain {
            cookie.push_str(&format!("; Domain={}", domain));
        }
        
        if let Some(ref path) = self.path {
            cookie.push_str(&format!("; Path={}", path));
        }
        
        if let Some(expires) = self.expires {
            cookie.push_str(&format!("; Expires={}", expires));
        }
        
        if self.secure {
            cookie.push_str("; Secure");
        }
        
        if self.http_only {
            cookie.push_str("; HttpOnly");
        }
        
        cookie
    }
}

/// Session管理
#[derive(Debug, Clone)]
pub struct Session {
    pub id: String,
    pub data: BTreeMap<String, String>,
    pub created_at: u64,
    pub last_accessed: u64,
    pub max_age: u64,
}

impl Session {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            data: BTreeMap::new(),
            created_at: 0, // 简化的当前时间
            last_accessed: 0,
            max_age: 3600, // 1小时
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.data.get(key).map(|s| s.as_str())
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.data.insert(key.to_string(), value.to_string());
    }

    pub fn remove(&mut self, key: &str) {
        self.data.remove(key);
    }

    pub fn is_expired(&self) -> bool {
        // 简化的过期检查
        false
    }
}

/// 文件上传处理
#[derive(Debug, Clone)]
pub struct FileUpload {
    pub filename: String,
    pub content_type: String,
    pub content: Vec<u8>,
}

impl FileUpload {
    pub fn new(filename: &str, content_type: &str, content: &[u8]) -> Self {
        Self {
            filename: filename.to_string(),
            content_type: content_type.to_string(),
            content: content.to_vec(),
        }
    }

    pub fn save_to(&self, _path: &str) -> Result<(), &'static str> {
        // 简化的文件保存
        Ok(())
    }
}

/// 中间件支持
pub trait Middleware: Send + Sync {
    fn handle(&self, request: &HttpRequest) -> Option<HttpResponse>;
}

/// 日志中间件
pub struct LoggingMiddleware;

impl Middleware for LoggingMiddleware {
    fn handle(&self, _request: &HttpRequest) -> Option<HttpResponse> {
        // 简化的日志记录
        None
    }
}

/// 认证中间件
pub struct AuthMiddleware;

impl Middleware for AuthMiddleware {
    fn handle(&self, _request: &HttpRequest) -> Option<HttpResponse> {
        // 简化的认证检查
        None
    }
}

/// 限流中间件
pub struct RateLimitMiddleware;

impl Middleware for RateLimitMiddleware {
    fn handle(&self, _request: &HttpRequest) -> Option<HttpResponse> {
        // 简化的限流检查
        None
    }
}