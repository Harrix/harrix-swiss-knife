---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `cover_pixmaps.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `cover_icon_with_badge_slot`](#-function-cover_icon_with_badge_slot)
- [🔧 Function `crop_to_square`](#-function-crop_to_square)
- [🔧 Function `new_clear_tooltip`](#-function-new_clear_tooltip)
- [🔧 Function `notification_badge_pad`](#-function-notification_badge_pad)
- [🔧 Function `square_cover_pixmap`](#-function-square_cover_pixmap)
- [🔧 Function `with_notification_dot`](#-function-with_notification_dot)

</details>

## 🔧 Function `cover_icon_with_badge_slot`

```python
def cover_icon_with_badge_slot(pixmap: QPixmap, *, show_badge: bool = False, color: str = SELECTION_BORDER, diameter: int | None = None) -> QPixmap
```

Keep cover full size; add a top/right margin for an optional overhanging badge.

Always expands by the same pad so badged and plain icons stay the same slot size.

<details>
<summary>Code:</summary>

```python
def cover_icon_with_badge_slot(
    pixmap: QPixmap,
    *,
    show_badge: bool = False,
    color: str = SELECTION_BORDER,
    diameter: int | None = None,
) -> QPixmap:
    if pixmap.isNull():
        return pixmap
    width = pixmap.width()
    height = pixmap.height()
    edge = min(width, height)
    if edge <= 0:
        return pixmap
    pad = notification_badge_pad(edge, diameter=diameter)
    out = QPixmap(width + pad, height + pad)
    out.fill(Qt.GlobalColor.transparent)
    painter = QPainter(out)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing)
    # Cover stays full size; badge overhangs into the transparent margin.
    painter.drawPixmap(0, pad, pixmap)
    if show_badge:
        dot = _badge_diameter(edge, diameter)
        center = QPointF(width, pad)
        painter.setPen(Qt.PenStyle.NoPen)
        painter.setBrush(QColor("#ffffff"))
        painter.drawEllipse(center, (dot / 2) + _BADGE_RING, (dot / 2) + _BADGE_RING)
        painter.setBrush(QColor(color))
        painter.drawEllipse(center, dot / 2, dot / 2)
    painter.end()
    return out
```

</details>

## 🔧 Function `crop_to_square`

```python
def crop_to_square(pixmap: QPixmap, edge: int, *, smooth: bool = True) -> QPixmap
```

Scale with cover-fit, then center-crop to an exact square.

<details>
<summary>Code:</summary>

```python
def crop_to_square(pixmap: QPixmap, edge: int, *, smooth: bool = True) -> QPixmap:
    if edge <= 0 or pixmap.isNull():
        return QPixmap()
    if pixmap.width() == edge and pixmap.height() == edge:
        return pixmap
    transform = Qt.TransformationMode.SmoothTransformation if smooth else Qt.TransformationMode.FastTransformation
    scaled = pixmap.scaled(
        edge,
        edge,
        Qt.AspectRatioMode.KeepAspectRatioByExpanding,
        transform,
    )
    x = max(0, (scaled.width() - edge) // 2)
    y = max(0, (scaled.height() - edge) // 2)
    return scaled.copy(x, y, edge, edge)
```

</details>

## 🔧 Function `new_clear_tooltip`

```python
def new_clear_tooltip() -> str
```

Return the shared tooltip for latest-sync notification dots.

<details>
<summary>Code:</summary>

```python
def new_clear_tooltip() -> str:
    return _NEW_CLEAR_TOOLTIP
```

</details>

## 🔧 Function `notification_badge_pad`

```python
def notification_badge_pad(edge: int, *, diameter: int | None = None) -> int
```

Return transparent margin needed so a corner badge is not clipped.

<details>
<summary>Code:</summary>

```python
def notification_badge_pad(edge: int, *, diameter: int | None = None) -> int:
    if edge <= 0:
        return 0
    return max(4, int((_badge_diameter(edge, diameter) / 2) + _BADGE_RING + 1))
```

</details>

## 🔧 Function `square_cover_pixmap`

```python
def square_cover_pixmap(path: Path | None, edge: int, *, fallback_icon: str = 'disc-3', smooth: bool = True) -> QPixmap
```

Load `path` and return an exact `edge`x`edge` pixmap (center-cropped).

<details>
<summary>Code:</summary>

```python
def square_cover_pixmap(
    path: Path | None,
    edge: int,
    *,
    fallback_icon: str = "disc-3",
    smooth: bool = True,
) -> QPixmap:
    if path is not None and path.is_file():
        pixmap = QPixmap(str(path))
        if not pixmap.isNull():
            return crop_to_square(pixmap, edge, smooth=smooth)
    return create_lucide_icon(fallback_icon, edge, color=SELECTION_BORDER).pixmap(QSize(edge, edge))
```

</details>

## 🔧 Function `with_notification_dot`

```python
def with_notification_dot(pixmap: QPixmap, *, color: str = SELECTION_BORDER, diameter: int | None = None) -> QPixmap
```

Return a copy of `pixmap` with a top-right unread badge that overhangs the cover.

<details>
<summary>Code:</summary>

```python
def with_notification_dot(
    pixmap: QPixmap,
    *,
    color: str = SELECTION_BORDER,
    diameter: int | None = None,
) -> QPixmap:
    return cover_icon_with_badge_slot(pixmap, show_badge=True, color=color, diameter=diameter)
```

</details>
