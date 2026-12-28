//! Check where a website is blocked from this computer — Python `OnCheckSiteBlocking`.

use std::collections::HashSet;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use regex::Regex;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{
    ClientConfig, ClientConnection, DigitallySignedStruct, Error as TlsError, RootCertStore,
    SignatureScheme, StreamOwned,
};
use serde_json::Value;

const DEFAULT_URL: &str = "https://harrix.dev/";
const CONTROL_HOST: &str = "example.com";
const HTTPS_PORT: u16 = 443;
const HTTP_PORT: u16 = 80;
const DNS_PORT: u16 = 53;
const DNS_TIMEOUT: Duration = Duration::from_secs(2);
const DOH_TIMEOUT: Duration = Duration::from_secs(4);
const TCP_TIMEOUT: Duration = Duration::from_millis(3500);
const HTTP_TIMEOUT: Duration = Duration::from_secs(4);
const HTTP_READ_LIMIT: usize = 8192;
const HTTP_CHUNK: usize = 2048;
const STATUS_OK: i32 = 200;
const STATUS_REDIRECT: i32 = 400;
const CF_ORIGIN_MIN: i32 = 520;
const CF_ORIGIN_MAX: i32 = 526;
const CF_FETCH_TIMEOUT: Duration = Duration::from_secs(4);
const TRACE_HOPS: u8 = 8;
const TRACE_WAIT_MS: u32 = 400;
const TRACE_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_PROBE_IPS: usize = 4;
const HEADER_LEN: usize = 12;
const QTYPE_A: u16 = 1;
const QTYPE_NS: u16 = 2;
const QTYPE_AAAA: u16 = 28;
const RCODE_MASK: u16 = 0xF;
const POINTER_MASK: u8 = 0xC0;
const LABEL_LENGTH_MASK: u8 = 0x3F;
const MAX_NAME_DEPTH: usize = 10;
const MAX_HOST_LENGTH: usize = 253;
const MIN_HOSTS_FIELDS: usize = 2;
const IPV4_LEN: usize = 4;
const IPV6_LEN: usize = 16;
const HOP_PAST_ROUTER: u32 = 2;
const SYSTEM_RESOLVER: &str = "System";
const DOH_RESOLVER: &str = "dns.google DoH";
const PUBLIC_RESOLVERS: [&str; 3] = ["8.8.8.8", "1.1.1.1", "9.9.9.9"];
const DECOY_SNI: &str = "example.com";
const RCODES: [&str; 6] = [
    "NOERROR", "FORMERR", "SERVFAIL", "NXDOMAIN", "NOTIMP", "REFUSED",
];
const FALLBACK_CF_CIDRS: [&str; 22] = [
    "173.245.48.0/20",
    "103.21.244.0/22",
    "103.22.200.0/22",
    "103.31.4.0/22",
    "141.101.64.0/18",
    "108.162.192.0/18",
    "190.93.240.0/20",
    "188.114.96.0/20",
    "197.234.240.0/22",
    "198.41.128.0/17",
    "162.158.0.0/15",
    "104.16.0.0/13",
    "104.24.0.0/14",
    "172.64.0.0/13",
    "131.0.72.0/22",
    "2400:cb00::/32",
    "2606:4700::/32",
    "2803:f800::/32",
    "2405:b500::/32",
    "2405:8100::/32",
    "2a06:98c0::/29",
    "2c0f:f248::/32",
];

static CF_NETWORKS: Mutex<Option<Vec<Cidr>>> = Mutex::new(None);

/// Normalized URL, host, port, and scheme.
#[derive(Clone, Debug)]
pub struct Target {
    pub url: String,
    pub host: String,
    pub port: u16,
    pub scheme: String,
}

/// One resolver answer.
#[derive(Clone, Debug)]
pub struct DnsLookup {
    pub resolver: String,
    pub ips: Vec<String>,
    pub nameservers: Vec<String>,
    pub rcode: String,
    pub error: String,
}

/// TCP, TLS, and HTTP result for one address.
#[derive(Clone, Debug)]
pub struct ConnectProbe {
    pub ip: String,
    pub on_cloudflare: bool,
    pub tcp_ok: bool,
    pub tcp_error: String,
    pub checked_tls: bool,
    pub tls_ok: bool,
    pub tls_error: String,
    pub decoy_tls_ok: Option<bool>,
    pub http_status: Option<i32>,
    pub cf_ray: bool,
    pub cf_error: Option<String>,
    pub server: String,
}

impl ConnectProbe {
    fn failed(ip: &str, on_cloudflare: bool, tcp_error: String, checked_tls: bool) -> Self {
        Self {
            ip: ip.to_string(),
            on_cloudflare,
            tcp_ok: false,
            tcp_error,
            checked_tls,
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

/// One traceroute hop. `ip` is empty when the hop timed out.
#[derive(Clone, Debug)]
pub struct TraceHop {
    pub index: u32,
    pub ip: Option<String>,
}

/// Everything measured before the verdict.
#[derive(Clone, Debug)]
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
            url: DEFAULT_URL.into(),
            host: "harrix.dev".into(),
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

#[derive(Clone, Debug)]
struct Cidr {
    network: IpAddr,
    prefix: u8,
}

/// Default URL shown in the prompt.
pub fn default_url() -> &'static str {
    DEFAULT_URL
}

/// Normalize a user-entered site into host, port, and scheme.
pub fn parse_target(raw: &str) -> Result<Target, String> {
    let mut text = raw.trim().to_string();
    if text.is_empty()
        || text
            .chars()
            .any(|ch| matches!(ch, '\r' | '\n' | '\t' | ' '))
    {
        return Err("Enter one site address, for example https://harrix.dev/".into());
    }
    if !text.contains("://") {
        text = format!("https://{text}");
    }
    let Some((scheme_raw, rest)) = text.split_once("://") else {
        return Err("Enter one site address, for example https://harrix.dev/".into());
    };
    let scheme = scheme_raw.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err("Only http and https addresses can be checked".into());
    }
    let rest = rest.split(['?', '#']).next().unwrap_or(rest);
    let (authority, path) = match rest.split_once('/') {
        Some((hostport, tail)) => (hostport, format!("/{tail}")),
        None => (rest, "/".to_string()),
    };
    let (host_raw, port) = split_host_port(authority, &scheme)?;
    let host = idna::domain_to_ascii(host_raw.trim_end_matches('.'))
        .map_err(|_| "The site name is not a valid host".to_string())?
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if host.is_empty() || host.len() > MAX_HOST_LENGTH {
        return Err("Enter one site address, for example https://harrix.dev/".into());
    }
    let default_port =
        (scheme == "https" && port == HTTPS_PORT) || (scheme == "http" && port == HTTP_PORT);
    let netloc = if default_port {
        host.clone()
    } else {
        format!("{host}:{port}")
    };
    Ok(Target {
        url: format!("{scheme}://{netloc}{path}"),
        host,
        port,
        scheme,
    })
}

/// Measure, classify, and format without calling AI.
#[cfg(test)]
pub fn measure_report(raw: &str) -> String {
    let target = match parse_target(raw) {
        Ok(target) => target,
        Err(err) => return format!("❌ {err}"),
    };
    let facts = collect(&target);
    let verdict = classify(&facts);
    format_report(&facts, &verdict)
}

/// Measure, classify, format, and optionally explain with AI.
pub fn check_url(project_root: &std::path::Path, raw: &str) -> String {
    let target = match parse_target(raw) {
        Ok(target) => target,
        Err(err) => return format!("❌ {err}"),
    };
    let facts = collect(&target);
    let verdict = classify(&facts);
    let report = format_report(&facts, &verdict);
    match crate::ai::build_prompt(project_root, "site_blocking_check", &[("REPORT", &report)]) {
        Ok(prompt) => match crate::ai::ask(project_root, &prompt, &[], None) {
            Ok(answer) if !answer.trim().is_empty() => format!("{report}\n\n{answer}"),
            Ok(_) => report,
            Err(err) => format!("{report}\n\nAI: {err:#}"),
        },
        Err(err) => format!("{report}\n\nAI: {err:#}"),
    }
}

fn split_host_port(authority: &str, scheme: &str) -> Result<(String, u16), String> {
    if authority.starts_with('[') {
        let Some(end) = authority.find(']') else {
            return Err("Enter one site address, for example https://harrix.dev/".into());
        };
        let host = authority[1..end].to_string();
        let port = if let Some(rest) = authority[end + 1..].strip_prefix(':') {
            rest.parse().map_err(|_| {
                "Enter one site address, for example https://harrix.dev/".to_string()
            })?
        } else if scheme == "https" {
            HTTPS_PORT
        } else {
            HTTP_PORT
        };
        return Ok((host, port));
    }
    if let Some((host, port_text)) = authority.rsplit_once(':') {
        if !host.contains(':') {
            let port = port_text.parse().map_err(|_| {
                "Enter one site address, for example https://harrix.dev/".to_string()
            })?;
            return Ok((host.to_string(), port));
        }
    }
    let port = if scheme == "https" {
        HTTPS_PORT
    } else {
        HTTP_PORT
    };
    Ok((authority.to_string(), port))
}

fn collect(target: &Target) -> BlockingFacts {
    let networks = cloudflare_networks();
    let lookups = lookups(&target.host);
    let mut nameservers = Vec::new();
    for lookup in &lookups {
        for name in &lookup.nameservers {
            if !nameservers.iter().any(|item| item == name) {
                nameservers.push(name.clone());
            }
        }
    }
    let cloudflare_ns = nameservers.iter().any(|name| {
        let lower = name.to_ascii_lowercase();
        lower == "cloudflare.com" || lower.ends_with(".cloudflare.com")
    });
    let system_ips = lookups
        .iter()
        .find(|lookup| lookup.resolver == SYSTEM_RESOLVER)
        .map(|lookup| lookup.ips.clone())
        .unwrap_or_default();
    let public_ips: Vec<String> = lookups
        .iter()
        .filter(|lookup| lookup.resolver != SYSTEM_RESOLVER)
        .flat_map(|lookup| lookup.ips.clone())
        .collect();
    let mismatch = dns_mismatch(&system_ips, &public_ips, &networks);
    let ips = probe_addresses(&system_ips, &public_ips);
    let connects = connect_all(&ips, target, &networks);
    let mut trace_ran = false;
    let mut hops = Vec::new();
    if !connects.is_empty() && !connects.iter().any(|probe| probe.tcp_ok) {
        if let Some(trace_ip) = ips.iter().find(|ip| is_global(ip)) {
            trace_ran = true;
            hops = traceroute(trace_ip);
        }
    }
    let mut control_dns = None;
    let mut control_tcp = None;
    if !connects.iter().any(|probe| probe.tcp_ok) {
        let (dns_ok, tcp_ok) = control();
        control_dns = Some(dns_ok);
        control_tcp = Some(tcp_ok);
    }
    BlockingFacts {
        url: target.url.clone(),
        host: target.host.clone(),
        port: target.port,
        hosts_override: hosts_override(&hosts_text(), &target.host),
        lookups,
        nameservers,
        cloudflare_ns,
        dns_mismatch: mismatch,
        connects,
        hops,
        trace_ran,
        control_dns_ok: control_dns,
        control_tcp_ok: control_tcp,
    }
}

fn classify(facts: &BlockingFacts) -> (String, String, String) {
    if let Some(address) = &facts.hosts_override {
        return (
            "hosts".into(),
            "This computer".into(),
            format!(
                "The hosts file maps {} to {address}. The request is intercepted on this computer and does not reach the router.",
                facts.host
            ),
        );
    }
    if facts.dns_mismatch {
        return dns_mismatch_verdict(facts);
    }
    if facts.connects.is_empty() {
        return no_address_verdict(facts);
    }
    if !facts.connects.iter().any(|probe| probe.tcp_ok) {
        return tcp_failed_verdict(facts);
    }
    tcp_ok_verdict(facts)
}

fn dns_mismatch_verdict(facts: &BlockingFacts) -> (String, String, String) {
    let opened = facts.connects.iter().any(|probe| {
        probe.tcp_ok
            && probe
                .http_status
                .is_some_and(|status| (STATUS_OK..STATUS_REDIRECT).contains(&status))
    });
    let summary = if opened {
        "System DNS returned a different address from the public resolvers. The site answers on the public address, so the server and Cloudflare are reachable from this network. Name resolution on this computer or the router is what fails."
    } else {
        "System DNS does not match the public resolvers. A browser that uses system DNS never asks the real address of the site."
    };
    ("dns".into(), "DNS".into(), summary.into())
}

fn no_address_verdict(facts: &BlockingFacts) -> (String, String, String) {
    let responded: Vec<&DnsLookup> = facts
        .lookups
        .iter()
        .filter(|lookup| !lookup.rcode.is_empty() || !lookup.ips.is_empty())
        .collect();
    let nxdomain = !responded.is_empty()
        && responded
            .iter()
            .all(|lookup| lookup.rcode == "NXDOMAIN" && lookup.ips.is_empty());
    if facts.control_dns_ok == Some(false) && facts.control_tcp_ok == Some(false) {
        return (
            "offline".into(),
            "No internet".into(),
            format!(
                "Neither {} nor the control name {CONTROL_HOST} resolves, and the control TCP connection does not open. This computer has no normal internet path.",
                facts.host
            ),
        );
    }
    if nxdomain && facts.control_dns_ok == Some(true) {
        return (
            "nxdomain".into(),
            "Name does not exist".into(),
            format!(
                "Resolvers agree on NXDOMAIN for {}, while {CONTROL_HOST} still resolves. The name likely does not exist. This is not a block.",
                facts.host
            ),
        );
    }
    (
        "dns_down".into(),
        "DNS unavailable".into(),
        "Neither system DNS nor the public resolvers returned an address. The failure is DNS. The check never reached the router path, Cloudflare, or the server.".into(),
    )
}

fn tcp_failed_verdict(facts: &BlockingFacts) -> (String, String, String) {
    if facts.control_tcp_ok == Some(false) {
        return (
            "offline".into(),
            "No internet".into(),
            format!(
                "TCP to {} and to the control host {CONTROL_HOST} does not open. This is a general loss of internet, not a block of one site.",
                facts.host
            ),
        );
    }
    let errors: HashSet<&str> = facts
        .connects
        .iter()
        .map(|probe| probe.tcp_error.as_str())
        .collect();
    if errors.len() == 1 && errors.contains("refused") {
        return (
            "refused".into(),
            "Port closed".into(),
            "The address resolves and the host immediately refuses the connection. The packet reached a machine. The port is closed on the server or on a filter in front of it.".into(),
        );
    }
    if !errors.is_empty() && errors.iter().all(|item| *item == "unreachable") {
        return (
            "router".into(),
            "Router".into(),
            "The operating system reports that there is no route to the address. The request does not leave this computer or the router.".into(),
        );
    }
    let last = last_answering_hop(&facts.hops);
    let cloudflare = facts.connects.iter().any(|probe| probe.on_cloudflare);
    if let Some(hop) = last {
        if hop.index == 1 && hop.ip.as_deref().is_some_and(|ip| !is_global(ip)) {
            return (
                "router".into(),
                "Router".into(),
                format!(
                    "Traceroute stops at the first hop {}. Port 443 to the site does not open. The request most likely does not leave the router. Traceroute uses ICMP, so this is a strong sign, not proof.",
                    hop.ip.as_deref().unwrap_or("")
                ),
            );
        }
        if hop.index >= HOP_PAST_ROUTER {
            let where_ip = hop.ip.clone().unwrap_or_else(|| "no address".into());
            let mut summary = format!(
                "Packets pass the router and stop arriving around hop {} ({where_ip}). The block is on the path after the router.",
                hop.index
            );
            if cloudflare {
                summary.push_str(" The address belongs to Cloudflare. The origin server is not visible from this machine.");
            }
            return ("path".into(), "Path after the router".into(), summary);
        }
    }
    let mut summary = "The name resolves the same way, but TCP to the address does not open, and the control site is reachable. This looks like filtering of the IP or of port 443.".to_string();
    if cloudflare {
        summary.push_str(" The addresses are in the Cloudflare network: the path to Cloudflare is cut, not the origin server by itself. The origin is not published outside.");
    }
    ("ip".into(), "Address network".into(), summary)
}

fn tcp_ok_verdict(facts: &BlockingFacts) -> (String, String, String) {
    let probes = &facts.connects;
    if probes
        .iter()
        .any(|probe| probe.tls_error == "certificate" && http_ok(probe))
    {
        return (
            "intercept".into(),
            "Local HTTPS intercept".into(),
            "The site certificate did not match, but the page still arrived over unverified TLS. A local HTTPS intercept is on the path: antivirus, AdGuard, or a corporate proxy.".into(),
        );
    }
    if probes.iter().any(|probe| {
        probe.tls_ok && http_ok(probe) && probe.cf_error.as_deref() != Some("blockpage")
    }) {
        let where_via = if probes
            .iter()
            .any(|probe| probe.on_cloudflare || probe.cf_ray)
        {
            "through Cloudflare"
        } else {
            "directly"
        };
        return (
            "reachable".into(),
            "Site opens".into(),
            format!("The site opens from this computer {where_via}. No block is visible on this network."),
        );
    }
    if probes
        .iter()
        .any(|probe| !probe.checked_tls && probe.tcp_ok && http_ok(probe))
    {
        return (
            "reachable".into(),
            "Site opens".into(),
            "An HTTP 2xx or 3xx response arrived. No block is visible on this network.".into(),
        );
    }
    if probes
        .iter()
        .any(|probe| probe.tls_ok && probe.cf_error.as_deref() == Some("blockpage"))
    {
        return (
            "block_page".into(),
            "Block page".into(),
            "The response body is a block page. It came from the node that finished TLS.".into(),
        );
    }
    if probes.iter().any(sni_filtered) {
        return (
            "sni".into(),
            "TLS name filter".into(),
            "TCP to the address opens, TLS with the site name breaks, and TLS with a different name to the same IP succeeds. This is a filter on the TLS name (SNI), not a dead server and not a Cloudflare policy.".into(),
        );
    }
    if probes.iter().any(|probe| {
        probe.cf_error.as_deref().is_some_and(|code| {
            matches!(code, "520" | "521" | "522" | "523" | "524" | "525" | "526")
        })
    }) {
        return (
            "origin".into(),
            "Origin server".into(),
            "The connection reaches Cloudflare, and a 520-526 code means Cloudflare could not reach the origin server. The Cloudflare edge is up. The origin is not.".into(),
        );
    }
    if probes.iter().any(|probe| {
        probe.cf_error.as_deref().is_some_and(|code| {
            matches!(
                code,
                "1003"
                    | "1006"
                    | "1007"
                    | "1008"
                    | "1010"
                    | "1015"
                    | "1020"
                    | "challenge"
                    | "blocked"
            )
        })
    }) {
        return (
            "cloudflare".into(),
            "Cloudflare policy".into(),
            "The request reached Cloudflare, and Cloudflare itself refused it or showed a challenge. This is policy or a challenge at the edge, not a silent origin.".into(),
        );
    }
    if probes.iter().any(|probe| {
        probe.tls_ok
            && probe
                .http_status
                .is_some_and(|status| status >= STATUS_REDIRECT)
    }) {
        return (
            "http".into(),
            "HTTP response".into(),
            "TLS completed, and the response was an HTTP error without a Cloudflare block code. The refusal was produced by whoever finished the handshake.".into(),
        );
    }
    if probes.iter().any(|probe| {
        probe.checked_tls && probe.tcp_ok && !probe.tls_ok && probe.tls_error == "reset"
    }) {
        return (
            "tls_reset".into(),
            "TLS reset".into(),
            "TCP opens, but TLS is reset both for the site name and for a different name. This looks like a middlebox on port 443.".into(),
        );
    }
    if probes
        .iter()
        .any(|probe| probe.checked_tls && probe.tcp_ok && !probe.tls_ok)
    {
        return (
            "tls".into(),
            "TLS break".into(),
            "TCP to the address exists, but the TLS handshake does not finish. The break is on TLS, not on DNS and not on the router.".into(),
        );
    }
    (
        "unknown".into(),
        "Could not tell".into(),
        "The measurements were not enough to name one level.".into(),
    )
}

fn format_report(facts: &BlockingFacts, verdict: &(String, String, String)) -> String {
    let mut lines = vec![
        "Check from this computer. It describes blocking only on this network.".into(),
        format!("Address: {}", facts.url),
        format!("Name: {}, port {}", facts.host, facts.port),
        String::new(),
        format!("Level: {}", verdict.1),
        verdict.2.clone(),
        String::new(),
        "DNS".into(),
    ];
    if let Some(address) = &facts.hosts_override {
        lines.push(format!("- hosts file: {} -> {address}", facts.host));
    }
    if facts.lookups.is_empty() {
        lines.push("- No answers".into());
    }
    for lookup in &facts.lookups {
        lines.push(format!("- {}: {}", lookup.resolver, format_lookup(lookup)));
    }
    if !facts.nameservers.is_empty() {
        lines.push(format!("NS: {}", facts.nameservers.join(", ")));
    }
    lines.push(format!("Cloudflare: {}", cloudflare_label(facts)));
    lines.push(String::new());
    lines.push("Connections".into());
    if facts.connects.is_empty() {
        lines.push("- Not run".into());
    }
    for probe in &facts.connects {
        lines.push(format!("- {}", format_probe(probe)));
    }
    lines.push(String::new());
    lines.push("Route".into());
    if !facts.trace_ran {
        lines.push("- Not run".into());
    } else if facts.hops.is_empty() {
        lines.push("- Traceroute returned no hops. ICMP is often filtered, so this does not prove packets stopped.".into());
    } else {
        for hop in &facts.hops {
            lines.push(format!(
                "- {}. {}",
                hop.index,
                hop.ip.as_deref().unwrap_or("timeout")
            ));
        }
    }
    lines.push(String::new());
    lines.push("Control example.com".into());
    if facts.control_dns_ok.is_none() && facts.control_tcp_ok.is_none() {
        lines.push("- Not needed".into());
    } else {
        lines.push(format!(
            "- DNS: {}, TCP 443: {}",
            yes_no(facts.control_dns_ok),
            yes_no(facts.control_tcp_ok)
        ));
    }
    lines.join("\n")
}

fn cloudflare_label(facts: &BlockingFacts) -> &'static str {
    if facts.cloudflare_ns || facts.connects.iter().any(|probe| probe.on_cloudflare) {
        "yes"
    } else if facts.nameservers.is_empty() && facts.connects.is_empty() {
        "unknown"
    } else {
        "no"
    }
}

fn format_lookup(lookup: &DnsLookup) -> String {
    if !lookup.ips.is_empty() {
        let text = lookup.ips.join(", ");
        if lookup.error.is_empty() {
            text
        } else {
            format!("{text} ({})", lookup.error)
        }
    } else if !lookup.rcode.is_empty() {
        if lookup.error.is_empty() {
            lookup.rcode.clone()
        } else {
            format!("{} ({})", lookup.rcode, lookup.error)
        }
    } else if lookup.error.is_empty() {
        "no answer".into()
    } else {
        lookup.error.clone()
    }
}

fn format_probe(probe: &ConnectProbe) -> String {
    let mut parts = vec![probe.ip.clone()];
    if probe.on_cloudflare {
        parts.push("Cloudflare".into());
    }
    parts.push(if probe.tcp_ok {
        "TCP ok".into()
    } else {
        format!(
            "TCP {}",
            if probe.tcp_error.is_empty() {
                "fail"
            } else {
                &probe.tcp_error
            }
        )
    });
    if probe.checked_tls {
        if probe.tls_ok {
            parts.push("TLS ok".into());
        } else if probe.tls_error == "certificate" {
            parts.push("TLS certificate replaced".into());
        } else if !probe.tls_error.is_empty() {
            parts.push(format!("TLS {}", probe.tls_error));
        }
        match probe.decoy_tls_ok {
            Some(true) => parts.push("other SNI succeeds".into()),
            Some(false) => parts.push("other SNI fails".into()),
            None => {}
        }
    }
    if let Some(status) = probe.http_status {
        parts.push(format!("HTTP {status}"));
    }
    if probe.cf_ray {
        parts.push("cf-ray".into());
    }
    if let Some(error) = &probe.cf_error {
        parts.push(format!("hint {error}"));
    }
    if !probe.server.is_empty() {
        parts.push(format!("server {}", probe.server));
    }
    parts.join(", ")
}

fn yes_no(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "yes",
        Some(false) => "no",
        None => "not checked",
    }
}

fn http_ok(probe: &ConnectProbe) -> bool {
    probe
        .http_status
        .is_some_and(|status| (STATUS_OK..STATUS_REDIRECT).contains(&status))
}

fn sni_filtered(probe: &ConnectProbe) -> bool {
    probe.checked_tls
        && probe.tcp_ok
        && !probe.tls_ok
        && matches!(probe.tls_error.as_str(), "timeout" | "reset" | "protocol")
        && probe.decoy_tls_ok == Some(true)
}

fn last_answering_hop(hops: &[TraceHop]) -> Option<&TraceHop> {
    hops.iter().rev().find(|hop| hop.ip.is_some())
}

fn lookups(host: &str) -> Vec<DnsLookup> {
    std::thread::scope(|scope| {
        let system = scope.spawn(|| lookup_system(host));
        let udp: Vec<_> = PUBLIC_RESOLVERS
            .iter()
            .map(|resolver| {
                let nameservers = *resolver == "8.8.8.8";
                scope.spawn(move || lookup_udp(host, resolver, nameservers))
            })
            .collect();
        let doh = scope.spawn(|| lookup_doh(host));
        let mut out = vec![system.join().unwrap_or_else(|_| DnsLookup {
            resolver: SYSTEM_RESOLVER.into(),
            ips: Vec::new(),
            nameservers: Vec::new(),
            rcode: String::new(),
            error: "thread".into(),
        })];
        for handle in udp {
            out.push(handle.join().unwrap_or(DnsLookup {
                resolver: "udp".into(),
                ips: Vec::new(),
                nameservers: Vec::new(),
                rcode: String::new(),
                error: "thread".into(),
            }));
        }
        out.push(doh.join().unwrap_or(DnsLookup {
            resolver: DOH_RESOLVER.into(),
            ips: Vec::new(),
            nameservers: Vec::new(),
            rcode: String::new(),
            error: "thread".into(),
        }));
        out
    })
}

fn lookup_system(host: &str) -> DnsLookup {
    match (host, 0).to_socket_addrs() {
        Ok(addrs) => {
            let mut ips = Vec::new();
            for addr in addrs {
                let ip = addr.ip().to_string();
                if !ips.iter().any(|item| item == &ip) {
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
                nameservers: Vec::new(),
                rcode: rcode.into(),
                error: String::new(),
            }
        }
        Err(err) => {
            let text = err.to_string();
            let not_found = err.kind() == std::io::ErrorKind::NotFound
                || err.raw_os_error() == Some(11001)
                || text.to_ascii_lowercase().contains("not known")
                || text.to_ascii_lowercase().contains("no such host");
            DnsLookup {
                resolver: SYSTEM_RESOLVER.into(),
                ips: Vec::new(),
                nameservers: Vec::new(),
                rcode: if not_found {
                    "NXDOMAIN".into()
                } else {
                    String::new()
                },
                error: if not_found { String::new() } else { text },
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
                    found_ns.extend(parsed_ns);
                } else {
                    ips.extend(parsed_ips);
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
        ips: unique(ips),
        nameservers: unique(found_ns),
        rcode,
        error,
    }
}

fn lookup_doh(host: &str) -> DnsLookup {
    let mut ips = Vec::new();
    let mut found_ns = Vec::new();
    let mut rcode = String::new();
    let mut error = String::new();
    let quoted =
        percent_encoding::utf8_percent_encode(host, percent_encoding::NON_ALPHANUMERIC).to_string();
    for qtype in [QTYPE_A, QTYPE_AAAA, QTYPE_NS] {
        let body = http_get(
            "dns.google",
            &format!("/resolve?name={quoted}&type={qtype}"),
            DOH_TIMEOUT,
        );
        if body.is_empty() {
            if error.is_empty() {
                error = "no response".into();
            }
            continue;
        }
        let Ok(payload) = serde_json::from_str::<Value>(&body) else {
            if error.is_empty() {
                error = "bad JSON".into();
            }
            continue;
        };
        if let Some(status) = payload.get("Status").and_then(Value::as_u64) {
            rcode = rcode_name(u16::try_from(status).unwrap_or(0));
        }
        let Some(answers) = payload.get("Answer").and_then(Value::as_array) else {
            continue;
        };
        for answer in answers {
            let data = answer
                .get("data")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim_end_matches('.')
                .to_string();
            let atype = answer.get("type").and_then(Value::as_u64).unwrap_or(0);
            if (atype == u64::from(QTYPE_A) || atype == u64::from(QTYPE_AAAA)) && !data.is_empty() {
                ips.push(data);
            } else if atype == u64::from(QTYPE_NS) && !data.is_empty() {
                found_ns.push(data);
            }
        }
    }
    DnsLookup {
        resolver: DOH_RESOLVER.into(),
        ips: unique(ips),
        nameservers: unique(found_ns),
        rcode,
        error,
    }
}

fn exchange_udp(host: &str, resolver: &str, qtype: u16) -> Result<Vec<u8>, String> {
    let (query, tid) = dns_query(host, qtype)?;
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|err| err.to_string())?;
    sock.set_read_timeout(Some(DNS_TIMEOUT)).ok();
    sock.send_to(&query, (resolver, DNS_PORT))
        .map_err(|err| classify_io(&err))?;
    let mut buf = [0u8; HTTP_CHUNK];
    let (len, _) = sock.recv_from(&mut buf).map_err(|err| classify_io(&err))?;
    if len < HEADER_LEN || u16::from_be_bytes([buf[0], buf[1]]) != tid {
        return Err("DNS response did not match the query".into());
    }
    Ok(buf[..len].to_vec())
}

fn dns_query(host: &str, qtype: u16) -> Result<(Vec<u8>, u16), String> {
    let tid = u16::from_be_bytes([rand_byte(), rand_byte()]);
    let mut packet = Vec::new();
    packet.extend_from_slice(&tid.to_be_bytes());
    packet.extend_from_slice(&0x0100u16.to_be_bytes());
    packet.extend_from_slice(&1u16.to_be_bytes());
    packet.extend_from_slice(&0u16.to_be_bytes());
    packet.extend_from_slice(&0u16.to_be_bytes());
    packet.extend_from_slice(&0u16.to_be_bytes());
    for label in host.trim_end_matches('.').split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err("bad host".into());
        }
        packet.push(label.len() as u8);
        packet.extend_from_slice(label.as_bytes());
    }
    packet.push(0);
    packet.extend_from_slice(&qtype.to_be_bytes());
    packet.extend_from_slice(&1u16.to_be_bytes());
    Ok((packet, tid))
}

fn rand_byte() -> u8 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|item| item.subsec_nanos())
        .unwrap_or(1);
    (nanos % 251) as u8
}

fn parse_dns_message(data: &[u8]) -> (String, Vec<String>, Vec<String>) {
    if data.len() < HEADER_LEN {
        return ("FORMERR".into(), Vec::new(), Vec::new());
    }
    let flags = u16::from_be_bytes([data[2], data[3]]);
    let questions = u16::from_be_bytes([data[4], data[5]]);
    let answers = u16::from_be_bytes([data[6], data[7]]);
    let authorities = u16::from_be_bytes([data[8], data[9]]);
    let rcode = rcode_name(flags & RCODE_MASK);
    let mut offset = HEADER_LEN;
    let mut ips = Vec::new();
    let mut nameservers = Vec::new();
    let parsed = (|| -> Result<(), ()> {
        for _ in 0..questions {
            let (_name, next) = read_name(data, offset, 0).map_err(|_| ())?;
            offset = next + 4;
        }
        for (section, count) in [(true, answers), (false, authorities)] {
            for _ in 0..count {
                let (_name, next) = read_name(data, offset, 0).map_err(|_| ())?;
                offset = next;
                if offset + 10 > data.len() {
                    return Err(());
                }
                let rtype = u16::from_be_bytes([data[offset], data[offset + 1]]);
                let rdlen = u16::from_be_bytes([data[offset + 8], data[offset + 9]]) as usize;
                offset += 10;
                let rdata_at = offset;
                offset += rdlen;
                if offset > data.len() {
                    return Err(());
                }
                if section && rtype == QTYPE_A && rdlen == IPV4_LEN {
                    ips.push(
                        Ipv4Addr::new(
                            data[rdata_at],
                            data[rdata_at + 1],
                            data[rdata_at + 2],
                            data[rdata_at + 3],
                        )
                        .to_string(),
                    );
                } else if section && rtype == QTYPE_AAAA && rdlen == IPV6_LEN {
                    let mut octets = [0u8; 16];
                    octets.copy_from_slice(&data[rdata_at..rdata_at + 16]);
                    ips.push(Ipv6Addr::from(octets).to_string());
                } else if rtype == QTYPE_NS {
                    let (ns_name, _) = read_name(data, rdata_at, 0).map_err(|_| ())?;
                    if !ns_name.is_empty() {
                        nameservers.push(ns_name.trim_end_matches('.').to_string());
                    }
                }
            }
        }
        Ok(())
    })();
    if parsed.is_err() {
        return (
            if rcode.is_empty() {
                "FORMERR".into()
            } else {
                rcode
            },
            unique(ips),
            unique(nameservers),
        );
    }
    (rcode, unique(ips), unique(nameservers))
}

fn read_name(data: &[u8], mut offset: usize, depth: usize) -> Result<(String, usize), String> {
    if depth > MAX_NAME_DEPTH {
        return Err("DNS name is too deeply compressed".into());
    }
    let mut labels = Vec::new();
    loop {
        if offset >= data.len() {
            return Err("DNS name is truncated".into());
        }
        let length = data[offset];
        if length == 0 {
            return Ok((labels.join("."), offset + 1));
        }
        if length & POINTER_MASK == POINTER_MASK {
            if offset + 1 >= data.len() {
                return Err("DNS name is truncated".into());
            }
            let pointer =
                (usize::from(length & LABEL_LENGTH_MASK) << 8) | usize::from(data[offset + 1]);
            let (pointed, _) = read_name(data, pointer, depth + 1)?;
            if !pointed.is_empty() {
                labels.push(pointed);
            }
            return Ok((labels.join("."), offset + 2));
        }
        offset += 1;
        let label = data
            .get(offset..offset + usize::from(length))
            .ok_or_else(|| "DNS name is truncated".to_string())?;
        labels.push(String::from_utf8_lossy(label).into_owned());
        offset += usize::from(length);
    }
}

fn rcode_name(rcode: u16) -> String {
    RCODES
        .get(usize::from(rcode))
        .map(|item| (*item).to_string())
        .unwrap_or_else(|| rcode.to_string())
}

fn probe_addresses(system_ips: &[String], public_ips: &[String]) -> Vec<String> {
    let mut ordered = Vec::new();
    let global_ips: Vec<&String> = system_ips
        .iter()
        .chain(public_ips)
        .filter(|ip| is_global(ip))
        .collect();
    let local_ips: Vec<&String> = system_ips.iter().filter(|ip| !is_global(ip)).collect();
    for ip in global_ips.into_iter().chain(local_ips) {
        if ordered.iter().any(|item| item == ip) {
            continue;
        }
        ordered.push(ip.clone());
        if ordered.len() >= MAX_PROBE_IPS {
            break;
        }
    }
    ordered
}

fn connect_all(ips: &[String], target: &Target, networks: &[Cidr]) -> Vec<ConnectProbe> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = ips
            .iter()
            .map(|ip| {
                let ip = ip.clone();
                let host = target.host.clone();
                let port = target.port;
                let scheme = target.scheme.clone();
                let networks = networks.to_vec();
                scope.spawn(move || connect_one(&ip, &host, port, &scheme, &networks))
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|_| ConnectProbe::failed("", false, "thread".into(), false))
            })
            .collect()
    })
}

fn connect_one(ip: &str, host: &str, port: u16, scheme: &str, networks: &[Cidr]) -> ConnectProbe {
    let on_cloudflare = ip_on_cloudflare(ip, networks);
    let use_tls = scheme == "https" && port == HTTPS_PORT;
    let sock = match connect_tcp(ip, port) {
        Ok(sock) => sock,
        Err(err) => return ConnectProbe::failed(ip, on_cloudflare, err, use_tls),
    };
    if !use_tls {
        let (status, server, cf_ray, cf_error) = read_http(sock, host);
        return ConnectProbe {
            ip: ip.to_string(),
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
    let (tls_ok, tls_error, status, server, cf_ray, cf_error) = tls_and_http(ip, port, host, sock);
    let decoy = if !tls_ok && matches!(tls_error.as_str(), "timeout" | "reset" | "protocol") {
        Some(decoy_tls(ip, port))
    } else {
        None
    };
    ConnectProbe {
        ip: ip.to_string(),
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

fn connect_tcp(ip: &str, port: u16) -> Result<TcpStream, String> {
    let addr: SocketAddr = format!("{ip}:{port}")
        .parse()
        .or_else(|_| format!("[{ip}]:{port}").parse())
        .map_err(|_| "other".to_string())?;
    TcpStream::connect_timeout(&addr, TCP_TIMEOUT).map_err(|err| tcp_error(&err))
}

fn tls_and_http(
    ip: &str,
    port: u16,
    host: &str,
    sock: TcpStream,
) -> (bool, String, Option<i32>, String, bool, Option<String>) {
    match handshake(sock, host, true) {
        Ok(mut tls) => {
            let (status, server, cf_ray, cf_error) = read_http(&mut tls, host);
            (true, String::new(), status, server, cf_ray, cf_error)
        }
        Err(err) if err == "certificate" => unverified_http(ip, port, host),
        Err(err) => (false, err, None, String::new(), false, None),
    }
}

fn unverified_http(
    ip: &str,
    port: u16,
    host: &str,
) -> (bool, String, Option<i32>, String, bool, Option<String>) {
    let sock = match connect_tcp(ip, port) {
        Ok(sock) => sock,
        Err(err) => return (false, err, None, String::new(), false, None),
    };
    match handshake(sock, host, false) {
        Ok(mut tls) => {
            let (status, server, cf_ray, cf_error) = read_http(&mut tls, host);
            (
                false,
                "certificate".into(),
                status,
                server,
                cf_ray,
                cf_error,
            )
        }
        Err(err) => (false, err, None, String::new(), false, None),
    }
}

fn decoy_tls(ip: &str, port: u16) -> bool {
    let Ok(sock) = connect_tcp(ip, port) else {
        return false;
    };
    handshake(sock, DECOY_SNI, false).is_ok()
}

fn handshake(
    sock: TcpStream,
    host: &str,
    verify: bool,
) -> Result<StreamOwned<ClientConnection, TcpStream>, String> {
    install_crypto();
    sock.set_read_timeout(Some(HTTP_TIMEOUT)).ok();
    sock.set_write_timeout(Some(HTTP_TIMEOUT)).ok();
    let config = tls_config(verify)?;
    let server_name = ServerName::try_from(host.to_string()).map_err(|_| "protocol".to_string())?;
    let conn = ClientConnection::new(config.into(), server_name)
        .map_err(|err| tls_error_text(&err.to_string()))?;
    let mut tls = StreamOwned::new(conn, sock);
    while tls.conn.is_handshaking() {
        tls.conn
            .complete_io(&mut tls.sock)
            .map_err(|err| tls_io_error(&err))?;
    }
    Ok(tls)
}

fn tls_config(verify: bool) -> Result<ClientConfig, String> {
    if verify {
        let mut roots = RootCertStore::empty();
        let native = rustls_native_certs::load_native_certs();
        for cert in native.certs {
            let _ = roots.add(cert);
        }
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        Ok(ClientConfig::builder_with_provider(
            rustls::crypto::aws_lc_rs::default_provider().into(),
        )
        .with_safe_default_protocol_versions()
        .map_err(|err| err.to_string())?
        .with_root_certificates(roots)
        .with_no_client_auth())
    } else {
        Ok(ClientConfig::builder_with_provider(
            rustls::crypto::aws_lc_rs::default_provider().into(),
        )
        .with_safe_default_protocol_versions()
        .map_err(|err| err.to_string())?
        .dangerous()
        .with_custom_certificate_verifier(std::sync::Arc::new(NoVerify))
        .with_no_client_auth())
    }
}

fn install_crypto() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    });
}

#[derive(Debug)]
struct NoVerify;

impl ServerCertVerifier for NoVerify {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, TlsError> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        rustls::crypto::aws_lc_rs::default_provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

fn read_http(
    mut stream: impl Read + Write,
    host: &str,
) -> (Option<i32>, String, bool, Option<String>) {
    let request = format!(
        "GET / HTTP/1.1\r\nHost: {host}\r\nUser-Agent: harrix-swiss-knife\r\nAccept: */*\r\nConnection: close\r\n\r\n"
    );
    if stream.write_all(request.as_bytes()).is_err() {
        return (None, String::new(), false, None);
    }
    let mut chunks = Vec::new();
    let mut total = 0usize;
    let mut buf = [0u8; HTTP_CHUNK];
    while total < HTTP_READ_LIMIT {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                chunks.extend_from_slice(&buf[..n]);
                total += n;
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&chunks).into_owned();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((text.as_str(), ""));
    let Some(caps) = status_re().captures(head) else {
        return (None, String::new(), false, extract_cf_error(&text));
    };
    let status = caps[1].parse::<i32>().ok();
    let server = header_value(head, "server");
    let cf_ray = !header_value(head, "cf-ray").is_empty();
    let mut cf_error = extract_cf_error(body);
    if cf_error.is_none() {
        if let Some(code) = status {
            if (CF_ORIGIN_MIN..=CF_ORIGIN_MAX).contains(&code) {
                cf_error = Some(code.to_string());
            }
        }
    }
    (status, server, cf_ray, cf_error)
}

fn header_value(headers: &str, name: &str) -> String {
    let prefix = format!("{}:", name.to_ascii_lowercase());
    for line in headers.split("\r\n") {
        if line.to_ascii_lowercase().starts_with(&prefix) {
            return line
                .split_once(':')
                .map(|(_, value)| value.trim().to_string())
                .unwrap_or_default();
        }
    }
    String::new()
}

fn extract_cf_error(body: &str) -> Option<String> {
    if let Some(caps) = cf_code_re().captures(body) {
        return Some(caps[1].to_string());
    }
    let lowered = body.to_lowercase();
    if lowered.contains("just a moment")
        || lowered.contains("attention required")
        || lowered.contains("cf-browser-verification")
    {
        return Some("challenge".into());
    }
    if lowered.contains("sorry, you have been blocked") || lowered.contains("access denied") {
        return Some("blocked".into());
    }
    if ["роскомнадзор", "доступ ограничен", "сайт заблокирован"]
        .iter()
        .any(|marker| lowered.contains(marker))
    {
        return Some("blockpage".into());
    }
    None
}

fn http_get(host: &str, path: &str, timeout: Duration) -> String {
    let url = format!("https://{host}{path}");
    let mut response = match ureq::get(&url)
        .header("User-Agent", "harrix-swiss-knife")
        .header("Accept", "*/*")
        .config()
        .timeout_global(Some(timeout))
        .build()
        .call()
    {
        Ok(response) => response,
        Err(_) => return String::new(),
    };
    if response.status() != 200 {
        return String::new();
    }
    response.body_mut().read_to_string().unwrap_or_default()
}

fn cloudflare_networks() -> Vec<Cidr> {
    if let Ok(guard) = CF_NETWORKS.lock() {
        if let Some(cached) = guard.as_ref() {
            return cached.clone();
        }
    }
    let fetched = fetch_cloudflare_cidrs();
    let cidrs: Vec<&str> = if fetched.is_empty() {
        FALLBACK_CF_CIDRS.to_vec()
    } else {
        fetched.iter().map(String::as_str).collect()
    };
    let networks: Vec<Cidr> = cidrs.into_iter().filter_map(parse_cidr).collect();
    if let Ok(mut guard) = CF_NETWORKS.lock() {
        *guard = Some(networks.clone());
    }
    networks
}

fn fetch_cloudflare_cidrs() -> Vec<String> {
    let mut lines = Vec::new();
    for path in ["/ips-v4", "/ips-v6"] {
        let text = http_get("www.cloudflare.com", path, CF_FETCH_TIMEOUT);
        for line in text.lines() {
            let item = line.trim();
            if item.is_empty() || item.starts_with('#') {
                continue;
            }
            if parse_cidr(item).is_some() {
                lines.push(item.to_string());
            }
        }
    }
    lines
}

fn parse_cidr(text: &str) -> Option<Cidr> {
    let (addr, prefix) = text.split_once('/')?;
    let network: IpAddr = addr.parse().ok()?;
    let prefix: u8 = prefix.parse().ok()?;
    let max = if network.is_ipv4() { 32 } else { 128 };
    (prefix <= max).then_some(Cidr { network, prefix })
}

fn ip_on_cloudflare(ip: &str, networks: &[Cidr]) -> bool {
    let Ok(address) = ip.parse::<IpAddr>() else {
        return false;
    };
    networks.iter().any(|cidr| cidr_contains(cidr, address))
}

fn cidr_contains(cidr: &Cidr, address: IpAddr) -> bool {
    match (cidr.network, address) {
        (IpAddr::V4(network), IpAddr::V4(ip)) => {
            let mask = if cidr.prefix == 0 {
                0
            } else {
                u32::MAX << (32 - cidr.prefix)
            };
            (u32::from(network) & mask) == (u32::from(ip) & mask)
        }
        (IpAddr::V6(network), IpAddr::V6(ip)) => {
            let mask = if cidr.prefix == 0 {
                0
            } else {
                u128::MAX << (128 - cidr.prefix)
            };
            (u128::from(network) & mask) == (u128::from(ip) & mask)
        }
        _ => false,
    }
}

fn is_global(ip: &str) -> bool {
    match ip.parse::<IpAddr>() {
        Ok(IpAddr::V4(addr)) => ipv4_global(addr),
        Ok(IpAddr::V6(addr)) => ipv6_global(addr),
        Err(_) => false,
    }
}

fn ipv4_global(addr: Ipv4Addr) -> bool {
    let n = u32::from(addr);
    let in_net = |network: u32, prefix: u8| {
        let mask = if prefix == 0 {
            0
        } else {
            u32::MAX << (32 - prefix)
        };
        (n & mask) == (network & mask)
    };
    !(addr.is_unspecified()
        || addr.is_loopback()
        || addr.is_private()
        || addr.is_link_local()
        || addr.is_multicast()
        || addr.is_broadcast()
        || in_net(u32::from(Ipv4Addr::new(100, 64, 0, 0)), 10)
        || in_net(u32::from(Ipv4Addr::new(192, 0, 0, 0)), 24)
        || in_net(u32::from(Ipv4Addr::new(192, 0, 2, 0)), 24)
        || in_net(u32::from(Ipv4Addr::new(198, 51, 100, 0)), 24)
        || in_net(u32::from(Ipv4Addr::new(203, 0, 113, 0)), 24)
        || in_net(u32::from(Ipv4Addr::new(240, 0, 0, 0)), 4))
}

fn ipv6_global(addr: Ipv6Addr) -> bool {
    let n = u128::from(addr);
    let in_net = |network: u128, prefix: u8| {
        let mask = if prefix == 0 {
            0
        } else {
            u128::MAX << (128 - prefix)
        };
        (n & mask) == (network & mask)
    };
    !(addr.is_unspecified()
        || addr.is_loopback()
        || addr.is_multicast()
        || in_net(u128::from(Ipv6Addr::new(0xfc00, 0, 0, 0, 0, 0, 0, 0)), 7)
        || in_net(u128::from(Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0, 0)), 10)
        || in_net(
            u128::from(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 0)),
            32,
        ))
}

fn dns_mismatch(system_ips: &[String], public_ips: &[String], networks: &[Cidr]) -> bool {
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
        return !system_global
            .iter()
            .chain(public_global.iter())
            .all(|ip| ip_on_cloudflare(ip, networks));
    }
    false
}

fn hosts_text() -> String {
    let path = if cfg!(windows) {
        let root = std::env::var("SYSTEMROOT").unwrap_or_else(|_| r"C:\Windows".into());
        PathBuf::from(root)
            .join("System32")
            .join("drivers")
            .join("etc")
            .join("hosts")
    } else {
        PathBuf::from("/etc/hosts")
    };
    std::fs::read_to_string(path).unwrap_or_default()
}

fn hosts_override(text: &str, host: &str) -> Option<String> {
    let wanted = host.to_ascii_lowercase();
    let wanted = wanted.trim_end_matches('.');
    for raw_line in text.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < MIN_HOSTS_FIELDS {
            continue;
        }
        if parts[1..]
            .iter()
            .any(|name| name.to_ascii_lowercase().trim_end_matches('.') == wanted)
        {
            return Some(parts[0].to_string());
        }
    }
    None
}

fn control() -> (bool, bool) {
    let mut ips = lookup_system(CONTROL_HOST).ips;
    if !ips.iter().any(|ip| is_global(ip)) {
        if let Ok(packet) = exchange_udp(CONTROL_HOST, "8.8.8.8", QTYPE_A) {
            ips = parse_dns_message(&packet).1;
        }
    }
    let dns_ok = ips.iter().any(|ip| is_global(ip));
    let mut tcp_ok = false;
    for ip in ips {
        if !is_global(&ip) {
            continue;
        }
        if connect_tcp(&ip, HTTPS_PORT).is_ok() {
            tcp_ok = true;
            break;
        }
    }
    (dns_ok, tcp_ok)
}

fn traceroute(ip: &str) -> Vec<TraceHop> {
    if ip.parse::<IpAddr>().is_err() {
        return Vec::new();
    }
    let command = trace_command(ip);
    let Some((program, args)) = command else {
        return Vec::new();
    };
    let out = crate::python::proc::run_argv(program, &args, None, &[], &[], TRACE_TIMEOUT);
    parse_tracert(&out.text)
}

fn trace_command(ip: &str) -> Option<(String, Vec<String>)> {
    if cfg!(windows) {
        let root = std::env::var("SYSTEMROOT").unwrap_or_else(|_| r"C:\Windows".into());
        let executable = PathBuf::from(root).join("System32").join("tracert.exe");
        Some((
            executable.to_string_lossy().into_owned(),
            vec![
                "-d".into(),
                "-h".into(),
                TRACE_HOPS.to_string(),
                "-w".into(),
                TRACE_WAIT_MS.to_string(),
                ip.to_string(),
            ],
        ))
    } else {
        Some((
            "traceroute".into(),
            vec![
                "-n".into(),
                "-m".into(),
                TRACE_HOPS.to_string(),
                "-w".into(),
                "1".into(),
                ip.to_string(),
            ],
        ))
    }
}

fn parse_tracert(text: &str) -> Vec<TraceHop> {
    let mut hops = Vec::new();
    for line in text.lines() {
        let Some(caps) = hop_re().captures(line) else {
            continue;
        };
        let index = caps[1].parse::<u32>().unwrap_or(0);
        let mut found = None;
        for token in hop_token_re().find_iter(&caps[2]) {
            let token = token.as_str();
            if token.matches('.').count() != 3 && token.matches(':').count() < 2 {
                continue;
            }
            if token.parse::<IpAddr>().is_ok() {
                found = Some(token.to_string());
                break;
            }
        }
        hops.push(TraceHop { index, ip: found });
    }
    hops
}

fn tcp_error(err: &std::io::Error) -> String {
    if err.kind() == std::io::ErrorKind::TimedOut {
        return "timeout".into();
    }
    match err.raw_os_error() {
        Some(10054 | 54 | 104) => "reset".into(),
        Some(10061 | 61 | 111) => "refused".into(),
        Some(10049 | 10050 | 10051 | 10065 | 51 | 65 | 101 | 113) => "unreachable".into(),
        Some(10060 | 60 | 110) => "timeout".into(),
        _ => match err.kind() {
            std::io::ErrorKind::ConnectionReset => "reset".into(),
            std::io::ErrorKind::ConnectionRefused => "refused".into(),
            std::io::ErrorKind::NetworkUnreachable | std::io::ErrorKind::HostUnreachable => {
                "unreachable".into()
            }
            _ => {
                let text = err.to_string().to_ascii_lowercase();
                if text.contains("timed out") || text.contains("timeout") {
                    "timeout".into()
                } else {
                    "other".into()
                }
            }
        },
    }
}

fn tls_io_error(err: &std::io::Error) -> String {
    let text = err.to_string().to_ascii_lowercase();
    if text.contains("certificate")
        || text.contains("invalid peer")
        || text.contains("unknownissuer")
    {
        "certificate".into()
    } else {
        tls_error_text(&text)
    }
}

fn tls_error_text(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    if lower.contains("certificate") {
        "certificate".into()
    } else if lower.contains("timed out") || lower.contains("timeout") {
        "timeout".into()
    } else if lower.contains("reset") || lower.contains("eof") || lower.contains("broken pipe") {
        "reset".into()
    } else {
        "protocol".into()
    }
}

fn classify_io(err: &std::io::Error) -> String {
    if err.kind() == std::io::ErrorKind::TimedOut || err.kind() == std::io::ErrorKind::WouldBlock {
        "timeout".into()
    } else {
        err.to_string()
    }
}

fn unique(items: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for item in items {
        if !out.iter().any(|existing| existing == &item) {
            out.push(item);
        }
    }
    out
}

fn status_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^HTTP/\d+(?:\.\d+)?\s+(\d{3})").expect("status regex"))
}

fn cf_code_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)error\s*(?:code)?[:\s]+(\d{3,4})").expect("cf regex"))
}

fn hop_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\s*(\d+)\s+(.*)$").expect("hop regex"))
}

fn hop_token_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[0-9A-Fa-f:.]+").expect("hop token regex"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cf_nets() -> Vec<Cidr> {
        ["104.16.0.0/13", "172.64.0.0/13"]
            .into_iter()
            .filter_map(parse_cidr)
            .collect()
    }

    #[test]
    fn parse_target_adds_https_and_default_port() {
        let target = parse_target("harrix.dev").unwrap();
        assert_eq!(target.host, "harrix.dev");
        assert_eq!(target.port, 443);
        assert_eq!(target.scheme, "https");
        assert_eq!(target.url, "https://harrix.dev/");
    }

    #[test]
    fn parse_target_rejects_blank_and_non_http() {
        assert!(parse_target("   ").unwrap_err().contains("site address"));
        assert!(parse_target("ftp://harrix.dev/")
            .unwrap_err()
            .contains("http"));
    }

    #[test]
    fn hosts_override_ignores_comments() {
        let text = "# harrix.dev\n127.0.0.1 example.com harrix.dev\n";
        assert_eq!(
            hosts_override(text, "harrix.dev").as_deref(),
            Some("127.0.0.1")
        );
        assert_eq!(hosts_override(text, "other.dev"), None);
    }

    #[test]
    fn dns_mismatch_cases() {
        let nets = cf_nets();
        assert!(!dns_mismatch(
            &["104.21.1.1".into()],
            &["172.67.2.2".into()],
            &nets
        ));
        assert!(dns_mismatch(&[], &["93.184.216.34".into()], &nets));
        assert!(dns_mismatch(
            &["8.8.8.8".into()],
            &["93.184.216.34".into()],
            &nets
        ));
    }

    #[test]
    fn parse_dns_message_reads_compressed_a_and_ns() {
        fn name(labels: &[&str]) -> Vec<u8> {
            let mut payload = Vec::new();
            for label in labels {
                payload.push(label.len() as u8);
                payload.extend_from_slice(label.as_bytes());
            }
            payload.push(0);
            payload
        }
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
        packet.extend(question);
        packet.extend_from_slice(&[0xc0, 0x0c]);
        packet.extend_from_slice(&1u16.to_be_bytes());
        packet.extend_from_slice(&1u16.to_be_bytes());
        packet.extend_from_slice(&60u32.to_be_bytes());
        packet.extend_from_slice(&4u16.to_be_bytes());
        packet.extend_from_slice(&[93, 184, 216, 34]);
        let ns = name(&["a", "iana-servers", "net"]);
        packet.extend_from_slice(&[0xc0, 0x0c]);
        packet.extend_from_slice(&2u16.to_be_bytes());
        packet.extend_from_slice(&1u16.to_be_bytes());
        packet.extend_from_slice(&60u32.to_be_bytes());
        packet.extend_from_slice(&(ns.len() as u16).to_be_bytes());
        packet.extend(ns);
        let (rcode, ips, nameservers) = parse_dns_message(&packet);
        assert_eq!(rcode, "NOERROR");
        assert_eq!(ips, vec!["93.184.216.34"]);
        assert_eq!(nameservers, vec!["a.iana-servers.net"]);
    }

    #[test]
    fn parse_tracert_windows_and_russian_timeout() {
        let timeout = "Превышен интервал ожидания для запроса.";
        let text = format!(
            "Tracing route to 104.21.1.1\n  1    <1 ms    <1 ms    <1 ms  192.168.1.1\n  2     *        *        *     {timeout}\n  3    10 ms    11 ms    12 ms  10.20.30.1\n"
        );
        let hops = parse_tracert(&text);
        assert_eq!(
            hops.iter()
                .map(|hop| (hop.index, hop.ip.clone()))
                .collect::<Vec<_>>(),
            vec![
                (1, Some("192.168.1.1".into())),
                (2, None),
                (3, Some("10.20.30.1".into()))
            ]
        );
    }

    #[test]
    fn extract_cf_error_codes_and_challenge() {
        assert_eq!(
            extract_cf_error("Error code: 1020").as_deref(),
            Some("1020")
        );
        assert_eq!(
            extract_cf_error("<title>Just a moment...</title>").as_deref(),
            Some("challenge")
        );
        assert_eq!(
            extract_cf_error("сайт заблокирован").as_deref(),
            Some("blockpage")
        );
        assert_eq!(extract_cf_error("hello"), None);
    }

    #[test]
    fn classify_hosts_and_reachable() {
        let hosts = BlockingFacts {
            hosts_override: Some("127.0.0.1".into()),
            ..BlockingFacts::default()
        };
        assert_eq!(classify(&hosts).0, "hosts");
        let reachable = BlockingFacts {
            connects: vec![ConnectProbe {
                ip: "104.21.1.1".into(),
                on_cloudflare: true,
                tcp_ok: true,
                tcp_error: String::new(),
                checked_tls: true,
                tls_ok: true,
                tls_error: String::new(),
                decoy_tls_ok: None,
                http_status: Some(200),
                cf_ray: false,
                cf_error: None,
                server: String::new(),
            }],
            ..BlockingFacts::default()
        };
        assert_eq!(classify(&reachable).0, "reachable");
        let report = format_report(&hosts, &classify(&hosts));
        assert!(report.contains("Level: This computer"));
        assert!(report.contains("127.0.0.1"));
    }

    #[test]
    #[ignore]
    fn live_harrix_dev_opens_from_this_network() {
        let report = measure_report("https://harrix.dev/");
        assert!(report.contains("Address: https://harrix.dev/"), "{report}");
        assert!(report.contains("Level: Site opens"), "{report}");
        assert!(report.contains("DNS"), "{report}");
    }
}
