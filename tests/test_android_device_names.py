"""Tests for Android device display-name resolution."""

from harrix_swiss_knife.actions.common.android_device_names import (
    format_adb_device_label,
    normalize_android_model_code,
    resolve_android_device_display_name,
)


def test_format_connected_label_includes_friendly_name() -> None:
    label = format_adb_device_label(
        serial="RFCX40KYYYT",
        status="connected",
        display_name="Samsung Galaxy S24 Ultra",
        model="SM-S928B",
    )
    assert label == "Samsung Galaxy S24 Ultra (SM-S928B · RFCX40KYYYT) — connected"


def test_normalize_adb_devices_l_underscore_model() -> None:
    assert normalize_android_model_code("SM_S928B") == "SM-S928B"


def test_resolve_config_override() -> None:
    name = resolve_android_device_display_name(
        model="SM-S928B",
        extra_model_names={"SM-S928B": "Samsung S24 Ultra"},
    )
    assert name == "Samsung S24 Ultra"


def test_resolve_prefers_market_name() -> None:
    name = resolve_android_device_display_name(
        model="SM-S928B",
        brand="samsung",
        market_name="Galaxy S24 Ultra",
    )
    assert name == "Samsung Galaxy S24 Ultra"


def test_resolve_s24_ultra_from_model_code() -> None:
    name = resolve_android_device_display_name(model="SM-S928B", brand="samsung")
    assert name == "Samsung Galaxy S24 Ultra"
