//! Traceroute / tracert helpers.

use std::net::IpAddr;
use std::process::Command;
use std::time::Duration;

use crate::constants::{IPV4_DOTS, IPV6_MIN_COLONS, TRACE_HOPS, TRACE_TIMEOUT_SECS, TRACE_WAIT_MS};
use crate::types::TraceHop;

pub fn traceroute(ip: &str) -> Vec<TraceHop> {
    if ip.parse::<IpAddr>().is_err() {
        return Vec::new();
    }
    let Some(command) = trace_command(ip) else {
        return Vec::new();
    };
    let output = Command::new(&command[0])
        .args(&command[1..])
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    // Soft timeout is approximate; Command::output waits. Prefer killing via timeout crate
    // is heavy; Python uses subprocess timeout — we rely on tracert -w and -h limits.
    let _ = Duration::from_secs(TRACE_TIMEOUT_SECS);
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_tracert(&stdout)
}

fn trace_command(ip: &str) -> Option<Vec<String>> {
    #[cfg(windows)]
    {
        let root = std::env::var("SYSTEMROOT").unwrap_or_else(|_| r"C:\Windows".to_string());
        let executable = format!(r"{root}\System32\tracert.exe");
        Some(vec![
            executable,
            "-d".into(),
            "-h".into(),
            TRACE_HOPS.to_string(),
            "-w".into(),
            TRACE_WAIT_MS.to_string(),
            ip.into(),
        ])
    }
    #[cfg(not(windows))]
    {
        let executable = which_traceroute()?;
        Some(vec![
            executable,
            "-n".into(),
            "-m".into(),
            TRACE_HOPS.to_string(),
            "-w".into(),
            "1".into(),
            ip.into(),
        ])
    }
}

#[cfg(not(windows))]
fn which_traceroute() -> Option<String> {
    let output = Command::new("which").arg("traceroute").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
}

pub fn parse_tracert(text: &str) -> Vec<TraceHop> {
    let mut hops = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let Some(index_str) = parts.next() else {
            continue;
        };
        let Ok(index) = index_str.parse::<u32>() else {
            continue;
        };
        let rest = parts.next().unwrap_or("");
        let mut found = String::new();
        for token in extract_ip_like_tokens(rest) {
            let dots = token.chars().filter(|c| *c == '.').count();
            let colons = token.chars().filter(|c| *c == ':').count();
            if dots != IPV4_DOTS && colons < IPV6_MIN_COLONS {
                continue;
            }
            if let Ok(addr) = token.parse::<IpAddr>() {
                found = addr.to_string();
                break;
            }
        }
        hops.push(TraceHop {
            index,
            ip: if found.is_empty() {
                None
            } else {
                Some(found)
            },
        });
    }
    hops
}

fn extract_ip_like_tokens(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_ascii_hexdigit() || ch == '.' || ch == ':' {
            current.push(ch);
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_tracert_windows_and_russian_timeout() {
        let timeout = "Превышен интервал ожидания для запроса.";
        let text = format!(
            r#"
Tracing route to 104.21.1.1
  1    <1 ms    <1 ms    <1 ms  192.168.1.1
  2     *        *        *     {timeout}
  3    10 ms    11 ms    12 ms  10.20.30.1
"#
        );
        let hops = parse_tracert(&text);
        assert_eq!(
            hops
                .iter()
                .map(|h| (h.index, h.ip.clone()))
                .collect::<Vec<_>>(),
            vec![
                (1, Some("192.168.1.1".into())),
                (2, None),
                (3, Some("10.20.30.1".into())),
            ]
        );
    }
}
