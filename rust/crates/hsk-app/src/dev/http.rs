//! HTTPS downloads and GitHub API helpers for Dev tray actions.

use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

const UA: &str = "Harrix-Swiss-Knife/1.0 (Python; urllib)";

pub fn github_token(root: &Path, config: &Value) -> Option<String> {
    if let Ok(token) = std::env::var("GITHUB_TOKEN") {
        if let Some(normalized) = normalize_token(&token) {
            return Some(normalized);
        }
    }
    if let Some(token) = config
        .get("github_token")
        .and_then(Value::as_str)
        .and_then(normalize_token)
    {
        return Some(token);
    }
    let path = root.join("api-keys").join("github-token.txt");
    let text = std::fs::read_to_string(path).ok()?;
    text.lines().next().and_then(normalize_token)
}

fn normalize_token(raw: &str) -> Option<String> {
    let token = raw.trim();
    if token.is_empty() || token.starts_with("paste-your-") {
        None
    } else {
        Some(token.to_string())
    }
}

fn is_github_hosted(url: &str) -> bool {
    url.contains("github.com") || url.contains("githubusercontent.com")
}

pub fn fetch_json(url: &str, root: &Path, config: &Value) -> Result<Value, String> {
    if !url.starts_with("https://") {
        return Err(format!("Invalid HTTPS URL: {url}"));
    }
    let mut request = ureq::get(url)
        .header("User-Agent", UA)
        .header("Accept", "application/vnd.github+json");
    if is_github_hosted(url) {
        if let Some(token) = github_token(root, config) {
            request = request.header("Authorization", &format!("Bearer {token}"));
        }
    }
    let mut response = request
        .config()
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .call()
        .map_err(|err| err.to_string())?;
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|err| err.to_string())?;
    serde_json::from_str(&text).map_err(|err| err.to_string())
}

pub fn download_to_path(url: &str, dest: &Path, root: &Path, config: &Value) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err(format!("Invalid HTTPS URL: {url}"));
    }
    let mut request = ureq::get(url).header("User-Agent", UA);
    if is_github_hosted(url) {
        if let Some(token) = github_token(root, config) {
            request = request.header("Authorization", &format!("Bearer {token}"));
        }
    }
    let mut response = request
        .config()
        .timeout_global(Some(Duration::from_secs(300)))
        .build()
        .call()
        .map_err(|err| err.to_string())?;
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = dest.with_extension(format!(
        "{}.tmp",
        dest.extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("bin")
    ));
    let mut file = std::fs::File::create(&tmp).map_err(|err| err.to_string())?;
    let mut reader = response.body_mut().as_reader();
    let mut buf = [0u8; 256 * 1024];
    loop {
        let n = reader.read(&mut buf).map_err(|err| err.to_string())?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|err| err.to_string())?;
    }
    drop(file);
    std::fs::rename(&tmp, dest).map_err(|err| {
        let _ = std::fs::remove_file(&tmp);
        err.to_string()
    })
}

pub fn fetch_release_latest(
    owner: &str,
    repo: &str,
    root: &Path,
    config: &Value,
) -> Result<Value, String> {
    let url = format!("https://api.github.com/repos/{owner}/{repo}/releases/latest");
    fetch_json(&url, root, config)
}

pub fn asset_url(
    release: &Value,
    asset_name: Option<&str>,
    contains: &[&str],
) -> Result<String, String> {
    let assets = release
        .get("assets")
        .and_then(Value::as_array)
        .ok_or_else(|| "GitHub release has no assets".to_string())?;
    if let Some(name) = asset_name {
        for asset in assets {
            if asset.get("name").and_then(Value::as_str) == Some(name) {
                return asset
                    .get("browser_download_url")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .ok_or_else(|| format!("Asset '{name}' has no download URL"));
            }
        }
        return Err(format!("Asset '{name}' not found in release"));
    }
    for asset in assets {
        let name = asset.get("name").and_then(Value::as_str).unwrap_or("");
        if contains.iter().all(|part| name.contains(part))
            && !name.to_ascii_lowercase().contains("shared")
            && (contains
                .iter()
                .any(|part| part.ends_with(".zip") || *part == ".zip")
                || name.ends_with(".zip")
                || name.ends_with(".exe"))
        {
            if let Some(url) = asset.get("browser_download_url").and_then(Value::as_str) {
                return Ok(url.to_string());
            }
        }
    }
    Err(format!("No asset matching {contains:?} found in release"))
}

pub fn download_if_needed(
    url: &str,
    dest: &Path,
    root: &Path,
    config: &Value,
    force: bool,
) -> Result<bool, String> {
    if dest.is_file() && dest.metadata().map(|m| m.len()).unwrap_or(0) > 0 && !force {
        return Ok(false);
    }
    download_to_path(url, dest, root, config)?;
    Ok(true)
}

pub fn unwrap_gzip_if_needed(path: &Path) -> Result<(), String> {
    let data = std::fs::read(path).map_err(|err| err.to_string())?;
    if data.len() < 2 || data[0] != 0x1f || data[1] != 0x8b {
        return Ok(());
    }
    let mut decoder = flate2::read::GzDecoder::new(&data[..]);
    let mut out = Vec::new();
    decoder
        .read_to_end(&mut out)
        .map_err(|err| err.to_string())?;
    std::fs::write(path, out).map_err(|err| err.to_string())
}
