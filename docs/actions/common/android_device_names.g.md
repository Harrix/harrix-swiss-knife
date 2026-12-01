---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `android_device_names.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `format_adb_device_label`](#-function-format_adb_device_label)
- [🔧 Function `normalize_android_model_code`](#-function-normalize_android_model_code)
- [🔧 Function `read_adb_device_display_name`](#-function-read_adb_device_display_name)
- [🔧 Function `resolve_android_device_display_name`](#-function-resolve_android_device_display_name)

</details>

## 🔧 Function `format_adb_device_label`

```python
def format_adb_device_label(*, serial: str, status: str, display_name: str | None, model: str | None, avd_name: str | None = None) -> str
```

Build the Install-device list label for an adb target.

<details>
<summary>Code:</summary>

```python
def format_adb_device_label(
    *,
    serial: str,
    status: str,
    display_name: str | None,
    model: str | None,
    avd_name: str | None = None,
) -> str:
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
```

</details>

## 🔧 Function `normalize_android_model_code`

```python
def normalize_android_model_code(model: str) -> str
```

Normalize `adb` / getprop model strings for lookup (`SM_S928B` → `SM-S928B`).

<details>
<summary>Code:</summary>

```python
def normalize_android_model_code(model: str) -> str:
    text = model.strip()
    if not text:
        return ""
    # `adb devices -l` uses underscores in the model= field.
    if text.upper().startswith("SM"):
        text = text.replace("_", "-")
    return text
```

</details>

## 🔧 Function `read_adb_device_display_name`

```python
def read_adb_device_display_name(adb: Path, serial: str, *, extra_model_names: dict[str, str] | None = None) -> tuple[str | None, str | None]
```

Return `(display_name, model_code)` for a connected device.

`display_name` may be `None` when only the raw model is known.
`model_code` is the `ro.product.model` value when readable.

<details>
<summary>Code:</summary>

```python
def read_adb_device_display_name(
    adb: Path,
    serial: str,
    *,
    extra_model_names: dict[str, str] | None = None,
) -> tuple[str | None, str | None]:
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
```

</details>

## 🔧 Function `resolve_android_device_display_name`

```python
def resolve_android_device_display_name(*, model: str | None = None, brand: str | None = None, market_name: str | None = None, extra_model_names: dict[str, str] | None = None) -> str | None
```

Return a human-readable device name when one can be derived.

Preference: OEM marketing name from getprop, then known model-code map
(plus optional `extra_model_names` from config), else `None`.

<details>
<summary>Code:</summary>

```python
def resolve_android_device_display_name(
    *,
    model: str | None = None,
    brand: str | None = None,
    market_name: str | None = None,
    extra_model_names: dict[str, str] | None = None,
) -> str | None:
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
```

</details>
