---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `avif_convert.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `AvifConvertResult`](#%EF%B8%8F-class-avifconvertresult)
- [🔧 Function `convert_avif`](#-function-convert_avif)
- [🔧 Function `default_output_path`](#-function-default_output_path)

</details>

## 🏛️ Class `AvifConvertResult`

```python
class AvifConvertResult
```

Outcome of writing a converted image next to the AVIF source.

<details>
<summary>Code:</summary>

```python
class AvifConvertResult:

    source: Path
    output: Path
    output_format: AvifConvertFormat
```

</details>

## 🔧 Function `convert_avif`

```python
def convert_avif(source: Path, *, output_format: AvifConvertFormat) -> AvifConvertResult
```

Decode `source` AVIF and write JPEG or PNG beside it.

Animated AVIF uses the first frame. JPEG flattens transparency onto white.
Existing outputs are not overwritten; a numeric suffix is added instead.

Raises:

- `ValueError`: When `source` is not an `.avif` file.
- `OSError`: When the image cannot be read or written.

<details>
<summary>Code:</summary>

```python
def convert_avif(source: Path, *, output_format: AvifConvertFormat) -> AvifConvertResult:
    if source.suffix.casefold() != ".avif":
        msg = f"Expected an AVIF file, got {source.name}"
        raise ValueError(msg)

    suffix = _SUFFIX_BY_FORMAT[output_format]
    output = default_output_path(source, suffix)
    with Image.open(source) as opened:
        if getattr(opened, "is_animated", False):
            opened.seek(0)
        image = _prepare_image(opened, output_format=output_format)
        if output_format == "jpeg":
            image.save(output, format="JPEG", quality=_JPEG_QUALITY, optimize=True)
        else:
            image.save(output, format="PNG", optimize=True)
    return AvifConvertResult(source=source, output=output, output_format=output_format)
```

</details>

## 🔧 Function `default_output_path`

```python
def default_output_path(source: Path, suffix: str) -> Path
```

Return a free path next to `source` with `suffix` (`.jpg` / `.png`).

<details>
<summary>Code:</summary>

```python
def default_output_path(source: Path, suffix: str) -> Path:
    folder = source.parent
    base_name = source.stem
    path = folder / f"{base_name}{suffix}"
    if not path.exists():
        return path
    index = 1
    while True:
        path = folder / f"{base_name}_{index}{suffix}"
        if not path.exists():
            return path
        index += 1
```

</details>
