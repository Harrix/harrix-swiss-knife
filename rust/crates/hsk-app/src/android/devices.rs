//! Short display names for Android devices.

use std::collections::HashMap;
use std::path::Path;

use super::adb::adb_shell_getprop;

const MARKETNAME_PROPS: &[&str] = &[
    "ro.product.marketname",
    "ro.product.odm.marketname",
    "ro.vendor.product.marketname",
    "ro.product.system.marketname",
    "ro.config.marketing_name",
    "ro.oppo.market.name",
    "ro.vendor.oplus.market.name",
];

const KNOWN: &[(&str, &str)] = &[
    ("SM-S921B", "Samsung Galaxy S24"),
    ("SM-S921U", "Samsung Galaxy S24"),
    ("SM-S921U1", "Samsung Galaxy S24"),
    ("SM-S9210", "Samsung Galaxy S24"),
    ("SM-S921N", "Samsung Galaxy S24"),
    ("SM-S926B", "Samsung Galaxy S24+"),
    ("SM-S926U", "Samsung Galaxy S24+"),
    ("SM-S926U1", "Samsung Galaxy S24+"),
    ("SM-S9260", "Samsung Galaxy S24+"),
    ("SM-S926N", "Samsung Galaxy S24+"),
    ("SM-S928B", "Samsung Galaxy S24 Ultra"),
    ("SM-S928U", "Samsung Galaxy S24 Ultra"),
    ("SM-S928U1", "Samsung Galaxy S24 Ultra"),
    ("SM-S9280", "Samsung Galaxy S24 Ultra"),
    ("SM-S928N", "Samsung Galaxy S24 Ultra"),
    ("SM-S928W", "Samsung Galaxy S24 Ultra"),
    ("SM-S931B", "Samsung Galaxy S25"),
    ("SM-S936B", "Samsung Galaxy S25+"),
    ("SM-S938B", "Samsung Galaxy S25 Ultra"),
    ("SM-S938U", "Samsung Galaxy S25 Ultra"),
    ("SM-S9380", "Samsung Galaxy S25 Ultra"),
    ("PIXEL 8", "Google Pixel 8"),
    ("PIXEL 8 PRO", "Google Pixel 8 Pro"),
    ("PIXEL 8A", "Google Pixel 8a"),
    ("PIXEL 9", "Google Pixel 9"),
    ("PIXEL 9 PRO", "Google Pixel 9 Pro"),
    ("PIXEL 9 PRO XL", "Google Pixel 9 Pro XL"),
    ("PIXEL 9A", "Google Pixel 9a"),
];

pub fn format_adb_device_label(
    serial: &str,
    status: &str,
    display_name: Option<&str>,
    model: Option<&str>,
    avd_name: Option<&str>,
) -> String {
    if let Some(avd) = avd_name {
        if let (Some(display), Some(model)) = (display_name, model) {
            if display != model {
                return format!("{avd} / {display} ({model} · {serial}) — {status}");
            }
        }
        if let Some(model) = model {
            return format!("{avd} / {model} ({serial}) — {status}");
        }
        return format!("{avd} ({serial}) — {status}");
    }
    if let (Some(display), Some(model)) = (display_name, model) {
        if display != model {
            return format!("{display} ({model} · {serial}) — {status}");
        }
    }
    if let Some(display) = display_name {
        return format!("{display} ({serial}) — {status}");
    }
    if let Some(model) = model {
        return format!("{model} ({serial}) — {status}");
    }
    format!("{serial} — {status}")
}

pub fn read_adb_device_display_name(
    adb: &Path,
    serial: &str,
    extra: Option<&HashMap<String, String>>,
) -> (Option<String>, Option<String>) {
    let brand = adb_shell_getprop(adb, serial, "ro.product.brand");
    let model = adb_shell_getprop(adb, serial, "ro.product.model");
    let mut market = None;
    for prop in MARKETNAME_PROPS {
        market = adb_shell_getprop(adb, serial, prop);
        if market.is_some() {
            break;
        }
    }
    let display =
        resolve_display_name(model.as_deref(), brand.as_deref(), market.as_deref(), extra);
    (display, model)
}

fn resolve_display_name(
    model: Option<&str>,
    brand: Option<&str>,
    market_name: Option<&str>,
    extra: Option<&HashMap<String, String>>,
) -> Option<String> {
    if let Some(market) = market_name.map(str::trim).filter(|text| !text.is_empty()) {
        return Some(prefix_brand(market, brand));
    }
    let code = normalize_model(model.unwrap_or(""));
    if code.is_empty() {
        return None;
    }
    let mut merged: HashMap<String, String> = KNOWN
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect();
    if let Some(extra) = extra {
        for (raw_key, raw_value) in extra {
            let key = normalize_model(raw_key);
            let value = raw_value.trim();
            if !key.is_empty() && !value.is_empty() {
                merged.insert(key.to_uppercase(), value.to_string());
                merged.insert(key, value.to_string());
            }
        }
    }
    merged
        .get(&code)
        .cloned()
        .or_else(|| merged.get(&code.to_uppercase()).cloned())
}

fn normalize_model(model: &str) -> String {
    let mut text = model.trim().to_string();
    if text.to_uppercase().starts_with("SM") {
        text = text.replace('_', "-");
    }
    text
}

fn prefix_brand(market_name: &str, brand: Option<&str>) -> String {
    let brand_text = brand.unwrap_or("").trim();
    if brand_text.is_empty() {
        return market_name.to_string();
    }
    let lower_market = market_name.to_lowercase();
    let lower_brand = brand_text.to_lowercase();
    if lower_market.contains(&lower_brand) {
        return market_name.to_string();
    }
    if lower_brand == "samsung" && lower_market.starts_with("galaxy") {
        return format!("Samsung {market_name}");
    }
    if lower_brand == "google" && lower_market.starts_with("pixel") {
        return format!("Google {market_name}");
    }
    let mut chars = brand_text.chars();
    let pretty = match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => brand_text.to_string(),
    };
    format!("{pretty} {market_name}")
}
