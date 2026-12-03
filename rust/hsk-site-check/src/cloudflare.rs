//! Cloudflare CIDR lists and membership checks.

use std::io::Read;
use std::net::IpAddr;
use std::str::FromStr;
use std::sync::OnceLock;
use std::time::Duration;

use ipnet::IpNet;

use crate::constants::{CF_FETCH_TIMEOUT_MS, CF_READ_LIMIT, FALLBACK_CF_CIDRS, USER_AGENT};

static CF_NETWORKS: OnceLock<Vec<IpNet>> = OnceLock::new();

pub fn cloudflare_networks() -> &'static [IpNet] {
    CF_NETWORKS.get_or_init(|| {
        let fetched = fetch_cloudflare_cidrs();
        let cidrs = if fetched.is_empty() {
            FALLBACK_CF_CIDRS.iter().map(|s| (*s).to_string()).collect()
        } else {
            fetched
        };
        cidrs
            .into_iter()
            .filter_map(|item| IpNet::from_str(&item).ok())
            .collect()
    })
}

pub fn fetch_cloudflare_cidrs() -> Vec<String> {
    let mut lines = Vec::new();
    for path in ["/ips-v4", "/ips-v6"] {
        let text = http_get_body("www.cloudflare.com", path, CF_FETCH_TIMEOUT_MS);
        for line in text.lines() {
            let item = line.trim();
            if item.is_empty() || item.starts_with('#') {
                continue;
            }
            if IpNet::from_str(item).is_ok() {
                lines.push(item.to_string());
            }
        }
    }
    lines
}

pub fn http_get_body(host: &str, path: &str, timeout_ms: u64) -> String {
    let url = format!("https://{host}{path}");
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_millis(timeout_ms))
        .user_agent(USER_AGENT)
        .build();
    match agent.get(&url).call() {
        Ok(resp) if resp.status() == 200 => {
            let mut buf = String::new();
            let mut reader = resp.into_reader().take(CF_READ_LIMIT as u64);
            let _ = reader.read_to_string(&mut buf);
            buf
        }
        _ => String::new(),
    }
}

pub fn ip_on_cloudflare(ip: &str, networks: &[IpNet]) -> bool {
    let Ok(addr) = ip.parse::<IpAddr>() else {
        return false;
    };
    networks.iter().any(|net| net.contains(&addr))
}

pub fn is_global(ip: &str) -> bool {
    match ip.parse::<IpAddr>() {
        Ok(IpAddr::V4(v4)) => {
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_unspecified()
                || v4.octets()[0] == 0)
        }
        Ok(IpAddr::V6(v6)) => {
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || is_unique_local_v6(&v6)
                || v6.is_unicast_link_local())
        }
        Err(_) => false,
    }
}

fn is_unique_local_v6(addr: &std::net::Ipv6Addr) -> bool {
    (addr.segments()[0] & 0xfe00) == 0xfc00
}
