"""Helpers for stable, meaningful Qt `objectName` values."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING

from PySide6.QtWidgets import QAbstractSpinBox, QLineEdit

if TYPE_CHECKING:
    from PySide6.QtWidgets import QWidget

# Qt assigns these to internal chrome; treat them as unnamed for our naming.
QT_INTERNAL_OBJECT_NAMES = frozenset(
    {
        "qt_spinbox_lineedit",
        "qt_scrollarea_viewport",
        "qt_scrollarea_hcontainer",
        "qt_scrollarea_vcontainer",
        "qt_toolbar_ext_button",
    }
)

_PASCAL_RE1 = re.compile(r"([A-Z]+)([A-Z][a-z])")
_PASCAL_RE2 = re.compile(r"([a-z0-9])([A-Z])")
_SPIN_PREFIXES = (
    "spinBox_",
    "doubleSpinBox_",
    "dateEdit_",
    "timeEdit_",
    "dateTimeEdit_",
)


def is_blank_or_internal_object_name(name: str | None) -> bool:
    """Return whether `name` is missing or a Qt-internal placeholder."""
    cleaned = (name or "").strip()
    return not cleaned or cleaned in QT_INTERNAL_OBJECT_NAMES


def line_edit_object_name_for_spinbox(parent_object_name: str) -> str:
    """Build `lineEdit_…` from a spin/date parent object name."""
    parent = parent_object_name.strip()
    for prefix in _SPIN_PREFIXES:
        if parent.startswith(prefix):
            return f"lineEdit_{parent[len(prefix) :]}"
    if parent.startswith("lineEdit_"):
        return parent
    return f"lineEdit_{parent}"


def name_spinbox_line_edit(box: QAbstractSpinBox) -> QLineEdit | None:
    """Give the inner line edit a unique lowercase name derived from `box`."""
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


def name_spinbox_line_edits(root: QWidget) -> None:
    """Name every spin/date line edit under `root` from its parent object name."""
    for box in root.findChildren(QAbstractSpinBox):
        name_spinbox_line_edit(box)


def pascal_to_snake(name: str) -> str:
    """Convert `FluentText` / `QPushButton` style names to `fluent_text`."""
    cleaned = name.strip().replace("-", "_")
    if not cleaned:
        return "widget"
    if cleaned == cleaned.lower():
        return cleaned
    step = _PASCAL_RE1.sub(r"\1_\2", cleaned)
    return _PASCAL_RE2.sub(r"\1_\2", step).lower()
