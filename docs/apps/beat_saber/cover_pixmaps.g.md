---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `cover_pixmaps.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `crop_to_square`](#-function-crop_to_square)
- [🔧 Function `square_cover_pixmap`](#-function-square_cover_pixmap)

</details>

## 🔧 Function `crop_to_square`

```python
def crop_to_square(pixmap: QPixmap, edge: int) -> QPixmap
```

Scale with cover-fit, then center-crop to an exact square.

<details>
<summary>Code:</summary>

```python
def crop_to_square(pixmap: QPixmap, edge: int) -> QPixmap:
    if edge <= 0 or pixmap.isNull():
        return QPixmap()
    if pixmap.width() == edge and pixmap.height() == edge:
        return pixmap
    scaled = pixmap.scaled(
        edge,
        edge,
        Qt.AspectRatioMode.KeepAspectRatioByExpanding,
        Qt.TransformationMode.SmoothTransformation,
    )
    x = max(0, (scaled.width() - edge) // 2)
    y = max(0, (scaled.height() - edge) // 2)
    return scaled.copy(x, y, edge, edge)
```

</details>

## 🔧 Function `square_cover_pixmap`

```python
def square_cover_pixmap(path: Path | None, edge: int, *, fallback_icon: str = 'disc-3') -> QPixmap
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
) -> QPixmap:
    if path is not None and path.is_file():
        pixmap = QPixmap(str(path))
        if not pixmap.isNull():
            return crop_to_square(pixmap, edge)
    return create_lucide_icon(fallback_icon, edge, color=SELECTION_BORDER).pixmap(QSize(edge, edge))
```

</details>
