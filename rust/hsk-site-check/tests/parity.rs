//! Offline parity tests aligned with Python `tests/test_check_site_blocking.py`.

use hsk_site_check::classify::classify;
use hsk_site_check::report::format_report;
use hsk_site_check::types::{BlockingFacts, ConnectProbe, DnsLookup, TraceHop};

#[test]
fn classify_hosts_file() {
    let mut facts = BlockingFacts::default();
    facts.hosts_override = Some("127.0.0.1".into());
    let v = classify(&facts);
    assert_eq!(v.code, "hosts");
    assert_eq!(v.level, "This computer");
}

#[test]
fn classify_dns_when_public_address_still_opens() {
    let facts = BlockingFacts {
        dns_mismatch: true,
        connects: vec![ConnectProbe {
            ip: "104.21.1.1".into(),
            tcp_ok: true,
            tls_ok: true,
            http_status: Some(200),
            ..ConnectProbe::new("104.21.1.1", false)
        }],
        ..BlockingFacts::default()
    };
    let v = classify(&facts);
    assert_eq!(v.code, "dns");
    assert_eq!(v.level, "DNS");
    assert!(v.summary.contains("public"));
}

#[test]
fn classify_router_when_trace_dies_on_gateway() {
    let facts = BlockingFacts {
        connects: vec![ConnectProbe {
            ip: "104.21.1.1".into(),
            on_cloudflare: true,
            tcp_error: "timeout".into(),
            ..ConnectProbe::new("104.21.1.1", true)
        }],
        hops: vec![
            TraceHop {
                index: 1,
                ip: Some("192.168.1.1".into()),
            },
            TraceHop {
                index: 2,
                ip: None,
            },
            TraceHop {
                index: 3,
                ip: None,
            },
        ],
        trace_ran: true,
        control_dns_ok: Some(true),
        control_tcp_ok: Some(true),
        ..BlockingFacts::default()
    };
    let v = classify(&facts);
    assert_eq!(v.code, "router");
    assert_eq!(v.level, "Router");
}

#[test]
fn classify_sni_filter() {
    let facts = BlockingFacts {
        connects: vec![ConnectProbe {
            ip: "104.21.1.1".into(),
            tcp_ok: true,
            tls_ok: false,
            tls_error: "reset".into(),
            decoy_tls_ok: Some(true),
            ..ConnectProbe::new("104.21.1.1", false)
        }],
        ..BlockingFacts::default()
    };
    assert_eq!(classify(&facts).code, "sni");
}

#[test]
fn classify_cloudflare_origin_and_policy() {
    let origin = BlockingFacts {
        connects: vec![ConnectProbe {
            ip: "104.21.1.1".into(),
            on_cloudflare: true,
            tcp_ok: true,
            tls_ok: true,
            http_status: Some(522),
            cf_error: Some("522".into()),
            cf_ray: true,
            ..ConnectProbe::new("104.21.1.1", true)
        }],
        ..BlockingFacts::default()
    };
    let policy = BlockingFacts {
        connects: vec![ConnectProbe {
            ip: "104.21.1.1".into(),
            on_cloudflare: true,
            tcp_ok: true,
            tls_ok: true,
            http_status: Some(403),
            cf_error: Some("1020".into()),
            cf_ray: true,
            ..ConnectProbe::new("104.21.1.1", true)
        }],
        ..BlockingFacts::default()
    };
    assert_eq!(classify(&origin).code, "origin");
    assert_eq!(classify(&policy).code, "cloudflare");
}

#[test]
fn classify_reachable_and_nxdomain() {
    let reachable = BlockingFacts {
        connects: vec![ConnectProbe {
            ip: "104.21.1.1".into(),
            on_cloudflare: true,
            tcp_ok: true,
            tls_ok: true,
            http_status: Some(200),
            ..ConnectProbe::new("104.21.1.1", true)
        }],
        ..BlockingFacts::default()
    };
    let missing = BlockingFacts {
        lookups: vec![
            DnsLookup {
                resolver: "System".into(),
                ips: vec![],
                nameservers: vec![],
                rcode: "NXDOMAIN".into(),
                error: String::new(),
            },
            DnsLookup {
                resolver: "8.8.8.8".into(),
                ips: vec![],
                nameservers: vec![],
                rcode: "NXDOMAIN".into(),
                error: String::new(),
            },
        ],
        control_dns_ok: Some(true),
        control_tcp_ok: Some(true),
        ..BlockingFacts::default()
    };
    assert_eq!(classify(&reachable).code, "reachable");
    assert_eq!(classify(&missing).code, "nxdomain");
}

#[test]
fn format_report_names_the_level() {
    let mut facts = BlockingFacts::default();
    facts.hosts_override = Some("127.0.0.1".into());
    let verdict = classify(&facts);
    let report = format_report(&facts, &verdict);
    assert!(report.contains("Level: This computer"));
    assert!(report.contains("127.0.0.1"));
}
