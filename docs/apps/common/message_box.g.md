---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `message_box.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `add_copy_button`](#-function-add_copy_button)
- [🔧 Function `ask_retry`](#-function-ask_retry)
- [🔧 Function `clipboard_text_from_box`](#-function-clipboard_text_from_box)
- [🔧 Function `colorize_html_links`](#-function-colorize_html_links)
- [🔧 Function `critical`](#-function-critical)
- [🔧 Function `information`](#-function-information)
- [🔧 Function `information_scrollable`](#-function-information_scrollable)
- [🔧 Function `prepare_box`](#-function-prepare_box)
- [🔧 Function `question`](#-function-question)
- [🔧 Function `warning`](#-function-warning)

</details>

## 🔧 Function `add_copy_button`

```python
def add_copy_button(box: QMessageBox) -> QAbstractButton
```

Add a Copy button; on click, copy [`clipboard_text_from_box`](#-function-clipboard_text_from_box) to the clipboard.

<details>
<summary>Code:</summary>

```python
def add_copy_button(box: QMessageBox) -> QAbstractButton:
    copy_btn = box.addButton("Copy", QMessageBox.ButtonRole.ActionRole)
    copy_btn.clicked.disconnect()

    def _copy_box_text() -> None:
        QGuiApplication.clipboard().setText(clipboard_text_from_box(box))

    copy_btn.clicked.connect(_copy_box_text)
    return copy_btn
```

</details>

## 🔧 Function `ask_retry`

```python
def ask_retry(parent: QWidget | None, title: str, text: str, *, critical: bool = False) -> bool
```

Ask whether to resend a failed or cancelled AI request.

Args:

- `parent` (`QWidget | None`): Parent for modality.
- `title` (`str`): Dialog title.
- `text` (`str`): Explanation (error message or cancel note).
- [`critical`](#-function-critical) (`bool`): When `True`, use a critical icon. Defaults to `False`.

Returns:

- `bool`: `True` when the user chose Retry.

<details>
<summary>Code:</summary>

```python
def ask_retry(
    parent: QWidget | None,
    title: str,
    text: str,
    *,
    critical: bool = False,
) -> bool:
    box = QMessageBox(parent)
    box.setIcon(QMessageBox.Icon.Critical if critical else QMessageBox.Icon.Warning)
    box.setWindowTitle(title)
    box.setText(text)
    retry_button = box.addButton("Retry", QMessageBox.ButtonRole.AcceptRole)
    box.addButton("Close", QMessageBox.ButtonRole.RejectRole)
    box.setDefaultButton(retry_button)
    prepare_box(box)
    qt_modality.set_owner_window_modal(box)
    box.exec()
    return box.clickedButton() is retry_button
```

</details>

## 🔧 Function `clipboard_text_from_box`

```python
def clipboard_text_from_box(box: QMessageBox) -> str
```

Build plain text for the clipboard from the dialog fields.

<details>
<summary>Code:</summary>

```python
def clipboard_text_from_box(box: QMessageBox) -> str:
    custom = getattr(box, _CLIPBOARD_TEXT_ATTR, None)
    if isinstance(custom, str) and custom.strip():
        return custom

    parts: list[str] = []
    title = box.windowTitle().strip()
    if title:
        parts.append(title)
    body = box.text().strip()
    if body:
        parts.append(body)
    detail = box.detailedText().strip()
    if detail:
        parts.append(detail)
    return "\n\n".join(parts)
```

</details>

## 🔧 Function `colorize_html_links`

```python
def colorize_html_links(html: str, color: QColor | str) -> str
```

Return `html` with inline `style="color:…"` on every `<a>` tag.

Qt's rich-text engine ignores style sheets for anchors inside `QLabel` /
`QMessageBox`, so palette alone is not enough on Windows dark chrome.

<details>
<summary>Code:</summary>

```python
def colorize_html_links(html: str, color: QColor | str) -> str:
    hex_color = QColor(color).name(QColor.NameFormat.HexRgb)

    def _inject(match: re.Match[str]) -> str:
        attrs = match.group(1)
        cleaned = _ANCHOR_STYLE_RE.sub("", attrs)
        return f'<a{cleaned} style="color:{hex_color}">'

    return _ANCHOR_OPEN_RE.sub(_inject, html)
```

</details>

## 🔧 Function `critical`

```python
def critical(parent: QWidget | None, title: str, text: str) -> QMessageBox.StandardButton
```

Like `QMessageBox.critical` with a Copy button.

<details>
<summary>Code:</summary>

```python
def critical(parent: QWidget | None, title: str, text: str) -> QMessageBox.StandardButton:
    box = QMessageBox(parent)
    box.setIcon(QMessageBox.Icon.Critical)
    box.setWindowTitle(title)
    box.setText(text)
    box.setStandardButtons(QMessageBox.StandardButton.Ok)
    prepare_box(box)
    return _exec_box(box)
```

</details>

## 🔧 Function `information`

```python
def information(parent: QWidget | None, title: str, text: str, *, stylesheet: str | None = None, rich_text: bool = False, clipboard_text: str | None = None) -> QMessageBox.StandardButton
```

Like `QMessageBox.information` with a Copy button.

Args:

- `rich_text` (`bool`): When `True`, interpret `text` as HTML rich text
  (so links are clickable). Defaults to `False`.
- `clipboard_text` (`str | None`): Plain text for the Copy button when
  `text` is HTML. Defaults to `None` (copy from dialog fields).

<details>
<summary>Code:</summary>

```python
def information(
    parent: QWidget | None,
    title: str,
    text: str,
    *,
    stylesheet: str | None = None,
    rich_text: bool = False,
    clipboard_text: str | None = None,
) -> QMessageBox.StandardButton:
    box = QMessageBox(parent)
    box.setIcon(QMessageBox.Icon.Information)
    box.setWindowTitle(title)
    if rich_text:
        box.setTextFormat(Qt.TextFormat.RichText)
        if is_fluent_themed(parent):
            palette = palette_for(parent)
            text = colorize_html_links(text, mix(palette.window_bg, palette.accent_text))
    box.setText(text)
    box.setStandardButtons(QMessageBox.StandardButton.Ok)
    if stylesheet:
        box.setStyleSheet(stylesheet)
    if clipboard_text is not None:
        setattr(box, _CLIPBOARD_TEXT_ATTR, clipboard_text)
    prepare_box(box)
    return _exec_box(box)
```

</details>

## 🔧 Function `information_scrollable`

```python
def information_scrollable(parent: QWidget | None, title: str, text: str, *, clipboard_text: str | None = None) -> None
```

Show a long plain-text result in a screen-bounded scrollable dialog.

Use this instead of [`information`](#-function-information) when the body can grow taller than the
display (export reports, multi-line sync logs). Close and Escape always
dismiss the dialog; Copy puts `clipboard_text` or `text` on the clipboard.

<details>
<summary>Code:</summary>

```python
def information_scrollable(
    parent: QWidget | None,
    title: str,
    text: str,
    *,
    clipboard_text: str | None = None,
) -> None:
    dialog = QDialog(parent)
    dialog.setWindowTitle(title)
    qt_modality.set_owner_window_modal(dialog)
    layout = QVBoxLayout(dialog)
    editor = QPlainTextEdit(dialog)
    editor.setReadOnly(True)
    editor.setPlainText(text)
    editor.setLineWrapMode(QPlainTextEdit.LineWrapMode.NoWrap)
    layout.addWidget(editor, stretch=1)

    buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, dialog)
    copy_btn = buttons.addButton("Copy", QDialogButtonBox.ButtonRole.ActionRole)
    payload = clipboard_text if clipboard_text is not None else text

    def _copy() -> None:
        QGuiApplication.clipboard().setText(payload)

    copy_btn.clicked.connect(_copy)
    buttons.rejected.connect(dialog.reject)
    layout.addWidget(buttons)
    apply_lucide_dialog_buttons(buttons)

    screen = dialog.screen()
    if screen is None:
        screen = QGuiApplication.primaryScreen()
    if screen is not None:
        avail = screen.availableGeometry()
        width = min(720, max(480, avail.width() * 2 // 3))
        height = min(560, max(320, avail.height() * 2 // 3))
        dialog.resize(width, height)
        frame = dialog.frameGeometry()
        frame.moveCenter(avail.center())
        dialog.move(frame.topLeft())
    else:
        dialog.resize(640, 480)
    dialog.exec()
```

</details>

## 🔧 Function `prepare_box`

```python
def prepare_box(box: QMessageBox) -> None
```

Ensure `box` has a Copy button and matching accept / delete / idle chrome.

<details>
<summary>Code:</summary>

```python
def prepare_box(box: QMessageBox) -> None:
    if not getattr(box, _COPY_BUTTON_ATTR, False):
        add_copy_button(box)
        setattr(box, _COPY_BUTTON_ATTR, True)
    if is_fluent_themed(box):
        bind_theme(box, lambda: _style_fluent_box(box))
        _style_fluent_box(box)
        return
    for button in box.buttons():
        role = box.buttonRole(button)
        if role in _PRIMARY_ROLES:
            style_accept_button(button)
        elif role == QMessageBox.ButtonRole.DestructiveRole:
            style_delete_button(button)
        else:
            style_cancel_button(button)
```

</details>

## 🔧 Function `question`

```python
def question(parent: QWidget | None, title: str, text: str, buttons: QMessageBox.StandardButton, default_button: QMessageBox.StandardButton) -> QMessageBox.StandardButton
```

Like `QMessageBox.question` with a Copy button.

<details>
<summary>Code:</summary>

```python
def question(
    parent: QWidget | None,
    title: str,
    text: str,
    buttons: QMessageBox.StandardButton,
    default_button: QMessageBox.StandardButton,
) -> QMessageBox.StandardButton:
    box = QMessageBox(parent)
    box.setIcon(QMessageBox.Icon.Question)
    box.setWindowTitle(title)
    box.setText(text)
    box.setStandardButtons(buttons)
    box.setDefaultButton(default_button)
    prepare_box(box)
    return _exec_box(box)
```

</details>

## 🔧 Function `warning`

```python
def warning(parent: QWidget | None, title: str, text: str) -> QMessageBox.StandardButton
```

Like `QMessageBox.warning` with a Copy button.

<details>
<summary>Code:</summary>

```python
def warning(parent: QWidget | None, title: str, text: str) -> QMessageBox.StandardButton:
    box = QMessageBox(parent)
    box.setIcon(QMessageBox.Icon.Warning)
    box.setWindowTitle(title)
    box.setText(text)
    box.setStandardButtons(QMessageBox.StandardButton.Ok)
    prepare_box(box)
    return _exec_box(box)
```

</details>
