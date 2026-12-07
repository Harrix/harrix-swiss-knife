---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `drop_zone_chrome.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `drop_target_qss`](#-function-drop_target_qss)
- [🔧 Function `soft_drop_target_qss`](#-function-soft_drop_target_qss)

</details>

## 🔧 Function `drop_target_qss`

```python
def drop_target_qss(widget: QWidget, *, selected: bool = False, focused: bool = False, padding: str = '20px', selector: str = 'QLabel', radius: int | None = None) -> str
```

Return shared drop-zone QSS used by ImagePicker-compact-like targets.

Idle is a soft hairline strip. Drag/focus uses dashed accent. Selected uses
the success solid border.

<details>
<summary>Code:</summary>

```python
def drop_target_qss(
    widget: QWidget,
    *,
    selected: bool = False,
    focused: bool = False,
    padding: str = "20px",
    selector: str = "QLabel",
    radius: int | None = None,
) -> str:
    corner = RADIUS_CONTROL if radius is None else radius
    if selected:
        if is_fluent_themed(widget):
            return fluent_drop_zone_qss(
                palette_for(widget),
                selector,
                selected=True,
                padding=padding,
            )
        return drop_zone_qss(selector=selector, selected=True, padding=padding, radius=corner)

    if focused:
        if is_fluent_themed(widget):
            return fluent_drop_zone_qss(
                palette_for(widget),
                selector,
                focused=True,
                padding=padding,
            )
        return drop_zone_qss(selector=selector, focused=True, padding=padding, radius=corner)

    return soft_drop_target_qss(widget, padding=padding, selector=selector, radius=corner)
```

</details>

## 🔧 Function `soft_drop_target_qss`

```python
def soft_drop_target_qss(widget: QWidget, *, padding: str = '20px', selector: str = 'QLabel', radius: int | None = None) -> str
```

Return soft idle drop-strip QSS (hairline, not permanent dashed card).

<details>
<summary>Code:</summary>

```python
def soft_drop_target_qss(
    widget: QWidget,
    *,
    padding: str = "20px",
    selector: str = "QLabel",
    radius: int | None = None,
) -> str:
    corner = RADIUS_CONTROL if radius is None else radius
    if is_fluent_themed(widget):
        return fluent_soft_drop_zone_qss(palette_for(widget), selector, padding=padding)
    muted = "#888"
    return f"""
{selector} {{
    border: 1px solid {INPUT_BORDER};
    border-radius: {corner}px;
    padding: {padding};
    background-color: #fafafa;
    color: {muted};
}}
""".strip()
```

</details>
