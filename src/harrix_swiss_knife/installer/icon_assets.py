"""Load the app icon at full resolution and write a padded multi-size ICO."""

from __future__ import annotations

import os
import struct
import sys
import tempfile
from io import BytesIO
from pathlib import Path
from typing import Any

from PySide6.QtCore import QSize, Qt
from PySide6.QtGui import QColor, QIcon, QImage, QPainter, QPainterPath, QPixmap

_PNG_MAGIC = b"\x89PNG\r\n\x1a\n"
_PAD_RATIO = 0.14
_ICON_SIZES = (16, 24, 32, 48, 64, 128, 256)
_WINDOW_ICON_LOGICAL_SIZES = (16, 20, 24, 32, 40, 48, 64, 256)
_WINDOW_ICON_DPRS = (1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0)
_ICO_256 = 256
_ICO_HEADER_SIZE = 6
_ICO_ENTRY_SIZE = 16
_WELCOME_LOGO_PX = 96
_HEADER_LOGO_PX = 48
_PNG_FORMAT = b"PNG"
_cached_window_icon: QIcon | None = None
_cached_tray_icon: QIcon | None = None
_TRAY_BADGE_FILL = QColor("#3a78bc")
_TRAY_BADGE_RING = QColor("#ffffff")
_TRAY_LOGO_SCALE = 0.84
_TRAY_SMALL_LOGO_SCALE = 0.78
_TRAY_SMALL_PX = 20
_TRAY_LETTER_AA_PX = 24


def apply_window_icon(target: Any) -> None:
    """Set the raster app icon on a `QApplication` or top-level window.

    An SVG `QIcon` often has no pixmap for the size the Windows taskbar asks for.
    Qt then sends `WM_SETICON` with a null icon and the taskbar button goes blank
    until a later refresh succeeds.

    Args:

    - `target` (`Any`): Object with `setWindowIcon`, typically `QApplication` or `QWidget`.

    """
    icon = make_window_icon()
    if icon.isNull():
        return
    target.setWindowIcon(icon)


def asset_candidates(*relative: str) -> list[Path]:
    """Return search paths for a file under `harrix_swiss_knife/assets/`."""
    name = Path(*relative)
    roots = [Path(__file__).resolve().parents[1] / "assets"]
    meipass = getattr(sys, "_MEIPASS", None)
    if isinstance(meipass, str):
        roots.append(Path(meipass) / "harrix_swiss_knife" / "assets")
    return [root / name for root in roots]


def find_app_ico() -> Path | None:
    """Return `app.ico` if it exists."""
    for path in asset_candidates("app.ico"):
        if path.is_file():
            return path
    return None


def find_logo_svg() -> Path | None:
    """Return `logo.svg` if it exists."""
    for path in asset_candidates("logo.svg"):
        if path.is_file():
            return path
    return None


def header_logo_pixmap(size: int = _HEADER_LOGO_PX) -> QPixmap:
    """Return a padded logo pixmap for the wizard header."""
    return welcome_logo_pixmap(size)


def largest_image_from_ico(ico_path: Path) -> QImage:
    """Decode the largest PNG (or any) frame from a multi-size ICO."""
    data = ico_path.read_bytes()
    png = _largest_png_frame(data)
    if png:
        image = QImage.fromData(png, _PNG_FORMAT)
        if not image.isNull():
            return image
    icon = QIcon(str(ico_path))
    sizes = icon.availableSizes()
    if sizes:
        best = max(sizes, key=lambda s: s.width() * s.height())
        pixmap = icon.pixmap(best)
        if not pixmap.isNull():
            return pixmap.toImage()
    image = QImage(str(ico_path))
    if image.isNull():
        msg = f"Could not decode icon: {ico_path}"
        raise RuntimeError(msg)
    return image


def make_tray_icon() -> QIcon:
    """Return the Python tray icon with a blue `P` badge.

    The window and taskbar icon stays the plain logo. The badge is drawn on every
    tray size, including the 16 px slot.

    Returns:

    - `QIcon`: Cached tray icon, or the plain window icon when no logo is available.

    """
    global _cached_tray_icon  # noqa: PLW0603
    if _cached_tray_icon is not None:
        return _cached_tray_icon
    source = source_logo_image()
    if source.isNull():
        return make_window_icon()
    icon = QIcon()
    for logical in _WINDOW_ICON_LOGICAL_SIZES:
        for dpr in _WINDOW_ICON_DPRS:
            icon.addPixmap(_scaled_tray_pixmap(source, logical, dpr))
    _cached_tray_icon = icon
    return icon


def make_window_icon() -> QIcon:
    """Return a raster app icon that fills the window and taskbar slot.

    The mark is drawn edge to edge. Each pixmap carries a screen scale so Windows
    does not place a smaller bitmap in the corner of the icon.

    Returns:

    - `QIcon`: Cached icon, or a null icon when no logo is available.

    """
    global _cached_window_icon  # noqa: PLW0603
    if _cached_window_icon is not None:
        return _cached_window_icon
    source = source_logo_image()
    if source.isNull():
        ico = find_app_ico()
        icon = QIcon(str(ico)) if ico is not None else QIcon()
    else:
        icon = QIcon()
        for logical in _WINDOW_ICON_LOGICAL_SIZES:
            for dpr in _WINDOW_ICON_DPRS:
                icon.addPixmap(_scaled_icon_pixmap(source, logical, dpr))
    if not icon.isNull():
        _cached_window_icon = icon
    return icon


def padded_image(source: QImage, size: int, *, pad_ratio: float = _PAD_RATIO) -> QImage:
    """Scale `source` into a square canvas with transparent margins."""
    out = QImage(size, size, QImage.Format.Format_ARGB32)
    out.fill(Qt.GlobalColor.transparent)
    inner = max(1, int(size * (1 - 2 * pad_ratio)))
    scaled = source.scaled(
        inner,
        inner,
        Qt.AspectRatioMode.KeepAspectRatio,
        Qt.TransformationMode.SmoothTransformation,
    )
    x = (size - scaled.width()) // 2
    y = (size - scaled.height()) // 2
    painter = QPainter(out)
    painter.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)
    painter.drawImage(x, y, scaled)
    painter.end()
    return out


def source_logo_image() -> QImage:
    """Best available logo: SVG if present, else the largest ICO frame."""
    svg = find_logo_svg()
    if svg is not None:
        image = _render_svg(svg, _ICO_256)
        if image is not None and not image.isNull():
            return image
    ico = find_app_ico()
    if ico is None:
        return QImage()
    return largest_image_from_ico(ico)


def welcome_logo_pixmap(size: int = _WELCOME_LOGO_PX) -> QPixmap:
    """Return a padded logo pixmap for the welcome page."""
    source = source_logo_image()
    if source.isNull():
        return QPixmap()
    return QPixmap.fromImage(padded_image(source, size))


def write_padded_ico(dest: Path) -> Path:
    """Write a multi-size ICO with padding, generated from the largest source frame."""
    source = source_logo_image()
    if source.isNull():
        ico = find_app_ico()
        if ico is None:
            msg = "No app.ico or logo.svg to build installer icon"
            raise FileNotFoundError(msg)
        dest.write_bytes(ico.read_bytes())
        return dest
    images = [padded_image(source, size) for size in _ICON_SIZES]
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_bytes(_ico_from_png_images(images))
    return dest


def _ico_from_png_images(images: list[QImage]) -> bytes:
    entries: list[tuple[int, int, bytes]] = []
    for image in images:
        png = _qimage_png_bytes(image)
        entries.append((image.width(), image.height(), png))
    count = len(entries)
    offset = _ICO_HEADER_SIZE + _ICO_ENTRY_SIZE * count
    out = BytesIO()
    out.write(struct.pack("<HHH", 0, 1, count))
    data_blobs = []
    for width, height, png in entries:
        w = 0 if width >= _ICO_256 else width
        h = 0 if height >= _ICO_256 else height
        out.write(struct.pack("<BBBBHHII", w, h, 0, 0, 1, 32, len(png), offset))
        data_blobs.append(png)
        offset += len(png)
    for blob in data_blobs:
        out.write(blob)
    return out.getvalue()


def _largest_png_frame(data: bytes) -> bytes | None:
    if len(data) < _ICO_HEADER_SIZE:
        return None
    _reserved, itype, count = struct.unpack_from("<HHH", data, 0)
    if itype != 1 or count <= 0:
        return None
    best: bytes | None = None
    best_area = -1
    pos = _ICO_HEADER_SIZE
    for _ in range(count):
        if pos + _ICO_ENTRY_SIZE > len(data):
            break
        width, height, _colors, _res, _planes, _bpp, size, offset = struct.unpack_from("<BBBBHHII", data, pos)
        pos += _ICO_ENTRY_SIZE
        if offset < 0 or size <= 0 or offset + size > len(data):
            continue
        chunk = data[offset : offset + size]
        if not chunk.startswith(_PNG_MAGIC):
            continue
        area = (_ICO_256 if width == 0 else width) * (_ICO_256 if height == 0 else height)
        if area > best_area:
            best_area = area
            best = chunk
    return best


def _paint_python_badge(painter: QPainter, pixels: int) -> None:
    small = pixels <= _TRAY_SMALL_PX
    diameter = max(8, round(pixels * (0.62 if small else 0.54)))
    x = pixels - diameter
    y = pixels - diameter
    painter.setPen(Qt.PenStyle.NoPen)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing)
    painter.setBrush(_TRAY_BADGE_RING)
    painter.drawEllipse(x, y, diameter, diameter)
    inset = 1 if pixels <= _TRAY_LETTER_AA_PX else max(1, round(pixels * 0.03))
    painter.setBrush(_TRAY_BADGE_FILL)
    painter.drawEllipse(x + inset, y + inset, diameter - 2 * inset, diameter - 2 * inset)
    letter_w = diameter * 0.42
    letter_h = diameter * 0.52
    letter_x = x + (diameter - letter_w) * 0.48
    letter_y = y + (diameter - letter_h) * 0.50
    painter.setBrush(_TRAY_BADGE_RING)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing, pixels >= _TRAY_LETTER_AA_PX)
    painter.drawPath(_python_letter_path(letter_x, letter_y, letter_w, letter_h))


def _python_letter_path(x: float, y: float, width: float, height: float) -> QPainterPath:
    stem_w = max(1.0, width * 0.22)
    path = QPainterPath()
    path.addRect(x, y, stem_w, height)
    bowl_h = height * 0.58
    path.addRoundedRect(x, y, width, bowl_h, width * 0.28, bowl_h * 0.45)
    hole = QPainterPath()
    inset_x = stem_w * 0.85
    inset_y = max(1.0, bowl_h * 0.22)
    hole.addRoundedRect(
        x + inset_x,
        y + inset_y,
        max(1.0, width - inset_x - max(1.0, width * 0.16)),
        max(1.0, bowl_h - 2 * inset_y),
        1.2,
        1.2,
    )
    return path.subtracted(hole)


def _qimage_png_bytes(image: QImage) -> bytes:
    handle, raw_path = tempfile.mkstemp(suffix=".png")
    os.close(handle)
    path = Path(raw_path)
    try:
        if not image.save(str(path)):
            msg = "Could not encode PNG icon frame"
            raise RuntimeError(msg)
        return path.read_bytes()
    finally:
        path.unlink(missing_ok=True)


def _render_svg(path: Path, size: int) -> QImage | None:
    try:
        from PySide6.QtSvg import QSvgRenderer  # noqa: PLC0415
    except ImportError:
        return None
    renderer = QSvgRenderer(str(path))
    if not renderer.isValid():
        return None
    image = QImage(QSize(size, size), QImage.Format.Format_ARGB32)
    image.fill(Qt.GlobalColor.transparent)
    painter = QPainter(image)
    renderer.render(painter)
    painter.end()
    return image


def _scaled_icon_pixmap(source: QImage, logical: int, dpr: float) -> QPixmap:
    pixels = max(1, round(logical * dpr))
    scaled = source.scaled(
        pixels,
        pixels,
        Qt.AspectRatioMode.IgnoreAspectRatio,
        Qt.TransformationMode.SmoothTransformation,
    )
    pixmap = QPixmap.fromImage(scaled)
    pixmap.setDevicePixelRatio(dpr)
    return pixmap


def _scaled_tray_pixmap(source: QImage, logical: int, dpr: float) -> QPixmap:
    pixels = max(1, round(logical * dpr))
    image = QImage(pixels, pixels, QImage.Format.Format_ARGB32)
    image.fill(Qt.GlobalColor.transparent)
    logo_scale = _TRAY_SMALL_LOGO_SCALE if pixels <= _TRAY_SMALL_PX else _TRAY_LOGO_SCALE
    logo_side = max(1, round(pixels * logo_scale))
    scaled = source.scaled(
        logo_side,
        logo_side,
        Qt.AspectRatioMode.KeepAspectRatio,
        Qt.TransformationMode.SmoothTransformation,
    )
    painter = QPainter(image)
    painter.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)
    painter.drawImage(0, 0, scaled)
    _paint_python_badge(painter, pixels)
    painter.end()
    pixmap = QPixmap.fromImage(image)
    pixmap.setDevicePixelRatio(dpr)
    return pixmap
