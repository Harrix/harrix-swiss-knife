"""Convert AVIF images to JPEG or PNG next to the source file."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path  # noqa: TC003
from typing import Literal

import pillow_avif  # noqa: F401
from PIL import Image

AvifConvertFormat = Literal["jpeg", "png"]

_JPEG_QUALITY = 95
_SUFFIX_BY_FORMAT: dict[AvifConvertFormat, str] = {
    "jpeg": ".jpg",
    "png": ".png",
}


@dataclass(frozen=True, slots=True)
class AvifConvertResult:
    """Outcome of writing a converted image next to the AVIF source."""

    source: Path
    output: Path
    output_format: AvifConvertFormat


def convert_avif(source: Path, *, output_format: AvifConvertFormat) -> AvifConvertResult:
    """Decode `source` AVIF and write JPEG or PNG beside it.

    Animated AVIF uses the first frame. JPEG flattens transparency onto white.
    Existing outputs are not overwritten; a numeric suffix is added instead.

    Raises:

    - `ValueError`: When `source` is not an `.avif` file.
    - `OSError`: When the image cannot be read or written.

    """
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


def default_output_path(source: Path, suffix: str) -> Path:
    """Return a free path next to `source` with `suffix` (`.jpg` / `.png`)."""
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


def _prepare_image(image: Image.Image, *, output_format: AvifConvertFormat) -> Image.Image:
    if output_format == "jpeg":
        if image.mode in {"RGBA", "LA"} or (image.mode == "P" and "transparency" in image.info):
            rgba = image.convert("RGBA")
            background = Image.new("RGB", rgba.size, (255, 255, 255))
            background.paste(rgba, mask=rgba.split()[-1])
            return background
        return image.convert("RGB")
    if image.mode in {"RGBA", "LA"} or (image.mode == "P" and "transparency" in image.info):
        return image.convert("RGBA")
    return image.convert("RGB")
