---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `main.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `MainWindow`](#%EF%B8%8F-class-mainwindow)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `apply_filter`](#%EF%B8%8F-method-apply_filter)
  - [⚙️ Method `clear_filter`](#%EF%B8%8F-method-clear_filter)
  - [⚙️ Method `clear_transactions_category_filter`](#%EF%B8%8F-method-clear_transactions_category_filter)
  - [⚙️ Method `clear_transactions_currency_filter`](#%EF%B8%8F-method-clear_transactions_currency_filter)
  - [⚙️ Method `clear_transactions_date_filter`](#%EF%B8%8F-method-clear_transactions_date_filter)
  - [⚙️ Method `clear_transactions_type_filter`](#%EF%B8%8F-method-clear_transactions_type_filter)
  - [⚙️ Method `closeEvent`](#%EF%B8%8F-method-closeevent)
  - [⚙️ Method `delete_record`](#%EF%B8%8F-method-delete_record)
  - [⚙️ Method `eventFilter`](#%EF%B8%8F-method-eventfilter)
  - [⚙️ Method `hideEvent`](#%EF%B8%8F-method-hideevent)
  - [⚙️ Method `keyPressEvent`](#%EF%B8%8F-method-keypressevent)
  - [⚙️ Method `nativeEvent`](#%EF%B8%8F-method-nativeevent)
  - [⚙️ Method `on_add_account`](#%EF%B8%8F-method-on_add_account)
  - [⚙️ Method `on_add_as_text_with_ai`](#%EF%B8%8F-method-on_add_as_text_with_ai)
  - [⚙️ Method `on_add_exchange`](#%EF%B8%8F-method-on_add_exchange)
  - [⚙️ Method `on_add_transaction`](#%EF%B8%8F-method-on_add_transaction)
  - [⚙️ Method `on_calculate_exchange`](#%EF%B8%8F-method-on_calculate_exchange)
  - [⚙️ Method `on_calculate_fee`](#%EF%B8%8F-method-on_calculate_fee)
  - [⚙️ Method `on_categories`](#%EF%B8%8F-method-on_categories)
  - [⚙️ Method `on_category_selection_changed`](#%EF%B8%8F-method-on_category_selection_changed)
  - [⚙️ Method `on_clear_description`](#%EF%B8%8F-method-on_clear_description)
  - [⚙️ Method `on_currencies`](#%EF%B8%8F-method-on_currencies)
  - [⚙️ Method `on_delete_account`](#%EF%B8%8F-method-on_delete_account)
  - [⚙️ Method `on_delete_exchange`](#%EF%B8%8F-method-on_delete_exchange)
  - [⚙️ Method `on_exchange_item_update_button_clicked`](#%EF%B8%8F-method-on_exchange_item_update_button_clicked)
  - [⚙️ Method `on_exchange_item_update_changed`](#%EF%B8%8F-method-on_exchange_item_update_changed)
  - [⚙️ Method `on_export_csv`](#%EF%B8%8F-method-on_export_csv)
  - [⚙️ Method `on_export_excel`](#%EF%B8%8F-method-on_export_excel)
  - [⚙️ Method `on_select_only_expense_chart_categories`](#%EF%B8%8F-method-on_select_only_expense_chart_categories)
  - [⚙️ Method `on_select_only_income_chart_categories`](#%EF%B8%8F-method-on_select_only_income_chart_categories)
  - [⚙️ Method `on_settings`](#%EF%B8%8F-method-on_settings)
  - [⚙️ Method `on_show_all_records_clicked`](#%EF%B8%8F-method-on_show_all_records_clicked)
  - [⚙️ Method `on_standard_items`](#%EF%B8%8F-method-on_standard_items)
  - [⚙️ Method `on_tab_changed`](#%EF%B8%8F-method-on_tab_changed)
  - [⚙️ Method `on_translate_with_ai`](#%EF%B8%8F-method-on_translate_with_ai)
  - [⚙️ Method `set_chart_all_time`](#%EF%B8%8F-method-set_chart_all_time)
  - [⚙️ Method `set_chart_last_month`](#%EF%B8%8F-method-set_chart_last_month)
  - [⚙️ Method `set_chart_last_week`](#%EF%B8%8F-method-set_chart_last_week)
  - [⚙️ Method `set_chart_last_year`](#%EF%B8%8F-method-set_chart_last_year)
  - [⚙️ Method `set_presentation_mode`](#%EF%B8%8F-method-set_presentation_mode)
  - [⚙️ Method `set_today_date`](#%EF%B8%8F-method-set_today_date)
  - [⚙️ Method `showEvent`](#%EF%B8%8F-method-showevent)
  - [⚙️ Method `show_tables`](#%EF%B8%8F-method-show_tables)
  - [⚙️ Method `update_all`](#%EF%B8%8F-method-update_all)
  - [⚙️ Method `update_filter_comboboxes`](#%EF%B8%8F-method-update_filter_comboboxes)
  - [⚙️ Method `update_summary_labels`](#%EF%B8%8F-method-update_summary_labels)

</details>

## 🏛️ Class `MainWindow`

```python
class MainWindow(QMainWindow, window.Ui_MainWindow, AppWindowMixin, TableOperations, DateOperations, ChartOperations, AutoSaveOperations, ValidationOperations, ReportOperations)
```

Main application window for the finance tracking application.

This class implements the main GUI window for the finance tracker, providing
functionality to record transactions, manage categories, accounts, currencies
and track financial progress.

Exchange rates live on a composed `ExchangeRatesOperations` controller
(`self._exchange_rates`); selected methods are bound onto the window for
existing slots.

Attributes:

- `_SAFE_TABLES` (`frozenset[str]`): Set of table names that can be safely modified.

- `db_manager` (`database_manager.DatabaseManager | None`): Database
  connection manager. Defaults to `None` until initialized.
- `models` (`dict[str, QSortFilterProxyModel | None]`): Dictionary of table models keyed
  by table name. All values default to `None` until tables are loaded.
- `table_config` (`dict[str, tuple[QTableView, str, list[str]]]`): Configuration for each
  table, mapping table names to tuples of (table view widget, model key, column headers).

<details>
<summary>Code:</summary>

```python
class MainWindow(
    QMainWindow,
    window.Ui_MainWindow,
    AppWindowMixin,
    TableOperations,
    DateOperations,
    ChartOperations,
    AutoSaveOperations,
    ValidationOperations,
    ReportOperations,
):

    _SAFE_TABLES: frozenset[str] = frozenset(
        {"transactions", "categories", "accounts", "currencies", "currency_exchanges", "exchange_rates"},
    )
    about_app_name = "Finance tracker"
    about_description = "Track accounts, transactions, and exchange rates."
    settings_app_id = "finance"
    defer_initial_show = True
    _NO_CATEGORY_LABEL: str = "Category: not selected"
    _TRANSACTION_AMOUNT_COLUMN: int = 2
    _TRANSLATION_FAILURE_PREVIEW_LIMIT: int = 8

    def __init__(self, *, hide_on_close: bool = False, presentation_mode: bool = False) -> None:
        """Initialize main window for finance tracking application."""
        super().__init__()
        self._apply_fluent_window_chrome()
        self.setupUi(self)
        self._is_closing = False
        self._ai_screenshot_fab: FinanceAiScreenshotFab | None = None
        self.presentation_mode = presentation_mode
        self.db_manager: database_manager.DatabaseManager | None = None
        self._app_config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        self._auto_save_handlers: dict[str, Any] = {}
        self._auto_save_source_models: dict[str, QObject | None] = {}
        self._transaction_selection_selection_model: QItemSelectionModel | None = None
        self._transactions_list_status_label: QLabel | None = None
        self._transactions_selection_status_label: QLabel | None = None
        self.pushButton_filter: QPushButton
        self.filter_advanced_panel: QWidget
        self.filter_chips_host: QWidget
        self.filter_chips_layout: QHBoxLayout
        # Status bar update during `_setup_ui` needs pagination / models ready first.
        self.models: dict[str, QAbstractProxyModel | None] = {
            "transactions": None,
            "accounts": None,
            "currency_exchanges": None,
            "exchange_rates": None,
        }
        self._transactions_pagination = ScrollPagination()
        self._transactions_dates_with_totals: set[str] = set()
        self._transactions_date_color_map: dict[str, int] = {}
        self._transactions_color_index: int = 0
        initial_count, load_more_count = get_apps_list_limits(self._app_config)
        self.count_transactions_to_show: int = initial_count
        self.transactions_load_more_count: int = load_more_count
        self.count_exchange_rates_to_show: int = initial_count
        self.exchange_rates_load_more_count: int = load_more_count
        self.description_autocomplete_limit: int = initial_count
        self.show_all_transactions: bool = False
        self._exchange_rates = ExchangeRatesOperations(self)
        self._bind_exchange_rates_operations()
        self._setup_ui()
        self._finish_fluent_window_chrome()
        install_transactions_entry_chrome(self)
        install_finance_layout_chrome(self)
        apply_window_icon(self)
        self._init_hide_on_close(hide_on_close=hide_on_close)
        app = QApplication.instance()
        if app is not None:
            app.aboutToQuit.connect(self._stop_exchange_rate_threads_for_quit)

        # Delegates for transactions table
        self.description_delegate: DescriptionDelegate | None = None
        self.category_delegate: CategoryComboBoxDelegate | None = None
        self.currency_delegate: CurrencyComboBoxDelegate | None = None
        self.date_delegate: DateDelegate | None = None
        self.tag_delegate: TagDelegate | None = None

        # Dialog state flags
        self._exchange_dialog_open: bool = False
        self._bothub_state = BothubRequestState()
        self._bg_tx_translate_state = BothubRequestState()
        self._bg_tx_translate_timer = QTimer(self)
        self._bg_tx_translate_timer.setSingleShot(True)
        self._bg_tx_translate_timer.timeout.connect(self._on_background_transaction_translate_timer)

        # Initialize mouse button tracking
        self._right_click_in_progress: bool = False

        # Track whether account double-click handler is connected
        self._account_double_click_connected: bool = False

        self._description_category_pairs: list[tuple[str, str, int]] = []
        self._category_suggest_timer = QTimer(self)
        self._category_suggest_timer.setSingleShot(True)
        self._category_suggest_timer.setInterval(700)
        self._category_suggest_timer.timeout.connect(self._run_category_suggestions)
        self._description_filter_timer = QTimer(self)
        self._description_filter_timer.setSingleShot(True)
        self._description_filter_timer.setInterval(400)
        self._description_filter_timer.timeout.connect(self.apply_filter)
        self._suppress_category_suggest: bool = False
        self._suppress_transaction_form_fill: bool = False
        self._category_suggest_delegate = CategorySuggestDelegate(self.listView_categories)
        self._category_suggest_delegate.use_clicked.connect(self._select_category_by_name)
        self.listView_categories.setItemDelegate(self._category_suggest_delegate)
        self._fixed_category_name: str | None = None
        self.pushButton_unpin_category: QPushButton | None = None

        # Exchange rates table pagination state
        self._exchange_rates_pagination = ScrollPagination()
        self._exchange_rates_filter_params: dict[str, Any] | None = None

        # Lazy loading flags
        self.exchange_rates_loaded: bool = False

        # Exchange rates initialization flag
        self._exchange_rates_initialized: bool = False
        self._exchange_rates_updating: bool = False

        # Reports-tab summary can be expensive to compute; refresh lazily.
        self._summary_dirty: bool = True

        # After Add: refresh transactions immediately; defer summary/secondary UI.
        self._ui_refresh_scheduler = DeferredUiRefreshScheduler(
            self,
            self._refresh_secondary_ui_after_transactions_changed,
            interval_ms=400,
        )

        # Charts tab: auto-draw only on first visit.
        self._charts_initialized: bool = False
        self._chart_toolbar: ChartToolbar | None = None
        self._chart_build_toast: toast_countdown_notification.ToastCountdownNotification | None = None
        self._report_build_toast: toast_countdown_notification.ToastCountdownNotification | None = None
        self._compare_last_years_start_month: int = 1
        self._compare_last_years_start_day: int = 1
        self._average_salary_year_rows: list[tuple[str, float, float]] | None = None
        self._average_salary_currency_symbol: str = ""
        self._average_salary_year_start_month: int = 1
        self._average_salary_year_start_day: int = 1
        self._average_salary_show_monthly: bool = True
        self._average_salary_show_annual: bool = True
        self._finance_heatmap_mode_active: bool = False
        self._finance_heatmap_period_label: str = LAST_365_LABEL
        self._finance_range_period_label: str = "Months"

        # Dialog state flags
        self._account_edit_dialog_open: bool = False

        # Matplotlib object references
        self._current_exchange_rate_fig: Figure | None = None
        self._current_exchange_rate_canvas: FigureCanvas | None = None

        # Table configuration mapping
        self.table_config: dict[str, tuple[QTableView, str, list[str]]] = {
            "transactions": (
                self.tableView_transactions,
                "transactions",
                ["Description", "English", "Amount", "Category", "Currency", "Date", "Tag", "Total per day"],
            ),
            "accounts": (
                self.tableView_accounts,
                "accounts",
                ["Name", "Balance", "Currency", "Liquid", "Cash"],
            ),
            "currency_exchanges": (
                self.tableView_exchange,
                "currency_exchanges",
                [
                    "From",
                    "To",
                    "Amount From",
                    "Amount To",
                    "Rate",
                    "Fee",
                    "Date",
                    "Description",
                    "Loss",
                    "Today's Loss",
                ],
            ),
            "exchange_rates": (
                self.tableView_exchange_rates,
                "exchange_rates",
                ["From", "To", "Rate", "Date"],
            ),
        }

        # Initialize application
        self._init_database()
        self._connect_signals()
        self._init_filter_controls()
        self._init_chart_controls()
        self._setup_autocomplete()
        self._initial_load()
        self._install_presentation_mode_ui()

        # Set window size and position
        self._setup_window_size_and_position()

        # Setup tab order
        self._setup_tab_order()

        # Show once after this constructor returns, with columns already sized.
        QTimer.singleShot(0, self._finish_window_initialization)

    @requires_database()
    def apply_filter(self, *_args: object) -> None:
        """Apply combo-box/date filters to the transactions table."""
        self._update_clear_filter_button_visibility()
        refresh_transactions_filter_chips(self)
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        self._load_transactions_page(reset=True)

    def clear_filter(self) -> None:
        """Reset all transaction filters."""
        widgets = (
            self.comboBox_filter_type,
            self.comboBox_filter_category,
            self.comboBox_filter_currency,
            self.lineEdit_filter_description,
            self.checkBox_use_date_filter,
            self.dateEdit_filter_from,
            self.dateEdit_filter_to,
        )
        for widget in widgets:
            widget.blockSignals(True)  # noqa: FBT003

        self.comboBox_filter_type.setCurrentIndex(0)
        self.comboBox_filter_category.setCurrentIndex(0)
        self.comboBox_filter_currency.setCurrentIndex(0)
        self.lineEdit_filter_description.clear()
        self.checkBox_use_date_filter.setChecked(False)

        current_date: QDate = QDateTime.currentDateTime().date()
        self.dateEdit_filter_from.setDate(current_date.addMonths(-1))
        self.dateEdit_filter_to.setDate(current_date)

        for widget in widgets:
            widget.blockSignals(False)  # noqa: FBT003

        self._description_filter_timer.stop()
        self._update_date_filter_controls_enabled()
        self._update_clear_filter_button_visibility()
        refresh_transactions_filter_chips(self)
        self._load_transactions_table()
        self._connect_table_auto_save_signals()

    def clear_transactions_category_filter(self) -> None:
        """Clear only the category filter chip."""
        self.comboBox_filter_category.blockSignals(True)  # noqa: FBT003
        self.comboBox_filter_category.setCurrentIndex(0)
        self.comboBox_filter_category.blockSignals(False)  # noqa: FBT003
        self.apply_filter()

    def clear_transactions_currency_filter(self) -> None:
        """Clear only the currency filter chip."""
        self.comboBox_filter_currency.blockSignals(True)  # noqa: FBT003
        self.comboBox_filter_currency.setCurrentIndex(0)
        self.comboBox_filter_currency.blockSignals(False)  # noqa: FBT003
        self.apply_filter()

    def clear_transactions_date_filter(self) -> None:
        """Clear only the date-range filter chip."""
        self.checkBox_use_date_filter.blockSignals(True)  # noqa: FBT003
        self.checkBox_use_date_filter.setChecked(False)
        self.checkBox_use_date_filter.blockSignals(False)  # noqa: FBT003
        self._update_date_filter_controls_enabled()
        self.apply_filter()

    def clear_transactions_type_filter(self) -> None:
        """Clear only the expense/income type filter chip."""
        self.comboBox_filter_type.blockSignals(True)  # noqa: FBT003
        self.comboBox_filter_type.setCurrentIndex(0)
        self.comboBox_filter_type.blockSignals(False)  # noqa: FBT003
        self.apply_filter()

    def closeEvent(self, event: QCloseEvent) -> None:  # noqa: N802
        """Handle application close event.

        Args:

        - `event` (`QCloseEvent`): The close event.

        """
        if self._hide_instead_of_close(event):
            return

        self._is_closing = True
        self._dispose_ai_screenshot_fab()
        persist_transactions_splitter_sizes(self)
        persist_finance_tabs_splitter_sizes(self)
        self._stop_background_transaction_translate_timer()
        bg_worker = getattr(self, "_bg_tx_translate_state", None)
        if bg_worker is not None and bg_worker.worker is not None:
            bg_worker.worker.cancel()

        scheduler = getattr(self, "_ui_refresh_scheduler", None)
        if scheduler is not None:
            scheduler.stop()

        self._stop_exchange_rate_threads()
        stop_running_qthread(getattr(self, "_report_build_worker", None))

        self._close_report_build_toast()

        # Close progress dialogs if open
        if hasattr(self, "progress_dialog"):
            self.progress_dialog.close()

        if hasattr(self, "check_progress_dialog"):
            self.check_progress_dialog.close()

        # Dispose Models
        self._dispose_models()

        # Close DB
        if self.db_manager:
            self.db_manager.close()
            self.db_manager = None

        super().closeEvent(event)

    @requires_database()
    def delete_record(self, table_name: str) -> None:
        """Delete selected row(s) from table using database manager methods.

        For `transactions`, deletes every selected row; other tables delete one row.

        Args:

        - `table_name` (`str`): Name of the table to delete from. Must be in `_SAFE_TABLES`.

        Raises:

        - `ValueError`: If table_name is not in `_SAFE_TABLES`.

        """
        if table_name not in self._SAFE_TABLES:
            error_message = f"Illegal table name: {table_name}"
            raise ValueError(error_message)

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Use appropriate database manager method
        success: bool = False
        try:
            if table_name == "transactions":
                record_ids: list[int] = self._get_selected_row_ids(table_name)
                if not record_ids:
                    message_box.warning(self, "Error", "Select a record to delete")
                    return
                deleted_any = False
                for rid in record_ids:
                    if self.db_manager.delete_transaction(rid):
                        deleted_any = True
                    else:
                        message_box.warning(self, "Error", f"Failed to delete transaction {rid}")
                if deleted_any:
                    self._mark_transactions_changed()
                success = deleted_any
            else:
                record_id: int | None = self._get_selected_row_id(table_name)
                if record_id is None:
                    message_box.warning(self, "Error", "Select a record to delete")
                    return
                if table_name == "categories":
                    success = self.db_manager.delete_category(record_id)
                    if success:
                        self._mark_categories_changed()
                elif table_name == "accounts":
                    success = self.db_manager.delete_account(record_id)
                elif table_name == "currencies":
                    success = self.db_manager.delete_currency(record_id)
                    if success:
                        self._mark_currencies_changed()
                elif table_name == "currency_exchanges":
                    success = self.db_manager.delete_currency_exchange(record_id)
                elif table_name == "exchange_rates":
                    success = self.db_manager.delete_exchange_rate(record_id)
                    if success:
                        self._mark_exchange_rates_changed()
        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to delete record: {e}")
            return

        if success:
            # Save current column widths before update for exchange table
            column_widths: list[int] | None = None
            if table_name == "currency_exchanges":
                column_widths = self._save_table_column_widths(self.tableView_exchange)

            self.update_all()

            # Restore column widths after update for exchange table
            if table_name == "currency_exchanges" and column_widths:
                self._restore_table_column_widths(self.tableView_exchange, column_widths)

            self.update_summary_labels()
        else:
            message_box.warning(self, "Error", f"Deletion failed in {table_name}")

    def eventFilter(self, obj: QObject, event: QEvent) -> bool:  # noqa: N802
        """Event filter for handling mouse and key events.

        Args:

        - `obj` (`QObject`): The object being filtered.
        - `event` (`QEvent`): The event being filtered.

        Returns:

        - `bool`: `True` if event should be filtered, `False` otherwise.

        """
        # Track right mouse button on the table's viewport to suppress data copy on right-click
        if obj == self.tableView_transactions.viewport():
            if event.type() == QEvent.Type.MouseButtonPress and isinstance(event, QMouseEvent):
                if event.button() == Qt.MouseButton.RightButton:
                    self._right_click_in_progress = True
                else:
                    self._right_click_in_progress = False

            elif (
                event.type() == QEvent.Type.MouseButtonRelease
                and isinstance(event, QMouseEvent)
                and event.button() == Qt.MouseButton.RightButton
            ):
                # Reset the flag shortly after release to allow context menu to process
                QTimer.singleShot(100, lambda: setattr(self, "_right_click_in_progress", False))

        if (
            obj == self.label_category_now
            and event.type() == QEvent.Type.MouseButtonPress
            and isinstance(event, QMouseEvent)
            and event.button() == Qt.MouseButton.LeftButton
        ):
            self._show_category_label_context_menu(event.position().toPoint())
            return True

        if (
            obj == self.lineEdit_tag
            and event.type() == QEvent.Type.MouseButtonDblClick
            and isinstance(event, QMouseEvent)
            and event.button() == Qt.MouseButton.LeftButton
        ):
            self._open_tag_picker_for_entry()
            return True

        # Handle Enter key to add transaction quickly
        if (
            (
                (obj == self.doubleSpinBox_amount and event.type() == QEvent.Type.KeyPress)
                or (obj == self.dateEdit and event.type() == QEvent.Type.KeyPress)
                or (obj == self.lineEdit_tag and event.type() == QEvent.Type.KeyPress)
                or (obj == self.lineEdit_description and event.type() == QEvent.Type.KeyPress)
                or (obj == self.pushButton_add and event.type() == QEvent.Type.KeyPress)
            )
            and isinstance(event, QKeyEvent)
            and event.key() in (Qt.Key.Key_Return, Qt.Key.Key_Enter)
        ):
            self.on_add_transaction()
            return True

        return super().eventFilter(obj, event)

    def hideEvent(self, event: QHideEvent) -> None:  # noqa: N802
        """Hide the floating AI screenshot control when Finance is closed or hidden.

        Minimizing Finance keeps the floating button visible so receipts can still
        be captured while the tracker is in the background.

        """
        super().hideEvent(event)
        if self.isMinimized():
            return
        fab = self._ai_screenshot_fab
        if fab is not None:
            fab.hide_for_finance()

    def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        """Handle key press events for the main window.

        Args:

        - `event` (`QKeyEvent`): The key press event.

        """
        report_views = [
            self.tableView_transactions,
            self.tableView_accounts,
            self.tableView_exchange,
            self.tableView_exchange_rates,
            self.tableView_reports,
        ]
        reports_tree = getattr(self, "_reports_tree_view", None)
        if reports_tree is not None:
            report_views.append(reports_tree)
        if self._handle_ctrl_c_for_tables(event, report_views):
            return

        super().keyPressEvent(event)

    def nativeEvent(self, event_type, message) -> tuple[bool, int]:  # noqa: ANN001, N802
        """Drag, resize, and size the client area for the custom caption bar."""
        handled = try_handle_win11_caption_native_event(self, event_type, message)
        if handled is not None:
            return handled
        return cast("tuple[bool, int]", super().nativeEvent(event_type, message))

    @requires_database()
    def on_add_account(self) -> None:
        """Add a new account via modal dialog."""
        if self.db_manager is None:
            self._show_error("Error", "Database not initialized")
            return

        currencies = [row[1] for row in self.db_manager.get_all_currencies()]
        if not currencies:
            self._show_error("Error", "Add a currency before creating an account")
            return

        dialog = AccountEditDialog(
            self,
            currencies=currencies,
            default_currency_code=self.db_manager.get_default_currency(),
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return

        result = dialog.get_result()
        if result.get("action") != "save":
            return

        currency_info = self.db_manager.get_currency_by_code(result["currency_code"])
        if not currency_info:
            self._show_error("Error", "Currency not found")
            return

        try:
            if self.db_manager.add_account(
                result["name"],
                result["balance"],
                currency_info[0],
                is_liquid=result["is_liquid"],
                is_cash=result["is_cash"],
            ):
                self.update_all()
            else:
                self._show_error("Error", "Failed to add account")
        except Exception as e:
            self._show_error("Database Error", f"Failed to add account: {e}")

    @requires_database()
    def on_add_as_text_with_ai(
        self,
        *,
        initial_image_path: str | None = None,
        initial_image_paths: list[str] | None = None,
    ) -> None:
        """Collect text/images, call BotHub, then open purchase text dialog with AI result."""
        max_image_side = get_max_image_side(self._app_config)
        source_dialog = AiSourceDialog(
            self,
            max_image_side=max_image_side,
            initial_image_path=initial_image_path,
            initial_image_paths=initial_image_paths,
        )
        source_result = source_dialog.exec()
        if source_result == QDialog.DialogCode.Rejected:
            return
        if source_result == AiSourceDialog.SKIP_MANUAL:
            self._open_text_input_dialog(self.dateEdit.date())
            return

        raw_text = source_dialog.get_raw_text()
        images_data = source_dialog.get_images_bytes_and_mime()
        self._send_purchases_to_ai(raw_text, images_data)

    @requires_database()
    def on_add_exchange(self) -> None:
        """Add a new currency exchange using database manager."""

        def get_and_validate() -> tuple[str | None, Any]:
            from_currency = self.comboBox_exchange_from.currentText()
            to_currency = self.comboBox_exchange_to.currentText()
            amount_from = self.doubleSpinBox_exchange_from.value()
            amount_to = self.doubleSpinBox_exchange_to.value()
            exchange_rate = self.doubleSpinBox_exchange_rate.value()
            fee = self.doubleSpinBox_exchange_fee.value()
            date = self.dateEdit_exchange.date().toString("yyyy-MM-dd")
            description = self.lineEdit_exchange_description.text().strip()
            errors = validate_exchange_data(from_currency, to_currency, amount_from, amount_to, exchange_rate, fee)
            if errors:
                return (errors[0], None)
            if self.db_manager is None:
                return ("Database not initialized", None)
            from_currency_info = self.db_manager.get_currency_by_code(from_currency)
            to_currency_info = self.db_manager.get_currency_by_code(to_currency)
            if not from_currency_info or not to_currency_info:
                return ("Currency not found", None)
            return (
                None,
                (
                    from_currency_info[0],
                    to_currency_info[0],
                    amount_from,
                    amount_to,
                    exchange_rate,
                    fee,
                    date,
                    description,
                ),
            )

        def add_db(data: Any) -> bool:
            (from_id, to_id, amount_from, amount_to, rate, fee, date, description) = data
            return bool(
                self.db_manager
                and self.db_manager.add_currency_exchange(
                    from_id, to_id, amount_from, amount_to, rate, fee, date, description
                )
            )

        def on_success(_data: Any) -> None:
            column_widths = self._save_table_column_widths(self.tableView_exchange)
            self.update_all()
            self._restore_table_column_widths(self.tableView_exchange, column_widths)
            self._clear_exchange_form()

        self._add_record("currency exchange", get_and_validate, add_db, on_success)

    @requires_database()
    def on_add_transaction(self) -> None:
        """Add a new transaction using database manager."""
        self.pushButton_add.setEnabled(False)
        QApplication.processEvents()
        try:

            def get_and_validate() -> tuple[str | None, Any]:
                amount = self.doubleSpinBox_amount.value()
                description = capitalize_first_letter(self.lineEdit_description.text())
                category_name = selected_category_name(self)
                currency_code = self.comboBox_currency.currentText()
                date = self.dateEdit.date().toString("yyyy-MM-dd")
                tag = self.lineEdit_tag.text().strip()
                if amount <= 0:
                    return ("Amount must be positive", None)
                if not description:
                    return ("Enter description", None)
                if not category_name:
                    return ("Select a category in the category list", None)
                if not currency_code:
                    return ("Select a currency", None)
                if self.db_manager is None:
                    return ("Database not initialized", None)
                cat_id = self.db_manager.get_id("categories", "name", category_name)
                if cat_id is None:
                    return (f"Category '{category_name}' not found", None)
                currency_info = self.db_manager.get_currency_by_code(currency_code)
                if not currency_info:
                    return (f"Currency '{currency_code}' not found", None)
                return (None, (amount, description, cat_id, currency_info[0], date, tag))

            def add_db(data: Any) -> bool:
                amount, description, cat_id, currency_id, date, tag = data
                description_en = ""
                if self.db_manager is not None:
                    known = self.db_manager.lookup_existing_description_en_for_descriptions([description])
                    description_en = known.get(description, "")
                return bool(
                    self.db_manager
                    and self.db_manager.add_transaction(
                        amount,
                        description,
                        cat_id,
                        currency_id,
                        date,
                        tag,
                        description_en=description_en,
                    )
                )

            def on_success(data: Any) -> None:
                _amount, _desc, _cat_id, _curr_id, _date, _tag = data
                current_date = self.dateEdit.date()
                self._refresh_after_transaction_add(categories_may_change=False)
                self._update_autocomplete_data()
                self.doubleSpinBox_amount.setValue(100.0)
                self.lineEdit_description.clear()
                self.lineEdit_tag.clear()
                self.dateEdit.setDate(current_date)
                self._clear_category_selection()
                QTimer.singleShot(100, self._focus_description_and_select_text)

            self._add_record("transaction", get_and_validate, add_db, on_success)
        finally:
            self.pushButton_add.setEnabled(True)

    @requires_database()
    def on_calculate_exchange(self) -> None:
        """Calculate exchange amount based on rate."""
        amount_from: float = self.doubleSpinBox_exchange_from.value()
        rate: float = self.doubleSpinBox_exchange_rate.value()

        if rate > 0:
            amount_to: float = amount_from * rate
            self.doubleSpinBox_exchange_to.setValue(amount_to)

    def on_calculate_fee(self) -> None:
        """Calculate fee based on actual exchange vs expected exchange."""
        amount_from: float = self.doubleSpinBox_exchange_from.value()
        amount_to: float = self.doubleSpinBox_exchange_to.value()
        exchange_rate: float = self.doubleSpinBox_exchange_rate.value()

        if exchange_rate > 0:
            # Calculate what amount_from should have been if they received amount_to at exchange_rate
            expected_amount_from: float = amount_to / exchange_rate

            # Calculate the fee as the difference
            calculated_fee: float = amount_from - expected_amount_from

            # Get current fee value
            current_fee: float = self.doubleSpinBox_exchange_fee.value()

            # If current fee is non-zero, add to it, otherwise set it
            if current_fee != 0:
                new_fee: float = current_fee + calculated_fee
            else:
                new_fee: float = calculated_fee

            self.doubleSpinBox_exchange_fee.setValue(new_fee)

    @requires_database()
    def on_categories(self) -> None:
        """Open the categories catalog dialog."""
        if self.db_manager is None:
            return
        dialog = CategoriesDialog(
            self,
            self.db_manager,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
        )
        dialog.exec()
        if dialog.catalog_changed:
            self._mark_categories_changed()
            self._update_comboboxes()
            self.update_filter_comboboxes()

    def on_category_selection_changed(self, current: QModelIndex, _previous: QModelIndex) -> None:
        """Handle category selection change in listView_categories."""
        label = self._category_form_label_from_index(current) if current.isValid() else None
        if label:
            refresh_category_state_label(self, label)
            # Defer so Use-button click handlers are not destroyed mid-signal.
            QTimer.singleShot(0, self._clear_category_suggestions)
            QTimer.singleShot(100, self._focus_description_and_select_text)
        else:
            refresh_category_state_label(self, None)

    def on_clear_description(self) -> None:
        """Clear the description field."""
        self._category_suggest_timer.stop()
        self.lineEdit_description.clear()
        self._clear_category_suggestions()

    @requires_database()
    def on_currencies(self) -> None:
        """Open the currencies catalog dialog."""
        if self.db_manager is None:
            return
        dialog = CurrenciesDialog(self, self.db_manager)
        dialog.exec()
        if dialog.catalog_changed:
            self._mark_currencies_changed()
            self._update_comboboxes()
            self.update_filter_comboboxes()
        if dialog.default_currency_changed:
            self._mark_default_currency_changed()
            self.update_summary_labels()
            self._update_comboboxes()
            self._update_accounts_balance_display()
            self._load_transactions_table()
            self._connect_table_auto_save_signals()
            self._load_currency_exchanges_table()

    @requires_database()
    def on_delete_account(self) -> None:
        """Delete the selected account after confirmation."""
        if self.db_manager is None:
            self._show_error("Error", "Database not initialized")
            return

        record_id = self._get_selected_row_id("accounts")
        if record_id is None:
            message_box.warning(self, "Error", "Select a record to delete")
            return

        account = self.db_manager.get_account_by_id(record_id)
        account_name = account[1] if account else ""
        reply = message_box.question(
            self,
            "Confirm Delete",
            f"Are you sure you want to delete account '{account_name}'?",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        if reply != QMessageBox.StandardButton.Yes:
            return

        self.delete_record("accounts")

    @requires_database()
    def on_delete_exchange(self) -> None:
        """Delete the selected currency exchange after confirmation."""
        if self.db_manager is None:
            self._show_error("Error", "Database not initialized")
            return

        record_id = self._get_selected_row_id("currency_exchanges")
        if record_id is None:
            message_box.warning(self, "Error", "Select a record to delete")
            return

        exchange_label = self._selected_exchange_label()
        reply = message_box.question(
            self,
            "Confirm Delete",
            f"Are you sure you want to delete exchange '{exchange_label}'?",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        if reply != QMessageBox.StandardButton.Yes:
            return

        self.delete_record("currency_exchanges")

    @requires_database()
    def on_exchange_item_update_button_clicked(self) -> None:
        """Update exchange rate in database when pushButton_exchange_item_update is clicked."""
        try:
            # Get selected currency ID
            currency_index: int = self.comboBox_exchange_item_update.currentIndex()
            if currency_index < 0:
                message_box.warning(self, "Invalid Selection", "Please select a currency.")
                return

            currency_id = self.comboBox_exchange_item_update.itemData(currency_index)
            if currency_id is None:
                message_box.warning(self, "Invalid Selection", "Please select a valid currency.")
                return

            # Get selected date
            selected_date: QDate = self.dateEdit_exchange_item_update.date()
            date_str: str = selected_date.toString("yyyy-MM-dd")

            # Get exchange rate value
            exchange_rate: float = self.doubleSpinBox_exchange_item_update.value()
            if exchange_rate <= 0:
                message_box.warning(self, "Invalid Rate", "Exchange rate must be greater than 0.")
                return

            # Get currency info for confirmation dialog
            currency_text: str = self.comboBox_exchange_item_update.currentText()

            # Confirm update
            reply = message_box.question(
                self,
                "Confirm Exchange Rate Update",
                f"Update exchange rate for {currency_text} on {date_str} to {exchange_rate}?\n\n"
                "This action will overwrite any existing rate for this currency and date.",
                QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
                QMessageBox.StandardButton.No,
            )

            if reply != QMessageBox.StandardButton.Yes:
                return

            # Update exchange rate in database
            success: bool = self.db_manager.update_exchange_rate(currency_id, date_str, exchange_rate)

            if success:
                message_box.information(
                    self,
                    "Update Successful",
                    f"Exchange rate for {currency_text} on {date_str} has been updated to {exchange_rate}.",
                )
                # Clear exchange rate cache to ensure fresh data
                self.db_manager.exchange_rates.clear_cache()
                # Update all views
                self.update_all()
                self.update_summary_labels()
                # Update exchange rates chart if on the same currency
                self.on_exchange_rates_update()
            else:
                message_box.warning(
                    self,
                    "Update Failed",
                    "Failed to update exchange rate. Please check the database connection and try again.",
                )

        except Exception as e:
            message_box.critical(self, "Error", f"An error occurred while updating exchange rate: {e}")

    def on_exchange_item_update_changed(self) -> None:
        """Update exchange rate in doubleSpinBox_exchange_item_update when currency or date changes."""
        if not self._validate_database_connection():
            return

        try:
            # Get selected currency ID
            currency_index: int = self.comboBox_exchange_item_update.currentIndex()
            if currency_index < 0:
                self.doubleSpinBox_exchange_item_update.setValue(0.0)
                return

            currency_id = self.comboBox_exchange_item_update.itemData(currency_index)
            if currency_id is None:
                self.doubleSpinBox_exchange_item_update.setValue(0.0)
                return

            # Get selected date
            selected_date: QDate = self.dateEdit_exchange_item_update.date()
            date_str: str = selected_date.toString("yyyy-MM-dd")

            # Get exchange rate from database
            exchange_rate: float = self.db_manager.get_currency_exchange_rate_by_date(currency_id, date_str)

            # Update the doubleSpinBox
            self.doubleSpinBox_exchange_item_update.setValue(exchange_rate)

        except Exception:
            logger.exception("Error updating exchange item update rate")
            self.doubleSpinBox_exchange_item_update.setValue(0.0)

    def on_export_csv(self) -> None:
        """Save current transactions view as CSV (Excel is also offered)."""
        self._export_transactions_table(prefer="csv")

    def on_export_excel(self) -> None:
        """Save current transactions view as Excel (CSV is also offered)."""
        self._export_transactions_table(prefer="xlsx")

    def on_select_only_expense_chart_categories(self) -> None:
        """Check only expense categories in the Charts category list."""
        self._select_only_chart_categories(0)

    def on_select_only_income_chart_categories(self) -> None:
        """Check only income categories in the Charts category list."""
        self._select_only_chart_categories(1)

    def on_settings(self) -> None:
        """Open Finance settings and apply floating screenshot button prefs after close."""
        ensure_fab_enabled_setting()
        from harrix_swiss_knife.apps.common.settings_editor import SettingsEditorDialog  # noqa: PLC0415
        from harrix_swiss_knife.apps.finance.default_currency_settings import (  # noqa: PLC0415
            attach_finance_default_currency_settings,
        )

        dialog = SettingsEditorDialog(
            cast("QWidget", self),
            app_id=type(self).settings_app_id,
            window_title=f"{type(self).about_app_name} settings",
        )
        if self.db_manager is not None:
            attach_finance_default_currency_settings(
                dialog,
                self.db_manager,
                on_changed=self._mark_default_currency_changed,
            )
        apply_app_window_size_and_position(dialog)
        dialog.exec()
        self._sync_ai_screenshot_fab_from_settings()

    def on_show_all_records_clicked(self) -> None:
        """Toggle between showing all records and last self.count_transactions_to_show records."""
        self.show_all_transactions = not self.show_all_transactions

        # Update button text and icon
        if self.show_all_transactions:
            set_action_text_with_lucide_icon(
                self.action_transactions_show_all_records,
                f"📊 Show Last {self.count_transactions_to_show} Transactions",
            )
        else:
            set_action_text_with_lucide_icon(
                self.action_transactions_show_all_records,
                "📊 Show All Transactions",
            )

        self._load_transactions_page(reset=True)

    @requires_database()
    def on_standard_items(self) -> None:
        """Open the standard items catalog dialog."""
        if self.db_manager is None:
            return
        dialog = StandardItemsDialog(
            self,
            self.db_manager,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
        )
        dialog.exec()
        self._update_autocomplete_data()

    def on_tab_changed(self, index: int) -> None:
        """React to tab change.

        Args:

        - `index` (`int`): The index of the newly selected tab.

        """
        if self._ui_refresh_scheduler.dirty:
            self._ui_refresh_scheduler.flush()

        self._sync_ai_screenshot_fab_from_settings()

        tab_name = self._tab_object_name(index)
        if tab_name == "tab_transactions":
            self._refresh_summary_if_needed()
            # Hidden tabs report a dummy width; apply sizes after Transactions is shown.
            QTimer.singleShot(0, self._setup_transactions_table_column_widths)
            QTimer.singleShot(50, self._setup_transactions_table_column_widths)
            return
        if tab_name in {"tab_accounts", "tab_currencies"}:
            QTimer.singleShot(0, self._refresh_visible_table_column_widths)
            QTimer.singleShot(50, self._refresh_visible_table_column_widths)
            return
        if tab_name == "tab_exchange_rates":
            if not self.exchange_rates_loaded:
                self.load_exchange_rates_table()
            QTimer.singleShot(0, self._refresh_visible_table_column_widths)
            QTimer.singleShot(50, self._refresh_visible_table_column_widths)
            return
        if tab_name == "tab_charts":
            if not self._charts_initialized:
                self._charts_initialized = True
                self._update_finance_chart()
            return
        if tab_name == "tab_reports":
            self.on_generate_report(refresh_summary=True)

    @requires_database()
    def on_translate_with_ai(self) -> None:
        """Translate missing transaction descriptions into English via BotHub."""
        if self.db_manager is None:
            return
        limit = self._finance_transactions_translate_descriptions_limit()
        descriptions = self.db_manager.get_unique_transaction_descriptions_missing_description_en(limit=limit)
        if not descriptions:
            self._report_transaction_translate_completion()
            return
        known = self.db_manager.lookup_existing_description_en_for_descriptions(descriptions)
        filled = self._commit_transaction_translations(known, show_completion=False)
        descriptions_for_ai = [description for description in descriptions if description not in known]
        if not descriptions_for_ai:
            self._report_transaction_translate_completion(
                prefix=f"Filled {filled} unique description(s) from existing database translations."
            )
            return
        try:
            prompt_text = build_prompt(
                self._app_config,
                "finance_transactions_translate_descriptions",
                {"TRANSACTION_DESCRIPTIONS": "\n".join(descriptions_for_ai)},
            )
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        def on_success(response_text: str) -> None:
            self._show_transaction_translate_preview(
                descriptions_for_ai,
                response_text,
                limit=limit,
                filled_from_existing=filled,
            )

        run_bothub_request(
            self,
            self._app_config,
            prompt_text,
            on_success,
            toast_message="Translating descriptions…",
            is_busy=lambda: self._bothub_state.worker is not None,
            state=self._bothub_state,
        )

    def set_chart_all_time(self) -> None:
        """Set chart date range from the first transaction to today."""
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, is_all_time=True)

    def set_chart_last_month(self) -> None:
        """Set chart start date to one month ago and end date to today."""
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, months=1)

    def set_chart_last_week(self) -> None:
        """Set chart start date to one week ago and end date to today."""
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, days=7)

    def set_chart_last_year(self) -> None:
        """Set chart start date to one year ago and end date to today."""
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, years=1)

    def set_presentation_mode(self, *, enabled: bool) -> None:
        """Switch between the real finance database and a temporary fake one."""
        if enabled == self.presentation_mode:
            return
        if self.db_manager is not None:
            self.db_manager.close()
            self.db_manager = None
        self.presentation_mode = enabled
        self._init_database()
        apply_presentation_window_title(self, enabled=enabled)
        sync_presentation_mode_action(self)
        self.update_all()

    def set_today_date(self) -> None:
        """Set today's date in all date fields."""
        today_qdate: QDate = QDate.currentDate()
        self.dateEdit.setDate(today_qdate)
        self.dateEdit_exchange.setDate(today_qdate)

    def showEvent(self, event: QShowEvent) -> None:  # noqa: N802
        """Show the floating AI screenshot control with the Finance window."""
        super().showEvent(event)
        self._sync_ai_screenshot_fab_from_settings()

    @requires_database(is_show_warning=False)
    def show_tables(self) -> None:
        """Populate all QTableViews using database manager methods (except exchange rates — lazy loaded)."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Load essential tables only (exclude exchange_rates)
            self._load_essential_tables()

            # Exchange rates table loaded lazily on first tab access

        except Exception as e:
            logger.exception("Error showing tables")
            message_box.warning(self, "Database Error", f"Failed to load tables: {e}")

    @requires_database(is_show_warning=False)
    def update_all(self) -> None:
        """Refresh all tables and comboboxes."""
        self._ui_refresh_scheduler.stop()
        # Load essential tables
        self._load_essential_tables()
        self._update_comboboxes()
        self.update_filter_comboboxes()
        self.set_today_date()
        self._mark_summary_dirty()
        self._refresh_summary_if_needed()

        # If exchange rates tab is currently active, reload the data
        if self._is_current_tab("tab_exchange_rates"):
            self.load_exchange_rates_table()
        else:
            # Mark exchange rates as not loaded to force reload when tab is accessed
            self.exchange_rates_loaded = False

        # Clear forms
        self._clear_all_forms()

    @requires_database(is_show_warning=False)
    def update_filter_comboboxes(self) -> None:
        """Update filter comboboxes with current data."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            populate_transactions_category_filter(
                self.comboBox_filter_category,
                self.db_manager.get_categories_with_icons_by_type(0),
                self.db_manager.get_categories_with_icons_by_type(1),
            )
            populate_transactions_currency_filter(
                self.comboBox_filter_currency,
                self.db_manager.get_all_currencies(),
            )

        except Exception:
            logger.exception("Error updating filter comboboxes")

    @requires_database()
    def update_summary_labels(self) -> None:
        """Update Quick Summary / today and yesterday labels using natural per-currency amounts."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            db = self.db_manager
            default_currency_info = db.get_currency_by_code(db.get_default_currency())
            currency_symbol: str = default_currency_info[2] if default_currency_info else "₽"

            income_minor: dict[int, int]
            expense_minor: dict[int, int]
            income_minor, expense_minor = db.get_cumulative_income_expense_minor_by_currency()

            def _currency_sort_key(cid: int) -> str:
                cur = db.get_currency_by_id(cid)
                return cur[0] if cur else f"#{cid}"

            income_lines: list[str] = []
            for cid in sorted(income_minor, key=_currency_sort_key):
                minor = income_minor[cid]
                if minor == 0:
                    continue
                cur = db.get_currency_by_id(cid)
                code = cur[0] if cur else str(cid)
                sym = cur[2] if cur else ""
                major = db.convert_from_minor_units(minor, cid)
                formatted_major = format_amount(f"{major:.2f}")
                income_lines.append(f"{code}: {with_currency(formatted_major, sym)}")
            income_text = (
                "Total Income:\n" + "\n".join(income_lines)
                if income_lines
                else f"Total Income:\n{format_amount_with_currency('0.00', currency_symbol)}"
            )
            self.label_total_income.setText(income_text)

            expense_lines: list[str] = []
            for cid in sorted(expense_minor, key=_currency_sort_key):
                minor = expense_minor[cid]
                if minor == 0:
                    continue
                cur = db.get_currency_by_id(cid)
                code = cur[0] if cur else str(cid)
                sym = cur[2] if cur else ""
                major = db.convert_from_minor_units(minor, cid)
                formatted_major = format_amount(f"{major:.2f}")
                expense_lines.append(f"{code}: {with_currency(formatted_major, sym)}")
            expense_text = (
                "Total Expenses:\n" + "\n".join(expense_lines)
                if expense_lines
                else f"Total Expenses:\n{format_amount_with_currency('0.00', currency_symbol)}"
            )
            self.label_total_expenses.setText(expense_text)

            today: date = datetime.now(UTC).astimezone().date()
            today_str: str = today.strftime("%Y-%m-%d")
            yesterday_str: str = (today - timedelta(days=1)).strftime("%Y-%m-%d")

            def _expense_lines_for_date(target_date: str) -> list[str]:
                expense_minor_by_date = db.get_expense_minor_by_currency_for_date(target_date)

                lines: list[str] = []
                for cid in sorted(expense_minor_by_date, key=_currency_sort_key):
                    minor = expense_minor_by_date[cid]
                    if minor == 0:
                        continue
                    cur = db.get_currency_by_id(cid)
                    code = cur[0] if cur else str(cid)
                    sym = cur[2] if cur else ""
                    major = db.convert_from_minor_units(minor, cid)
                    formatted_major = format_amount(f"{major:.2f}")
                    lines.append(f"{code}: {with_currency(formatted_major, sym)}")
                return lines

            expense_today_lines: list[str] = _expense_lines_for_date(today_str)
            zero_today = format_amount_with_currency("0.00", currency_symbol)
            if expense_today_lines:
                self.label_today_expense.setText("\n".join(expense_today_lines))
            else:
                self.label_today_expense.setText(zero_today)

            expense_yesterday_lines: list[str] = _expense_lines_for_date(yesterday_str)
            if expense_yesterday_lines:
                self.label_yesterday_expense.setText("\n".join(expense_yesterday_lines))
            else:
                self.label_yesterday_expense.setText(format_amount_with_currency("0.00", currency_symbol))

        except Exception:
            logger.exception("Error updating summary labels")
            # Set default values on error
            self.label_total_income.setText(f"Total Income: {format_amount_with_currency('0.00', '₽')}")
            self.label_total_expenses.setText(f"Total Expenses: {format_amount_with_currency('0.00', '₽')}")
            self.label_today_expense.setText(format_amount_with_currency("0.00", "₽"))
            self.label_yesterday_expense.setText(format_amount_with_currency("0.00", "₽"))

    def _account_id_from_table_index(self, index: QModelIndex) -> int | None:
        """Return account database ID for an accounts table model index."""
        if not index.isValid():
            return None

        proxy_model = self.models.get("accounts")
        if proxy_model is None:
            return None

        source_model = proxy_model.sourceModel()
        if source_model is None or not isinstance(source_model, QStandardItemModel):
            return None

        source_index = proxy_model.mapToSource(index)
        if not source_index.isValid():
            return None

        row_id_item = source_model.verticalHeaderItem(source_index.row())
        if row_id_item is None:
            return None

        try:
            return int(row_id_item.text())
        except (TypeError, ValueError):
            return None

    def _add_average_salary_series_controls(self) -> None:
        """Add compact series checkboxes under the Average Salary chart."""
        row = QWidget()
        row.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Fixed)
        layout = QHBoxLayout(row)
        layout.setContentsMargins(8, 2, 8, 4)
        layout.setSpacing(16)

        monthly_check = QCheckBox("Average Monthly Income")
        monthly_check.setChecked(self._average_salary_show_monthly)
        annual_check = QCheckBox("Annual Income")
        annual_check.setChecked(self._average_salary_show_annual)

        layout.addWidget(monthly_check)
        layout.addWidget(annual_check)
        layout.addStretch(1)

        monthly_check.toggled.connect(self._on_average_salary_series_controls_changed)
        annual_check.toggled.connect(self._on_average_salary_series_controls_changed)
        self._average_salary_monthly_check = monthly_check
        self._average_salary_annual_check = annual_check
        self.verticalLayout_charts_content.addWidget(row, 0)

    def _add_chart_canvas(self, fig: Figure, *, stats_text: str = "") -> None:
        from harrix_swiss_knife.apps.common.chart_hover import create_chart_canvas  # noqa: PLC0415

        canvas = create_chart_canvas(fig)
        finish_chart_layout(fig)
        self.verticalLayout_charts_content.addWidget(canvas, stretch=1)
        if stats_text:
            self._add_stats_caption(self.verticalLayout_charts_content, stats_text)
        canvas.draw()

    def _add_record(
        self,
        entity_name: str,
        get_and_validate: Callable[[], tuple[str | None, Any]],
        add_db: Callable[[Any], bool],
        on_success: Callable[[Any], None],
    ) -> None:
        """Run add-record flow: validate form data, call DB add, run on_success or show errors.

        Args:

        - `entity_name` (`str`): Name for error messages (e.g. `account`).
        - `get_and_validate` (`Callable`): Returns (error_message_or_None, data).
        - `add_db` (`Callable`): Takes data, returns `True` if add succeeded.
        - `on_success` (`Callable`): Called with data when add succeeded.

        """
        error_msg, data = get_and_validate()
        if error_msg:
            self._show_error("Error", error_msg)
            return
        try:
            if add_db(data):
                on_success(data)
            else:
                if entity_name == "account" and self.db_manager is not None and isinstance(data, tuple) and data:
                    name = str(data[0]).strip()
                    if name:
                        rows = self.db_manager.get_rows(
                            """
                            SELECT a.balance, c.symbol, c._id
                            FROM accounts a
                            JOIN currencies c ON a._id_currencies = c._id
                            WHERE a.name = :name
                            """,
                            {"name": name},
                        )
                        if rows:
                            balance_minor = int(rows[0][0])
                            symbol = str(rows[0][1] or "")
                            currency_id = int(rows[0][2])
                            balance_major = self.db_manager.convert_from_minor_units(balance_minor, currency_id)
                            self._show_error(
                                "Error",
                                f"The account name must be unique.\n"
                                f"An account with the name “{name}” already exists.\n"
                                f"Balance: {with_currency(f'{balance_major:,.2f}', symbol)}",
                            )
                            return

                self._show_error("Error", f"Failed to add {entity_name}")
        except Exception as e:
            self._show_db_error(f"Failed to add {entity_name}: {e}")

    def _add_transaction_row_to_standard_items(self, index: QModelIndex) -> None:
        """Add description/category from a transactions table row into standard_items."""
        if not index.isValid() or self.db_manager is None:
            return
        model = self.tableView_transactions.model()
        if model is None:
            return
        description = str(model.data(model.index(index.row(), 0)) or "").strip()
        description_en = str(model.data(model.index(index.row(), 1)) or "").strip()
        category_value = str(model.data(model.index(index.row(), 3)) or "").strip()
        if not description:
            message_box.warning(self, "Error", "Selected row has empty description")
            return
        category_name = self._clean_category_display_name(category_value)
        if not category_name:
            message_box.warning(self, "Error", "Selected row has no category")
            return
        category_id = self.db_manager.get_id("categories", "name", category_name)
        if category_id is None:
            message_box.warning(self, "Error", f"Category '{category_name}' not found")
            return
        ok, action = self.db_manager.upsert_standard_item(description, int(category_id), description_en)
        if not ok:
            message_box.warning(self, "Error", "Failed to add standard item")
            return
        self._update_autocomplete_data()
        if action == "added":
            message = f"Added to Standard Items: {description}"
        elif action == "updated":
            message = f"Updated Standard Item: {description}"
        else:
            message = f"Already in Standard Items: {description}"
        toast = toast_notification.ToastNotification(message, duration=2000, parent=self)
        toast.present()

    def _after_table_data_changed(
        self,
        table_name: str,
        top_left: QModelIndex,
        bottom_right: QModelIndex,
    ) -> None:
        """Recalculate transaction day totals in the current model only."""
        if table_name != "transactions":
            return
        self._refresh_transaction_day_totals_after_edit(top_left, bottom_right)

    def _ai_screenshot_fab_should_show(self) -> bool:
        """Return whether the floating screenshot button should be visible now."""
        if self._is_closing or self._ai_screenshot_fab is None:
            return False
        if not load_fab_enabled():
            return False
        if not self.isVisible() or self.isMinimized():
            return False
        return self._is_current_tab("tab_transactions")

    def _append_colored_rows_to_model(
        self,
        model: QStandardItemModel,
        transformed_data: list[list],
        id_column: int = -2,
    ) -> None:
        """Append colored table rows to an existing source model."""
        start_row_idx: int = model.rowCount()
        for row_offset, row in enumerate(transformed_data):
            row_idx: int = start_row_idx + row_offset
            row_color: QColor = row[-1]
            row_id: int = row[id_column]
            items: list[QStandardItem] = []
            display_data: list = row[:-2]

            for value in display_data:
                item: QStandardItem = QStandardItem(str(value) if value is not None else "")
                set_day_band(item, row_color)
                items.append(item)

            model.appendRow(items)
            model.setVerticalHeaderItem(row_idx, day_band_id_item(row_id, row_color))

    def _append_transformed_rows_to_model(
        self,
        model: QStandardItemModel,
        transformed_data: list[list],
        id_column: int = -4,
    ) -> None:
        """Append transformed transaction rows to an existing source model."""
        start_row_idx: int = model.rowCount()
        category_column = 3
        for row_offset, row in enumerate(transformed_data):
            row_idx: int = start_row_idx + row_offset
            row_color: QColor = row[-1]
            category_lucide = str(row[-2] or "")
            category_emoji = str(row[-3] or "")
            row_id: int = row[id_column]
            items: list[QStandardItem] = []
            display_data: list = row[:-4]

            for col_idx, value in enumerate(display_data):
                item: QStandardItem = QStandardItem(str(value) if value is not None else "")
                set_day_band(item, row_color)

                if col_idx == self._TRANSACTION_AMOUNT_COLUMN:
                    original_value: str = (
                        str(value).replace("-", "") if value and str(value).startswith("-") else str(value)
                    )
                    item.setData(original_value, Qt.ItemDataRole.UserRole)

                if col_idx == category_column and (category_emoji or category_lucide):
                    item.setData(category_emoji, ICON_ROLE)
                    item.setData(category_lucide, ICON_LUCIDE_ROLE)
                    item.setIcon(category_lucide_icon(category_emoji, lucide_name=category_lucide))

                if col_idx == len(display_data) - 1:
                    item.setFlags(item.flags() & ~Qt.ItemFlag.ItemIsEditable)

                items.append(item)

            model.appendRow(items)
            model.setVerticalHeaderItem(row_idx, day_band_id_item(row_id, row_color))

    def _apply_background_transaction_translate_response(
        self,
        response_text: str,
        descriptions_for_ai: list[str],
    ) -> None:
        """Parse a silent BotHub response, commit matches, then continue or stop."""
        if not isValid(self) or self._is_closing or self.db_manager is None:
            # Window may already be torn down; never touch statusBar after close.
            return

        translations = align_translations_to_descriptions(
            descriptions_for_ai,
            parse_transaction_translate_response(response_text),
        )
        if not translations:
            self._on_background_transaction_translate_failed()
            return

        self._commit_transaction_translations(translations, show_completion=False)
        self._clear_background_transaction_translate_status()

        remaining = self.db_manager.count_transactions_missing_description_en()
        if remaining > 0:
            self._arm_background_transaction_translate_timer()
        else:
            self._stop_background_transaction_translate_timer()

    def _apply_category_suggestions(self, category_names: list[str]) -> None:
        """Show Use buttons on suggested category rows in `listView_categories`."""
        self._category_suggest_delegate.set_suggested_categories(category_names)
        self.listView_categories.doItemsLayout()
        self.listView_categories.viewport().update()

    def _apply_charts_exchange_splitter_sizes(self) -> None:
        """Restore Charts / Exchange Rates splitters (persisted via layout chrome)."""
        if getattr(self, "_is_closing", False):
            return
        for apply_name in ("_apply_finance_rates_splitter_sizes", "_apply_finance_charts_splitter_sizes"):
            apply_sizes = getattr(self, apply_name, None)
            if callable(apply_sizes):
                apply_sizes()

    def _apply_currency_axis_scale(
        self,
        ax: Any,
        values: list[float],
        currency_symbol: str,
        axis_noun: str,
    ) -> str:
        """Label Y axis with k/mln when values are large; data stay unscaled."""
        from matplotlib.ticker import FuncFormatter  # noqa: PLC0415

        max_abs = max((abs(v) for v in values), default=0.0)
        divisor, unit = choose_currency_axis_scale(max_abs)
        if divisor == 1.0:
            return f"{axis_noun} ({currency_symbol})"

        def _fmt(value: float, _pos: int) -> str:
            scaled = value / divisor
            return f"{scaled:,.2f}".rstrip("0").rstrip(".")

        ax.yaxis.set_major_formatter(FuncFormatter(_fmt))
        return f"{axis_noun}, {unit} {currency_symbol}"

    def _apply_transactions_splitter_sizes(self) -> None:
        """Restore Transactions-tab splitter widths (persisted or defaults)."""
        # `install_transactions_entry_chrome` replaces this on the instance after setup.
        return

    def _arm_background_transaction_translate_timer(self) -> None:
        """Start or restart the 1-minute debounce before another silent translate pass."""
        if self._is_closing:
            return
        self._bg_tx_translate_timer.start(_BACKGROUND_TX_TRANSLATE_INTERVAL_MS)

    def _bind_exchange_rates_operations(self) -> None:
        """Expose exchange-rates controller methods on the window for existing slots."""
        ops = self._exchange_rates
        for name in EXCHANGE_RATES_BOUND_METHODS:
            setattr(self, name, getattr(ops, name))

    def _calculate_exchange_loss(
        self,
        from_currency_id: int,
        to_currency_id: int,
        amount_from: float,
        amount_to: float,
        default_currency_id: int | None,
        fee: float = 0.0,
        use_date: str | None = None,
    ) -> float:
        """Calculate loss due to exchange rate difference.

        Args:

        - `from_currency_id` (`int`): Source currency ID
        - `to_currency_id` (`int`): Target currency ID
        - `amount_from` (`float`): Amount in source currency
        - `amount_to` (`float`): Amount in target currency
        - `default_currency_id` (`int | None`): Default currency ID for conversion
        - `fee` (`float`): Exchange fee in source currency
        - `use_date` (`str | None`): Date to use for rate calculation. If `None`, uses today's date

        Returns:

        - `float`: Loss amount in default currency (negative = loss, positive = profit)

        """
        return calc_exchange_loss(
            from_currency_id,
            to_currency_id,
            amount_from,
            amount_to,
            default_currency_id,
            self.db_manager,
            fee=fee,
            use_date=use_date,
        )

    def _calculate_total_accounts_balance(self) -> tuple[float, str]:
        """Calculate total balance across all accounts in default currency.

        Uses get_total_accounts_balance_in_currency for the total; builds details
        per currency for label_balance_account_details.

        Returns:

        - `tuple[float, str]`: (total_balance, formatted_details)

        """
        if not self._validate_database_connection() or self.db_manager is None:
            return 0.0, "Database not available"

        return format_total_accounts_balance_details(self.db_manager)

    def _can_net_negative_revisions(self, currency_id: int, diff_minor: int) -> bool:
        """Return whether recent Revision Expense rows can cover a positive diff."""
        if self.db_manager is None or diff_minor <= 0:
            return False
        revision_rows = self.db_manager.get_revision_expense_transactions(currency_id)
        return plan_revision_expense_consolidation_for_positive_diff(revision_rows, diff_minor) is not None

    def _category_form_label_from_index(self, index: QModelIndex) -> str | None:
        """Build form category status text from a list index (plain title)."""
        if not index.isValid() or bool(index.data(IS_SECTION_ROLE)):
            return None
        if not index.data(Qt.ItemDataRole.UserRole):
            return None
        title = index.data(Qt.ItemDataRole.DisplayRole)
        if not title:
            return None
        return str(title)

    @staticmethod
    def _chart_date_nums(x_values: list[datetime]) -> list[float]:
        return list(date2num(x_values))

    def _chart_type_uses_categories(self) -> bool:
        """Return whether the selected chart type filters by category list."""
        return (
            self.radioButton_expense_and_income.isChecked()
            or self.radioButton_expense_and_income_compare_last_years.isChecked()
            or self.radioButton_type_of_chart_expense_share.isChecked()
            or self.radioButton_type_of_chart_category.isChecked()
            or self.radioButton_type_of_chart_compare_last.isChecked()
            or self.radioButton_type_of_chart_compare_same_months.isChecked()
            or self.radioButton_type_of_chart_compare_last_years.isChecked()
        )

    def _clean_category_display_name(self, category_value: str) -> str:
        """Strip emoji / income marker from a category cell display value."""
        return strip_category_display_value(category_value)

    def _cleanup_balance_check_worker(self) -> None:
        """Release the balance check worker after the thread finishes."""
        worker = getattr(self, "_balance_check_worker", None)
        if worker is not None:
            worker.deleteLater()
            self._balance_check_worker = None
        self.pushButton_balance_check.setEnabled(True)

    def _clear_all_forms(self) -> None:
        """Clear all input forms."""
        # Transaction form
        self.doubleSpinBox_amount.setValue(100.0)
        self._category_suggest_timer.stop()
        self.lineEdit_description.clear()
        self.lineEdit_tag.clear()
        self._unpin_category(clear_selection=True)
        self._clear_category_suggestions()

        # Exchange form
        self._clear_exchange_form()

    def _clear_background_transaction_translate_status(self) -> None:
        """Clear the silent-translate status bar message when it is ours."""
        if not isValid(self) or self._is_closing:
            return
        status_bar = self.statusBar()
        if status_bar is None:
            return
        if is_owned_status_message(status_bar.currentMessage(), _BACKGROUND_TX_TRANSLATE_STATUS):
            status_bar.clearMessage()

    def _clear_category_selection(self) -> None:
        """Clear selected category, or re-apply a fixed category when pinned."""
        fixed = getattr(self, "_fixed_category_name", None)
        if isinstance(fixed, str) and fixed.strip():
            self._select_category_by_name(fixed)
            return
        refresh_category_state_label(self, None)
        selection_model = self.listView_categories.selectionModel()
        if selection_model is not None:
            selection_model.blockSignals(True)  # noqa: FBT003
            selection_model.clear()
            selection_model.setCurrentIndex(QModelIndex(), QItemSelectionModel.SelectionFlag.NoUpdate)
            selection_model.blockSignals(False)  # noqa: FBT003
        self.listView_categories.setCurrentIndex(QModelIndex())

    def _clear_category_suggestions(self) -> None:
        """Hide Use suggestion buttons in `listView_categories`."""
        self._category_suggest_delegate.clear_suggestions()
        self.listView_categories.doItemsLayout()
        self.listView_categories.viewport().update()

    def _clear_exchange_form(self) -> None:
        """Clear the exchange addition form."""
        self.doubleSpinBox_exchange_from.setValue(100.0)
        self.doubleSpinBox_exchange_to.setValue(73.5)
        self.doubleSpinBox_exchange_rate.setValue(73.5)
        self.doubleSpinBox_exchange_fee.setValue(0.0)
        self.lineEdit_exchange_description.clear()

    def _clear_layout(self, layout: QLayout, *, close_matplotlib_figures: bool = True) -> None:
        """Clear all widgets from the specified layout.

        Args:

        - `layout` (`QLayout`): The layout to clear.
        - `close_matplotlib_figures` (`bool`): When `True`, clear and close Matplotlib canvases.

        """
        while layout.count():
            child = layout.takeAt(0)
            if child is not None:
                widget = child.widget()
                if widget is not None:
                    # Special handling for matplotlib canvas
                    if close_matplotlib_figures and hasattr(widget, "figure"):
                        try:
                            # Mark canvas as being deleted to prevent new updates
                            widget.deleting = True  # ty: ignore[invalid-assignment]
                            # Clear the figure first
                            widget.figure.clear()
                            # Close the canvas properly
                            widget.close()
                            # Force garbage collection
                            gc.collect()
                        except Exception:
                            logger.exception("Error while clearing matplotlib canvas")
                    widget.deleteLater()

    def _close_balance_check_toast(self) -> None:
        """Close the balance-check countdown toast if it is open."""
        toast = getattr(self, "_balance_check_toast", None)
        if toast is not None:
            toast.close()
            self._balance_check_toast = None

    def _close_chart_build_toast(self) -> None:
        """Close the chart-building countdown toast if it is open."""
        toast = getattr(self, "_chart_build_toast", None)
        if toast is not None:
            toast.close()
            self._chart_build_toast = None

    def _commit_transaction_translations(
        self,
        translations: dict[str, str],
        *,
        show_completion: bool = True,
        prefix: str = "",
    ) -> int:
        """Write description-to-English mappings to untranslated transactions."""
        if self.db_manager is None or not translations:
            if show_completion:
                self._report_transaction_translate_completion(prefix=prefix)
            return 0
        updated = 0
        failed: list[str] = []
        for description, description_en in translations.items():
            if self.db_manager.update_transaction_description_en_by_description(description, description_en):
                updated += 1
            else:
                failed.append(description)
        self._load_transactions_page(reset=True)
        if show_completion:
            result_parts = [prefix] if prefix else []
            if updated:
                result_parts.append(f"Updated English descriptions for {updated} unique transaction description(s).")
            if failed:
                preview = ", ".join(failed[: self._TRANSLATION_FAILURE_PREVIEW_LIMIT])
                suffix = "…" if len(failed) > self._TRANSLATION_FAILURE_PREVIEW_LIMIT else ""
                result_parts.append(f"Database update failed ({len(failed)}): {preview}{suffix}")
            self._report_transaction_translate_completion(prefix="\n\n".join(result_parts))
        return updated

    def _connect_signals(self) -> None:
        """Connect UI signals to their handlers."""
        self._connect_exit_about_actions()

        # Main transaction signals
        self.pushButton_add.clicked.connect(self.on_add_transaction)
        self.pushButton_add_as_text_with_ai.clicked.connect(self.on_add_as_text_with_ai)
        self.action_transactions_translate_with_ai.triggered.connect(self.on_translate_with_ai)
        self.action_transactions_refresh.triggered.connect(self.update_all)
        self.action_transactions_show_all_records.triggered.connect(self.on_show_all_records_clicked)
        self.action_standard_items.triggered.connect(self.on_standard_items)
        self.action_categories.triggered.connect(self.on_categories)
        self.action_currencies.triggered.connect(self.on_currencies)
        max_image_side = get_max_image_side(self._app_config)
        self._ai_image_drop_zone = ImagePicker(
            mode=ImagePickerMode.COMPACT,
            on_paths=self._on_add_as_text_with_ai_image_dropped,
            on_double_click=self.pushButton_add_as_text_with_ai.click,
            extra_drop_targets=[self.pushButton_add_as_text_with_ai],
            max_image_side=max_image_side,
            hint_text="Attach receipt · Ctrl+V",
        )
        self.verticalLayout_2.insertWidget(1, self._ai_image_drop_zone)
        ensure_fab_enabled_setting()
        self._ai_screenshot_fab = FinanceAiScreenshotFab(
            self._on_ai_screenshot_fab_clicked,
            on_enabled_changed=self._on_ai_screenshot_fab_enabled_changed,
        )
        install_line_edit_search_chrome(
            self.lineEdit_description,
            leading_icon="notepad-text",
            clear_tooltip="Clear description",
            on_clear=self.on_clear_description,
        )

        # Calculate amount from expression
        self.doubleSpinBox_amount.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.doubleSpinBox_amount.customContextMenuRequested.connect(self._show_amount_context_menu)
        self.comboBox_currency.currentTextChanged.connect(self._sync_amount_spin_limit)
        self._sync_amount_spin_limit()

        # Delete and refresh buttons for all tables
        tables_with_controls: dict[str, tuple[str, str]] = {
            "exchange_rates": ("pushButton_rates_delete", "pushButton_rates_refresh"),
        }

        for table_name, (delete_btn_name, refresh_btn_name) in tables_with_controls.items():
            delete_button = getattr(self, delete_btn_name)
            refresh_button = getattr(self, refresh_btn_name)

            # Special handling for exchange_rates delete button
            if table_name == "exchange_rates":
                delete_button.clicked.connect(self.on_delete_exchange_rates_by_days)
            else:
                delete_button.clicked.connect(partial(self.delete_record, table_name))

            refresh_button.clicked.connect(self.update_all)

        self.action_add_account.triggered.connect(self.on_add_account)
        self.action_accounts_refresh.triggered.connect(self.update_all)
        self.action_accounts_delete.triggered.connect(self.on_delete_account)
        self.action_exchanges_refresh.triggered.connect(self.update_all)
        self.action_exchanges_delete.triggered.connect(self.on_delete_exchange)

        # Add buttons
        self.pushButton_balance_check.clicked.connect(self._on_balance_check_clicked)
        self.pushButton_exchange_add.clicked.connect(self.on_add_exchange)

        # Filter signals
        self.pushButton_clear_filter.clicked.connect(self.clear_filter)
        self.comboBox_filter_type.currentIndexChanged.connect(self.apply_filter)
        self.comboBox_filter_category.currentIndexChanged.connect(self.apply_filter)
        self.comboBox_filter_currency.currentIndexChanged.connect(self.apply_filter)
        install_line_edit_search_chrome(self.lineEdit_filter_description, clear_tooltip="Clear filter")
        self.lineEdit_filter_description.textChanged.connect(self._schedule_description_filter)
        self.dateEdit_filter_from.dateChanged.connect(self.apply_filter)
        self.dateEdit_filter_to.dateChanged.connect(self.apply_filter)
        self.checkBox_use_date_filter.toggled.connect(self._on_use_date_filter_toggled)

        # Chart type radios + shared toolbar (period / dates / compare).
        self._ensure_finance_heatmap_chart_radio()
        self._ensure_income_minus_expense_chart_radio()
        self._ensure_expense_share_chart_radio()
        self.radioButton_type_of_chart_balance.toggled.connect(self._update_finance_chart)
        self.radioButton_type_of_chart_balance_compare_last_years.toggled.connect(self._update_finance_chart)
        self.radioButton_expense_and_income.toggled.connect(self._update_finance_chart)
        self.radioButton_type_of_chart_income_minus_expense.toggled.connect(self._update_finance_chart)
        self.radioButton_expense_and_income_compare_last_years.toggled.connect(self._update_finance_chart)
        self.radioButton_type_of_chart_expense_share.toggled.connect(self._update_finance_chart)
        self.radioButton_type_of_chart_category.toggled.connect(self._update_finance_chart)
        self.radioButton_type_of_chart_compare_last.toggled.connect(self._update_finance_chart)
        self.radioButton_type_of_chart_compare_same_months.toggled.connect(self._update_finance_chart)
        self.radioButton_type_of_chart_compare_last_years.toggled.connect(self._update_finance_chart)
        self.radioButton_type_of_chart_average_salary.toggled.connect(self._update_finance_chart)
        self.radioButton_type_of_chart_heatmap.toggled.connect(self._update_finance_chart)
        self.checkBox_chart_show_labels.toggled.connect(self._update_finance_chart)
        self._install_chart_toolbar()

        self.list_chart_categories.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        self.list_chart_categories.setItemDelegate(LucideCheckableItemDelegate(self.list_chart_categories))
        self.list_chart_categories.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.list_chart_categories.customContextMenuRequested.connect(self._show_chart_categories_context_menu)
        self.pushButton_select_all.clicked.connect(partial(self._set_chart_categories_check_state, checked=True))
        self.pushButton_select_deselect_all.clicked.connect(
            partial(self._set_chart_categories_check_state, checked=False)
        )
        self.pushButton_select_only_expense.clicked.connect(self.on_select_only_expense_chart_categories)
        self.pushButton_select_only_income.clicked.connect(self.on_select_only_income_chart_categories)

        # Exchange signals
        self.pushButton_calculate_exchange.clicked.connect(self.on_calculate_exchange)
        self.pushButton_calculate_fee.clicked.connect(self.on_calculate_fee)

        # Rate signals
        self.pushButton_exchange_update.clicked.connect(self.on_update_exchange_rates)

        # Exchange rates chart signals
        self.comboBox_exchange_rates_currency.currentIndexChanged.connect(self.on_exchange_rates_currency_changed)
        self.pushButton_exchange_rates_last_month.clicked.connect(self.on_exchange_rates_last_month)
        self.pushButton_exchange_rates_last_year.clicked.connect(self.on_exchange_rates_last_year)
        self.pushButton_exchange_rates_all_time.clicked.connect(self.on_exchange_rates_all_time)

        # Auto-update chart when dates change
        self.dateEdit_exchange_rates_from.dateChanged.connect(self.on_exchange_rates_update)
        self.dateEdit_exchange_rates_to.dateChanged.connect(self.on_exchange_rates_update)

        # Exchange item update signals
        self.comboBox_exchange_item_update.currentIndexChanged.connect(self.on_exchange_item_update_changed)
        self.dateEdit_exchange_item_update.dateChanged.connect(self.on_exchange_item_update_changed)
        self.pushButton_exchange_item_update.clicked.connect(self.on_exchange_item_update_button_clicked)

        # Exchange rates filter signals
        self.pushButton_filter_exchange_rates_apply.clicked.connect(self.on_filter_exchange_rates_apply)
        self.pushButton_filter_exchange_rates_clear.clicked.connect(self.on_filter_exchange_rates_clear)

        # Report signals
        self.listView_report_type.clicked.connect(lambda _idx: self.on_generate_report())

        # Add context menu for transactions table
        self.tableView_transactions.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.tableView_transactions.customContextMenuRequested.connect(self._show_transactions_context_menu)

        self.tableView_accounts.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.tableView_accounts.customContextMenuRequested.connect(self._show_accounts_table_context_menu)
        self.tableView_exchange.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.tableView_exchange.customContextMenuRequested.connect(self._show_exchanges_table_context_menu)

        # Install event filter to track mouse events on transactions table
        self.tableView_transactions.viewport().installEventFilter(self)

        # Load more transactions when scrolling near the bottom
        self.tableView_transactions.verticalScrollBar().valueChanged.connect(self._on_transactions_scroll)

        # Load more exchange rates when scrolling near the bottom
        self.tableView_exchange_rates.verticalScrollBar().valueChanged.connect(self._on_exchange_rates_scroll)

        # Add selection signal for transactions table to copy data to form fields
        # This will be connected after the model is set in _load_transactions_table

        # Tab change signal
        self.tabWidget.currentChanged.connect(self.on_tab_changed)

        # Enter key handling for doubleSpinBox_amount
        self.doubleSpinBox_amount.installEventFilter(self)

        # Enter key handling for dateEdit
        self.dateEdit.installEventFilter(self)

        # Enter / double-click / trailing icon for lineEdit_tag
        self.lineEdit_tag.installEventFilter(self)
        self._install_tag_entry_picker()

        # Enter key handling for lineEdit_description
        self.lineEdit_description.installEventFilter(self)

        # Enter key handling for pushButton_add
        self.pushButton_add.installEventFilter(self)

    def _connect_transaction_selection_signal(self) -> None:
        """Connect transaction table selection to the form-fill handler (after model reload)."""
        selection_model = self.tableView_transactions.selectionModel()
        if selection_model is None:
            return
        old_selection_model = self._transaction_selection_selection_model
        if old_selection_model is not None:
            with contextlib.suppress(TypeError, RuntimeError):
                old_selection_model.currentChanged.disconnect(self._on_transaction_selection_changed)
            with contextlib.suppress(TypeError, RuntimeError):
                old_selection_model.selectionChanged.disconnect(self._update_transactions_selection_status)
        selection_model.currentChanged.connect(self._on_transaction_selection_changed)
        selection_model.selectionChanged.connect(self._update_transactions_selection_status)
        self._transaction_selection_selection_model = selection_model
        self._update_transactions_selection_status()

    def _copy_test_balance_to_clipboard(self, summary_lines: list[str], natural_rows: list[dict[str, Any]]) -> None:
        """Copy test balance summary and currency table to clipboard."""
        if self.db_manager is None:
            return
        lines: list[str] = []
        lines.extend(summary_lines)
        lines.append("")
        lines.append("--- By currency (no FX) ---")
        for item in natural_rows:
            cid = int(item["currency_id"])
            j_maj = self.db_manager.convert_from_minor_units(int(item["journal_minor"]), cid)
            a_maj = self.db_manager.convert_from_minor_units(int(item["accounts_minor"]), cid)
            d_maj = self.db_manager.convert_from_minor_units(int(item["diff_minor"]), cid)
            lines.append(
                f"{item['code']} ({item['symbol']}): "
                f"journal {with_currency(f'{j_maj:,.2f}', item['symbol'])}, "
                f"accounts {with_currency(f'{a_maj:,.2f}', item['symbol'])}, "
                f"diff {with_currency(f'{d_maj:,.2f}', item['symbol'])}"
            )
        text = "\n".join(lines)
        clipboard = QApplication.clipboard()
        if clipboard is not None:
            clipboard.setText(text)

    def _create_table_model(
        self,
        data: list[list[str]],
        headers: list[str],
        id_column: int = 0,
    ) -> QSortFilterProxyModel:
        """Return a proxy model filled with data.

        Args:

        - `data` (`list[list[str]]`): The table data as a list of rows.
        - `headers` (`list[str]`): Column header names.
        - `id_column` (`int`): Index of the ID column. Defaults to `0`.

        Returns:

        - `QSortFilterProxyModel`: A filterable and sortable model with the data.

        """
        return create_table_proxy_model(data, headers, id_column=id_column)

    def _create_transactions_table_model(
        self,
        data: list[list],
        headers: list[str],
        id_column: int = -4,
    ) -> QSortFilterProxyModel:
        """Create a special model for transactions table with non-editable total column.

        Args:

        - `data` (`list[list]`): The table data with color information.
        - `headers` (`list[str]`): Column header names.
        - `id_column` (`int`): Index of the ID column. Defaults to `-4`
          (`…, id, emoji, lucide, color`).

        Returns:

        - `QSortFilterProxyModel`: A filterable and sortable model with colored data and non-editable total column.

        """
        model: QStandardItemModel = QStandardItemModel()
        model.setHorizontalHeaderLabels(headers)
        category_column = 3

        for row_idx, row in enumerate(data):
            # Trailing meta: id, DB emoji, optional Lucide override, day-band color.
            row_color: QColor = row[-1]
            category_lucide = str(row[-2] or "")
            category_emoji = str(row[-3] or "")
            row_id: int = row[id_column]

            items: list[QStandardItem] = []
            display_data: list = row[:-4]

            for col_idx, value in enumerate(display_data):
                item: QStandardItem = QStandardItem(str(value) if value is not None else "")
                set_day_band(item, row_color)

                if col_idx == self._TRANSACTION_AMOUNT_COLUMN:
                    original_value: str = (
                        str(value).replace("-", "") if value and str(value).startswith("-") else str(value)
                    )
                    item.setData(original_value, Qt.ItemDataRole.UserRole)

                if col_idx == category_column and (category_emoji or category_lucide):
                    item.setData(category_emoji, ICON_ROLE)
                    item.setData(category_lucide, ICON_LUCIDE_ROLE)
                    item.setIcon(category_lucide_icon(category_emoji, lucide_name=category_lucide))

                if col_idx == len(display_data) - 1:  # Last column
                    item.setFlags(item.flags() & ~Qt.ItemFlag.ItemIsEditable)

                items.append(item)

            model.appendRow(items)

            model.setVerticalHeaderItem(row_idx, day_band_id_item(row_id, row_color))

        proxy: QSortFilterProxyModel = RecordIdSortProxyModel()
        proxy.setSourceModel(model)
        return proxy

    def _dispose_ai_screenshot_fab(self) -> None:
        """Tear down the floating Add-with-AI screenshot control."""
        fab = self._ai_screenshot_fab
        self._ai_screenshot_fab = None
        if fab is None:
            return
        fab.hide_for_finance()
        fab.close()
        fab.deleteLater()

    def _dispose_models(self) -> None:
        """Detach all models from QTableView and delete them."""
        for key, model in self.models.items():
            if key in self.table_config:
                view: QTableView = self.table_config[key][0]
                view.setModel(None)
            if model is not None:
                model.deleteLater()
            self.models[key] = None

    def _draw_average_salary_by_year_chart(
        self,
        year_rows: list[tuple[str, float, float]],
        currency_symbol: str,
        *,
        year_start_month: int,
        year_start_day: int,
    ) -> None:
        """Draw average monthly income (and annual income) by fiscal year."""
        self._average_salary_year_rows = year_rows
        self._average_salary_currency_symbol = currency_symbol
        self._average_salary_year_start_month = year_start_month
        self._average_salary_year_start_day = year_start_day
        show_monthly = self._average_salary_show_monthly
        show_annual = self._average_salary_show_annual
        if not show_monthly and not show_annual:
            self._show_no_data_label(
                self.verticalLayout_charts_content,
                "Enable Average Monthly Income and/or Annual Income below",
            )
            self._add_average_salary_series_controls()
            return

        fig = themed_figure(figsize=(12, 6), dpi=100)
        ax = fig.add_subplot(111)
        labels = [label for label, _average, _annual in year_rows]
        averages = [average for _label, average, _annual in year_rows]
        annuals = [annual for _label, _average, annual in year_rows]
        x_positions = list(range(len(labels)))
        bar_width = 0.38 if show_monthly and show_annual else 0.6
        bars_to_annotate: list[Any] = []

        if show_monthly and show_annual:
            average_bars = ax.bar(
                [x - bar_width / 2 for x in x_positions],
                averages,
                width=bar_width,
                color=chart_series_color(0),
                label="Average Monthly Income",
            )
            annual_bars = ax.bar(
                [x + bar_width / 2 for x in x_positions],
                annuals,
                width=bar_width,
                color=chart_series_color(1),
                label="Annual Income",
            )
            bars_to_annotate.extend((average_bars, annual_bars))
        elif show_monthly:
            average_bars = ax.bar(
                x_positions,
                averages,
                width=bar_width,
                color=chart_series_color(0),
                label="Average Monthly Income",
            )
            bars_to_annotate.append(average_bars)
        else:
            annual_bars = ax.bar(
                x_positions,
                annuals,
                width=bar_width,
                color=chart_series_color(1),
                label="Annual Income",
            )
            bars_to_annotate.append(annual_bars)

        ax.set_xticks(x_positions)
        ax.set_xticklabels(labels, rotation=45, ha="right")
        ax.set_xlabel("Year", fontsize=CHART_LABEL_FONTSIZE)
        ax.set_ylabel(f"Amount ({currency_symbol})", fontsize=CHART_LABEL_FONTSIZE)
        if year_start_month == 1 and year_start_day == 1:
            title = "Average Salary by Year"
        else:
            title = f"Average Salary by Year (from {year_start_day:02d}.{year_start_month:02d})"
        ax.set_title(title, fontsize=CHART_TITLE_FONTSIZE, fontweight="bold")
        ax.legend(loc="upper left", fontsize=CHART_LEGEND_FONTSIZE)
        self._finish_finance_axes(ax)
        for bars in bars_to_annotate:
            for bar in bars:
                height = bar.get_height()
                ax.annotate(
                    f"{height:,.0f}",
                    xy=(bar.get_x() + bar.get_width() / 2, height),
                    xytext=(0, 3),
                    textcoords="offset points",
                    ha="center",
                    va="bottom",
                    fontsize=8,
                )
        finish_chart_layout(fig)
        self._add_chart_canvas(fig)
        self._add_average_salary_series_controls()

    def _draw_balance_chart(
        self,
        series: list[tuple[str, float]],
        period: str,
        currency_symbol: str,
        *,
        title: str = "Balance",
        axis_noun: str = "Balance",
        show_zero_line: bool = False,
        color_markers_by_sign: bool = False,
    ) -> None:
        fig = themed_figure(figsize=(12, 6), dpi=100)
        ax = fig.add_subplot(111)
        x_values = [datetime.fromisoformat(date_str).replace(tzinfo=UTC) for date_str, _value in series]
        y_values = [value for _date_str, value in series]
        x_nums = self._chart_date_nums(x_values)
        color = chart_series_color(0)
        danger = chart_danger_color()
        sparse = len(y_values) <= _SPARSE_CHART_MARKER_LIMIT
        if show_zero_line:
            ax.axhline(
                0.0,
                color=MUTED_TEXT,
                linewidth=1.5,
                linestyle="-",
                alpha=0.95,
                zorder=2,
            )
        if color_markers_by_sign:
            self._plot_signed_net_line_segments(
                ax,
                x_nums,
                y_values,
                positive_color=color,
                negative_color=danger,
            )
            pos_xy = [(x, y) for x, y in zip(x_nums, y_values, strict=True) if y >= 0]
            neg_xy = [(x, y) for x, y in zip(x_nums, y_values, strict=True) if y < 0]
            if pos_xy:
                ax.scatter(
                    [x for x, _y in pos_xy],
                    [y for _x, y in pos_xy],
                    color=color,
                    s=CHART_MARKERSIZE**2,
                    zorder=4,
                    edgecolors="white",
                    linewidths=0.6,
                )
            if neg_xy:
                ax.scatter(
                    [x for x, _y in neg_xy],
                    [y for _x, y in neg_xy],
                    color=danger,
                    s=CHART_MARKERSIZE**2,
                    zorder=4,
                    edgecolors="white",
                    linewidths=0.6,
                )
        else:
            ax.plot(
                x_nums,
                y_values,
                color=color,
                linewidth=CHART_LINEWIDTH,
                marker="o" if sparse else None,
                markersize=CHART_MARKERSIZE,
                zorder=3,
            )
        self._annotate_balance_chart_extrema(
            ax,
            series,
            x_nums,
            fig,
            period=period,
            currency_symbol=currency_symbol,
            point_color=color,
        )
        ax.set_xlabel("Period", fontsize=CHART_LABEL_FONTSIZE)
        y_label = self._apply_currency_axis_scale(ax, y_values, currency_symbol, axis_noun)
        ax.set_ylabel(y_label, fontsize=CHART_LABEL_FONTSIZE)
        ax.set_title(title, fontsize=CHART_TITLE_FONTSIZE, fontweight="bold")
        self._format_chart_x_axis(ax, x_values, period)
        self._finish_finance_axes(ax)
        stats = self._format_default_stats(y_values, currency_symbol) if len(y_values) > 1 else ""
        self._add_chart_canvas(fig, stats_text=stats)

    def _draw_balance_compare_last_years_chart(
        self,
        years_count: int,
        currency_symbol: str,
        transaction_rows: list[list[Any]],
        exchange_rows: list[list[Any]],
        chart_ctx: ChartComputeContext,
    ) -> None:
        """Draw month-end balance with one line per recent fiscal year."""
        if self.db_manager is None:
            return

        year_start_month = self._compare_last_years_start_month
        year_start_day = self._compare_last_years_start_day

        yearly_data, labels, colors = compute_balance_compare_last_years(
            transaction_rows,
            exchange_rows,
            self.db_manager,
            years_count,
            year_start_month=year_start_month,
            year_start_day=year_start_day,
            ctx=chart_ctx,
        )
        if not yearly_data or all(len(series) == 0 for series in yearly_data):
            self._show_no_data_label(self.verticalLayout_charts_content, "No data for the selected period")
            return

        max_period = max((series[-1][0] for series in yearly_data if series), default=1)
        if year_start_month == 1 and year_start_day == 1:
            chart_title = f"Balance (Last {years_count} years comparison)"
        else:
            chart_title = f"Balance (Last {years_count} years from {year_start_day:02d}.{year_start_month:02d})"

        fig = themed_figure(figsize=(12, 6), dpi=100)
        ax = fig.add_subplot(111)
        pending_current: list[tuple[list[tuple[int, float, str]], str, str]] = []
        for series, color, label in zip(yearly_data, colors, labels, strict=False):
            if not series:
                continue
            if "(Current)" in label:
                pending_current.append((series, color, label))
                continue
            self._plot_compare_flow_series_line(
                ax,
                series,
                fig,
                color=color,
                label=label,
                period="Months",
                currency_symbol=currency_symbol,
            )

        for series, color, label in pending_current:
            self._plot_compare_flow_series_line(
                ax,
                series,
                fig,
                color=color,
                label=label,
                period="Months",
                currency_symbol=currency_symbol,
                linestyle="-",
                linewidth=CHART_LINEWIDTH_EMPHASIS,
            )

        ax.set_xlim(1, max(max_period, 1))
        ticks = self._sparse_integer_ticks(max_period)
        ax.set_xticks(ticks)
        month_labels = fiscal_period_month_labels_by_index(
            datetime.now(UTC).astimezone().date(),
            "Months",
            year_start_month=year_start_month,
            year_start_day=year_start_day,
        )
        ax.set_xticklabels([month_labels.get(tick, str(tick)) for tick in ticks], rotation=45, ha="right")
        ax.set_xlabel("Month", fontsize=CHART_LABEL_FONTSIZE)
        ax.set_ylabel(f"Balance ({currency_symbol})", fontsize=CHART_LABEL_FONTSIZE)
        ax.set_title(chart_title, fontsize=CHART_TITLE_FONTSIZE, fontweight="bold")
        ax.legend(loc="best", fontsize=CHART_LEGEND_FONTSIZE)
        self._finish_finance_axes(ax)
        self._add_chart_canvas(fig)

    def _draw_category_chart(
        self,
        category_series: dict[str, list[tuple[str, float]]],
        period: str,
        currency_symbol: str,
    ) -> None:
        fig = themed_figure(figsize=(12, 6), dpi=100)
        ax = fig.add_subplot(111)
        x_values: list[datetime] = []
        x_nums: list[float] = []
        for index, (category_name, series) in enumerate(category_series.items()):
            if not series:
                continue
            if not x_values:
                x_values = [datetime.fromisoformat(date_str).replace(tzinfo=UTC) for date_str, _value in series]
                x_nums = self._chart_date_nums(x_values)
            y_values = [value for _date_str, value in series]
            color = chart_series_color(index)
            sparse = len(y_values) <= _SPARSE_CHART_MARKER_LIMIT
            ax.plot(
                x_nums,
                y_values,
                color=color,
                linewidth=CHART_LINEWIDTH,
                marker="o" if sparse else None,
                markersize=CHART_MARKERSIZE,
                label=category_name,
            )
            self._annotate_datetime_line_last_point(
                ax,
                x_values,
                x_nums,
                y_values,
                prefix=category_name,
                currency_symbol=currency_symbol,
                period=period,
            )
        ax.set_xlabel("Period", fontsize=CHART_LABEL_FONTSIZE)
        ax.set_ylabel(f"Amount ({currency_symbol})", fontsize=CHART_LABEL_FONTSIZE)
        ax.set_title("Category", fontsize=CHART_TITLE_FONTSIZE, fontweight="bold")
        if len(category_series) > 1:
            ax.legend(loc="upper left", fontsize=CHART_LEGEND_FONTSIZE)
        self._format_chart_x_axis(ax, x_values, period)
        self._finish_finance_axes(ax)
        all_values: list[float] = [value for series in category_series.values() for _date_str, value in series]
        stats = self._format_default_stats(all_values, currency_symbol) if len(all_values) > 1 else ""
        self._add_chart_canvas(fig, stats_text=stats)

    def _draw_compare_chart(
        self,
        mode: str,
        transaction_rows: list[list[Any]],
        chart_ctx: ChartComputeContext,
    ) -> None:
        if self.db_manager is None:
            return

        expense_names, income_names, all_names = self._get_checked_chart_categories()
        if not all_names:
            self._show_no_data_label(self.verticalLayout_charts_content, "Please select at least one category")
            return

        currency_symbol = self._get_default_currency_symbol()
        sections: list[tuple[str, int, set[str]]] = []
        if expense_names:
            sections.append(("Expense", 0, expense_names))
        if income_names:
            sections.append(("Income", 1, income_names))

        if not sections:
            self._show_no_data_label(self.verticalLayout_charts_content, "Please select at least one category")
            return

        compare_count = self.spinBox_compare_last.value()
        max_days_in_all_periods = 0
        rendered_any = False

        for section_title, category_type, selected_names in sections:
            if mode == "last":
                series_data, labels, colors = compute_cumulative_compare_last_months(
                    transaction_rows,
                    self.db_manager,
                    compare_count,
                    selected_names,
                    category_type,
                    ctx=chart_ctx,
                )
                chart_title = f"{section_title} (Last {compare_count} months comparison)"
                x_label = "Day of Month"
                default_max_x = 31
            elif mode == "last_years":
                year_start_month = self._compare_last_years_start_month
                year_start_day = self._compare_last_years_start_day
                series_data, labels, colors = compute_cumulative_compare_last_years(
                    transaction_rows,
                    self.db_manager,
                    compare_count,
                    selected_names,
                    category_type,
                    year_start_month=year_start_month,
                    year_start_day=year_start_day,
                    ctx=chart_ctx,
                )
                if year_start_month == 1 and year_start_day == 1:
                    chart_title = f"{section_title} (Last {compare_count} years comparison)"
                else:
                    chart_title = (
                        f"{section_title} (Last {compare_count} years from {year_start_day:02d}.{year_start_month:02d})"
                    )
                x_label = "Day of Year"
                default_max_x = 366
            else:
                selected_month = self.comboBox_compare_same_months.currentIndex() + 1
                series_data, labels, colors = compute_cumulative_compare_same_months(
                    transaction_rows,
                    self.db_manager,
                    compare_count,
                    selected_month,
                    selected_names,
                    category_type,
                    ctx=chart_ctx,
                )
                month_name = self.comboBox_compare_same_months.currentText()
                chart_title = f"{section_title} ({month_name} comparison)"
                x_label = "Day of Month"
                default_max_x = 31

            if not series_data or all(len(data) == 0 for data in series_data):
                continue

            rendered_any = True
            for data in series_data:
                if data:
                    max_days_in_all_periods = max(max_days_in_all_periods, data[-1][0])

            fig = themed_figure(figsize=(12, 6), dpi=100)
            ax = fig.add_subplot(111)
            self._plot_compare_series_on_axes(
                ax,
                series_data,
                labels,
                colors,
                max_x_limit=max_days_in_all_periods or default_max_x,
            )
            ax.set_xlabel(x_label, fontsize=CHART_LABEL_FONTSIZE)
            ax.set_ylabel(f"Cumulative Amount ({currency_symbol})", fontsize=CHART_LABEL_FONTSIZE)
            ax.set_title(chart_title, fontsize=CHART_TITLE_FONTSIZE, fontweight="bold")
            self._finish_finance_axes(ax)
            self._add_chart_canvas(fig)

        if not rendered_any:
            self._show_no_data_label(self.verticalLayout_charts_content, "No data for the selected period")

    def _draw_expense_income_chart(
        self,
        expense_series: list[tuple[str, float]] | None,
        income_series: list[tuple[str, float]] | None,
        period: str,
        currency_symbol: str,
    ) -> None:
        reference_series = expense_series or income_series
        if reference_series is None:
            return

        fig = themed_figure(figsize=(12, 6), dpi=100)
        ax = fig.add_subplot(111)
        x_values = [datetime.fromisoformat(date_str).replace(tzinfo=UTC) for date_str, _value in reference_series]
        x_nums = self._chart_date_nums(x_values)
        if expense_series is not None:
            expense_values = [value for _date_str, value in expense_series]
            expense_color = chart_danger_color()
            sparse = len(expense_values) <= _SPARSE_CHART_MARKER_LIMIT
            ax.plot(
                x_nums,
                expense_values,
                color=expense_color,
                linewidth=CHART_LINEWIDTH,
                marker="o" if sparse else None,
                markersize=CHART_MARKERSIZE,
                label="Expense",
            )
            self._annotate_balance_chart_extrema(
                ax,
                expense_series,
                x_nums,
                fig,
                period=period,
                currency_symbol=currency_symbol,
                point_color=expense_color,
            )
        if income_series is not None:
            income_values = [value for _date_str, value in income_series]
            income_color = chart_success_color()
            sparse = len(income_values) <= _SPARSE_CHART_MARKER_LIMIT
            ax.plot(
                x_nums,
                income_values,
                color=income_color,
                linewidth=CHART_LINEWIDTH,
                marker="o" if sparse else None,
                markersize=CHART_MARKERSIZE,
                label="Income",
            )
            self._annotate_balance_chart_extrema(
                ax,
                income_series,
                x_nums,
                fig,
                period=period,
                currency_symbol=currency_symbol,
                point_color=income_color,
            )
        ax.set_xlabel("Period", fontsize=CHART_LABEL_FONTSIZE)
        ax.set_ylabel(f"Amount ({currency_symbol})", fontsize=CHART_LABEL_FONTSIZE)
        ax.set_title("Expense and Income", fontsize=CHART_TITLE_FONTSIZE, fontweight="bold")
        ax.legend(loc="upper left", fontsize=CHART_LEGEND_FONTSIZE)
        self._format_chart_x_axis(ax, x_values, period)
        self._finish_finance_axes(ax)
        parts: list[str] = []
        if expense_series is not None:
            expense_values = [value for _date_str, value in expense_series]
            if len(expense_values) > 1:
                parts.append(f"Expense — {self._format_default_stats(expense_values, currency_symbol)}")
        if income_series is not None:
            income_values = [value for _date_str, value in income_series]
            if len(income_values) > 1:
                parts.append(f"Income — {self._format_default_stats(income_values, currency_symbol)}")
        self._add_chart_canvas(fig, stats_text="\n".join(parts))

    def _draw_expense_income_compare_last_years_chart(
        self,
        expense_names: set[str],
        income_names: set[str],
        period: str,
        currency_symbol: str,
        years_count: int,
        transaction_rows: list[list[Any]],
        chart_ctx: ChartComputeContext,
    ) -> None:
        if self.db_manager is None:
            return

        year_start_month = self._compare_last_years_start_month
        year_start_day = self._compare_last_years_start_day

        all_series: list[list[tuple[int, float, str]]] = []
        all_labels: list[str] = []
        all_colors: list[str] = []
        max_period = 0

        if expense_names:
            expense_data, expense_labels, expense_colors = compute_period_flow_compare_last_years(
                transaction_rows,
                self.db_manager,
                years_count,
                expense_names,
                0,
                period,
                year_start_month=year_start_month,
                year_start_day=year_start_day,
                ctx=chart_ctx,
            )
            for series, label, color in zip(expense_data, expense_labels, expense_colors, strict=False):
                if not series:
                    continue
                all_series.append(series)
                all_labels.append(f"Expense {label}")
                all_colors.append(color)
                max_period = max(max_period, series[-1][0])

        if income_names:
            income_data, income_labels, income_colors = compute_period_flow_compare_last_years(
                transaction_rows,
                self.db_manager,
                years_count,
                income_names,
                1,
                period,
                year_start_month=year_start_month,
                year_start_day=year_start_day,
                ctx=chart_ctx,
            )
            for series, label, color in zip(income_data, income_labels, income_colors, strict=False):
                if not series:
                    continue
                all_series.append(series)
                all_labels.append(f"Income {label}")
                all_colors.append(color)
                max_period = max(max_period, series[-1][0])

        if not all_series:
            self._show_no_data_label(self.verticalLayout_charts_content, "No data for the selected period")
            return

        if year_start_month == 1 and year_start_day == 1:
            chart_title = f"Expense and Income (Last {years_count} years comparison)"
        else:
            chart_title = (
                f"Expense and Income (Last {years_count} years from {year_start_day:02d}.{year_start_month:02d})"
            )

        fig = themed_figure(figsize=(12, 6), dpi=100)
        ax = fig.add_subplot(111)
        pending_current: list[tuple[list[tuple[int, float, str]], str, str]] = []
        for series, color, label in zip(all_series, all_colors, all_labels, strict=False):
            if "(Current)" in label:
                pending_current.append((series, color, label))
                continue
            self._plot_compare_flow_series_line(
                ax,
                series,
                fig,
                color=color,
                label=label,
                period=period,
                currency_symbol=currency_symbol,
            )

        for series, color, label in pending_current:
            self._plot_compare_flow_series_line(
                ax,
                series,
                fig,
                color=color,
                label=label,
                period=period,
                currency_symbol=currency_symbol,
                linestyle="-",
                linewidth=CHART_LINEWIDTH_EMPHASIS,
            )

        ax.set_xlim(1, max(max_period, 1))
        ticks = self._sparse_integer_ticks(max_period)
        ax.set_xticks(ticks)
        if period == "Months":
            month_labels = fiscal_period_month_labels_by_index(
                datetime.now(UTC).astimezone().date(),
                period,
                year_start_month=year_start_month,
                year_start_day=year_start_day,
            )
            ax.set_xticklabels([month_labels.get(tick, str(tick)) for tick in ticks], rotation=45, ha="right")
            ax.set_xlabel("Month", fontsize=CHART_LABEL_FONTSIZE)
        else:
            ax.set_xlabel(period, fontsize=CHART_LABEL_FONTSIZE)
        ax.set_ylabel(f"Amount ({currency_symbol})", fontsize=CHART_LABEL_FONTSIZE)
        ax.set_title(chart_title, fontsize=CHART_TITLE_FONTSIZE, fontweight="bold")
        ax.legend(loc="upper left", fontsize=CHART_LEGEND_FONTSIZE)
        self._finish_finance_axes(ax)
        self._add_chart_canvas(fig)

    def _draw_expense_share_chart(
        self,
        period_ends: list[str],
        category_names: list[str],
        matrix: list[list[float]],
        period: str,
        currency_symbol: str,
    ) -> None:
        """Draw stacked expense bars with per-segment share % and period totals."""
        if not period_ends or not category_names or not matrix:
            return

        fig = themed_figure(figsize=(12, 6), dpi=100)
        ax = fig.add_subplot(111)
        x_positions = list(range(len(period_ends)))
        totals = [sum(matrix[cat_i][period_i] for cat_i in range(len(category_names))) for period_i in x_positions]
        bottoms = [0.0] * len(period_ends)
        label_mode = label_mode_from_combo(self)
        show_labels = label_mode != "off"

        for cat_i, category_name in enumerate(category_names):
            values = matrix[cat_i]
            color = chart_series_color(cat_i)
            bars = ax.bar(
                x_positions,
                values,
                bottom=bottoms,
                width=0.72,
                color=color,
                label=category_name,
                edgecolor="white",
                linewidth=0.4,
            )
            if show_labels:
                for period_i, bar in enumerate(bars):
                    value = values[period_i]
                    total = totals[period_i]
                    if value <= 0 or total <= 0:
                        continue
                    percent = 100.0 * value / total
                    if label_mode == "auto" and percent < _EXPENSE_SHARE_AUTO_MIN_PERCENT:
                        continue
                    ax.text(
                        bar.get_x() + bar.get_width() / 2,
                        bottoms[period_i] + value / 2,
                        f"{percent:.1f}%",
                        ha="center",
                        va="center",
                        fontsize=7,
                        color="#1a1a1a",
                    )
            bottoms = [bottom + value for bottom, value in zip(bottoms, values, strict=True)]

        if show_labels:
            for period_i, total in enumerate(totals):
                if total <= 0:
                    continue
                ax.text(
                    x_positions[period_i],
                    total,
                    with_currency(f"{total:,.0f}", currency_symbol),
                    ha="center",
                    va="bottom",
                    fontsize=8,
                    fontweight="bold",
                    style="italic",
                )

        tick_labels = [self._format_chart_period_date(date_str, period) for date_str in period_ends]
        ax.set_xticks(x_positions)
        ax.set_xticklabels(tick_labels, rotation=45, ha="right")
        ax.set_xlabel("Period", fontsize=CHART_LABEL_FONTSIZE)
        y_label = self._apply_currency_axis_scale(ax, totals, currency_symbol, "Expense")
        ax.set_ylabel(y_label, fontsize=CHART_LABEL_FONTSIZE)
        ax.set_title("Expense share", fontsize=CHART_TITLE_FONTSIZE, fontweight="bold")
        ax.legend(loc="upper left", fontsize=CHART_LEGEND_FONTSIZE, framealpha=0.9)
        self._finish_finance_axes(ax)
        stats = self._format_default_stats(totals, currency_symbol) if len(totals) > 1 else ""
        self._add_chart_canvas(fig, stats_text=stats)

    def _ensure_expense_share_chart_radio(self) -> None:
        """Add Expense share chart radio when the generated UI does not include it."""
        existing = getattr(self, "radioButton_type_of_chart_expense_share", None)
        if isinstance(existing, QRadioButton):
            return
        group = getattr(self, "groupBox_type_of_charts", None)
        layout = getattr(self, "verticalLayout_23", None)
        if group is None or layout is None:
            return
        radio = QRadioButton("Expense share", group)
        radio.setObjectName("radioButton_type_of_chart_expense_share")
        after = getattr(self, "radioButton_type_of_chart_income_minus_expense", None)
        if not isinstance(after, QRadioButton):
            after = getattr(self, "radioButton_expense_and_income", None)
        insert_at = layout.indexOf(after) + 1 if isinstance(after, QRadioButton) else -1
        if insert_at > 0:
            layout.insertWidget(insert_at, radio)
        else:
            layout.addWidget(radio)
        self.radioButton_type_of_chart_expense_share = radio

    def _ensure_finance_heatmap_chart_radio(self) -> None:
        """Add the Heatmap chart type radio when the generated UI does not include it."""
        existing = getattr(self, "radioButton_type_of_chart_heatmap", None)
        if isinstance(existing, QRadioButton):
            return
        group = getattr(self, "groupBox_type_of_charts", None)
        layout = getattr(self, "verticalLayout_23", None)
        if group is None or layout is None:
            return
        radio = QRadioButton("Heatmap", group)
        radio.setObjectName("radioButton_type_of_chart_heatmap")
        layout.addWidget(radio)
        self.radioButton_type_of_chart_heatmap = radio

    def _ensure_income_minus_expense_chart_radio(self) -> None:
        """Add Income — Expense chart radio when the generated UI does not include it."""
        existing = getattr(self, "radioButton_type_of_chart_income_minus_expense", None)
        if isinstance(existing, QRadioButton):
            return
        group = getattr(self, "groupBox_type_of_charts", None)
        layout = getattr(self, "verticalLayout_23", None)
        if group is None or layout is None:
            return
        radio = QRadioButton("Income - Expense", group)
        radio.setObjectName("radioButton_type_of_chart_income_minus_expense")
        after = getattr(self, "radioButton_expense_and_income", None)
        insert_at = layout.indexOf(after) + 1 if isinstance(after, QRadioButton) else -1
        if insert_at > 0:
            layout.insertWidget(insert_at, radio)
        else:
            layout.addWidget(radio)
        self.radioButton_type_of_chart_income_minus_expense = radio

    def _exchange_id_from_table_index(self, index: QModelIndex) -> int | None:
        """Return currency-exchange database ID for an exchanges table model index."""
        if not index.isValid():
            return None

        proxy_model = self.models.get("currency_exchanges")
        if proxy_model is None:
            return None

        source_model = proxy_model.sourceModel()
        if source_model is None or not isinstance(source_model, QStandardItemModel):
            return None

        source_index = proxy_model.mapToSource(index)
        if not source_index.isValid():
            return None

        row_id_item = source_model.verticalHeaderItem(source_index.row())
        if row_id_item is None:
            return None

        try:
            return int(row_id_item.text())
        except (TypeError, ValueError):
            return None

    def _export_transactions_table(self, *, prefer: Literal["csv", "xlsx"]) -> None:
        """Export the transactions source model as CSV or Excel."""
        proxy = self.models.get("transactions")
        model = ultimate_transactions_source(proxy) if proxy is not None else None
        export_table_via_dialog(self, model, prefer=prefer, sheet_name="Transactions")

    def _fetch_transaction_rows(self, limit: int | None, offset: int) -> list[list[Any]]:
        """Fetch transaction rows with optional filters and pagination."""
        if self.db_manager is None:
            return []

        filter_params: dict[str, Any] | None = self._get_transactions_filter_params()
        if filter_params is not None:
            return self.db_manager.get_filtered_transactions(**filter_params, limit=limit, offset=offset)
        return self.db_manager.get_all_transactions(limit=limit, offset=offset)

    def _filter_by_category_from_table(self, category_value: str) -> None:
        """Filter transactions by category from table row.

        Args:

        - `category_value` (`str`): Category string from the table (may include
          legacy emoji prefix and `(Income)` suffix).

        """
        try:
            clean_category_name = strip_category_display_value(category_value)

            index = self.comboBox_filter_category.findData(clean_category_name)
            if index >= 0:
                self.comboBox_filter_category.setCurrentIndex(index)
            else:
                self.comboBox_filter_category.setCurrentText(clean_category_name)

            # Apply the filter
            self.apply_filter()
        except Exception:
            logger.exception("❌ Error filtering by category from table")

    def _finance_heatmap_years(self) -> list[int]:
        """Return years with expenses for the heatmap period combo."""
        if self.db_manager is None:
            return []
        rows = self.db_manager.get_all_transactions()
        recorded = daily_expense_recorded(rows, self.db_manager)
        return expense_years(recorded)

    def _finance_transactions_translate_descriptions_limit(self) -> int:
        """Return max unique untranslated descriptions per AI batch."""
        raw = self._app_config.get("finance_transactions_translate_descriptions_limit", 250)
        try:
            limit = int(raw)
        except (TypeError, ValueError):
            limit = 250
        return max(1, limit)

    def _finish_finance_axes(self, ax: Any, *, horizontal_grid_only: bool = True) -> None:
        """Apply shared Fluent chart chrome after titles/labels are set."""
        style_axes(ax, horizontal_grid_only=horizontal_grid_only)

    def _finish_window_initialization(self) -> None:
        """Show the window only after the transactions columns match the final size."""
        if self._is_closing:
            return
        self._prepare_layout_before_first_show(
            self._apply_transactions_splitter_sizes,
            self._refresh_visible_table_column_widths,
        )
        if self._is_closing:
            return
        self._show_placed_window()
        self.raise_()
        self.activateWindow()
        self.on_tab_changed(self.tabWidget.currentIndex())

        # Set focus to description field
        self.lineEdit_description.setFocus()

        self._clear_category_selection()

        # Start automatic exchange rate update in the background (status bar progress)
        # Use QTimer to delay startup update to ensure all initialization is complete
        QTimer.singleShot(1000, self._auto_update_exchange_rates_on_startup)  # 1 second delay
        # Silent translate of missing transactions.description_en (status bar only).
        QTimer.singleShot(300, self._run_background_transaction_translate)

    def _fix_category(self, category_name: str) -> None:
        """Pin `category_name` so Add keeps it selected."""
        name = category_name.strip()
        if not name:
            return
        self._fixed_category_name = name
        self.listView_categories.setProperty("hskFixedCategory", name)
        self._select_category_by_name(name)
        viewport = self.listView_categories.viewport()
        if viewport is not None:
            viewport.update()

    def _focus_amount_and_select_text(self) -> None:
        """Set focus to amount field and select all text."""
        self.doubleSpinBox_amount.setFocus()
        self.doubleSpinBox_amount.selectAll()

    def _focus_description_and_select_text(self) -> None:
        """Set focus to description field and select all text."""
        self.lineEdit_description.setFocus()
        self.lineEdit_description.selectAll()

    def _format_unresolved_exchange_rates_status(self, unresolved: dict[str, list[str]]) -> str:
        """Build a short status bar message for unresolved exchange rates."""
        summary = ", ".join(f"{code} ({len(set(dates))})" for code, dates in sorted(unresolved.items()))
        return f"Exchange rates updated; missing rates for {summary} — see console"

    def _get_categories_for_delegate(self) -> list[tuple[str, str, str]]:
        """Get category dropdown entries as `(display_label, emoji, lucide)`.

        Returns:

        - `list[tuple[str, str, str]]`: Plain labels (with Income marker), emoji, Lucide.

        """
        if self.db_manager is None:
            return []

        try:
            categories: list = self.db_manager.get_all_categories()
            entries: list[tuple[str, str, str]] = []
            for category in categories:
                name: str = category[1]
                category_type: int = category[2]
                icon: str = str(category[3] or "")
                lucide: str = (
                    str(category[database_manager.CATEGORY_ROW_ICON_LUCIDE_INDEX] or "")
                    if len(category) > database_manager.CATEGORY_ROW_ICON_LUCIDE_INDEX
                    else ""
                )
                if category_type == 1:
                    name = f"{name} (Income)"
                entries.append((name, icon, lucide))

        except Exception:
            logger.exception("Error getting categories for delegate")
            return []
        return entries

    def _get_checked_chart_categories(self) -> tuple[set[str], set[str], set[str]]:
        """Return checked expense names, income names, and their union."""
        expense_names: set[str] = set()
        income_names: set[str] = set()
        model = self.list_chart_categories.model()
        if not isinstance(model, QStandardItemModel):
            return expense_names, income_names, set()

        for row in range(model.rowCount()):
            item = model.item(row)
            if item is None or item.checkState() != Qt.CheckState.Checked:
                continue
            name = item.data(Qt.ItemDataRole.UserRole)
            category_type = item.data(Qt.ItemDataRole.UserRole + 1)
            if not name:
                continue
            name_str = str(name)
            if category_type == 0:
                expense_names.add(name_str)
            elif category_type == 1:
                income_names.add(name_str)

        return expense_names, income_names, expense_names | income_names

    def _get_currencies_for_delegate(self) -> list[str]:
        """Get list of currency codes for the delegate dropdown.

        Returns:

        - `list[str]`: List of currency codes.

        """
        if self.db_manager is None:
            return []

        try:
            currencies: list = self.db_manager.get_all_currencies()
            currency_codes: list[str] = []
            for currency in currencies:
                code: str = currency[1]  # currency code is at index 1
                currency_codes.append(code)
        except Exception:
            logger.exception("Error getting currencies for delegate")
            return []
        return currency_codes

    def _get_default_currency_symbol(self) -> str:
        if self.db_manager is None:
            return ""
        default_currency_info = self.db_manager.get_currency_by_code(self.db_manager.get_default_currency())
        return default_currency_info[2] if default_currency_info else ""

    def _get_or_create_category(self, category_name: str) -> int | None:
        """Get existing category ID or create new one.

        Args:

        - `category_name` (`str`): Category name.

        Returns:

        - `int | None`: Category ID or `None` if creation failed.

        """
        if self.db_manager is None:
            return None

        try:
            # Try to find existing category
            categories: list[str] = self.db_manager.get_categories_by_type(0)  # 0 = expense
            if category_name in categories:
                # Get category ID by name
                rows: list = self.db_manager.get_rows(
                    "SELECT _id FROM categories WHERE name = :name AND type = 0", {"name": category_name}
                )
                if rows:
                    return rows[0][0]
                return None

            # Create new category if not exists
            if self.db_manager.add_category(category_name, 0, ""):  # 0 = expense, empty icon
                # Get the ID of the newly created category
                rows: list = self.db_manager.get_rows(
                    "SELECT _id FROM categories WHERE name = :name AND type = 0", {"name": category_name}
                )
                if rows:
                    return rows[0][0]
                return None
        except Exception:
            logger.exception("Error creating category %s", category_name)
            return None
        return None

    def _get_tags_for_delegate(self) -> list[str]:
        """Get unique tags in database appearance order for the tag picker.

        Returns:

        - `list[str]`: Tag names oldest-created first (refreshed on each open).

        """
        if self.db_manager is None:
            return []

        try:
            return self.db_manager.get_distinct_transaction_tags()
        except Exception:
            logger.exception("Error getting tags for delegate")
            return []

    def _get_transactions_filter_params(self) -> dict[str, Any] | None:
        """Return active filter parameters or `None` when no filter is applied."""
        if not self._transactions_filter_is_active():
            return None

        transaction_type: int | None = None
        filter_type: str = transactions_filter_combo_value(self.comboBox_filter_type)
        if filter_type == FILTER_TYPE_EXPENSE:
            transaction_type = 0
        elif filter_type == FILTER_TYPE_INCOME:
            transaction_type = 1

        category: str | None = transactions_filter_combo_value(self.comboBox_filter_category) or None
        currency: str | None = transactions_filter_combo_value(self.comboBox_filter_currency) or None
        description_filter: str | None = self.lineEdit_filter_description.text().strip() or None

        use_date_filter: bool = self.checkBox_use_date_filter.isChecked()
        date_from: str | None = self.dateEdit_filter_from.date().toString("yyyy-MM-dd") if use_date_filter else None
        date_to: str | None = self.dateEdit_filter_to.date().toString("yyyy-MM-dd") if use_date_filter else None

        return {
            "category_type": transaction_type,
            "category_name": category,
            "currency_code": currency,
            "date_from": date_from,
            "date_to": date_to,
            "description_filter": description_filter,
        }

    def _hide_tag_suggestions(self) -> None:
        """Close the live tag suggest popup under the Tags field."""
        popup = getattr(self, "_tag_suggest_popup", None)
        if isinstance(popup, TagSuggestPopup):
            popup.hide_suggestions()

    def _init_chart_controls(self) -> None:
        """Initialize Charts tab date range and comparison month combobox."""
        chart_widgets = (
            self.dateEdit_chart_from,
            self.dateEdit_chart_to,
            self.comboBox_chart_period,
            self.comboBox_compare_same_months,
            self.spinBox_compare_last,
            self.checkBox_chart_show_labels,
            self.radioButton_type_of_chart_balance,
            self.radioButton_type_of_chart_balance_compare_last_years,
            self.radioButton_expense_and_income,
            self.radioButton_type_of_chart_income_minus_expense,
            self.radioButton_expense_and_income_compare_last_years,
            self.radioButton_type_of_chart_expense_share,
            self.radioButton_type_of_chart_category,
            self.radioButton_type_of_chart_compare_last,
            self.radioButton_type_of_chart_compare_same_months,
            self.radioButton_type_of_chart_compare_last_years,
            self.radioButton_type_of_chart_average_salary,
            self.radioButton_type_of_chart_heatmap,
        )
        for widget in chart_widgets:
            widget.blockSignals(True)  # noqa: FBT003
        try:
            current_date: QDate = QDate.currentDate()
            self.dateEdit_chart_from.setDate(current_date.addYears(-2))
            self.dateEdit_chart_to.setDate(current_date)

            self.comboBox_compare_same_months.clear()
            months = [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]
            self.comboBox_compare_same_months.addItems(months)
            self.comboBox_compare_same_months.setCurrentIndex(current_date.month() - 1)

            self.radioButton_type_of_chart_balance.setChecked(True)
            self.comboBox_chart_period.setCurrentIndex(1)
        finally:
            for widget in chart_widgets:
                widget.blockSignals(False)  # noqa: FBT003

        self._populate_chart_categories_list()
        self._sync_chart_categories_enabled()

    def _init_database(self) -> None:
        """Open the SQLite file from app config (create from `recover.sql` if missing)."""
        if self.presentation_mode:
            path = create_presentation_database("finance")
            self.db_manager = database_manager.DatabaseManager(str(path))
            return
        self.db_manager = init_tracker_database(
            self,
            Path(self._app_config["sqlite_finance"]),
            "finance",
            Path(__file__).parent / "recover.sql",
            database_manager.DatabaseManager,
            has_required_tables=lambda dm: dm.table_exists("transactions"),
            missing_table_label="transactions table",
        )

    def _init_filter_controls(self) -> None:
        """Initialize filter controls."""
        current_date: QDate = QDateTime.currentDateTime().date()
        self.dateEdit_filter_from.blockSignals(True)  # noqa: FBT003
        self.dateEdit_filter_to.blockSignals(True)  # noqa: FBT003
        self.dateEdit_filter_from.setDate(current_date.addMonths(-1))
        self.dateEdit_filter_to.setDate(current_date)
        self.dateEdit_filter_from.blockSignals(False)  # noqa: FBT003
        self.dateEdit_filter_to.blockSignals(False)  # noqa: FBT003

        self.checkBox_use_date_filter.blockSignals(True)  # noqa: FBT003
        self.checkBox_use_date_filter.setChecked(False)
        self.checkBox_use_date_filter.blockSignals(False)  # noqa: FBT003
        self._update_date_filter_controls_enabled()

    def _initial_load(self) -> None:
        """Load essential data at startup (excluding exchange rates)."""
        if not self._validate_database_connection():
            logger.warning("Database connection not available for initial load")
            return

        # Load essential tables only (excluding exchange rates)
        self._load_essential_tables()
        self._update_comboboxes()
        self.update_filter_comboboxes()
        self.set_today_date()
        self.update_summary_labels()

        # Clear forms
        self._clear_all_forms()

        # Setup exchange rates controls
        self._setup_exchange_rates_controls()

    def _install_chart_toolbar(self) -> None:
        """Bind the shared chart toolbar and wire period / date / compare controls."""
        checkbox = getattr(self, "checkBox_chart_show_labels", None)
        install_chart_label_mode_combo(
            self,
            self.horizontalLayout_charts_controls_1,
            replace_widget=checkbox,
        )
        toolbar = ChartToolbar()
        toolbar.bind_host(self)
        toolbar.polish()
        toolbar.connect_changed(self._update_finance_chart)
        toolbar.connect_refresh(self._update_finance_chart)
        toolbar.connect_presets(
            last_week=self.set_chart_last_week,
            last_month=self.set_chart_last_month,
            last_year=self.set_chart_last_year,
            all_time=self.set_chart_all_time,
            prev_year=self._on_finance_heatmap_prev_period,
            next_year=self._on_finance_heatmap_next_period,
        )
        self._chart_toolbar = toolbar
        self._sync_finance_chart_toolbar_mode()

    def _install_presentation_mode_ui(self) -> None:
        """Add Commands → Presentation mode and sync the window title."""
        apply_presentation_window_title(self, enabled=self.presentation_mode)
        install_presentation_mode_action(
            self,
            getattr(self, "menuCommands", None),
            get_enabled=lambda: self.presentation_mode,
            set_enabled=self.set_presentation_mode,
        )

    def _install_tag_entry_picker(self) -> None:
        """Add a trailing tags action and live suggestions on the entry Tags field."""
        if self.lineEdit_tag.property("hskTagPickerInstalled") is True:
            return
        action = QAction(self.lineEdit_tag)
        action.setObjectName("hskTagPickerAction")
        action.setIcon(create_lucide_icon("tags", 16, color=SELECTION_BORDER))
        action.setToolTip("Choose tags")
        action.triggered.connect(self._open_tag_picker_for_entry)
        self.lineEdit_tag.addAction(action, QLineEdit.ActionPosition.TrailingPosition)
        self.lineEdit_tag.setPlaceholderText("Optional — icon or double-click to choose")
        self.lineEdit_tag.setProperty("hskTagPickerInstalled", True)  # noqa: FBT003
        self._tag_suggest_popup = TagSuggestPopup(self)
        self._tag_suggest_popup.tag_chosen.connect(self._on_tag_suggest_chosen)
        self.lineEdit_tag.textEdited.connect(self._on_tag_text_edited)

    def _is_current_tab(self, object_name: str) -> bool:
        """Return whether the current tab widget has `object_name`."""
        return self._tab_object_name() == object_name

    def _load_accounts_table(self) -> None:
        """Load accounts table."""
        accounts_data: list = self.db_manager.get_all_accounts()

        # Define colors for different account groups
        account_colors: dict[tuple[int, int], QColor] = {
            (0, 1): readable_row_tint(QColor(220, 255, 220), band_index=0),
            (1, 1): readable_row_tint(QColor(255, 255, 200), band_index=1),
            (0, 0): readable_row_tint(QColor(255, 220, 220), band_index=0),
            (1, 0): readable_row_tint(QColor(255, 200, 255), band_index=1),
        }

        # Group accounts by (is_cash, is_liquid) and sort within groups
        account_groups: dict[tuple[int, int], list] = {
            (0, 1): [],  # is_cash=0, is_liquid=1
            (1, 1): [],  # is_cash=1, is_liquid=1
            (0, 0): [],  # is_cash=0, is_liquid=0
            (1, 0): [],  # is_cash=1, is_liquid=0
        }

        for row in accounts_data:
            # Raw data: [id, name, balance_cents, currency_code, is_liquid, is_cash]
            is_liquid: int = row[4]
            is_cash: int = row[5]
            group_key: tuple[int, int] = (is_cash, is_liquid)
            account_groups[group_key].append(row)

        # Sort each group alphabetically by name
        for group in account_groups.values():
            group.sort(key=lambda x: x[1].lower())  # Sort by name (case-insensitive)

        # Combine groups in the specified order
        accounts_transformed_data: list[list] = []
        for group_key in [(0, 1), (1, 1), (0, 0), (1, 0)]:
            color: QColor = account_colors[group_key]
            for row in account_groups[group_key]:
                currency_id: int = row[6]  # currency_id
                balance: float = self.db_manager.convert_from_minor_units(row[2], currency_id)
                liquid_str: str = "👍" if row[4] == 1 else "⛔"
                cash_str: str = "💵" if row[5] == 1 else "💳"
                transformed_row: list = [row[1], f"{balance:.2f}", row[3], liquid_str, cash_str, row[0], color]
                accounts_transformed_data.append(transformed_row)

        self.models["accounts"] = self._create_colored_table_model(
            accounts_transformed_data, self.table_config["accounts"][2]
        )
        accounts_model = self.models["accounts"]
        if accounts_model is None:
            return
        self._set_table_model_and_stretch_columns(self.tableView_accounts, accounts_model, stretch_last=False)

        # Set up amount delegate for the Balance column (index 1); currency code is column 2
        self.accounts_balance_delegate = AmountDelegate(
            self.tableView_accounts,
            self.db_manager,
            currency_column=2,
        )
        self.tableView_accounts.setItemDelegateForColumn(1, self.accounts_balance_delegate)

        # Make accounts table non-editable and connect double-click signal
        self.tableView_accounts.setEditTriggers(QTableView.EditTrigger.NoEditTriggers)

        # Reconnect double-click signal only when previously connected
        if self._account_double_click_connected:
            with contextlib.suppress(TypeError, RuntimeError):
                self.tableView_accounts.doubleClicked.disconnect(self._on_account_double_clicked)
            self._account_double_click_connected = False

        self.tableView_accounts.doubleClicked.connect(self._on_account_double_clicked)
        self._account_double_click_connected = True

    def _load_currency_exchanges_table(self) -> None:
        """Load currency exchanges table."""
        if self.db_manager is None:
            return

        exchanges_data: list = self.db_manager.get_all_currency_exchanges()
        # Get default currency info once
        default_currency_id: int | None = None
        try:
            if self.db_manager is not None:
                default_currency_id = self.db_manager.get_default_currency_id()
        except Exception:
            logger.exception("Error resolving default currency for exchanges table")
            default_currency_id = None
        exchanges_transformed_data: list[list] = []
        for row in exchanges_data:
            # Convert amounts and fees from minor units to major units
            from_currency_code: str = row[1]
            to_currency_code: str = row[2]

            # Get currency subdivisions for proper conversion
            from_subdivision: int = self.db_manager.get_currency_subdivision_by_code(from_currency_code)
            to_subdivision: int = self.db_manager.get_currency_subdivision_by_code(to_currency_code)

            # Convert amounts and fees
            amount_from: float = float(row[3]) / from_subdivision if row[3] is not None else 0.0
            amount_to: float = float(row[4]) / to_subdivision if row[4] is not None else 0.0
            fee: float = float(row[6]) / from_subdivision if row[6] is not None else 0.0

            # Calculate loss due to exchange rate difference (displayed in default currency, negative = loss)
            loss: float = 0.0
            today_loss: float = 0.0
            try:
                # Get currency IDs
                from_currency_info = self.db_manager.get_currency_by_code(from_currency_code)
                to_currency_info = self.db_manager.get_currency_by_code(to_currency_code)

                if from_currency_info and to_currency_info:
                    from_currency_id: int = from_currency_info[0]
                    to_currency_id: int = to_currency_info[0]
                    exchange_date: str = row[7]

                    # Calculate loss on exchange date
                    loss = self._calculate_exchange_loss(
                        from_currency_id,
                        to_currency_id,
                        amount_from,
                        amount_to,
                        default_currency_id,
                        fee,
                        use_date=exchange_date,
                    )

                    # Calculate today's loss
                    today_loss = self._calculate_exchange_loss(
                        from_currency_id, to_currency_id, amount_from, amount_to, default_currency_id, fee
                    )

            except Exception:
                # If there's any error in calculation, set losses to 0
                logger.exception("Error calculating losses for exchange %s", row[0])
                loss = 0.0
                today_loss = 0.0

            color: QColor = day_band_color(len(exchanges_transformed_data))
            transformed_row: list = [
                row[1],  # from_code
                row[2],  # to_code
                f"{amount_from:.2f}",  # amount_from (converted)
                f"{amount_to:.2f}",  # amount_to (converted)
                f"{row[5]:.4f}",  # rate (already float)
                f"{fee:.2f}",  # fee (converted)
                row[7],  # date
                row[8] or "",  # description
                f"{loss:.2f}",  # loss (calculated)
                f"{today_loss:.2f}",  # today's loss (calculated)
                row[0],  # id
                color,
            ]
            exchanges_transformed_data.append(transformed_row)

        self.models["currency_exchanges"] = self._create_colored_table_model(
            exchanges_transformed_data, self.table_config["currency_exchanges"][2]
        )
        exchange_model = self.models["currency_exchanges"]
        if exchange_model is None:
            return
        self._set_table_model_and_stretch_columns(
            self.tableView_exchange,
            exchange_model,
            stretch_last=False,
        )

        # Disable all editing triggers
        self.tableView_exchange.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)

        # Amount From / Fee use source currency; Amount To uses target; losses use default
        self.exchange_amount_from_delegate = AmountDelegate(
            self.tableView_exchange,
            self.db_manager,
            currency_column=0,
        )
        self.exchange_amount_to_delegate = AmountDelegate(
            self.tableView_exchange,
            self.db_manager,
            currency_column=1,
        )
        self.exchange_fee_delegate = AmountDelegate(
            self.tableView_exchange,
            self.db_manager,
            currency_column=0,
        )
        self.exchange_loss_delegate = AmountDelegate(
            self.tableView_exchange,
            self.db_manager,
            use_default_currency=True,
        )
        self.tableView_exchange.setItemDelegateForColumn(2, self.exchange_amount_from_delegate)
        self.tableView_exchange.setItemDelegateForColumn(3, self.exchange_amount_to_delegate)
        self.tableView_exchange.setItemDelegateForColumn(5, self.exchange_fee_delegate)
        self.tableView_exchange.setItemDelegateForColumn(8, self.exchange_loss_delegate)
        self.tableView_exchange.setItemDelegateForColumn(9, self.exchange_loss_delegate)

    def _load_essential_tables(self) -> None:
        """Load essential tables at startup (excluding exchange rates for lazy loading)."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Load each table individually with error handling
            tables_to_load = [
                ("transactions", self._load_transactions_table),
                ("accounts", self._load_accounts_table),
                ("currency_exchanges", self._load_currency_exchanges_table),
            ]

            for table_name, load_method in tables_to_load:
                try:
                    load_method()
                except Exception:
                    logger.exception("❌ Error loading %s table", table_name)

            # Connect auto-save signals for loaded tables
            self._connect_table_auto_save_signals()

            # Update accounts balance display
            self._update_accounts_balance_display()

        except Exception as e:
            logger.exception("Error loading essential tables")
            message_box.warning(self, "Database Error", f"Failed to load essential tables: {e}")

    def _load_more_transactions(self) -> None:
        """Append the next page of transactions when scrolling to the bottom."""
        if self.show_all_transactions or self.db_manager is None or self.models["transactions"] is None:
            return

        def append_rows(rows: list) -> None:
            transformed_data: list[list] = self._transform_transaction_data(rows, append_state=True)
            proxy = self.models["transactions"]
            source_model = cast("QStandardItemModel", ultimate_transactions_source(proxy))
            self._append_transformed_rows_to_model(source_model, transformed_data)
            if isinstance(self.tableView_transactions.model(), TransactionDayHeaderProxy):
                apply_transaction_day_header_spans(self.tableView_transactions)

        self._transactions_pagination.load_more(
            load_more_count=self.transactions_load_more_count,
            fetch_rows=self._fetch_transaction_rows,
            append_rows=append_rows,
        )
        self._update_transactions_list_status()

    def _load_transactions_page(self, *, reset: bool = True) -> None:
        """Load the first page of transactions (with optional active filters)."""
        if self.db_manager is None:
            return

        if reset:
            self._reset_transactions_pagination_state()

        limit: int | None = None if self.show_all_transactions else self.count_transactions_to_show
        rows: list = self._fetch_transaction_rows(limit, 0)
        transformed_data: list[list] = self._transform_transaction_data(rows, append_state=False)

        sort_proxy = self._create_transactions_table_model(transformed_data, self.table_config["transactions"][2])
        self.tableView_transactions.setModel(sort_proxy)
        self._setup_transactions_table_delegates()
        # Filters: flat list with Date visible — day/month banners and totals confuse search.
        if self._transactions_filter_is_active():
            self.tableView_transactions.clearSpans()
            self.models["transactions"] = sort_proxy
        else:
            day_proxy = install_transaction_day_headers(self.tableView_transactions, sort_proxy)
            self.models["transactions"] = day_proxy
        self._setup_transactions_table_column_widths()
        enable_table_header_sorting(self.tableView_transactions)
        apply_stored_table_header_sort(self.tableView_transactions)
        self._connect_transaction_selection_signal()

        self._transactions_pagination.record_first_page(
            len(rows),
            limit,
            pagination_enabled=not self.show_all_transactions,
        )
        self._update_transactions_list_status()
        self._connect_table_auto_save_signals()

    def _load_transactions_table(self) -> None:
        """Load transactions table."""
        self._load_transactions_page(reset=True)

    def _log_unresolved_exchange_rates_to_console(self, unresolved: dict[str, list[str]]) -> None:
        """Log unresolved exchange rate dates to the console."""
        preview_limit = 50
        lines = ["No exchange rate data for some dates:", ""]
        for code in sorted(unresolved):
            dates = sorted(set(unresolved[code]))
            preview = ", ".join(dates[:preview_limit])
            suffix = "" if len(dates) <= preview_limit else f" … (+{len(dates) - preview_limit} more)"
            lines.append(f"{code}: {preview}{suffix}")
        logger.info("%s", "\n".join(lines))

    def _mark_categories_changed(self) -> None:
        """Mark that category data has changed and needs refresh."""
        # No specific action needed for categories as they load immediately

    def _mark_currencies_changed(self) -> None:
        """Mark that currency data has changed and needs refresh."""
        # No specific action needed for currencies as they load immediately

    def _mark_default_currency_changed(self) -> None:
        """Mark that default currency has changed and needs refresh."""
        # No specific action needed as this affects multiple areas that reload immediately

    def _mark_summary_dirty(self) -> None:
        """Mark reports summary as needing recomputation."""
        self._summary_dirty = True

    # Lazy loading change markers
    def _mark_transactions_changed(
        self,
        *,
        categories_may_change: bool = False,
        reload_transactions: bool = False,
    ) -> None:
        """Schedule deferred secondary UI refresh after transaction data changes."""
        self._ui_refresh_scheduler.mark(
            categories_may_change=categories_may_change,
            reload_transactions=reload_transactions,
        )

    def _on_account_double_clicked(self, index: QModelIndex) -> None:
        """Handle double-click on accounts table.

        Args:

        - `index` (`QModelIndex`): The clicked index.

        """
        # Prevent multiple dialogs from opening
        if hasattr(self, "_account_edit_dialog_open") and self._account_edit_dialog_open:
            return

        if not self._validate_database_connection():
            return

        if self.db_manager is None:
            return

        try:
            # Get the row ID from vertical header
            proxy_model = self.models["accounts"]
            if proxy_model is None:
                return

            source_model = proxy_model.sourceModel()
            if source_model is None or not isinstance(source_model, QStandardItemModel):
                return

            source_index = proxy_model.mapToSource(index)
            if not source_index.isValid():
                return

            row_id_item = source_model.verticalHeaderItem(source_index.row())
            if row_id_item is None:
                return

            account_id: int = int(row_id_item.text())

            # Get account data
            account_data = self.db_manager.get_account_by_id(account_id)
            if not account_data:
                message_box.warning(self, "Error", "Account not found")
                return

            # Prepare account data for dialog
            currency_id: int = account_data[6]  # currency_id
            account_dict: dict[str, str | float | bool | int] = {
                "id": account_data[0],
                "name": account_data[1],
                "balance": self.db_manager.convert_from_minor_units(account_data[2], currency_id),
                "currency_code": account_data[3],
                "is_liquid": account_data[4] == 1,
                "is_cash": account_data[5] == 1,
            }

            # Get currency codes for dialog
            currencies: list[str] = [row[1] for row in self.db_manager.get_all_currencies()]

            # Show edit dialog
            self._account_edit_dialog_open = True
            dialog: AccountEditDialog = AccountEditDialog(self, account_dict, currencies)
            result_code: int = dialog.exec()
            self._account_edit_dialog_open = False

            if result_code == QDialog.DialogCode.Accepted:
                result: dict = dialog.get_result()

                if result["action"] == "save":
                    # Update account
                    currency_info = self.db_manager.get_currency_by_code(result["currency_code"])
                    if not currency_info:
                        message_box.warning(self, "Error", "Currency not found")
                        return

                    currency_id: int = currency_info[0]

                    success: bool = self.db_manager.update_account(
                        account_id,
                        result["name"],
                        result["balance"],
                        currency_id,
                        is_liquid=result["is_liquid"],
                        is_cash=result["is_cash"],
                    )

                    if success:
                        # Save current column widths before update
                        column_widths: list[int] = self._save_table_column_widths(self.tableView_accounts)

                        self.update_all()

                        # Restore column widths after update
                        self._restore_table_column_widths(self.tableView_accounts, column_widths)

                        return  # Exit the method to prevent reopening the dialog
                    message_box.warning(self, "Error", "Failed to update account")

                elif result["action"] == "delete":
                    # Save current column widths before update
                    column_widths: list[int] = self._save_table_column_widths(self.tableView_accounts)

                    # Delete account
                    success: bool = self.db_manager.delete_account(account_id)
                    if success:
                        self.update_all()

                        # Restore column widths after update
                        self._restore_table_column_widths(self.tableView_accounts, column_widths)

                        message_box.information(self, "Success", "Account deleted successfully")
                        return  # Exit the method to prevent reopening the dialog
                    message_box.warning(self, "Error", "Failed to delete account")
            elif result_code == QDialog.DialogCode.Rejected:
                # Dialog was cancelled, do nothing and return
                return

        except Exception as e:
            self._account_edit_dialog_open = False
            message_box.warning(self, "Error", f"Failed to edit account: {e}")

    def _on_add_as_text_with_ai_image_dropped(self, paths: list[str]) -> None:
        """Open Add Purchases with AI dialog with dropped images already loaded."""
        if paths:
            self.on_add_as_text_with_ai(initial_image_paths=paths)

    def _on_add_revision_clicked(
        self,
        currency_id: int,
        diff_minor: int,
        table: QTableWidget,
    ) -> None:
        """Add balancing revision transaction for selected currency."""
        dialog = table.window()
        self._set_descendant_buttons_enabled(dialog, enabled=False)
        QApplication.processEvents()
        try:
            if self.db_manager is None:
                return

            currency_info = self.db_manager.get_currency_by_id(currency_id)
            if not currency_info:
                message_box.warning(self, "Revision", "Currency not found")
                return
            currency_code = currency_info[0]

            today = datetime.now(UTC).astimezone().date().strftime("%Y-%m-%d")
            existing_revisions = self.db_manager.get_revision_transactions_for_currency_on_date(currency_id, today)
            if existing_revisions:
                for row in existing_revisions:
                    if len(row) < 1:
                        continue
                    if not self.db_manager.delete_transaction(int(row[0])):
                        message_box.warning(self, "Revision", "Failed to remove existing revision for today")
                        return
                natural_rows = get_natural_currency_reconciliation(
                    self.db_manager.get_all_transactions(),
                    self.db_manager.get_all_currency_exchanges(),
                    self.db_manager.get_all_accounts(),
                    self.db_manager,
                )
                recomputed_diff = next(
                    (int(item["diff_minor"]) for item in natural_rows if int(item["currency_id"]) == currency_id),
                    None,
                )
                if recomputed_diff is None:
                    message_box.warning(self, "Revision", "Could not recalculate balance difference")
                    return
                diff_minor = recomputed_diff

            if diff_minor == 0:
                self._ui_refresh_scheduler.stop()
                self._mark_summary_dirty()
                self.update_summary_labels()
                self._summary_dirty = False
                QTimer.singleShot(0, self._refresh_transactions_table)
                self._refresh_test_balance_dialog_table(table)
                return

            # diff = accounts - journal; to make diff zero:
            # if diff > 0 => add income by diff
            # if diff < 0 => add expense by abs(diff)
            is_income = diff_minor > 0
            category_name = "Revision Income" if is_income else "Revision Expense"
            category_type = 1 if is_income else 0
            category_id = self.db_manager.get_id(
                "categories",
                "name",
                category_name,
                condition=f"type = {category_type}",
            )
            if category_id is None:
                message_box.warning(self, "Revision", f"Category '{category_name}' not found")
                return

            description = f"Revision for {currency_code}"
            success = self.db_manager.add_transaction(
                0.0,
                description,
                category_id,
                currency_id,
                today,
                "revision",
                amount_minor=abs(diff_minor),
            )

            if not success:
                message_box.warning(self, "Revision", "Failed to add revision transaction")
                return

            self._ui_refresh_scheduler.stop()
            self._mark_summary_dirty()
            self.update_summary_labels()
            self._summary_dirty = False
            QTimer.singleShot(0, self._refresh_transactions_table)
            self._refresh_test_balance_dialog_table(table)
        finally:
            self._set_descendant_buttons_enabled(dialog, enabled=True)

    def _on_ai_screenshot_fab_clicked(self) -> None:
        """Capture a region into the Add with AI drop zone from the floating button."""
        zone = getattr(self, "_ai_image_drop_zone", None)
        if zone is None:
            return
        zone.capture_screenshot_region()

    def _on_ai_screenshot_fab_enabled_changed(self, *, enabled: bool) -> None:
        """Apply enable/disable from the floating button context menu."""
        fab = self._ai_screenshot_fab
        if fab is None:
            return
        if enabled and self._ai_screenshot_fab_should_show():
            fab.show_for_finance()
        elif not self.isMinimized():
            fab.hide_for_finance()

    def _on_autocomplete_selected(self, text: str) -> None:
        """Handle autocomplete selection and populate form fields.

        Args:

        - `text` (`str`): The selected autocomplete text.

        """
        if not text:
            return

        self._suppress_category_suggest = True
        self._category_suggest_timer.stop()
        try:
            # Save current date before populating form
            current_date: QDate = self.dateEdit.date()

            # Set the selected text
            self.lineEdit_description.setText(text)

            # Try to populate other fields based on the selected description
            self._populate_form_from_description(text)

            # Restore the original date (this is redundant now, but kept for safety)
            self.dateEdit.setDate(current_date)
            self._clear_category_suggestions()
        finally:
            self._suppress_category_suggest = False

        # Set focus to amount field and select all text after a short delay
        # This ensures form population is complete before focusing
        QTimer.singleShot(100, self._focus_amount_and_select_text)

    def _on_average_salary_series_controls_changed(self, *_args: object) -> None:
        """Redraw Average Salary chart when series checkboxes change."""
        monthly_check = getattr(self, "_average_salary_monthly_check", None)
        annual_check = getattr(self, "_average_salary_annual_check", None)
        year_rows = self._average_salary_year_rows
        if monthly_check is None or annual_check is None or year_rows is None:
            return
        self._average_salary_show_monthly = monthly_check.isChecked()
        self._average_salary_show_annual = annual_check.isChecked()
        self._clear_layout(self.verticalLayout_charts_content)
        self._draw_average_salary_by_year_chart(
            year_rows,
            self._average_salary_currency_symbol,
            year_start_month=self._average_salary_year_start_month,
            year_start_day=self._average_salary_year_start_day,
        )

    def _on_background_transaction_translate_failed(self) -> None:
        """Stop the silent translate timer after an AI/parse/config failure (no user dialog)."""
        if not isValid(self):
            return
        self._clear_background_transaction_translate_status()
        self._stop_background_transaction_translate_timer()
        logger.info("Background transaction description translation stopped after a silent failure")

    def _on_background_transaction_translate_timer(self) -> None:
        """Run a silent translate pass after the debounce interval."""
        self._run_background_transaction_translate()

    def _on_balance_check_clicked(self) -> None:
        """Show sum of accounts, accounting balance (transactions + exchanges), and difference in current currency."""
        if not self._validate_database_connection() or self.db_manager is None:
            return

        worker = getattr(self, "_balance_check_worker", None)
        if worker is not None and worker.isRunning():
            return

        try:
            db_filename = _require_db_filename_for_worker(self.db_manager)
        except DbFilenameUnavailableForWorkerThreadError:
            message_box.warning(self, "Error", "Database path is not available for balance check.")
            return

        self._balance_check_toast = toast_countdown_notification.ToastCountdownNotification("Checking balance…")
        self._balance_check_toast.start_countdown()

        self._balance_check_worker = BalanceCheckWorker(db_filename)
        self._balance_check_worker.check_completed.connect(self._on_balance_check_completed)
        self._balance_check_worker.check_failed.connect(self._on_balance_check_failed)
        self._balance_check_worker.finished.connect(self._cleanup_balance_check_worker)
        self.pushButton_balance_check.setEnabled(False)
        self._balance_check_worker.start()

    def _on_balance_check_completed(self, result: BalanceCheckResult) -> None:
        """Show balance dialog after background check succeeds."""
        self._close_balance_check_toast()
        self._show_test_balance_dialog(
            default_currency_symbol=result.default_currency_symbol,
            accounts_balance=result.accounts_balance,
            accounting_balance_latest=result.accounting_balance_latest,
            difference_latest=result.difference_latest,
            accounting_balance_historical=result.accounting_balance,
            difference_historical=result.difference,
            natural_rows=result.natural_rows,
        )

    def _on_balance_check_failed(self, error_message: str) -> None:
        """Handle balance check worker failure."""
        self._close_balance_check_toast()
        logger.error("%s", f"Error in test balance: {error_message}")
        message_box.warning(self, "Error", f"Error: {error_message}")

    def _on_check_completed(self, currencies_to_process: list) -> None:
        """Handle successful completion of exchange rate check.

        Args:

        - `currencies_to_process` (`list`): List of currencies that need processing.

        """
        if hasattr(self, "check_progress_dialog"):
            self.check_progress_dialog.close()

        # If no currencies need processing, inform user
        if not currencies_to_process:
            message_box.information(
                self,
                "No Updates Needed",
                "All exchange rates are up to date.",
            )
            logger.info("✅ All exchange rates are up to date.")
            return

        # Calculate totals
        total_missing: int = sum(len(records["missing_dates"]) for _, _, records in currencies_to_process)
        total_updates: int = sum(len(records["existing_records"]) for _, _, records in currencies_to_process)
        currencies_text: str = ", ".join([curr[1] for curr in currencies_to_process])

        # Determine check mode for display
        check_from_first_transaction: bool = getattr(self.exchange_rate_checker, "check_from_first_transaction", True)
        check_mode: str = "from first transaction" if check_from_first_transaction else "from last exchange rate"

        # Show summary and ask for confirmation
        reply = message_box.question(
            self,
            "Update Exchange Rates",
            f"Check completed ({check_mode})\n\n"
            f"Found {len(currencies_to_process)} currencies to process:\n"
            f"{currencies_text}\n\n"
            f"Missing records to add: {total_missing}\n"
            f"Existing records to update: {total_updates}\n"
            f"Total operations: {total_missing + total_updates}\n\n"
            f"This may take several minutes for large date ranges.\n"
            f"Do you want to proceed with downloading from yfinance?",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )

        if reply != QMessageBox.StandardButton.Yes:
            return

        # Start the update process
        self._start_exchange_rate_update(currencies_to_process)

    def _on_check_failed(self, error_message: str) -> None:
        """Handle check failure.

        Args:

        - `error_message` (`str`): The error message.

        """
        if hasattr(self, "check_progress_dialog"):
            self.check_progress_dialog.close()

        message_box.critical(self, "Check Failed", f"Failed to check exchange rates:\n{error_message}")
        logger.error("%s", f"❌ Check failed: {error_message}")

    def _on_check_progress_updated(self, message: str) -> None:
        """Handle progress updates from checker worker.

        Args:

        - `message` (`str`): Progress update message.

        """
        logger.info("%s", message)
        if hasattr(self, "check_progress_dialog"):
            self.check_progress_dialog.setText(message)

    def _on_currency_started(self, currency_code: str) -> None:
        """Handle currency processing start.

        Args:

        - `currency_code` (`str`): The currency code being processed.

        """
        if hasattr(self, "progress_dialog"):
            self.progress_dialog.setText(f"Processing {currency_code}...")

    def _on_description_text_edited(self, text: str) -> None:
        """Update autocomplete filter and sorting when description text changes."""
        self.description_completer_proxy.set_filter_text(text)

        if text:
            self.description_completer.setCompletionPrefix(text)
            self.description_completer.complete()
        else:
            self.description_completer_proxy.set_filter_text("")
            popup = self.description_completer.popup()
            if popup is not None and popup.isVisible():
                popup.hide()

        if self._suppress_category_suggest:
            return
        if text.strip():
            self._category_suggest_timer.start()
        else:
            self._category_suggest_timer.stop()
            self._clear_category_suggestions()

    @requires_database()
    def _on_exchange_table_double_clicked(self, index: QModelIndex) -> None:
        """Handle double-click on exchange table to open edit dialog.

        Args:

        - `index` (`QModelIndex`): Model index of the clicked cell.

        """
        # Prevent opening multiple dialogs
        if self._exchange_dialog_open:
            return

        if not index.isValid():
            return

        model = self.tableView_exchange.model()
        if not model:
            return

        # Get the row data
        row = index.row()

        # Get exchange ID from vertical header
        exchange_id = model.headerData(row, Qt.Orientation.Vertical, Qt.ItemDataRole.DisplayRole)
        if not exchange_id:
            return

        # Get all row data
        from_currency = model.data(model.index(row, 0)) or ""
        to_currency = model.data(model.index(row, 1)) or ""
        amount_from_text = model.data(model.index(row, 2)) or "0"
        amount_to_text = model.data(model.index(row, 3)) or "0"
        rate_text = model.data(model.index(row, 4)) or "0"
        fee_text = model.data(model.index(row, 5)) or "0"
        date = model.data(model.index(row, 6)) or ""
        description = model.data(model.index(row, 7)) or ""

        # Parse values
        try:
            amount_from = float(str(amount_from_text))
            amount_to = float(str(amount_to_text))
            rate = float(str(rate_text))
            fee = float(str(fee_text))
        except (ValueError, TypeError):
            message_box.warning(self, "Error", "Failed to parse exchange values")
            return

        # Get currencies list from combobox
        currencies = [self.comboBox_exchange_from.itemText(i) for i in range(self.comboBox_exchange_from.count())]

        # Prepare exchange data
        exchange_data = {
            "id": exchange_id,
            "from_currency": from_currency,
            "to_currency": to_currency,
            "amount_from": amount_from,
            "amount_to": amount_to,
            "rate": rate,
            "fee": fee,
            "date": date,
            "description": description,
        }

        # Set flag to prevent multiple dialogs
        self._exchange_dialog_open = True

        try:
            # Open dialog
            dialog = ExchangeEditDialog(self, exchange_data, currencies)

            if dialog.exec() == QDialog.DialogCode.Accepted:
                result = dialog.get_result()

                # Update the exchange record
                if self.db_manager.update_currency_exchange_full(
                    int(exchange_id),
                    result["from_currency"],
                    result["to_currency"],
                    result["amount_from"],
                    result["amount_to"],
                    result["rate"],
                    result["fee"],
                    result["date"],
                    result["description"],
                ):
                    # Save current column widths before update
                    column_widths: list[int] = self._save_table_column_widths(self.tableView_exchange)

                    # Refresh the table
                    self._load_currency_exchanges_table()

                    # Restore column widths after update
                    self._restore_table_column_widths(self.tableView_exchange, column_widths)
                else:
                    message_box.warning(self, "Error", "Failed to update exchange record")
        finally:
            # Reset flag when dialog is closed
            self._exchange_dialog_open = False

    def _on_exchange_update_finished_error(self, error_message: str, *, startup: bool = False) -> None:
        """Handle error completion of exchange rate update (startup or normal).

        Args:

        - `error_message` (`str`): The error message.
        - `startup` (`bool`): If `True`, show error in status bar; else
          close progress_dialog and show QMessageBox.

        """
        if startup:
            logger.error("%s", f"❌ [Startup] Update failed: {error_message}")
            self.statusBar().showMessage(f"Exchange rate update failed: {error_message}", 10000)
        else:
            if hasattr(self, "progress_dialog"):
                self.progress_dialog.close()
            message_box.critical(self, "Update Error", f"Failed to update exchange rates:\n{error_message}")
            logger.error("%s", f"❌ {error_message}")

    def _on_exchange_update_finished_success(
        self, processed_count: int, total_operations: int, *, startup: bool = False
    ) -> None:
        """Handle successful completion of exchange rate update (startup or normal).

        Args:

        - `processed_count` (`int`): Number of successfully processed operations.
        - `total_operations` (`int`): Total number of operations.
        - `startup` (`bool`): If `True`, show result in status bar; else
          close progress_dialog and show QMessageBox.

        """

        def _reload_if_tab_active() -> None:
            self._mark_exchange_rates_changed()
            if self._is_current_tab("tab_exchange_rates"):
                self.load_exchange_rates_table()

        if startup:
            if processed_count > 0:
                has_exchange_rates: bool = self.db_manager.has_exchange_rates_data() if self.db_manager else True
                strategy: str = "from last exchange rate date" if has_exchange_rates else "from first transaction date"
                logger.info(
                    "%s",
                    "✅ [Startup] Successfully processed "
                    f"{processed_count} out of {total_operations} "
                    f"exchange rate operations ({strategy})",
                )
                _reload_if_tab_active()

                unresolved = {}
                if hasattr(self, "startup_exchange_rate_worker") and hasattr(
                    self.startup_exchange_rate_worker, "unresolved_rates"
                ):
                    unresolved = getattr(self.startup_exchange_rate_worker, "unresolved_rates", {}) or {}
                if unresolved:
                    self._log_unresolved_exchange_rates_to_console(unresolved)
                    self.statusBar().showMessage(
                        self._format_unresolved_exchange_rates_status(unresolved),
                        15000,
                    )
                else:
                    self.statusBar().showMessage(
                        f"Exchange rates updated: {processed_count} of {total_operations} operations",
                        10000,
                    )
            else:
                logger.info("ℹ️ [Startup] No exchange rate records were processed")  # noqa: RUF001
                self.statusBar().showMessage("No exchange rate records were processed", 5000)
        else:
            if hasattr(self, "progress_dialog"):
                self.progress_dialog.close()
            if processed_count > 0:
                message_box.information(
                    self,
                    "Update Complete",
                    "Successfully completed exchange rate update:\n"
                    f"• Processed {processed_count} out of {total_operations} operations from yfinance",
                )
                _reload_if_tab_active()
            else:
                message_box.information(
                    self,
                    "Update Complete",
                    "No exchange rate records were processed.",
                )

            unresolved = {}
            if hasattr(self, "exchange_rate_worker") and hasattr(self.exchange_rate_worker, "unresolved_rates"):
                unresolved = getattr(self.exchange_rate_worker, "unresolved_rates", {}) or {}
            if unresolved:
                preview_limit = 50
                lines = ["No exchange rate data for some dates:", ""]
                for code in sorted(unresolved):
                    dates = sorted(set(unresolved[code]))
                    preview = ", ".join(dates[:preview_limit])
                    suffix = "" if len(dates) <= preview_limit else f" … (+{len(dates) - preview_limit} more)"
                    lines.append(f"{code}: {preview}{suffix}")
                message_box.warning(self, "Missing Exchange Rates", "\n".join(lines))

    def _on_finance_heatmap_next_period(self) -> None:
        self._step_finance_heatmap_period(1)

    def _on_finance_heatmap_prev_period(self) -> None:
        self._step_finance_heatmap_period(-1)

    def _on_net_negative_revisions_clicked(
        self,
        currency_id: int,
        diff_minor: int,
        table: QTableWidget,
    ) -> None:
        """Net positive diff by removing recent Revision Expense rows and optional remainder."""
        dialog = table.window()
        self._set_descendant_buttons_enabled(dialog, enabled=False)
        QApplication.processEvents()
        try:
            if self.db_manager is None:
                return

            currency_info = self.db_manager.get_currency_by_id(currency_id)
            if not currency_info:
                message_box.warning(self, "Revision", "Currency not found")
                return
            currency_code = currency_info[0]

            revision_rows = self.db_manager.get_revision_expense_transactions(currency_id)
            plan = plan_revision_expense_consolidation_for_positive_diff(revision_rows, diff_minor)
            if plan is None:
                message_box.warning(self, "Revision", "Cannot net revisions for this currency")
                return

            ids_to_delete, remainder_minor = plan
            ids_set = set(ids_to_delete)
            deleted_amounts: list[str] = []
            for row in revision_rows:
                if len(row) < MIN_TRANSACTION_ROW_LENGTH:
                    continue
                if int(row[0]) not in ids_set:
                    continue
                amount_major = self.db_manager.convert_from_minor_units(int(row[1]), currency_id)
                deleted_amounts.append(f"{amount_major:,.2f}")

            if remainder_minor > 0:
                remainder_major = self.db_manager.convert_from_minor_units(remainder_minor, currency_id)
                remainder_line = f"Add Revision Expense {with_currency(f'{remainder_major:,.2f}', currency_code)}."
            else:
                remainder_line = "No new revision will be added."

            delete_summary = ", ".join(deleted_amounts)
            reply = message_box.question(
                self,
                "Net revisions",
                f"Delete {len(ids_to_delete)} revision(s) ({delete_summary} {currency_code}) "
                f"to net the balance difference?\n{remainder_line}",
                QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
                QMessageBox.StandardButton.No,
            )
            if reply != QMessageBox.StandardButton.Yes:
                return

            category_id = self.db_manager.get_id("categories", "name", "Revision Expense")
            if category_id is None:
                message_box.warning(self, "Revision", "Category 'Revision Expense' not found")
                return

            for transaction_id in ids_to_delete:
                if not self.db_manager.delete_transaction(transaction_id):
                    message_box.warning(self, "Revision", f"Failed to delete transaction {transaction_id}")
                    return

            if remainder_minor > 0:
                today = datetime.now(UTC).astimezone().date().strftime("%Y-%m-%d")
                description = f"Revision for {currency_code}"
                if not self.db_manager.add_transaction(
                    0.0,
                    description,
                    category_id,
                    currency_id,
                    today,
                    "revision",
                    amount_minor=remainder_minor,
                ):
                    message_box.warning(self, "Revision", "Failed to add consolidated revision")
                    return

            self._ui_refresh_scheduler.stop()
            self._mark_summary_dirty()
            self.update_summary_labels()
            self._summary_dirty = False
            QTimer.singleShot(0, self._refresh_transactions_table)
            self._refresh_test_balance_dialog_table(table)
        finally:
            self._set_descendant_buttons_enabled(dialog, enabled=True)

    def _on_progress_updated(self, message: str) -> None:
        """Handle progress updates from worker.

        Args:

        - `message` (`str`): Progress update message.

        """
        logger.info("%s", message)
        if hasattr(self, "progress_dialog"):
            self.progress_dialog.setText(message)

    def _on_rate_added(self, currency_code: str, rate: float, date_str: str) -> None:
        """Handle successful rate addition.

        Args:

        - `currency_code` (`str`): The currency code.
        - `rate` (`float`): The exchange rate.
        - `date_str` (`str`): The date string.

        """
        logger.info("%s", f"✅ Added {currency_code}/USD rate: {rate:.6f} for {date_str}")

    def _on_startup_check_completed(self, currencies_to_process: list) -> None:
        """Handle successful completion of startup exchange rate check.

        Args:

        - `currencies_to_process` (`list`): List of currencies that need processing.

        """
        # If no currencies need processing, cleanup and exit
        if not currencies_to_process:
            logger.info("✅ [Startup] All exchange rates are up to date.")
            self.statusBar().showMessage("Exchange rates are up to date", 5000)
            return

        # Calculate totals
        total_missing: int = sum(len(records["missing_dates"]) for _, _, records in currencies_to_process)
        total_updates: int = sum(len(records["existing_records"]) for _, _, records in currencies_to_process)
        currencies_text: str = ", ".join([curr[1] for curr in currencies_to_process])

        # Determine the strategy used
        has_exchange_rates: bool = self.db_manager.has_exchange_rates_data() if self.db_manager else False
        strategy: str = "from last exchange rate date" if has_exchange_rates else "from first transaction date"

        logger.info("%s", f"🔄 [Startup] Strategy: Update {strategy}")
        logger.info("%s", f"📊 [Startup] Found {len(currencies_to_process)} currencies to process: {currencies_text}")
        logger.info("%s", f"📊 [Startup] Missing records: {total_missing}, Updates: {total_updates}")

        self.statusBar().showMessage(
            f"Downloading exchange rates {strategy}: "
            f"{len(currencies_to_process)} currencies, {total_missing + total_updates} operations"
        )

        # Start the update process
        self._start_startup_exchange_rate_update(currencies_to_process)

    def _on_startup_check_failed(self, error_message: str) -> None:
        """Handle startup check failure.

        Args:

        - `error_message` (`str`): The error message.

        """
        logger.error("%s", f"❌ [Startup] Check failed: {error_message}")
        self.statusBar().showMessage(f"Exchange rate check failed: {error_message}", 10000)

    def _on_startup_check_progress_updated(self, message: str) -> None:
        """Handle progress updates from startup checker worker.

        Args:

        - `message` (`str`): Progress update message.

        """
        logger.info("%s", f"[Startup] {message}")
        self.statusBar().showMessage(f"Checking exchange rates: {message}")

    def _on_startup_currency_started(self, currency_code: str) -> None:
        """Handle currency processing start for startup.

        Args:

        - `currency_code` (`str`): The currency code being processed.

        """
        logger.info("%s", f"[Startup] Processing {currency_code}...")
        self.statusBar().showMessage(f"Downloading exchange rates: processing {currency_code}...")

    def _on_startup_progress_updated(self, message: str) -> None:
        """Handle progress updates from startup worker.

        Args:

        - `message` (`str`): Progress update message.

        """
        logger.info("%s", f"[Startup] {message}")
        self.statusBar().showMessage(f"Downloading exchange rates: {message}")

    def _on_startup_rate_added(self, currency_code: str, rate: float, date_str: str) -> None:
        """Handle successful rate addition for startup.

        Args:

        - `currency_code` (`str`): The currency code.
        - `rate` (`float`): The exchange rate.
        - `date_str` (`str`): The date string.

        """
        logger.info("%s", f"✅ [Startup] Added {currency_code}/USD rate: {rate:.6f} for {date_str}")

    def _on_startup_update_finished_error(self, error_message: str) -> None:
        """Handle error completion of startup update."""
        self._on_exchange_update_finished_error(error_message, startup=True)

    def _on_startup_update_finished_success(self, processed_count: int, total_operations: int) -> None:
        """Handle successful completion of startup update."""
        self._on_exchange_update_finished_success(processed_count, total_operations, startup=True)

    def _on_tag_suggest_chosen(self, name: str) -> None:
        """Insert a suggested tag in place of the fragment being typed."""
        self.lineEdit_tag.setText(apply_tag_suggestion(self.lineEdit_tag.text(), name))
        self._hide_tag_suggestions()

    def _on_tag_text_edited(self, text: str) -> None:
        """Show matching known tags once the current fragment is long enough."""
        popup = getattr(self, "_tag_suggest_popup", None)
        if not isinstance(popup, TagSuggestPopup):
            return
        prefix, fragment = tag_fragment_parts(text)
        query = fragment.strip()
        if len(query) <= TAG_SUGGEST_MIN_CHARS:
            popup.hide_suggestions()
            return
        selected = parse_tag_text(prefix)
        matches = matching_known_tags(self._get_tags_for_delegate(), query, exclude=selected)
        if not matches:
            popup.hide_suggestions()
            return
        popup.show_matches(self.lineEdit_tag, matches, selected)

    def _on_transaction_selection_changed(self, current: QModelIndex, _previous: QModelIndex) -> None:
        """Handle transaction selection change and copy data to form fields (except tag).

        Args:

        - `current` (`QModelIndex`): The current selected index.
        - `_previous` (`QModelIndex`): The previously selected index.

        """
        # Don't copy data if right click is in progress
        if hasattr(self, "_right_click_in_progress") and self._right_click_in_progress:
            return
        if getattr(self, "_suppress_transaction_form_fill", False):
            return

        if not current.isValid():
            return

        if self.db_manager is None:
            return

        try:
            source_index, source_model = map_transactions_index_to_source(current)
            if not isinstance(source_model, QStandardItemModel) or not source_index.isValid():
                return

            # Get the row ID from vertical header
            row_id_item = source_model.verticalHeaderItem(source_index.row())
            if row_id_item is None:
                return

            transaction_id: int = int(row_id_item.text())

            # Get transaction data from database
            transaction_data = self.db_manager.get_transaction_by_id(transaction_id)
            if not transaction_data:
                return

            amount_cents: int = transaction_data[1]
            description: str = transaction_data[2]
            category_id: int = transaction_data[3]
            currency_id: int = transaction_data[4]

            # Get category and currency information
            category_data = self.db_manager.get_category_by_id(category_id)
            currency_data = self.db_manager.get_currency_by_id(currency_id)

            if not category_data or not currency_data:
                return

            # Convert amount from minor units to display format
            amount: float = self.db_manager.convert_from_minor_units(amount_cents, currency_id)

            # Populate form fields
            self.lineEdit_description.setText(description)
            self.doubleSpinBox_amount.setValue(amount)

            # Set currency in comboBox
            currency_code: str = currency_data[0]  # currency_code
            index: int = self.comboBox_currency.findText(currency_code)
            if index >= 0:
                self.comboBox_currency.setCurrentIndex(index)

            # Set category label
            category_name: str = category_data[1]  # name
            category_type: int = category_data[2]  # type
            display_text: str = f"{category_name} ({'Income' if category_type == 1 else 'Expense'})"
            refresh_category_state_label(self, display_text)

            # Select category in listView_categories
            self._select_category_by_id(category_id)

        except Exception:
            logger.exception("Error copying transaction data to form")

    def _on_transactions_scroll(self, value: int) -> None:
        """Trigger loading more transactions when scrolled near the bottom."""
        scrollbar = self.tableView_transactions.verticalScrollBar()
        on_scroll_load_more(value, scrollbar.maximum(), self._load_more_transactions)

    def _on_update_finished_error(self, error_message: str) -> None:
        """Handle error completion."""
        self._on_exchange_update_finished_error(error_message, startup=False)

    def _on_update_finished_success(self, processed_count: int, total_operations: int) -> None:
        """Handle successful completion."""
        self._on_exchange_update_finished_success(processed_count, total_operations, startup=False)

    def _on_use_date_filter_toggled(self, *_args: object) -> None:
        """Toggle date edit widgets and refresh the transactions table filter."""
        self._update_date_filter_controls_enabled()
        self.apply_filter()

    def _open_amount_expression_dialog(self) -> None:
        """Open expression dialog and apply the result to `doubleSpinBox_amount`."""
        dialog = AmountExpressionDialog(
            self,
            minimum=float(self.doubleSpinBox_amount.minimum()),
            maximum=float(self.doubleSpinBox_amount.maximum()),
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        result = dialog.get_result()
        if result is None:
            return
        self.doubleSpinBox_amount.setValue(result)
        self.doubleSpinBox_amount.setFocus()
        self.doubleSpinBox_amount.selectAll()

    def _open_tag_picker_for_entry(self) -> None:
        """Open the tag check-list as a popup under the Tags field."""
        self._hide_tag_suggestions()
        selected = parse_tag_text(self.lineEdit_tag.text())
        result = pick_transaction_tags(
            self.lineEdit_tag,
            self._get_tags_for_delegate(),
            selected,
        )
        if result is not None:
            self.lineEdit_tag.setText(result)

    def _open_text_input_dialog(
        self,
        default_date: QDate,
        *,
        initial_text: str | None = None,
        focus_text_on_show: bool = True,
    ) -> None:
        """Show purchase table dialog and process accepted input."""
        if self.db_manager is None:
            return

        default_currency: str | None = self.db_manager.get_default_currency()
        currency_symbol = ""
        if default_currency:
            default_currency_info = self.db_manager.get_currency_by_code(default_currency)
            if default_currency_info:
                currency_symbol = default_currency_info[2]

        dialog = TextInputDialog(
            self,
            default_date=default_date,
            initial_text=initial_text,
            focus_text_on_show=focus_text_on_show,
            currency_symbol=currency_symbol,
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        items = dialog.get_items()
        date = dialog.get_date()
        if items and date:
            self._process_purchase_items(items, date)

    def _plot_compare_flow_series_line(
        self,
        ax: Any,
        series: list[tuple[int, float, str]],
        fig: Figure,
        *,
        color: str,
        label: str,
        period: str,
        currency_symbol: str,
        linestyle: str = "--",
        linewidth: float = CHART_LINEWIDTH,
    ) -> None:
        x_values = [period_index for period_index, _value, _bucket_end in series]
        y_values = [value for _period_index, value, _bucket_end in series]
        self._plot_compare_line(
            ax,
            x_values,
            y_values,
            color=color,
            label=label,
            linestyle=linestyle,
            linewidth=linewidth,
            annotate_last_point=False,
        )
        self._annotate_compare_flow_chart_extrema(
            ax,
            series,
            fig,
            period=period,
            currency_symbol=currency_symbol,
            point_color=color,
        )

    def _plot_compare_line(
        self,
        ax: Any,
        x_values: list[int],
        y_values: list[float],
        *,
        color: str,
        label: str,
        linestyle: str,
        linewidth: float,
        annotate_last_point: bool = True,
    ) -> None:
        max_points = 10
        ax.plot(
            x_values,
            y_values,
            color=color,
            linestyle=linestyle,
            linewidth=linewidth,
            alpha=0.8,
            label=label,
            marker="o" if len(x_values) <= max_points else None,
            markersize=4,
        )
        if not annotate_last_point or not x_values or not y_values:
            return
        last_x = x_values[-1]
        last_y = y_values[-1]
        period_label = label.replace(" (Current)", "")
        label_text = f"{period_label}: {self._format_chart_last_point_value(last_y)}"
        self._annotate_chart_last_point(ax, float(last_x), last_y, label_text)

    def _plot_compare_series_on_axes(
        self,
        ax: Any,
        series_data: list[list[tuple[int, float]]],
        labels: list[str],
        colors: list[str],
        *,
        max_x_limit: int,
    ) -> None:
        current_series: tuple[list[int], list[float]] | None = None
        current_color: str | None = None
        current_label: str | None = None

        for index, (data, color, label) in enumerate(zip(series_data, colors, labels, strict=False)):
            if not data:
                continue
            x_values = [item[0] for item in data]
            y_values = [item[1] for item in data]
            if index == 0 or "(Current)" in label:
                current_series = (x_values, y_values)
                current_color = color
                current_label = label
                continue

            self._plot_compare_line(
                ax,
                x_values,
                y_values,
                color=color,
                label=label,
                linestyle="--",
                linewidth=2,
            )

        if current_series is not None and current_color is not None and current_label is not None:
            x_values, y_values = current_series
            self._plot_compare_line(
                ax,
                x_values,
                y_values,
                color=current_color,
                label=current_label,
                linestyle="-",
                linewidth=3,
            )

        ax.set_xlim(1, max(max_x_limit, 1))
        ax.set_xticks(self._sparse_integer_ticks(max_x_limit))
        ax.grid(visible=True, alpha=0.3)
        ax.legend(loc="upper left", fontsize=10)

    @staticmethod
    def _plot_signed_net_line_segments(
        ax: Any,
        x_nums: list[float],
        y_values: list[float],
        *,
        positive_color: str,
        negative_color: str,
    ) -> None:
        """Draw line segments in positive/negative colors, splitting at zero crossings."""
        if len(x_nums) <= 1:
            return
        for index in range(len(x_nums) - 1):
            x0 = x_nums[index]
            y0 = y_values[index]
            x1 = x_nums[index + 1]
            y1 = y_values[index + 1]
            y0_nonneg = y0 >= 0
            y1_nonneg = y1 >= 0
            if y0_nonneg == y1_nonneg:
                segment_color = positive_color if y0_nonneg else negative_color
                ax.plot(
                    [x0, x1],
                    [y0, y1],
                    color=segment_color,
                    linewidth=CHART_LINEWIDTH,
                    solid_capstyle="round",
                    zorder=3,
                )
                continue
            if y1 == y0:
                continue
            # y0 + t*(y1 - y0) = 0
            t = y0 / (y0 - y1)
            xc = x0 + t * (x1 - x0)
            first_color = positive_color if y0_nonneg else negative_color
            second_color = positive_color if y1_nonneg else negative_color
            ax.plot(
                [x0, xc],
                [y0, 0.0],
                color=first_color,
                linewidth=CHART_LINEWIDTH,
                solid_capstyle="round",
                zorder=3,
            )
            ax.plot(
                [xc, x1],
                [0.0, y1],
                color=second_color,
                linewidth=CHART_LINEWIDTH,
                solid_capstyle="round",
                zorder=3,
            )

    @requires_database(is_show_warning=False)
    def _populate_chart_categories_list(self) -> None:
        """Fill chart categories list with checkable categories (expenses checked by default)."""
        if self.db_manager is None:
            return

        model = QStandardItemModel()
        for cat_id, name, category_type, icon, *_rest in self.db_manager.get_all_categories():
            display_text = f"{name} (Income)" if category_type == 1 else name
            lucide = str(_rest[1] or "") if len(_rest) > 1 else ""

            item = QStandardItem(display_text)
            item.setCheckable(True)
            item.setCheckState(Qt.CheckState.Checked if category_type == 0 else Qt.CheckState.Unchecked)
            item.setData(name, Qt.ItemDataRole.UserRole)
            item.setData(int(category_type), Qt.ItemDataRole.UserRole + 1)
            item.setData(int(cat_id), Qt.ItemDataRole.UserRole + 2)
            painted = category_lucide_icon(str(icon or ""), lucide_name=lucide)
            if not painted.isNull():
                item.setIcon(painted)
            model.appendRow(item)

        self.list_chart_categories.setModel(model)
        model.dataChanged.connect(self._update_finance_chart)

    def _populate_form_from_description(self, description: str) -> None:
        """Populate form fields based on description from database.

        Args:

        - `description` (`str`): The transaction description.

        """
        if not self._validate_database_connection():
            return

        if self.db_manager is None:
            return

        # Save current date before populating form
        current_date: QDate = self.dateEdit.date()

        try:
            catalog_item = self.db_manager.get_standard_item_by_name(description)
            if catalog_item is not None:
                category_name = str(catalog_item[4])
                if category_name:
                    self._select_category_by_name(category_name)

            # Get the most recent transaction with this description (for amount/currency)
            query: str = """
                SELECT t.amount, cat.name, c.code
                FROM transactions t
                JOIN categories cat ON t._id_categories = cat._id
                JOIN currencies c ON t._id_currencies = c._id
                WHERE t.description = :description
                ORDER BY t.date DESC, t._id DESC
                LIMIT 1
            """

            rows: list = self.db_manager.get_rows(query, {"description": description})

            if rows:
                amount_cents: int
                category_name: str
                currency_code: str
                amount_cents, category_name, currency_code = rows[0]

                # Populate form fields
                amount: float = float(amount_cents) / 100  # Convert from cents
                self.doubleSpinBox_amount.setValue(amount)

                # Prefer catalog category; fall back to last transaction category
                if catalog_item is None and category_name:
                    self._select_category_by_name(category_name)

                # Set currency if found
                if currency_code:
                    index: int = self.comboBox_currency.findText(currency_code)
                    if index >= 0:
                        self.comboBox_currency.setCurrentIndex(index)

        except Exception:
            logger.exception("Error populating form from description")
        finally:
            # Always restore the original date
            self.dateEdit.setDate(current_date)

    def _process_purchase_items(self, parsed_items: list, purchase_date: str) -> None:
        """Add validated purchase items to the database.

        Args:

        - `parsed_items` (`list[ParsedPurchaseItem]`): Purchases from the table dialog.
        - `purchase_date` (`str`): Date for purchases in yyyy-MM-dd format.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        if not parsed_items:
            message_box.information(self, "No Items", "No valid purchase items found.")
            return

        # Get default currency ID
        default_currency: str | None = self.db_manager.get_default_currency()
        if not default_currency:
            message_box.warning(self, "Error", "No default currency set")
            return

        default_currency_info = self.db_manager.get_currency_by_code(default_currency)
        default_currency_id: int = default_currency_info[0]

        # Add items to database
        success_count: int = 0
        error_count: int = 0
        error_messages: list[str] = []

        for item in parsed_items:
            try:
                # Find or create category
                category_id: int | None = self._get_or_create_category(item.category)
                if not category_id:
                    error_count += 1
                    error_messages.append(f"Failed to create category: {item.category}")
                    continue

                # Add transaction
                success: bool = self.db_manager.add_transaction(
                    amount=item.amount,
                    description=item.name,
                    category_id=category_id,
                    currency_id=default_currency_id,
                    date=purchase_date,
                    tag="",
                )

                if success:
                    success_count += 1
                else:
                    error_count += 1
                    error_messages.append(f"Failed to add: {item.name}")
            except Exception as e:
                error_count += 1
                error_messages.append(f"Error adding {item.name}: {e}")

        # Show results
        if success_count > 0:
            self._refresh_after_transaction_add(categories_may_change=True)
            # Keep the New transaction date in sync with the purchases just added.
            purchase_qdate = QDate.fromString(purchase_date, "yyyy-MM-dd")
            if purchase_qdate.isValid():
                self.dateEdit.setDate(purchase_qdate)
            # `update_all` used to call `_clear_all_forms`; keep the category reset here.
            self._clear_category_selection()

        max_error_messages = 10
        if error_count > 0:
            error_text: str = f"Added {success_count} purchases successfully.\n\nErrors:\n" + "\n".join(
                error_messages[:max_error_messages]
            )
            if len(error_messages) > max_error_messages:
                error_text += f"\n... and {len(error_messages) - 10} more errors"
            message_box.warning(self, "Results", error_text)
        else:
            toast = toast_notification.ToastNotification(
                f"Successfully added {success_count} purchases.",
                duration=2000,
                parent=self,
            )
            toast.present()

    def _prompt_compare_last_years_start(self) -> bool:
        """Ask for the day and month when each comparison year begins."""
        dialog = ChartYearStartDialog(
            self,
            start_month=self._compare_last_years_start_month,
            start_day=self._compare_last_years_start_day,
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return False
        month, day = dialog.get_year_start()
        self._compare_last_years_start_month = month
        self._compare_last_years_start_day = day
        return True

    def _refresh_after_transaction_add(self, *, categories_may_change: bool = False) -> None:
        """Reload transactions table immediately; defer summary and secondary UI."""
        self._suppress_transaction_form_fill = True
        try:
            self._refresh_transactions_table()
        finally:
            self._suppress_transaction_form_fill = False
        self._clear_category_selection()
        QTimer.singleShot(0, self._clear_category_selection)
        self._mark_summary_dirty()
        self._mark_transactions_changed(categories_may_change=categories_may_change)
        self._arm_background_transaction_translate_timer()

    def _refresh_secondary_ui_after_transactions_changed(
        self,
        *,
        categories_may_change: bool,
        reload_transactions: bool = False,
    ) -> None:
        """Apply deferred UI updates after transaction changes (main-thread timer)."""
        if getattr(self, "_is_closing", False):
            return
        if reload_transactions:
            self._refresh_transactions_table()
        self._refresh_summary_if_needed()
        self._update_accounts_balance_display()
        if categories_may_change:
            self._update_comboboxes()
            self.update_filter_comboboxes()
            self._connect_table_auto_save_signals()
            # `setModel` on `listView_categories` can restore a current row after clear.
            self._clear_category_selection()
            QTimer.singleShot(0, self._clear_category_selection)

    def _refresh_summary_if_needed(self) -> None:
        """Recompute summary labels when transaction data changed."""
        if self._summary_dirty:
            self.update_summary_labels()
            self._summary_dirty = False

    def _refresh_test_balance_dialog_table(self, table: QTableWidget) -> None:
        """Recompute natural reconciliation and refresh balance-check table."""
        if self.db_manager is None:
            return
        refreshed_tx = self.db_manager.get_all_transactions()
        refreshed_ex = self.db_manager.get_all_currency_exchanges()
        refreshed_accounts = self.db_manager.get_all_accounts()
        refreshed_natural = get_natural_currency_reconciliation(
            refreshed_tx, refreshed_ex, refreshed_accounts, self.db_manager
        )
        self._refresh_test_balance_table(table, refreshed_natural)

    def _refresh_test_balance_table(self, table: QTableWidget, natural_rows: list[dict[str, Any]]) -> None:
        """Refresh per-currency rows in test balance table."""
        for row_idx, item in enumerate(natural_rows):
            cid = int(item["currency_id"])
            j_maj = self.db_manager.convert_from_minor_units(int(item["journal_minor"]), cid)
            a_maj = self.db_manager.convert_from_minor_units(int(item["accounts_minor"]), cid)
            d_minor = int(item["diff_minor"])
            d_maj = self.db_manager.convert_from_minor_units(d_minor, cid)
            table.setItem(row_idx, 1, QTableWidgetItem(f"{j_maj:,.2f}"))
            table.setItem(row_idx, 2, QTableWidgetItem(f"{a_maj:,.2f}"))
            table.setItem(row_idx, 3, QTableWidgetItem(f"{d_maj:,.2f}"))
            self._set_balance_check_action_cell(table, row_idx, cid, d_minor)

    def _refresh_transaction_day_totals_after_edit(
        self,
        top_left: QModelIndex,
        bottom_right: QModelIndex,
    ) -> None:
        """Update Total per day in the open table; refresh today/yesterday labels.

        Reloads neither the transactions table nor other tabs. Summary labels and
        the dashboard update only when the edit touches today or yesterday.

        """
        proxy_model = self.models.get("transactions")
        if proxy_model is None:
            return
        source_model = ultimate_transactions_source(proxy_model)
        if not isinstance(source_model, QStandardItemModel):
            return

        today = QDate.currentDate().toString("yyyy-MM-dd")
        yesterday = QDate.currentDate().addDays(-1).toString("yyyy-MM-dd")
        date_column_changed = top_left.column() <= TRANSACTION_COL_DATE <= bottom_right.column()
        touches_recent_day = False
        for row in range(top_left.row(), bottom_right.row() + 1):
            date_item = source_model.item(row, TRANSACTION_COL_DATE)
            if date_item is not None and date_item.text() in {today, yesterday}:
                touches_recent_day = True
                break

        refresh_transaction_day_totals(source_model, self.db_manager)
        if isinstance(self.tableView_transactions.model(), TransactionDayHeaderProxy):
            apply_transaction_day_header_spans(self.tableView_transactions)
        self.tableView_transactions.viewport().update()

        self._mark_summary_dirty()
        if date_column_changed or touches_recent_day:
            self._refresh_summary_if_needed()

    def _refresh_transactions_table(self) -> None:
        """Reload transactions table, keeping active filters when applied."""
        if self._transactions_filter_is_active():
            self.apply_filter()
        else:
            self._load_transactions_table()
            self._connect_table_auto_save_signals()

    def _refresh_visible_table_column_widths(self) -> None:
        """Re-apply resizable column modes after a hidden tab becomes visible."""
        if self._is_current_tab("tab_transactions"):
            self._setup_transactions_table_column_widths()
            return
        if self._is_current_tab("tab_exchange_rates"):
            from harrix_swiss_knife.apps.finance.layout_chrome import (  # noqa: PLC0415
                apply_exchange_rates_table_column_widths,
            )

            if self.tableView_exchange_rates.model() is not None:
                apply_exchange_rates_table_column_widths(self.tableView_exchange_rates, force=True)
            return
        tables: list[tuple[QTableView, bool]] = [
            (self.tableView_accounts, False),
            (self.tableView_exchange, False),
        ]
        for table_view, stretch_last in tables:
            if not table_view.isVisible() or table_view.model() is None:
                continue
            make_table_columns_resizable(table_view, stretch_last=stretch_last)
            enable_table_header_sorting(table_view)
            apply_stored_table_header_sort(table_view)

    def _report_transaction_translate_completion(self, *, prefix: str = "") -> None:
        """Report remaining untranslated rows and offer another batch."""
        if self.db_manager is None:
            return
        remaining = self.db_manager.count_transactions_missing_description_en()
        if remaining == 0:
            message = "All transactions have an English description. Everything is translated."
            if prefix:
                message = f"{prefix}\n\n{message}"
            message_box.information(self, "Translate with AI", message)
            return
        limit = self._finance_transactions_translate_descriptions_limit()
        message = (
            f"{remaining} transaction(s) still have an empty or NULL English description.\n\n"
            f"Run Translate with AI again? The next batch processes up to {limit} unique descriptions."
        )
        if prefix:
            message = f"{prefix}\n\n{message}"
        answer = message_box.question(
            self,
            "Translate with AI",
            message,
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        if answer == QMessageBox.StandardButton.Yes:
            self.on_translate_with_ai()

    def _reset_transactions_pagination_state(self) -> None:
        """Reset pagination counters and display state for transactions table."""
        self._transactions_pagination.reset()
        self._transactions_dates_with_totals = set()
        self._transactions_date_color_map = {}
        self._transactions_color_index = 0

    def _restore_table_column_widths(self, table_view: QTableView, column_widths: list[int]) -> None:
        """Restore column widths for a table view.

        Args:

        - `table_view` (`QTableView`): The table view to restore column widths for.
        - `column_widths` (`list[int]`): List of column widths to restore.

        """
        header = table_view.horizontalHeader()
        if column_widths and header.count() == len(column_widths):
            for i, width in enumerate(column_widths):
                table_view.setColumnWidth(i, width)

    def _run_background_transaction_translate(self) -> None:
        """Fill missing transactions.description_en in the background without dialogs or toasts."""
        if not isValid(self) or self._is_closing or self.db_manager is None:
            return
        if self._bg_tx_translate_state.worker is not None:
            return

        unique_descriptions_limit = self._finance_transactions_translate_descriptions_limit()
        descriptions_for_ai: list[str] = []

        while True:
            descriptions = self.db_manager.get_unique_transaction_descriptions_missing_description_en(
                limit=unique_descriptions_limit,
            )
            if not descriptions:
                self._clear_background_transaction_translate_status()
                self._stop_background_transaction_translate_timer()
                return

            known_translations = self.db_manager.lookup_existing_description_en_for_descriptions(descriptions)
            if known_translations:
                self._commit_transaction_translations(known_translations, show_completion=False)

            descriptions_for_ai = [desc for desc in descriptions if desc not in known_translations]
            if descriptions_for_ai:
                break
            # This batch was fully covered by existing DB translations; try the next batch.

        descriptions_text = "\n".join(descriptions_for_ai)
        try:
            prompt_text = build_prompt(
                self._app_config,
                "finance_transactions_translate_descriptions",
                {"TRANSACTION_DESCRIPTIONS": descriptions_text},
            )
        except ValueError:
            self._on_background_transaction_translate_failed()
            return

        if not isValid(self) or self._is_closing:
            return
        remaining = self.db_manager.count_transactions_missing_description_en()
        translate_status = format_translate_progress_status(
            _BACKGROUND_TX_TRANSLATE_STATUS,
            remaining,
            item_label="descriptions left",
        )
        self.statusBar().showMessage(translate_status)

        def on_success(response_text: str) -> None:
            if not isValid(self):
                return
            self._apply_background_transaction_translate_response(response_text, descriptions_for_ai)

        def on_error(_message: str) -> None:
            if not isValid(self):
                return
            self._on_background_transaction_translate_failed()

        def on_cancelled() -> None:
            if not isValid(self):
                return
            self._on_background_transaction_translate_failed()

        started = run_bothub_request(
            self,
            self._app_config,
            prompt_text,
            on_success,
            toast_message=translate_status,
            is_busy=lambda: isValid(self) and self._bg_tx_translate_state.worker is not None,
            state=self._bg_tx_translate_state,
            on_error=on_error,
            on_cancelled=on_cancelled,
            offer_retry=False,
            owner_modal=False,
            show_toast=False,
            show_validation_errors=False,
        )
        if not started:
            self._on_background_transaction_translate_failed()

    def _run_category_suggestions(self) -> None:
        """Debounced fuzzy category suggestion from the current description text."""
        if self._suppress_category_suggest:
            return
        text = self.lineEdit_description.text().strip()
        if not text:
            self._clear_category_suggestions()
            return

        category_names: list[str] = []
        category_aliases: dict[str, list[str]] = {}
        for _index, category_name, local in iter_category_picker_rows(self):
            category_names.append(category_name)
            aliases = [category_name]
            if local:
                aliases.append(local)
            category_aliases[category_name] = aliases
        if not category_names:
            return
        suggested = suggest_categories(
            text,
            self._description_category_pairs,
            category_names,
            category_aliases=category_aliases,
        )
        self._apply_category_suggestions(suggested)

    def _save_table_column_widths(self, table_view: QTableView) -> list[int]:
        """Save column widths for a table view.

        Args:

        - `table_view` (`QTableView`): The table view to save column widths for.

        Returns:

        - `list[int]`: List of column widths.

        """
        header = table_view.horizontalHeader()
        return [table_view.columnWidth(i) for i in range(header.count())]

    def _schedule_description_filter(self, *_args: object) -> None:
        """Restart debounce timer so description filter runs after typing pauses."""
        self._update_clear_filter_button_visibility()
        self._description_filter_timer.start()

    def _select_category_by_id(self, category_id: int) -> None:
        """Select category in listView_categories by database ID.

        Args:

        - `category_id` (`int`): Database ID of the category to select.

        """
        if not self._validate_database_connection():
            return

        if self.db_manager is None:
            return

        try:
            # Get category name by ID using get_id method
            query: str = "SELECT name FROM categories WHERE _id = :category_id"
            rows: list = self.db_manager.get_rows(query, {"category_id": category_id})
            if not rows:
                logger.info("%s", f"Category with ID {category_id} not found")
                return

            category_name: str = rows[0][0]
            self._select_category_by_name(str(category_name))

        except Exception:
            logger.exception("Error selecting category by ID")

    def _select_category_by_name(self, category_name: str) -> None:
        """Select a category in `listView_categories` by stored name (`UserRole`)."""
        if not category_name:
            return
        index = find_category_in_picker(self, category_name)
        if index is None:
            return
        self.listView_categories.setCurrentIndex(index)
        selection_model = self.listView_categories.selectionModel()
        if selection_model is not None:
            selection_model.select(index, QItemSelectionModel.SelectionFlag.ClearAndSelect)
        refresh_category_state_label(self, self._category_form_label_from_index(index))
        QTimer.singleShot(0, self._clear_category_suggestions)

    def _select_only_chart_categories(self, category_type: int) -> None:
        """Check categories of the given type and uncheck all others (0 expense, 1 income)."""
        model = self.list_chart_categories.model()
        if not isinstance(model, QStandardItemModel):
            return

        model.blockSignals(True)  # noqa: FBT003
        try:
            for row in range(model.rowCount()):
                item = model.item(row)
                if item is None:
                    continue
                item.setCheckState(
                    Qt.CheckState.Checked
                    if item.data(Qt.ItemDataRole.UserRole + 1) == category_type
                    else Qt.CheckState.Unchecked
                )
        finally:
            model.blockSignals(False)  # noqa: FBT003
        self._update_finance_chart()

    def _selected_exchange_label(self) -> str:
        """Return a short label for the selected currency exchange row."""
        model = self.tableView_exchange.model()
        index = self.tableView_exchange.currentIndex()
        if model is None or not index.isValid():
            return ""
        from_currency = model.data(model.index(index.row(), 0)) or ""
        to_currency = model.data(model.index(index.row(), 1)) or ""
        date = model.data(model.index(index.row(), 6)) or ""
        label = f"{from_currency} → {to_currency}".strip()
        if date:
            return f"{label} on {date}"
        return label

    def _send_purchases_to_ai(
        self,
        raw_text: str,
        images_data: list[tuple[bytes, str]] | None = None,
    ) -> None:
        """Send purchase text and optional images to BotHub, then open the preview dialog."""
        try:
            prompt_text = build_prompt(self._app_config, "finance_purchases_to_tsv", {"RAW_DATA": raw_text})
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        def on_success(response_text: str) -> None:
            self._open_text_input_dialog(
                self.dateEdit.date(),
                initial_text=response_text,
                focus_text_on_show=False,
            )

        run_bothub_request(
            self,
            self._app_config,
            prompt_text,
            on_success,
            images=images_data or None,
            is_busy=lambda: self._bothub_state.worker is not None,
            state=self._bothub_state,
        )

    def _set_balance_check_action_cell(
        self,
        table: QTableWidget,
        row_idx: int,
        currency_id: int,
        diff_minor: int,
    ) -> None:
        """Set Action column widgets for one balance-check row."""
        if diff_minor == 0:
            table.removeCellWidget(row_idx, 4)
            table.setItem(row_idx, 4, QTableWidgetItem("-"))
            return

        container = QWidget(table)
        layout = QHBoxLayout(container)
        layout.setContentsMargins(2, 2, 2, 2)
        layout.setSpacing(4)

        add_btn = make_lucide_push_button("Add revision", "plus", parent=container)
        add_btn.clicked.connect(
            lambda _checked=False, c=currency_id, dm=diff_minor: self._on_add_revision_clicked(c, dm, table)
        )
        layout.addWidget(add_btn)

        if diff_minor > 0 and self._can_net_negative_revisions(currency_id, diff_minor):
            net_btn = make_lucide_push_button("Net revisions", "calculator", parent=container)
            net_btn.clicked.connect(
                lambda _checked=False, c=currency_id, dm=diff_minor: self._on_net_negative_revisions_clicked(
                    c, dm, table
                )
            )
            layout.addWidget(net_btn)

        table.setCellWidget(row_idx, 4, container)

    def _set_chart_categories_check_state(
        self,
        *,
        checked: bool,
        category_type: int | None = None,
    ) -> None:
        """Set check state for chart category rows, optionally filtered by type (0 expense, 1 income)."""
        model = self.list_chart_categories.model()
        if not isinstance(model, QStandardItemModel):
            return

        state = Qt.CheckState.Checked if checked else Qt.CheckState.Unchecked
        model.blockSignals(True)  # noqa: FBT003
        try:
            for row in range(model.rowCount()):
                item = model.item(row)
                if item is None:
                    continue
                if category_type is not None and item.data(Qt.ItemDataRole.UserRole + 1) != category_type:
                    continue
                item.setCheckState(state)
        finally:
            model.blockSignals(False)  # noqa: FBT003
        self._update_finance_chart()

    @requires_database()
    def _set_date_for_selected_transactions(
        self,
        transaction_ids: list[int],
        *,
        initial_date: str | None = None,
    ) -> None:
        """Change date for one or more transactions after the user picks a date."""
        if not transaction_ids or self.db_manager is None:
            return
        if not self._validate_database_connection():
            return

        count = len(transaction_ids)
        dialog = QDialog(self)
        dialog.setWindowTitle("Change date" if count == 1 else "Change date for selected transactions")
        dialog_layout = QVBoxLayout(dialog)
        dialog_layout.addWidget(
            QLabel(
                "New date for this transaction:" if count == 1 else f"New date for {count} transactions:",
                dialog,
            ),
        )
        default_date = self.dateEdit.date()
        if initial_date:
            parsed = QDate.fromString(str(initial_date).strip()[:10], "yyyy-MM-dd")
            if parsed.isValid():
                default_date = parsed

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
            return

        new_date: str = date_edit.date().toString("yyyy-MM-dd")
        if self.db_manager.update_transactions_date(transaction_ids, new_date):
            self._ui_refresh_scheduler.stop()
            self._mark_summary_dirty()
            self.update_summary_labels()
            self._summary_dirty = False
            # Defer reload until the context menu / dialog event loop finishes.
            QTimer.singleShot(0, self._refresh_transactions_table)
        else:
            message_box.warning(self, "Date", "Could not update date for one or more transactions.")

    def _set_date_from_table(self, date_value: str) -> None:
        """Set the date from table row to the main dateEdit field."""
        self._apply_date_string_to_widget(self.dateEdit, date_value)

    def _set_date_from_table_minus_one_day(self, date_value: str) -> None:
        """Set the date from table row — 1 day to the main dateEdit field."""
        self._apply_date_string_to_widget(
            self.dateEdit,
            date_value,
            day_offset=-1,
            log_label="date from table - 1 day",
        )

    def _set_date_from_table_plus_one_day(self, date_value: str) -> None:
        """Set the date from table row + 1 day to the main dateEdit field."""
        self._apply_date_string_to_widget(
            self.dateEdit,
            date_value,
            day_offset=1,
            log_label="date from table + 1 day",
        )

    @staticmethod
    def _set_descendant_buttons_enabled(root: QWidget | None, *, enabled: bool) -> None:
        """Enable or disable every `QPushButton` under `root` (including `root` itself)."""
        if root is None:
            return
        buttons: list[QPushButton] = []
        if isinstance(root, QPushButton):
            buttons.append(root)
        buttons.extend(root.findChildren(QPushButton))
        for button in buttons:
            button.setEnabled(enabled)

    def _set_table_model_and_stretch_columns(
        self,
        table_view: QTableView,
        model: QAbstractProxyModel,
        *,
        stretch_last: bool = True,
    ) -> None:
        """Set model on table view with resizable, sortable headers.

        Args:

        - `table_view` (`QTableView`): Table view to configure.
        - `model` (`QSortFilterProxyModel`): Model to set.
        - `stretch_last` (`bool`): If `True`, keep the last column stretching. Defaults to `True`.

        """
        table_view.setModel(model)
        make_table_columns_resizable(table_view, stretch_last=stretch_last)
        enable_table_header_sorting(table_view)
        apply_stored_table_header_sort(table_view)

    def _setup_autocomplete(self) -> None:
        """Set up autocomplete functionality for description input."""
        self.description_completer_source_model: QStringListModel = QStringListModel(self)
        self.description_completer_proxy: DescriptionAutocompleteProxyModel = DescriptionAutocompleteProxyModel(self)
        self.description_completer_proxy.setSourceModel(self.description_completer_source_model)

        self.description_completer = QCompleter(self.description_completer_proxy, self)
        self.description_completer.setCaseSensitivity(Qt.CaseSensitivity.CaseInsensitive)
        self.description_completer.setFilterMode(Qt.MatchFlag.MatchContains)
        # Proxy already filters (incl. EN/RU layout); do not re-filter by literal prefix.
        self.description_completer.setCompletionMode(QCompleter.CompletionMode.UnfilteredPopupCompletion)

        self.lineEdit_description.setCompleter(self.description_completer)

        self._update_autocomplete_data()

        self.lineEdit_description.textEdited.connect(self._on_description_text_edited)
        self.description_completer.activated.connect(self._on_autocomplete_selected)

    def _setup_status_bar(self) -> None:
        """Ensure status bar is visible and readable on Windows 11 Mica backdrop."""
        status_bar = self.statusBar()
        status_bar.setVisible(True)
        if self._transactions_list_status_label is None:
            self._transactions_list_status_label = QLabel("")
            self._transactions_list_status_label.setObjectName("transactions_list_status")
            status_bar.addPermanentWidget(self._transactions_list_status_label)
        if self._transactions_selection_status_label is None:
            self._transactions_selection_status_label = QLabel("")
            self._transactions_selection_status_label.setObjectName("transactions_selection_status")
            status_bar.addPermanentWidget(self._transactions_selection_status_label)
        self._update_transactions_list_status()

    def _setup_tab_order(self) -> None:
        """Set up tab order for widgets in groupBox_transaction."""
        QWidget.setTabOrder(self.lineEdit_description, self.doubleSpinBox_amount)
        QWidget.setTabOrder(self.doubleSpinBox_amount, self.comboBox_currency)
        QWidget.setTabOrder(self.comboBox_currency, self.dateEdit)
        QWidget.setTabOrder(self.dateEdit, self.lineEdit_tag)
        QWidget.setTabOrder(self.lineEdit_tag, self.pushButton_add)
        QWidget.setTabOrder(self.pushButton_add, self.listView_categories)
        QWidget.setTabOrder(self.listView_categories, self.lineEdit_filter_description)
        QWidget.setTabOrder(self.lineEdit_filter_description, self.pushButton_filter)
        QWidget.setTabOrder(self.pushButton_filter, self.pushButton_clear_filter)
        QWidget.setTabOrder(self.pushButton_clear_filter, self.comboBox_filter_type)
        QWidget.setTabOrder(self.comboBox_filter_type, self.comboBox_filter_category)
        QWidget.setTabOrder(self.comboBox_filter_category, self.comboBox_filter_currency)
        QWidget.setTabOrder(self.comboBox_filter_currency, self.dateEdit_filter_from)
        QWidget.setTabOrder(self.dateEdit_filter_from, self.dateEdit_filter_to)
        QWidget.setTabOrder(self.dateEdit_filter_to, self.checkBox_use_date_filter)

    def _setup_transactions_table_column_widths(self) -> None:
        """Hide day-header source columns, then fill widths among visible ones."""
        apply_transactions_column_visibility(self)

    def _setup_transactions_table_delegates(self) -> None:
        """Set up item delegates for the transactions table."""
        self.description_delegate = DescriptionDelegate(self.tableView_transactions)
        self.tableView_transactions.setItemDelegateForColumn(0, self.description_delegate)
        self.tableView_transactions.setItemDelegateForColumn(1, self.description_delegate)

        categories: list[tuple[str, str, str]] = self._get_categories_for_delegate()
        self.category_delegate = CategoryComboBoxDelegate(self.tableView_transactions, categories)
        self.tableView_transactions.setItemDelegateForColumn(3, self.category_delegate)

        currencies: list[str] = self._get_currencies_for_delegate()
        self.currency_delegate = CurrencyComboBoxDelegate(self.tableView_transactions, currencies)
        self.tableView_transactions.setItemDelegateForColumn(4, self.currency_delegate)

        self.date_delegate = DateDelegate(self.tableView_transactions)
        self.tableView_transactions.setItemDelegateForColumn(5, self.date_delegate)

        self.tag_delegate = TagDelegate(
            self.tableView_transactions,
            tags_provider=self._get_tags_for_delegate,
        )
        self.tableView_transactions.setItemDelegateForColumn(6, self.tag_delegate)

        self.amount_delegate = AmountDelegate(
            self.tableView_transactions,
            self.db_manager,
            currency_column=4,
            category_column=3,
            amount_column=2,
        )
        self.tableView_transactions.setItemDelegateForColumn(2, self.amount_delegate)

        self.total_per_day_delegate = AmountDelegate(
            self.tableView_transactions,
            self.db_manager,
            use_default_currency=True,
            total_per_day=True,
        )
        self.tableView_transactions.setItemDelegateForColumn(7, self.total_per_day_delegate)

        self.tableView_transactions.setEditTriggers(QAbstractItemView.EditTrigger.DoubleClicked)

    def _setup_ui(self) -> None:
        """Set up additional UI elements."""
        self._place_menu_bar_on_tab_row()
        install_win11_caption(self)
        self._install_word_wrap_table_headers()
        self._setup_status_bar()
        self._apply_exit_about_menu_emojis()
        self._setup_report_type_list()

        attach_date_edit_quick_controls(self.dateEdit)
        attach_date_edit_quick_controls(self.dateEdit_exchange)
        attach_date_edit_quick_controls(self.dateEdit_filter_from)
        attach_date_edit_quick_controls(self.dateEdit_filter_to)

        # Transaction entry buttons are polished by install_transactions_entry_chrome.
        self.action_transactions_translate_with_ai.setText(f"🤖 {self.action_transactions_translate_with_ai.text()}")
        self.action_transactions_refresh.setText(f"🔄 {self.action_transactions_refresh.text()}")
        self.action_transactions_show_all_records.setText("📊 Show All Transactions")
        self.action_categories.setText(f"🏷️ {self.action_categories.text()}")
        self.action_currencies.setText(f"💱 {self.action_currencies.text()}")
        self.action_add_account.setText(f"➕ {self.action_add_account.text()}")  # noqa: RUF001
        self.action_accounts_refresh.setText(f"🔄 {self.action_accounts_refresh.text()}")
        self.action_accounts_delete.setText(f"🗑️ {self.action_accounts_delete.text()}")
        self.action_exchanges_refresh.setText(f"🔄 {self.action_exchanges_refresh.text()}")
        self.action_exchanges_delete.setText(f"🗑️ {self.action_exchanges_delete.text()}")
        self.action_standard_items.setText(f"📋 {self.action_standard_items.text()}")
        self._apply_menu_bar_emoji_icons()
        install_transactions_filter_chrome(self)
        self._update_clear_filter_button_visibility()
        refresh_transactions_filter_chips(self)
        # Multi-line natural currency summaries (Quick Summary / today)
        self.label_total_income.setWordWrap(True)
        self.label_total_expenses.setWordWrap(True)
        self.label_today_expense.setWordWrap(True)
        self.label_yesterday_expense.setWordWrap(True)
        # Non-Transactions tab buttons are polished by install_finance_layout_chrome.
        apply_leading_chrome_buttons(self)
        match_date_edit_form_height(
            self.dateEdit,
            self.lineEdit_description,
            self.doubleSpinBox_amount,
        )
        match_date_edit_form_height(
            self.dateEdit_exchange,
            self.lineEdit_exchange_description,
            self.doubleSpinBox_exchange_from,
            self.doubleSpinBox_exchange_to,
        )
        match_control_heights(
            self.lineEdit_filter_description,
            self.pushButton_filter,
            self.pushButton_clear_filter,
        )
        match_date_edit_form_height(
            self.dateEdit_filter_from,
            self.dateEdit_filter_to,
            self.comboBox_filter_type,
            self.comboBox_filter_category,
            self.comboBox_filter_currency,
            self.checkBox_use_date_filter,
        )
        fit_date_filter_field_widths(self.dateEdit_filter_from, self.dateEdit_filter_to)
        match_layout_control_heights_many(
            (
                self.horizontalLayout_exchange_date,
                self.horizontalLayout_16,
                self.horizontalLayout_exchange_item_rate,
                self.horizontalLayout_exchange_rates_controls,
                self.horizontalLayout_charts_controls_1,
                self.horizontalLayout_charts_controls_2,
            ),
        )

        # Connect double-click signal for exchange table
        self.tableView_exchange.doubleClicked.connect(self._on_exchange_table_double_clicked)

        # Replace label_category_now with custom label + unpin control
        old_label = self.label_category_now
        parent = old_label.parentWidget()
        if parent is None:
            parent_widget = old_label.parent()
            if isinstance(parent_widget, QWidget):
                parent = parent_widget
            else:
                return  # Cannot replace if no valid parent widget

        if not isinstance(parent, QWidget):
            return  # Cannot replace if parent is not a QWidget

        layout = parent.layout()
        if layout is not None:
            layout_index = layout.indexOf(old_label)

            category_row = QWidget(parent)
            category_row.setObjectName("widget_category_now_row")
            category_row_layout = QHBoxLayout(category_row)
            category_row_layout.setContentsMargins(0, 0, 0, 0)
            category_row_layout.setSpacing(4)

            new_label = ClickableCategoryLabel(parent=category_row)
            new_label.setObjectName("label_category_now")
            new_label.setFont(old_label.font())
            new_label.setFocusPolicy(old_label.focusPolicy())
            new_label.setText(self._NO_CATEGORY_LABEL)
            new_label.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Preferred)

            unpin_button = QPushButton(category_row)
            unpin_button.setObjectName("pushButton_unpin_category")
            unpin_button.setFlat(True)
            unpin_button.setCursor(Qt.CursorShape.PointingHandCursor)
            unpin_button.setFocusPolicy(Qt.FocusPolicy.NoFocus)
            unpin_button.setToolTip("Unpin category")
            unpin_button.setFixedSize(24, 24)
            unpin_button.hide()
            apply_lucide_button_icon(unpin_button, "x", icon_size=14)
            unpin_button.clicked.connect(self._unpin_category)

            category_row_layout.addWidget(new_label, 1)
            category_row_layout.addWidget(unpin_button, 0, Qt.AlignmentFlag.AlignTop)

            layout.removeWidget(old_label)
            layout.insertWidget(layout_index, category_row)
            old_label.hide()
            old_label.deleteLater()
            self.label_category_now = new_label
            self.pushButton_unpin_category = unpin_button

        # Enable category selection via label context menu (status indicator, not a combo)
        self.label_category_now.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.label_category_now.customContextMenuRequested.connect(self._show_category_label_context_menu)
        self.label_category_now.installEventFilter(self)
        refresh_category_state_label(self, None)

        # Add context menu for categories list (Filter / Fix category)
        self.listView_categories.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.listView_categories.customContextMenuRequested.connect(self._show_categories_list_context_menu)

        # Configure splitter_4 proportions (frame_exchange narrow, tableView_exchange wide)
        self.splitter_4.setStretchFactor(0, 1)  # frame_exchange gets less space
        self.splitter_4.setStretchFactor(1, 3)  # tableView_exchange gets more space

        # Configure splitter_2 proportions (frame_accounts narrow, tableView_accounts wide)
        self.splitter_2.setStretchFactor(0, 1)  # frame_accounts gets less space
        self.splitter_2.setStretchFactor(1, 3)  # tableView_accounts gets more space

        # Configure splitter_5 proportions (frame_5 narrow, tableView_reports wide)
        self.splitter_5.setStretchFactor(0, 1)  # frame_5 gets less space
        self.splitter_5.setStretchFactor(1, 3)  # tableView_reports gets more space

        # Charts + Exchange Rates: same left-column width (sidebar / rates table).
        self.splitter_6.setStretchFactor(0, 0)
        self.splitter_6.setStretchFactor(1, 1)
        self.splitter_7.setStretchFactor(0, 0)
        self.splitter_7.setStretchFactor(1, 1)
        self._apply_charts_exchange_splitter_sizes()
        QTimer.singleShot(60, self._apply_charts_exchange_splitter_sizes)

        # Set default values
        self.doubleSpinBox_amount.setValue(100.0)
        self.doubleSpinBox_exchange_from.setValue(100.0)
        self.doubleSpinBox_exchange_to.setValue(73.5)
        self.doubleSpinBox_exchange_rate.setValue(73.5)
        install_shrinkable_tab_scroll(self, self.tabWidget)

    def _show_accounts_table_context_menu(self, position: QPoint) -> None:
        """Show context menu on accounts table with edit and account commands."""
        index = self.tableView_accounts.indexAt(position)
        account_id = self._account_id_from_table_index(index)
        if account_id is not None:
            self.tableView_accounts.selectRow(index.row())

        context_menu = QMenu(self)
        if account_id is not None:
            edit_action = add_edit_action(context_menu)
            edit_action.triggered.connect(partial(self._on_account_double_clicked, index))
        add_separator(context_menu)
        context_menu.addAction(self.action_add_account)
        context_menu.addAction(self.action_accounts_refresh)
        add_separator(context_menu)
        self.action_accounts_delete.setEnabled(account_id is not None)
        context_menu.addAction(self.action_accounts_delete)
        apply_leading_chrome_icons(context_menu)

        viewport = self.tableView_accounts.viewport()
        if viewport is None:
            self.action_accounts_delete.setEnabled(True)
            return
        context_menu.exec_(viewport.mapToGlobal(position))
        self.action_accounts_delete.setEnabled(True)

    def _show_amount_context_menu(self, position: QPoint) -> None:
        """Show context menu for amount spin box with standard edit actions plus calculator."""
        line_edit = self.doubleSpinBox_amount.lineEdit()
        context_menu: QMenu = line_edit.createStandardContextMenu() if line_edit is not None else QMenu(self)
        context_menu.addSeparator()
        calculate_action = context_menu.addAction("🧮 Calculate expression")
        calculate_action.triggered.connect(self._open_amount_expression_dialog)
        context_menu.exec_(self.doubleSpinBox_amount.mapToGlobal(position))

    def _show_categories_list_context_menu(self, position: QPoint) -> None:
        """Show context menu on listView_categories (filter / fix category)."""
        index: QModelIndex = self.listView_categories.indexAt(position)
        if not index.isValid() or bool(index.data(IS_SECTION_ROLE)):
            return
        model = self.listView_categories.model()
        if model is None:
            return
        category_value: str | None = model.data(index, Qt.ItemDataRole.UserRole)
        if not category_value:
            return
        category_name = str(category_value)
        context_menu = QMenu(self)
        filter_action = add_filter_action(context_menu, LABEL_FILTER_BY_CATEGORY)
        filter_action.triggered.connect(lambda: self._filter_by_category_from_table(category_name))
        add_separator(context_menu)
        fixed = getattr(self, "_fixed_category_name", None)
        if isinstance(fixed, str) and fixed == category_name:
            unpin_action = add_lucide_action(context_menu, "Unpin category", "pin-off")
            unpin_action.triggered.connect(self._unpin_category)
        else:
            fix_action = add_lucide_action(context_menu, "Fix category", "pin")
            fix_action.triggered.connect(lambda: self._fix_category(category_name))
        apply_leading_chrome_icons(context_menu)
        context_menu.exec_(self.listView_categories.mapToGlobal(position))

    def _show_category_label_context_menu(self, position: QPoint) -> None:
        """Show context menu on the category label with all available categories.

        Args:

        - `position` (`QPoint`): Position where the menu is requested.

        """
        context_menu = QMenu(self)
        apply_menu_icon_size(context_menu)
        for index, category_name, _local in iter_category_picker_rows(self):
            emoji = index.data(ICON_ROLE)
            lucide = index.data(ICON_LUCIDE_ROLE)
            emoji_text = "" if emoji is None else str(emoji)
            lucide_text = "" if lucide is None else str(lucide)
            painted = category_lucide_icon(emoji_text, lucide_name=lucide_text)
            action = context_menu.addAction(painted, category_name)
            action.setData(category_name)

        if context_menu.isEmpty():
            return

        selected_action = context_menu.exec_(self.label_category_now.mapToGlobal(position))
        if selected_action is None:
            return

        category_name = selected_action.data()
        if isinstance(category_name, str) and category_name:
            self._select_category_by_name(category_name)

    def _show_chart_categories_context_menu(self, position: QPoint) -> None:
        """Context menu for bulk selection of chart categories."""
        if not self.list_chart_categories.isEnabled() or self.list_chart_categories.model() is None:
            return

        menu = QMenu(self)
        select_all = menu.addAction("Select all categories")
        deselect_all = menu.addAction("Deselect all categories")
        menu.addSeparator()
        select_expenses = menu.addAction("Select all expense categories")
        deselect_expenses = menu.addAction("Deselect all expense categories")
        menu.addSeparator()
        select_income = menu.addAction("Select all income categories")
        deselect_income = menu.addAction("Deselect all income categories")

        select_all.triggered.connect(partial(self._set_chart_categories_check_state, checked=True))
        deselect_all.triggered.connect(partial(self._set_chart_categories_check_state, checked=False))
        select_expenses.triggered.connect(
            partial(self._set_chart_categories_check_state, checked=True, category_type=0)
        )
        deselect_expenses.triggered.connect(
            partial(self._set_chart_categories_check_state, checked=False, category_type=0)
        )
        select_income.triggered.connect(partial(self._set_chart_categories_check_state, checked=True, category_type=1))
        deselect_income.triggered.connect(
            partial(self._set_chart_categories_check_state, checked=False, category_type=1)
        )

        cast("Any", menu).exec(self.list_chart_categories.viewport().mapToGlobal(position))

    def _show_exchanges_table_context_menu(self, position: QPoint) -> None:
        """Show context menu on exchanges table with edit and exchange commands."""
        index = self.tableView_exchange.indexAt(position)
        exchange_id = self._exchange_id_from_table_index(index)
        if exchange_id is not None:
            self.tableView_exchange.selectRow(index.row())

        context_menu = QMenu(self)
        if exchange_id is not None:
            edit_action = add_edit_action(context_menu)
            edit_action.triggered.connect(partial(self._on_exchange_table_double_clicked, index))
        add_separator(context_menu)
        context_menu.addAction(self.action_exchanges_refresh)
        add_separator(context_menu)
        self.action_exchanges_delete.setEnabled(exchange_id is not None)
        context_menu.addAction(self.action_exchanges_delete)
        apply_leading_chrome_icons(context_menu)

        viewport = self.tableView_exchange.viewport()
        if viewport is None:
            self.action_exchanges_delete.setEnabled(True)
            return
        context_menu.exec_(viewport.mapToGlobal(position))
        self.action_exchanges_delete.setEnabled(True)

    def _show_no_data_label(self, layout: QLayout, text: str) -> None:
        """Show a message when no data is available for the chart.

        Args:

        - `layout` (`QLayout`): The layout to add the message to.
        - `text` (`str`): The message to display.

        """
        # Clear existing content
        self._clear_layout(layout)

        # Create and add label
        label: QLabel = QLabel(text)
        label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        label.setStyleSheet(f"{muted_caption_qss(bold=False)} padding: 20px;")
        layout.addWidget(label)

    def _show_test_balance_dialog(
        self,
        *,
        default_currency_symbol: str,
        accounts_balance: float,
        accounting_balance_latest: float,
        difference_latest: float,
        accounting_balance_historical: float,
        difference_historical: float,
        natural_rows: list[dict[str, Any]],
    ) -> None:
        """Show reconciliation details in dialog with action buttons for non-zero currency diffs."""
        dialog = QDialog(self)
        dialog.setWindowTitle("Balance check")
        dialog.resize(920, 560)

        layout = QVBoxLayout(dialog)
        fx_revaluation_effect = difference_historical - difference_latest
        summary_lines = [
            f"Total of all accounts: {with_currency(f'{accounts_balance:,.2f}', default_currency_symbol)}",
            (
                "Accounting total (latest rates): "
                f"{with_currency(f'{accounting_balance_latest:,.2f}', default_currency_symbol)}"
            ),
            (
                "Difference (accounts - accounting, latest rates): "
                f"{with_currency(f'{difference_latest:,.2f}', default_currency_symbol)}"
            ),
            (
                "Accounting total (historical rates by operation date): "
                f"{with_currency(f'{accounting_balance_historical:,.2f}', default_currency_symbol)}"
            ),
            (
                "Difference (accounts - accounting, historical): "
                f"{with_currency(f'{difference_historical:,.2f}', default_currency_symbol)}"
            ),
            (
                "FX revaluation effect (historical - latest): "
                f"{with_currency(f'{fx_revaluation_effect:,.2f}', default_currency_symbol)}"
            ),
        ]
        summary_label = QLabel("\n".join(summary_lines), dialog)
        summary_label.setTextInteractionFlags(Qt.TextInteractionFlag.TextSelectableByMouse)
        summary_label.setWordWrap(True)
        layout.addWidget(summary_label)

        table = QTableWidget(dialog)
        install_word_wrap_header(table)
        table.setColumnCount(5)
        table.setHorizontalHeaderLabels(["Currency", "Journal", "Accounts", "Diff (accounts-journal)", "Action"])
        table.setRowCount(len(natural_rows))
        table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        table.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)

        for row_idx, item in enumerate(natural_rows):
            currency_text = f"{item['code']} ({item['symbol']})"
            cid = int(item["currency_id"])
            j_maj = self.db_manager.convert_from_minor_units(int(item["journal_minor"]), cid)
            a_maj = self.db_manager.convert_from_minor_units(int(item["accounts_minor"]), cid)
            d_minor = int(item["diff_minor"])
            d_maj = self.db_manager.convert_from_minor_units(d_minor, cid)

            table.setItem(row_idx, 0, QTableWidgetItem(currency_text))
            table.setItem(row_idx, 1, QTableWidgetItem(f"{j_maj:,.2f}"))
            table.setItem(row_idx, 2, QTableWidgetItem(f"{a_maj:,.2f}"))
            table.setItem(row_idx, 3, QTableWidgetItem(f"{d_maj:,.2f}"))

            self._set_balance_check_action_cell(table, row_idx, cid, d_minor)

        header = table.horizontalHeader()
        if header is not None:
            header.setSectionResizeMode(0, QHeaderView.ResizeMode.ResizeToContents)
            header.setSectionResizeMode(1, QHeaderView.ResizeMode.Stretch)
            header.setSectionResizeMode(2, QHeaderView.ResizeMode.Stretch)
            header.setSectionResizeMode(3, QHeaderView.ResizeMode.Stretch)
            header.setSectionResizeMode(4, QHeaderView.ResizeMode.ResizeToContents)

        layout.addWidget(table)

        button_row = QHBoxLayout()
        copy_btn = make_lucide_push_button("Copy", COPY_BUTTON_ICON, parent=dialog)
        copy_btn.clicked.connect(lambda: self._copy_test_balance_to_clipboard(summary_lines, natural_rows))
        close_btn = make_lucide_push_button("Close", CLOSE_BUTTON_ICON, parent=dialog)
        close_btn.clicked.connect(dialog.accept)
        button_row.addWidget(copy_btn)
        button_row.addStretch()
        button_row.addWidget(close_btn)
        layout.addLayout(button_row)

        dialog.exec()

    def _show_transaction_translate_preview(
        self,
        descriptions: list[str],
        response_text: str,
        *,
        limit: int,
        filled_from_existing: int = 0,
    ) -> None:
        """Parse AI TSV, preview translations, and apply confirmed values."""
        parsed = parse_transaction_translate_response(response_text)
        translations = align_translations_to_descriptions(descriptions, parsed)
        if not translations:
            preview = response_text.strip()[:300]
            message_box.warning(
                self,
                "AI Response",
                f"Could not parse BotHub response.\n\nExpected TSV: Description<TAB>English\n\nResponse:\n{preview}",
            )
            return
        dialog = TransactionTranslatePreviewDialog(
            self,
            descriptions,
            translations,
            limit,
            filled_from_existing=filled_from_existing,
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            if filled_from_existing:
                self._report_transaction_translate_completion(
                    prefix=f"Filled {filled_from_existing} unique description(s) from existing database translations."
                )
            return
        to_apply = dialog.get_translations_to_apply()
        if not to_apply:
            message_box.information(self, "Translate with AI", "No translations selected to apply.")
            self._report_transaction_translate_completion()
            return
        prefix = (
            f"Filled {filled_from_existing} unique description(s) from existing database translations."
            if filled_from_existing
            else ""
        )
        self._commit_transaction_translations(to_apply, prefix=prefix)

    def _show_transactions_by_tag_dialog(self, initial_tag: str | None = None) -> None:
        """Open modal dialog with tag selector, expense totals, and transactions table."""
        if not self._validate_database_connection() or self.db_manager is None:
            return

        db = self.db_manager
        tags = db.get_tags_sorted_by_last_used()
        if not tags:
            message_box.information(self, "Tags", "No tags found")
            return

        dialog = QDialog(self)
        dialog.setWindowTitle("Transactions by tag")
        qt_modality.set_owner_window_modal(dialog)
        dialog.resize(920, 560)

        layout = QVBoxLayout(dialog)

        tag_row = QHBoxLayout()
        tag_row.addWidget(QLabel("Tag:", dialog))
        tag_combo = QComboBox(dialog)
        tag_combo.addItems(tags)
        if initial_tag and initial_tag in tags:
            tag_combo.setCurrentText(initial_tag)
        tag_row.addWidget(tag_combo, 1)
        layout.addLayout(tag_row)

        totals_label = QLabel(dialog)
        totals_label.setWordWrap(True)
        totals_label.setTextInteractionFlags(Qt.TextInteractionFlag.TextSelectableByMouse)
        layout.addWidget(totals_label)

        transactions_table = QTableWidget(dialog)
        install_word_wrap_header(transactions_table)
        transactions_table.setColumnCount(5)
        transactions_table.setHorizontalHeaderLabels(["Date", "Description", "Amount", "Currency", "Category"])
        transactions_table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        transactions_table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        transactions_table.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        transactions_table.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)

        table_header = transactions_table.horizontalHeader()
        if table_header is not None:
            table_header.setSectionResizeMode(0, QHeaderView.ResizeMode.ResizeToContents)
            table_header.setSectionResizeMode(1, QHeaderView.ResizeMode.Stretch)
            table_header.setSectionResizeMode(2, QHeaderView.ResizeMode.ResizeToContents)
            table_header.setSectionResizeMode(3, QHeaderView.ResizeMode.ResizeToContents)
            table_header.setSectionResizeMode(4, QHeaderView.ResizeMode.Stretch)

        layout.addWidget(transactions_table)

        def refresh_tag_view() -> None:
            if db is None:
                return
            tag = tag_combo.currentText()
            rows = db.get_transactions_for_tag(tag)
            expense_totals = db.get_tag_expense_totals_by_currency(tag)

            if expense_totals:
                total_parts: list[str] = []
                for currency_id, code, symbol, sum_minor in expense_totals:
                    total_major = db.convert_from_minor_units(sum_minor, currency_id)
                    total_parts.append(f"{with_currency(f'{total_major:,.2f}', symbol)} ({code})")
                totals_label.setText(f"Expenses: {' · '.join(total_parts)}")
            else:
                totals_label.setText("Expenses: —")

            transactions_table.setRowCount(len(rows))
            for row_idx, row in enumerate(rows):
                tx_id, date_v, description, amount_minor, currency_id, code, _symbol, category_name = row
                amount_major = db.convert_from_minor_units(int(amount_minor), int(currency_id))
                date_item = QTableWidgetItem(str(date_v))
                date_item.setData(Qt.ItemDataRole.UserRole, int(tx_id))
                transactions_table.setItem(row_idx, 0, date_item)
                transactions_table.setItem(row_idx, 1, QTableWidgetItem(str(description)))
                transactions_table.setItem(row_idx, 2, QTableWidgetItem(f"{amount_major:,.2f}"))
                transactions_table.setItem(row_idx, 3, QTableWidgetItem(str(code)))
                transactions_table.setItem(row_idx, 4, QTableWidgetItem(str(category_name)))

        def on_transactions_context_menu(position: QPoint) -> None:
            idx = transactions_table.indexAt(position)
            if not idx.isValid():
                return
            row = idx.row()
            date_item = transactions_table.item(row, 0)
            if date_item is None:
                return
            tx_id = date_item.data(Qt.ItemDataRole.UserRole)
            if tx_id is None:
                return
            menu: QMenu = QMenu(transactions_table)
            remove_action = menu.addAction("🏷️ Remove this tag from the transaction")
            chosen = cast("Any", menu).exec(transactions_table.mapToGlobal(position))
            if chosen != remove_action:
                return
            if self.db_manager is None:
                return
            if not self.db_manager.remove_transaction_tag(int(tx_id), tag_combo.currentText()):
                message_box.warning(dialog, "Tag", "Could not clear tag for this transaction.")
                return
            self.apply_filter()
            current_tag = tag_combo.currentText()
            updated_tags = self.db_manager.get_tags_sorted_by_last_used()
            if not updated_tags:
                dialog.accept()
                return
            tag_combo.blockSignals(True)  # noqa: FBT003
            tag_combo.clear()
            tag_combo.addItems(updated_tags)
            if current_tag in updated_tags:
                tag_combo.setCurrentText(current_tag)
            tag_combo.blockSignals(False)  # noqa: FBT003
            refresh_tag_view()

        transactions_table.customContextMenuRequested.connect(on_transactions_context_menu)
        tag_combo.currentTextChanged.connect(lambda _text: refresh_tag_view())
        refresh_tag_view()

        button_row = QHBoxLayout()
        close_btn = make_lucide_push_button("Close", CLOSE_BUTTON_ICON, parent=dialog)
        close_btn.clicked.connect(dialog.accept)
        button_row.addStretch()
        button_row.addWidget(close_btn)
        layout.addLayout(button_row)

        dialog.exec()

    def _show_transactions_context_menu(self, position: QPoint) -> None:
        """Show context menu for transactions table.

        Args:

        - `position` (`QPoint`): Position where context menu should appear.

        """
        context_menu: QMenu = QMenu(self)
        filter_by_category_action = None
        category_value = ""
        date_value = ""

        # Get the clicked index
        index: QModelIndex = self.tableView_transactions.indexAt(position)
        is_banner_row = bool(index.data(IS_DAY_HEADER_ROLE)) or bool(index.data(IS_MONTH_HEADER_ROLE))
        if index.isValid() and not is_banner_row:
            # Get the category from the Category column
            category_index: QModelIndex = self.tableView_transactions.model().index(index.row(), 3)
            if category_index.isValid():
                raw_category = self.tableView_transactions.model().data(category_index)
                category_value = str(raw_category).strip() if raw_category else ""

            tag_column_index = 6
            tag_index: QModelIndex = self.tableView_transactions.model().index(index.row(), tag_column_index)
            tag_for_dialog: str = ""
            if index.column() == tag_column_index and tag_index.isValid():
                raw_tag = self.tableView_transactions.model().data(tag_index)
                if raw_tag is not None and str(raw_tag).strip():
                    parsed_tags = parse_tag_text(str(raw_tag))
                    tag_for_dialog = parsed_tags[0] if parsed_tags else ""
                show_by_tag_action = context_menu.addAction("🏷️ Show transactions by tag")
                show_by_tag_action.triggered.connect(
                    lambda _checked=False, t=tag_for_dialog: self._show_transactions_by_tag_dialog(t or None)
                )

            # Date column is hidden; still read it for form helpers and Change date…
            date_index: QModelIndex = self.tableView_transactions.model().index(
                index.row(),
                TRANSACTION_COL_DATE,
            )
            if date_index.isValid():
                raw_date = self.tableView_transactions.model().data(date_index)
                date_value = str(raw_date).strip() if raw_date else ""
                if date_value:
                    set_date_action, set_date_plus_one_action, set_date_minus_one_action = (
                        add_date_in_main_field_actions(context_menu)
                    )
                    set_date_action.triggered.connect(lambda: self._set_date_from_table(date_value))
                    set_date_plus_one_action.triggered.connect(
                        lambda: self._set_date_from_table_plus_one_day(date_value)
                    )
                    set_date_minus_one_action.triggered.connect(
                        lambda: self._set_date_from_table_minus_one_day(date_value)
                    )

        add_to_standard_items_action = None
        if index.isValid() and not is_banner_row:
            add_separator(context_menu)
            add_to_standard_items_action = context_menu.addAction("📋 Add to Standard Items")

        # Date column is always hidden (day headers); edit via dialog for 1+ rows.
        selected_transaction_ids = self._get_selected_row_ids("transactions")
        change_date_action = None
        ids_for_date_change: list[int] = list(selected_transaction_ids)
        if not ids_for_date_change and index.isValid() and not is_banner_row:
            source_index, source_model = map_transactions_index_to_source(index)
            if isinstance(source_model, QStandardItemModel) and source_index.isValid():
                header_item = source_model.verticalHeaderItem(source_index.row())
                if header_item is not None and header_item.text().strip():
                    try:
                        ids_for_date_change = [int(header_item.text())]
                    except ValueError:
                        ids_for_date_change = []
        if ids_for_date_change:
            add_separator(context_menu)
            change_date_action = add_labeled_action(context_menu, LABEL_SET_DATE_SELECTED, ICON_SET_DATE_SELECTED)

        add_separator(context_menu)
        refresh_action = add_refresh_action(context_menu)
        export_action, export_excel_action = add_export_actions(context_menu)

        # Sum Amount column for unique selected rows (any column selection counts)
        selected_indexes = self.tableView_transactions.selectionModel().selectedIndexes()
        amount_column_index = 2
        selected_amount_values: list[float] = []
        model = self.tableView_transactions.model()
        seen_rows: set[int] = set()

        for selected_index in selected_indexes:
            row = selected_index.row()
            if row in seen_rows or model is None:
                continue
            seen_rows.add(row)

            amount_index = model.index(row, amount_column_index)
            # Prefer EditRole (raw numeric), fall back to DisplayRole (formatted)
            value = model.data(amount_index, Qt.ItemDataRole.EditRole)
            if value is None or value == "":
                value = model.data(amount_index, Qt.ItemDataRole.DisplayRole)

            if value is None or value == "":
                continue
            try:
                if isinstance(value, (int, float)):
                    amount_value = float(value)
                else:
                    clean_value = str(value).replace(" ", "")
                    subscript_map = {
                        "₀": "0",
                        "₁": "1",
                        "₂": "2",
                        "₃": "3",
                        "₄": "4",
                        "₅": "5",
                        "₆": "6",
                        "₇": "7",
                        "₈": "8",
                        "₉": "9",
                    }
                    for sub, digit in subscript_map.items():
                        clean_value = clean_value.replace(sub, digit)
                    clean_value = re.sub(r"[^\d.-]", "", clean_value)
                    amount_value = float(clean_value)
                selected_amount_values.append(amount_value)
            except (ValueError, TypeError):
                continue

        # Add sum action if there are selected amount cells
        if selected_amount_values:
            total_sum = sum(selected_amount_values)
            formatted = format_amount(f"{total_sum:.2f}")
            add_info_action(context_menu, f"💰 Sum of selected: {formatted}")

        begin_filters_block(context_menu)
        if category_value:
            filter_by_category_action = add_filter_action(context_menu, LABEL_FILTER_BY_CATEGORY)
            filter_by_category_action.triggered.connect(lambda: self._filter_by_category_from_table(category_value))
        clear_filters_action = add_clear_filters_action(context_menu)
        clear_filters_action.triggered.connect(self.clear_filter)

        delete_action = add_delete_action(context_menu)
        apply_leading_chrome_icons(context_menu)
        action = context_menu.exec_(self.tableView_transactions.mapToGlobal(position))

        # Process the action only if it was actually selected (not None)
        if action is None:
            # User clicked outside the menu or pressed Esc - do nothing
            return

        if action == refresh_action:
            self.update_all()
        elif action == export_action:
            self.on_export_csv()
        elif action == export_excel_action:
            self.on_export_excel()
        elif change_date_action is not None and action == change_date_action:
            self._set_date_for_selected_transactions(
                ids_for_date_change,
                initial_date=date_value or None,
            )
        elif action == delete_action:
            logger.debug("🔧 Context menu: Delete action triggered")
            # Perform the deletion
            self.delete_record("transactions")
        elif add_to_standard_items_action is not None and action == add_to_standard_items_action:
            self._add_transaction_row_to_standard_items(index)
        elif (
            action == clear_filters_action
            or (filter_by_category_action and action == filter_by_category_action)
            or (
                ("set_date_action" in locals() and action == set_date_action)
                or ("set_date_plus_one_action" in locals() and action == set_date_plus_one_action)
                or ("set_date_minus_one_action" in locals() and action == set_date_minus_one_action)
            )
        ):
            # This will be handled by the lambda connection above
            pass

    def _step_finance_heatmap_period(self, step: int) -> None:
        """Move the heatmap period combo. Newest periods sit at the top."""
        toolbar = self._chart_toolbar
        combo = toolbar.combo_period if toolbar is not None else None
        if combo is None or not self.radioButton_type_of_chart_heatmap.isChecked():
            return
        index = combo.currentIndex() - step
        if 0 <= index < combo.count():
            combo.setCurrentIndex(index)

    def _stop_background_transaction_translate_timer(self) -> None:
        """Cancel the silent translate debounce timer."""
        if not isValid(self):
            return
        timer = getattr(self, "_bg_tx_translate_timer", None)
        if timer is not None and isValid(timer):
            timer.stop()

    def _stop_exchange_rate_threads(self) -> None:
        """Detach exchange-rate threads so closing the window does not wait on the network."""
        stop_running_qthread(getattr(self, "exchange_rate_worker", None))
        stop_running_qthread(getattr(self, "exchange_rate_checker", None))
        stop_running_qthread(getattr(self, "startup_exchange_rate_worker", None))
        stop_running_qthread(getattr(self, "startup_exchange_rate_checker", None))

    def _stop_exchange_rate_threads_for_quit(self) -> None:
        """Stop exchange-rate workers and join them before process teardown."""
        self._stop_exchange_rate_threads()
        join_released_qthreads()

    def _sync_ai_screenshot_fab_from_settings(self) -> None:
        """Show FAB only on the Transactions tab when Finance is visible and enabled."""
        fab = self._ai_screenshot_fab
        if fab is None:
            return
        # Minimized Finance keeps a previously shown FAB (see hideEvent); do not toggle here.
        if self.isMinimized():
            return
        if self._ai_screenshot_fab_should_show():
            fab.show_for_finance()
        else:
            fab.hide_for_finance()

    def _sync_amount_spin_limit(self, *_args: object) -> None:
        """Raise the amount field to the largest value a SQLite INTEGER can store."""
        subdivision = 100
        db_manager = self.db_manager
        if db_manager is not None:
            currency_code = self.comboBox_currency.currentText().strip()
            if currency_code:
                subdivision = db_manager.get_currency_subdivision_by_code(currency_code)
        self.doubleSpinBox_amount.setMaximum(sqlite_max_major_amount(subdivision))

    def _sync_chart_categories_enabled(self) -> None:
        """Enable the category list only for chart types that use it."""
        enabled = self._chart_type_uses_categories()
        self.list_chart_categories.setEnabled(enabled)
        self.pushButton_select_all.setEnabled(enabled)
        self.pushButton_select_deselect_all.setEnabled(enabled)
        self.pushButton_select_only_expense.setEnabled(enabled)
        self.pushButton_select_only_income.setEnabled(enabled)
        self.label_3.setEnabled(enabled)

    def _sync_finance_chart_toolbar_mode(self) -> None:
        """Show only toolbar slots that apply to the selected finance chart type."""
        toolbar = self._chart_toolbar
        if toolbar is None:
            return
        heatmap = self.radioButton_type_of_chart_heatmap.isChecked()
        if self.radioButton_type_of_chart_compare_last.isChecked():
            toolbar.set_mode("compare_last")
        elif self.radioButton_type_of_chart_compare_same_months.isChecked():
            toolbar.set_mode("compare_same")
        elif (
            self.radioButton_type_of_chart_balance_compare_last_years.isChecked()
            or self.radioButton_type_of_chart_compare_last_years.isChecked()
            or self.radioButton_expense_and_income_compare_last_years.isChecked()
        ):
            toolbar.set_mode("compare_years")
        elif self.radioButton_type_of_chart_average_salary.isChecked():
            toolbar.set_mode("labels_only", show_count=False)
        elif heatmap:
            toolbar.set_mode("heatmap")
        else:
            toolbar.set_mode("range")
        self._sync_finance_heatmap_period_choices(heatmap=heatmap)
        self._sync_finance_heatmap_year_nav_buttons()

    def _sync_finance_heatmap_period_choices(self, *, heatmap: bool) -> None:
        """Swap Days/Months/Years for Last 365 / years when entering heatmap mode."""
        toolbar = self._chart_toolbar
        if toolbar is None or toolbar.combo_period is None:
            return
        combo = toolbar.combo_period
        if heatmap == self._finance_heatmap_mode_active:
            return
        if heatmap:
            self._finance_range_period_label = combo.currentText() or "Months"
            toolbar.set_period_choices(
                heatmap_period_choices(self._finance_heatmap_years()),
                current=self._finance_heatmap_period_label,
            )
        else:
            self._finance_heatmap_period_label = combo.currentText() or LAST_365_LABEL
            toolbar.set_period_choices(range_period_choices(), current=self._finance_range_period_label)
        self._finance_heatmap_mode_active = heatmap

    def _sync_finance_heatmap_year_nav_buttons(self) -> None:
        """Enable heatmap period arrows only when another period is available."""
        toolbar = self._chart_toolbar
        if toolbar is None:
            return
        combo = toolbar.combo_period
        prev_btn = toolbar.button_prev_year
        next_btn = toolbar.button_next_year
        if combo is None or prev_btn is None or next_btn is None:
            return
        if not self.radioButton_type_of_chart_heatmap.isChecked():
            prev_btn.setEnabled(False)
            next_btn.setEnabled(False)
            return
        index = combo.currentIndex()
        # Combo is newest-first: previous period is the next row.
        prev_btn.setEnabled(index < combo.count() - 1)
        next_btn.setEnabled(index > 0)

    def _tab_object_name(self, index: int | None = None) -> str:
        """Return the object name of the tab at `index`, or the current tab."""
        widget = self.tabWidget.widget(self.tabWidget.currentIndex() if index is None else index)
        return widget.objectName() if widget is not None else ""

    def _transactions_filter_is_active(self) -> bool:
        """Return `True` when any transaction table filter is applied."""
        if transactions_filter_combo_value(self.comboBox_filter_type) in {FILTER_TYPE_EXPENSE, FILTER_TYPE_INCOME}:
            return True
        if transactions_filter_combo_value(self.comboBox_filter_category):
            return True
        if transactions_filter_combo_value(self.comboBox_filter_currency):
            return True
        if self.lineEdit_filter_description.text().strip():
            return True
        return self.checkBox_use_date_filter.isChecked()

    def _transform_transaction_data(self, rows: list[list], *, append_state: bool = False) -> list[list]:
        """Transform transaction data for display with colors and daily totals.

        Args:

        - `rows` (`list[list]`): Raw transaction data.
        - `append_state` (`bool`): Reuse pagination color/total state when appending rows.

        Returns:

        - `list[list]`: Transformed data with colors and daily totals.

        """
        daily_expenses: dict[str, float] = calc_daily_expenses(rows, self.db_manager)
        result = transform_transaction_data_helper(
            rows,
            daily_expenses,
            day_band_colors(),
            self.db_manager,
            dates_with_totals=self._transactions_dates_with_totals if append_state else None,
            date_to_color_index=self._transactions_date_color_map if append_state else None,
            color_index=self._transactions_color_index if append_state else 0,
        )
        self._transactions_dates_with_totals = result.dates_with_totals
        self._transactions_date_color_map = result.date_to_color_index
        self._transactions_color_index = result.color_index
        return result.rows

    def _unpin_category(self, *_args: object, clear_selection: bool = False) -> None:
        """Clear the pinned category; optionally clear list selection too."""
        self._fixed_category_name = None
        self.listView_categories.setProperty("hskFixedCategory", None)
        if clear_selection:
            refresh_category_state_label(self, None)
            selection_model = self.listView_categories.selectionModel()
            if selection_model is not None:
                selection_model.blockSignals(True)  # noqa: FBT003
                selection_model.clear()
                selection_model.setCurrentIndex(QModelIndex(), QItemSelectionModel.SelectionFlag.NoUpdate)
                selection_model.blockSignals(False)  # noqa: FBT003
            self.listView_categories.setCurrentIndex(QModelIndex())
        else:
            current = self.listView_categories.currentIndex()
            label = self._category_form_label_from_index(current) if current.isValid() else None
            refresh_category_state_label(self, label)
        viewport = self.listView_categories.viewport()
        if viewport is not None:
            viewport.update()

    def _update_accounts_balance_display(self) -> None:
        """Update the display of total accounts balance."""
        if not self._validate_database_connection():
            return

        try:
            total_balance: float
            details: str
            total_balance, details = self._calculate_total_accounts_balance()

            # Get default currency symbol for proper display
            default_currency_code: str = self.db_manager.get_default_currency()
            default_currency_info = self.db_manager.get_currency_by_code(default_currency_code)
            default_currency_symbol: str = default_currency_info[2] if default_currency_info else ""

            # Update main balance label with proper currency symbol
            self.label_balance_accounts.setText(with_currency(f"{total_balance:,.2f}", default_currency_symbol))

            # Update details label
            self.label_balance_account_details.setText(details)

        except Exception:
            logger.exception("Error updating accounts balance display")
            self.label_balance_accounts.setText("Error")
            self.label_balance_account_details.setText("Failed to load balance")

    def _update_autocomplete_data(self) -> None:
        """Update autocomplete data from database."""
        if not self._validate_database_connection():
            return

        if self.db_manager is None:
            return

        try:
            catalog_names = self.db_manager.get_standard_item_names_for_autocomplete()
            raw_descriptions: list[str] = self.db_manager.get_recent_transaction_descriptions_for_autocomplete(
                self.description_autocomplete_limit,
            )
            descriptions = dedupe_descriptions_for_autocomplete([*catalog_names, *raw_descriptions])

            self.description_completer_source_model.setStringList(descriptions)
            self.description_completer_proxy.invalidateFilter()
            self._description_category_pairs = self.db_manager.get_recent_description_category_pairs(
                self.description_autocomplete_limit,
            )

        except Exception:
            logger.exception("Error updating autocomplete data")

    def _update_clear_filter_button_visibility(self) -> None:
        """Show the clear-filter button only while a transaction filter is active."""
        self.pushButton_clear_filter.setVisible(self._transactions_filter_is_active())
        if hasattr(self, "pushButton_filter"):
            count = advanced_transactions_filter_count(self)
            self.pushButton_filter.setText(f"Filter ({count})" if count else "Filter")

    @requires_database()
    def _update_comboboxes(self) -> None:
        """Update all comboboxes with current data."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Update currency comboboxes
            currencies: list[str] = [row[1] for row in self.db_manager.get_all_currencies()]  # Get codes

            for combo in [
                self.comboBox_currency,
                self.comboBox_exchange_from,
                self.comboBox_exchange_to,
            ]:
                set_combo_plain_items(combo, currencies, select=combo.currentText())

            # One scrollable list: Expense section, then Income section
            expense_categories = self.db_manager.get_categories_with_icons_by_type(0)
            income_categories = self.db_manager.get_categories_with_icons_by_type(1)
            model = QStandardItemModel()
            fill_category_picker_model(
                model,
                expense_categories=expense_categories,
                income_categories=income_categories,
            )
            self.listView_categories.setLayoutDirection(Qt.LayoutDirection.LeftToRight)
            self.listView_categories.setModel(model)
            selection_model = self.listView_categories.selectionModel()
            if selection_model is not None:
                selection_model.currentChanged.connect(self.on_category_selection_changed)

            # Reset category selection
            self._clear_category_selection()
            self._clear_category_suggestions()
            if self.lineEdit_description.text().strip() and not self._suppress_category_suggest:
                self._category_suggest_timer.start()

            # Set default currency selection
            default_currency: str = self.db_manager.get_default_currency()
            for combo in [
                self.comboBox_currency,
                self.comboBox_exchange_from,
            ]:
                index: int = combo.findText(default_currency)
                if index >= 0:
                    combo.setCurrentIndex(index)

            self._populate_chart_categories_list()
            self._sync_amount_spin_limit()

        except Exception:
            logger.exception("Error updating comboboxes")

    def _update_date_filter_controls_enabled(self, *_args: object) -> None:
        """Enable date edits only while the Use date checkbox is checked."""
        enabled = self.checkBox_use_date_filter.isChecked()
        self.label_filter_date.setEnabled(enabled)
        self.label_filter_to.setEnabled(enabled)
        self.dateEdit_filter_from.setEnabled(enabled)
        self.dateEdit_filter_to.setEnabled(enabled)

    @requires_database()
    def _update_finance_chart(self, *_args: object) -> None:
        """Build and render the finance chart according to the selected chart type."""
        if self.db_manager is None:
            return
        if not self._charts_initialized:
            return
        sender = self.sender()
        if isinstance(sender, QRadioButton) and not sender.isChecked():
            return

        self._sync_finance_chart_toolbar_mode()
        self._sync_chart_categories_enabled()

        year_start_radios = (
            self.radioButton_type_of_chart_balance_compare_last_years,
            self.radioButton_type_of_chart_compare_last_years,
            self.radioButton_expense_and_income_compare_last_years,
            self.radioButton_type_of_chart_average_salary,
        )
        if sender in year_start_radios and not self._prompt_compare_last_years_start():
            return

        self._close_chart_build_toast()
        self._chart_build_toast = toast_countdown_notification.ToastCountdownNotification("Building chart…")
        self._chart_build_toast.start_countdown()
        QApplication.processEvents()

        try:
            self._clear_layout(self.verticalLayout_charts_content)

            period = self.comboBox_chart_period.currentText()
            date_from = self.dateEdit_chart_from.date().toString("yyyy-MM-dd")
            date_to = self.dateEdit_chart_to.date().toString("yyyy-MM-dd")
            currency_symbol = self._get_default_currency_symbol()

            if self.radioButton_type_of_chart_heatmap.isChecked():
                transaction_rows = self.db_manager.get_all_transactions()
                recorded = daily_expense_recorded(transaction_rows, self.db_manager)
                toolbar = self._chart_toolbar
                if toolbar is not None:
                    current = self.comboBox_chart_period.currentText() or LAST_365_LABEL
                    self._finance_heatmap_period_label = current
                    toolbar.set_period_choices(heatmap_period_choices(expense_years(recorded)), current=current)
                selection = self.comboBox_chart_period.currentData()
                if selection is None:
                    selection = self.comboBox_chart_period.currentText() or LAST_365_LABEL
                present_expense_heatmap(
                    self.verticalLayout_charts_content,
                    recorded,
                    selection=selection,
                    currency_symbol=currency_symbol,
                )
                self._sync_finance_heatmap_year_nav_buttons()
                return

            if self.radioButton_type_of_chart_average_salary.isChecked():
                year_start_month = self._compare_last_years_start_month
                year_start_day = self._compare_last_years_start_day
                year_rows = compute_average_salary_by_year(
                    self.db_manager,
                    self.db_manager.get_default_currency_id(),
                    year_start_month=year_start_month,
                    year_start_day=year_start_day,
                )
                if not year_rows:
                    self._show_no_data_label(
                        self.verticalLayout_charts_content,
                        "No data for the selected period",
                    )
                    return
                self._draw_average_salary_by_year_chart(
                    year_rows,
                    currency_symbol,
                    year_start_month=year_start_month,
                    year_start_day=year_start_day,
                )
                return

            transaction_rows = self.db_manager.get_all_transactions()
            chart_ctx = ChartComputeContext.load(self.db_manager)

            if self.radioButton_type_of_chart_balance.isChecked():
                exchange_rows = self.db_manager.get_all_currency_exchanges()
                period_end_dates = iter_period_end_dates(date_from, date_to, period)
                series = compute_balance_series(
                    transaction_rows, exchange_rows, self.db_manager, period_end_dates, ctx=chart_ctx
                )
                if not series:
                    self._show_no_data_label(
                        self.verticalLayout_charts_content,
                        "No data for the selected period",
                    )
                    return
                self._draw_balance_chart(series, period, currency_symbol)
                return

            if self.radioButton_type_of_chart_balance_compare_last_years.isChecked():
                exchange_rows = self.db_manager.get_all_currency_exchanges()
                years_count = self.spinBox_compare_last.value()
                self._draw_balance_compare_last_years_chart(
                    years_count,
                    currency_symbol,
                    transaction_rows,
                    exchange_rows,
                    chart_ctx,
                )
                return

            if self.radioButton_type_of_chart_income_minus_expense.isChecked():
                net_series = compute_period_net_flow_series(
                    transaction_rows,
                    self.db_manager,
                    date_from,
                    date_to,
                    period,
                    ctx=chart_ctx,
                )
                if not net_series:
                    self._show_no_data_label(
                        self.verticalLayout_charts_content,
                        "No data for the selected period",
                    )
                    return
                self._draw_balance_chart(
                    net_series,
                    period,
                    currency_symbol,
                    title="Income - Expense",
                    axis_noun="Net",
                    show_zero_line=True,
                    color_markers_by_sign=True,
                )
                return

            if self.radioButton_type_of_chart_compare_last.isChecked():
                self._draw_compare_chart("last", transaction_rows, chart_ctx)
                return

            if self.radioButton_type_of_chart_compare_last_years.isChecked():
                self._draw_compare_chart("last_years", transaction_rows, chart_ctx)
                return

            if self.radioButton_type_of_chart_compare_same_months.isChecked():
                self._draw_compare_chart("same", transaction_rows, chart_ctx)
                return

            expense_names, income_names, all_names = self._get_checked_chart_categories()

            if self.radioButton_expense_and_income_compare_last_years.isChecked():
                if not expense_names and not income_names:
                    self._show_no_data_label(
                        self.verticalLayout_charts_content,
                        "Please select at least one category",
                    )
                    return
                years_count = self.spinBox_compare_last.value()
                self._draw_expense_income_compare_last_years_chart(
                    expense_names,
                    income_names,
                    period,
                    currency_symbol,
                    years_count,
                    transaction_rows,
                    chart_ctx,
                )
                return

            if self.radioButton_expense_and_income.isChecked():
                if not expense_names and not income_names:
                    self._show_no_data_label(
                        self.verticalLayout_charts_content,
                        "Please select at least one category",
                    )
                    return

                expense_series: list[tuple[str, float]] | None = None
                income_series: list[tuple[str, float]] | None = None
                if expense_names:
                    expense_series = compute_period_flow_series(
                        transaction_rows,
                        self.db_manager,
                        date_from,
                        date_to,
                        period,
                        expense_names,
                        category_type=0,
                        ctx=chart_ctx,
                    )
                if income_names:
                    income_series = compute_period_flow_series(
                        transaction_rows,
                        self.db_manager,
                        date_from,
                        date_to,
                        period,
                        income_names,
                        category_type=1,
                        ctx=chart_ctx,
                    )
                if expense_series is None and income_series is None:
                    self._show_no_data_label(
                        self.verticalLayout_charts_content,
                        "No data for the selected period",
                    )
                    return
                self._draw_expense_income_chart(expense_series, income_series, period, currency_symbol)
                return

            if self.radioButton_type_of_chart_expense_share.isChecked():
                if not expense_names:
                    self._show_no_data_label(
                        self.verticalLayout_charts_content,
                        "Please select at least one expense category",
                    )
                    return
                period_ends, category_names, matrix = compute_period_expense_share_stacks(
                    transaction_rows,
                    self.db_manager,
                    date_from,
                    date_to,
                    period,
                    expense_names,
                    ctx=chart_ctx,
                )
                if not period_ends or not category_names:
                    self._show_no_data_label(
                        self.verticalLayout_charts_content,
                        "No data for the selected period",
                    )
                    return
                self._draw_expense_share_chart(
                    period_ends,
                    category_names,
                    matrix,
                    period,
                    currency_symbol,
                )
                return

            if not all_names:
                self._show_no_data_label(self.verticalLayout_charts_content, "Please select at least one category")
                return

            if self.radioButton_type_of_chart_category.isChecked():
                category_series = compute_period_flow_by_category(
                    transaction_rows,
                    self.db_manager,
                    date_from,
                    date_to,
                    period,
                    all_names,
                    ctx=chart_ctx,
                )
                if not category_series or all(not values for values in category_series.values()):
                    self._show_no_data_label(
                        self.verticalLayout_charts_content,
                        "No data for the selected period",
                    )
                    return
                self._draw_category_chart(category_series, period, currency_symbol)
        finally:
            self._close_chart_build_toast()

    def _update_transactions_list_status(self) -> None:
        """Show filter and pagination context for the transactions table."""
        label = getattr(self, "_transactions_list_status_label", None)
        pagination = getattr(self, "_transactions_pagination", None)
        if label is None or pagination is None:
            return
        label.setText(
            format_list_view_status(
                filtered=self._transactions_filter_is_active(),
                loaded_count=pagination.loaded_count if pagination.loaded_count > 0 else None,
                has_more=pagination.has_more,
            )
        )

    def _update_transactions_selection_status(self, *_args: object) -> None:
        """Show selected row count and signed sum in the default currency."""
        label = self._transactions_selection_status_label
        if label is None:
            return

        proxy_model = self.models.get("transactions")
        if proxy_model is None:
            label.setText("")
            return

        source_model = ultimate_transactions_source(proxy_model)
        if not isinstance(source_model, QStandardItemModel):
            label.setText("")
            return

        selection_model = self.tableView_transactions.selectionModel()
        if selection_model is None:
            label.setText("")
            return

        source_rows: list[int] = []
        seen_source_rows: set[int] = set()
        for proxy_index in selection_model.selectedIndexes():
            source_index, mapped_model = map_transactions_index_to_source(proxy_index)
            if mapped_model is not source_model or not source_index.isValid():
                continue
            row = source_index.row()
            if row in seen_source_rows:
                continue
            seen_source_rows.add(row)
            source_rows.append(row)

        count, total = sum_transaction_rows_in_default_currency(source_model, source_rows, self.db_manager)
        label.setText(format_transaction_selection_status(count, total, self._get_default_currency_symbol()))
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, *, hide_on_close: bool = False, presentation_mode: bool = False) -> None
```

Initialize main window for finance tracking application.

<details>
<summary>Code:</summary>

```python
def __init__(self, *, hide_on_close: bool = False, presentation_mode: bool = False) -> None:
        super().__init__()
        self._apply_fluent_window_chrome()
        self.setupUi(self)
        self._is_closing = False
        self._ai_screenshot_fab: FinanceAiScreenshotFab | None = None
        self.presentation_mode = presentation_mode
        self.db_manager: database_manager.DatabaseManager | None = None
        self._app_config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        self._auto_save_handlers: dict[str, Any] = {}
        self._auto_save_source_models: dict[str, QObject | None] = {}
        self._transaction_selection_selection_model: QItemSelectionModel | None = None
        self._transactions_list_status_label: QLabel | None = None
        self._transactions_selection_status_label: QLabel | None = None
        self.pushButton_filter: QPushButton
        self.filter_advanced_panel: QWidget
        self.filter_chips_host: QWidget
        self.filter_chips_layout: QHBoxLayout
        # Status bar update during `_setup_ui` needs pagination / models ready first.
        self.models: dict[str, QAbstractProxyModel | None] = {
            "transactions": None,
            "accounts": None,
            "currency_exchanges": None,
            "exchange_rates": None,
        }
        self._transactions_pagination = ScrollPagination()
        self._transactions_dates_with_totals: set[str] = set()
        self._transactions_date_color_map: dict[str, int] = {}
        self._transactions_color_index: int = 0
        initial_count, load_more_count = get_apps_list_limits(self._app_config)
        self.count_transactions_to_show: int = initial_count
        self.transactions_load_more_count: int = load_more_count
        self.count_exchange_rates_to_show: int = initial_count
        self.exchange_rates_load_more_count: int = load_more_count
        self.description_autocomplete_limit: int = initial_count
        self.show_all_transactions: bool = False
        self._exchange_rates = ExchangeRatesOperations(self)
        self._bind_exchange_rates_operations()
        self._setup_ui()
        self._finish_fluent_window_chrome()
        install_transactions_entry_chrome(self)
        install_finance_layout_chrome(self)
        apply_window_icon(self)
        self._init_hide_on_close(hide_on_close=hide_on_close)
        app = QApplication.instance()
        if app is not None:
            app.aboutToQuit.connect(self._stop_exchange_rate_threads_for_quit)

        # Delegates for transactions table
        self.description_delegate: DescriptionDelegate | None = None
        self.category_delegate: CategoryComboBoxDelegate | None = None
        self.currency_delegate: CurrencyComboBoxDelegate | None = None
        self.date_delegate: DateDelegate | None = None
        self.tag_delegate: TagDelegate | None = None

        # Dialog state flags
        self._exchange_dialog_open: bool = False
        self._bothub_state = BothubRequestState()
        self._bg_tx_translate_state = BothubRequestState()
        self._bg_tx_translate_timer = QTimer(self)
        self._bg_tx_translate_timer.setSingleShot(True)
        self._bg_tx_translate_timer.timeout.connect(self._on_background_transaction_translate_timer)

        # Initialize mouse button tracking
        self._right_click_in_progress: bool = False

        # Track whether account double-click handler is connected
        self._account_double_click_connected: bool = False

        self._description_category_pairs: list[tuple[str, str, int]] = []
        self._category_suggest_timer = QTimer(self)
        self._category_suggest_timer.setSingleShot(True)
        self._category_suggest_timer.setInterval(700)
        self._category_suggest_timer.timeout.connect(self._run_category_suggestions)
        self._description_filter_timer = QTimer(self)
        self._description_filter_timer.setSingleShot(True)
        self._description_filter_timer.setInterval(400)
        self._description_filter_timer.timeout.connect(self.apply_filter)
        self._suppress_category_suggest: bool = False
        self._suppress_transaction_form_fill: bool = False
        self._category_suggest_delegate = CategorySuggestDelegate(self.listView_categories)
        self._category_suggest_delegate.use_clicked.connect(self._select_category_by_name)
        self.listView_categories.setItemDelegate(self._category_suggest_delegate)
        self._fixed_category_name: str | None = None
        self.pushButton_unpin_category: QPushButton | None = None

        # Exchange rates table pagination state
        self._exchange_rates_pagination = ScrollPagination()
        self._exchange_rates_filter_params: dict[str, Any] | None = None

        # Lazy loading flags
        self.exchange_rates_loaded: bool = False

        # Exchange rates initialization flag
        self._exchange_rates_initialized: bool = False
        self._exchange_rates_updating: bool = False

        # Reports-tab summary can be expensive to compute; refresh lazily.
        self._summary_dirty: bool = True

        # After Add: refresh transactions immediately; defer summary/secondary UI.
        self._ui_refresh_scheduler = DeferredUiRefreshScheduler(
            self,
            self._refresh_secondary_ui_after_transactions_changed,
            interval_ms=400,
        )

        # Charts tab: auto-draw only on first visit.
        self._charts_initialized: bool = False
        self._chart_toolbar: ChartToolbar | None = None
        self._chart_build_toast: toast_countdown_notification.ToastCountdownNotification | None = None
        self._report_build_toast: toast_countdown_notification.ToastCountdownNotification | None = None
        self._compare_last_years_start_month: int = 1
        self._compare_last_years_start_day: int = 1
        self._average_salary_year_rows: list[tuple[str, float, float]] | None = None
        self._average_salary_currency_symbol: str = ""
        self._average_salary_year_start_month: int = 1
        self._average_salary_year_start_day: int = 1
        self._average_salary_show_monthly: bool = True
        self._average_salary_show_annual: bool = True
        self._finance_heatmap_mode_active: bool = False
        self._finance_heatmap_period_label: str = LAST_365_LABEL
        self._finance_range_period_label: str = "Months"

        # Dialog state flags
        self._account_edit_dialog_open: bool = False

        # Matplotlib object references
        self._current_exchange_rate_fig: Figure | None = None
        self._current_exchange_rate_canvas: FigureCanvas | None = None

        # Table configuration mapping
        self.table_config: dict[str, tuple[QTableView, str, list[str]]] = {
            "transactions": (
                self.tableView_transactions,
                "transactions",
                ["Description", "English", "Amount", "Category", "Currency", "Date", "Tag", "Total per day"],
            ),
            "accounts": (
                self.tableView_accounts,
                "accounts",
                ["Name", "Balance", "Currency", "Liquid", "Cash"],
            ),
            "currency_exchanges": (
                self.tableView_exchange,
                "currency_exchanges",
                [
                    "From",
                    "To",
                    "Amount From",
                    "Amount To",
                    "Rate",
                    "Fee",
                    "Date",
                    "Description",
                    "Loss",
                    "Today's Loss",
                ],
            ),
            "exchange_rates": (
                self.tableView_exchange_rates,
                "exchange_rates",
                ["From", "To", "Rate", "Date"],
            ),
        }

        # Initialize application
        self._init_database()
        self._connect_signals()
        self._init_filter_controls()
        self._init_chart_controls()
        self._setup_autocomplete()
        self._initial_load()
        self._install_presentation_mode_ui()

        # Set window size and position
        self._setup_window_size_and_position()

        # Setup tab order
        self._setup_tab_order()

        # Show once after this constructor returns, with columns already sized.
        QTimer.singleShot(0, self._finish_window_initialization)
```

</details>

### ⚙️ Method `apply_filter`

```python
def apply_filter(self, *_args: object) -> None
```

Apply combo-box/date filters to the transactions table.

<details>
<summary>Code:</summary>

```python
def apply_filter(self, *_args: object) -> None:
        self._update_clear_filter_button_visibility()
        refresh_transactions_filter_chips(self)
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        self._load_transactions_page(reset=True)
```

</details>

### ⚙️ Method `clear_filter`

```python
def clear_filter(self) -> None
```

Reset all transaction filters.

<details>
<summary>Code:</summary>

```python
def clear_filter(self) -> None:
        widgets = (
            self.comboBox_filter_type,
            self.comboBox_filter_category,
            self.comboBox_filter_currency,
            self.lineEdit_filter_description,
            self.checkBox_use_date_filter,
            self.dateEdit_filter_from,
            self.dateEdit_filter_to,
        )
        for widget in widgets:
            widget.blockSignals(True)  # noqa: FBT003

        self.comboBox_filter_type.setCurrentIndex(0)
        self.comboBox_filter_category.setCurrentIndex(0)
        self.comboBox_filter_currency.setCurrentIndex(0)
        self.lineEdit_filter_description.clear()
        self.checkBox_use_date_filter.setChecked(False)

        current_date: QDate = QDateTime.currentDateTime().date()
        self.dateEdit_filter_from.setDate(current_date.addMonths(-1))
        self.dateEdit_filter_to.setDate(current_date)

        for widget in widgets:
            widget.blockSignals(False)  # noqa: FBT003

        self._description_filter_timer.stop()
        self._update_date_filter_controls_enabled()
        self._update_clear_filter_button_visibility()
        refresh_transactions_filter_chips(self)
        self._load_transactions_table()
        self._connect_table_auto_save_signals()
```

</details>

### ⚙️ Method `clear_transactions_category_filter`

```python
def clear_transactions_category_filter(self) -> None
```

Clear only the category filter chip.

<details>
<summary>Code:</summary>

```python
def clear_transactions_category_filter(self) -> None:
        self.comboBox_filter_category.blockSignals(True)  # noqa: FBT003
        self.comboBox_filter_category.setCurrentIndex(0)
        self.comboBox_filter_category.blockSignals(False)  # noqa: FBT003
        self.apply_filter()
```

</details>

### ⚙️ Method `clear_transactions_currency_filter`

```python
def clear_transactions_currency_filter(self) -> None
```

Clear only the currency filter chip.

<details>
<summary>Code:</summary>

```python
def clear_transactions_currency_filter(self) -> None:
        self.comboBox_filter_currency.blockSignals(True)  # noqa: FBT003
        self.comboBox_filter_currency.setCurrentIndex(0)
        self.comboBox_filter_currency.blockSignals(False)  # noqa: FBT003
        self.apply_filter()
```

</details>

### ⚙️ Method `clear_transactions_date_filter`

```python
def clear_transactions_date_filter(self) -> None
```

Clear only the date-range filter chip.

<details>
<summary>Code:</summary>

```python
def clear_transactions_date_filter(self) -> None:
        self.checkBox_use_date_filter.blockSignals(True)  # noqa: FBT003
        self.checkBox_use_date_filter.setChecked(False)
        self.checkBox_use_date_filter.blockSignals(False)  # noqa: FBT003
        self._update_date_filter_controls_enabled()
        self.apply_filter()
```

</details>

### ⚙️ Method `clear_transactions_type_filter`

```python
def clear_transactions_type_filter(self) -> None
```

Clear only the expense/income type filter chip.

<details>
<summary>Code:</summary>

```python
def clear_transactions_type_filter(self) -> None:
        self.comboBox_filter_type.blockSignals(True)  # noqa: FBT003
        self.comboBox_filter_type.setCurrentIndex(0)
        self.comboBox_filter_type.blockSignals(False)  # noqa: FBT003
        self.apply_filter()
```

</details>

### ⚙️ Method `closeEvent`

```python
def closeEvent(self, event: QCloseEvent) -> None
```

Handle application close event.

Args:

- `event` (`QCloseEvent`): The close event.

<details>
<summary>Code:</summary>

```python
def closeEvent(self, event: QCloseEvent) -> None:  # noqa: N802
        if self._hide_instead_of_close(event):
            return

        self._is_closing = True
        self._dispose_ai_screenshot_fab()
        persist_transactions_splitter_sizes(self)
        persist_finance_tabs_splitter_sizes(self)
        self._stop_background_transaction_translate_timer()
        bg_worker = getattr(self, "_bg_tx_translate_state", None)
        if bg_worker is not None and bg_worker.worker is not None:
            bg_worker.worker.cancel()

        scheduler = getattr(self, "_ui_refresh_scheduler", None)
        if scheduler is not None:
            scheduler.stop()

        self._stop_exchange_rate_threads()
        stop_running_qthread(getattr(self, "_report_build_worker", None))

        self._close_report_build_toast()

        # Close progress dialogs if open
        if hasattr(self, "progress_dialog"):
            self.progress_dialog.close()

        if hasattr(self, "check_progress_dialog"):
            self.check_progress_dialog.close()

        # Dispose Models
        self._dispose_models()

        # Close DB
        if self.db_manager:
            self.db_manager.close()
            self.db_manager = None

        super().closeEvent(event)
```

</details>

### ⚙️ Method `delete_record`

```python
def delete_record(self, table_name: str) -> None
```

Delete selected row(s) from table using database manager methods.

For `transactions`, deletes every selected row; other tables delete one row.

Args:

- `table_name` (`str`): Name of the table to delete from. Must be in `_SAFE_TABLES`.

Raises:

- `ValueError`: If table_name is not in `_SAFE_TABLES`.

<details>
<summary>Code:</summary>

```python
def delete_record(self, table_name: str) -> None:
        if table_name not in self._SAFE_TABLES:
            error_message = f"Illegal table name: {table_name}"
            raise ValueError(error_message)

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Use appropriate database manager method
        success: bool = False
        try:
            if table_name == "transactions":
                record_ids: list[int] = self._get_selected_row_ids(table_name)
                if not record_ids:
                    message_box.warning(self, "Error", "Select a record to delete")
                    return
                deleted_any = False
                for rid in record_ids:
                    if self.db_manager.delete_transaction(rid):
                        deleted_any = True
                    else:
                        message_box.warning(self, "Error", f"Failed to delete transaction {rid}")
                if deleted_any:
                    self._mark_transactions_changed()
                success = deleted_any
            else:
                record_id: int | None = self._get_selected_row_id(table_name)
                if record_id is None:
                    message_box.warning(self, "Error", "Select a record to delete")
                    return
                if table_name == "categories":
                    success = self.db_manager.delete_category(record_id)
                    if success:
                        self._mark_categories_changed()
                elif table_name == "accounts":
                    success = self.db_manager.delete_account(record_id)
                elif table_name == "currencies":
                    success = self.db_manager.delete_currency(record_id)
                    if success:
                        self._mark_currencies_changed()
                elif table_name == "currency_exchanges":
                    success = self.db_manager.delete_currency_exchange(record_id)
                elif table_name == "exchange_rates":
                    success = self.db_manager.delete_exchange_rate(record_id)
                    if success:
                        self._mark_exchange_rates_changed()
        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to delete record: {e}")
            return

        if success:
            # Save current column widths before update for exchange table
            column_widths: list[int] | None = None
            if table_name == "currency_exchanges":
                column_widths = self._save_table_column_widths(self.tableView_exchange)

            self.update_all()

            # Restore column widths after update for exchange table
            if table_name == "currency_exchanges" and column_widths:
                self._restore_table_column_widths(self.tableView_exchange, column_widths)

            self.update_summary_labels()
        else:
            message_box.warning(self, "Error", f"Deletion failed in {table_name}")
```

</details>

### ⚙️ Method `eventFilter`

```python
def eventFilter(self, obj: QObject, event: QEvent) -> bool
```

Event filter for handling mouse and key events.

Args:

- `obj` (`QObject`): The object being filtered.
- `event` (`QEvent`): The event being filtered.

Returns:

- `bool`: `True` if event should be filtered, `False` otherwise.

<details>
<summary>Code:</summary>

```python
def eventFilter(self, obj: QObject, event: QEvent) -> bool:  # noqa: N802
        # Track right mouse button on the table's viewport to suppress data copy on right-click
        if obj == self.tableView_transactions.viewport():
            if event.type() == QEvent.Type.MouseButtonPress and isinstance(event, QMouseEvent):
                if event.button() == Qt.MouseButton.RightButton:
                    self._right_click_in_progress = True
                else:
                    self._right_click_in_progress = False

            elif (
                event.type() == QEvent.Type.MouseButtonRelease
                and isinstance(event, QMouseEvent)
                and event.button() == Qt.MouseButton.RightButton
            ):
                # Reset the flag shortly after release to allow context menu to process
                QTimer.singleShot(100, lambda: setattr(self, "_right_click_in_progress", False))

        if (
            obj == self.label_category_now
            and event.type() == QEvent.Type.MouseButtonPress
            and isinstance(event, QMouseEvent)
            and event.button() == Qt.MouseButton.LeftButton
        ):
            self._show_category_label_context_menu(event.position().toPoint())
            return True

        if (
            obj == self.lineEdit_tag
            and event.type() == QEvent.Type.MouseButtonDblClick
            and isinstance(event, QMouseEvent)
            and event.button() == Qt.MouseButton.LeftButton
        ):
            self._open_tag_picker_for_entry()
            return True

        # Handle Enter key to add transaction quickly
        if (
            (
                (obj == self.doubleSpinBox_amount and event.type() == QEvent.Type.KeyPress)
                or (obj == self.dateEdit and event.type() == QEvent.Type.KeyPress)
                or (obj == self.lineEdit_tag and event.type() == QEvent.Type.KeyPress)
                or (obj == self.lineEdit_description and event.type() == QEvent.Type.KeyPress)
                or (obj == self.pushButton_add and event.type() == QEvent.Type.KeyPress)
            )
            and isinstance(event, QKeyEvent)
            and event.key() in (Qt.Key.Key_Return, Qt.Key.Key_Enter)
        ):
            self.on_add_transaction()
            return True

        return super().eventFilter(obj, event)
```

</details>

### ⚙️ Method `hideEvent`

```python
def hideEvent(self, event: QHideEvent) -> None
```

Hide the floating AI screenshot control when Finance is closed or hidden.

Minimizing Finance keeps the floating button visible so receipts can still
be captured while the tracker is in the background.

<details>
<summary>Code:</summary>

```python
def hideEvent(self, event: QHideEvent) -> None:  # noqa: N802
        super().hideEvent(event)
        if self.isMinimized():
            return
        fab = self._ai_screenshot_fab
        if fab is not None:
            fab.hide_for_finance()
```

</details>

### ⚙️ Method `keyPressEvent`

```python
def keyPressEvent(self, event: QKeyEvent) -> None
```

Handle key press events for the main window.

Args:

- `event` (`QKeyEvent`): The key press event.

<details>
<summary>Code:</summary>

```python
def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        report_views = [
            self.tableView_transactions,
            self.tableView_accounts,
            self.tableView_exchange,
            self.tableView_exchange_rates,
            self.tableView_reports,
        ]
        reports_tree = getattr(self, "_reports_tree_view", None)
        if reports_tree is not None:
            report_views.append(reports_tree)
        if self._handle_ctrl_c_for_tables(event, report_views):
            return

        super().keyPressEvent(event)
```

</details>

### ⚙️ Method `nativeEvent`

```python
def nativeEvent(self, event_type, message) -> tuple[bool, int]
```

Drag, resize, and size the client area for the custom caption bar.

<details>
<summary>Code:</summary>

```python
def nativeEvent(self, event_type, message) -> tuple[bool, int]:  # noqa: ANN001, N802
        handled = try_handle_win11_caption_native_event(self, event_type, message)
        if handled is not None:
            return handled
        return cast("tuple[bool, int]", super().nativeEvent(event_type, message))
```

</details>

### ⚙️ Method `on_add_account`

```python
def on_add_account(self) -> None
```

Add a new account via modal dialog.

<details>
<summary>Code:</summary>

```python
def on_add_account(self) -> None:
        if self.db_manager is None:
            self._show_error("Error", "Database not initialized")
            return

        currencies = [row[1] for row in self.db_manager.get_all_currencies()]
        if not currencies:
            self._show_error("Error", "Add a currency before creating an account")
            return

        dialog = AccountEditDialog(
            self,
            currencies=currencies,
            default_currency_code=self.db_manager.get_default_currency(),
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return

        result = dialog.get_result()
        if result.get("action") != "save":
            return

        currency_info = self.db_manager.get_currency_by_code(result["currency_code"])
        if not currency_info:
            self._show_error("Error", "Currency not found")
            return

        try:
            if self.db_manager.add_account(
                result["name"],
                result["balance"],
                currency_info[0],
                is_liquid=result["is_liquid"],
                is_cash=result["is_cash"],
            ):
                self.update_all()
            else:
                self._show_error("Error", "Failed to add account")
        except Exception as e:
            self._show_error("Database Error", f"Failed to add account: {e}")
```

</details>

### ⚙️ Method `on_add_as_text_with_ai`

```python
def on_add_as_text_with_ai(self, *, initial_image_path: str | None = None, initial_image_paths: list[str] | None = None) -> None
```

Collect text/images, call BotHub, then open purchase text dialog with AI result.

<details>
<summary>Code:</summary>

```python
def on_add_as_text_with_ai(
        self,
        *,
        initial_image_path: str | None = None,
        initial_image_paths: list[str] | None = None,
    ) -> None:
        max_image_side = get_max_image_side(self._app_config)
        source_dialog = AiSourceDialog(
            self,
            max_image_side=max_image_side,
            initial_image_path=initial_image_path,
            initial_image_paths=initial_image_paths,
        )
        source_result = source_dialog.exec()
        if source_result == QDialog.DialogCode.Rejected:
            return
        if source_result == AiSourceDialog.SKIP_MANUAL:
            self._open_text_input_dialog(self.dateEdit.date())
            return

        raw_text = source_dialog.get_raw_text()
        images_data = source_dialog.get_images_bytes_and_mime()
        self._send_purchases_to_ai(raw_text, images_data)
```

</details>

### ⚙️ Method `on_add_exchange`

```python
def on_add_exchange(self) -> None
```

Add a new currency exchange using database manager.

<details>
<summary>Code:</summary>

```python
def on_add_exchange(self) -> None:

        def get_and_validate() -> tuple[str | None, Any]:
            from_currency = self.comboBox_exchange_from.currentText()
            to_currency = self.comboBox_exchange_to.currentText()
            amount_from = self.doubleSpinBox_exchange_from.value()
            amount_to = self.doubleSpinBox_exchange_to.value()
            exchange_rate = self.doubleSpinBox_exchange_rate.value()
            fee = self.doubleSpinBox_exchange_fee.value()
            date = self.dateEdit_exchange.date().toString("yyyy-MM-dd")
            description = self.lineEdit_exchange_description.text().strip()
            errors = validate_exchange_data(from_currency, to_currency, amount_from, amount_to, exchange_rate, fee)
            if errors:
                return (errors[0], None)
            if self.db_manager is None:
                return ("Database not initialized", None)
            from_currency_info = self.db_manager.get_currency_by_code(from_currency)
            to_currency_info = self.db_manager.get_currency_by_code(to_currency)
            if not from_currency_info or not to_currency_info:
                return ("Currency not found", None)
            return (
                None,
                (
                    from_currency_info[0],
                    to_currency_info[0],
                    amount_from,
                    amount_to,
                    exchange_rate,
                    fee,
                    date,
                    description,
                ),
            )

        def add_db(data: Any) -> bool:
            (from_id, to_id, amount_from, amount_to, rate, fee, date, description) = data
            return bool(
                self.db_manager
                and self.db_manager.add_currency_exchange(
                    from_id, to_id, amount_from, amount_to, rate, fee, date, description
                )
            )

        def on_success(_data: Any) -> None:
            column_widths = self._save_table_column_widths(self.tableView_exchange)
            self.update_all()
            self._restore_table_column_widths(self.tableView_exchange, column_widths)
            self._clear_exchange_form()

        self._add_record("currency exchange", get_and_validate, add_db, on_success)
```

</details>

### ⚙️ Method `on_add_transaction`

```python
def on_add_transaction(self) -> None
```

Add a new transaction using database manager.

<details>
<summary>Code:</summary>

```python
def on_add_transaction(self) -> None:
        self.pushButton_add.setEnabled(False)
        QApplication.processEvents()
        try:

            def get_and_validate() -> tuple[str | None, Any]:
                amount = self.doubleSpinBox_amount.value()
                description = capitalize_first_letter(self.lineEdit_description.text())
                category_name = selected_category_name(self)
                currency_code = self.comboBox_currency.currentText()
                date = self.dateEdit.date().toString("yyyy-MM-dd")
                tag = self.lineEdit_tag.text().strip()
                if amount <= 0:
                    return ("Amount must be positive", None)
                if not description:
                    return ("Enter description", None)
                if not category_name:
                    return ("Select a category in the category list", None)
                if not currency_code:
                    return ("Select a currency", None)
                if self.db_manager is None:
                    return ("Database not initialized", None)
                cat_id = self.db_manager.get_id("categories", "name", category_name)
                if cat_id is None:
                    return (f"Category '{category_name}' not found", None)
                currency_info = self.db_manager.get_currency_by_code(currency_code)
                if not currency_info:
                    return (f"Currency '{currency_code}' not found", None)
                return (None, (amount, description, cat_id, currency_info[0], date, tag))

            def add_db(data: Any) -> bool:
                amount, description, cat_id, currency_id, date, tag = data
                description_en = ""
                if self.db_manager is not None:
                    known = self.db_manager.lookup_existing_description_en_for_descriptions([description])
                    description_en = known.get(description, "")
                return bool(
                    self.db_manager
                    and self.db_manager.add_transaction(
                        amount,
                        description,
                        cat_id,
                        currency_id,
                        date,
                        tag,
                        description_en=description_en,
                    )
                )

            def on_success(data: Any) -> None:
                _amount, _desc, _cat_id, _curr_id, _date, _tag = data
                current_date = self.dateEdit.date()
                self._refresh_after_transaction_add(categories_may_change=False)
                self._update_autocomplete_data()
                self.doubleSpinBox_amount.setValue(100.0)
                self.lineEdit_description.clear()
                self.lineEdit_tag.clear()
                self.dateEdit.setDate(current_date)
                self._clear_category_selection()
                QTimer.singleShot(100, self._focus_description_and_select_text)

            self._add_record("transaction", get_and_validate, add_db, on_success)
        finally:
            self.pushButton_add.setEnabled(True)
```

</details>

### ⚙️ Method `on_calculate_exchange`

```python
def on_calculate_exchange(self) -> None
```

Calculate exchange amount based on rate.

<details>
<summary>Code:</summary>

```python
def on_calculate_exchange(self) -> None:
        amount_from: float = self.doubleSpinBox_exchange_from.value()
        rate: float = self.doubleSpinBox_exchange_rate.value()

        if rate > 0:
            amount_to: float = amount_from * rate
            self.doubleSpinBox_exchange_to.setValue(amount_to)
```

</details>

### ⚙️ Method `on_calculate_fee`

```python
def on_calculate_fee(self) -> None
```

Calculate fee based on actual exchange vs expected exchange.

<details>
<summary>Code:</summary>

```python
def on_calculate_fee(self) -> None:
        amount_from: float = self.doubleSpinBox_exchange_from.value()
        amount_to: float = self.doubleSpinBox_exchange_to.value()
        exchange_rate: float = self.doubleSpinBox_exchange_rate.value()

        if exchange_rate > 0:
            # Calculate what amount_from should have been if they received amount_to at exchange_rate
            expected_amount_from: float = amount_to / exchange_rate

            # Calculate the fee as the difference
            calculated_fee: float = amount_from - expected_amount_from

            # Get current fee value
            current_fee: float = self.doubleSpinBox_exchange_fee.value()

            # If current fee is non-zero, add to it, otherwise set it
            if current_fee != 0:
                new_fee: float = current_fee + calculated_fee
            else:
                new_fee: float = calculated_fee

            self.doubleSpinBox_exchange_fee.setValue(new_fee)
```

</details>

### ⚙️ Method `on_categories`

```python
def on_categories(self) -> None
```

Open the categories catalog dialog.

<details>
<summary>Code:</summary>

```python
def on_categories(self) -> None:
        if self.db_manager is None:
            return
        dialog = CategoriesDialog(
            self,
            self.db_manager,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
        )
        dialog.exec()
        if dialog.catalog_changed:
            self._mark_categories_changed()
            self._update_comboboxes()
            self.update_filter_comboboxes()
```

</details>

### ⚙️ Method `on_category_selection_changed`

```python
def on_category_selection_changed(self, current: QModelIndex, _previous: QModelIndex) -> None
```

Handle category selection change in listView_categories.

<details>
<summary>Code:</summary>

```python
def on_category_selection_changed(self, current: QModelIndex, _previous: QModelIndex) -> None:
        label = self._category_form_label_from_index(current) if current.isValid() else None
        if label:
            refresh_category_state_label(self, label)
            # Defer so Use-button click handlers are not destroyed mid-signal.
            QTimer.singleShot(0, self._clear_category_suggestions)
            QTimer.singleShot(100, self._focus_description_and_select_text)
        else:
            refresh_category_state_label(self, None)
```

</details>

### ⚙️ Method `on_clear_description`

```python
def on_clear_description(self) -> None
```

Clear the description field.

<details>
<summary>Code:</summary>

```python
def on_clear_description(self) -> None:
        self._category_suggest_timer.stop()
        self.lineEdit_description.clear()
        self._clear_category_suggestions()
```

</details>

### ⚙️ Method `on_currencies`

```python
def on_currencies(self) -> None
```

Open the currencies catalog dialog.

<details>
<summary>Code:</summary>

```python
def on_currencies(self) -> None:
        if self.db_manager is None:
            return
        dialog = CurrenciesDialog(self, self.db_manager)
        dialog.exec()
        if dialog.catalog_changed:
            self._mark_currencies_changed()
            self._update_comboboxes()
            self.update_filter_comboboxes()
        if dialog.default_currency_changed:
            self._mark_default_currency_changed()
            self.update_summary_labels()
            self._update_comboboxes()
            self._update_accounts_balance_display()
            self._load_transactions_table()
            self._connect_table_auto_save_signals()
            self._load_currency_exchanges_table()
```

</details>

### ⚙️ Method `on_delete_account`

```python
def on_delete_account(self) -> None
```

Delete the selected account after confirmation.

<details>
<summary>Code:</summary>

```python
def on_delete_account(self) -> None:
        if self.db_manager is None:
            self._show_error("Error", "Database not initialized")
            return

        record_id = self._get_selected_row_id("accounts")
        if record_id is None:
            message_box.warning(self, "Error", "Select a record to delete")
            return

        account = self.db_manager.get_account_by_id(record_id)
        account_name = account[1] if account else ""
        reply = message_box.question(
            self,
            "Confirm Delete",
            f"Are you sure you want to delete account '{account_name}'?",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        if reply != QMessageBox.StandardButton.Yes:
            return

        self.delete_record("accounts")
```

</details>

### ⚙️ Method `on_delete_exchange`

```python
def on_delete_exchange(self) -> None
```

Delete the selected currency exchange after confirmation.

<details>
<summary>Code:</summary>

```python
def on_delete_exchange(self) -> None:
        if self.db_manager is None:
            self._show_error("Error", "Database not initialized")
            return

        record_id = self._get_selected_row_id("currency_exchanges")
        if record_id is None:
            message_box.warning(self, "Error", "Select a record to delete")
            return

        exchange_label = self._selected_exchange_label()
        reply = message_box.question(
            self,
            "Confirm Delete",
            f"Are you sure you want to delete exchange '{exchange_label}'?",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        if reply != QMessageBox.StandardButton.Yes:
            return

        self.delete_record("currency_exchanges")
```

</details>

### ⚙️ Method `on_exchange_item_update_button_clicked`

```python
def on_exchange_item_update_button_clicked(self) -> None
```

Update exchange rate in database when pushButton_exchange_item_update is clicked.

<details>
<summary>Code:</summary>

```python
def on_exchange_item_update_button_clicked(self) -> None:
        try:
            # Get selected currency ID
            currency_index: int = self.comboBox_exchange_item_update.currentIndex()
            if currency_index < 0:
                message_box.warning(self, "Invalid Selection", "Please select a currency.")
                return

            currency_id = self.comboBox_exchange_item_update.itemData(currency_index)
            if currency_id is None:
                message_box.warning(self, "Invalid Selection", "Please select a valid currency.")
                return

            # Get selected date
            selected_date: QDate = self.dateEdit_exchange_item_update.date()
            date_str: str = selected_date.toString("yyyy-MM-dd")

            # Get exchange rate value
            exchange_rate: float = self.doubleSpinBox_exchange_item_update.value()
            if exchange_rate <= 0:
                message_box.warning(self, "Invalid Rate", "Exchange rate must be greater than 0.")
                return

            # Get currency info for confirmation dialog
            currency_text: str = self.comboBox_exchange_item_update.currentText()

            # Confirm update
            reply = message_box.question(
                self,
                "Confirm Exchange Rate Update",
                f"Update exchange rate for {currency_text} on {date_str} to {exchange_rate}?\n\n"
                "This action will overwrite any existing rate for this currency and date.",
                QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
                QMessageBox.StandardButton.No,
            )

            if reply != QMessageBox.StandardButton.Yes:
                return

            # Update exchange rate in database
            success: bool = self.db_manager.update_exchange_rate(currency_id, date_str, exchange_rate)

            if success:
                message_box.information(
                    self,
                    "Update Successful",
                    f"Exchange rate for {currency_text} on {date_str} has been updated to {exchange_rate}.",
                )
                # Clear exchange rate cache to ensure fresh data
                self.db_manager.exchange_rates.clear_cache()
                # Update all views
                self.update_all()
                self.update_summary_labels()
                # Update exchange rates chart if on the same currency
                self.on_exchange_rates_update()
            else:
                message_box.warning(
                    self,
                    "Update Failed",
                    "Failed to update exchange rate. Please check the database connection and try again.",
                )

        except Exception as e:
            message_box.critical(self, "Error", f"An error occurred while updating exchange rate: {e}")
```

</details>

### ⚙️ Method `on_exchange_item_update_changed`

```python
def on_exchange_item_update_changed(self) -> None
```

Update exchange rate in doubleSpinBox_exchange_item_update when currency or date changes.

<details>
<summary>Code:</summary>

```python
def on_exchange_item_update_changed(self) -> None:
        if not self._validate_database_connection():
            return

        try:
            # Get selected currency ID
            currency_index: int = self.comboBox_exchange_item_update.currentIndex()
            if currency_index < 0:
                self.doubleSpinBox_exchange_item_update.setValue(0.0)
                return

            currency_id = self.comboBox_exchange_item_update.itemData(currency_index)
            if currency_id is None:
                self.doubleSpinBox_exchange_item_update.setValue(0.0)
                return

            # Get selected date
            selected_date: QDate = self.dateEdit_exchange_item_update.date()
            date_str: str = selected_date.toString("yyyy-MM-dd")

            # Get exchange rate from database
            exchange_rate: float = self.db_manager.get_currency_exchange_rate_by_date(currency_id, date_str)

            # Update the doubleSpinBox
            self.doubleSpinBox_exchange_item_update.setValue(exchange_rate)

        except Exception:
            logger.exception("Error updating exchange item update rate")
            self.doubleSpinBox_exchange_item_update.setValue(0.0)
```

</details>

### ⚙️ Method `on_export_csv`

```python
def on_export_csv(self) -> None
```

Save current transactions view as CSV (Excel is also offered).

<details>
<summary>Code:</summary>

```python
def on_export_csv(self) -> None:
        self._export_transactions_table(prefer="csv")
```

</details>

### ⚙️ Method `on_export_excel`

```python
def on_export_excel(self) -> None
```

Save current transactions view as Excel (CSV is also offered).

<details>
<summary>Code:</summary>

```python
def on_export_excel(self) -> None:
        self._export_transactions_table(prefer="xlsx")
```

</details>

### ⚙️ Method `on_select_only_expense_chart_categories`

```python
def on_select_only_expense_chart_categories(self) -> None
```

Check only expense categories in the Charts category list.

<details>
<summary>Code:</summary>

```python
def on_select_only_expense_chart_categories(self) -> None:
        self._select_only_chart_categories(0)
```

</details>

### ⚙️ Method `on_select_only_income_chart_categories`

```python
def on_select_only_income_chart_categories(self) -> None
```

Check only income categories in the Charts category list.

<details>
<summary>Code:</summary>

```python
def on_select_only_income_chart_categories(self) -> None:
        self._select_only_chart_categories(1)
```

</details>

### ⚙️ Method `on_settings`

```python
def on_settings(self) -> None
```

Open Finance settings and apply floating screenshot button prefs after close.

<details>
<summary>Code:</summary>

```python
def on_settings(self) -> None:
        ensure_fab_enabled_setting()
        from harrix_swiss_knife.apps.common.settings_editor import SettingsEditorDialog  # noqa: PLC0415
        from harrix_swiss_knife.apps.finance.default_currency_settings import (  # noqa: PLC0415
            attach_finance_default_currency_settings,
        )

        dialog = SettingsEditorDialog(
            cast("QWidget", self),
            app_id=type(self).settings_app_id,
            window_title=f"{type(self).about_app_name} settings",
        )
        if self.db_manager is not None:
            attach_finance_default_currency_settings(
                dialog,
                self.db_manager,
                on_changed=self._mark_default_currency_changed,
            )
        apply_app_window_size_and_position(dialog)
        dialog.exec()
        self._sync_ai_screenshot_fab_from_settings()
```

</details>

### ⚙️ Method `on_show_all_records_clicked`

```python
def on_show_all_records_clicked(self) -> None
```

Toggle between showing all records and last self.count_transactions_to_show records.

<details>
<summary>Code:</summary>

```python
def on_show_all_records_clicked(self) -> None:
        self.show_all_transactions = not self.show_all_transactions

        # Update button text and icon
        if self.show_all_transactions:
            set_action_text_with_lucide_icon(
                self.action_transactions_show_all_records,
                f"📊 Show Last {self.count_transactions_to_show} Transactions",
            )
        else:
            set_action_text_with_lucide_icon(
                self.action_transactions_show_all_records,
                "📊 Show All Transactions",
            )

        self._load_transactions_page(reset=True)
```

</details>

### ⚙️ Method `on_standard_items`

```python
def on_standard_items(self) -> None
```

Open the standard items catalog dialog.

<details>
<summary>Code:</summary>

```python
def on_standard_items(self) -> None:
        if self.db_manager is None:
            return
        dialog = StandardItemsDialog(
            self,
            self.db_manager,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
        )
        dialog.exec()
        self._update_autocomplete_data()
```

</details>

### ⚙️ Method `on_tab_changed`

```python
def on_tab_changed(self, index: int) -> None
```

React to tab change.

Args:

- `index` (`int`): The index of the newly selected tab.

<details>
<summary>Code:</summary>

```python
def on_tab_changed(self, index: int) -> None:
        if self._ui_refresh_scheduler.dirty:
            self._ui_refresh_scheduler.flush()

        self._sync_ai_screenshot_fab_from_settings()

        tab_name = self._tab_object_name(index)
        if tab_name == "tab_transactions":
            self._refresh_summary_if_needed()
            # Hidden tabs report a dummy width; apply sizes after Transactions is shown.
            QTimer.singleShot(0, self._setup_transactions_table_column_widths)
            QTimer.singleShot(50, self._setup_transactions_table_column_widths)
            return
        if tab_name in {"tab_accounts", "tab_currencies"}:
            QTimer.singleShot(0, self._refresh_visible_table_column_widths)
            QTimer.singleShot(50, self._refresh_visible_table_column_widths)
            return
        if tab_name == "tab_exchange_rates":
            if not self.exchange_rates_loaded:
                self.load_exchange_rates_table()
            QTimer.singleShot(0, self._refresh_visible_table_column_widths)
            QTimer.singleShot(50, self._refresh_visible_table_column_widths)
            return
        if tab_name == "tab_charts":
            if not self._charts_initialized:
                self._charts_initialized = True
                self._update_finance_chart()
            return
        if tab_name == "tab_reports":
            self.on_generate_report(refresh_summary=True)
```

</details>

### ⚙️ Method `on_translate_with_ai`

```python
def on_translate_with_ai(self) -> None
```

Translate missing transaction descriptions into English via BotHub.

<details>
<summary>Code:</summary>

```python
def on_translate_with_ai(self) -> None:
        if self.db_manager is None:
            return
        limit = self._finance_transactions_translate_descriptions_limit()
        descriptions = self.db_manager.get_unique_transaction_descriptions_missing_description_en(limit=limit)
        if not descriptions:
            self._report_transaction_translate_completion()
            return
        known = self.db_manager.lookup_existing_description_en_for_descriptions(descriptions)
        filled = self._commit_transaction_translations(known, show_completion=False)
        descriptions_for_ai = [description for description in descriptions if description not in known]
        if not descriptions_for_ai:
            self._report_transaction_translate_completion(
                prefix=f"Filled {filled} unique description(s) from existing database translations."
            )
            return
        try:
            prompt_text = build_prompt(
                self._app_config,
                "finance_transactions_translate_descriptions",
                {"TRANSACTION_DESCRIPTIONS": "\n".join(descriptions_for_ai)},
            )
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        def on_success(response_text: str) -> None:
            self._show_transaction_translate_preview(
                descriptions_for_ai,
                response_text,
                limit=limit,
                filled_from_existing=filled,
            )

        run_bothub_request(
            self,
            self._app_config,
            prompt_text,
            on_success,
            toast_message="Translating descriptions…",
            is_busy=lambda: self._bothub_state.worker is not None,
            state=self._bothub_state,
        )
```

</details>

### ⚙️ Method `set_chart_all_time`

```python
def set_chart_all_time(self) -> None
```

Set chart date range from the first transaction to today.

<details>
<summary>Code:</summary>

```python
def set_chart_all_time(self) -> None:
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, is_all_time=True)
```

</details>

### ⚙️ Method `set_chart_last_month`

```python
def set_chart_last_month(self) -> None
```

Set chart start date to one month ago and end date to today.

<details>
<summary>Code:</summary>

```python
def set_chart_last_month(self) -> None:
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, months=1)
```

</details>

### ⚙️ Method `set_chart_last_week`

```python
def set_chart_last_week(self) -> None
```

Set chart start date to one week ago and end date to today.

<details>
<summary>Code:</summary>

```python
def set_chart_last_week(self) -> None:
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, days=7)
```

</details>

### ⚙️ Method `set_chart_last_year`

```python
def set_chart_last_year(self) -> None
```

Set chart start date to one year ago and end date to today.

<details>
<summary>Code:</summary>

```python
def set_chart_last_year(self) -> None:
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, years=1)
```

</details>

### ⚙️ Method `set_presentation_mode`

```python
def set_presentation_mode(self, *, enabled: bool) -> None
```

Switch between the real finance database and a temporary fake one.

<details>
<summary>Code:</summary>

```python
def set_presentation_mode(self, *, enabled: bool) -> None:
        if enabled == self.presentation_mode:
            return
        if self.db_manager is not None:
            self.db_manager.close()
            self.db_manager = None
        self.presentation_mode = enabled
        self._init_database()
        apply_presentation_window_title(self, enabled=enabled)
        sync_presentation_mode_action(self)
        self.update_all()
```

</details>

### ⚙️ Method `set_today_date`

```python
def set_today_date(self) -> None
```

Set today's date in all date fields.

<details>
<summary>Code:</summary>

```python
def set_today_date(self) -> None:
        today_qdate: QDate = QDate.currentDate()
        self.dateEdit.setDate(today_qdate)
        self.dateEdit_exchange.setDate(today_qdate)
```

</details>

### ⚙️ Method `showEvent`

```python
def showEvent(self, event: QShowEvent) -> None
```

Show the floating AI screenshot control with the Finance window.

<details>
<summary>Code:</summary>

```python
def showEvent(self, event: QShowEvent) -> None:  # noqa: N802
        super().showEvent(event)
        self._sync_ai_screenshot_fab_from_settings()
```

</details>

### ⚙️ Method `show_tables`

```python
def show_tables(self) -> None
```

Populate all QTableViews using database manager methods (except exchange rates — lazy loaded).

<details>
<summary>Code:</summary>

```python
def show_tables(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Load essential tables only (exclude exchange_rates)
            self._load_essential_tables()

            # Exchange rates table loaded lazily on first tab access

        except Exception as e:
            logger.exception("Error showing tables")
            message_box.warning(self, "Database Error", f"Failed to load tables: {e}")
```

</details>

### ⚙️ Method `update_all`

```python
def update_all(self) -> None
```

Refresh all tables and comboboxes.

<details>
<summary>Code:</summary>

```python
def update_all(self) -> None:
        self._ui_refresh_scheduler.stop()
        # Load essential tables
        self._load_essential_tables()
        self._update_comboboxes()
        self.update_filter_comboboxes()
        self.set_today_date()
        self._mark_summary_dirty()
        self._refresh_summary_if_needed()

        # If exchange rates tab is currently active, reload the data
        if self._is_current_tab("tab_exchange_rates"):
            self.load_exchange_rates_table()
        else:
            # Mark exchange rates as not loaded to force reload when tab is accessed
            self.exchange_rates_loaded = False

        # Clear forms
        self._clear_all_forms()
```

</details>

### ⚙️ Method `update_filter_comboboxes`

```python
def update_filter_comboboxes(self) -> None
```

Update filter comboboxes with current data.

<details>
<summary>Code:</summary>

```python
def update_filter_comboboxes(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            populate_transactions_category_filter(
                self.comboBox_filter_category,
                self.db_manager.get_categories_with_icons_by_type(0),
                self.db_manager.get_categories_with_icons_by_type(1),
            )
            populate_transactions_currency_filter(
                self.comboBox_filter_currency,
                self.db_manager.get_all_currencies(),
            )

        except Exception:
            logger.exception("Error updating filter comboboxes")
```

</details>

### ⚙️ Method `update_summary_labels`

```python
def update_summary_labels(self) -> None
```

Update Quick Summary / today and yesterday labels using natural per-currency amounts.

<details>
<summary>Code:</summary>

```python
def update_summary_labels(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            db = self.db_manager
            default_currency_info = db.get_currency_by_code(db.get_default_currency())
            currency_symbol: str = default_currency_info[2] if default_currency_info else "₽"

            income_minor: dict[int, int]
            expense_minor: dict[int, int]
            income_minor, expense_minor = db.get_cumulative_income_expense_minor_by_currency()

            def _currency_sort_key(cid: int) -> str:
                cur = db.get_currency_by_id(cid)
                return cur[0] if cur else f"#{cid}"

            income_lines: list[str] = []
            for cid in sorted(income_minor, key=_currency_sort_key):
                minor = income_minor[cid]
                if minor == 0:
                    continue
                cur = db.get_currency_by_id(cid)
                code = cur[0] if cur else str(cid)
                sym = cur[2] if cur else ""
                major = db.convert_from_minor_units(minor, cid)
                formatted_major = format_amount(f"{major:.2f}")
                income_lines.append(f"{code}: {with_currency(formatted_major, sym)}")
            income_text = (
                "Total Income:\n" + "\n".join(income_lines)
                if income_lines
                else f"Total Income:\n{format_amount_with_currency('0.00', currency_symbol)}"
            )
            self.label_total_income.setText(income_text)

            expense_lines: list[str] = []
            for cid in sorted(expense_minor, key=_currency_sort_key):
                minor = expense_minor[cid]
                if minor == 0:
                    continue
                cur = db.get_currency_by_id(cid)
                code = cur[0] if cur else str(cid)
                sym = cur[2] if cur else ""
                major = db.convert_from_minor_units(minor, cid)
                formatted_major = format_amount(f"{major:.2f}")
                expense_lines.append(f"{code}: {with_currency(formatted_major, sym)}")
            expense_text = (
                "Total Expenses:\n" + "\n".join(expense_lines)
                if expense_lines
                else f"Total Expenses:\n{format_amount_with_currency('0.00', currency_symbol)}"
            )
            self.label_total_expenses.setText(expense_text)

            today: date = datetime.now(UTC).astimezone().date()
            today_str: str = today.strftime("%Y-%m-%d")
            yesterday_str: str = (today - timedelta(days=1)).strftime("%Y-%m-%d")

            def _expense_lines_for_date(target_date: str) -> list[str]:
                expense_minor_by_date = db.get_expense_minor_by_currency_for_date(target_date)

                lines: list[str] = []
                for cid in sorted(expense_minor_by_date, key=_currency_sort_key):
                    minor = expense_minor_by_date[cid]
                    if minor == 0:
                        continue
                    cur = db.get_currency_by_id(cid)
                    code = cur[0] if cur else str(cid)
                    sym = cur[2] if cur else ""
                    major = db.convert_from_minor_units(minor, cid)
                    formatted_major = format_amount(f"{major:.2f}")
                    lines.append(f"{code}: {with_currency(formatted_major, sym)}")
                return lines

            expense_today_lines: list[str] = _expense_lines_for_date(today_str)
            zero_today = format_amount_with_currency("0.00", currency_symbol)
            if expense_today_lines:
                self.label_today_expense.setText("\n".join(expense_today_lines))
            else:
                self.label_today_expense.setText(zero_today)

            expense_yesterday_lines: list[str] = _expense_lines_for_date(yesterday_str)
            if expense_yesterday_lines:
                self.label_yesterday_expense.setText("\n".join(expense_yesterday_lines))
            else:
                self.label_yesterday_expense.setText(format_amount_with_currency("0.00", currency_symbol))

        except Exception:
            logger.exception("Error updating summary labels")
            # Set default values on error
            self.label_total_income.setText(f"Total Income: {format_amount_with_currency('0.00', '₽')}")
            self.label_total_expenses.setText(f"Total Expenses: {format_amount_with_currency('0.00', '₽')}")
            self.label_today_expense.setText(format_amount_with_currency("0.00", "₽"))
            self.label_yesterday_expense.setText(format_amount_with_currency("0.00", "₽"))
```

</details>
