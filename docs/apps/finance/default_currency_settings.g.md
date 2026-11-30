---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `default_currency_settings.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `FinanceDefaultCurrencySettings`](#%EF%B8%8F-class-financedefaultcurrencysettings)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `render`](#%EF%B8%8F-method-render)
- [🔧 Function `attach_finance_default_currency_settings`](#-function-attach_finance_default_currency_settings)

</details>

## 🏛️ Class `FinanceDefaultCurrencySettings`

```python
class FinanceDefaultCurrencySettings
```

Render and save the Finance default currency inside SettingsEditorDialog.

<details>
<summary>Code:</summary>

```python
class FinanceDefaultCurrencySettings:

    def __init__(
        self,
        db_manager: DatabaseManager,
        *,
        on_changed: Callable[[], None] | None = None,
    ) -> None:
        """Store the open Finance database and optional change callback."""
        self._db = db_manager
        self._on_changed = on_changed
        self._combo: QComboBox | None = None
        self._host: QWidget | None = None

    def render(self, cat_name: str, layout: QVBoxLayout, *, host: QWidget) -> None:
        """Add the Default currency card on the General settings page."""
        if cat_name != "General":
            return
        self._host = host
        group = FluentGroupBox("Currency", host)
        layout.insertWidget(0, group)
        card = FluentSettingEditorCard(
            "Default currency",
            host,
            description="Used for balances, charts, and converted totals. Same as Currencies → Default Currency.",
            icon="coins",
        )
        group.add_widget(card)

        combo = QComboBox(card)
        combo.setMinimumWidth(170)
        combo.setSizePolicy(QSizePolicy.Policy.MinimumExpanding, QSizePolicy.Policy.Fixed)
        self._combo = combo
        self._reload_combo()

        save_button = make_lucide_push_button("Save", SAVE_BUTTON_ICON)
        style_accept_button(save_button)
        save_button.setObjectName("financeDefaultCurrencySaveButton")
        save_button.setToolTip("Save default currency to the Finance database")
        save_button.setAutoDefault(False)
        save_button.setDefault(False)
        save_button.clicked.connect(self._on_save)

        card.trailing_layout.setSpacing(SPACE_S)
        card.trailing_layout.addWidget(combo, 1, Qt.AlignmentFlag.AlignVCenter)
        card.trailing_layout.addWidget(save_button, 0, Qt.AlignmentFlag.AlignVCenter)

    def _on_save(self) -> None:
        combo = self._combo
        if combo is None:
            return
        currency_code = combo.currentText().strip()
        if not currency_code:
            message_box.warning(self._host, "Error", "Select a currency")
            return
        try:
            if not self._db.set_default_currency(currency_code):
                message_box.warning(self._host, "Error", "Failed to set default currency")
                return
        except Exception as exc:
            message_box.warning(self._host, "Database Error", f"Failed to set default currency: {exc}")
            return
        if self._on_changed is not None:
            self._on_changed()
        status = getattr(self._host, "status_label", None)
        if status is not None:
            status.setText(f"Default currency set to {currency_code}")

    def _reload_combo(self) -> None:
        combo = self._combo
        if combo is None:
            return
        currencies = [str(row[1]) for row in self._db.get_all_currencies()]
        current = self._db.get_default_currency()
        combo.blockSignals(True)  # noqa: FBT003
        combo.clear()
        combo.addItems(currencies)
        index = combo.findText(current)
        if index >= 0:
            combo.setCurrentIndex(index)
        combo.blockSignals(False)  # noqa: FBT003
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, db_manager: DatabaseManager, *, on_changed: Callable[[], None] | None = None) -> None
```

Store the open Finance database and optional change callback.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        db_manager: DatabaseManager,
        *,
        on_changed: Callable[[], None] | None = None,
    ) -> None:
        self._db = db_manager
        self._on_changed = on_changed
        self._combo: QComboBox | None = None
        self._host: QWidget | None = None
```

</details>

### ⚙️ Method `render`

```python
def render(self, cat_name: str, layout: QVBoxLayout, *, host: QWidget) -> None
```

Add the Default currency card on the General settings page.

<details>
<summary>Code:</summary>

```python
def render(self, cat_name: str, layout: QVBoxLayout, *, host: QWidget) -> None:
        if cat_name != "General":
            return
        self._host = host
        group = FluentGroupBox("Currency", host)
        layout.insertWidget(0, group)
        card = FluentSettingEditorCard(
            "Default currency",
            host,
            description="Used for balances, charts, and converted totals. Same as Currencies → Default Currency.",
            icon="coins",
        )
        group.add_widget(card)

        combo = QComboBox(card)
        combo.setMinimumWidth(170)
        combo.setSizePolicy(QSizePolicy.Policy.MinimumExpanding, QSizePolicy.Policy.Fixed)
        self._combo = combo
        self._reload_combo()

        save_button = make_lucide_push_button("Save", SAVE_BUTTON_ICON)
        style_accept_button(save_button)
        save_button.setObjectName("financeDefaultCurrencySaveButton")
        save_button.setToolTip("Save default currency to the Finance database")
        save_button.setAutoDefault(False)
        save_button.setDefault(False)
        save_button.clicked.connect(self._on_save)

        card.trailing_layout.setSpacing(SPACE_S)
        card.trailing_layout.addWidget(combo, 1, Qt.AlignmentFlag.AlignVCenter)
        card.trailing_layout.addWidget(save_button, 0, Qt.AlignmentFlag.AlignVCenter)
```

</details>

## 🔧 Function `attach_finance_default_currency_settings`

```python
def attach_finance_default_currency_settings(dialog: Any, db_manager: DatabaseManager, *, on_changed: Callable[[], None] | None = None) -> FinanceDefaultCurrencySettings
```

Install the default-currency extras renderer on a settings dialog.

<details>
<summary>Code:</summary>

```python
def attach_finance_default_currency_settings(
    dialog: Any,
    db_manager: DatabaseManager,
    *,
    on_changed: Callable[[], None] | None = None,
) -> FinanceDefaultCurrencySettings:
    extras = FinanceDefaultCurrencySettings(db_manager, on_changed=on_changed)
    dialog.set_settings_extras(extras)
    return extras
```

</details>
