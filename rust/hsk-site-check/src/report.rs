//! Plain-text report formatting.

use crate::types::{BlockingFacts, ConnectProbe, DnsLookup, Verdict};

pub fn format_report(facts: &BlockingFacts, verdict: &Verdict) -> String {
    let mut lines = vec![
        "Check from this computer. It describes blocking only on this network.".to_string(),
        format!("Address: {}", facts.url),
        format!("Name: {}, port {}", facts.host, facts.port),
        String::new(),
        format!("Level: {}", verdict.level),
        verdict.summary.clone(),
        String::new(),
        "DNS".to_string(),
    ];
    if let Some(override_ip) = &facts.hosts_override {
        lines.push(format!(
            "- hosts file: {} -> {override_ip}",
            facts.host
        ));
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
        lines.push(
            "- Traceroute returned no hops. ICMP is often filtered, so this does not prove packets stopped."
                .into(),
        );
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

fn format_lookup(lookup: &DnsLookup) -> String {
    if !lookup.ips.is_empty() {
        let text = lookup.ips.join(", ");
        if !lookup.error.is_empty() {
            return format!("{text} ({})", lookup.error);
        }
        return text;
    }
    if !lookup.rcode.is_empty() {
        if !lookup.error.is_empty() {
            return format!("{} ({})", lookup.rcode, lookup.error);
        }
        return lookup.rcode.clone();
    }
    if lookup.error.is_empty() {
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
    if probe.tcp_ok {
        parts.push("TCP ok".into());
    } else {
        let err = if probe.tcp_error.is_empty() {
            "fail"
        } else {
            &probe.tcp_error
        };
        parts.push(format!("TCP {err}"));
    }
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
    if let Some(cf_error) = &probe.cf_error {
        parts.push(format!("hint {cf_error}"));
    }
    if !probe.server.is_empty() {
        parts.push(format!("server {}", probe.server));
    }
    parts.join(", ")
}

fn cloudflare_label(facts: &BlockingFacts) -> &'static str {
    if facts.cloudflare_ns || facts.connects.iter().any(|p| p.on_cloudflare) {
        "yes"
    } else if facts.nameservers.is_empty() && facts.connects.is_empty() {
        "unknown"
    } else {
        "no"
    }
}

fn yes_no(value: Option<bool>) -> &'static str {
    match value {
        None => "not checked",
        Some(true) => "yes",
        Some(false) => "no",
    }
}
