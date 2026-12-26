---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `tracker_layout_chrome.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `apply_tracker_column_surfaces`](#-function-apply_tracker_column_surfaces)
- [🔧 Function `compact_tracker_list`](#-function-compact_tracker_list)
- [🔧 Function `compact_tracker_table`](#-function-compact_tracker_table)
- [🔧 Function `install_tracker_column_chrome`](#-function-install_tracker_column_chrome)
- [🔧 Function `polish_left_field_labels`](#-function-polish_left_field_labels)
- [🔧 Function `quiet_group_box`](#-function-quiet_group_box)
- [🔧 Function `show_splitter_hairlines`](#-function-show_splitter_hairlines)
- [🔧 Function `soft_panel_css`](#-function-soft_panel_css)
- [🔧 Function `tracker_caption_qss`](#-function-tracker_caption_qss)

</details>

## 🔧 Function `apply_tracker_column_surfaces`

```python
def apply_tracker_column_surfaces(host: QWidget, *, soft_panes: Sequence[tuple[QWidget, str]] = (), content_panes: Sequence[tuple[QWidget, str]] = (), quiet_boxes: Iterable[Any] = ()) -> None
```

Paint flat panes and quiet GroupBoxes once (caller may theme-bind).

Prefer putting every working column in `content_panes` (transparent).
`soft_panes` remains for rare cases that still need a card fill.

<details>
<summary>Code:</summary>

```python
def apply_tracker_column_surfaces(
    host: QWidget,
    *,
    soft_panes: Sequence[tuple[QWidget, str]] = (),
    content_panes: Sequence[tuple[QWidget, str]] = (),
    quiet_boxes: Iterable[Any] = (),
) -> None:
    _apply_column_surfaces(host, soft_panes=soft_panes, content_panes=content_panes)
    for box in quiet_boxes:
        quiet_group_box(box)
```

</details>

## 🔧 Function `compact_tracker_list`

```python
def compact_tracker_list(view: QListView) -> None
```

Apply compact Fluent list chrome used by tracker secondary panes.

<details>
<summary>Code:</summary>

```python
def compact_tracker_list(view: QListView) -> None:
    view.setUniformItemSizes(True)
    view.setSpacing(0)
    view.setIconSize(QSize(ICON_SIZE, ICON_SIZE))
    view.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
    view.setVerticalScrollMode(QAbstractItemView.ScrollMode.ScrollPerPixel)
    view.setTextElideMode(Qt.TextElideMode.ElideRight)
    view.setSelectionRectVisible(False)
    view.setMouseTracking(True)
    view.setWordWrap(False)
    style_fluent_item_view(view)
```

</details>

## 🔧 Function `compact_tracker_table`

```python
def compact_tracker_table(table: QTableView, *, row_height: int = TRACKER_TABLE_ROW_HEIGHT, fit_icons: bool = False, fluent: bool = False) -> None
```

Apply compact row metrics used by tracker tables.

Args:

- `table` (`QTableView`): Table to polish.
- `row_height` (`int`): Default row height. Defaults to `TRACKER_TABLE_ROW_HEIGHT`.
- `fit_icons` (`bool`): Grow rows when the icon size exceeds `row_height`.
- `fluent` (`bool`): Re-apply Fluent table ink after the row metrics.

<details>
<summary>Code:</summary>

```python
def compact_tracker_table(
    table: QTableView,
    *,
    row_height: int = TRACKER_TABLE_ROW_HEIGHT,
    fit_icons: bool = False,
    fluent: bool = False,
) -> None:
    vertical = table.verticalHeader()
    effective_height = row_height
    min_section = _TRACKER_TABLE_MIN_SECTION
    if fit_icons:
        icon_h = table.iconSize().height()
        if icon_h > 0:
            effective_height = max(row_height, icon_h + 8)
        if icon_h > row_height:
            min_section = effective_height
    vertical.setMinimumSectionSize(min_section)
    vertical.setDefaultSectionSize(effective_height)
    table.setWordWrap(False)
    table.setTextElideMode(Qt.TextElideMode.ElideRight)
    if fluent:
        style_fluent_table(table)
```

</details>

## 🔧 Function `install_tracker_column_chrome`

```python
def install_tracker_column_chrome(host: QWidget, *, soft_panes: Sequence[tuple[QWidget, str]] = (), content_panes: Sequence[tuple[QWidget, str]] = (), quiet_boxes: Iterable[Any] = (), splitters: Sequence[Any] = (), theme_flag: str = '_tracker_column_chrome_theme_bound') -> None
```

Apply flat column panes and quiet GroupBoxes; rebind on theme change.

Args:

- `host` (`QWidget`): Window that owns the panes (theme bind target).
- `soft_panes` (`Sequence[tuple[QWidget, str]]`): Optional card-fill panes.
  Prefer empty; use `content_panes` for flat columns.
- `content_panes` (`Sequence[tuple[QWidget, str]]`): Flat transparent columns.
- `quiet_boxes` (`Iterable[Any]`): `QGroupBox` widgets that should lose the
  Fluent title underline. Defaults to empty.
- `splitters` (`Sequence[Any]`): Splitters that should show a light idle
  hairline while keeping the normal grip width.
- `theme_flag` (`str`): Attribute name used to bind theme once per host.

<details>
<summary>Code:</summary>

```python
def install_tracker_column_chrome(
    host: QWidget,
    *,
    soft_panes: Sequence[tuple[QWidget, str]] = (),
    content_panes: Sequence[tuple[QWidget, str]] = (),
    quiet_boxes: Iterable[Any] = (),
    splitters: Sequence[Any] = (),
    theme_flag: str = "_tracker_column_chrome_theme_bound",
) -> None:

    def refresh() -> None:
        apply_tracker_column_surfaces(
            host,
            soft_panes=soft_panes,
            content_panes=content_panes,
            quiet_boxes=quiet_boxes,
        )
        show_splitter_hairlines(splitters)

    refresh()
    if not getattr(host, theme_flag, False):
        bind_theme(host, refresh)
        setattr(host, theme_flag, True)
```

</details>

## 🔧 Function `polish_left_field_labels`

```python
def polish_left_field_labels(host: Any, pairs: Sequence[tuple[str, str]]) -> None
```

Put muted fixed-width captions to the left of form fields.

Args:

- `host` (`Any`): Window owning the labels.
- `pairs` (`Sequence[tuple[str, str]]`): `(attribute_name, caption)` rows.

<details>
<summary>Code:</summary>

```python
def polish_left_field_labels(host: Any, pairs: Sequence[tuple[str, str]]) -> None:
    for name, text in pairs:
        label = getattr(host, name, None)
        if not isinstance(label, QLabel):
            continue
        label.setText(text)
        label.setStyleSheet(muted_caption_qss())
        label.setMinimumWidth(FIELD_LABEL_WIDTH)
        label.setFixedWidth(FIELD_LABEL_WIDTH)
        label.setAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)
```

</details>

## 🔧 Function `quiet_group_box`

```python
def quiet_group_box(group: Any, *, untitled: bool = False) -> None
```

Remove the Fluent GroupBox bottom hairline from a titled section.

<details>
<summary>Code:</summary>

```python
def quiet_group_box(group: Any, *, untitled: bool = False) -> None:
    name = group.objectName() or "groupBox"
    margin_top = "0px" if untitled else "1.2em"
    padding_top = f"{SPACE_XS}px" if untitled else "2px"
    title_rule = (
        f"QGroupBox#{name}::title {{ height: 0px; width: 0px; padding: 0px; margin: 0px; }}" if untitled else ""
    )
    group.setStyleSheet(
        f"""
        QGroupBox#{name} {{
            background: transparent;
            border: none;
            margin-top: {margin_top};
            padding-top: {padding_top};
            padding-bottom: 4px;
            border-radius: 0px;
        }}
        {title_rule}
        """,
    )
```

</details>

## 🔧 Function `show_splitter_hairlines`

```python
def show_splitter_hairlines(splitters: Sequence[Any]) -> None
```

Show a thin idle splitter line; grip width stays Fluent `SPACE_S`.

Only sets the property when needed. Paint reads it on the next natural
repaint — do not force handle updates from theme refresh paths.

<details>
<summary>Code:</summary>

```python
def show_splitter_hairlines(splitters: Sequence[Any]) -> None:
    for splitter in splitters:
        if splitter is None:
            continue
        if splitter.property("_hskQuietSplitter") is False:
            continue
        splitter.setProperty("_hskQuietSplitter", False)  # noqa: FBT003
```

</details>

## 🔧 Function `soft_panel_css`

```python
def soft_panel_css(host: QWidget) -> str
```

Return the soft card fill for rare panes that still need a raised column.

<details>
<summary>Code:</summary>

```python
def soft_panel_css(host: QWidget) -> str:
    palette = palette_for(host)
    return css(mix(palette.window_bg, palette.card_bg))
```

</details>

## 🔧 Function `tracker_caption_qss`

```python
def tracker_caption_qss() -> str
```

Return muted tracker caption QSS with the shared top padding.

<details>
<summary>Code:</summary>

```python
def tracker_caption_qss() -> str:
    return muted_caption_qss(extra=" padding-top: 2px;")
```

</details>
