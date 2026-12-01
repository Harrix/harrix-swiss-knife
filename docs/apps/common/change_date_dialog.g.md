---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `change_date_dialog.py`

## 🔧 Function `prompt_change_date`

```python
def prompt_change_date(parent: QWidget | None, *, title: str, prompt: str, initial_date: QDate | str | None = None, fallback_date: QDate | None = None) -> str | None
```

Ask for a date with the same SoftCalendar UI as Finance Change date.

Args:

- `parent` (`QWidget | None`): Dialog parent.
- `title` (`str`): Window title (e.g. `Change date`).
- `prompt` (`str`): Label above the date field.
- `initial_date` (`QDate | str | None`): Preferred starting date (`yyyy-MM-dd` or `QDate`).
- `fallback_date` (`QDate | None`): Used when `initial_date` is missing/invalid.
  Defaults to today.

Returns:

- `str | None`: Selected date as `yyyy-MM-dd`, or `None` if cancelled.

<details>
<summary>Code:</summary>

```python
def prompt_change_date(
    parent: QWidget | None,
    *,
    title: str,
    prompt: str,
    initial_date: QDate | str | None = None,
    fallback_date: QDate | None = None,
) -> str | None:
    default_date = fallback_date if fallback_date is not None and fallback_date.isValid() else QDate.currentDate()
    parsed = _parse_initial_date(initial_date)
    if parsed is not None:
        default_date = parsed

    dialog = QDialog(parent)
    dialog.setWindowTitle(title)
    dialog_layout = QVBoxLayout(dialog)
    dialog_layout.addWidget(QLabel(prompt, dialog))

    date_edit = QDateEdit(dialog)
    date_edit.setCalendarPopup(False)
    date_edit.setDisplayFormat("yyyy-MM-dd")
    date_edit.setDate(default_date)
    dialog_layout.addWidget(date_edit)

    calendar = SoftCalendarWidget(dialog)
    calendar.setSelectedDate(default_date)
    calendar.setCurrentPage(default_date.year(), default_date.month())
    calendar.activated.connect(dialog.accept)
    dialog_layout.addWidget(calendar, alignment=Qt.AlignmentFlag.AlignHCenter)

    def sync_calendar_from_edit(qdate: QDate) -> None:
        if not qdate.isValid():
            return
        calendar.blockSignals(True)  # noqa: FBT003
        calendar.setSelectedDate(qdate)
        calendar.setCurrentPage(qdate.year(), qdate.month())
        calendar.blockSignals(False)  # noqa: FBT003

    def sync_edit_from_calendar() -> None:
        qdate = calendar.selectedDate()
        if not qdate.isValid() or qdate == date_edit.date():
            return
        date_edit.blockSignals(True)  # noqa: FBT003
        date_edit.setDate(qdate)
        date_edit.blockSignals(False)  # noqa: FBT003

    date_edit.dateChanged.connect(sync_calendar_from_edit)
    calendar.selectionChanged.connect(sync_edit_from_calendar)

    buttons = QDialogButtonBox(
        QDialogButtonBox.StandardButton.Ok | QDialogButtonBox.StandardButton.Cancel,
        parent=dialog,
    )
    apply_lucide_dialog_buttons(buttons)
    buttons.accepted.connect(dialog.accept)
    buttons.rejected.connect(dialog.reject)
    dialog_layout.addWidget(buttons)

    if dialog.exec() != QDialog.DialogCode.Accepted:
        return None
    return date_edit.date().toString("yyyy-MM-dd")
```

</details>
