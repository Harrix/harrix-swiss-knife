"""Tests for AVIF to JPG/PNG conversion helpers and actions."""

from __future__ import annotations

from pathlib import Path

import pillow_avif  # noqa: F401
from PIL import Image

from harrix_swiss_knife.actions.common.avif_convert import convert_avif, default_output_path
from harrix_swiss_knife.actions.images.convert_avif import OnConvertAvifToJpg, OnConvertAvifToPng


def test_convert_avif_action_metadata() -> None:
    jpg = OnConvertAvifToJpg()
    assert jpg.title == "Convert AVIF to JPG…"
    assert jpg.icon == "🖼️"
    assert jpg.quick_launcher is False
    assert jpg.output_format == "jpeg"

    png = OnConvertAvifToPng()
    assert png.title == "Convert AVIF to PNG…"
    assert png.output_format == "png"


def test_convert_avif_to_jpg_and_png(tmp_path: Path) -> None:
    source = tmp_path / "sample.avif"
    Image.new("RGBA", (32, 24), (20, 40, 60, 200)).save(source, format="AVIF")

    jpg = convert_avif(source, output_format="jpeg")
    assert jpg.output == tmp_path / "sample.jpg"
    assert jpg.output.is_file()
    with Image.open(jpg.output) as image:
        assert image.format == "JPEG"
        assert image.mode == "RGB"
        assert image.size == (32, 24)

    png = convert_avif(source, output_format="png")
    assert png.output == tmp_path / "sample.png"
    assert png.output.is_file()
    with Image.open(png.output) as image:
        assert image.format == "PNG"
        assert image.mode == "RGBA"
        assert image.size == (32, 24)


def test_default_output_path_avoids_existing(tmp_path: Path) -> None:
    source = tmp_path / "photo.avif"
    assert default_output_path(source, ".jpg").name == "photo.jpg"
    (tmp_path / "photo.jpg").write_bytes(b"x")
    assert default_output_path(source, ".jpg").name == "photo_1.jpg"
