---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `qt_lucide_icon.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `add_lucide_action`](#-function-add_lucide_action)
- [🔧 Function `apply_button_stylesheet`](#-function-apply_button_stylesheet)
- [🔧 Function `apply_leading_chrome_button_icon`](#-function-apply_leading_chrome_button_icon)
- [🔧 Function `apply_leading_chrome_buttons`](#-function-apply_leading_chrome_buttons)
- [🔧 Function `apply_leading_chrome_icon`](#-function-apply_leading_chrome_icon)
- [🔧 Function `apply_leading_chrome_icons`](#-function-apply_leading_chrome_icons)
- [🔧 Function `apply_lucide_action_icon`](#-function-apply_lucide_action_icon)
- [🔧 Function `apply_lucide_button_icon`](#-function-apply_lucide_button_icon)
- [🔧 Function `apply_lucide_dialog_buttons`](#-function-apply_lucide_dialog_buttons)
- [🔧 Function `apply_menu_icon_size`](#-function-apply_menu_icon_size)
- [🔧 Function `clear_lucide_icon_caches`](#-function-clear_lucide_icon_caches)
- [🔧 Function `create_ai_lucide_icon`](#-function-create_ai_lucide_icon)
- [🔧 Function `create_lucide_icon`](#-function-create_lucide_icon)
- [🔧 Function `install_line_edit_clear_button`](#-function-install_line_edit_clear_button)
- [🔧 Function `install_line_edit_search_chrome`](#-function-install_line_edit_search_chrome)
- [🔧 Function `is_clear_like_button_label`](#-function-is_clear_like_button_label)
- [🔧 Function `is_delete_like_button_label`](#-function-is_delete_like_button_label)
- [🔧 Function `list_lucide_icon_names`](#-function-list_lucide_icon_names)
- [🔧 Function `lucide_color_for`](#-function-lucide_color_for)
- [🔧 Function `lucide_name_for_chrome_emoji`](#-function-lucide_name_for_chrome_emoji)
- [🔧 Function `lucide_svg_path`](#-function-lucide_svg_path)
- [🔧 Function `make_ai_lucide_push_button`](#-function-make_ai_lucide_push_button)
- [🔧 Function `make_lucide_push_button`](#-function-make_lucide_push_button)
- [🔧 Function `make_search_icon_label`](#-function-make_search_icon_label)
- [🔧 Function `neutral_lucide_color`](#-function-neutral_lucide_color)
- [🔧 Function `order_dialog_button_box`](#-function-order_dialog_button_box)
- [🔧 Function `set_action_text_with_lucide_icon`](#-function-set_action_text_with_lucide_icon)
- [🔧 Function `style_accept_button`](#-function-style_accept_button)
- [🔧 Function `style_cancel_button`](#-function-style_cancel_button)
- [🔧 Function `style_delete_button`](#-function-style_delete_button)
- [🔧 Function `sync_button_icon_to_fill`](#-function-sync_button_icon_to_fill)

</details>

## 🔧 Function `add_lucide_action`

```python
def add_lucide_action(menu: QMenu, label: str, name: str, *, icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE) -> QAction
```

Add a menu action with a Lucide `QIcon` and plain `label` text.

<details>
<summary>Code:</summary>

```python
def add_lucide_action(
    menu: QMenu,
    label: str,
    name: str,
    *,
    icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE,
) -> QAction:
    action = menu.addAction(label)
    apply_lucide_action_icon(action, name, icon_size=icon_size)
    apply_menu_icon_size(menu, icon_size)
    return action
```

</details>

## 🔧 Function `apply_button_stylesheet`

```python
def apply_button_stylesheet(button: QAbstractButton, stylesheet: str, *, icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE) -> None
```

Set button QSS and recolor the Lucide icon to match button text.

Accent fills force a monochrome Lucide stroke from the stylesheet text
color; ordinary gray / white idle chrome keeps semantic colors.

<details>
<summary>Code:</summary>

```python
def apply_button_stylesheet(
    button: QAbstractButton,
    stylesheet: str,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    button.setStyleSheet(stylesheet)
    sync_button_icon_to_fill(button, icon_size=icon_size)
```

</details>

## 🔧 Function `apply_leading_chrome_button_icon`

```python
def apply_leading_chrome_button_icon(button: QAbstractButton, *, icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE) -> bool
```

Move a leading chrome emoji from `button` text onto a Lucide `QIcon`.

Returns `True` when a mapped emoji prefix was converted.

<details>
<summary>Code:</summary>

```python
def apply_leading_chrome_button_icon(
    button: QAbstractButton,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> bool:
    emoji, rest = split_leading_emoji(button.text())
    if not emoji:
        return False
    name = lucide_name_for_chrome_emoji(emoji)
    if name is None:
        logger.warning("No Lucide mapping for chrome emoji %r", emoji)
        return False
    if name == "clipboard-list" and rest.casefold().startswith("copy"):
        name = COPY_BUTTON_ICON
    color = AI_BUTTON_ICON_COLOR if _is_ai_chrome_emoji(emoji) else None
    apply_lucide_button_icon(button, name, icon_size=icon_size, color=color)
    button.setText(rest)
    sync_button_icon_to_fill(button, icon_size=icon_size)
    return True
```

</details>

## 🔧 Function `apply_leading_chrome_buttons`

```python
def apply_leading_chrome_buttons(root: QWidget, *, icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE) -> None
```

Convert leading chrome emoji prefixes on push and tool buttons under `root`.

<details>
<summary>Code:</summary>

```python
def apply_leading_chrome_buttons(
    root: QWidget,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    for button in root.findChildren(QAbstractButton):
        if isinstance(button, (QPushButton, QToolButton)):
            apply_leading_chrome_button_icon(button, icon_size=icon_size)
```

</details>

## 🔧 Function `apply_leading_chrome_icon`

```python
def apply_leading_chrome_icon(action: QAction, *, icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE) -> bool
```

Move a leading chrome emoji from `action` text onto a Lucide `QIcon`.

Returns `True` when a mapped emoji prefix was converted.

<details>
<summary>Code:</summary>

```python
def apply_leading_chrome_icon(
    action: QAction,
    *,
    icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE,
) -> bool:
    emoji, rest = split_leading_emoji(action.text())
    if not emoji:
        return False
    name = lucide_name_for_chrome_emoji(emoji)
    if name is None:
        logger.warning("No Lucide mapping for chrome emoji %r", emoji)
        return False
    if name == "clipboard-list" and rest.casefold().startswith("copy"):
        name = COPY_BUTTON_ICON
    color = AI_BUTTON_ICON_COLOR if _is_ai_chrome_emoji(emoji) else None
    apply_lucide_action_icon(action, name, icon_size=icon_size, color=color)
    action.setText(rest)
    return True
```

</details>

## 🔧 Function `apply_leading_chrome_icons`

```python
def apply_leading_chrome_icons(menu: QMenu | QMenuBar, *, icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE) -> None
```

Convert leading chrome emoji prefixes on `menu` actions into Lucide icons.

<details>
<summary>Code:</summary>

```python
def apply_leading_chrome_icons(
    menu: QMenu | QMenuBar,
    *,
    icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE,
) -> None:
    if isinstance(menu, QMenu):
        apply_menu_icon_size(menu, icon_size)
    for action in menu.actions():
        if action.isSeparator():
            continue
        apply_leading_chrome_icon(action, icon_size=icon_size)
        submenu = action.menu()
        if isinstance(submenu, QMenu):
            apply_leading_chrome_icons(submenu, icon_size=icon_size)
```

</details>

## 🔧 Function `apply_lucide_action_icon`

```python
def apply_lucide_action_icon(action: QAction, name: str, *, icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE, color: QColor | str | None = None) -> None
```

Set a Lucide icon on `action` without changing its text.

<details>
<summary>Code:</summary>

```python
def apply_lucide_action_icon(
    action: QAction,
    name: str,
    *,
    icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE,
    color: QColor | str | None = None,
) -> None:
    if name:
        action.setIcon(create_lucide_icon(name, icon_size, color=color))
```

</details>

## 🔧 Function `apply_lucide_button_icon`

```python
def apply_lucide_button_icon(button: QAbstractButton, name: str, *, icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE, color: QColor | str | None = None) -> None
```

Set a Lucide icon on an existing button.

When `color` is omitted, accent fills force a Lucide stroke matching the
button text color; ordinary gray buttons keep semantic colors.

<details>
<summary>Code:</summary>

```python
def apply_lucide_button_icon(
    button: QAbstractButton,
    name: str,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
    color: QColor | str | None = None,
) -> None:
    resolved = color
    if resolved is None:
        resolved = button_lucide_color_from_stylesheet(button.styleSheet())
    button.setIcon(create_lucide_icon(name, icon_size, color=resolved))
    button.setIconSize(QSize(icon_size, icon_size))
    button.setProperty(_LUCIDE_NAME_PROP, name)
```

</details>

## 🔧 Function `apply_lucide_dialog_buttons`

```python
def apply_lucide_dialog_buttons(buttons: QDialogButtonBox, *, icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE) -> None
```

Set Lucide icons, brand-accent accept chrome, and Cancel→OK order.

Order (LTR): Cancel / No / Close → Action / Copy → OK / Yes / Save / Apply /
Delete. Affirmative fills use brand primary; Delete-like actions stay danger
red; Cancel / No / Close / Copy use idle chrome.

<details>
<summary>Code:</summary>

```python
def apply_lucide_dialog_buttons(
    buttons: QDialogButtonBox,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    for standard_button, name in (
        (QDialogButtonBox.StandardButton.Ok, OK_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.Apply, APPLY_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.Cancel, CANCEL_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.Save, SAVE_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.Close, CLOSE_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.Yes, OK_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.No, CANCEL_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.Discard, DELETE_BUTTON_ICON),
    ):
        button = buttons.button(standard_button)
        if button is not None:
            apply_lucide_button_icon(button, name, icon_size=icon_size)
    for button in buttons.buttons():
        role = buttons.buttonRole(button)
        _ensure_dialog_button_icon(button, role, icon_size=icon_size)
        if role in (
            QDialogButtonBox.ButtonRole.AcceptRole,
            QDialogButtonBox.ButtonRole.ApplyRole,
            QDialogButtonBox.ButtonRole.YesRole,
        ):
            if is_delete_like_button_label(button.text()):
                style_delete_button(button, icon_size=icon_size)
            else:
                style_accept_button(button, icon_size=icon_size)
        elif role == QDialogButtonBox.ButtonRole.DestructiveRole or is_delete_like_button_label(button.text()):
            style_delete_button(button, icon_size=icon_size)
        else:
            style_cancel_button(button, icon_size=icon_size)
    # Style changes can rebuild the platform layout — order last.
    order_dialog_button_box(buttons)
```

</details>

## 🔧 Function `apply_menu_icon_size`

```python
def apply_menu_icon_size(menu: QMenu, icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE) -> None
```

Draw menu icons at `icon_size` instead of the smaller Windows metric.

<details>
<summary>Code:</summary>

```python
def apply_menu_icon_size(menu: QMenu, icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE) -> None:
    if menu.property("_harrix_menu_icon_size") == icon_size:
        return
    style = _MenuIconStyle(icon_size)
    style.setParent(menu)
    menu.setStyle(style)
    menu.setProperty("_harrix_menu_icon_size", icon_size)
```

</details>

## 🔧 Function `clear_lucide_icon_caches`

```python
def clear_lucide_icon_caches() -> None
```

Drop painted-icon and name-list caches after refreshing SVG assets.

<details>
<summary>Code:</summary>

```python
def clear_lucide_icon_caches() -> None:
    global _LUCIDE_NAME_LIST  # noqa: PLW0603
    _CACHE.clear()
    _LUCIDE_NAME_LIST = None
```

</details>

## 🔧 Function `create_ai_lucide_icon`

```python
def create_ai_lucide_icon(size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE) -> QIcon
```

Create the shared AI chrome icon (`sparkles` in `#3a78bc`).

<details>
<summary>Code:</summary>

```python
def create_ai_lucide_icon(size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE) -> QIcon:
    return create_lucide_icon(AI_BUTTON_ICON, size, color=AI_BUTTON_ICON_COLOR)
```

</details>

## 🔧 Function `create_lucide_icon`

```python
def create_lucide_icon(name: str, size: int = 64, *, color: QColor | str | None = None, device_pixel_ratio: float | None = None) -> QIcon
```

Create a square `QIcon` from a Lucide SVG ID.

When `color` is omitted, uses the CodeStyle semantic color for `name`.
Unknown names log a warning and return an empty icon.

<details>
<summary>Code:</summary>

```python
def create_lucide_icon(
    name: str,
    size: int = 64,
    *,
    color: QColor | str | None = None,
    device_pixel_ratio: float | None = None,
) -> QIcon:
    ratio = device_pixel_ratio if device_pixel_ratio is not None else _lucide_device_pixel_ratio()
    if ratio <= 0:
        ratio = 1.0
    paint_color = QColor(color) if color is not None else QColor(lucide_color_for(name))
    cache_key = (name, size, paint_color.name(QColor.NameFormat.HexArgb), ratio)
    cached = _CACHE.get(cache_key)
    if cached is not None:
        return cached

    svg_bytes = _lucide_svg_bytes(name, paint_color)
    if svg_bytes is None:
        return QIcon()
    icon = _qicon_from_svg_bytes(svg_bytes, size, ratio, label=name)
    if icon.isNull():
        return icon
    _CACHE[cache_key] = icon
    return icon
```

</details>

## 🔧 Function `install_line_edit_clear_button`

```python
def install_line_edit_clear_button(line_edit: QLineEdit, *, icon_size: int = _LINE_EDIT_CLEAR_ICON_SIZE, clear_tooltip: str = 'Clear', on_clear: Callable[[], None] | None = None) -> QAction
```

Install the shared Lucide clear (red `x`) for ordinary text fields.

Replaces Qt's stock clear button. The action is trailing and visible only
while the field has text. Calling this twice on the same field reuses the
existing action. Prefer this (or `FluentLineEdit`) over
`setClearButtonEnabled(True)`.

Args:

- `line_edit` (`QLineEdit`): Target field.
- `icon_size` (`int`): Lucide paint size. Defaults to `14`.
- `clear_tooltip` (`str`): Tooltip on the clear action. Defaults to `Clear`.
- `on_clear` (`Callable[[], None] | None`): Optional clear handler instead of
  `line_edit.clear`.

Returns:

- `QAction`: The clear action (already wired).

<details>
<summary>Code:</summary>

```python
def install_line_edit_clear_button(
    line_edit: QLineEdit,
    *,
    icon_size: int = _LINE_EDIT_CLEAR_ICON_SIZE,
    clear_tooltip: str = "Clear",
    on_clear: Callable[[], None] | None = None,
) -> QAction:
    existing = line_edit.property(_LINE_EDIT_CLEAR_PROP)
    if isinstance(existing, QAction):
        return existing

    line_edit.setClearButtonEnabled(False)
    clear_action = QAction(create_lucide_icon("x", icon_size), "", line_edit)
    clear_action.setToolTip(clear_tooltip)
    clear_action.triggered.connect(on_clear if on_clear is not None else line_edit.clear)
    # addAction always shows the side button; set visibility only after that.
    line_edit.addAction(clear_action, QLineEdit.ActionPosition.TrailingPosition)

    def _sync_clear_visibility(text: str = "") -> None:
        visible = bool(text)
        clear_action.setVisible(visible)
        # addAction always shows the side button; QAction visibility alone can miss
        # that QToolButton. Skip the line edit itself in associatedObjects().
        for obj in clear_action.associatedObjects():
            if isinstance(obj, QAbstractButton):
                obj.setVisible(visible)

    _sync_clear_visibility(line_edit.text())
    line_edit.textChanged.connect(_sync_clear_visibility)
    line_edit.setProperty(_LINE_EDIT_CLEAR_PROP, clear_action)
    return clear_action
```

</details>

## 🔧 Function `install_line_edit_search_chrome`

```python
def install_line_edit_search_chrome(line_edit: QLineEdit, *, leading_icon: str = 'search', icon_size: int = _LINE_EDIT_CLEAR_ICON_SIZE, clear_tooltip: str = 'Clear', on_clear: Callable[[], None] | None = None) -> QAction
```

Put a leading Lucide glyph inside `line_edit` and the shared clear button.

The leading action is decorative. The clear action comes from
[`install_line_edit_clear_button`](#-function-install_line_edit_clear_button) (red `x`, only while non-empty).

Args:

- `line_edit` (`QLineEdit`): Target field.
- `leading_icon` (`str`): Lucide ID for the leading glyph. Defaults to `search`.
- `icon_size` (`int`): Lucide paint size for both glyphs. Defaults to `14`.
- `clear_tooltip` (`str`): Tooltip on the clear action. Defaults to `Clear`.
- `on_clear` (`Callable[[], None] | None`): Optional clear handler instead of
  `line_edit.clear`.

Returns:

- `QAction`: The clear action (already wired).

<details>
<summary>Code:</summary>

```python
def install_line_edit_search_chrome(
    line_edit: QLineEdit,
    *,
    leading_icon: str = "search",
    icon_size: int = _LINE_EDIT_CLEAR_ICON_SIZE,
    clear_tooltip: str = "Clear",
    on_clear: Callable[[], None] | None = None,
) -> QAction:
    line_edit.setClearButtonEnabled(False)

    leading_action = QAction(line_edit)
    leading_action.setIcon(create_lucide_icon(leading_icon, icon_size))
    # Decorative leading glyph — do not steal clicks from the field.
    leading_action.setEnabled(False)
    line_edit.addAction(leading_action, QLineEdit.ActionPosition.LeadingPosition)

    return install_line_edit_clear_button(
        line_edit,
        icon_size=icon_size,
        clear_tooltip=clear_tooltip,
        on_clear=on_clear,
    )
```

</details>

## 🔧 Function `is_clear_like_button_label`

```python
def is_clear_like_button_label(label: str) -> bool
```

Return whether `label` is a Clear action (filter/input/list clear).

<details>
<summary>Code:</summary>

```python
def is_clear_like_button_label(label: str) -> bool:
    folded = label.casefold().strip()
    if folded == "clear":
        return True
    return folded.startswith("clear ")
```

</details>

## 🔧 Function `is_delete_like_button_label`

```python
def is_delete_like_button_label(label: str) -> bool
```

Return whether `label` is a Delete / Remove / Discard action.

<details>
<summary>Code:</summary>

```python
def is_delete_like_button_label(label: str) -> bool:
    folded = label.casefold().strip()
    if folded in {"delete", "remove", "discard"}:
        return True
    if folded.startswith(("delete ", "remove ", "discard ")):
        return True
    return is_clear_like_button_label(label)
```

</details>

## 🔧 Function `list_lucide_icon_names`

```python
def list_lucide_icon_names() -> tuple[str, ...]
```

Return sorted Lucide IDs available under `assets/lucide` (cached).

<details>
<summary>Code:</summary>

```python
def list_lucide_icon_names() -> tuple[str, ...]:
    global _LUCIDE_NAME_LIST  # noqa: PLW0603
    if _LUCIDE_NAME_LIST is not None:
        return _LUCIDE_NAME_LIST
    names = sorted(path.stem for path in _lucide_dir().glob("*.svg") if _ICON_NAME_RE.fullmatch(path.stem))
    _LUCIDE_NAME_LIST = tuple(names)
    return _LUCIDE_NAME_LIST
```

</details>

## 🔧 Function `lucide_color_for`

```python
def lucide_color_for(name: str) -> str
```

Return the CodeStyle hex color for Lucide ID `name`.

Unlisted IDs use `LUCIDE_COLOR_DARK` on light chrome and `LUCIDE_COLOR_LIGHT`
on Fluent dark chrome so menu and button icons stay visible. Dark turquoise
accents lift to cyan on the same chrome.

<details>
<summary>Code:</summary>

```python
def lucide_color_for(name: str) -> str:
    mapped = LUCIDE_ICON_COLORS.get(name)
    dark = _fluent_is_dark()
    if mapped is None:
        return neutral_lucide_color()
    if dark and mapped == LUCIDE_COLOR_TURQUOISE:
        return LUCIDE_COLOR_CYAN
    return mapped
```

</details>

## 🔧 Function `lucide_name_for_chrome_emoji`

```python
def lucide_name_for_chrome_emoji(emoji: str) -> str | None
```

Return the Lucide ID for a chrome emoji, or `None` when unmapped.

<details>
<summary>Code:</summary>

```python
def lucide_name_for_chrome_emoji(emoji: str) -> str | None:
    if emoji in CHROME_EMOJI_TO_LUCIDE:
        return CHROME_EMOJI_TO_LUCIDE[emoji]
    stripped = emoji.replace("\ufe0f", "").replace("\u200d", "")
    return CHROME_EMOJI_TO_LUCIDE.get(stripped)
```

</details>

## 🔧 Function `lucide_svg_path`

```python
def lucide_svg_path(name: str) -> Path | None
```

Return the SVG path for `name`, or `None` when the ID is invalid or missing.

<details>
<summary>Code:</summary>

```python
def lucide_svg_path(name: str) -> Path | None:
    if not _ICON_NAME_RE.fullmatch(name):
        return None
    path = _lucide_dir() / f"{name}.svg"
    if not path.is_file():
        return None
    return path
```

</details>

## 🔧 Function `make_ai_lucide_push_button`

```python
def make_ai_lucide_push_button(label: str, *, icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE, parent: QWidget | None = None) -> QPushButton
```

Create a push button with the shared AI `sparkles` icon.

<details>
<summary>Code:</summary>

```python
def make_ai_lucide_push_button(
    label: str,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
    parent: QWidget | None = None,
) -> QPushButton:
    return make_lucide_push_button(
        label,
        AI_BUTTON_ICON,
        icon_size=icon_size,
        color=AI_BUTTON_ICON_COLOR,
        parent=parent,
    )
```

</details>

## 🔧 Function `make_lucide_push_button`

```python
def make_lucide_push_button(label: str, name: str, *, icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE, color: QColor | str | None = None, parent: QWidget | None = None) -> QPushButton
```

Create a push button with a Lucide icon.

Labels that are Delete / Clear / Remove / Discard (or start with those words)
get the shared red chrome and a white icon on that fill. Other labels get the
shared secondary chrome (same padding / min-height as solid fills). Clear
labels use the broom icon when a trash ID was passed by mistake.

<details>
<summary>Code:</summary>

```python
def make_lucide_push_button(
    label: str,
    name: str,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
    color: QColor | str | None = None,
    parent: QWidget | None = None,
) -> QPushButton:
    button = QPushButton(label, parent)
    icon_name = CLEAR_BUTTON_ICON if is_clear_like_button_label(label) and name in {"trash", "trash-2"} else name
    apply_lucide_button_icon(button, icon_name, icon_size=icon_size, color=color)
    if is_delete_like_button_label(label) or icon_name in {"trash", "trash-2"}:
        style_delete_button(button, icon_size=icon_size)
    else:
        style_cancel_button(button, icon_size=icon_size)
        if color is not None:
            apply_lucide_button_icon(button, icon_name, icon_size=icon_size, color=color)
    return button
```

</details>

## 🔧 Function `make_search_icon_label`

```python
def make_search_icon_label(*, icon_size: int = 14, box_size: int = 16, parent: QWidget | None = None) -> QLabel
```

Return a Lucide search glyph for placing beside a search field.

Prefer [`install_line_edit_search_chrome`](#-function-install_line_edit_search_chrome) for new search fields.

<details>
<summary>Code:</summary>

```python
def make_search_icon_label(
    *,
    icon_size: int = 14,
    box_size: int = 16,
    parent: QWidget | None = None,
) -> QLabel:
    label = QLabel(parent)
    label.setPixmap(create_lucide_icon("search", icon_size).pixmap(icon_size, icon_size))
    label.setFixedSize(box_size, box_size)
    label.setAlignment(Qt.AlignmentFlag.AlignCenter)
    return label
```

</details>

## 🔧 Function `neutral_lucide_color`

```python
def neutral_lucide_color() -> str
```

Return a chrome-neutral Lucide stroke for light or Fluent dark theme.

<details>
<summary>Code:</summary>

```python
def neutral_lucide_color() -> str:
    return LUCIDE_COLOR_LIGHT if _fluent_is_dark() else LUCIDE_COLOR_DARK
```

</details>

## 🔧 Function `order_dialog_button_box`

```python
def order_dialog_button_box(buttons: QDialogButtonBox) -> None
```

Force LTR footer order: dismissive → secondary → affirmative.

Platform `QDialogButtonBox` layouts (especially Windows) often put OK left of
Cancel. Reorder the existing layout widgets without `removeButton`, which
would drop standard-button identity (`button(Ok)` → `None`).

<details>
<summary>Code:</summary>

```python
def order_dialog_button_box(buttons: QDialogButtonBox) -> None:
    layout = buttons.layout()
    if not isinstance(layout, QBoxLayout):
        return
    entries: list[tuple[QDialogButtonBox.ButtonRole, QAbstractButton]] = [
        (buttons.buttonRole(button), button) for button in buttons.buttons()
    ]
    if len(entries) < _MIN_DIALOG_BUTTONS_TO_REORDER:
        return

    def sort_key(entry: tuple[QDialogButtonBox.ButtonRole, QAbstractButton]) -> tuple[int, str]:
        role, button = entry
        if role in _DIALOG_DISMISSIVE_ROLES:
            group = 0
        elif role in _DIALOG_AFFIRMATIVE_ROLES:
            group = 2
        else:
            group = 1
        return group, button.text().casefold()

    ordered_buttons = [button for _, button in sorted(entries, key=sort_key)]
    current_buttons = [
        item.widget()
        for item in (layout.itemAt(index) for index in range(layout.count()))
        if item is not None and isinstance(item.widget(), QAbstractButton)
    ]
    if current_buttons == ordered_buttons:
        return

    spacers: list[QLayoutItem] = []
    while layout.count():
        item = layout.takeAt(0)
        if item is None:
            continue
        if item.widget() is None and item.spacerItem() is not None:
            spacers.append(item)
    for button in ordered_buttons:
        layout.addWidget(button)
    for spacer in spacers:
        layout.addItem(spacer)
```

</details>

## 🔧 Function `set_action_text_with_lucide_icon`

```python
def set_action_text_with_lucide_icon(action: QAction, text: str, name: str | None = None, *, icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE) -> None
```

Set action text and a Lucide icon.

When `name` is omitted, a leading chrome emoji on `text` is mapped to Lucide
and stripped from the visible label.

<details>
<summary>Code:</summary>

```python
def set_action_text_with_lucide_icon(
    action: QAction,
    text: str,
    name: str | None = None,
    *,
    icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE,
) -> None:
    action.setText(text)
    if name:
        apply_lucide_action_icon(action, name, icon_size=icon_size)
        return
    apply_leading_chrome_icon(action, icon_size=icon_size)
```

</details>

## 🔧 Function `style_accept_button`

```python
def style_accept_button(button: QAbstractButton, *, icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE) -> None
```

Paint an accept action (OK / Apply / Save) with brand accent chrome.

<details>
<summary>Code:</summary>

```python
def style_accept_button(
    button: QAbstractButton,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    apply_button_stylesheet(button, ACCEPT_BUTTON_STYLE, icon_size=icon_size)
```

</details>

## 🔧 Function `style_cancel_button`

```python
def style_cancel_button(button: QAbstractButton, *, icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE) -> None
```

Paint cancel / close / copy / idle actions with shared secondary chrome.

<details>
<summary>Code:</summary>

```python
def style_cancel_button(
    button: QAbstractButton,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    button.setStyleSheet(CANCEL_BUTTON_STYLE)
    name = button.property(_LUCIDE_NAME_PROP)
    if isinstance(name, str) and name.strip():
        apply_lucide_button_icon(button, name, icon_size=icon_size)
```

</details>

## 🔧 Function `style_delete_button`

```python
def style_delete_button(button: QAbstractButton, *, icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE) -> None
```

Paint a delete/clear/remove action with the shared red chrome.

<details>
<summary>Code:</summary>

```python
def style_delete_button(
    button: QAbstractButton,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    apply_button_stylesheet(button, DELETE_BUTTON_STYLE, icon_size=icon_size)
```

</details>

## 🔧 Function `sync_button_icon_to_fill`

```python
def sync_button_icon_to_fill(button: QAbstractButton, *, icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE) -> None
```

Recolor the Lucide icon to match the button text on accent fills.

<details>
<summary>Code:</summary>

```python
def sync_button_icon_to_fill(
    button: QAbstractButton,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    name = button.property(_LUCIDE_NAME_PROP)
    if not isinstance(name, str) or not name.strip():
        return
    apply_lucide_button_icon(button, name, icon_size=icon_size)
```

</details>
