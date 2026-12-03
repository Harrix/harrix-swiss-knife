//! DNS lookups: system, UDP, DoH, and wire-format parsing.

use std::collections::HashSet;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::time::Duration;

use ipnet::IpNet;

use crate::cloudflare::{http_get_body, ip_on_cloudflare, is_global};
use crate::constants::{
    DNS_PORT, DNS_TIMEOUT_MS, DOH_RESOLVER, DOH_TIMEOUT_MS, HEADER_LEN, IPV4_LEN, IPV6_LEN,
    LABEL_LENGTH_MASK, MAX_NAME_DEPTH, POINTER_MASK, PUBLIC_RESOLVERS, QTYPE_A, QTYPE_AAAA,
    QTYPE_NS, RCODE_MASK, RCODES, SYSTEM_RESOLVER,
};
use crate::types::DnsLookup;

pub fn lookups(host: &str) -> Vec<DnsLookup> {
    let host = host.to_string();
    let mut handles = Vec::new();
    handles.push(std::thread::spawn({
        let host = host.clone();
        move || lookup_system(&host)
    }));
    for resolver in PUBLIC_RESOLVERS {
        let host = host.clone();
        let resolver = (*resolver).to_string();
        let nameservers = resolver == "8.8.8.8";
        handles.push(std::thread::spawn(move || {
            lookup_udp(&host, &resolver, nameservers)
        }));
    }
    handles.push(std::thread::spawn(move || lookup_doh(&host)));
    handles
        .into_iter()
        .map(|h| h.join().unwrap_or_else(|_| DnsLookup {
            resolver: "error".into(),
            ips: vec![],
            nameservers: vec![],
            rcode: String::new(),
            error: "thread panicked".into(),
        }))
        .collect()
}

pub fn dns_mismatch(system_ips: &[String], public_ips: &[String], networks: &[IpNet]) -> bool {
    let system_global: HashSet<_> = system_ips
        .iter()
        .filter(|ip| is_global(ip))
        .cloned()
        .collect();
    let public_global: HashSet<_> = public_ips
        .iter()
        .filter(|ip| is_global(ip))
        .cloned()
        .collect();
    if system_global.is_empty() && !system_ips.is_empty() && public_global.is_empty() {
        return true;
    }
    if !public_global.is_empty() && system_global.is_empty() {
        return true;
    }
    if !system_global.is_empty()
        && !public_global.is_empty()
        && system_global.is_disjoint(&public_global)
    {
        let combined: HashSet<_> = system_global.union(&public_global).cloned().collect();
        return !combined
            .iter()
            .all(|ip| ip_on_cloudflare(ip, networks));
    }
    false
}

pub fn probe_addresses(system_ips: &[String], public_ips: &[String]) -> Vec<String> {
    let mut ordered = Vec::new();
    let global_ips: Vec<_> = system_ips
        .iter()
        .chain(public_ips.iter())
        .filter(|ip| is_global(ip))
        .cloned()
        .collect();
    let local_ips: Vec<_> = system_ips
        .iter()
        .filter(|ip| !is_global(ip))
        .cloned()
        .collect();
    for ip in global_ips.into_iter().chain(local_ips) {
        if ordered.contains(&ip) {
            continue;
        }
        ordered.push(ip);
        if ordered.len() >= crate::constants::MAX_PROBE_IPS {
            break;
        }
    }
    ordered
}

fn lookup_system(host: &str) -> DnsLookup {
    let result = format!("{host}:0").to_socket_addrs();
    match result {
        Ok(addrs) => {
            let mut ips = Vec::new();
            for addr in addrs {
                let ip = match addr {
                    SocketAddr::V4(v4) => v4.ip().to_string(),
                    SocketAddr::V6(v6) => v6.ip().to_string(),
                };
                if !ips.contains(&ip) {
                    ips.push(ip);
                }
            }
            let rcode = if ips.is_empty() {
                "NXDOMAIN"
            } else {
                "NOERROR"
            };
            DnsLookup {
                resolver: SYSTEM_RESOLVER.into(),
                ips,
                nameservers: vec![],
                rcode: rcode.into(),
                error: String::new(),
            }
        }
        Err(err) => {
            let msg = err.to_string().to_lowercase();
            #[cfg(windows)]
            {
                use std::io::ErrorKind;
                if err.kind() == ErrorKind::Other
                    || msg.contains("11001")
                    || msg.contains("no such host")
                    || msg.contains("name or service not known")
                {
                    // Fall through to NXDOMAIN heuristic below.
                }
            }
            if msg.contains("no such host")
                || msg.contains("name or service not known")
                || msg.contains("nodename nor servname")
                || msg.contains("11001")
            {
                return DnsLookup {
                    resolver: SYSTEM_RESOLVER.into(),
                    ips: vec![],
                    nameservers: vec![],
                    rcode: "NXDOMAIN".into(),
                    error: String::new(),
                };
            }
            DnsLookup {
                resolver: SYSTEM_RESOLVER.into(),
                ips: vec![],
                nameservers: vec![],
                rcode: String::new(),
                error: err.to_string(),
            }
        }
    }
}

fn lookup_udp(host: &str, resolver: &str, nameservers: bool) -> DnsLookup {
    let mut ips = Vec::new();
    let mut found_ns = Vec::new();
    let mut rcode = String::new();
    let mut error = String::new();
    let mut queries = vec![(QTYPE_A, false), (QTYPE_AAAA, false)];
    if nameservers {
        queries.push((QTYPE_NS, true));
    }
    for (qtype, collect_ns) in queries {
        match exchange_udp(host, resolver, qtype) {
            Ok(packet) => {
                let (parsed_rcode, parsed_ips, parsed_ns) = parse_dns_message(&packet);
                if !parsed_rcode.is_empty() {
                    rcode = parsed_rcode;
                }
                if collect_ns {
                    for ns in parsed_ns {
                        if !found_ns.contains(&ns) {
                            found_ns.push(ns);
                        }
                    }
                } else {
                    for ip in parsed_ips {
                        if !ips.contains(&ip) {
                            ips.push(ip);
                        }
                    }
                }
            }
            Err(err) => {
                if error.is_empty() {
                    error = err;
                }
            }
        }
    }
    DnsLookup {
        resolver: resolver.into(),
        ips,
        nameservers: found_ns,
        rcode,
        error,
    }
}

fn lookup_doh(host: &str) -> DnsLookup {
    let mut ips = Vec::new();
    let mut found_ns = Vec::new();
    let mut rcode = String::new();
    let mut error = String::new();
    let quoted = urlencoding_simple(host);
    for qtype in [QTYPE_A, QTYPE_AAAA, QTYPE_NS] {
        let path = format!("/resolve?name={quoted}&type={qtype}");
        let body = http_get_body("dns.google", &path, DOH_TIMEOUT_MS);
        if body.is_empty() {
            if error.is_empty() {
                error = "no response".into();
            }
            continue;
        }
        let Ok(payload) = serde_json::from_str::<serde_json::Value>(&body) else {
            if error.is_empty() {
                error = "bad JSON".into();
            }
            continue;
        };
        let Some(obj) = payload.as_object() else {
            continue;
        };
        if let Some(status) = obj.get("Status").and_then(|v| v.as_u64()) {
            rcode = rcode_name(status as u16);
        }
        let Some(answers) = obj.get("Answer").and_then(|v| v.as_array()) else {
            continue;
        };
        for answer in answers {
            let Some(ans) = answer.as_object() else {
                continue;
            };
            let data = ans
                .get("data")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim_end_matches('.')
                .to_string();
            let atype = ans.get("type").and_then(|v| v.as_u64()).unwrap_or(0) as u16;
            if (atype == QTYPE_A || atype == QTYPE_AAAA) && !data.is_empty() {
                if !ips.contains(&data) {
                    ips.push(data);
                }
            } else if atype == QTYPE_NS && !data.is_empty() && !found_ns.contains(&data) {
                found_ns.push(data);
            }
        }
    }
    DnsLookup {
        resolver: DOH_RESOLVER.into(),
        ips,
        nameservers: found_ns,
        rcode,
        error,
    }
}

fn urlencoding_simple(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn dns_query(host: &str, qtype: u16) -> (Vec<u8>, u16) {
    let tid = rand_u16();
    let mut packet = Vec::new();
    packet.extend_from_slice(&tid.to_be_bytes());
    packet.extend_from_slice(&0x0100u16.to_be_bytes()); // flags RD
    packet.extend_from_slice(&1u16.to_be_bytes()); // qdcount
    packet.extend_from_slice(&0u16.to_be_bytes());
    packet.extend_from_slice(&0u16.to_be_bytes());
    packet.extend_from_slice(&0u16.to_be_bytes());
    for label in host.trim_end_matches('.').split('.') {
        let raw = label.as_bytes();
        packet.push(raw.len() as u8);
        packet.extend_from_slice(raw);
    }
    packet.push(0);
    packet.extend_from_slice(&qtype.to_be_bytes());
    packet.extend_from_slice(&1u16.to_be_bytes()); // IN
    (packet, tid)
}

fn rand_u16() -> u16 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::time::{SystemTime, UNIX_EPOCH};
    let mut hasher = DefaultHasher::new();
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .hash(&mut hasher);
    std::thread::current().id().hash(&mut hasher);
    (hasher.finish() & 0xFFFF) as u16
}

pub fn exchange_udp(host: &str, resolver: &str, qtype: u16) -> Result<Vec<u8>, String> {
    let (query, tid) = dns_query(host, qtype);
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    sock.set_read_timeout(Some(Duration::from_millis(DNS_TIMEOUT_MS)))
        .map_err(|e| e.to_string())?;
    sock.set_write_timeout(Some(Duration::from_millis(DNS_TIMEOUT_MS)))
        .map_err(|e| e.to_string())?;
    let dest: SocketAddr = format!("{resolver}:{DNS_PORT}")
        .parse()
        .map_err(|e: std::net::AddrParseError| e.to_string())?;
    sock.send_to(&query, dest).map_err(|e| {
        if e.kind() == std::io::ErrorKind::TimedOut {
            "timeout".into()
        } else {
            e.to_string()
        }
    })?;
    let mut buf = [0u8; crate::constants::HTTP_CHUNK];
    let (n, _) = sock.recv_from(&mut buf).map_err(|e| {
        if e.kind() == std::io::ErrorKind::TimedOut || e.kind() == std::io::ErrorKind::WouldBlock {
            "timeout".into()
        } else {
            e.to_string()
        }
    })?;
    let data = buf[..n].to_vec();
    if data.len() < HEADER_LEN {
        return Err("DNS response did not match the query".into());
    }
    let got_tid = u16::from_be_bytes([data[0], data[1]]);
    if got_tid != tid {
        return Err("DNS response did not match the query".into());
    }
    Ok(data)
}

pub fn parse_dns_message(data: &[u8]) -> (String, Vec<String>, Vec<String>) {
    if data.len() < HEADER_LEN {
        return ("FORMERR".into(), vec![], vec![]);
    }
    let flags = u16::from_be_bytes([data[2], data[3]]);
    let questions = u16::from_be_bytes([data[4], data[5]]) as usize;
    let answers = u16::from_be_bytes([data[6], data[7]]) as usize;
    let authorities = u16::from_be_bytes([data[8], data[9]]) as usize;
    let mut rcode = rcode_name(flags & RCODE_MASK);
    let mut offset = HEADER_LEN;
    let mut ips = Vec::new();
    let mut nameservers = Vec::new();
    let parse_result = (|| -> Result<(), ()> {
        for _ in 0..questions {
            let (_name, next) = read_name(data, offset)?;
            offset = next + 4;
        }
        for (section_answers, count) in [(true, answers), (false, authorities)] {
            for _ in 0..count {
                let (_name, next) = read_name(data, offset)?;
                offset = next;
                if offset + 10 > data.len() {
                    return Err(());
                }
                let rtype = u16::from_be_bytes([data[offset], data[offset + 1]]);
                let rdlen =
                    u16::from_be_bytes([data[offset + 8], data[offset + 9]]) as usize;
                offset += 10;
                let rdata_at = offset;
                offset += rdlen;
                if offset > data.len() {
                    return Err(());
                }
                if section_answers && rtype == QTYPE_A && rdlen == IPV4_LEN {
                    let ip = Ipv4Addr::new(
                        data[rdata_at],
                        data[rdata_at + 1],
                        data[rdata_at + 2],
                        data[rdata_at + 3],
                    )
                    .to_string();
                    if !ips.contains(&ip) {
                        ips.push(ip);
                    }
                } else if section_answers && rtype == QTYPE_AAAA && rdlen == IPV6_LEN {
                    let mut octets = [0u8; 16];
                    octets.copy_from_slice(&data[rdata_at..rdata_at + 16]);
                    let ip = Ipv6Addr::from(octets).to_string();
                    if !ips.contains(&ip) {
                        ips.push(ip);
                    }
                } else if rtype == QTYPE_NS {
                    if let Ok((ns_name, _)) = read_name(data, rdata_at) {
                        let ns = ns_name.trim_end_matches('.').to_string();
                        if !ns.is_empty() && !nameservers.contains(&ns) {
                            nameservers.push(ns);
                        }
                    }
                }
            }
        }
        Ok(())
    })();
    if parse_result.is_err() && rcode.is_empty() {
        rcode = "FORMERR".into();
    }
    (rcode, ips, nameservers)
}

pub fn read_name(data: &[u8], offset: usize) -> Result<(String, usize), ()> {
    read_name_depth(data, offset, 0)
}

fn read_name_depth(data: &[u8], mut offset: usize, depth: usize) -> Result<(String, usize), ()> {
    if depth > MAX_NAME_DEPTH {
        return Err(());
    }
    let mut labels = Vec::new();
    let jumped = false;
    let mut end = offset;
    loop {
        if offset >= data.len() {
            return Err(());
        }
        let length = data[offset];
        if length == 0 {
            offset += 1;
            if !jumped {
                end = offset;
            }
            break;
        }
        if length & POINTER_MASK == POINTER_MASK {
            if offset + 1 >= data.len() {
                return Err(());
            }
            let pointer =
                (((length & LABEL_LENGTH_MASK) as usize) << 8) | data[offset + 1] as usize;
            if !jumped {
                end = offset + 2;
            }
            let (pointed, _) = read_name_depth(data, pointer, depth + 1)?;
            if !pointed.is_empty() {
                labels.push(pointed);
            }
            break;
        }
        offset += 1;
        if offset + length as usize > data.len() {
            return Err(());
        }
        let label = String::from_utf8_lossy(&data[offset..offset + length as usize]).into_owned();
        labels.push(label);
        offset += length as usize;
        if !jumped {
            end = offset;
        }
    }
    Ok((labels.join("."), end))
}

pub fn rcode_name(rcode: u16) -> String {
    RCODES
        .get(rcode as usize)
        .map(|s| (*s).to_string())
        .unwrap_or_else(|| rcode.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ipnet::IpNet;
    use std::str::FromStr;

    fn name(labels: &[&str]) -> Vec<u8> {
        let mut payload = Vec::new();
        for label in labels {
            let raw = label.as_bytes();
            payload.push(raw.len() as u8);
            payload.extend_from_slice(raw);
        }
        payload.push(0);
        payload
    }

    #[test]
    fn parse_dns_message_reads_compressed_a_and_ns() {
        let mut question = name(&["example", "com"]);
        question.extend_from_slice(&1u16.to_be_bytes());
        question.extend_from_slice(&1u16.to_be_bytes());
        let mut packet = Vec::new();
        packet.extend_from_slice(&0x1234u16.to_be_bytes());
        packet.extend_from_slice(&0x8180u16.to_be_bytes());
        packet.extend_from_slice(&1u16.to_be_bytes());
        packet.extend_from_slice(&1u16.to_be_bytes());
        packet.extend_from_slice(&1u16.to_be_bytes());
        packet.extend_from_slice(&0u16.to_be_bytes());
        packet.extend_from_slice(&question);
        // answer: pointer to name + A
        packet.push(0xc0);
        packet.push(0x0c);
        packet.extend_from_slice(&1u16.to_be_bytes());
        packet.extend_from_slice(&1u16.to_be_bytes());
        packet.extend_from_slice(&60u32.to_be_bytes());
        packet.extend_from_slice(&4u16.to_be_bytes());
        packet.extend_from_slice(&[93, 184, 216, 34]);
        // authority NS
        let ns_rdata = name(&["a", "iana-servers", "net"]);
        packet.push(0xc0);
        packet.push(0x0c);
        packet.extend_from_slice(&2u16.to_be_bytes());
        packet.extend_from_slice(&1u16.to_be_bytes());
        packet.extend_from_slice(&60u32.to_be_bytes());
        packet.extend_from_slice(&(ns_rdata.len() as u16).to_be_bytes());
        packet.extend_from_slice(&ns_rdata);

        let (rcode, ips, nameservers) = parse_dns_message(&packet);
        assert_eq!(rcode, "NOERROR");
        assert_eq!(ips, vec!["93.184.216.34".to_string()]);
        assert_eq!(nameservers, vec!["a.iana-servers.net".to_string()]);
    }

    #[test]
    fn dns_mismatch_cases() {
        let networks = vec![
            IpNet::from_str("104.16.0.0/13").unwrap(),
            IpNet::from_str("172.64.0.0/13").unwrap(),
        ];
        assert!(!dns_mismatch(
            &["104.21.1.1".into()],
            &["172.67.2.2".into()],
            &networks
        ));
        assert!(dns_mismatch(&[], &["93.184.216.34".into()], &networks));
        assert!(dns_mismatch(
            &["8.8.8.8".into()],
            &["93.184.216.34".into()],
            &networks
        ));
    }
}
