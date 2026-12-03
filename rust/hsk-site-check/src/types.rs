//! Shared data types for the site blocking check.

use crate::constants::{DEFAULT_URL, HTTPS_PORT};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub url: String,
    pub host: String,
    pub port: u16,
    pub scheme: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsLookup {
    pub resolver: String,
    pub ips: Vec<String>,
    pub nameservers: Vec<String>,
    pub rcode: String,
    pub error: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectProbe {
    pub ip: String,
    pub on_cloudflare: bool,
    pub tcp_ok: bool,
    pub tcp_error: String,
    pub checked_tls: bool,
    pub tls_ok: bool,
    pub tls_error: String,
    pub decoy_tls_ok: Option<bool>,
    pub http_status: Option<u16>,
    pub cf_ray: bool,
    pub cf_error: Option<String>,
    pub server: String,
}

impl ConnectProbe {
    pub fn new(ip: impl Into<String>, on_cloudflare: bool) -> Self {
        Self {
            ip: ip.into(),
            on_cloudflare,
            tcp_ok: false,
            tcp_error: String::new(),
            checked_tls: true,
            tls_ok: false,
            tls_error: String::new(),
            decoy_tls_ok: None,
            http_status: None,
            cf_ray: false,
            cf_error: None,
            server: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceHop {
    pub index: u32,
    pub ip: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockingFacts {
    pub url: String,
    pub host: String,
    pub port: u16,
    pub hosts_override: Option<String>,
    pub lookups: Vec<DnsLookup>,
    pub nameservers: Vec<String>,
    pub cloudflare_ns: bool,
    pub dns_mismatch: bool,
    pub connects: Vec<ConnectProbe>,
    pub hops: Vec<TraceHop>,
    pub trace_ran: bool,
    pub control_dns_ok: Option<bool>,
    pub control_tcp_ok: Option<bool>,
}

impl Default for BlockingFacts {
    fn default() -> Self {
        Self {
            url: DEFAULT_URL.to_string(),
            host: "harrix.dev".to_string(),
            port: HTTPS_PORT,
            hosts_override: None,
            lookups: Vec::new(),
            nameservers: Vec::new(),
            cloudflare_ns: false,
            dns_mismatch: false,
            connects: Vec::new(),
            hops: Vec::new(),
            trace_ran: false,
            control_dns_ok: None,
            control_tcp_ok: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub code: String,
    pub level: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub url: String,
    pub host: String,
    pub port: u16,
    pub reachable: bool,
    pub code: String,
    pub level: String,
    pub summary: String,
    pub report_text: String,
}
