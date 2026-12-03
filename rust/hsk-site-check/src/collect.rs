//! Orchestration: collect facts, classify, format report.

use crate::classify::classify;
use crate::cloudflare::{cloudflare_networks, is_global};
use crate::connect::{connect_all, control};
use crate::constants::SYSTEM_RESOLVER;
use crate::dns::{dns_mismatch, lookups, probe_addresses};
use crate::hosts::{hosts_override, hosts_text};
use crate::report::format_report;
use crate::traceroute::traceroute;
use crate::types::{BlockingFacts, Report, Target};

pub fn collect(target: &Target) -> BlockingFacts {
    let networks = cloudflare_networks();
    let lookups = lookups(&target.host);
    let mut nameservers = Vec::new();
    for lookup in &lookups {
        for name in &lookup.nameservers {
            if !nameservers.contains(name) {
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
        .find(|l| l.resolver == SYSTEM_RESOLVER)
        .map(|l| l.ips.clone())
        .unwrap_or_default();
    let public_ips: Vec<String> = lookups
        .iter()
        .filter(|l| l.resolver != SYSTEM_RESOLVER)
        .flat_map(|l| l.ips.clone())
        .collect();
    let mismatch = dns_mismatch(&system_ips, &public_ips, networks);
    let ips = probe_addresses(&system_ips, &public_ips);
    let connects = connect_all(&ips, target, networks);
    let mut trace_ran = false;
    let mut hops = Vec::new();
    if !connects.is_empty() && !connects.iter().any(|p| p.tcp_ok) {
        if let Some(trace_ip) = ips.iter().find(|ip| is_global(ip)) {
            trace_ran = true;
            hops = traceroute(trace_ip);
        }
    }
    let (control_dns_ok, control_tcp_ok) = if !connects.iter().any(|p| p.tcp_ok) {
        let (d, t) = control();
        (Some(d), Some(t))
    } else {
        (None, None)
    };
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
        control_dns_ok,
        control_tcp_ok,
    }
}

pub fn analyze(url: &str) -> Result<Report, String> {
    let target = crate::target::parse_target(url)?;
    let facts = collect(&target);
    let verdict = classify(&facts);
    let report_text = format_report(&facts, &verdict);
    let reachable = verdict.code == "reachable";
    Ok(Report {
        url: facts.url,
        host: facts.host,
        port: facts.port,
        reachable,
        code: verdict.code,
        level: verdict.level,
        summary: verdict.summary,
        report_text,
    })
}
