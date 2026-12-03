//! URL / host parsing.

use crate::constants::{HTTP_PORT, HTTPS_PORT, MAX_HOST_LENGTH};
use crate::types::Target;

pub fn parse_target(raw: &str) -> Result<Target, String> {
    let text = raw.trim();
    if text.is_empty() || text.chars().any(|c| matches!(c, '\r' | '\n' | '\t' | ' ')) {
        return Err("Enter one site address, for example https://harrix.dev/".to_string());
    }
    let text = if text.contains("://") {
        text.to_string()
    } else {
        format!("https://{text}")
    };

    let (scheme_part, rest) = text
        .split_once("://")
        .ok_or_else(|| "Enter one site address, for example https://harrix.dev/".to_string())?;
    let scheme = scheme_part.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err("Only http and https addresses can be checked".to_string());
    }

    let (authority, path_query) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let path = path_query
        .split(['?', '#'])
        .next()
        .filter(|p| !p.is_empty())
        .unwrap_or("/");

    let host_port = authority
        .rsplit('@')
        .next()
        .unwrap_or(authority)
        .trim_matches(|c| c == '[' || c == ']');

    let (host_raw, port_opt) = if let Some((h, p)) = host_port.rsplit_once(':') {
        if h.contains(':') && !host_port.starts_with('[') {
            // Likely bare IPv6 without brackets and without port.
            (host_port, None)
        } else if let Ok(port) = p.parse::<u16>() {
            (h, Some(port))
        } else {
            (host_port, None)
        }
    } else {
        (host_port, None)
    };

    let host = idna::domain_to_ascii(host_raw.trim_end_matches('.'))
        .map_err(|_| "The site name is not a valid host".to_string())?
        .trim_end_matches('.')
        .to_string();

    if host.is_empty() || host.len() > MAX_HOST_LENGTH {
        return Err("Enter one site address, for example https://harrix.dev/".to_string());
    }

    let port = port_opt.unwrap_or(if scheme == "https" {
        HTTPS_PORT
    } else {
        HTTP_PORT
    });

    let default_port =
        (scheme == "https" && port == HTTPS_PORT) || (scheme == "http" && port == HTTP_PORT);
    let netloc = if default_port {
        host.clone()
    } else {
        format!("{host}:{port}")
    };
    let url = format!("{scheme}://{netloc}{path}");

    Ok(Target {
        url,
        host,
        port,
        scheme,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_https_and_default_port() {
        let target = parse_target("harrix.dev").unwrap();
        assert_eq!(target.host, "harrix.dev");
        assert_eq!(target.port, 443);
        assert_eq!(target.scheme, "https");
        assert_eq!(target.url, "https://harrix.dev/");
    }

    #[test]
    fn rejects_blank_and_non_http() {
        assert!(parse_target("   ").unwrap_err().contains("site address"));
        assert!(parse_target("ftp://harrix.dev/").unwrap_err().contains("http"));
    }
}
