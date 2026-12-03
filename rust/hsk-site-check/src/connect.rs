//! TCP / TLS / HTTP probes and Cloudflare body hints.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

use ipnet::IpNet;
use native_tls::TlsConnector;

use crate::cloudflare::{ip_on_cloudflare, is_global};
use crate::constants::{
    BLOCK_PAGE_MARKERS, CF_ORIGIN_MAX, CF_ORIGIN_MIN, DECOY_SNI, HTTP_CHUNK, HTTP_READ_LIMIT,
    HTTP_TIMEOUT_MS, HTTPS_PORT, STATUS_OK, TCP_TIMEOUT_MS, TLS_BREAKS, USER_AGENT,
};
use crate::dns::exchange_udp;
use crate::types::{ConnectProbe, Target};
use crate::constants::{CONTROL_HOST, QTYPE_A};

pub fn connect_all(ips: &[String], target: &Target, networks: &[IpNet]) -> Vec<ConnectProbe> {
    if ips.is_empty() {
        return Vec::new();
    }
    let host = target.host.clone();
    let port = target.port;
    let scheme = target.scheme.clone();
    let networks = networks.to_vec();
    let mut handles = Vec::new();
    for ip in ips {
        let ip = ip.clone();
        let host = host.clone();
        let scheme = scheme.clone();
        let networks = networks.clone();
        handles.push(std::thread::spawn(move || {
            connect_one(&ip, &host, port, &scheme, &networks)
        }));
    }
    handles
        .into_iter()
        .map(|h| {
            h.join().unwrap_or_else(|_| ConnectProbe::new("?", false))
        })
        .collect()
}

pub fn connect_one(
    ip: &str,
    host: &str,
    port: u16,
    scheme: &str,
    networks: &[IpNet],
) -> ConnectProbe {
    let on_cloudflare = ip_on_cloudflare(ip, networks);
    let use_tls = scheme == "https" && port == HTTPS_PORT;
    let addr = match parse_socket_addr(ip, port) {
        Ok(a) => a,
        Err(_) => {
            let mut probe = ConnectProbe::new(ip, on_cloudflare);
            probe.tcp_error = "other".into();
            probe.checked_tls = use_tls;
            return probe;
        }
    };
    let sock = match TcpStream::connect_timeout(&addr, Duration::from_millis(TCP_TIMEOUT_MS)) {
        Ok(s) => s,
        Err(exc) => {
            let mut probe = ConnectProbe::new(ip, on_cloudflare);
            probe.tcp_error = tcp_error(&exc);
            probe.checked_tls = use_tls;
            return probe;
        }
    };
    let _ = sock.set_read_timeout(Some(Duration::from_millis(HTTP_TIMEOUT_MS)));
    let _ = sock.set_write_timeout(Some(Duration::from_millis(HTTP_TIMEOUT_MS)));

    if !use_tls {
        let (status, server, cf_ray, cf_error) = read_http(&mut &sock, host);
        return ConnectProbe {
            ip: ip.into(),
            on_cloudflare,
            tcp_ok: true,
            tcp_error: String::new(),
            checked_tls: false,
            tls_ok: false,
            tls_error: String::new(),
            decoy_tls_ok: None,
            http_status: status,
            cf_ray,
            cf_error,
            server,
        };
    }

    let (tls_ok, tls_error, status, server, cf_ray, cf_error) =
        tls_and_http(ip, port, host, sock);
    let mut decoy = None;
    if !tls_ok && TLS_BREAKS.contains(&tls_error.as_str()) {
        decoy = Some(decoy_tls(ip, port));
    }
    ConnectProbe {
        ip: ip.into(),
        on_cloudflare,
        tcp_ok: true,
        tcp_error: String::new(),
        checked_tls: true,
        tls_ok,
        tls_error,
        decoy_tls_ok: decoy,
        http_status: status,
        cf_ray,
        cf_error,
        server,
    }
}

fn parse_socket_addr(ip: &str, port: u16) -> Result<SocketAddr, ()> {
    format!("[{ip}]:{port}")
        .parse()
        .or_else(|_| format!("{ip}:{port}").parse())
        .map_err(|_| ())
}

pub fn control() -> (bool, bool) {
    let mut ips: Vec<String> = Vec::new();
    if let Ok(addrs) = format!("{CONTROL_HOST}:{HTTPS_PORT}").to_socket_addrs() {
        for addr in addrs {
            let ip = match addr {
                SocketAddr::V4(v4) => v4.ip().to_string(),
                SocketAddr::V6(v6) => v6.ip().to_string(),
            };
            if !ips.contains(&ip) {
                ips.push(ip);
            }
        }
    }
    if !ips.iter().any(|ip| is_global(ip)) {
        if let Ok(packet) = exchange_udp(CONTROL_HOST, "8.8.8.8", QTYPE_A) {
            let (_rcode, resolved, _ns) = crate::dns::parse_dns_message(&packet);
            ips = resolved;
        } else {
            ips.clear();
        }
    }
    let dns_ok = ips.iter().any(|ip| is_global(ip));
    let mut tcp_ok = false;
    for ip in &ips {
        if !is_global(ip) {
            continue;
        }
        if let Ok(addr) = parse_socket_addr(ip, HTTPS_PORT) {
            if TcpStream::connect_timeout(&addr, Duration::from_millis(TCP_TIMEOUT_MS)).is_ok() {
                tcp_ok = true;
                break;
            }
        }
    }
    (dns_ok, tcp_ok)
}

fn decoy_tls(ip: &str, port: u16) -> bool {
    let Ok(addr) = parse_socket_addr(ip, port) else {
        return false;
    };
    let Ok(stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(TCP_TIMEOUT_MS)) else {
        return false;
    };
    let Ok(connector) = TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .build()
    else {
        return false;
    };
    connector.connect(DECOY_SNI, stream).is_ok()
}

fn tls_and_http(
    ip: &str,
    port: u16,
    host: &str,
    sock: TcpStream,
) -> (bool, String, Option<u16>, String, bool, Option<String>) {
    let Ok(connector) = TlsConnector::new() else {
        return (false, "protocol".into(), None, String::new(), false, None);
    };
    match connector.connect(host, sock) {
        Ok(mut tls) => {
            let (status, server, cf_ray, cf_error) = read_http(&mut tls, host);
            (true, String::new(), status, server, cf_ray, cf_error)
        }
        Err(err) => {
            let msg = err.to_string().to_lowercase();
            if msg.contains("certificate") || msg.contains("cert") {
                return unverified_http(ip, port, host);
            }
            (false, tls_error_from_display(&err), None, String::new(), false, None)
        }
    }
}

fn unverified_http(
    ip: &str,
    port: u16,
    host: &str,
) -> (bool, String, Option<u16>, String, bool, Option<String>) {
    let Ok(addr) = parse_socket_addr(ip, port) else {
        return (false, "other".into(), None, String::new(), false, None);
    };
    let Ok(bare) = TcpStream::connect_timeout(&addr, Duration::from_millis(TCP_TIMEOUT_MS)) else {
        return (false, "timeout".into(), None, String::new(), false, None);
    };
    let Ok(connector) = TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .build()
    else {
        return (false, "protocol".into(), None, String::new(), false, None);
    };
    match connector.connect(host, bare) {
        Ok(mut tls) => {
            let (status, server, cf_ray, cf_error) = read_http(&mut tls, host);
            (false, "certificate".into(), status, server, cf_ray, cf_error)
        }
        Err(err) => (false, tls_error_from_display(&err), None, String::new(), false, None),
    }
}

fn read_http<S: Read + Write>(
    sock: &mut S,
    host: &str,
) -> (Option<u16>, String, bool, Option<String>) {
    let request = format!(
        "GET / HTTP/1.1\r\nHost: {host}\r\nUser-Agent: {USER_AGENT}\r\nAccept: */*\r\nConnection: close\r\n\r\n"
    );
    if sock.write_all(request.as_bytes()).is_err() {
        return (None, String::new(), false, None);
    }
    let mut chunks = Vec::new();
    let mut total = 0usize;
    let mut buf = [0u8; HTTP_CHUNK];
    while total < HTTP_READ_LIMIT {
        match sock.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                chunks.extend_from_slice(&buf[..n]);
                total += n;
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&chunks);
    let (head, body) = match text.split_once("\r\n\r\n") {
        Some((h, b)) => (h, b),
        None => return (None, String::new(), false, extract_cf_error(&text)),
    };
    let status = parse_status(head);
    let Some(status) = status else {
        return (None, String::new(), false, extract_cf_error(&text));
    };
    let server = header_value(head, "server");
    let cf_ray = !header_value(head, "cf-ray").is_empty();
    let mut cf_error = extract_cf_error(body);
    if cf_error.is_none() && (CF_ORIGIN_MIN..=CF_ORIGIN_MAX).contains(&status) {
        cf_error = Some(status.to_string());
    }
    (Some(status), server, cf_ray, cf_error)
}

fn parse_status(head: &str) -> Option<u16> {
    let first = head.lines().next()?;
    let mut parts = first.split_whitespace();
    let version = parts.next()?;
    if !version.starts_with("HTTP/") {
        return None;
    }
    parts.next()?.parse().ok()
}

pub fn header_value(headers: &str, name: &str) -> String {
    let prefix = format!("{}:", name.to_ascii_lowercase());
    for line in headers.split("\r\n") {
        if line.to_ascii_lowercase().starts_with(&prefix) {
            return line
                .split_once(':')
                .map(|(_, v)| v.trim().to_string())
                .unwrap_or_default();
        }
    }
    String::new()
}

pub fn extract_cf_error(body: &str) -> Option<String> {
    let re = regex_cf_code(body);
    if let Some(code) = re {
        return Some(code);
    }
    let lowered = body.to_ascii_lowercase();
    if lowered.contains("just a moment")
        || lowered.contains("attention required")
        || lowered.contains("cf-browser-verification")
    {
        return Some("challenge".into());
    }
    if lowered.contains("sorry, you have been blocked") || lowered.contains("access denied") {
        return Some("blocked".into());
    }
    for marker in BLOCK_PAGE_MARKERS {
        if lowered.contains(marker) {
            return Some("blockpage".into());
        }
    }
    None
}

fn regex_cf_code(body: &str) -> Option<String> {
    // Mirrors Python: r"error\s*(?:code)?[:\s]+(\d{3,4})" (case-insensitive).
    let lower = body.to_ascii_lowercase();
    let mut search_from = 0;
    while let Some(rel) = lower[search_from..].find("error") {
        let start = search_from + rel;
        let after = &body[start + "error".len()..];
        let mut chars = after.chars().peekable();
        while chars.peek().is_some_and(|c| c.is_whitespace()) {
            chars.next();
        }
        let rest: String = chars.collect();
        let rest_lower = rest.to_ascii_lowercase();
        let after_code = if rest_lower.starts_with("code") {
            rest[4..].to_string()
        } else {
            rest
        };
        let mut chars = after_code.chars().peekable();
        let mut saw_sep = false;
        while chars.peek().is_some_and(|c| c.is_whitespace() || *c == ':') {
            saw_sep = true;
            chars.next();
        }
        if !saw_sep && !rest_lower.starts_with("code") {
            search_from = start + 1;
            continue;
        }
        let digits: String = chars
            .take_while(|c| c.is_ascii_digit())
            .take(4)
            .collect();
        if (3..=4).contains(&digits.len()) {
            return Some(digits);
        }
        search_from = start + 1;
    }
    None
}

pub fn tcp_error(exc: &std::io::Error) -> String {
    if exc.kind() == std::io::ErrorKind::TimedOut {
        return "timeout".into();
    }
    #[cfg(windows)]
    {
        if let Some(code) = exc.raw_os_error() {
            use crate::constants::win;
            if code == win::RESET {
                return "reset".into();
            }
            if code == win::REFUSED {
                return "refused".into();
            }
            if win::UNREACHABLE.contains(&code) {
                return "unreachable".into();
            }
            if code == win::TIMEOUT {
                return "timeout".into();
            }
        }
    }
    #[cfg(unix)]
    {
        if let Some(code) = exc.raw_os_error() {
            if matches!(code, 54 | 104) {
                return "reset".into();
            }
            if matches!(code, 61 | 111) {
                return "refused".into();
            }
            if matches!(code, 51 | 65 | 101 | 113) {
                return "unreachable".into();
            }
            if matches!(code, 60 | 110) {
                return "timeout".into();
            }
        }
    }
    let text = exc.to_string().to_lowercase();
    if text.contains("timed out") || text.contains("timeout") {
        return "timeout".into();
    }
    "other".into()
}

fn tls_error_from_display(err: &impl std::fmt::Display) -> String {
    let text = err.to_string().to_lowercase();
    if text.contains("certificate") || text.contains("cert") {
        return "certificate".into();
    }
    if text.contains("timed out") || text.contains("timeout") {
        return "timeout".into();
    }
    if text.contains("reset") || text.contains("eof") || text.contains("broken pipe") {
        return "reset".into();
    }
    "protocol".into()
}

pub fn http_ok(probe: &ConnectProbe) -> bool {
    probe
        .http_status
        .is_some_and(|s| (STATUS_OK..crate::constants::STATUS_REDIRECT).contains(&s))
}

pub fn sni_filtered(probe: &ConnectProbe) -> bool {
    probe.checked_tls
        && probe.tcp_ok
        && !probe.tls_ok
        && TLS_BREAKS.contains(&probe.tls_error.as_str())
        && probe.decoy_tls_ok == Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_cf_error_codes_and_challenge() {
        assert_eq!(extract_cf_error("Error code: 1020").as_deref(), Some("1020"));
        assert_eq!(
            extract_cf_error("<title>Just a moment...</title>").as_deref(),
            Some("challenge")
        );
        let blocked = "сайт заблокирован";
        assert_eq!(extract_cf_error(blocked).as_deref(), Some("blockpage"));
        assert_eq!(extract_cf_error("hello"), None);
    }
}
