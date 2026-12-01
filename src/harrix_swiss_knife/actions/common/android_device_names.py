"""Resolve short display names for Android devices (model code → marketing name)."""

from __future__ import annotations

from typing import TYPE_CHECKING

from harrix_swiss_knife.actions.common.adb import adb_shell_getprop

if TYPE_CHECKING:
    from pathlib import Path

# Tried in order; many OEMs expose at least one of these.
_MARKETNAME_PROPS: tuple[str, ...] = (
    "ro.product.marketname",
    "ro.product.odm.marketname",
    "ro.vendor.product.marketname",
    "ro.product.system.marketname",
    "ro.config.marketing_name",
    "ro.oppo.market.name",
    "ro.vendor.oplus.market.name",
)

# Fallback when getprop has no marketing name (common on Samsung One UI).
# Keys are normalized model codes (`SM-S928B`, not `SM_S928B`).
KNOWN_ANDROID_MODEL_NAMES: dict[str, str] = {
    # Samsung Galaxy S24 / S24+ / S24 Ultra
    "SM-S921B": "Samsung Galaxy S24",
    "SM-S921U": "Samsung Galaxy S24",
    "SM-S921U1": "Samsung Galaxy S24",
    "SM-S9210": "Samsung Galaxy S24",
    "SM-S921N": "Samsung Galaxy S24",
    "SM-S926B": "Samsung Galaxy S24+",
    "SM-S926U": "Samsung Galaxy S24+",
    "SM-S926U1": "Samsung Galaxy S24+",
    "SM-S9260": "Samsung Galaxy S24+",
    "SM-S926N": "Samsung Galaxy S24+",
    "SM-S928B": "Samsung Galaxy S24 Ultra",
    "SM-S928U": "Samsung Galaxy S24 Ultra",
    "SM-S928U1": "Samsung Galaxy S24 Ultra",
    "SM-S9280": "Samsung Galaxy S24 Ultra",
    "SM-S928N": "Samsung Galaxy S24 Ultra",
    "SM-S928W": "Samsung Galaxy S24 Ultra",
    # Samsung Galaxy S25 / S25+ / S25 Ultra (common SKUs)
    "SM-S931B": "Samsung Galaxy S25",
    "SM-S936B": "Samsung Galaxy S25+",
    "SM-S938B": "Samsung Galaxy S25 Ultra",
    "SM-S938U": "Samsung Galaxy S25 Ultra",
    "SM-S9380": "Samsung Galaxy S25 Ultra",
    # Google Pixel
    "PIXEL 8": "Google Pixel 8",
    "PIXEL 8 PRO": "Google Pixel 8 Pro",
    "PIXEL 8A": "Google Pixel 8a",
    "PIXEL 9": "Google Pixel 9",
    "PIXEL 9 PRO": "Google Pixel 9 Pro",
    "PIXEL 9 PRO XL": "Google Pixel 9 Pro XL",
    "PIXEL 9A": "Google Pixel 9a",
}


def format_adb_device_label(
    *,
    serial: str,
    status: str,
    display_name: str | None,
    model: str | None,
    avd_name: str | None = None,
) -> str:
    """Build the Install-device list label for an adb target."""
    if avd_name:
        if display_name and model and display_name != model:
            return f"{avd_name} / {display_name} ({model} · {serial}) — {status}"
        if model:
            return f"{avd_name} / {model} ({serial}) — {status}"
        return f"{avd_name} ({serial}) — {status}"

    if display_name and model and display_name != model:
        return f"{display_name} ({model} · {serial}) — {status}"
    if display_name:
        return f"{display_name} ({serial}) — {status}"
    if model:
        return f"{model} ({serial}) — {status}"
    return f"{serial} — {status}"


def normalize_android_model_code(model: str) -> str:
    """Normalize `adb` / getprop model strings for lookup (`SM_S928B` → `SM-S928B`)."""
    text = model.strip()
    if not text:
        return ""
    # `adb devices -l` uses underscores in the model= field.
    if text.upper().startswith("SM"):
        text = text.replace("_", "-")
    return text


def read_adb_device_display_name(
    adb: Path,
    serial: str,
    *,
    extra_model_names: dict[str, str] | None = None,
) -> tuple[str | None, str | None]:
    """Return `(display_name, model_code)` for a connected device.

    `display_name` may be `None` when only the raw model is known.
    `model_code` is the `ro.product.model` value when readable.

    """
    brand = adb_shell_getprop(adb, serial, "ro.product.brand")
    model = adb_shell_getprop(adb, serial, "ro.product.model")
    market_name: str | None = None
    for prop in _MARKETNAME_PROPS:
        market_name = adb_shell_getprop(adb, serial, prop)
        if market_name:
            break
    display = resolve_android_device_display_name(
        model=model,
        brand=brand,
        market_name=market_name,
        extra_model_names=extra_model_names,
    )
    return display, model


def resolve_android_device_display_name(
    *,
    model: str | None = None,
    brand: str | None = None,
    market_name: str | None = None,
    extra_model_names: dict[str, str] | None = None,
) -> str | None:
    """Return a human-readable device name when one can be derived.

    Preference: OEM marketing name from getprop, then known model-code map
    (plus optional `extra_model_names` from config), else `None`.

    """
    market = (market_name or "").strip()
    if market:
        return _prefix_brand_if_needed(market, brand)

    code = normalize_android_model_code(model or "")
    if not code:
        return None

    merged = dict(KNOWN_ANDROID_MODEL_NAMES)
    if extra_model_names:
        for raw_key, raw_value in extra_model_names.items():
            key = normalize_android_model_code(str(raw_key))
            value = str(raw_value).strip()
            if key and value:
                merged[key] = value
                merged[key.upper()] = value

    # Exact, then case-folded for Pixel-style names.
    if code in merged:
        return merged[code]
    upper = code.upper()
    if upper in merged:
        return merged[upper]
    return None


def _prefix_brand_if_needed(market_name: str, brand: str | None) -> str:
    """Attach OEM brand when the marketing string is only the product line."""
    brand_text = (brand or "").strip()
    if not brand_text:
        return market_name
    lower_market = market_name.lower()
    lower_brand = brand_text.lower()
    if lower_brand in lower_market:
        return market_name
    # "Galaxy S24 Ultra" + samsung → "Samsung Galaxy S24 Ultra"
    if lower_brand == "samsung" and lower_market.startswith("galaxy"):
        return f"Samsung {market_name}"
    if lower_brand == "google" and lower_market.startswith("pixel"):
        return f"Google {market_name}"
    return f"{brand_text.capitalize()} {market_name}"
