---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `qt_object_names.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `is_blank_or_internal_object_name`](#-function-is_blank_or_internal_object_name)
- [🔧 Function `line_edit_object_name_for_spinbox`](#-function-line_edit_object_name_for_spinbox)
- [🔧 Function `name_spinbox_line_edit`](#-function-name_spinbox_line_edit)
- [🔧 Function `name_spinbox_line_edits`](#-function-name_spinbox_line_edits)
- [🔧 Function `pascal_to_snake`](#-function-pascal_to_snake)

</details>

## 🔧 Function `is_blank_or_internal_object_name`

```python
def is_blank_or_internal_object_name(name: str | None) -> bool
```

Return whether `name` is missing or a Qt-internal placeholder.

<details>
<summary>Code:</summary>

```python
def is_blank_or_internal_object_name(name: str | None) -> bool:
    cleaned = (name or "").strip()
    return not cleaned or cleaned in QT_INTERNAL_OBJECT_NAMES
```

</details>

## 🔧 Function `line_edit_object_name_for_spinbox`

```python
def line_edit_object_name_for_spinbox(parent_object_name: str) -> str
```

Build `lineEdit_…` from a spin/date parent object name.

<details>
<summary>Code:</summary>

```python
def line_edit_object_name_for_spinbox(parent_object_name: str) -> str:
    parent = parent_object_name.strip()
    for prefix in _SPIN_PREFIXES:
        if parent.startswith(prefix):
            return f"lineEdit_{parent[len(prefix) :]}"
    if parent.startswith("lineEdit_"):
        return parent
    return f"lineEdit_{parent}"
```

</details>

## 🔧 Function `name_spinbox_line_edit`

```python
def name_spinbox_line_edit(box: QAbstractSpinBox) -> QLineEdit | None
```

Give the inner line edit a unique lowercase name derived from `box`.

<details>
<summary>Code:</summary>

```python
def name_spinbox_line_edit(box: QAbstractSpinBox) -> QLineEdit | None:
    line = box.lineEdit()
    if line is None:
        return None
    parent_name = box.objectName().strip()
    if is_blank_or_internal_object_name(parent_name):
        return line
    desired = line_edit_object_name_for_spinbox(parent_name)
    if line.objectName() != desired:
        line.setObjectName(desired)
    return line
```

</details>

## 🔧 Function `name_spinbox_line_edits`

```python
def name_spinbox_line_edits(root: QWidget) -> None
```

Name every spin/date line edit under `root` from its parent object name.

<details>
<summary>Code:</summary>

```python
def name_spinbox_line_edits(root: QWidget) -> None:
    for box in root.findChildren(QAbstractSpinBox):
        name_spinbox_line_edit(box)
```

</details>

## 🔧 Function `pascal_to_snake`

```python
def pascal_to_snake(name: str) -> str
```

Convert `FluentText` / `QPushButton` style names to `fluent_text`.

<details>
<summary>Code:</summary>

```python
def pascal_to_snake(name: str) -> str:
    cleaned = name.strip().replace("-", "_")
    if not cleaned:
        return "widget"
    if cleaned == cleaned.lower():
        return cleaned
    step = _PASCAL_RE1.sub(r"\1_\2", cleaned)
    return _PASCAL_RE2.sub(r"\1_\2", step).lower()
```

</details>
