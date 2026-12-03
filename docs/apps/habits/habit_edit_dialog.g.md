---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `habit_edit_dialog.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `HabitEditDialog`](#%EF%B8%8F-class-habiteditdialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `accept`](#%EF%B8%8F-method-accept)
  - [⚙️ Method `habit_emoji`](#%EF%B8%8F-method-habit_emoji)
  - [⚙️ Method `habit_icon_lucide`](#%EF%B8%8F-method-habit_icon_lucide)
  - [⚙️ Method `habit_is_archived`](#%EF%B8%8F-method-habit_is_archived)
  - [⚙️ Method `habit_is_bool`](#%EF%B8%8F-method-habit_is_bool)
  - [⚙️ Method `habit_name`](#%EF%B8%8F-method-habit_name)

</details>

## 🏛️ Class `HabitEditDialog`

```python
class HabitEditDialog(QDialog)
```

Create or edit habit name, boolean flag, archive, emoji, and Lucide icon.

<details>
<summary>Code:</summary>

```python
class HabitEditDialog(QDialog):

    def __init__(
        self,
        parent: QWidget | None = None,
        *,
        title: str = "Add Habit",
        name: str = "",
        is_bool: bool = True,
        is_archived: bool = False,
        emoji: str = "",
        icon_lucide: str = "",
        habit_id: int | None = None,
        app_config: dict[str, Any] | None = None,
    ) -> None:
        """Initialize the habit edit dialog.

        Args:

        - `parent` (`QWidget | None`): Parent widget. Defaults to `None`.
        - `title` (`str`): Window title. Defaults to `"Add Habit"`.
        - `name` (`str`): Initial habit name. Defaults to `""`.
        - `is_bool` (`bool`): Initial boolean habit flag. Defaults to `True`.
        - `is_archived` (`bool`): Initial archived flag. Defaults to `False`.
        - `emoji` (`str`): Initial emoji. Defaults to `""`.
        - `icon_lucide` (`str`): Initial Lucide icon ID. Defaults to `""`.
        - `habit_id` (`int | None`): Habit ID used for emoji fallback. Defaults to `None`.
        - `app_config` (`dict[str, Any] | None`): App config for AI suggestions.
          Defaults to `None` (load `config.json`).

        """
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self.setObjectName("habit_edit_dialog")
        self.setWindowTitle(title)
        self.setMinimumWidth(440)
        self._habit_id = habit_id
        self._emoji = normalize_habit_emoji(emoji, habit_id=habit_id)
        self._app_config = app_config if app_config is not None else h.dev.config_load(get_config_path_str())
        self._bothub_state = BothubRequestState()
        self._ai_request_in_progress = False

        root = QVBoxLayout(self)
        form = QFormLayout()

        self._name_edit = QLineEdit(name)
        self._name_edit.setObjectName("lineEdit_habit_name")
        self._name_edit.setPlaceholderText("Habit name")
        self._name_edit.textChanged.connect(self._update_ai_emoji_button)
        form.addRow("Name:", self._name_edit)

        self._is_bool_checkbox = QCheckBox("Boolean (done / not done)")
        self._is_bool_checkbox.setObjectName("checkBox_habit_is_bool")
        self._is_bool_checkbox.setChecked(is_bool)
        form.addRow("", self._is_bool_checkbox)

        emoji_row = QHBoxLayout()
        self._emoji_preview = QPushButton(self._emoji)
        self._emoji_preview.setObjectName("pushButton_habit_emoji_preview")
        self._emoji_preview.setFixedSize(44, 44)
        self._emoji_preview.setCursor(Qt.CursorShape.PointingHandCursor)
        self._emoji_preview.setStyleSheet("QPushButton { font-size: 22px; }")
        self._emoji_preview.setToolTip("Choose emoji")
        self._emoji_preview.clicked.connect(self._choose_emoji)
        choose_button = QPushButton("Choose…")
        choose_button.setObjectName("pushButton_habit_emoji_choose")
        choose_button.clicked.connect(self._choose_emoji)
        self._ai_emoji_button = make_ai_lucide_push_button("")
        self._ai_emoji_button.setObjectName("pushButton_habit_emoji_ai")
        self._ai_emoji_button.setToolTip("Suggest emoji with AI")
        self._ai_emoji_button.setFixedWidth(36)
        self._ai_emoji_button.clicked.connect(self._suggest_emoji_with_ai)
        emoji_row.addWidget(self._emoji_preview)
        emoji_row.addWidget(choose_button)
        emoji_row.addWidget(self._ai_emoji_button)
        emoji_row.addStretch(1)
        form.addRow("Emoji:", emoji_row)

        self._lucide_row = LucideChoiceRow(
            self,
            current_name=normalize_habit_lucide_name(icon_lucide),
            presets=HABIT_LUCIDE_PRESETS,
            allow_empty=True,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
            suggest_query_provider=self.habit_name,
        )
        self._lucide_row.setObjectName("lucide_choice_habit")
        form.addRow("Lucide:", self._lucide_row)

        self._is_archived_checkbox = QCheckBox("Archived")
        self._is_archived_checkbox.setObjectName("checkBox_habit_is_archived")
        self._is_archived_checkbox.setToolTip("Hide this habit from the active list")
        self._is_archived_checkbox.setChecked(is_archived)
        form.addRow("", self._is_archived_checkbox)

        root.addLayout(form)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Ok | QDialogButtonBox.StandardButton.Cancel)
        buttons.setObjectName("buttonBox_habit_edit")
        apply_lucide_dialog_buttons(buttons)
        buttons.accepted.connect(self.accept)
        buttons.rejected.connect(self.reject)
        root.addWidget(buttons)
        self._update_ai_emoji_button()

    def accept(self) -> None:
        """Validate required fields before accepting."""
        if not self._name_edit.text().strip():
            message_box.warning(self, "Validation Error", "Habit name cannot be empty")
            return
        super().accept()

    def habit_emoji(self) -> str:
        """Return the selected emoji."""
        return normalize_habit_emoji(self._emoji, habit_id=self._habit_id)

    def habit_icon_lucide(self) -> str:
        """Return the selected Lucide icon ID (empty when Auto / cleared)."""
        return normalize_habit_lucide_name(self._lucide_row.lucide_name())

    def habit_is_archived(self) -> bool:
        """Return whether the habit is archived."""
        return self._is_archived_checkbox.isChecked()

    def habit_is_bool(self) -> bool:
        """Return whether the habit is boolean."""
        return self._is_bool_checkbox.isChecked()

    def habit_name(self) -> str:
        """Return the trimmed habit name with the first letter capitalized."""
        return capitalize_habit_name(self._name_edit.text())

    def _apply_suggested_emoji(self, emoji: str) -> None:
        self._emoji = normalize_habit_emoji(emoji, habit_id=self._habit_id)
        self._emoji_preview.setText(self._emoji)

    def _choose_emoji(self) -> None:
        dialog = HabitEmojiPickerDialog(self, current_emoji=self._emoji)
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        self._emoji = dialog.selected_emoji() or (HABIT_EMOJI_PRESETS[0] if HABIT_EMOJI_PRESETS else "✅")
        self._emoji_preview.setText(self._emoji)

    def _on_ai_emoji_finished(self) -> None:
        self._ai_request_in_progress = False
        self._update_ai_emoji_button()

    def _suggest_emoji_with_ai(self) -> None:
        if not self.habit_name() or self._ai_request_in_progress:
            return
        self._ai_request_in_progress = True
        self._update_ai_emoji_button()
        request_habit_emoji_suggestion(
            self,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
            habit_name=self.habit_name(),
            suggest_button=self._ai_emoji_button,
            on_emoji=self._apply_suggested_emoji,
            on_finished=self._on_ai_emoji_finished,
        )

    def _update_ai_emoji_button(self) -> None:
        self._ai_emoji_button.setEnabled(bool(self._name_edit.text().strip()) and not self._ai_request_in_progress)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None, *, title: str = 'Add Habit', name: str = '', is_bool: bool = True, is_archived: bool = False, emoji: str = '', icon_lucide: str = '', habit_id: int | None = None, app_config: dict[str, Any] | None = None) -> None
```

Initialize the habit edit dialog.

Args:

- `parent` (`QWidget | None`): Parent widget. Defaults to `None`.
- `title` (`str`): Window title. Defaults to `"Add Habit"`.
- `name` (`str`): Initial habit name. Defaults to `""`.
- `is_bool` (`bool`): Initial boolean habit flag. Defaults to `True`.
- `is_archived` (`bool`): Initial archived flag. Defaults to `False`.
- `emoji` (`str`): Initial emoji. Defaults to `""`.
- `icon_lucide` (`str`): Initial Lucide icon ID. Defaults to `""`.
- `habit_id` (`int | None`): Habit ID used for emoji fallback. Defaults to `None`.
- `app_config` (`dict[str, Any] | None`): App config for AI suggestions.
  Defaults to `None` (load `config.json`).

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None = None,
        *,
        title: str = "Add Habit",
        name: str = "",
        is_bool: bool = True,
        is_archived: bool = False,
        emoji: str = "",
        icon_lucide: str = "",
        habit_id: int | None = None,
        app_config: dict[str, Any] | None = None,
    ) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self.setObjectName("habit_edit_dialog")
        self.setWindowTitle(title)
        self.setMinimumWidth(440)
        self._habit_id = habit_id
        self._emoji = normalize_habit_emoji(emoji, habit_id=habit_id)
        self._app_config = app_config if app_config is not None else h.dev.config_load(get_config_path_str())
        self._bothub_state = BothubRequestState()
        self._ai_request_in_progress = False

        root = QVBoxLayout(self)
        form = QFormLayout()

        self._name_edit = QLineEdit(name)
        self._name_edit.setObjectName("lineEdit_habit_name")
        self._name_edit.setPlaceholderText("Habit name")
        self._name_edit.textChanged.connect(self._update_ai_emoji_button)
        form.addRow("Name:", self._name_edit)

        self._is_bool_checkbox = QCheckBox("Boolean (done / not done)")
        self._is_bool_checkbox.setObjectName("checkBox_habit_is_bool")
        self._is_bool_checkbox.setChecked(is_bool)
        form.addRow("", self._is_bool_checkbox)

        emoji_row = QHBoxLayout()
        self._emoji_preview = QPushButton(self._emoji)
        self._emoji_preview.setObjectName("pushButton_habit_emoji_preview")
        self._emoji_preview.setFixedSize(44, 44)
        self._emoji_preview.setCursor(Qt.CursorShape.PointingHandCursor)
        self._emoji_preview.setStyleSheet("QPushButton { font-size: 22px; }")
        self._emoji_preview.setToolTip("Choose emoji")
        self._emoji_preview.clicked.connect(self._choose_emoji)
        choose_button = QPushButton("Choose…")
        choose_button.setObjectName("pushButton_habit_emoji_choose")
        choose_button.clicked.connect(self._choose_emoji)
        self._ai_emoji_button = make_ai_lucide_push_button("")
        self._ai_emoji_button.setObjectName("pushButton_habit_emoji_ai")
        self._ai_emoji_button.setToolTip("Suggest emoji with AI")
        self._ai_emoji_button.setFixedWidth(36)
        self._ai_emoji_button.clicked.connect(self._suggest_emoji_with_ai)
        emoji_row.addWidget(self._emoji_preview)
        emoji_row.addWidget(choose_button)
        emoji_row.addWidget(self._ai_emoji_button)
        emoji_row.addStretch(1)
        form.addRow("Emoji:", emoji_row)

        self._lucide_row = LucideChoiceRow(
            self,
            current_name=normalize_habit_lucide_name(icon_lucide),
            presets=HABIT_LUCIDE_PRESETS,
            allow_empty=True,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
            suggest_query_provider=self.habit_name,
        )
        self._lucide_row.setObjectName("lucide_choice_habit")
        form.addRow("Lucide:", self._lucide_row)

        self._is_archived_checkbox = QCheckBox("Archived")
        self._is_archived_checkbox.setObjectName("checkBox_habit_is_archived")
        self._is_archived_checkbox.setToolTip("Hide this habit from the active list")
        self._is_archived_checkbox.setChecked(is_archived)
        form.addRow("", self._is_archived_checkbox)

        root.addLayout(form)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Ok | QDialogButtonBox.StandardButton.Cancel)
        buttons.setObjectName("buttonBox_habit_edit")
        apply_lucide_dialog_buttons(buttons)
        buttons.accepted.connect(self.accept)
        buttons.rejected.connect(self.reject)
        root.addWidget(buttons)
        self._update_ai_emoji_button()
```

</details>

### ⚙️ Method `accept`

```python
def accept(self) -> None
```

Validate required fields before accepting.

<details>
<summary>Code:</summary>

```python
def accept(self) -> None:
        if not self._name_edit.text().strip():
            message_box.warning(self, "Validation Error", "Habit name cannot be empty")
            return
        super().accept()
```

</details>

### ⚙️ Method `habit_emoji`

```python
def habit_emoji(self) -> str
```

Return the selected emoji.

<details>
<summary>Code:</summary>

```python
def habit_emoji(self) -> str:
        return normalize_habit_emoji(self._emoji, habit_id=self._habit_id)
```

</details>

### ⚙️ Method `habit_icon_lucide`

```python
def habit_icon_lucide(self) -> str
```

Return the selected Lucide icon ID (empty when Auto / cleared).

<details>
<summary>Code:</summary>

```python
def habit_icon_lucide(self) -> str:
        return normalize_habit_lucide_name(self._lucide_row.lucide_name())
```

</details>

### ⚙️ Method `habit_is_archived`

```python
def habit_is_archived(self) -> bool
```

Return whether the habit is archived.

<details>
<summary>Code:</summary>

```python
def habit_is_archived(self) -> bool:
        return self._is_archived_checkbox.isChecked()
```

</details>

### ⚙️ Method `habit_is_bool`

```python
def habit_is_bool(self) -> bool
```

Return whether the habit is boolean.

<details>
<summary>Code:</summary>

```python
def habit_is_bool(self) -> bool:
        return self._is_bool_checkbox.isChecked()
```

</details>

### ⚙️ Method `habit_name`

```python
def habit_name(self) -> str
```

Return the trimmed habit name with the first letter capitalized.

<details>
<summary>Code:</summary>

```python
def habit_name(self) -> str:
        return capitalize_habit_name(self._name_edit.text())
```

</details>
