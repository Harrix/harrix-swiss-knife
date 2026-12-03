//! Verdict classification aligned with Python `_classify`.

use crate::cloudflare::is_global;
use crate::connect::{http_ok, sni_filtered};
use crate::constants::{
    CF_ORIGIN, CF_POLICY, CONTROL_HOST, HOP_PAST_ROUTER, STATUS_REDIRECT,
};
use crate::types::{BlockingFacts, TraceHop, Verdict};

pub fn classify(facts: &BlockingFacts) -> Verdict {
    if facts.hosts_override.is_some() {
        let override_ip = facts.hosts_override.as_deref().unwrap_or("");
        return Verdict {
            code: "hosts".into(),
            level: "This computer".into(),
            summary: format!(
                "The hosts file maps {} to {override_ip}. \
                 The request is intercepted on this computer and does not reach the router.",
                facts.host
            ),
        };
    }
    if facts.dns_mismatch {
        return dns_mismatch_verdict(facts);
    }
    if facts.connects.is_empty() {
        return no_address_verdict(facts);
    }
    if !facts.connects.iter().any(|p| p.tcp_ok) {
        return tcp_failed_verdict(facts);
    }
    tcp_ok_verdict(facts)
}

fn dns_mismatch_verdict(facts: &BlockingFacts) -> Verdict {
    let opened = facts
        .connects
        .iter()
        .any(|probe| probe.tcp_ok && http_ok(probe));
    let summary = if opened {
        "System DNS returned a different address from the public resolvers. \
         The site answers on the public address, so the server and Cloudflare are reachable \
         from this network. Name resolution on this computer or the router is what fails."
            .to_string()
    } else {
        "System DNS does not match the public resolvers. \
         A browser that uses system DNS never asks the real address of the site."
            .to_string()
    };
    Verdict {
        code: "dns".into(),
        level: "DNS".into(),
        summary,
    }
}

fn no_address_verdict(facts: &BlockingFacts) -> Verdict {
    let responded: Vec<_> = facts
        .lookups
        .iter()
        .filter(|lookup| !lookup.rcode.is_empty() || !lookup.ips.is_empty())
        .collect();
    let nxdomain = !responded.is_empty()
        && responded
            .iter()
            .all(|lookup| lookup.rcode == "NXDOMAIN" && lookup.ips.is_empty());
    if facts.control_dns_ok == Some(false) && facts.control_tcp_ok == Some(false) {
        return Verdict {
            code: "offline".into(),
            level: "No internet".into(),
            summary: format!(
                "Neither {} nor the control name {CONTROL_HOST} resolves, \
                 and the control TCP connection does not open. This computer has no normal internet path.",
                facts.host
            ),
        };
    }
    if nxdomain && facts.control_dns_ok == Some(true) {
        return Verdict {
            code: "nxdomain".into(),
            level: "Name does not exist".into(),
            summary: format!(
                "Resolvers agree on NXDOMAIN for {}, while {CONTROL_HOST} still resolves. \
                 The name likely does not exist. This is not a block.",
                facts.host
            ),
        };
    }
    Verdict {
        code: "dns_down".into(),
        level: "DNS unavailable".into(),
        summary: "Neither system DNS nor the public resolvers returned an address. \
                  The failure is DNS. The check never reached the router path, Cloudflare, or the server."
            .into(),
    }
}

fn last_answering_hop(hops: &[TraceHop]) -> Option<&TraceHop> {
    hops.iter().rev().find(|hop| hop.ip.is_some())
}

fn tcp_failed_verdict(facts: &BlockingFacts) -> Verdict {
    if facts.control_tcp_ok == Some(false) {
        return Verdict {
            code: "offline".into(),
            level: "No internet".into(),
            summary: format!(
                "TCP to {} and to the control host {CONTROL_HOST} does not open. \
                 This is a general loss of internet, not a block of one site.",
                facts.host
            ),
        };
    }
    let errors: std::collections::HashSet<_> = facts
        .connects
        .iter()
        .map(|p| p.tcp_error.as_str())
        .collect();
    if errors.len() == 1 && errors.contains("refused") {
        return Verdict {
            code: "refused".into(),
            level: "Port closed".into(),
            summary: "The address resolves and the host immediately refuses the connection. \
                      The packet reached a machine. The port is closed on the server or on a filter in front of it."
                .into(),
        };
    }
    if !errors.is_empty() && errors.iter().all(|e| *e == "unreachable") {
        return Verdict {
            code: "router".into(),
            level: "Router".into(),
            summary: "The operating system reports that there is no route to the address. \
                      The request does not leave this computer or the router."
                .into(),
        };
    }
    let last = last_answering_hop(&facts.hops);
    let cloudflare = facts.connects.iter().any(|p| p.on_cloudflare);
    if let Some(last) = last {
        if last.index == 1 {
            if let Some(ip) = &last.ip {
                if !is_global(ip) {
                    return Verdict {
                        code: "router".into(),
                        level: "Router".into(),
                        summary: format!(
                            "Traceroute stops at the first hop {ip}. \
                             Port 443 to the site does not open. The request most likely does not leave the router. \
                             Traceroute uses ICMP, so this is a strong sign, not proof."
                        ),
                    };
                }
            }
        }
        if last.index >= HOP_PAST_ROUTER {
            let where_ = last.ip.as_deref().unwrap_or("no address");
            let mut summary = format!(
                "Packets pass the router and stop arriving around hop {} ({where_}). \
                 The block is on the path after the router.",
                last.index
            );
            if cloudflare {
                summary.push_str(
                    " The address belongs to Cloudflare. The origin server is not visible from this machine.",
                );
            }
            return Verdict {
                code: "path".into(),
                level: "Path after the router".into(),
                summary,
            };
        }
    }
    let mut summary = "The name resolves the same way, but TCP to the address does not open, and the control site is reachable. \
                       This looks like filtering of the IP or of port 443."
        .to_string();
    if cloudflare {
        summary.push_str(
            " The addresses are in the Cloudflare network: the path to Cloudflare is cut, \
             not the origin server by itself. The origin is not published outside.",
        );
    }
    Verdict {
        code: "ip".into(),
        level: "Address network".into(),
        summary,
    }
}

fn tcp_ok_verdict(facts: &BlockingFacts) -> Verdict {
    let probes = &facts.connects;
    if probes
        .iter()
        .any(|p| p.tls_error == "certificate" && http_ok(p))
    {
        return Verdict {
            code: "intercept".into(),
            level: "Local HTTPS intercept".into(),
            summary: "The site certificate did not match, but the page still arrived over unverified TLS. \
                      A local HTTPS intercept is on the path: antivirus, AdGuard, or a corporate proxy."
                .into(),
        };
    }
    if probes
        .iter()
        .any(|p| p.tls_ok && http_ok(p) && p.cf_error.as_deref() != Some("blockpage"))
    {
        let where_ = if probes.iter().any(|p| p.on_cloudflare || p.cf_ray) {
            "through Cloudflare"
        } else {
            "directly"
        };
        return Verdict {
            code: "reachable".into(),
            level: "Site opens".into(),
            summary: format!(
                "The site opens from this computer {where_}. No block is visible on this network."
            ),
        };
    }
    if probes
        .iter()
        .any(|p| !p.checked_tls && p.tcp_ok && http_ok(p))
    {
        return Verdict {
            code: "reachable".into(),
            level: "Site opens".into(),
            summary: "An HTTP 2xx or 3xx response arrived. No block is visible on this network."
                .into(),
        };
    }
    if probes
        .iter()
        .any(|p| p.tls_ok && p.cf_error.as_deref() == Some("blockpage"))
    {
        return Verdict {
            code: "block_page".into(),
            level: "Block page".into(),
            summary: "The response body is a block page. It came from the node that finished TLS."
                .into(),
        };
    }
    if probes.iter().any(sni_filtered) {
        return Verdict {
            code: "sni".into(),
            level: "TLS name filter".into(),
            summary: "TCP to the address opens, TLS with the site name breaks, and TLS with a different name \
                      to the same IP succeeds. This is a filter on the TLS name (SNI), not a dead server \
                      and not a Cloudflare policy."
                .into(),
        };
    }
    if probes
        .iter()
        .any(|p| p.cf_error.as_deref().is_some_and(|e| CF_ORIGIN.contains(&e)))
    {
        return Verdict {
            code: "origin".into(),
            level: "Origin server".into(),
            summary: "The connection reaches Cloudflare, and a 520-526 code means Cloudflare could not reach \
                      the origin server. The Cloudflare edge is up. The origin is not."
                .into(),
        };
    }
    if probes.iter().any(|p| {
        p.cf_error
            .as_deref()
            .is_some_and(|e| CF_POLICY.contains(&e) || e == "challenge" || e == "blocked")
    }) {
        return Verdict {
            code: "cloudflare".into(),
            level: "Cloudflare policy".into(),
            summary: "The request reached Cloudflare, and Cloudflare itself refused it or showed a challenge. \
                      This is policy or a challenge at the edge, not a silent origin."
                .into(),
        };
    }
    if probes.iter().any(|p| {
        p.tls_ok
            && p.http_status
                .is_some_and(|s| s >= STATUS_REDIRECT)
    }) {
        return Verdict {
            code: "http".into(),
            level: "HTTP response".into(),
            summary: "TLS completed, and the response was an HTTP error without a Cloudflare block code. \
                      The refusal was produced by whoever finished the handshake."
                .into(),
        };
    }
    if probes
        .iter()
        .any(|p| p.checked_tls && p.tcp_ok && !p.tls_ok && p.tls_error == "reset")
    {
        return Verdict {
            code: "tls_reset".into(),
            level: "TLS reset".into(),
            summary: "TCP opens, but TLS is reset both for the site name and for a different name. \
                      This looks like a middlebox on port 443."
                .into(),
        };
    }
    if probes
        .iter()
        .any(|p| p.checked_tls && p.tcp_ok && !p.tls_ok)
    {
        return Verdict {
            code: "tls".into(),
            level: "TLS break".into(),
            summary: "TCP to the address exists, but the TLS handshake does not finish. \
                      The break is on TLS, not on DNS and not on the router."
                .into(),
        };
    }
    Verdict {
        code: "unknown".into(),
        level: "Could not tell".into(),
        summary: "The measurements were not enough to name one level.".into(),
    }
}
