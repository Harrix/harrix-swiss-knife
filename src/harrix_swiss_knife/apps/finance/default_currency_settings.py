"""Default currency card for Finance settings (SQLite-backed, not `config.json`)."""

from __future__ import annotations

from typing import TYPE_CHECKING, Any

from PySide6.QtCore import Qt
from PySide6.QtWidgets import QComboBox, QSizePolicy, QVBoxLayout

from harrix_swiss_knife.apps.common import message_box
from harrix_swiss_knife.fluent.tokens import SPACE_S
from harrix_swiss_knife.fluent.widgets import FluentGroupBox, FluentSettingEditorCard
from harrix_swiss_knife.qt_lucide_icon import SAVE_BUTTON_ICON, make_lucide_push_button, style_accept_button

if TYPE_CHECKING:
    from collections.abc import Callable

    from PySide6.QtWidgets import QWidget

    from harrix_swiss_knife.apps.finance.database_manager import DatabaseManager


class FinanceDefaultCurrencySettings:
    """Render and save the Finance default currency inside SettingsEditorDialog."""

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


def attach_finance_default_currency_settings(
    dialog: Any,
    db_manager: DatabaseManager,
    *,
    on_changed: Callable[[], None] | None = None,
) -> FinanceDefaultCurrencySettings:
    """Install the default-currency extras renderer on a settings dialog."""
    extras = FinanceDefaultCurrencySettings(db_manager, on_changed=on_changed)
    dialog.set_settings_extras(extras)
    return extras
