//! System hosts-file override detection.

use std::fs;
use std::path::PathBuf;

pub fn hosts_text() -> String {
    let path = hosts_path();
    fs::read_to_string(path).unwrap_or_default()
}

fn hosts_path() -> PathBuf {
    #[cfg(windows)]
    {
        let root = std::env::var("SYSTEMROOT").unwrap_or_else(|_| r"C:\Windows".to_string());
        PathBuf::from(root)
            .join("System32")
            .join("drivers")
            .join("etc")
            .join("hosts")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("/etc/hosts")
    }
}

pub fn hosts_override(text: &str, host: &str) -> Option<String> {
    let wanted = host.to_ascii_lowercase().trim_end_matches('.').to_string();
    for raw_line in text.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(address) = parts.next() else {
            continue;
        };
        let names: Vec<_> = parts.collect();
        if names.is_empty() {
            continue;
        }
        if names
            .iter()
            .any(|name| name.to_ascii_lowercase().trim_end_matches('.') == wanted)
        {
            return Some(address.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_comments() {
        let text = "# harrix.dev\n127.0.0.1 example.com harrix.dev\n";
        assert_eq!(hosts_override(text, "harrix.dev").as_deref(), Some("127.0.0.1"));
        assert_eq!(hosts_override(text, "other.dev"), None);
    }
}
