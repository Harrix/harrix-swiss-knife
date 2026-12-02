---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `day_summary_card.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `DaySummaryCard`](#%EF%B8%8F-class-daysummarycard)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `set_summary`](#%EF%B8%8F-method-set_summary)
- [🔧 Function `clear_layout`](#-function-clear_layout)
- [🔧 Function `mount_day_summary_card`](#-function-mount_day_summary_card)
- [🔧 Function `mount_day_summary_stack`](#-function-mount_day_summary_stack)

</details>

## 🏛️ Class `DaySummaryCard`

```python
class DaySummaryCard(FluentCard)
```

One day/metric summary: icon + caption, large value, optional detail and bar.

<details>
<summary>Code:</summary>

```python
class DaySummaryCard(FluentCard):

    def __init__(self, parent: QWidget | None = None) -> None:
        """Create an empty summary card."""
        super().__init__(parent)
        self._accent = ""
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        self.setMinimumHeight(96)
        root = QVBoxLayout(self)
        root.setContentsMargins(SPACE_M, SPACE_M, SPACE_M, SPACE_M)
        root.setSpacing(SPACE_XS)

        header = QHBoxLayout()
        header.setSpacing(SPACE_S)
        self._icon = QLabel(self)
        self._icon.setFixedSize(18, 18)
        self._icon.hide()
        self._caption = CaptionLabel("", self)
        header.addWidget(self._icon, 0, Qt.AlignmentFlag.AlignVCenter)
        header.addWidget(self._caption, stretch=1)
        root.addLayout(header)

        self._value = FluentText("", self, style=TextStyle.TITLE_LARGE)
        root.addWidget(self._value)
        self._detail = CaptionLabel("", self)
        self._detail.hide()
        root.addWidget(self._detail)
        self._bar = QProgressBar(self)
        self._bar.setRange(0, 100)
        self._bar.setTextVisible(False)
        self._bar.setFixedHeight(8)
        self._bar.hide()
        root.addWidget(self._bar)
        bind_theme(self, self._refresh_chrome)

    def set_summary(
        self,
        caption: str,
        value: str,
        *,
        detail: str = "",
        icon: str = "",
        progress: float | None = None,
        accent: str = "",
    ) -> None:
        """Fill the card. `progress` is 0-100 when a bar should show."""
        self._caption.setText(caption)
        self._value.setText(value)
        self._detail.setText(detail)
        self._detail.setVisible(bool(detail))
        self._accent = accent.strip()
        if icon:
            palette = palette_for(self)
            qicon = create_lucide_icon(icon, 18, color=mix(palette.window_bg, palette.text_secondary))
            self._icon.setPixmap(qicon.pixmap(18, 18))
            self._icon.show()
        else:
            self._icon.hide()
        if progress is None:
            self._bar.hide()
        else:
            clamped = max(0, min(100, round(progress)))
            self._bar.setValue(clamped)
            self._bar.show()
        self._refresh_chrome()

    def _refresh_chrome(self) -> None:
        palette = palette_for(self)
        color = self._accent or css(mix(palette.window_bg, palette.text_primary))
        self._value.setStyleSheet(f"color: {color}; background: transparent;")
        fill = self._accent or css(mix(palette.window_bg, palette.accent))
        self._bar.setStyleSheet(
            f"""
            QProgressBar {{
                border: none;
                background: {HAIRLINE};
                border-radius: 4px;
            }}
            QProgressBar::chunk {{
                background: {fill};
                border-radius: 4px;
            }}
            """
        )
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None) -> None
```

Create an empty summary card.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self._accent = ""
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        self.setMinimumHeight(96)
        root = QVBoxLayout(self)
        root.setContentsMargins(SPACE_M, SPACE_M, SPACE_M, SPACE_M)
        root.setSpacing(SPACE_XS)

        header = QHBoxLayout()
        header.setSpacing(SPACE_S)
        self._icon = QLabel(self)
        self._icon.setFixedSize(18, 18)
        self._icon.hide()
        self._caption = CaptionLabel("", self)
        header.addWidget(self._icon, 0, Qt.AlignmentFlag.AlignVCenter)
        header.addWidget(self._caption, stretch=1)
        root.addLayout(header)

        self._value = FluentText("", self, style=TextStyle.TITLE_LARGE)
        root.addWidget(self._value)
        self._detail = CaptionLabel("", self)
        self._detail.hide()
        root.addWidget(self._detail)
        self._bar = QProgressBar(self)
        self._bar.setRange(0, 100)
        self._bar.setTextVisible(False)
        self._bar.setFixedHeight(8)
        self._bar.hide()
        root.addWidget(self._bar)
        bind_theme(self, self._refresh_chrome)
```

</details>

### ⚙️ Method `set_summary`

```python
def set_summary(self, caption: str, value: str, *, detail: str = '', icon: str = '', progress: float | None = None, accent: str = '') -> None
```

Fill the card. `progress` is 0-100 when a bar should show.

<details>
<summary>Code:</summary>

```python
def set_summary(
        self,
        caption: str,
        value: str,
        *,
        detail: str = "",
        icon: str = "",
        progress: float | None = None,
        accent: str = "",
    ) -> None:
        self._caption.setText(caption)
        self._value.setText(value)
        self._detail.setText(detail)
        self._detail.setVisible(bool(detail))
        self._accent = accent.strip()
        if icon:
            palette = palette_for(self)
            qicon = create_lucide_icon(icon, 18, color=mix(palette.window_bg, palette.text_secondary))
            self._icon.setPixmap(qicon.pixmap(18, 18))
            self._icon.show()
        else:
            self._icon.hide()
        if progress is None:
            self._bar.hide()
        else:
            clamped = max(0, min(100, round(progress)))
            self._bar.setValue(clamped)
            self._bar.show()
        self._refresh_chrome()
```

</details>

## 🔧 Function `clear_layout`

```python
def clear_layout(layout: QLayout | None) -> None
```

Delete all widgets and nested layouts from `layout`.

<details>
<summary>Code:</summary>

```python
def clear_layout(layout: QLayout | None) -> None:
    if layout is None:
        return
    while layout.count():
        item = layout.takeAt(0)
        if item is None:
            continue
        widget = item.widget()
        if widget is not None:
            widget.deleteLater()
            continue
        child = item.layout()
        if child is not None:
            clear_layout(child)
```

</details>

## 🔧 Function `mount_day_summary_card`

```python
def mount_day_summary_card(group: QGroupBox) -> DaySummaryCard
```

Replace a quiet titled group box with one day-summary card.

<details>
<summary>Code:</summary>

```python
def mount_day_summary_card(group: QGroupBox) -> DaySummaryCard:
    group.setTitle("")
    quiet_group_box(group, untitled=True)
    layout = _content_vbox(group)
    layout.setSpacing(0)
    card = DaySummaryCard(group)
    layout.addWidget(card)
    return card
```

</details>

## 🔧 Function `mount_day_summary_stack`

```python
def mount_day_summary_stack(group: QGroupBox, *, count: int = 2) -> list[DaySummaryCard]
```

Replace a quiet group box with a vertical stack of day-summary cards.

<details>
<summary>Code:</summary>

```python
def mount_day_summary_stack(group: QGroupBox, *, count: int = 2) -> list[DaySummaryCard]:
    group.setTitle("")
    quiet_group_box(group, untitled=True)
    layout = _content_vbox(group)
    cards: list[DaySummaryCard] = []
    for _ in range(max(1, count)):
        card = DaySummaryCard(group)
        layout.addWidget(card)
        cards.append(card)
    return cards
```

</details>
