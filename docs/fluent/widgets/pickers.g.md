---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `pickers.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `FluentCalendar`](#%EF%B8%8F-class-fluentcalendar)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
- [🏛️ Class `FluentCalendarPicker`](#%EF%B8%8F-class-fluentcalendarpicker)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-1)
  - [⚙️ Method `date`](#%EF%B8%8F-method-date)
  - [⚙️ Method `open_popup`](#%EF%B8%8F-method-open_popup)
  - [⚙️ Method `set_date`](#%EF%B8%8F-method-set_date)
- [🏛️ Class `FluentDatePicker`](#%EF%B8%8F-class-fluentdatepicker)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-2)
  - [⚙️ Method `date`](#%EF%B8%8F-method-date-1)
  - [⚙️ Method `format_values`](#%EF%B8%8F-method-format_values)
  - [⚙️ Method `set_date`](#%EF%B8%8F-method-set_date-1)
- [🏛️ Class `FluentEmojiPicker`](#%EF%B8%8F-class-fluentemojipicker)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-3)
- [🏛️ Class `FluentTimePicker`](#%EF%B8%8F-class-fluenttimepicker)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-4)
  - [⚙️ Method `set_time`](#%EF%B8%8F-method-set_time)
  - [⚙️ Method `time`](#%EF%B8%8F-method-time)

</details>

## 🏛️ Class `FluentCalendar`

```python
class FluentCalendar(SoftCalendarWidget)
```

SoftCalendar chrome as the Fluent gallery and calendar-picker baseline.

<details>
<summary>Code:</summary>

```python
class FluentCalendar(SoftCalendarWidget):

    def __init__(
        self,
        parent: QWidget | None = None,
        *,
        first_day_of_week: Qt.DayOfWeek = Qt.DayOfWeek.Monday,
    ) -> None:
        """Create a SoftCalendar-based Fluent calendar."""
        super().__init__(parent, first_day_of_week=first_day_of_week)
        self.setObjectName("fluent_calendar")
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None, *, first_day_of_week: Qt.DayOfWeek = Qt.DayOfWeek.Monday) -> None
```

Create a SoftCalendar-based Fluent calendar.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None = None,
        *,
        first_day_of_week: Qt.DayOfWeek = Qt.DayOfWeek.Monday,
    ) -> None:
        super().__init__(parent, first_day_of_week=first_day_of_week)
        self.setObjectName("fluent_calendar")
```

</details>

## 🏛️ Class `FluentCalendarPicker`

```python
class FluentCalendarPicker(FluentPushButton)
```

Button that shows the chosen date and opens a [`FluentCalendar`](#%EF%B8%8F-class-fluentcalendar) flyout.

<details>
<summary>Code:</summary>

```python
class FluentCalendarPicker(FluentPushButton):

    date_changed = Signal(QDate)

    def __init__(
        self,
        parent: QWidget | None = None,
        *,
        date: QDate | None = None,
        placeholder: str = "Pick a date",
        display_format: str = "yyyy-MM-dd",
    ) -> None:
        """Create a calendar picker (`date=None` shows the placeholder)."""
        super().__init__(placeholder, parent, icon="calendar")
        self._date = date
        self._placeholder = placeholder
        self._format = display_format
        self._popup = QFrame(
            self, Qt.WindowType.Popup | Qt.WindowType.FramelessWindowHint | Qt.WindowType.NoDropShadowWindowHint
        )
        self._popup.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground, on=True)
        layout = QVBoxLayout(self._popup)
        layout.setContentsMargins(0, 0, 0, 0)
        self.calendar = FluentCalendar(self._popup)
        layout.addWidget(self.calendar)
        self.calendar.clicked.connect(self._on_pick)
        # SoftCalendar footer presets emit activated (Yesterday / Today / ±1 day).
        self.calendar.activated.connect(self._on_pick)
        self.clicked.connect(self.open_popup)
        self._sync_text()

    def date(self) -> QDate | None:
        """Return the chosen date (or `None`)."""
        return self._date

    def open_popup(self) -> None:
        """Show the calendar below the button."""
        if self._date is not None:
            self.calendar.setSelectedDate(self._date)
            self.calendar.setCurrentPage(self._date.year(), self._date.month())
        self._popup.adjustSize()
        self._popup.move(self.mapToGlobal(QPoint(0, self.height() + SPACE_XS)))
        self._popup.show()

    def set_date(self, date: QDate | None) -> None:
        """Set the chosen date."""
        self._date = date
        self._sync_text()

    def _on_pick(self, date: QDate) -> None:
        self._date = date
        was_visible = self._popup.isVisible()
        self._popup.hide()
        self._sync_text()
        # clicked + activated can both fire on double-click; emit once per close.
        if was_visible:
            self.date_changed.emit(date)

    def _sync_text(self) -> None:
        self.setText(self._date.toString(self._format) if self._date is not None else self._placeholder)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None, *, date: QDate | None = None, placeholder: str = 'Pick a date', display_format: str = 'yyyy-MM-dd') -> None
```

Create a calendar picker (`date=None` shows the placeholder).

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None = None,
        *,
        date: QDate | None = None,
        placeholder: str = "Pick a date",
        display_format: str = "yyyy-MM-dd",
    ) -> None:
        super().__init__(placeholder, parent, icon="calendar")
        self._date = date
        self._placeholder = placeholder
        self._format = display_format
        self._popup = QFrame(
            self, Qt.WindowType.Popup | Qt.WindowType.FramelessWindowHint | Qt.WindowType.NoDropShadowWindowHint
        )
        self._popup.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground, on=True)
        layout = QVBoxLayout(self._popup)
        layout.setContentsMargins(0, 0, 0, 0)
        self.calendar = FluentCalendar(self._popup)
        layout.addWidget(self.calendar)
        self.calendar.clicked.connect(self._on_pick)
        # SoftCalendar footer presets emit activated (Yesterday / Today / ±1 day).
        self.calendar.activated.connect(self._on_pick)
        self.clicked.connect(self.open_popup)
        self._sync_text()
```

</details>

### ⚙️ Method `date`

```python
def date(self) -> QDate | None
```

Return the chosen date (or `None`).

<details>
<summary>Code:</summary>

```python
def date(self) -> QDate | None:
        return self._date
```

</details>

### ⚙️ Method `open_popup`

```python
def open_popup(self) -> None
```

Show the calendar below the button.

<details>
<summary>Code:</summary>

```python
def open_popup(self) -> None:
        if self._date is not None:
            self.calendar.setSelectedDate(self._date)
            self.calendar.setCurrentPage(self._date.year(), self._date.month())
        self._popup.adjustSize()
        self._popup.move(self.mapToGlobal(QPoint(0, self.height() + SPACE_XS)))
        self._popup.show()
```

</details>

### ⚙️ Method `set_date`

```python
def set_date(self, date: QDate | None) -> None
```

Set the chosen date.

<details>
<summary>Code:</summary>

```python
def set_date(self, date: QDate | None) -> None:
        self._date = date
        self._sync_text()
```

</details>

## 🏛️ Class `FluentDatePicker`

```python
class FluentDatePicker(FluentRollerPicker)
```

Day, month, and year rollers.

<details>
<summary>Code:</summary>

```python
class FluentDatePicker(FluentRollerPicker):

    date_changed = Signal(QDate)

    def __init__(self, parent: QWidget | None = None, *, date: QDate | None = None, years: range | None = None) -> None:
        """Create a date picker."""
        today = QDate.currentDate()
        self._years = years or range(today.year() - 100, today.year() + 11)
        days = [f"{day:02d}" for day in range(1, 32)]
        months = [QDate(2000, month, 1).toString("MMMM") for month in range(1, 13)]
        super().__init__(parent, columns=(days, months, [str(year) for year in self._years]), placeholder="Pick a date")
        self.rollers[1].setFixedWidth(_ROLLER_WIDTH * 2)
        self.accepted.connect(self._emit_date)
        self.set_date(date or today)

    def date(self) -> QDate | None:
        """Return the accepted date (clamped to the month length)."""
        if not self._values:
            return None
        year = int(self._values[2])
        month = self.rollers[1].current_index() + 1
        day = min(int(self._values[0]), QDate(year, month, 1).daysInMonth())
        return QDate(year, month, day)

    def format_values(self, values: list[str]) -> str:
        """Show the accepted date as ISO text."""
        self._values = values
        current = self.date()
        return current.toString("yyyy-MM-dd") if current is not None else ""

    def set_date(self, date: QDate) -> None:
        """Select `date`."""
        self.rollers[0].set_current(date.day() - 1)
        self.rollers[1].set_current(date.month() - 1)
        if date.year() in self._years:
            self.rollers[2].set_current(date.year() - self._years.start)
        self._values = [roller.current_text() for roller in self.rollers]
        current = self.date()
        if current is not None:
            self.setText(current.toString("yyyy-MM-dd"))

    def _emit_date(self, _values: list) -> None:
        current = self.date()
        if current is not None:
            self.date_changed.emit(current)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None, *, date: QDate | None = None, years: range | None = None) -> None
```

Create a date picker.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QWidget | None = None, *, date: QDate | None = None, years: range | None = None) -> None:
        today = QDate.currentDate()
        self._years = years or range(today.year() - 100, today.year() + 11)
        days = [f"{day:02d}" for day in range(1, 32)]
        months = [QDate(2000, month, 1).toString("MMMM") for month in range(1, 13)]
        super().__init__(parent, columns=(days, months, [str(year) for year in self._years]), placeholder="Pick a date")
        self.rollers[1].setFixedWidth(_ROLLER_WIDTH * 2)
        self.accepted.connect(self._emit_date)
        self.set_date(date or today)
```

</details>

### ⚙️ Method `date`

```python
def date(self) -> QDate | None
```

Return the accepted date (clamped to the month length).

<details>
<summary>Code:</summary>

```python
def date(self) -> QDate | None:
        if not self._values:
            return None
        year = int(self._values[2])
        month = self.rollers[1].current_index() + 1
        day = min(int(self._values[0]), QDate(year, month, 1).daysInMonth())
        return QDate(year, month, day)
```

</details>

### ⚙️ Method `format_values`

```python
def format_values(self, values: list[str]) -> str
```

Show the accepted date as ISO text.

<details>
<summary>Code:</summary>

```python
def format_values(self, values: list[str]) -> str:
        self._values = values
        current = self.date()
        return current.toString("yyyy-MM-dd") if current is not None else ""
```

</details>

### ⚙️ Method `set_date`

```python
def set_date(self, date: QDate) -> None
```

Select `date`.

<details>
<summary>Code:</summary>

```python
def set_date(self, date: QDate) -> None:
        self.rollers[0].set_current(date.day() - 1)
        self.rollers[1].set_current(date.month() - 1)
        if date.year() in self._years:
            self.rollers[2].set_current(date.year() - self._years.start)
        self._values = [roller.current_text() for roller in self.rollers]
        current = self.date()
        if current is not None:
            self.setText(current.toString("yyyy-MM-dd"))
```

</details>

## 🏛️ Class `FluentEmojiPicker`

```python
class FluentEmojiPicker(FluentPushButton)
```

Button that opens a compact emoji grid; emits the chosen glyph.

<details>
<summary>Code:</summary>

```python
class FluentEmojiPicker(FluentPushButton):

    emoji_selected = Signal(str)

    def __init__(
        self,
        parent: QWidget | None = None,
        *,
        emojis: list[str] | None = None,
        placeholder: str = "Emoji",
    ) -> None:
        """Create an emoji picker button."""
        super().__init__(placeholder, parent, icon="smile")
        self._emojis = list(emojis) if emojis is not None else list(_EMOJI_DEFAULT)
        self._popup = QFrame(
            self,
            Qt.WindowType.Popup | Qt.WindowType.FramelessWindowHint | Qt.WindowType.NoDropShadowWindowHint,
        )
        self._popup.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground, on=True)
        self._popup.setObjectName("fluent_emoji_popup")
        outer = QVBoxLayout(self._popup)
        outer.setContentsMargins(SPACE_XS, SPACE_XS, SPACE_XS, SPACE_XS)
        host = QWidget(self._popup)
        self._flow = FlowLayout(host, margin=SPACE_S, h_spacing=SPACE_XS, v_spacing=SPACE_XS)
        outer.addWidget(host)
        for glyph in self._emojis:
            cell = QToolButton(host)
            cell.setText(glyph)
            cell.setFixedSize(_EMOJI_CELL, _EMOJI_CELL)
            cell.setAutoRaise(True)
            cell.setCursor(Qt.CursorShape.PointingHandCursor)
            cell.clicked.connect(lambda _checked=False, value=glyph: self._pick(value))
            self._flow.addWidget(cell)
        self.clicked.connect(self._open)
        bind_theme(self, self._refresh_popup)

    def _open(self) -> None:
        self._refresh_popup()
        self._popup.adjustSize()
        self._popup.setFixedWidth(8 * _EMOJI_CELL + 2 * SPACE_M)
        origin = self.mapToGlobal(QPoint(0, self.height()))
        self._popup.move(origin)
        self._popup.show()

    def _pick(self, glyph: str) -> None:
        self._icon_name = ""
        self.setIcon(QIcon())
        self.setText(glyph)
        self.emoji_selected.emit(glyph)
        self._popup.hide()

    def _refresh_popup(self) -> None:
        palette = palette_for(self)
        self._popup.setStyleSheet(
            f"""
QFrame#fluent_emoji_popup {{
    background: {css(palette.popup_bg)};
    border: 1px solid {css(palette.popup_stroke)};
    border-radius: {RADIUS_OVERLAY}px;
}}
{subtle_button_qss(palette, "QToolButton")}
""",
        )
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None, *, emojis: list[str] | None = None, placeholder: str = 'Emoji') -> None
```

Create an emoji picker button.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None = None,
        *,
        emojis: list[str] | None = None,
        placeholder: str = "Emoji",
    ) -> None:
        super().__init__(placeholder, parent, icon="smile")
        self._emojis = list(emojis) if emojis is not None else list(_EMOJI_DEFAULT)
        self._popup = QFrame(
            self,
            Qt.WindowType.Popup | Qt.WindowType.FramelessWindowHint | Qt.WindowType.NoDropShadowWindowHint,
        )
        self._popup.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground, on=True)
        self._popup.setObjectName("fluent_emoji_popup")
        outer = QVBoxLayout(self._popup)
        outer.setContentsMargins(SPACE_XS, SPACE_XS, SPACE_XS, SPACE_XS)
        host = QWidget(self._popup)
        self._flow = FlowLayout(host, margin=SPACE_S, h_spacing=SPACE_XS, v_spacing=SPACE_XS)
        outer.addWidget(host)
        for glyph in self._emojis:
            cell = QToolButton(host)
            cell.setText(glyph)
            cell.setFixedSize(_EMOJI_CELL, _EMOJI_CELL)
            cell.setAutoRaise(True)
            cell.setCursor(Qt.CursorShape.PointingHandCursor)
            cell.clicked.connect(lambda _checked=False, value=glyph: self._pick(value))
            self._flow.addWidget(cell)
        self.clicked.connect(self._open)
        bind_theme(self, self._refresh_popup)
```

</details>

## 🏛️ Class `FluentTimePicker`

```python
class FluentTimePicker(FluentRollerPicker)
```

Hour and minute rollers (24-hour).

<details>
<summary>Code:</summary>

```python
class FluentTimePicker(FluentRollerPicker):

    time_changed = Signal(QTime)

    def __init__(self, parent: QWidget | None = None, *, time: QTime | None = None, minute_step: int = 1) -> None:
        """Create a time picker."""
        hours = [f"{hour:02d}" for hour in range(_HOURS)]
        minutes = [f"{minute:02d}" for minute in range(0, _MINUTES, max(1, minute_step))]
        super().__init__(parent, columns=(hours, minutes), placeholder="Pick a time")
        self._separator = ":"
        self._minute_step = max(1, minute_step)
        self.setMinimumWidth(CONTROL_HEIGHT * 4)
        self.accepted.connect(self._emit_time)
        if time is not None:
            self.set_time(time)

    def set_time(self, time: QTime) -> None:
        """Select `time`."""
        self.rollers[0].set_current(time.hour())
        self.rollers[1].set_current(time.minute() // self._minute_step)
        self._values = [self.rollers[0].current_text(), self.rollers[1].current_text()]
        self.setText(self.format_values(self._values))

    def time(self) -> QTime | None:
        """Return the accepted time (or `None`)."""
        if not self._values:
            return None
        return QTime(int(self._values[0]), int(self._values[1]))

    def _emit_time(self, _values: list) -> None:
        current = self.time()
        if current is not None:
            self.time_changed.emit(current)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None, *, time: QTime | None = None, minute_step: int = 1) -> None
```

Create a time picker.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QWidget | None = None, *, time: QTime | None = None, minute_step: int = 1) -> None:
        hours = [f"{hour:02d}" for hour in range(_HOURS)]
        minutes = [f"{minute:02d}" for minute in range(0, _MINUTES, max(1, minute_step))]
        super().__init__(parent, columns=(hours, minutes), placeholder="Pick a time")
        self._separator = ":"
        self._minute_step = max(1, minute_step)
        self.setMinimumWidth(CONTROL_HEIGHT * 4)
        self.accepted.connect(self._emit_time)
        if time is not None:
            self.set_time(time)
```

</details>

### ⚙️ Method `set_time`

```python
def set_time(self, time: QTime) -> None
```

Select [`time`](#%EF%B8%8F-method-time).

<details>
<summary>Code:</summary>

```python
def set_time(self, time: QTime) -> None:
        self.rollers[0].set_current(time.hour())
        self.rollers[1].set_current(time.minute() // self._minute_step)
        self._values = [self.rollers[0].current_text(), self.rollers[1].current_text()]
        self.setText(self.format_values(self._values))
```

</details>

### ⚙️ Method `time`

```python
def time(self) -> QTime | None
```

Return the accepted time (or `None`).

<details>
<summary>Code:</summary>

```python
def time(self) -> QTime | None:
        if not self._values:
            return None
        return QTime(int(self._values[0]), int(self._values[1]))
```

</details>
