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
  - [⚙️ Method `clear_food_log_date_filter`](#%EF%B8%8F-method-clear_food_log_date_filter)
  - [⚙️ Method `clear_food_log_type_filter`](#%EF%B8%8F-method-clear_food_log_type_filter)
  - [⚙️ Method `closeEvent`](#%EF%B8%8F-method-closeevent)
  - [⚙️ Method `delete_record`](#%EF%B8%8F-method-delete_record)
  - [⚙️ Method `hideEvent`](#%EF%B8%8F-method-hideevent)
  - [⚙️ Method `keyPressEvent`](#%EF%B8%8F-method-keypressevent)
  - [⚙️ Method `nativeEvent`](#%EF%B8%8F-method-nativeevent)
  - [⚙️ Method `on_add_as_text`](#%EF%B8%8F-method-on_add_as_text)
  - [⚙️ Method `on_add_food_item`](#%EF%B8%8F-method-on_add_food_item)
  - [⚙️ Method `on_add_food_log`](#%EF%B8%8F-method-on_add_food_log)
  - [⚙️ Method `on_calorie_thresholds_setup`](#%EF%B8%8F-method-on_calorie_thresholds_setup)
  - [⚙️ Method `on_check_problematic_records`](#%EF%B8%8F-method-on_check_problematic_records)
  - [⚙️ Method `on_clear_food_manual_name`](#%EF%B8%8F-method-on_clear_food_manual_name)
  - [⚙️ Method `on_export_csv`](#%EF%B8%8F-method-on_export_csv)
  - [⚙️ Method `on_export_excel`](#%EF%B8%8F-method-on_export_excel)
  - [⚙️ Method `on_export_food_log_json`](#%EF%B8%8F-method-on_export_food_log_json)
  - [⚙️ Method `on_export_food_stats_excel`](#%EF%B8%8F-method-on_export_food_stats_excel)
  - [⚙️ Method `on_food_add_by_voice`](#%EF%B8%8F-method-on_food_add_by_voice)
  - [⚙️ Method `on_food_add_with_ai`](#%EF%B8%8F-method-on_food_add_with_ai)
  - [⚙️ Method `on_food_analyze_macros`](#%EF%B8%8F-method-on_food_analyze_macros)
  - [⚙️ Method `on_food_item_double_clicked`](#%EF%B8%8F-method-on_food_item_double_clicked)
  - [⚙️ Method `on_food_log_table_cell_clicked`](#%EF%B8%8F-method-on_food_log_table_cell_clicked)
  - [⚙️ Method `on_food_stats_all_time`](#%EF%B8%8F-method-on_food_stats_all_time)
  - [⚙️ Method `on_food_stats_drink`](#%EF%B8%8F-method-on_food_stats_drink)
  - [⚙️ Method `on_food_stats_food_weight`](#%EF%B8%8F-method-on_food_stats_food_weight)
  - [⚙️ Method `on_food_stats_last_month`](#%EF%B8%8F-method-on_food_stats_last_month)
  - [⚙️ Method `on_food_stats_last_week`](#%EF%B8%8F-method-on_food_stats_last_week)
  - [⚙️ Method `on_food_stats_last_year`](#%EF%B8%8F-method-on_food_stats_last_year)
  - [⚙️ Method `on_food_stats_macros_carb`](#%EF%B8%8F-method-on_food_stats_macros_carb)
  - [⚙️ Method `on_food_stats_macros_fat`](#%EF%B8%8F-method-on_food_stats_macros_fat)
  - [⚙️ Method `on_food_stats_macros_protein`](#%EF%B8%8F-method-on_food_stats_macros_protein)
  - [⚙️ Method `on_food_stats_period_changed`](#%EF%B8%8F-method-on_food_stats_period_changed)
  - [⚙️ Method `on_food_stats_update`](#%EF%B8%8F-method-on_food_stats_update)
  - [⚙️ Method `on_import_food_log_json`](#%EF%B8%8F-method-on_import_food_log_json)
  - [⚙️ Method `on_kcal_with_ai`](#%EF%B8%8F-method-on_kcal_with_ai)
  - [⚙️ Method `on_main_food_item_selection_changed`](#%EF%B8%8F-method-on_main_food_item_selection_changed)
  - [⚙️ Method `on_open_photos`](#%EF%B8%8F-method-on_open_photos)
  - [⚙️ Method `on_open_portion_calories_dialog`](#%EF%B8%8F-method-on_open_portion_calories_dialog)
  - [⚙️ Method `on_portion_weight_with_ai_from_calories`](#%EF%B8%8F-method-on_portion_weight_with_ai_from_calories)
  - [⚙️ Method `on_show_all_records_clicked`](#%EF%B8%8F-method-on_show_all_records_clicked)
  - [⚙️ Method `on_show_food_items`](#%EF%B8%8F-method-on_show_food_items)
  - [⚙️ Method `on_show_recipes`](#%EF%B8%8F-method-on_show_recipes)
  - [⚙️ Method `on_translate_with_ai`](#%EF%B8%8F-method-on_translate_with_ai)
  - [⚙️ Method `resizeEvent`](#%EF%B8%8F-method-resizeevent)
  - [⚙️ Method `set_presentation_mode`](#%EF%B8%8F-method-set_presentation_mode)
  - [⚙️ Method `set_today_date`](#%EF%B8%8F-method-set_today_date)
  - [⚙️ Method `showEvent`](#%EF%B8%8F-method-showevent)
  - [⚙️ Method `show_tables`](#%EF%B8%8F-method-show_tables)
  - [⚙️ Method `update_calories_calculation`](#%EF%B8%8F-method-update_calories_calculation)
  - [⚙️ Method `update_filter_comboboxes`](#%EF%B8%8F-method-update_filter_comboboxes)
  - [⚙️ Method `update_food_calories_today`](#%EF%B8%8F-method-update_food_calories_today)
  - [⚙️ Method `update_food_data`](#%EF%B8%8F-method-update_food_data)

</details>

## 🏛️ Class `MainWindow`

```python
class MainWindow(QMainWindow, window.Ui_MainWindow, AppWindowMixin, TableOperations, ChartOperations, DateOperations, AutoSaveOperations, ValidationOperations)
```

Main application window for the food tracking application.

This class implements the main GUI window for the food tracker, providing
functionality to record food items and track food consumption.
It manages database operations for storing and retrieving food data.

Attributes:

- `_SAFE_TABLES` (`frozenset[str]`): Set of table names that can be safely modified,
  containing `food_log`.
- `db_manager` (`database_manager.DatabaseManager | None`): Database
  connection manager. Defaults to `None` until initialized.
- `models` (`dict[str, QAbstractItemModel | None]`): Dictionary of table models keyed
  by table name. All values default to `None` until tables are loaded.
- `table_config` (`dict[str, tuple[QTableView, str, list[str]]]`): Configuration for each
  table, mapping table names to tuples of (table view widget, model key, column headers).
- `food_items_list_model` (`QStandardItemModel | None`): Model for the food items list view.
  Defaults to `None` until initialized.

<details>
<summary>Code:</summary>

```python
class MainWindow(
    QMainWindow,
    window.Ui_MainWindow,
    AppWindowMixin,
    TableOperations,
    ChartOperations,
    DateOperations,
    AutoSaveOperations,
    ValidationOperations,
):

    _SAFE_TABLES: frozenset[str] = frozenset(
        {"food_log"},
    )
    about_app_name = "Food tracker"
    about_description = "Track food intake, calories, macros, and drinks."
    settings_app_id = "food"
    defer_initial_show = True

    def __init__(self, *, hide_on_close: bool = False, presentation_mode: bool = False) -> None:  # noqa: D107
        super().__init__()
        self.presentation_mode = presentation_mode
        self._apply_fluent_window_chrome()
        self.setupUi(self)
        self._macros_analysis_queue: list[str] = []
        self._macros_analysis_done = 0
        self._macros_analysis_failed: list[str] = []
        self._macros_chart_nutrient: Literal["protein", "fat", "carb"] | None = None
        self._food_chart_mode: str = "calories"
        self._food_chart_radios: dict[str, QRadioButton] = {}
        self._food_chart_toolbar: ChartToolbar | None = None
        self._food_metric_combo: QComboBox | None = None
        self._food_heatmap_mode_active: bool = False
        self._food_heatmap_period_label: str = LAST_365_LABEL
        self._food_range_period_label: str = "Months"
        self._macros_open_range_after_queue = False
        self._macros_pending_range: tuple[str, str] | None = None
        self._macros_open_day_after_queue: str | None = None
        self._day_macros_dialog: DayMacrosDialog | None = None
        self._range_macros_dialog: RangeMacrosDialog | None = None
        self.label_macros_status: QLabel | None = None
        self.label_macros_notes: QLabel | None = None
        # Chart shell / status bar may fire during `_setup_ui`; keep these ready first.
        self.db_manager: database_manager.DatabaseManager | None = None
        self._app_config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        self.models: dict[str, QAbstractItemModel | None] = {
            "food_log": None,
            "kcal_per_day": None,
        }
        self._food_log_pagination = ScrollPagination()
        self._food_log_dates_with_totals: set[str] = set()
        self._food_log_date_color_map: dict[str, QColor] = {}
        self._food_day_header_macros_bound = False
        self._food_items_list_delegate_installed = False
        self._food_log_list_status_label: QLabel | None = None
        self._food_log_selection_status_label: QLabel | None = None
        self._food_log_selection_selection_model = None
        initial_count, load_more_count = get_apps_list_limits(self._app_config)
        self.count_food_records_to_show: int = initial_count
        self.food_log_load_more_count: int = load_more_count
        self.name_autocomplete_log_limit: int = initial_count
        self.show_all_food_records: bool = False
        self._setup_ui()
        self._finish_fluent_window_chrome()
        install_food_layout_chrome(self)
        install_food_entry_chrome(self)

        apply_window_icon(self)

        self._init_hide_on_close(hide_on_close=hide_on_close)

        # Initialize core attributes
        self._is_closing = False
        self._ai_screenshot_fab: FoodAiScreenshotFab | None = None
        self._ai_image_drop_zone: ImagePicker | None = None

        # Food items list model
        self.food_items_list_model: QStandardItemModel | None = None

        # Dialog state to prevent multiple dialogs
        self._food_item_dialog_open: bool = False
        self._bothub_state = BothubRequestState()
        self._bg_food_translate_state = BothubRequestState()
        self._bg_food_icons_state = BothubRequestState()
        self._bg_food_translate_timer = QTimer(self)
        self._bg_food_translate_timer.setSingleShot(True)
        self._bg_food_translate_timer.timeout.connect(self._on_background_food_translate_timer)
        self._name_filter_timer = QTimer(self)
        self._name_filter_timer.setSingleShot(True)
        self._name_filter_timer.setInterval(400)
        self._name_filter_timer.timeout.connect(self.apply_filter)

        # Table configuration mapping
        self.table_config: dict[str, tuple[QTableView, str, list[str]]] = {
            "food_log": (
                self.tableView_food_log,
                "food_log",
                [
                    "Name",
                    "Is Drink",
                    "Weight",
                    "kcal/100g",
                    "kcal",
                    "Date",
                    "English Name",
                    "Total per day",
                ],
            ),
            "kcal_per_day": (
                self.tableView_kcal_per_day,
                "kcal_per_day",
                list(_STATS_DAY_HEADERS),
            ),
        }

        # Define colors for different dates (expanded palette)

        # Chart configuration
        self.max_count_points_in_charts = 50

        # Initialize application
        self._init_database()
        self._setup_autocomplete()
        self._connect_signals()
        self._init_food_log_table_delegates()
        self._init_food_items_list()
        self.set_today_date()  # Set current date in dateEdit_food
        self.update_food_data()
        self._setup_window_size_and_position()

        # Initialize food stats date range with earliest date from database
        self._init_food_stats_dates()
        self._install_presentation_mode_ui()

        # Show once after this constructor returns, with columns already sized.
        QTimer.singleShot(0, self._finish_window_initialization)

    def apply_filter(self, *_args: object) -> None:
        """Reload the food log table from the database with the toolbar filters."""
        self._clear_food_log_table_filter()
        self._update_clear_filter_button_visibility()
        refresh_food_log_filter_chips(self)
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return
        self._update_food_log_table()

    def clear_filter(self) -> None:
        """Reset all food log toolbar filters and reload the table."""
        widgets = (
            self.comboBox_filter_type,
            self.lineEdit_filter_name,
            self.checkBox_use_date_filter,
            self.dateEdit_filter_from,
            self.dateEdit_filter_to,
        )
        for widget in widgets:
            widget.blockSignals(True)  # noqa: FBT003

        self.comboBox_filter_type.setCurrentIndex(0)
        self.lineEdit_filter_name.clear()
        self.checkBox_use_date_filter.setChecked(False)

        current_date: QDate = QDateTime.currentDateTime().date()
        self.dateEdit_filter_from.setDate(current_date.addMonths(-1))
        self.dateEdit_filter_to.setDate(current_date)

        for widget in widgets:
            widget.blockSignals(False)  # noqa: FBT003

        self._name_filter_timer.stop()
        self._clear_food_log_table_filter()
        self._update_date_filter_controls_enabled()
        self._update_clear_filter_button_visibility()
        refresh_food_log_filter_chips(self)
        self._update_food_log_table()

    def clear_food_log_date_filter(self) -> None:
        """Clear only the date-range filter chip."""
        self.checkBox_use_date_filter.blockSignals(True)  # noqa: FBT003
        self.checkBox_use_date_filter.setChecked(False)
        self.checkBox_use_date_filter.blockSignals(False)  # noqa: FBT003
        self._update_date_filter_controls_enabled()
        self.apply_filter()

    def clear_food_log_type_filter(self) -> None:
        """Clear only the food/drink type filter chip."""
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
        persist_food_splitter_sizes(self)
        persist_food_stats_splitter_sizes(self)
        self._stop_background_food_translate_timer()

        # Dispose Models
        self._dispose_models()

        # Close DB
        if self.db_manager:
            self.db_manager.close()
            self.db_manager = None

        super().closeEvent(event)

    @requires_database()
    def delete_record(self, table_name: str) -> None:
        """Delete selected row from table using database manager methods.

        Args:

        - `table_name` (`str`): Name of the table to delete from. Must be in `_SAFE_TABLES`.

        Raises:

        - `ValueError`: If table_name is not in `_SAFE_TABLES`.

        """
        if table_name not in self._SAFE_TABLES:
            error_message = f"Illegal table name: {table_name}"
            raise ValueError(error_message)

        record_id = self._get_selected_row_id(table_name)
        if record_id is None:
            message_box.warning(self, "Error", "Select a record to delete")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Use appropriate database manager method
        success = False
        try:
            if table_name == "food_log":
                success = self.db_manager.delete_food_log_record(record_id)
        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to delete record: {e}")
            return

        if success:
            self.update_food_data()
        else:
            message_box.warning(self, "Error", f"Deletion failed in {table_name}")

    def hideEvent(self, event: QHideEvent) -> None:  # noqa: N802
        """Hide the floating AI screenshot control when Food is closed or hidden.

        Minimizing Food keeps the floating button visible so meals can still be
        captured while the tracker is in the background.

        """
        super().hideEvent(event)
        if self.isMinimized():
            return
        fab = self._ai_screenshot_fab
        if fab is not None:
            fab.hide_for_food()

    def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        """Handle key press events for the main window.

        Args:

        - `event` (`QKeyEvent`): The key press event.

        """
        if self._handle_ctrl_c_for_tables(event, [self.tableView_food_log]):
            return

        # Handle Enter key on various widgets to trigger add button
        if event.key() == Qt.Key.Key_Return or event.key() == Qt.Key.Key_Enter:
            focused_widget = QApplication.focusWidget()
            if focused_widget in (
                self.doubleSpinBox_food_calories,
                self.spinBox_food_weight,
                self.checkBox_food_is_drink,
                self.pushButton_food_add,
            ):
                self.pushButton_food_add.click()
                return

        # Handle Delete key on tableView_food_log to trigger delete button

        # Call parent implementation for other key events
        super().keyPressEvent(event)

    def nativeEvent(self, event_type, message) -> tuple[bool, int]:  # noqa: ANN001, N802
        """Drag, resize, and size the client area for the custom caption bar."""
        handled = try_handle_win11_caption_native_event(self, event_type, message)
        if handled is not None:
            return handled
        return cast("tuple[bool, int]", super().nativeEvent(event_type, message))

    def on_add_as_text(self) -> None:
        """Open text input dialog and process entered food items."""
        if not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return
        self._open_text_input_dialog(self.dateEdit_food.date())

    @requires_database()
    def on_add_food_item(self) -> None:
        """Create a new food item via the edit dialog (prefilled from manual food entry form)."""
        name = self.lineEdit_food_manual_name.text().strip()
        if not name:
            message_box.warning(self, "Error", "Enter food name")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            is_drink = self.checkBox_food_is_drink.isChecked()
            weight = float(self.spinBox_food_weight.value())
            calories_value = float(self.doubleSpinBox_food_calories.value())
            # Catalog items: keep 0 for drinks (water); food still treats 0 as empty.
            calories_per_100g = calories_per_100g_for_storage(calories_value, keep_zero=is_drink)

            prefill = database_manager.FoodLogItemByNameRow(
                name=name,
                name_en=None,
                is_drink=is_drink,
                calories_per_100g=calories_per_100g,
                weight=weight if weight > 0 else None,
            )

            dialog = FoodItemDialog(self, prefill, is_create=True)
            if dialog.exec() != QDialog.DialogCode.Accepted:
                return

            data = dialog.get_edited_data()
            if not self.db_manager.add_food_item(
                name=str(data["name"]),
                name_en=data["name_en"],
                is_drink=bool(data["is_drink"]),
                calories_per_100g=data["calories_per_100g"],
                default_portion_weight=data["default_portion_weight"],
                default_portion_calories=data["default_portion_calories"],
            ):
                message_box.warning(self, "Error", "Failed to add food item")
                return

            self.update_food_data()

        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to add food item: {e}")

    @requires_database()
    def on_add_food_log(self) -> None:
        """Insert a new food log record using database manager."""
        # Get values from UI
        food_name = capitalize_first_letter(self.lineEdit_food_manual_name.text())
        weight = self.spinBox_food_weight.value()
        calories = self.doubleSpinBox_food_calories.value()
        food_date = self.dateEdit_food.date().toString("yyyy-MM-dd")
        is_drink = self.checkBox_food_is_drink.isChecked()

        # Validate required fields
        if not food_name:
            message_box.warning(self, "Error", "Enter food name")
            return

        if weight <= 0:
            message_box.warning(self, "Error", "Weight is required")
            self.spinBox_food_weight.setFocus()
            self.spinBox_food_weight.selectAll()
            return

        # Validate the date
        if not self._is_valid_date(food_date):
            message_box.warning(self, "Error", "Invalid date format")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Persist the spinbox value as entered, including 0 kcal (e.g. water).
            calories_per_100g = calories_per_100g_for_storage(calories, keep_zero=True)

            # Reuse an existing English translation for the same food name, if any.
            known_translations = self.db_manager.lookup_existing_name_en_for_names([food_name])
            name_en = known_translations.get(food_name)

            # Use database manager method
            if self.db_manager.add_food_log_record(
                date=food_date,
                calories_per_100g=calories_per_100g,
                name=food_name,
                name_en=name_en,
                weight=weight,
                is_drink=is_drink,
            ):
                # Update UI - only food-related data
                self.update_food_data()

                # Clear form fields after successful addition
                self.lineEdit_food_manual_name.clear()
                self.spinBox_food_weight.setValue(0)
                self.doubleSpinBox_food_calories.setValue(0.0)
                self.checkBox_food_is_drink.setChecked(False)

                # Update button appearance and calories calculation
                self._update_add_button_appearance()
                self.update_calories_calculation()

                # Keep focus on food name field for next entry
                self.lineEdit_food_manual_name.setFocus()
                self._arm_background_food_translate_timer()

            else:
                message_box.warning(self, "Error", "Failed to add food log record")

        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to add food log record: {e}")

    def on_calorie_thresholds_setup(self) -> None:
        """Open the calorie-threshold setup dialog (Commands menu)."""
        self._run_calorie_thresholds_setup()

    def on_check_problematic_records(self) -> None:
        """Filter food log table to show only problematic records."""
        if not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Get problematic records from database
            problematic_records = self.db_manager.get_problematic_food_records()

            if not problematic_records:
                message_box.information(self, "No Issues", "No problematic records found!")
                return

            # Update the food log table with only problematic records
            self._update_food_log_table_with_data(problematic_records)

            missing_weight = sum(1 for row in problematic_records if self._food_log_row_missing_weight(row))
            missing_calories = sum(1 for row in problematic_records if self._food_log_row_missing_calories(row))
            details = [
                f"Found {len(problematic_records)} problematic record(s).",
                f"• Missing or zero weight: {missing_weight}",
                f"• Missing calories (non-drink): {missing_calories}",
            ]
            message_box.information(self, "Problematic Records", "\n".join(details))

        except Exception as e:
            message_box.warning(self, "Error", f"Failed to check problematic records: {e}")

    def on_clear_food_manual_name(self) -> None:
        """Clear the food manual name input field."""
        self.lineEdit_food_manual_name.clear()
        # Reset drink checkbox and button appearance
        self.checkBox_food_is_drink.setChecked(False)
        self._update_add_button_appearance()
        # Move focus back to the cleared field
        self.lineEdit_food_manual_name.setFocus()

    def on_export_csv(self) -> None:
        """Save current food log view as CSV (Excel is also offered)."""
        self._export_food_log_table(prefer="csv")

    def on_export_excel(self) -> None:
        """Save current food log view as Excel (CSV is also offered)."""
        self._export_food_log_table(prefer="xlsx")

    def on_export_food_log_json(self) -> None:
        """Export selected food log rows to transfer JSON (one file per date)."""
        self._export_selected_food_log_json()

    def on_export_food_stats_excel(self) -> None:
        """Export the Daily calories & macros stats table to Excel."""
        self._export_kcal_per_day_table(prefer="xlsx")

    def on_food_add_by_voice(self) -> None:
        """Record speech, transcribe via BotHub, convert to food log TSV, then open preview dialog."""
        self._run_food_add_by_voice()

    @requires_database()
    def on_food_add_with_ai(
        self,
        *,
        initial_image_path: str | None = None,
        initial_image_paths: list[str] | None = None,
    ) -> None:
        """Collect text/images, call BotHub, then open food text dialog with AI result."""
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
            self._open_text_input_dialog(self.dateEdit_food.date())
            return

        self._send_food_log_to_ai(
            source_dialog.get_raw_text(),
            source_dialog.get_images_bytes_and_mime(),
        )

    @requires_database()
    def on_food_analyze_macros(self) -> None:
        """Fill missing/stale day macros for the current week, then open the week report.

        An up-to-date week report is shown from the cache without calling BotHub again.

        """
        if self.db_manager is None or not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return
        if self._bothub_state.worker is not None:
            message_box.warning(self, "Busy", "Wait for the current BotHub request to finish.")
            return
        date_from, date_to = calendar_week_bounds()
        log_dates = self.db_manager.get_dates_with_food_log_between(date_from, date_to)
        if not log_dates:
            message_box.information(
                self,
                "Analyze macros",
                f"No food log days in the current week ({date_from} … {date_to}).",
            )
            return
        targets = days_needing_macros(log_dates, self._food_log_macros_statuses(log_dates))
        if targets:
            self._queue_range_macros_then_show(date_from, date_to, targets)
            return
        self._show_range_macros_dialog(date_from, date_to)

    def on_food_item_double_clicked(self, _index: QModelIndex) -> None:
        """Handle double click on food item in the list view.

        Args:

        - `_index` (`QModelIndex`): Index of the double-clicked item.

        """
        # Prevent multiple dialogs from opening
        if self._food_item_dialog_open:
            return

        food_item = self._get_current_selected_food_item()
        if not food_item:
            return

        # Check if database manager is available and connection is open
        if not self._validate_database_connection():
            logger.warning("Database manager not available or connection not open")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Set dialog open flag
            self._food_item_dialog_open = True

            # Get food item data from food_items table
            food_item_data = self.db_manager.get_food_item_by_name(food_item)

            if food_item_data:
                dialog = FoodItemDialog(self, food_item_data, is_create=False)
            else:
                food_log_data = self.db_manager.get_food_log_item_by_name(food_item)
                if not food_log_data:
                    message_box.warning(
                        self,
                        "Error",
                        f"Food item '{food_item}' not found in database or food log!",
                    )
                    return
                dialog = FoodItemDialog(self, food_log_data, is_create=True)

            result = dialog.exec_()

            # Only process if dialog was accepted (not cancelled)
            if result == QDialog.DialogCode.Accepted:
                if hasattr(dialog, "delete_confirmed") and dialog.delete_confirmed:
                    if not isinstance(food_item_data, database_manager.FoodItemByNameRow):
                        return
                    food_id = food_item_data.id
                    if self.db_manager.delete_food_item(food_id):
                        message_box.information(self, "Success", f"Food item '{food_item}' deleted successfully!")
                        self.update_food_data()
                    else:
                        message_box.warning(self, "Error", f"Failed to delete food item '{food_item}'!")
                else:
                    edited_data = dialog.get_edited_data()
                    if food_item_data:
                        food_id = food_item_data.id
                        if self.db_manager.update_food_item(
                            food_item_id=food_id,
                            name=edited_data["name"],
                            name_en=edited_data["name_en"],
                            is_drink=edited_data["is_drink"],
                            calories_per_100g=edited_data["calories_per_100g"],
                            default_portion_weight=edited_data["default_portion_weight"],
                            default_portion_calories=edited_data["default_portion_calories"],
                        ):
                            message_box.information(
                                self, "Success", f"Food item '{edited_data['name']}' updated successfully!"
                            )
                            self.update_food_data()
                        else:
                            message_box.warning(self, "Error", f"Failed to update food item '{edited_data['name']}'!")
                    elif self.db_manager.add_food_item(
                        name=edited_data["name"],
                        name_en=edited_data["name_en"],
                        is_drink=edited_data["is_drink"],
                        calories_per_100g=edited_data["calories_per_100g"],
                        default_portion_weight=edited_data["default_portion_weight"],
                        default_portion_calories=edited_data["default_portion_calories"],
                    ):
                        message_box.information(
                            self, "Success", f"Food item '{edited_data['name']}' created successfully!"
                        )
                        self.update_food_data()
                    else:
                        message_box.warning(self, "Error", f"Failed to create food item '{edited_data['name']}'!")

            # If result is Rejected (Cancel), do nothing - just close the dialog
            # No need for additional logic here

        except Exception as e:
            logger.exception("Error in food item double clicked")
            message_box.warning(self, "Error", f"Error editing food item: {e}")
        finally:
            # Always reset the dialog open flag
            self._food_item_dialog_open = False

    def on_food_log_table_cell_clicked(self, index: QModelIndex) -> None:
        """Handle food log table cell click and populate form fields with row data."""
        try:
            if not index.isValid() or is_food_day_or_month_header(index):
                return
            source_index, source_model = map_food_log_index_to_source(index)
            if not isinstance(source_model, QStandardItemModel) or not source_index.isValid():
                return

            row = source_index.row()
            row_id = source_model.verticalHeaderItem(row)
            if not row_id:
                return
            name = source_model.item(row, 0).text() if source_model.item(row, 0) else ""
            is_drink_item = source_model.item(row, 1)
            is_drink = parse_is_drink_cell(is_drink_item.data(Qt.ItemDataRole.EditRole)) if is_drink_item else False
            weight_str = source_model.item(row, 2).text() if source_model.item(row, 2) else "0"
            calories_per_100g_str = (
                source_model.item(row, FOOD_LOG_COL_CALORIES).text()
                if source_model.item(row, FOOD_LOG_COL_CALORIES)
                else "0"
            )

            weight = float(weight_str) if weight_str and weight_str != "" else 0
            calories_per_100g = (
                float(calories_per_100g_str) if calories_per_100g_str and calories_per_100g_str != "" else 0
            )

            self.lineEdit_food_manual_name.setText(name)
            self.spinBox_food_weight.setValue(int(weight) if weight > 0 else 0)
            self.checkBox_food_is_drink.setChecked(is_drink)
            self._update_add_button_appearance()
            self.doubleSpinBox_food_calories.setValue(calories_per_100g)
            self.update_calories_calculation()
            self.spinBox_food_weight.setFocus()
            self.spinBox_food_weight.selectAll()

        except Exception:
            logger.exception("Error in food log table cell clicked")

    def on_food_stats_all_time(self) -> None:
        """Set date range to all available data and update chart."""
        if not self.db_manager or not self._validate_database_connection():
            return

        try:
            # Get earliest date from database
            earliest_date_str = self.db_manager.get_earliest_food_log_date()
            if earliest_date_str:
                earliest_date = QDate.fromString(earliest_date_str, "yyyy-MM-dd")
                if QDate.isValid(earliest_date.year(), earliest_date.month(), earliest_date.day()):
                    from_date = earliest_date
                else:
                    from_date = QDate.currentDate().addYears(-10)
            else:
                from_date = QDate.currentDate().addYears(-10)

            self._set_food_stats_date_range(from_date, QDate.currentDate())
        except Exception:
            logger.exception("Error setting all time date range")
            today = QDate.currentDate()
            self._set_food_stats_date_range(today.addYears(-1), today)

    def on_food_stats_drink(self) -> None:
        """Show drinks chart."""
        self._set_food_chart_mode("drinks")

    def on_food_stats_food_weight(self) -> None:
        """Show food weight chart."""
        self._set_food_chart_mode("food_weight")

    def on_food_stats_last_month(self) -> None:
        """Set date range to last month and update chart."""
        today = QDate.currentDate()
        self._set_food_stats_date_range(today.addMonths(-1), today)

    def on_food_stats_last_week(self) -> None:
        """Set date range to last week and update chart."""
        today = QDate.currentDate()
        self._set_food_stats_date_range(today.addDays(-7), today)

    def on_food_stats_last_year(self) -> None:
        """Set date range to last year and update chart."""
        today = QDate.currentDate()
        self._set_food_stats_date_range(today.addYears(-1), today)

    def on_food_stats_macros_carb(self) -> None:
        """Show carbohydrate chart from saved day analyses."""
        self._set_food_chart_mode("carb", backfill=True)

    def on_food_stats_macros_fat(self) -> None:
        """Show fat chart from saved day analyses."""
        self._set_food_chart_mode("fat", backfill=True)

    def on_food_stats_macros_protein(self) -> None:
        """Show protein chart from saved day analyses."""
        self._set_food_chart_mode("protein", backfill=True)

    def on_food_stats_period_changed(self) -> None:
        """Handle period selection change and update chart."""
        self._refresh_food_stats_chart()

    def on_food_stats_update(self) -> None:
        """Refresh the currently shown stats chart and macros table."""
        self._refresh_food_stats_chart()

    def on_import_food_log_json(self) -> None:
        """Pick a transfer JSON file and open the add-food preview dialog."""
        filename, _selected = QFileDialog.getOpenFileName(
            self,
            "Import food log JSON",
            "",
            "Food log JSON (*.json);;All files (*)",
        )
        if not filename:
            return
        self._import_food_log_transfer_file(Path(filename))

    def on_kcal_with_ai(self) -> None:
        """Look up calories, drink flag, mode, and weight via BotHub from the food name."""
        food_name = self.lineEdit_food_manual_name.text().strip()
        if not food_name:
            message_box.warning(self, "Food Name", "Enter a food name first.")
            return

        try:
            prompt_text = build_prompt(self._app_config, "food_kcal_lookup", {"FOOD_NAME": food_name})
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        def on_success(response_text: str) -> None:
            result = parse_kcal_lookup_response(response_text)
            if result is None:
                preview = response_text.strip()[:200]
                message_box.warning(
                    self,
                    "AI Response",
                    "Could not parse BotHub response.\n\nExpected TSV: Calories, Mode, Drink, Weight\n\n"
                    f"Response:\n{preview}",
                )
                return
            self._apply_kcal_lookup_result(result)

        self._start_bothub_worker(prompt_text, on_success)

    def on_main_food_item_selection_changed(self, current: QModelIndex, _previous: QModelIndex) -> None:
        """Handle food item selection change in the list view.

        Args:

        - `current` (`QModelIndex`): Current selected index.
        - `_previous` (`QModelIndex`): Previously selected index.

        """
        if not current.isValid():
            refresh_food_item_state_label(self, None)
            return

        if self.food_items_list_model:
            item = self.food_items_list_model.itemFromIndex(current)
            if item:
                food_name = extract_food_name_from_display(item.text())
                self._process_food_item_selection(food_name)
                refresh_food_item_state_label(self, food_name)

    def on_open_photos(self) -> None:
        """Open `path_photos` from config in the configured image viewer."""
        path_viewer = str(self._app_config.get("path_image_viewer") or "").strip()
        if not path_viewer:
            message_box.warning(
                self,
                "Photos",
                "path_image_viewer is not set in config.json.\n"
                "Set it to the full path of your image viewer executable.",
            )
            return
        viewer_path = Path(path_viewer)
        if not viewer_path.is_file():
            message_box.warning(
                self,
                "Photos",
                f"Image viewer not found:\n{path_viewer}",
            )
            return
        path_photos = str(self._app_config.get("path_photos") or "").strip()
        if not path_photos:
            message_box.warning(self, "Photos", "path_photos is not set in config.json.")
            return
        folder = Path(path_photos)
        if not folder.is_dir():
            message_box.warning(self, "Photos", f"Folder does not exist:\n{folder}")
            return
        try:
            subprocess.Popen([str(viewer_path), str(folder)], shell=False)
        except OSError as exc:
            message_box.warning(self, "Photos", f"Could not open photos:\n{exc}")

    def on_open_portion_calories_dialog(self) -> None:
        """Open portion weight/calories dialog and apply kcal/100g to the add form."""
        food_name = self.lineEdit_food_manual_name.text().strip()
        dialog = PortionCaloriesDialog(
            self,
            food_name=food_name,
            initial_weight=max(1, self.spinBox_food_weight.value() or 100),
            initial_portion_calories=0.0,
            is_drink=self.checkBox_food_is_drink.isChecked(),
            on_ai_weight=self._on_portion_dialog_ai_weight,
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        self.spinBox_food_weight.setValue(dialog.weight_g())
        kcal_per_100g = dialog.calories_per_100g()
        if kcal_per_100g is not None:
            self.doubleSpinBox_food_calories.setValue(kcal_per_100g)
        self.checkBox_food_is_drink.setChecked(dialog.is_drink)
        self.update_calories_calculation()
        self._update_add_button_appearance()

    def on_portion_weight_with_ai_from_calories(self) -> None:
        """Legacy entry: open portion dialog (AI runs inside the dialog)."""
        self.on_open_portion_calories_dialog()

    def on_show_all_records_clicked(self) -> None:
        """Toggle between showing all records and last self.count_food_records_to_show records."""
        self.show_all_food_records = not self.show_all_food_records

        # Update menu action text
        if self.show_all_food_records:
            set_action_text_with_lucide_icon(
                self.action_show_all_records,
                f"📊 Show Last {self.count_food_records_to_show}",
            )
        else:
            set_action_text_with_lucide_icon(self.action_show_all_records, "📊 Show All Records")

        # Refresh the food log table
        self._update_food_log_table()

    @requires_database()
    def on_show_food_items(self) -> None:
        """Open a dialog with the editable food items catalog table."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return
        dialog = FoodItemsDialog(self, self.db_manager)
        dialog.exec()
        if dialog.catalog_changed:
            self.update_food_data()

    @requires_database()
    def on_show_recipes(self, *_args: object, select_recipe_id: int | None = None) -> None:
        """Open the Recipes editor dialog (same UI as the former Recipes tab)."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return
        dialog = RecipesDialog(self, self.db_manager, select_recipe_id=select_recipe_id)
        dialog.recipes_widget.recipes_changed.connect(self._on_recipes_changed)
        dialog.exec()

    @requires_database()
    def on_translate_with_ai(self) -> None:
        """Translate missing food_log name_en values via BotHub from unique Russian names."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        unique_names_limit = self._food_log_translate_names_limit()
        names = self.db_manager.get_unique_food_log_names_missing_name_en(limit=unique_names_limit)
        if not names:
            self._report_food_translate_completion()
            return

        known_translations = self.db_manager.lookup_existing_name_en_for_names(names)
        filled_from_existing = 0
        if known_translations:
            filled_from_existing = self._commit_food_translate_translations(
                known_translations,
                show_completion=False,
            )

        names_for_ai = [name for name in names if name not in known_translations]
        if not names_for_ai:
            prefix = ""
            if filled_from_existing > 0:
                prefix = (
                    f"Filled English names for {filled_from_existing} unique food name(s) "
                    "from existing translations in the database."
                )
            self._report_food_translate_completion(prefix=prefix)
            return

        food_names_text = "\n".join(names_for_ai)
        try:
            prompt_text = build_prompt(
                self._app_config,
                "food_log_translate_names",
                {"FOOD_NAMES": food_names_text},
            )
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        def on_success(response_text: str) -> None:
            self._show_food_translate_preview(
                names_for_ai,
                response_text,
                unique_names_limit=unique_names_limit,
                filled_from_existing=filled_from_existing,
            )

        self._start_bothub_worker(prompt_text, on_success)

    def resizeEvent(self, _event: QResizeEvent) -> None:  # noqa: N802
        """Handle window resize event and adjust table column widths proportionally.

        Args:

        - `_event` (`QResizeEvent`): The resize event.

        """
        # Call parent resize event first
        super().resizeEvent(_event)

        # Adjust food log table column widths based on window size
        self._adjust_food_log_table_columns()

    def set_presentation_mode(self, *, enabled: bool) -> None:
        """Switch between the real food database and a temporary fake one."""
        if enabled == self.presentation_mode:
            return
        if self.db_manager is not None:
            self.db_manager.close()
            self.db_manager = None
        self.presentation_mode = enabled
        self._init_database()
        apply_presentation_window_title(self, enabled=enabled)
        sync_presentation_mode_action(self)
        self.update_food_data()
        self._init_food_stats_dates()

    def set_today_date(self) -> None:
        """Set today's date in the food date edit field."""
        today_qdate = QDate.currentDate()
        self.dateEdit_food.setDate(today_qdate)

    def showEvent(self, event: QShowEvent) -> None:  # noqa: N802
        """Show the floating AI screenshot control with the Food window."""
        super().showEvent(event)
        self._sync_ai_screenshot_fab_from_settings()

    def show_tables(self) -> None:
        """Populate all QTableViews using database manager methods."""
        if not self._validate_database_connection():
            logger.warning("Database connection not available for showing tables")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            self._load_food_log_page(reset=True)
            self._connect_table_selection_signals()
            self._connect_table_auto_save_signals()
            self.update_food_calories_today()
        except Exception as e:
            logger.exception("Error showing tables")
            message_box.warning(self, "Database Error", f"Failed to load tables: {e}")

    def update_calories_calculation(self) -> None:
        """Update the calories calculation label from weight and kcal/100g."""
        weight = self.spinBox_food_weight.value()
        calories = self.doubleSpinBox_food_calories.value()
        if weight > 0 and calories > 0:
            calculated_calories = (weight * calories) / 100
            self.label_food_calories_calc.setText(f"Total: {calculated_calories:.1f} kcal")
        else:
            self.label_food_calories_calc.setText("Total: 0.0 kcal")

    def update_filter_comboboxes(self) -> None:
        """Keep the food-log type combo static (All / Food / Drink)."""

    def update_food_calories_today(self) -> None:
        """Update Today and Yesterday calorie/drink labels."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        if not self._validate_database_connection():
            self._set_food_day_summaries(0.0, 0, 0.0, 0)
            self._update_macros_status_label()
            return

        try:
            yesterday = QDate.currentDate().addDays(-1).toString("yyyy-MM-dd")
            self._set_food_day_summaries(
                self.db_manager.get_food_calories_today(),
                self.db_manager.get_drinks_weight_today(),
                self.db_manager.get_food_calories_on_date(yesterday),
                self.db_manager.get_drinks_weight_on_date(yesterday),
            )
            self._update_macros_status_label()
        except Exception:
            logger.exception("Error getting food calories for today and yesterday")
            self._set_food_day_summaries(0.0, 0, 0.0, 0)
            self._update_macros_status_label()

    def update_food_data(self) -> None:
        """Refresh food-related data only.

        Updates food items lists and calories count.

        """
        if not self._validate_database_connection():
            logger.warning("Database connection not available for update_food_data")
            return

        # Update food items list
        self._update_food_items_list()
        self._update_autocomplete_data()
        self.update_food_calories_today()
        self.show_tables()

    @requires_database()
    def _add_food_item_from_log_record(self, *, include_weight: bool = True) -> None:
        """Add a new food item to food_items table based on selected food log record.

        Args:

        - `include_weight` (`bool`): If `True`, includes the weight from the log record.
          If `False`, sets weight to zero. Defaults to `True`.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Get the selected row data from the table model
            proxy_model = self.models["food_log"]
            if proxy_model is None:
                return

            current_index = self.tableView_food_log.currentIndex()
            if not current_index.isValid() or is_food_day_or_month_header(current_index):
                message_box.warning(self, "Error", "No row selected")
                return

            source_index, source_model = map_food_log_index_to_source(current_index)
            if not isinstance(source_model, QStandardItemModel) or not source_index.isValid():
                return
            row = source_index.row()

            # Get data from the table model directly
            name = source_model.item(row, 0).text() if source_model.item(row, 0) else ""
            is_drink_item = source_model.item(row, 1)
            is_drink_str = is_drink_item.data(Qt.ItemDataRole.EditRole) if is_drink_item else ""
            weight_str = source_model.item(row, 2).text() if source_model.item(row, 2) else "0"
            calories_per_100g_str = source_model.item(row, 3).text() if source_model.item(row, 3) else "0"
            name_en = (
                source_model.item(row, FOOD_LOG_COL_NAME_EN).text()
                if source_model.item(row, FOOD_LOG_COL_NAME_EN)
                else ""
            )

            # Validate food name
            if not name.strip():
                message_box.warning(self, "Error", "Food name cannot be empty")
                return

            # Check if food item already exists
            existing_item = self.db_manager.get_food_item_by_name(name.strip())
            if existing_item:
                message_box.warning(self, "Error", f"Food item '{name.strip()}' already exists in food items table")
                return

            # Parse values
            is_drink = parse_is_drink_cell(is_drink_str)

            # Parse weight
            weight = None
            if include_weight and weight_str.strip():
                try:
                    weight = float(weight_str)
                    if weight <= 0:
                        weight = None
                except (ValueError, TypeError):
                    weight = None

            # Parse calories per 100g (0 is valid for drinks such as water)
            calories_per_100g = None
            if calories_per_100g_str.strip():
                try:
                    calories_per_100g = calories_per_100g_for_storage(
                        float(calories_per_100g_str),
                        keep_zero=is_drink,
                    )
                except (ValueError, TypeError):
                    calories_per_100g = None

            final_calories_per_100g = calories_per_100g
            default_portion_weight = weight if include_weight else None
            default_portion_calories = None

            # Add the food item to database
            success = self.db_manager.add_food_item(
                name=name.strip(),
                name_en=name_en.strip() or None,
                is_drink=is_drink,
                calories_per_100g=final_calories_per_100g,
                default_portion_weight=default_portion_weight,
                default_portion_calories=default_portion_calories,
            )

            if success:
                # Update UI
                self.update_food_data()

                # Show success message with details
                weight_info = f" with weight {weight}g" if include_weight and weight else " without weight"
                calories_info = ""
                if final_calories_per_100g is not None:
                    calories_info += f", {final_calories_per_100g} kcal/100g"
                if default_portion_calories:
                    calories_info += f", {default_portion_calories} kcal/portion"

                message_box.information(
                    self, "Success", f"Food item '{name.strip()}' added successfully{weight_info}{calories_info}!"
                )
            else:
                message_box.warning(self, "Error", "Failed to add food item to database")

        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to add food item: {e}")
            logger.exception("Error adding food item from log record")

    def _adjust_food_log_table_columns(self) -> None:
        """Size food-log columns and keep header sorting enabled."""
        if not hasattr(self, "tableView_food_log") or not self.tableView_food_log.model():
            return
        if not self.tableView_food_log.isVisible():
            return

        apply_food_log_column_visibility(self)
        apply_food_log_table_column_widths(self.tableView_food_log, force=True)
        enable_table_header_sorting(self.tableView_food_log)
        apply_stored_table_header_sort(self.tableView_food_log)
        food_log_header = self.tableView_food_log.horizontalHeader()
        if isinstance(food_log_header, WordWrapHeaderView):
            food_log_header.refresh_wrapped_height()

    def _adjust_kcal_per_day_table_columns(self) -> None:
        """Set column widths for the combined daily calories & macros table."""
        if not hasattr(self, "tableView_kcal_per_day") or not self.tableView_kcal_per_day.model():
            return

        # Date plus vertical header must stay readable at 125% DPI.
        self.tableView_kcal_per_day.verticalHeader().setMinimumWidth(28)
        header = self.tableView_kcal_per_day.horizontalHeader()
        already_interactive = header.count() > 0 and all(
            (column == header.count() - 1 and header.sectionResizeMode(column) == header.ResizeMode.Stretch)
            or header.sectionResizeMode(column) == header.ResizeMode.Interactive
            for column in range(header.count())
        )
        if not already_interactive:
            make_table_columns_resizable(self.tableView_kcal_per_day, stretch_last=True, force_reinit=True)
            self.tableView_kcal_per_day.setColumnWidth(_STATS_DAY_DATE_COLUMN, 90)
            self.tableView_kcal_per_day.setColumnWidth(_STATS_DAY_CALORIES_COLUMN, 64)
            for column in (
                _STATS_DAY_PROTEIN_COLUMN,
                _STATS_DAY_FAT_COLUMN,
                _STATS_DAY_CARB_COLUMN,
                _STATS_DAY_FIBER_COLUMN,
            ):
                self.tableView_kcal_per_day.setColumnWidth(column, 44)
        enable_table_header_sorting(self.tableView_kcal_per_day)
        apply_stored_table_header_sort(self.tableView_kcal_per_day)

    def _after_table_data_changed(
        self,
        table_name: str,
        top_left: QModelIndex,
        bottom_right: QModelIndex,
    ) -> None:
        """Recalculate food-log day totals in the current model only."""
        if table_name != "food_log":
            return
        self._refresh_food_log_calories_after_edit(top_left, bottom_right)

    def _ai_screenshot_fab_should_show(self) -> bool:
        """Return whether the floating screenshot button should be visible now."""
        if self._is_closing or self._ai_screenshot_fab is None:
            return False
        if not load_fab_enabled():
            return False
        if not self.isVisible() or self.isMinimized():
            return False
        return self.tabWidget.currentWidget() is self.tab_food

    def _append_food_log_rows_to_model(self, model: QStandardItemModel, transformed_data: list[list]) -> None:
        """Append transformed food log rows to an existing source model."""
        start_row_idx: int = model.rowCount()
        today = QDateTime.currentDateTime().toString("yyyy-MM-dd")

        id_index = FOOD_LOG_DISPLAY_COLUMN_COUNT
        color_index = FOOD_LOG_DISPLAY_COLUMN_COUNT + 1
        for row_offset, row in enumerate(transformed_data):
            row_idx: int = start_row_idx + row_offset
            row_color: QColor = row[color_index]
            row_id = row[id_index]
            items: list[QStandardItem] = []

            for col_idx, value in enumerate(row[:FOOD_LOG_DISPLAY_COLUMN_COUNT]):
                item = QStandardItem(str(value) if value is not None else "")
                set_day_band(item, row_color)
                _align_food_log_cell(item, col_idx)

                if col_idx in {FOOD_LOG_COL_ROW_KCAL, FOOD_LOG_COL_TOTAL_PER_DAY}:
                    item.setEditable(False)
                if col_idx == FOOD_LOG_COL_DATE and str(value) == today:
                    font = item.font()
                    font.setBold(True)
                    item.setFont(font)

                items.append(item)

            model.appendRow(items)
            model.setVerticalHeaderItem(row_idx, day_band_id_item(row_id, row_color))

    def _apply_background_food_icons_response(
        self,
        response_text: str,
        names_for_ai: list[str],
    ) -> None:
        """Parse silent icon assignments, save them, refresh the list, continue if needed."""
        if not isValid(self) or self._is_closing or self.db_manager is None:
            # Window may already be torn down; never touch statusBar after close.
            return
        assignments = {
            name: icon for name, icon in parse_food_icon_assignments(response_text).items() if name in set(names_for_ai)
        }
        if not assignments:
            self._on_background_food_icons_failed()
            return
        saved = 0
        for name, icon in assignments.items():
            if self.db_manager.update_food_item_icon_lucide_by_name(name, icon):
                saved += 1
        self._clear_background_food_icons_status()
        if saved:
            self._update_food_items_list()
            self._update_autocomplete_data()
        remaining = self.db_manager.get_food_item_names_missing_icon_lucide(limit=1)
        if remaining:
            self._run_background_food_icons()

    def _apply_background_food_translate_response(
        self,
        response_text: str,
        names_for_ai: list[str],
    ) -> None:
        """Parse a silent BotHub response, commit matches, then continue or stop."""
        if not isValid(self) or self._is_closing or self.db_manager is None:
            # Window may already be torn down; never touch statusBar after close.
            return

        translations = filter_food_translate_for_names(
            parse_food_translate_response(response_text),
            names_for_ai,
        )
        if not translations:
            self._on_background_food_translate_failed()
            return

        self._commit_food_translate_translations(translations, show_completion=False)
        self._clear_background_food_translate_status()

        remaining = self.db_manager.count_food_log_rows_missing_name_en()
        if remaining > 0:
            self._arm_background_food_translate_timer()
        else:
            self._stop_background_food_translate_timer()
            self._run_background_food_icons()

    @requires_database()
    def _apply_eaten_fraction_to_selected_food_log(self, fraction: float) -> None:
        """Scale weight and, in portion mode, serving calories on selected rows."""
        if self.db_manager is None:
            return
        record_ids = self._get_selected_row_ids("food_log")
        if not record_ids:
            message_box.warning(self, "Error", "Select one or more food log rows")
            return
        if fraction <= 0 or fraction > 1:
            message_box.warning(self, "Error", "Percent eaten must be between 0 and 100")
            return

        updated = 0
        for record_id in record_ids:
            amounts = self.db_manager.get_food_log_amounts(record_id)
            if amounts is None:
                continue
            weight, _calories_per_100g = amounts
            new_weight = scale_food_log_eaten_weight(weight=weight, fraction=fraction)
            if self.db_manager.update_food_log_weight(
                record_id,
                new_weight,
            ):
                updated += 1

        if updated:
            self.update_food_data()
            return
        message_box.warning(self, "Error", "Failed to update selected food log rows")

    def _apply_food_items_filter(self, text: str) -> None:
        """Hide catalog rows that do not match the search query (preserve list order)."""
        model = self.food_items_list_model
        if model is None:
            return

        selected_name = self._get_current_selected_food_item()
        query = text.strip()
        for row in range(model.rowCount()):
            item = model.item(row)
            if item is None:
                self.listView_food_items.setRowHidden(row, bool(query))
                continue
            name_text = str(item.data(Qt.ItemDataRole.DisplayRole) or item.text())
            local_text = str(item.data(NAME_LOCAL_ROLE) or "").strip()
            matches = (not query) or text_matches_autocomplete(name_text, query)
            if not matches and local_text:
                matches = text_matches_autocomplete(local_text, query)
            self.listView_food_items.setRowHidden(row, bool(query) and not matches)

        if selected_name:
            self._reselect_food_item_by_name(selected_name)

    def _apply_food_log_daily_total_colors(self, model: QStandardItemModel) -> None:
        """Clear legacy Total-per-day fills; day-header chips show threshold bands."""
        model.blockSignals(True)  # noqa: FBT003
        try:
            for row in range(model.rowCount()):
                total_item = model.item(row, FOOD_LOG_COL_TOTAL_PER_DAY)
                if total_item is None:
                    continue
                anchor = model.item(row, 0)
                date_brush = anchor.background() if anchor is not None else QBrush()
                total_item.setBackground(date_brush)
                font = total_item.font()
                font.setBold(False)
                total_item.setFont(font)
        finally:
            model.blockSignals(False)  # noqa: FBT003

    def _apply_food_splitter_sizes(self) -> None:
        """Restore Food-tab splitter widths so the items list is not squeezed."""
        if getattr(self, "_is_closing", False) or not hasattr(self, "splitter_food"):
            return

        total = self.splitter_food.width()
        if total <= 0:
            total = max(self.width(), 1200)

        left = max(self.frame_food_controls.minimumWidth(), 420)
        remaining = max(total - left, 0)
        min_table_width = 400
        middle = max(self.widget_food_middle.minimumWidth(), remaining // 4)
        right = remaining - middle
        if right < min_table_width:
            right = min(min_table_width, remaining // 2)
            middle = remaining - right
        self.splitter_food.setSizes([left, middle, right])

    def _apply_food_stats_splitter_sizes(self) -> None:
        """Give the daily calories table enough width for every visible column."""
        if getattr(self, "_is_closing", False) or not hasattr(self, "splitter_food_stats"):
            return

        total = self.splitter_food_stats.width()
        if total <= 0:
            total = max(self.width(), 1200)
        left = max(self.frame.minimumWidth(), 480)
        self.splitter_food_stats.setSizes([left, max(total - left, 0)])

    def _apply_kcal_lookup_result(self, result: KcalLookupResult) -> None:
        """Fill manual food entry fields from a parsed kcal lookup result."""
        calories_per_100g = calories_from_kcal_lookup(result)
        if calories_per_100g is not None and calories_per_100g > 0:
            self.doubleSpinBox_food_calories.setValue(calories_per_100g)
        self.checkBox_food_is_drink.setChecked(result.is_drink)
        if result.weight_g > 0:
            self.spinBox_food_weight.setValue(result.weight_g)
        self.update_calories_calculation()
        self._update_add_button_appearance()

    def _arm_background_food_translate_timer(self) -> None:
        """Start or restart the 1-minute debounce before another silent translate pass."""
        if not isValid(self) or self._is_closing:
            return
        self._bg_food_translate_timer.start(_BACKGROUND_FOOD_TRANSLATE_INTERVAL_MS)

    def _cancel_day_macros_queue(self) -> None:
        """Stop the macros queue and keep analyses that were already saved."""
        saved = self._macros_analysis_done
        self._macros_analysis_queue = []
        self._macros_open_range_after_queue = False
        self._macros_pending_range = None
        self._macros_open_day_after_queue = None
        self._end_day_macros_toast_pin_chain()
        self._update_macros_analysis_table()
        self._update_macros_status_label()
        self._refresh_food_log_macros_buttons()
        self._refresh_open_day_macros_dialog()
        self._refresh_food_stats_chart()
        if saved:
            text = f"Stopped. Macros saved for {saved} day(s). The rest were left unchanged."
        else:
            text = "Stopped. Macros were left unchanged."
        toast = toast_notification.ToastNotification(text, duration=3000, parent=self)
        toast.present()

    def _clear_background_food_icons_status(self) -> None:
        """Clear the silent food-icon status bar message when it is ours."""
        if not isValid(self):
            return
        status_bar = self.statusBar()
        if is_owned_status_message(status_bar.currentMessage(), _BACKGROUND_FOOD_ICONS_STATUS):
            status_bar.clearMessage()

    def _clear_background_food_translate_status(self) -> None:
        """Clear the silent-translate status bar message when it is ours."""
        if not isValid(self):
            return
        status_bar = self.statusBar()
        if is_owned_status_message(status_bar.currentMessage(), _BACKGROUND_FOOD_TRANSLATE_STATUS):
            status_bar.clearMessage()

    def _clear_day_macros_dialog(self, dialog: DayMacrosDialog) -> None:
        """Drop the open day dialog reference when it closes."""
        if self._day_macros_dialog is dialog:
            self._day_macros_dialog = None

    def _clear_food_log_table_filter(self) -> None:
        """Clear client-side filter on the food log sort proxy.

        `models["food_log"]` may be a `FoodDayHeaderProxy` wrapping the
        `QSortFilterProxyModel`; only the sort proxy has filter APIs.

        """
        proxy = self.models.get("food_log")
        if proxy is None:
            return
        sort_proxy: QAbstractItemModel | None = proxy
        if isinstance(proxy, FoodDayHeaderProxy):
            sort_proxy = proxy.sourceModel()
        if not isinstance(sort_proxy, QSortFilterProxyModel):
            return
        sort_proxy.setFilterRegularExpression(QRegularExpression())
        sort_proxy.setFilterKeyColumn(-1)

    def _clear_range_macros_dialog(self, dialog: RangeMacrosDialog) -> None:
        """Drop the open range dialog reference when it closes."""
        if self._range_macros_dialog is dialog:
            self._range_macros_dialog = None

    def _collect_day_macros_targets(self) -> list[str]:
        """Return dates in the stats From/To range whose macros are missing or stale."""
        if self.db_manager is None or not self._validate_database_connection():
            return []
        date_from = self.dateEdit_food_stats_from.date().toString("yyyy-MM-dd")
        date_to = self.dateEdit_food_stats_to.date().toString("yyyy-MM-dd")
        dates = self.db_manager.get_dates_with_food_log_between(date_from, date_to)
        targets: list[str] = []
        for day in dates:
            analysis = self.db_manager.get_food_day_nutrition_analysis(day)
            current_hash = self.db_manager.get_food_day_input_hash(day)
            status = resolve_day_macros_status(analysis, current_hash)
            if status in {DayMacrosStatus.MISSING, DayMacrosStatus.STALE}:
                targets.append(day)
        return targets

    def _commit_food_translate_translations(
        self,
        translations: dict[str, str],
        *,
        show_completion: bool = True,
        prefix: str = "",
    ) -> int:
        """Write confirmed name → English mappings to food_log.

        Returns:

        - `int`: Number of unique names successfully updated.

        """
        if self.db_manager is None or not translations:
            if show_completion:
                self._report_food_translate_completion(prefix=prefix)
            return 0

        updated_names = 0
        failed_names: list[str] = []

        for name, name_en in translations.items():
            if self.db_manager.update_food_log_name_en_by_name(name, name_en):
                updated_names += 1
            else:
                failed_names.append(name)

        self.update_food_data()

        if show_completion:
            result_parts = []
            if prefix:
                result_parts.append(prefix)
            if updated_names > 0:
                result_parts.append(f"Updated English names for {updated_names} unique food name(s).")
            max_names_in_message = 8
            if failed_names:
                preview = ", ".join(failed_names[:max_names_in_message])
                suffix = "…" if len(failed_names) > max_names_in_message else ""
                result_parts.append(f"Database update failed ({len(failed_names)}): {preview}{suffix}")
            if updated_names == 0 and not failed_names and not prefix:
                result_parts.append("No records were updated.")
            self._report_food_translate_completion(prefix="\n\n".join(result_parts) if result_parts else "")

        return updated_names

    def _connect_food_log_selection_signal(self) -> None:
        """Connect food-log table selection to the status-bar summary (after model reload)."""
        selection_model = self.tableView_food_log.selectionModel()
        if selection_model is None:
            return
        old_selection_model = self._food_log_selection_selection_model
        if old_selection_model is not None:
            with contextlib.suppress(TypeError, RuntimeError):
                old_selection_model.selectionChanged.disconnect(self._update_food_log_selection_status)
        selection_model.selectionChanged.connect(self._update_food_log_selection_status)
        self._food_log_selection_selection_model = selection_model
        self._update_food_log_selection_status()

    def _connect_signals(self) -> None:
        """Wire Qt widgets to their Python slots.

        Connects all UI elements to their respective handler methods, including:

        - Button click events for adding and deleting records
        - Auto-save signals for table data changes

        """
        self.action_refresh.triggered.connect(self.update_food_data)
        self._connect_exit_about_actions()

        # Window resize event is handled by overriding resizeEvent method

        # Connect tab widget signal for updating stats when switching to food stats tab
        self.tabWidget.currentChanged.connect(self._on_tab_changed)

        # Add buttons
        self.pushButton_food_add.clicked.connect(self.on_add_food_log)
        self.pushButton_food_add_with_ai.clicked.connect(self.on_food_add_with_ai)
        self.pushButton_food_add_by_voice.clicked.connect(self.on_food_add_by_voice)
        self.pushButton_food_analyze_macros.clicked.connect(self.on_food_analyze_macros)
        max_image_side = get_max_image_side(self._app_config)
        self._ai_image_drop_zone = ImagePicker(
            mode=ImagePickerMode.COMPACT,
            on_paths=self._on_food_add_with_ai_paths_dropped,
            on_double_click=self.pushButton_food_add_with_ai.click,
            extra_drop_targets=[self.pushButton_food_add_with_ai],
            accept_path=_is_food_ai_drop_path,
            hint_text="Drop images or food-log JSON here",
            max_image_side=max_image_side,
        )
        self.verticalLayout_2.insertWidget(1, self._ai_image_drop_zone)
        ensure_fab_enabled_setting()
        self._ai_screenshot_fab = FoodAiScreenshotFab(
            self._on_ai_screenshot_fab_clicked,
            on_enabled_changed=self._on_ai_screenshot_fab_enabled_changed,
        )
        self.pushButton_kcal_with_ai.clicked.connect(self.on_kcal_with_ai)
        self.action_add_food_item.triggered.connect(self.on_add_food_item)
        self.action_show_food_items.triggered.connect(self.on_show_food_items)
        self.action_show_recipes.triggered.connect(self.on_show_recipes)
        self.action_translate_with_ai.triggered.connect(self.on_translate_with_ai)
        self.action_add_as_text.triggered.connect(self.on_add_as_text)
        self.action_show_all_records.triggered.connect(self.on_show_all_records_clicked)
        self.action_check.triggered.connect(self.on_check_problematic_records)

        # Add context menu for kcal AI button (additional commands)
        self.pushButton_kcal_with_ai.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.pushButton_kcal_with_ai.customContextMenuRequested.connect(self._show_kcal_with_ai_context_menu)

        install_line_edit_search_chrome(
            self.lineEdit_food_manual_name,
            leading_icon="utensils",
            clear_tooltip="Clear food name input",
            on_clear=self.on_clear_food_manual_name,
        )

        self.pushButton_portion_calories.clicked.connect(self.on_open_portion_calories_dialog)
        self.spinBox_food_weight.valueChanged.connect(self.update_calories_calculation)
        self.doubleSpinBox_food_calories.valueChanged.connect(self.update_calories_calculation)

        # Food stats presets / period / refresh are wired by `_install_food_chart_shell`.
        # Keep legacy chart-type buttons only if they still exist (hidden by the shell).
        for attr, handler in (
            ("pushButton_food_stats_food_weight", self.on_food_stats_food_weight),
            ("pushButton_food_stats_drink", self.on_food_stats_drink),
            ("pushButton_food_stats_macros_protein", self.on_food_stats_macros_protein),
            ("pushButton_food_stats_macros_fat", self.on_food_stats_macros_fat),
            ("pushButton_food_stats_macros_carb", self.on_food_stats_macros_carb),
        ):
            button = getattr(self, attr, None)
            if button is not None:
                button.clicked.connect(handler)

        catalog_search = getattr(self, "lineEdit_food_items_search", None)
        if isinstance(catalog_search, QLineEdit):
            catalog_search.textChanged.connect(self._filter_food_items)

        # Connect drink checkbox for button appearance update
        self.checkBox_food_is_drink.toggled.connect(self._update_add_button_appearance)

        self.pushButton_clear_filter.clicked.connect(self.clear_filter)
        self.comboBox_filter_type.currentIndexChanged.connect(self.apply_filter)
        install_line_edit_search_chrome(self.lineEdit_filter_name, clear_tooltip="Clear filter")
        self.lineEdit_filter_name.textChanged.connect(self._schedule_name_filter)
        self.dateEdit_filter_from.dateChanged.connect(self.apply_filter)
        self.dateEdit_filter_to.dateChanged.connect(self.apply_filter)
        self.checkBox_use_date_filter.toggled.connect(self._on_use_date_filter_toggled)

    def _connect_table_selection_signals(self) -> None:
        """Connect selection change signals for all tables."""
        selection_model = self.listView_food_items.selectionModel()
        if selection_model:
            selection_model.currentChanged.connect(self.on_main_food_item_selection_changed)

        self.listView_food_items.doubleClicked.connect(self.on_food_item_double_clicked)

        # Connect food log table cell click
        self.tableView_food_log.clicked.connect(self.on_food_log_table_cell_clicked)

        # Add context menu for food log table
        self.tableView_food_log.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.tableView_food_log.customContextMenuRequested.connect(self._show_food_log_context_menu)

        # Load more food log rows when scrolling near the bottom
        self.tableView_food_log.verticalScrollBar().valueChanged.connect(self._on_food_log_scroll)
        self._connect_food_log_selection_signal()

    @requires_database()
    def _correct_food_input_line(self, line: str) -> str | None:
        """Ask user to correct one unparseable input line (UI responsibility)."""
        corrected_line, ok = QInputDialog.getText(
            self,
            "Correct Line",
            f"Unable to parse line: '{line}'\nPlease correct it or leave empty to skip:",
            text=line,
        )
        if ok and corrected_line.strip():
            return corrected_line
        return None

    def _create_colored_food_log_table_model(
        self,
        data: list[list],
        headers: list[str],
        _id_column: int = FOOD_LOG_DISPLAY_COLUMN_COUNT,
    ) -> QSortFilterProxyModel:
        """Return a proxy model filled with colored food_log data.

        Args:

        - `data` (`list[list]`): The table data with color information.
        - `headers` (`list[str]`): Column header names.
        - `_id_column` (`int`): Index of the ID column after display cells.

        Returns:

        - `QSortFilterProxyModel`: A filterable and sortable model with colored data.

        """
        model = QStandardItemModel()
        model.setHorizontalHeaderLabels(headers)
        id_index = FOOD_LOG_DISPLAY_COLUMN_COUNT
        color_index = FOOD_LOG_DISPLAY_COLUMN_COUNT + 1

        for row_idx, row in enumerate(data):
            row_color = row[color_index]
            row_id = row[id_index]

            items = []
            for col_idx, value in enumerate(row[:FOOD_LOG_DISPLAY_COLUMN_COUNT]):
                item = QStandardItem(str(value) if value is not None else "")
                set_day_band(item, row_color)
                _align_food_log_cell(item, col_idx)

                if col_idx in {FOOD_LOG_COL_ROW_KCAL, FOOD_LOG_COL_TOTAL_PER_DAY}:
                    item.setEditable(False)

                today = QDateTime.currentDateTime().toString("yyyy-MM-dd")
                if col_idx == FOOD_LOG_COL_DATE and str(value) == today:
                    font = item.font()
                    font.setBold(True)
                    item.setFont(font)

                items.append(item)

            model.appendRow(items)

            # Set the ID in vertical header
            model.setVerticalHeaderItem(row_idx, day_band_id_item(row_id, row_color))

        proxy = RecordIdSortProxyModel()
        proxy.setSourceModel(model)
        return proxy

    def _create_colored_kcal_per_day_table_model(
        self,
        data: list[list],
        headers: list[str],
        *,
        calorie_values: list[float | None] | None = None,
        macro_tones: list[tuple[MacroTone, MacroTone, MacroTone, MacroTone, MacroTone] | None] | None = None,
    ) -> QSortFilterProxyModel:
        """Return a proxy model for the combined daily calories & macros table.

        Args:

        - `data` (`list[list]`): Display cell values per row.
        - `headers` (`list[str]`): Column header names.
        - `calorie_values` (`list[float | None] | None`): Numeric daily totals for
          coloring the Calories column. Defaults to `None`.
        - `macro_tones` (`list[tuple[MacroTone, MacroTone, MacroTone, MacroTone, MacroTone] | None] | None`):
          P/F/C/fiber/kcal tones for cell backgrounds. Defaults to `None`.

        Returns:

        - `QSortFilterProxyModel`: A filterable and sortable model with colored data.

        """
        model = QStandardItemModel()
        model.setHorizontalHeaderLabels(headers)
        thresholds = calorie_thresholds_from_config(self._app_config)

        for row_idx, row in enumerate(data):
            items: list[QStandardItem] = []
            calories_value = None
            if calorie_values is not None and row_idx < len(calorie_values):
                calories_value = calorie_values[row_idx]
            tones = None
            if macro_tones is not None and row_idx < len(macro_tones):
                tones = macro_tones[row_idx]

            for col_idx, value in enumerate(row):
                item = QStandardItem(str(value) if value is not None else "")
                item.setEditable(False)
                if col_idx == _STATS_DAY_CALORIES_COLUMN and calories_value is not None:
                    set_readable_cell_fill(item, QColor(*calorie_band_rgb(calories_value, thresholds)))
                elif tones is not None and col_idx in {
                    _STATS_DAY_PROTEIN_COLUMN,
                    _STATS_DAY_FAT_COLUMN,
                    _STATS_DAY_CARB_COLUMN,
                    _STATS_DAY_FIBER_COLUMN,
                    _STATS_DAY_KCAL_COLUMN,
                }:
                    tone_index = col_idx - _STATS_DAY_PROTEIN_COLUMN
                    rgb = macro_tone_rgb(tones[tone_index])
                    if rgb is not None:
                        set_readable_cell_fill(item, QColor(*rgb))
                items.append(item)

            model.appendRow(items)

        proxy = QSortFilterProxyModel()
        proxy.setSourceModel(model)
        return proxy

    def _create_table_model(
        self,
        data: list[list[str]],
        headers: list[str],
        id_column: int = 0,
    ) -> QSortFilterProxyModel:
        """Return a proxy model filled with `data`.

        Args:

        - `data` (`list[list[str]]`): The table data as a list of rows.
        - `headers` (`list[str]`): Column header names.
        - `id_column` (`int`): Index of the ID column. Defaults to `0`.

        Returns:

        - `QSortFilterProxyModel`: A filterable and sortable model with the data.

        """
        return create_table_proxy_model(data, headers, id_column=id_column)

    def _current_food_chart_mode(self) -> str:
        """Return the checked Chart radio key, or the last known mode."""
        for key, radio in self._food_chart_radios.items():
            if radio.isChecked():
                return key
        return self._food_chart_mode

    def _day_macros_prompt_vars(self, *, date: str, day_menu: str) -> dict[str, str]:
        thresholds = calorie_thresholds_from_config(self._app_config)
        return {
            "DATE": date,
            "DAY_MENU": day_menu,
            "LOCAL_LANGUAGE": get_apps_local_language_display_name(self._app_config),
            "KCAL_LOW": f"{thresholds.low:g}",
            "KCAL_MEDIUM_LOW": f"{thresholds.medium_low:g}",
            "KCAL_MEDIUM_HIGH": f"{thresholds.medium_high:g}",
        }

    def _delete_day_macros_analysis(self, day: str) -> None:
        if self.db_manager is None:
            return
        if not self.db_manager.delete_food_day_nutrition_analysis(day):
            message_box.warning(self, "Day macros", f"Failed to delete analysis for {day}.")
            return
        self._update_macros_analysis_table()
        self._update_macros_status_label()
        self._refresh_food_log_macros_buttons()
        self._refresh_open_day_macros_dialog()
        self._refresh_food_stats_chart()

    def _delete_range_macros_analysis(self, date_from: str, date_to: str) -> None:
        if self.db_manager is None:
            return
        if not self.db_manager.delete_food_range_nutrition_analysis(date_from, date_to):
            message_box.warning(self, "Period macros", "Failed to delete period analysis.")
            return
        self._refresh_open_range_macros_dialog()

    @requires_database()
    def _delete_selected_food_log_rows(self, record_ids: list[int]) -> None:
        """Delete multiple selected rows from food log table.

        Args:

        - `record_ids` (`list[int]`): Database IDs of food log rows to delete.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        if not record_ids:
            message_box.warning(self, "Error", "No valid rows to delete")
            return

        # Confirm deletion
        reply = message_box.question(
            self,
            "Confirm Deletion",
            f"Are you sure you want to delete {len(record_ids)} selected row(s)?",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )

        if reply != QMessageBox.StandardButton.Yes:
            return

        # Delete all selected rows
        success_count = 0
        failed_count = 0

        for row_id in record_ids:
            try:
                if self.db_manager.delete_food_log_record(row_id):
                    success_count += 1
                else:
                    failed_count += 1
            except Exception:
                logger.exception("Error deleting row %s", row_id)
                failed_count += 1

        # Show result message
        if failed_count == 0:
            message_box.information(self, "Success", f"Successfully deleted {success_count} row(s)")
        else:
            message_box.warning(
                self,
                "Partial Success",
                f"Deleted {success_count} row(s), failed to delete {failed_count} row(s)",
            )

        # Update UI
        self.update_food_data()

    def _dispose_ai_screenshot_fab(self) -> None:
        """Tear down the floating Add-with-AI screenshot control."""
        fab = self._ai_screenshot_fab
        self._ai_screenshot_fab = None
        if fab is None:
            return
        fab.hide_for_food()
        fab.close()
        fab.deleteLater()

    def _dispose_models(self) -> None:
        """Detach all models from QTableView and delete them."""
        for key, model in self.models.items():
            if key in self.table_config:
                view = self.table_config[key][0]
                view.setModel(None)
            if model is not None:
                model.deleteLater()
            self.models[key] = None

        # food items list-view
        self.listView_food_items.setModel(None)
        if self.food_items_list_model is not None:
            self.food_items_list_model.deleteLater()
        self.food_items_list_model = None

        # Dispose autocomplete completer
        if hasattr(self, "food_completer") and self.food_completer is not None:
            self.food_completer.deleteLater()
            self.food_completer = None

        if hasattr(self, "food_completer_proxy") and self.food_completer_proxy is not None:
            self.food_completer_proxy.deleteLater()
            self.food_completer_proxy = None

        if hasattr(self, "food_completer_source_model") and self.food_completer_source_model is not None:
            self.food_completer_source_model.deleteLater()
            self.food_completer_source_model = None

    def _draw_food_compare_chart(self, mode: Literal["compare_last", "compare_same"]) -> None:
        """Plot cumulative food metric by day of month (last months or same month across years)."""
        if self.db_manager is None or not self._validate_database_connection():
            return
        metric = self._food_compare_metric_key()
        title_name, unit = _FOOD_METRIC_UNITS.get(metric, ("Value", ""))
        daily = self._food_daily_points_for_metric(metric)
        toolbar = self._food_chart_toolbar
        months_count = toolbar.count_value() if toolbar is not None else 12
        today = datetime.now(UTC).astimezone()
        series_list: list[list[tuple[int, float]]] = []
        labels: list[str] = []
        colors: list[str] = []
        max_days = 1

        if mode == "compare_last":
            for index in range(months_count):
                month_date = today.replace(day=1, hour=0, minute=0, second=0, microsecond=0)
                for _ in range(index):
                    if month_date.month == 1:
                        month_date = month_date.replace(year=month_date.year - 1, month=12)
                    else:
                        month_date = month_date.replace(month=month_date.month - 1)
                days_in_month = calendar.monthrange(month_date.year, month_date.month)[1]
                if index == 0:
                    max_days = max(max_days, min(today.day, days_in_month))
                    month_end = today
                    extend_day = min(today.day, days_in_month)
                else:
                    max_days = max(max_days, days_in_month)
                    month_end = month_date.replace(
                        day=days_in_month,
                        hour=23,
                        minute=59,
                        second=59,
                        microsecond=999999,
                    )
                    extend_day = days_in_month
                date_from = month_date.strftime("%Y-%m-%d")
                date_to = month_end.strftime("%Y-%m-%d")
                month_points = self._food_points_in_range(daily, date_from, date_to)
                series_list.append(
                    self._food_cumulative_by_day_of_month(month_points, extend_to_day=extend_day),
                )
                label = month_date.strftime("%B %Y")
                labels.append(f"{label} (Current)" if index == 0 else label)
                colors.append(chart_series_color(index))
        else:
            month_number = toolbar.month_number() if toolbar is not None else today.month
            years_count = months_count
            max_days = calendar.monthrange(today.year, month_number)[1]
            for index in range(years_count):
                year = today.year - index
                days_in_month = calendar.monthrange(year, month_number)[1]
                max_days = max(max_days, days_in_month)
                start = date(year, month_number, 1)
                end = date(year, month_number, days_in_month)
                if year == today.year and month_number == today.month:
                    end = today.date()
                    extend_day = today.day
                else:
                    extend_day = days_in_month
                month_points = self._food_points_in_range(daily, start.isoformat(), end.isoformat())
                series_list.append(
                    self._food_cumulative_by_day_of_month(month_points, extend_to_day=extend_day),
                )
                label = f"{calendar.month_name[month_number]} {year}"
                labels.append(f"{label} (Current)" if index == 0 else label)
                colors.append(chart_series_color(index))

        layout = self.verticalLayout_food_stats_content
        self._clear_layout(layout, close_matplotlib_figures=True)
        if all(len(series) == 0 for series in series_list):
            self._show_no_data_label(layout, "No data for the selected period")
            return

        if mode == "compare_last":
            compare_title = f"{title_name} (Last {months_count} months comparison)"
        else:
            month_num = toolbar.month_number() if toolbar is not None else today.month
            compare_title = f"{title_name} ({calendar.month_name[month_num]} comparison — last {months_count} years)"
        fig = themed_figure(figsize=(12, 6), dpi=100)
        canvas = create_chart_canvas(fig)
        ax = fig.add_subplot(111)
        current: tuple[list[int], list[float], str, str] | None = None
        for index, (series, color, label) in enumerate(zip(series_list, colors, labels, strict=False)):
            if not series:
                continue
            xs = [point[0] for point in series]
            ys = [point[1] for point in series]
            if index == 0:
                current = (xs, ys, color, label)
                continue
            ax.plot(
                xs,
                ys,
                color=color,
                linestyle="--",
                linewidth=CHART_LINEWIDTH,
                alpha=0.55,
                label=label,
                marker="o" if len(xs) <= _FOOD_COMPARE_MARKER_MAX_POINTS else None,
                markersize=CHART_MARKERSIZE,
            )
        if current is not None:
            xs, ys, color, label = current
            ax.plot(
                xs,
                ys,
                color=color,
                linestyle="-",
                linewidth=CHART_LINEWIDTH_EMPHASIS,
                alpha=0.95,
                label=label,
                marker="o" if len(xs) <= _FOOD_COMPARE_MARKER_MAX_POINTS else None,
                markersize=CHART_MARKERSIZE,
            )
            if xs and ys:
                value_str = f"{ys[-1]:.1f}".rstrip("0").rstrip(".")
                month_year = label.replace(" (Current)", "")
                ax.annotate(
                    f"{month_year}: {value_str}",
                    (xs[-1], ys[-1]),
                    textcoords="offset points",
                    xytext=(0, 10),
                    ha="center",
                    **chart_annotation_style(),
                )
        y_label = f"Cumulative {title_name} ({unit})" if unit else f"Cumulative {title_name}"
        ax.set_title(compare_title, fontsize=CHART_TITLE_FONTSIZE)
        ax.set_xlabel("Day of Month", fontsize=CHART_LABEL_FONTSIZE)
        ax.set_ylabel(y_label, fontsize=CHART_LABEL_FONTSIZE)
        ax.set_xlim(1, max(max_days, 1))
        ax.legend(fontsize=CHART_LEGEND_FONTSIZE, loc="best")
        style_axes(ax)
        finish_chart_layout(fig)
        layout.addWidget(canvas, stretch=1)

    def _end_day_macros_toast_pin_chain(self) -> None:
        """Stop carrying collapse state across macros toasts after the queue ends."""
        self._bothub_state.toast_pin_chain = False
        self._bothub_state.toast_pinned = None

    def _export_food_log_table(self, *, prefer: Literal["csv", "xlsx"]) -> None:
        """Export the food log source model as CSV or Excel."""
        proxy = self.models.get("food_log")
        model = ultimate_food_log_source(proxy)
        export_table_via_dialog(self, model, prefer=prefer, sheet_name="Food log")

    def _export_kcal_per_day_table(self, *, prefer: Literal["csv", "xlsx"] = "xlsx") -> None:
        """Export visible Daily calories & macros columns (Notes omitted)."""
        proxy = self.models.get("kcal_per_day")
        if proxy is None or proxy.rowCount() == 0:
            message_box.information(self, "Export", "Stats table is empty. Click Update first.")
            return
        source = proxy.sourceModel()
        if not isinstance(source, QStandardItemModel):
            message_box.warning(self, "Export", "Stats table model is not available.")
            return
        export_model = QStandardItemModel()
        visible_headers = [
            source.headerData(column, Qt.Orientation.Horizontal) or ""
            for column in range(source.columnCount())
            if column != _STATS_DAY_NOTES_COLUMN
        ]
        export_model.setHorizontalHeaderLabels([str(header) for header in visible_headers])
        for row in range(source.rowCount()):
            items: list[QStandardItem] = []
            for column in range(source.columnCount()):
                if column == _STATS_DAY_NOTES_COLUMN:
                    continue
                cell = source.item(row, column)
                items.append(QStandardItem(cell.text() if cell is not None else ""))
            export_model.appendRow(items)
        export_table_via_dialog(
            self,
            export_model,
            prefer=prefer,
            title="Export stats table",
            sheet_name="Daily calories macros",
        )

    def _export_selected_food_log_json(self) -> None:
        """Review selected rows in the food table dialog, then write transfer JSON."""
        if self.db_manager is None or not self._validate_database_connection():
            message_box.warning(self, "Export", "Database connection not available.")
            return
        record_ids = self._get_selected_row_ids("food_log")
        if not record_ids:
            message_box.information(self, "Export", "Select one or more food log rows to export.")
            return
        rows = self.db_manager.get_food_log_records_by_ids(record_ids)
        source_items = []
        for row in rows:
            item = build_transfer_item_from_log_row(
                date=str(row[1] or ""),
                name=str(row[4] or ""),
                name_en=str(row[5]).strip() if row[5] else None,
                weight=parse_food_log_number(row[2]),
                calories_per_100g=parse_food_log_number(row[3]),
                is_drink=bool(row[6] == 1),
            )
            if item is not None:
                source_items.append(item)
        if not source_items:
            message_box.warning(self, "Export", "Selected rows have no exportable calorie data.")
            return

        by_date = group_items_by_date(source_items)
        default_day = min(by_date)
        default_date = QDate.fromString(default_day, "yyyy-MM-dd")
        if default_date.isNull():
            default_date = self.dateEdit_food.date()
        name_en_by_name = name_en_lookup(source_items)
        dialog = FoodTableDialog(
            self,
            title="Export Food Log",
            description=(
                "Review items before export. Change weights, calories, or add rows as needed, "
                "then OK to choose where to save the JSON file(s)."
            ),
            default_date=default_date,
            initial_text=items_to_tsv(source_items),
            db_manager=self.db_manager,
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        export_date = dialog.get_date() or default_day
        items = parsed_items_to_transfer(
            dialog.get_items(),
            default_date=export_date,
            name_en_by_name=name_en_by_name,
        )
        if not items:
            message_box.warning(self, "Export", "No valid items to export.")
            return
        self._write_food_log_transfer_json(items)

    def _fetch_food_log_rows(self, limit: int | None, offset: int) -> list[list[Any]]:
        """Return food log rows for the current toolbar filters (or the full recent page)."""
        if self.db_manager is None:
            return []
        filter_params = self._get_food_log_filter_params()
        if filter_params is not None:
            return self.db_manager.get_filtered_food_log_records(**filter_params, limit=limit, offset=offset)
        if limit is None:
            return self.db_manager.get_all_food_log_records()
        return self.db_manager.get_recent_food_log_records(limit, offset)

    def _fill_selected_day_macros(self, days: list[str]) -> None:
        """Analyze selected days that have no report or whose report is stale."""
        targets = days_needing_macros(days, self._food_log_macros_statuses(days))
        if not targets:
            message_box.information(self, "Macros", "Selected days already have up-to-date macros.")
            return
        self._start_day_macros_queue(targets)

    def _filter_food_items(self, text: str = "") -> None:
        """Filter the food items catalog from the items search field."""
        query = text.strip()
        if not query:
            search = getattr(self, "lineEdit_food_items_search", None)
            if isinstance(search, QLineEdit):
                query = search.text().strip()
        if not query.strip():
            self._show_all_food_items()
            return
        self._apply_food_items_filter(query)

    def _filter_food_log_by_column(self, column: int, value: str) -> None:
        """Apply a toolbar filter from a context-menu cell value."""
        text = value.strip()
        if not text:
            return
        widgets = (
            self.comboBox_filter_type,
            self.lineEdit_filter_name,
            self.checkBox_use_date_filter,
            self.dateEdit_filter_from,
            self.dateEdit_filter_to,
        )
        for widget in widgets:
            widget.blockSignals(True)  # noqa: FBT003
        try:
            if column == 0:
                self.lineEdit_filter_name.setText(text)
            elif column == FOOD_LOG_COL_DATE:
                parsed_date = QDate.fromString(text[:10], "yyyy-MM-dd")
                if parsed_date.year() < 1:
                    return
                self.dateEdit_filter_from.setDate(parsed_date)
                self.dateEdit_filter_to.setDate(parsed_date)
                self.checkBox_use_date_filter.setChecked(True)
                self._update_date_filter_controls_enabled()
            else:
                return
        finally:
            for widget in widgets:
                widget.blockSignals(False)  # noqa: FBT003
        self.apply_filter()

    def _finish_window_initialization(self) -> None:
        """Show the window only after the food-log columns match the final size."""
        if self._is_closing:
            return
        self._prepare_layout_before_first_show(
            self._apply_food_splitter_sizes,
            self._adjust_food_log_table_columns,
        )
        if self._is_closing:
            return
        self._show_placed_window()
        self.raise_()
        self.activateWindow()
        # Silent translate of missing food_log name_en values (status bar only).
        QTimer.singleShot(300, self._run_background_food_translate)
        # Prompt for calorie bands when the user has not confirmed them yet.
        QTimer.singleShot(0, self._prompt_calorie_thresholds_setup_if_needed)
        # The stats chart is already scheduled by _init_food_stats_dates once the date
        # range is known; scheduling it again here would rebuild it twice on startup.

    def _food_compare_metric_key(self) -> str:
        combo = self._food_metric_combo
        if combo is None:
            return "calories"
        data = combo.currentData()
        return data if isinstance(data, str) else "calories"

    def _food_cumulative_by_day_of_month(
        self,
        points: list[tuple[str, float]],
        *,
        extend_to_day: int | None = None,
    ) -> list[tuple[int, float]]:
        """Build a running total keyed by day-of-month."""
        if not points:
            return []
        cumulative = 0.0
        series: list[tuple[int, float]] = []
        for date_str, value in sorted(points, key=lambda item: item[0]):
            try:
                day = datetime.fromisoformat(date_str[:10]).replace(tzinfo=UTC).day
            except (ValueError, TypeError):
                continue
            cumulative += value
            series.append((day, cumulative))
        if series and extend_to_day is not None:
            last_day, last_value = series[-1]
            if last_day < extend_to_day:
                series.append((extend_to_day, last_value))
        return series

    def _food_daily_points_for_metric(self, metric: str) -> list[tuple[str, float]]:
        """Load daily `(yyyy-MM-dd, value)` rows for a compare metric."""
        if self.db_manager is None or not self._validate_database_connection():
            return []
        points: list[tuple[str, float]] = []
        if metric == "calories":
            for row in self.db_manager.get_calories_per_day():
                day = str(row[0] or "")[:10]
                if not day:
                    continue
                with contextlib.suppress(ValueError, TypeError):
                    points.append((day, float(row[1] or 0.0)))
        elif metric == "food_weight":
            for row in self.db_manager.get_food_weight_per_day():
                day = str(row[0] or "")[:10]
                if not day:
                    continue
                with contextlib.suppress(ValueError, TypeError):
                    points.append((day, float(row[1] or 0.0) / 1000.0))
        elif metric == "drinks":
            for row in self.db_manager.get_drinks_weight_per_day():
                day = str(row[0] or "")[:10]
                if not day:
                    continue
                with contextlib.suppress(ValueError, TypeError):
                    points.append((day, float(row[1] or 0.0) / 1000.0))
        elif metric in ("protein", "fat", "carb"):
            attr = {"protein": "protein_g", "fat": "fat_g", "carb": "carb_g"}[metric]
            for row in self.db_manager.get_food_day_nutrition_analyses_between("1970-01-01", "2099-12-31"):
                day = row.date[:10]
                with contextlib.suppress(ValueError, TypeError):
                    points.append((day, float(getattr(row, attr))))
        return points

    def _food_item_icons_limit(self) -> int:
        """Return max catalog names per silent icon-assignment BotHub request."""
        raw = self._app_config.get("food_item_icons_limit", _BACKGROUND_FOOD_ICONS_LIMIT_DEFAULT)
        try:
            return max(1, min(int(raw), 500))
        except (TypeError, ValueError):
            return _BACKGROUND_FOOD_ICONS_LIMIT_DEFAULT

    def _food_log_daily_totals(self, rows: list[list], *, from_database: bool) -> dict[str, float]:
        """Return daily calorie totals for the dates present in `rows`.

        For the paginated log the totals come from the database, so a day split across
        two loaded pages still shows its full total. Filtered views (such as problematic
        records) sum only their own rows, since a whole-day total there would include
        rows the user cannot see.

        Args:

        - `rows` (`list[list]`): Food log rows currently being displayed.
        - `from_database` (`bool`): Whether to read whole-day totals from the database.

        Returns:

        - `dict[str, float]`: Date to total calories.

        """
        dates = [str(row[1]) for row in rows if row[1]]
        if from_database and dates and self.db_manager is not None:
            with contextlib.suppress(Exception):
                return self.db_manager.get_calories_totals_between(min(dates), max(dates))

        totals: dict[str, float] = {}
        for row in rows:
            date_str = row[1]
            if not date_str:
                continue
            totals[date_str] = totals.get(date_str, 0.0) + calculate_food_log_calories(
                parse_food_log_number(row[2]),
                parse_food_log_number(row[3]),
            )
        return totals

    def _food_log_filter_is_active(self) -> bool:
        """Return `True` when any food log toolbar filter is applied."""
        if food_log_filter_type_value(self.comboBox_filter_type) in {FILTER_TYPE_FOOD, FILTER_TYPE_DRINK}:
            return True
        if self.lineEdit_filter_name.text().strip():
            return True
        return self.checkBox_use_date_filter.isChecked()

    def _food_log_macros_statuses(self, days: list[str]) -> dict[str, DayMacrosStatus]:
        """Resolve view, refresh, or analyze states for the days shown in the food log."""
        if not days or self.db_manager is None:
            return dict.fromkeys(days, DayMacrosStatus.MISSING)
        date_from = min(days)
        date_to = max(days)
        analyses = {
            row.date: row for row in self.db_manager.get_food_day_nutrition_analyses_between(date_from, date_to)
        }
        lines_by_day = self.db_manager.get_food_day_log_lines_between(date_from, date_to)
        return {
            day: resolve_day_macros_status(analyses.get(day), food_day_input_hash(lines_by_day.get(day, [])))
            for day in days
        }

    def _food_log_partial_day_filter_is_active(self) -> bool:
        """Return whether the current filter hides some rows of a visible day."""
        if self.lineEdit_filter_name.text().strip():
            return True
        return food_log_filter_type_value(self.comboBox_filter_type) in {FILTER_TYPE_FOOD, FILTER_TYPE_DRINK}

    @staticmethod
    def _food_log_row_missing_calories(row: list[Any]) -> bool:
        """Return whether a problematic-query row lacks calories (non-drink)."""
        if len(row) < _FOOD_LOG_QUERY_MIN_COLS_FOR_CALORIES:
            return True
        if int(row[_FOOD_LOG_QUERY_COL_IS_DRINK] or 0) == 1:
            return False

        value = row[_FOOD_LOG_QUERY_COL_CALORIES_PER_100G]
        if value is None or value == "":
            return True
        try:
            return float(value) <= 0
        except (TypeError, ValueError):
            return True

    @staticmethod
    def _food_log_row_missing_weight(row: list[Any]) -> bool:
        """Return whether a food_log row has NULL/empty/non-positive weight."""
        if len(row) < _FOOD_LOG_QUERY_MIN_COLS_FOR_WEIGHT:
            return True
        weight = row[_FOOD_LOG_QUERY_COL_WEIGHT]
        if weight is None or weight == "":
            return True
        try:
            return float(weight) <= 0
        except (TypeError, ValueError):
            return True

    def _food_log_translate_names_limit(self) -> int:
        """Return max unique untranslated names per AI batch from config."""
        raw = self._app_config.get("food_log_translate_names_limit", 1000)
        try:
            limit = int(raw)
        except (TypeError, ValueError):
            limit = 1000
        return max(1, limit)

    def _food_log_uses_flat_history(self) -> bool:
        """Return whether the food log shows a flat list (filters active)."""
        return self._food_log_filter_is_active()

    def _food_points_in_range(
        self,
        points: list[tuple[str, float]],
        date_from: str,
        date_to: str,
    ) -> list[tuple[str, float]]:
        return [(day, value) for day, value in points if date_from <= day <= date_to]

    def _get_current_selected_food_item(self) -> str | None:
        """Get the currently selected food item name from the list view.

        Returns:

        - `str | None`: Selected food name, or `None` if nothing is selected.

        """
        selection_model = self.listView_food_items.selectionModel()
        if selection_model and self.food_items_list_model:
            current_index = selection_model.currentIndex()
            if current_index.isValid():
                item = self.food_items_list_model.itemFromIndex(current_index)
                if item:
                    display = item.data(Qt.ItemDataRole.DisplayRole) or item.text()
                    return extract_food_name_from_display(str(display))

        return None

    def _get_food_log_filter_params(self) -> dict[str, Any] | None:
        """Return active toolbar filter parameters, or `None` when none are set."""
        if not self._food_log_filter_is_active():
            return None

        is_drink: int | None = None
        filter_type = food_log_filter_type_value(self.comboBox_filter_type)
        if filter_type == FILTER_TYPE_FOOD:
            is_drink = 0
        elif filter_type == FILTER_TYPE_DRINK:
            is_drink = 1

        use_date_filter = self.checkBox_use_date_filter.isChecked()
        date_from = self.dateEdit_filter_from.date().toString("yyyy-MM-dd") if use_date_filter else None
        date_to = self.dateEdit_filter_to.date().toString("yyyy-MM-dd") if use_date_filter else None
        return {
            "is_drink": is_drink,
            "date_from": date_from,
            "date_to": date_to,
            "name_filter": self.lineEdit_filter_name.text().strip() or None,
        }

    def _get_selected_food_log_recalc_targets(self) -> list[tuple[int, str]]:
        """Return `(record_id, name)` for each selected food log row."""
        targets: list[tuple[int, str]] = []
        try:
            table_view, model_key, _ = self.table_config["food_log"]
            proxy_model = self.models[model_key]
            if proxy_model is None:
                return targets

            selection_model = table_view.selectionModel()
            if selection_model is None:
                return targets

            seen_source_rows: set[int] = set()
            proxy_indexes = list(selection_model.selectedIndexes())
            current_index = table_view.currentIndex()
            if not proxy_indexes and current_index.isValid():
                proxy_indexes = [current_index]
            for proxy_index in proxy_indexes:
                if is_food_day_or_month_header(proxy_index):
                    continue
                source_index, source_model = map_food_log_index_to_source(proxy_index)
                if not isinstance(source_model, QStandardItemModel) or not source_index.isValid():
                    continue
                row = source_index.row()
                if row in seen_source_rows:
                    continue
                seen_source_rows.add(row)
                vertical_header_item = source_model.verticalHeaderItem(row)
                if vertical_header_item is None:
                    continue
                name_item = source_model.item(row, 0)
                name = name_item.text().strip() if name_item is not None else ""
                targets.append((int(vertical_header_item.text()), name))
        except (KeyError, ValueError, TypeError, AttributeError):
            return []
        return targets

    def _get_selected_row_id(self, table_name: str) -> int | None:
        """Map food-log selection through day-header proxies."""
        if table_name != "food_log":
            return super()._get_selected_row_id(table_name)
        try:
            table_view, model_key, _ = self.table_config[table_name]
            if self.models.get(model_key) is None:
                return None
            index = table_view.currentIndex()
            if not index.isValid() or is_food_day_or_month_header(index):
                return None
            source_index, source_model = map_food_log_index_to_source(index)
            if not isinstance(source_model, QStandardItemModel) or not source_index.isValid():
                return None
            vertical_header_item = source_model.verticalHeaderItem(source_index.row())
            return int(vertical_header_item.text()) if vertical_header_item else None
        except (KeyError, ValueError, TypeError, AttributeError):
            return None

    def _get_selected_row_ids(self, table_name: str) -> list[int]:
        """Map food-log multi-select through day-header proxies."""
        if table_name != "food_log":
            return super()._get_selected_row_ids(table_name)
        ids: list[int] = []
        try:
            table_view, model_key, _ = self.table_config[table_name]
            if self.models.get(model_key) is None:
                return ids
            selection_model = table_view.selectionModel()
            if selection_model is None:
                return ids
            seen_source_rows: set[int] = set()
            for proxy_index in selection_model.selectedIndexes():
                if is_food_day_or_month_header(proxy_index):
                    continue
                source_index, source_model = map_food_log_index_to_source(proxy_index)
                if not isinstance(source_model, QStandardItemModel) or not source_index.isValid():
                    continue
                row = source_index.row()
                if row in seen_source_rows:
                    continue
                seen_source_rows.add(row)
                vertical_header_item = source_model.verticalHeaderItem(row)
                if vertical_header_item:
                    ids.append(int(vertical_header_item.text()))
        except (KeyError, ValueError, TypeError, AttributeError):
            return []
        return ids

    def _import_food_log_transfer_file(self, path: Path) -> bool:
        """Open the add-food preview for a transfer JSON file. Return `True` if opened."""
        try:
            payload = parse_transfer_file(path)
        except (OSError, TypeError, ValueError) as exc:
            message_box.warning(self, "Import food log", f"Invalid food log JSON:\n{path.name}\n\n{exc}")
            return False
        default_date = QDate.fromString(payload.default_date, "yyyy-MM-dd")
        if default_date.isNull():
            default_date = self.dateEdit_food.date()
        self._open_text_input_dialog(
            default_date,
            initial_text=items_to_tsv(payload.items),
            title="Import Food Log",
            description=(
                "Review imported items. Change the date and edit Weight / Calories as needed, then OK to add."
            ),
            name_en_by_name=name_en_lookup(payload.items),
        )
        return True

    def _init_database(self) -> None:
        """Open the SQLite file from app config (create from `recover.sql` if missing)."""
        app_dir = Path(__file__).parent
        if self.presentation_mode:
            path = create_presentation_database("food")
            ensure_food_schema(path)
            ensure_food_indexes(path)
            self.db_manager = database_manager.DatabaseManager(str(path))
            return

        configured = Path(self._app_config["sqlite_food"])
        db_path = QtSqliteDatabaseManagerBase.resolve_db_path_with_fallback(configured, "food")
        if db_path.exists():
            # Installer/old recover.sql created id/datetime/calories; migrate before open.
            ensure_food_schema(db_path)
            ensure_food_indexes(db_path)

        self.db_manager = init_tracker_database(
            self,
            configured,
            "food",
            app_dir / "recover.sql",
            database_manager.DatabaseManager,
            has_required_tables=lambda dm: dm.table_exists("food_log"),
            missing_table_label="food_log table",
        )

    def _init_filter_controls(self) -> None:
        """Initialize food log filter dates (last month to today, date filter off)."""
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

    def _init_food_items_list(self) -> None:
        """Initialize the food items list view with a model and connect signals."""
        self.food_items_list_model = QStandardItemModel()
        self.listView_food_items.setModel(self.food_items_list_model)
        if not self._food_items_list_delegate_installed:
            self.listView_food_items.setItemDelegate(
                NameLocalListDelegate(
                    self.listView_food_items,
                    layout=NameLocalLayout.LIST,
                    local_font_scale=0.92,
                )
            )
            self._food_items_list_delegate_installed = True

        # Connect selection change signal after model is set
        selection_model = self.listView_food_items.selectionModel()
        if selection_model:
            selection_model.currentChanged.connect(self.on_main_food_item_selection_changed)

    def _init_food_log_table_delegates(self) -> None:
        """Install column delegates for the food log table."""
        self.tableView_food_log.setSelectionBehavior(QTableView.SelectionBehavior.SelectRows)
        self._is_drink_delegate = IsDrinkDelegate(self.tableView_food_log)
        self.tableView_food_log.setItemDelegateForColumn(1, self._is_drink_delegate)

        self._date_delegate = DateDelegate(self.tableView_food_log)
        self.tableView_food_log.setItemDelegateForColumn(FOOD_LOG_COL_DATE, self._date_delegate)

        self._day_total_delegate = FoodLogDayTotalDelegate(self.tableView_food_log)
        self._day_total_delegate.macros_requested.connect(self._on_food_log_day_total_macros)
        self.tableView_food_log.setItemDelegateForColumn(FOOD_LOG_COL_TOTAL_PER_DAY, self._day_total_delegate)

    def _init_food_stats_dates(self) -> None:
        """Initialize food stats date range with last month as default."""
        if not self.db_manager or not self._validate_database_connection():
            return

        try:
            # Set default date range to last month
            today = QDate.currentDate()
            month_ago = today.addMonths(-1)

            # Check if we have data in the database
            earliest_date_str = self.db_manager.get_earliest_food_log_date()
            if earliest_date_str:
                earliest_date = QDate.fromString(earliest_date_str, "yyyy-MM-dd")
                if not earliest_date.isNull():
                    # If earliest date is more recent than month ago, use earliest date
                    if earliest_date > month_ago:
                        self.dateEdit_food_stats_from.setDate(earliest_date)
                    else:
                        # Use month ago as default, but ensure it's not before earliest date
                        self.dateEdit_food_stats_from.setDate(max(month_ago, earliest_date))
                else:
                    # Fallback to month ago if date parsing fails
                    self.dateEdit_food_stats_from.setDate(month_ago)
            else:
                # No data in database, use month ago as default
                self.dateEdit_food_stats_from.setDate(month_ago)

                # Always set end date to today
            self.dateEdit_food_stats_to.setDate(today)

            # Update the chart with the new date range
            QTimer.singleShot(50, self._refresh_food_stats_chart)
            QTimer.singleShot(80, self._update_macros_analysis_table)

        except Exception:
            logger.exception("Error getting earliest food log date")
            # Fallback to last month if any error occurs
            today = QDate.currentDate()
            month_ago = today.addMonths(-1)
            self.dateEdit_food_stats_from.setDate(month_ago)
            self.dateEdit_food_stats_to.setDate(today)

            # Update the chart with fallback date range
            QTimer.singleShot(50, self._refresh_food_stats_chart)
            QTimer.singleShot(80, self._update_macros_analysis_table)

    def _install_food_chart_shell(self) -> None:
        """Chart-type radios (left) and shared toolbar (right) on Food Statistics."""
        if getattr(self, "groupBox_food_charts", None) is not None:
            return

        left_layout = self.verticalLayout_3
        group = QGroupBox("Chart", self.frame)
        group.setObjectName("groupBox_food_charts")
        group_layout = QVBoxLayout(group)
        chart_options = (
            ("calories", "Calories"),
            ("food_weight", "Food weight"),
            ("drinks", "Drinks"),
            ("protein", "Protein"),
            ("fat", "Fat"),
            ("carb", "Carbohydrates"),
            ("heatmap", "Heatmap"),
            ("compare_last", "Compare last months"),
            ("compare_same", "Compare same months"),
        )
        button_group, radios = build_chart_type_radios(group, chart_options, checked_key="calories")
        for radio in radios.values():
            group_layout.addWidget(radio)
            radio.toggled.connect(self._on_food_chart_type_changed)
        polish_chart_type_group(group)
        left_layout.insertWidget(0, group)
        self.groupBox_food_charts = group
        self._food_chart_button_group = button_group
        self._food_chart_radios = radios

        old_frame = self.frame_food_stats_controls
        parent_layout = self.verticalLayout_4
        from_date = self.dateEdit_food_stats_from.date()
        to_date = self.dateEdit_food_stats_to.date()
        period_text = self.comboBox_food_stats_period.currentText()

        toolbar = ChartToolbar()
        frame = toolbar.build(self.widget_food_stats_chart)
        if parent_layout is not None:
            insert_at = parent_layout.indexOf(old_frame) if old_frame is not None else 0
            if old_frame is not None:
                old_frame.hide()
            parent_layout.insertWidget(max(insert_at, 0), frame)

        self.dateEdit_food_stats_from = toolbar.date_from
        self.dateEdit_food_stats_to = toolbar.date_to
        self.comboBox_food_stats_period = toolbar.combo_period
        self.comboBox_chart_label_mode = toolbar.combo_labels
        self.pushButton_food_stats_update = toolbar.refresh_button
        self.pushButton_food_stats_last_week = toolbar.button_last_week
        self.pushButton_food_stats_last_month = toolbar.button_last_month
        self.pushButton_food_stats_last_year = toolbar.button_last_year
        self.pushButton_food_stats_all_time = toolbar.button_all_time
        self.spinBox_food_stats_compare = toolbar.spin_count
        self.comboBox_food_stats_compare_month = toolbar.combo_month

        if self.dateEdit_food_stats_from is not None:
            self.dateEdit_food_stats_from.setDate(from_date)
        if self.dateEdit_food_stats_to is not None:
            self.dateEdit_food_stats_to.setDate(to_date)
        if self.comboBox_food_stats_period is not None and period_text:
            index = self.comboBox_food_stats_period.findText(period_text)
            if index >= 0:
                self.comboBox_food_stats_period.setCurrentIndex(index)

        for name in (
            "pushButton_food_stats_food_weight",
            "pushButton_food_stats_drink",
        ):
            button = getattr(self, name, None)
            if button is not None:
                button.setVisible(False)

        metric_wrap = QWidget(frame)
        metric_layout = QHBoxLayout(metric_wrap)
        metric_layout.setContentsMargins(0, 0, 0, 0)
        metric_layout.setSpacing(6)
        metric_caption = QLabel("Metric")
        metric_caption.setStyleSheet(muted_caption_qss())
        metric_combo = QComboBox(metric_wrap)
        metric_combo.setObjectName("comboBox_food_stats_compare_metric")
        for key, label in _FOOD_CHART_METRIC_ITEMS:
            metric_combo.addItem(label, key)
        metric_layout.addWidget(metric_caption)
        metric_layout.addWidget(metric_combo)
        toolbar.set_extra_slot(metric_wrap)
        self._food_metric_combo = metric_combo
        metric_combo.currentIndexChanged.connect(self.on_food_stats_update)

        toolbar.polish()
        toolbar.connect_changed(self.on_food_stats_update)
        toolbar.connect_refresh(self.on_food_stats_update)
        toolbar.connect_presets(
            last_week=self.on_food_stats_last_week,
            last_month=self.on_food_stats_last_month,
            last_year=self.on_food_stats_last_year,
            all_time=self.on_food_stats_all_time,
            prev_year=self._on_food_heatmap_prev_period,
            next_year=self._on_food_heatmap_next_period,
        )
        self._food_chart_toolbar = toolbar
        self.frame_food_stats_controls = frame
        self._sync_food_chart_toolbar_mode()

    def _install_presentation_mode_ui(self) -> None:
        """Add Commands → Presentation mode and sync the window title."""
        apply_presentation_window_title(self, enabled=self.presentation_mode)
        install_presentation_mode_action(
            self,
            getattr(self, "menuCommands", None),
            get_enabled=lambda: self.presentation_mode,
            set_enabled=self.set_presentation_mode,
        )

    def _kcal_per_day_displayed_days(self) -> list[str]:
        """Return every date currently shown in the daily calories & macros table."""
        model = self.tableView_kcal_per_day.model()
        if model is None:
            return []
        values = [str(model.data(model.index(row, _STATS_DAY_DATE_COLUMN)) or "") for row in range(model.rowCount())]
        return unique_calendar_days(values)

    def _kcal_per_day_focused_day(self, position: QPoint) -> str:
        """Return the date of the row under the cursor, or of the single selected row."""
        view = self.tableView_kcal_per_day
        index = view.indexAt(position)
        model = view.model()
        if model is None:
            return ""
        if not index.isValid():
            selection = view.selectionModel()
            selected = selection.selectedIndexes() if selection is not None else []
            rows = {item.row() for item in selected}
            if len(rows) != 1:
                return ""
            index = model.index(next(iter(rows)), _STATS_DAY_DATE_COLUMN)
        if not index.isValid():
            return ""
        raw = model.data(model.index(index.row(), _STATS_DAY_DATE_COLUMN))
        return str(raw or "").strip()[:10]

    def _layout_food_log_day_totals(self) -> None:
        """Fit day totals or header spans, then refresh macros controls."""
        view = self.tableView_food_log
        model = view.model()
        if isinstance(model, FoodDayHeaderProxy):
            apply_food_day_header_spans(view)
            self._refresh_food_log_macros_buttons()
            return
        if self._food_log_uses_flat_history():
            view.clearSpans()
            self._refresh_food_log_macros_buttons()
            return
        apply_food_log_day_spans(view)
        apply_food_log_macros_row_heights(view)
        self._refresh_food_log_macros_buttons()

    def _load_food_log_page(self, *, reset: bool = True) -> None:
        """Load the first page of food log records."""
        if self.db_manager is None:
            return

        if reset:
            self._reset_food_log_pagination_state()

        if self.show_all_food_records:
            rows: list[list] = self._fetch_food_log_rows(None, 0)
            self._food_log_pagination.record_first_page(len(rows), None, pagination_enabled=False)
        else:
            limit: int = self.count_food_records_to_show
            rows = self._fetch_food_log_rows(limit, 0)
            self._food_log_pagination.record_first_page(len(rows), limit)

        transformed_data: list[list] = self._transform_food_log_data(
            rows,
            append_state=False,
            db_totals=not self._food_log_partial_day_filter_is_active(),
        )
        sort_proxy = self._create_colored_food_log_table_model(transformed_data, self.table_config["food_log"][2])
        if self._food_log_uses_flat_history():
            self.tableView_food_log.setModel(sort_proxy)
            self.tableView_food_log.clearSpans()
            self.models["food_log"] = sort_proxy
        else:
            day_proxy = install_food_day_headers(self.tableView_food_log, sort_proxy)
            day_proxy.set_calorie_thresholds(calorie_thresholds_from_config(self._app_config))
            self.models["food_log"] = day_proxy
            if not self._food_day_header_macros_bound:
                header_delegate = food_day_header_delegate_for_view(self.tableView_food_log)
                if header_delegate is not None:
                    header_delegate.macros_requested.connect(self._on_food_log_day_total_macros)
                    self._food_day_header_macros_bound = True

        self.tableView_food_log.setEditTriggers(
            QTableView.EditTrigger.DoubleClicked | QTableView.EditTrigger.EditKeyPressed
        )

        apply_food_log_column_visibility(self)
        set_food_log_empty_visible(
            self,
            visible=self._food_log_filter_is_active() and len(rows) == 0,
        )

        food_log_header = self.tableView_food_log.horizontalHeader()
        for i in range(food_log_header.count()):
            food_log_header.setSectionResizeMode(i, food_log_header.ResizeMode.Interactive)
        self._adjust_food_log_table_columns()
        self._layout_food_log_day_totals()
        self._connect_food_log_selection_signal()
        self._update_food_log_list_status()

    def _load_more_food_log(self) -> None:
        """Append the next page of food log records when scrolling to the bottom."""
        if self.show_all_food_records or self.db_manager is None or self.models["food_log"] is None:
            return

        def append_rows(rows: list[list]) -> None:
            transformed_data: list[list] = self._transform_food_log_data(
                rows,
                append_state=True,
                db_totals=not self._food_log_partial_day_filter_is_active(),
            )
            source_model = ultimate_food_log_source(self.models["food_log"])
            if not isinstance(source_model, QStandardItemModel):
                return
            self._append_food_log_rows_to_model(source_model, transformed_data)
            self._layout_food_log_day_totals()

        self._food_log_pagination.load_more(
            load_more_count=self.food_log_load_more_count,
            fetch_rows=self._fetch_food_log_rows,
            append_rows=append_rows,
        )
        self._update_food_log_list_status()

    @requires_database()
    def _merge_selected_into_recipe(self) -> None:
        """Save selected food-log rows as a new recipe and open the Recipes dialog.

        Does not modify food_items or delete the selected log rows.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        selection_model = self.tableView_food_log.selectionModel()
        if not selection_model:
            message_box.warning(self, "Error", "No selection found")
            return

        selected_indexes = selection_model.selectedIndexes()
        if not selected_indexes:
            message_box.warning(self, "Error", "No rows selected")
            return

        unique_rows: dict[int, int] = {}
        for index in selected_indexes:
            if is_food_day_or_month_header(index):
                continue
            source_index, source_model = map_food_log_index_to_source(index)
            if not isinstance(source_model, QStandardItemModel) or not source_index.isValid():
                continue
            row = source_index.row()
            if row not in unique_rows:
                row_id_item = source_model.verticalHeaderItem(row)
                if row_id_item:
                    unique_rows[row] = int(row_id_item.text())

        min_ingredients_required = 2
        if len(unique_rows) < min_ingredients_required:
            message_box.warning(self, "Error", "Please select at least 2 ingredients")
            return

        source_model = ultimate_food_log_source(self.models["food_log"])
        if not isinstance(source_model, QStandardItemModel):
            return

        row_dicts: list[dict[str, object]] = []
        for row in unique_rows:
            name = source_model.item(row, 0).text() if source_model.item(row, 0) else ""
            is_drink_text = source_model.item(row, 1).text() if source_model.item(row, 1) else ""
            weight_str = (
                source_model.item(row, FOOD_LOG_COL_WEIGHT).text()
                if source_model.item(row, FOOD_LOG_COL_WEIGHT)
                else "0"
            )
            kcal_100g_str = (
                source_model.item(row, FOOD_LOG_COL_CALORIES).text()
                if source_model.item(row, FOOD_LOG_COL_CALORIES)
                else ""
            )
            name_en = (
                source_model.item(row, FOOD_LOG_COL_NAME_EN).text()
                if source_model.item(row, FOOD_LOG_COL_NAME_EN)
                else ""
            )
            calculated = calculate_food_log_calories(
                parse_food_log_number(weight_str),
                parse_food_log_number(kcal_100g_str),
            )
            row_dicts.append(
                {
                    "name": name,
                    "name_en": name_en,
                    "weight": weight_str,
                    "calories_per_100g": kcal_100g_str,
                    "calculated_calories": f"{calculated:.1f}",
                    "is_drink": bool(parse_is_drink_cell(is_drink_text)),
                }
            )

        ingredients = recipe_ingredients_from_food_log_rows(row_dicts)
        if len(ingredients) < min_ingredients_required:
            message_box.warning(self, "Error", "Please select at least 2 ingredients with names")
            return

        dialog = QDialog(self)
        dialog.setWindowTitle("Merge into Recipe")
        qt_modality.set_owner_window_modal(dialog)
        dialog.setMinimumWidth(400)

        layout = QVBoxLayout(dialog)
        layout.addWidget(QLabel("Recipe name:"))
        name_input = QLineEdit()
        name_input.setPlaceholderText("Enter recipe name")
        layout.addWidget(name_input)
        is_drink_checkbox = QCheckBox("This is a drink")
        install_drink_checkbox_icon(is_drink_checkbox)
        layout.addWidget(is_drink_checkbox)

        button_layout = QHBoxLayout()
        button_layout.addStretch()
        cancel_button = make_lucide_push_button("Cancel", CANCEL_BUTTON_ICON)
        cancel_button.clicked.connect(dialog.reject)
        button_layout.addWidget(cancel_button)
        ok_button = make_lucide_push_button("OK", OK_BUTTON_ICON)
        ok_button.setDefault(True)
        ok_button.clicked.connect(dialog.accept)
        style_accept_button(ok_button)
        button_layout.addWidget(ok_button)
        layout.addLayout(button_layout)

        if dialog.exec() != QDialog.DialogCode.Accepted:
            return

        recipe_name = capitalize_first_letter(name_input.text())
        if not recipe_name:
            message_box.warning(self, "Error", "Recipe name cannot be empty")
            return

        existing = self.db_manager.get_recipe_by_name(recipe_name)
        if existing is not None:
            message_box.warning(self, "Error", f"Recipe '{recipe_name}' already exists")
            return

        recipe_id = self.db_manager.save_recipe(
            recipe_name,
            ingredients,
            is_drink=is_drink_checkbox.isChecked(),
        )
        if recipe_id is None:
            message_box.warning(self, "Error", f"Failed to save recipe '{recipe_name}'")
            return

        self._update_autocomplete_data()
        message_box.information(
            self,
            "Recipe created",
            f"Recipe '{recipe_name}' saved with {len(ingredients)} ingredients.",
        )
        self.on_show_recipes(select_recipe_id=recipe_id)

    def _on_ai_screenshot_fab_clicked(self) -> None:
        """Capture a region into the Add with AI drop zone from the floating button."""
        zone = self._ai_image_drop_zone
        if zone is None:
            return
        zone.capture_screenshot_region()

    def _on_ai_screenshot_fab_enabled_changed(self, *, enabled: bool) -> None:
        """Apply enable/disable from the floating button context menu."""
        fab = self._ai_screenshot_fab
        if fab is None:
            return
        if enabled and self._ai_screenshot_fab_should_show():
            fab.show_for_food()
        elif not self.isMinimized():
            fab.hide_for_food()

    def _on_autocomplete_selected(self, text: str) -> None:
        """Handle autocomplete selection and populate form fields.

        Args:

        - `text` (`str`): Selected autocomplete text.

        """
        if not text:
            return

        bare_name = extract_food_name_from_display(text)
        self.lineEdit_food_manual_name.setText(bare_name)
        self._populate_form_from_food_name(bare_name)

        # Move focus to weight spinbox and select all text
        self.spinBox_food_weight.setFocus()
        self.spinBox_food_weight.selectAll()

    def _on_background_food_icons_failed(self) -> None:
        """Stop silent icon assignment after an AI/parse/config failure."""
        if not isValid(self):
            return
        self._clear_background_food_icons_status()
        logger.info("Background food icon assignment stopped after a silent failure")

    def _on_background_food_translate_failed(self) -> None:
        """Stop the silent translate timer after an AI/parse/config failure (no user dialog)."""
        if not isValid(self):
            return
        self._clear_background_food_translate_status()
        self._stop_background_food_translate_timer()
        logger.info("Background food name translation stopped after a silent failure")
        self._run_background_food_icons()

    def _on_background_food_translate_timer(self) -> None:
        """Run a silent translate pass after the debounce interval."""
        if not isValid(self) or self._is_closing:
            return
        self._run_background_food_translate()

    def _on_food_add_with_ai_paths_dropped(self, paths: list[str]) -> None:
        """Handle drops on the AI zone: food-log JSON opens import preview; images go to AI."""
        json_paths = [path for path in paths if is_food_log_transfer_path(path)]
        image_paths = [path for path in paths if is_image_file_path(path)]
        for json_path in json_paths:
            if self._import_food_log_transfer_file(Path(json_path)):
                return
        if image_paths:
            self.on_food_add_with_ai(initial_image_paths=image_paths)

    def _on_food_chart_type_changed(self) -> None:
        """Refresh when a Chart radio on the stats tab changes."""
        sender = self.sender()
        if isinstance(sender, QRadioButton) and not sender.isChecked():
            return
        mode = self._current_food_chart_mode()
        self._food_chart_mode = mode
        if mode in ("protein", "fat", "carb"):
            self._macros_chart_nutrient = mode
        else:
            self._macros_chart_nutrient = None
        self._sync_food_chart_toolbar_mode()
        backfill = mode in ("protein", "fat", "carb")
        self._refresh_food_stats_chart(backfill_macros=backfill)

    def _on_food_heatmap_next_period(self) -> None:
        self._step_food_heatmap_period(1)

    def _on_food_heatmap_prev_period(self) -> None:
        self._step_food_heatmap_period(-1)

    def _on_food_log_day_total_macros(self, day: str) -> None:
        """Open a day's macros from the food-log total button.

        A stale report is recalculated first. The dialog opens with the new analysis.

        """
        day_key = day.strip()[:10]
        if self.db_manager is None or not day_key or not self._validate_database_connection():
            self._open_day_macros_dialog(day)
            return
        analysis = self.db_manager.get_food_day_nutrition_analysis(day_key)
        status = resolve_day_macros_status(analysis, self.db_manager.get_food_day_input_hash(day_key))
        if status is DayMacrosStatus.STALE:
            self._start_day_macros_queue([day_key], open_day_when_done=day_key)
            return
        self._open_day_macros_dialog(day_key)

    def _on_food_log_scroll(self, value: int) -> None:
        """Trigger loading more food log rows when scrolled near the bottom."""
        scrollbar = self.tableView_food_log.verticalScrollBar()
        on_scroll_load_more(value, scrollbar.maximum(), self._load_more_food_log)

    def _on_food_name_text_edited(self, text: str) -> None:
        """Update autocomplete filter and sorting when food name text changes."""
        self.food_completer_proxy.set_filter_text(text)

        if text:
            self.food_completer.setCompletionPrefix(text)
            self.food_completer.complete()
        else:
            self.food_completer_proxy.set_filter_text("")
            popup = self.food_completer.popup()
            if popup is not None and popup.isVisible():
                popup.hide()

    def _on_macros_analysis_row_clicked(self, index: QModelIndex) -> None:
        """Show verdict/notes for the clicked daily stats row."""
        if self.label_macros_notes is None or not index.isValid():
            return
        proxy = self.models.get("kcal_per_day")
        if proxy is None:
            return
        source = proxy.sourceModel()
        if not isinstance(source, QStandardItemModel):
            return
        source_index = proxy.mapToSource(index)
        notes_item = source.item(source_index.row(), _STATS_DAY_NOTES_COLUMN)
        notes = notes_item.text() if notes_item is not None else ""
        self.label_macros_notes.setText(notes or "")

    def _on_macros_analysis_row_double_clicked(self, index: QModelIndex) -> None:
        """Open the day macros dialog for the double-clicked stats row."""
        if not index.isValid():
            return
        proxy = self.models.get("kcal_per_day")
        if proxy is None:
            return
        source = proxy.sourceModel()
        if not isinstance(source, QStandardItemModel):
            return
        source_index = proxy.mapToSource(index)
        date_item = source.item(source_index.row(), _STATS_DAY_DATE_COLUMN)
        if date_item is None:
            return
        self._open_day_macros_dialog(date_item.text())

    def _on_portion_dialog_ai_weight(self, dialog: PortionCaloriesDialog) -> None:
        """Determine portion weight via BotHub for the portion calories dialog."""
        food_name = dialog.food_name
        if not food_name:
            message_box.warning(self, "Food Name", "Enter a food name first.")
            return

        calories_total = dialog.portion_calories()
        if calories_total <= 0:
            message_box.warning(self, "Calories", "Enter portion calories first.")
            return

        drink = "yes" if dialog.is_drink else "no"
        try:
            prompt_text = build_prompt(
                self._app_config,
                "food_portion_weight_from_calories",
                {
                    "FOOD_NAME": food_name,
                    "CALORIES_TOTAL": f"{calories_total:.1f}",
                    "DRINK": drink,
                },
            )
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        def on_success(response_text: str) -> None:
            result = parse_portion_weight_response(response_text)
            if result is None:
                preview = response_text.strip()[:200]
                message_box.warning(
                    self,
                    "AI Response",
                    f"Could not parse BotHub response.\n\nExpected TSV: Drink, Weight\n\nResponse:\n{preview}",
                )
                return

            dialog.is_drink = result.is_drink
            if result.weight_g > 0:
                dialog.spin_weight.setValue(result.weight_g)

        self._start_bothub_worker(prompt_text, on_success)

    def _on_recipes_changed(self) -> None:
        """Refresh autocomplete after recipes are saved or deleted."""
        self._update_autocomplete_data()

    def _on_tab_changed(self, index: int) -> None:
        """Handle tab widget index change.

        Args:

        - `index` (`int`): Index of the newly selected tab.

        """
        # Get the widget at the current index
        current_widget = self.tabWidget.widget(index)
        if current_widget is None:
            return

        self._sync_ai_screenshot_fab_from_settings()
        tab_name = current_widget.objectName()
        if tab_name == "tab_food":
            # Splitter/table get a real width only after the hidden tab is shown.
            QTimer.singleShot(0, self._adjust_food_log_table_columns)
            QTimer.singleShot(50, self._adjust_food_log_table_columns)
            return
        if tab_name == "tab_food_stats":
            kcal_data = self.db_manager.get_calories_per_day() if self.db_manager is not None else None
            self._refresh_food_stats_chart(kcal_data)

    def _on_use_date_filter_toggled(self, *_args: object) -> None:
        """Toggle date edit widgets and refresh the food log table filter."""
        self._update_date_filter_controls_enabled()
        self.apply_filter()

    def _open_day_macros_dialog(self, day: str) -> None:
        """Open the day macros dialog for `day`, analyzing when cache is missing."""
        if self.db_manager is None or not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return
        day_key = day.strip()[:10]
        if not day_key:
            message_box.warning(self, "Day macros", "No date selected.")
            return
        if not self.db_manager.get_food_day_log_lines(day_key):
            message_box.information(self, "Day macros", f"No food log rows for {day_key}.")
            return
        analysis = self.db_manager.get_food_day_nutrition_analysis(day_key)
        status = resolve_day_macros_status(analysis, self.db_manager.get_food_day_input_hash(day_key))
        dialog = DayMacrosDialog(
            self,
            day_key,
            analysis,
            status,
            local_language_label=get_apps_local_language_display_name(self._app_config),
        )
        self._day_macros_dialog = dialog
        dialog.refresh_requested.connect(lambda: self._start_day_macros_queue([day_key]))
        dialog.delete_requested.connect(lambda: self._delete_day_macros_analysis(day_key))
        dialog.finished.connect(lambda *_args: self._clear_day_macros_dialog(dialog))
        if status is DayMacrosStatus.MISSING:
            QTimer.singleShot(0, lambda: self._start_day_macros_queue([day_key]))
        dialog.exec()

    def _open_selected_period_macros(self, days: list[str]) -> None:
        """Open a combined macros summary from the earliest selected date through the latest.

        Every food-log day in that span is included, with all rows of each day.

        """
        if self.db_manager is None or not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return
        if len(days) <= 1:
            return
        date_from = min(days)
        date_to = max(days)
        log_dates = self.db_manager.get_dates_with_food_log_between(date_from, date_to)
        if not log_dates:
            message_box.information(self, "Period macros", "No food log days in the selected range.")
            return
        targets = days_needing_macros(log_dates, self._food_log_macros_statuses(log_dates))
        if targets:
            answer = message_box.question(
                self,
                "Period macros",
                (
                    f"{len(targets)} day(s) from {date_from} to {date_to} are missing or stale.\n\n"
                    "Analyze/refresh them first, then build the period summary?"
                ),
                QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
                QMessageBox.StandardButton.Yes,
            )
            if answer != QMessageBox.StandardButton.Yes:
                return
            self._queue_range_macros_then_show(date_from, date_to, targets)
            return
        self._show_range_macros_dialog(date_from, date_to)

    def _open_text_input_dialog(
        self,
        default_date: QDate,
        *,
        initial_text: str | None = None,
        focus_text_on_show: bool = True,
        title: str | None = None,
        description: str | None = None,
        name_en_by_name: dict[str, str] | None = None,
    ) -> None:
        """Show food table dialog and process accepted input."""
        if title is not None:
            dialog: TextInputDialog | FoodTableDialog = FoodTableDialog(
                self,
                title=title,
                description=description,
                default_date=default_date,
                initial_text=initial_text,
                db_manager=self.db_manager,
            )
        else:
            dialog = TextInputDialog(
                self,
                default_date=default_date,
                initial_text=initial_text,
                focus_text_on_show=focus_text_on_show,
                db_manager=self.db_manager,
            )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        items = dialog.get_items()
        date = dialog.get_date()
        if items and date:
            self._process_food_items(items, date, name_en_by_name=name_en_by_name)

    def _populate_form_from_food_name(self, food_name: str) -> None:
        """Populate form fields based on food name from database.

        Args:

        - `food_name` (`str`): Name of the food item to populate form with.

        """
        if not self._validate_database_connection():
            return

        if self.db_manager is None:
            return

        try:
            # Recipes take priority over catalog items with the same name.
            recipe = self.db_manager.get_recipe_by_name(food_name)
            if recipe is not None:
                weight = int(recipe.total_weight) if recipe.total_weight and recipe.total_weight > 0 else 100
                self.spinBox_food_weight.setValue(weight)
                self.checkBox_food_is_drink.setChecked(recipe.is_drink)
                self._update_add_button_appearance()
                self.doubleSpinBox_food_calories.setValue(recipe.calories_per_100g or 0)
                self.update_calories_calculation()
                return

            # First try to get food item data from food_items table
            food_item_data = self.db_manager.get_food_item_by_name(food_name)

            if food_item_data:
                is_drink = food_item_data.is_drink
                calories_per_100g = food_item_data.calories_per_100g
                default_portion_weight = food_item_data.default_portion_weight
                default_portion_calories = food_item_data.default_portion_calories

                # Populate form fields
                self.spinBox_food_weight.setValue(int(default_portion_weight) if default_portion_weight else 100)
                self.checkBox_food_is_drink.setChecked(is_drink)
                self._update_add_button_appearance()

                kcal_per_100g = effective_calories_per_100g(
                    calories_per_100g,
                    portion_calories=default_portion_calories,
                    weight=default_portion_weight,
                )
                self.doubleSpinBox_food_calories.setValue(kcal_per_100g or 0)

            else:
                # If not found in food_items, try to get from food_log
                food_log_data = self.db_manager.get_food_log_item_by_name(food_name)

                if food_log_data:
                    is_drink = food_log_data.is_drink
                    calories_per_100g = food_log_data.calories_per_100g
                    weight = food_log_data.weight
                    # Populate form fields
                    self.spinBox_food_weight.setValue(int(weight) if weight else 100)
                    self.checkBox_food_is_drink.setChecked(is_drink)
                    self._update_add_button_appearance()

                    self.doubleSpinBox_food_calories.setValue(calories_per_100g or 0)
                else:
                    # If not found in either table, set defaults
                    self.spinBox_food_weight.setValue(100)
                    self.checkBox_food_is_drink.setChecked(False)
                    self.doubleSpinBox_food_calories.setValue(0)
                    self._update_add_button_appearance()

            # Update calories calculation
            self.update_calories_calculation()

        except Exception:
            logger.exception("Error populating form from food name")

    def _process_food_item_selection(self, food_name: str) -> None:
        """Process food item selection and populate form fields.

        Args:

        - `food_name` (`str`): Name of the selected food item.

        """
        if not food_name:
            return

        # Check if database manager is available and connection is open
        if not self._validate_database_connection():
            logger.warning("Database manager not available or connection not open")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            recipe = self.db_manager.get_recipe_by_name(food_name)
            if recipe is not None:
                weight = int(recipe.total_weight) if recipe.total_weight and recipe.total_weight > 0 else 100
                self.lineEdit_food_manual_name.setText(recipe.name)
                self.spinBox_food_weight.setValue(weight)
                self.checkBox_food_is_drink.setChecked(recipe.is_drink)
                self._update_add_button_appearance()
                self.doubleSpinBox_food_calories.setValue(recipe.calories_per_100g or 0)
                self.update_calories_calculation()
                self.spinBox_food_weight.setFocus()
                self.spinBox_food_weight.selectAll()
                return

            # First try to get food item data from food_items table
            food_item_data = self.db_manager.get_food_item_by_name(food_name)

            if food_item_data:
                name = food_item_data.name
                is_drink = food_item_data.is_drink
                calories_per_100g = food_item_data.calories_per_100g
                default_portion_weight = food_item_data.default_portion_weight
                default_portion_calories = food_item_data.default_portion_calories

                # Populate groupBox_food_add fields (food log record form)
                self.lineEdit_food_manual_name.setText(name)
                self.spinBox_food_weight.setValue(int(default_portion_weight) if default_portion_weight else 100)
                self.checkBox_food_is_drink.setChecked(is_drink)
                self._update_add_button_appearance()

                kcal_per_100g = effective_calories_per_100g(
                    calories_per_100g,
                    portion_calories=default_portion_calories,
                    weight=default_portion_weight,
                )
                self.doubleSpinBox_food_calories.setValue(kcal_per_100g or 0)

            else:
                # If not found in food_items, try to get from food_log (for popular items)
                food_log_data = self.db_manager.get_food_log_item_by_name(food_name)

                if food_log_data:
                    name = food_log_data.name or food_name
                    is_drink = food_log_data.is_drink
                    calories_per_100g = food_log_data.calories_per_100g
                    weight = food_log_data.weight
                    # Populate groupBox_food_add fields (food log record form)
                    self.lineEdit_food_manual_name.setText(name)
                    self.spinBox_food_weight.setValue(int(weight) if weight else 100)
                    self.checkBox_food_is_drink.setChecked(is_drink)
                    self._update_add_button_appearance()

                    self.doubleSpinBox_food_calories.setValue(calories_per_100g or 0)

                else:
                    # If not found in either table, just set the name
                    self.lineEdit_food_manual_name.setText(food_name)
                    # Reset other fields to defaults
                    self.spinBox_food_weight.setValue(100)
                    self.checkBox_food_is_drink.setChecked(False)
                    self.doubleSpinBox_food_calories.setValue(0)
                    self._update_add_button_appearance()

            # Update calories calculation
            self.update_calories_calculation()

            # Move focus to weight spinbox and select all text after selection
            self.spinBox_food_weight.setFocus()
            self.spinBox_food_weight.selectAll()

        except Exception:
            logger.exception("Error in food item selection")
            # In case of error, at least set the name and move focus
            self.lineEdit_food_manual_name.setText(food_name)
            self.spinBox_food_weight.setFocus()
            self.spinBox_food_weight.selectAll()

    def _process_food_items(
        self,
        parsed_items: list[ParsedFoodItem],
        default_date: str,
        *,
        name_en_by_name: dict[str, str] | None = None,
    ) -> None:
        """Add parsed food items to the database.

        Args:

        - `parsed_items` (`list[ParsedFoodItem]`): Food items to save.
        - `default_date` (`str`): Default date for entries in yyyy-MM-dd format.
        - `name_en_by_name` (`dict[str, str] | None`): Optional English names keyed by
          casefolded food name (from transfer JSON). Defaults to `None`.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        if not parsed_items:
            message_box.information(self, "No Items", "No valid food items found.")
            return

        success_count = 0
        error_count = 0
        error_messages = []

        for item in parsed_items:
            try:
                if item.weight is None or item.weight <= 0:
                    error_count += 1
                    error_messages.append(f"Weight is required: {item.name}")
                    continue
                name_en = None
                if name_en_by_name:
                    name_en = name_en_by_name.get(item.name.casefold())
                calories_per_100g = effective_calories_per_100g(
                    item.calories_per_100g,
                    portion_calories=item.portion_calories,
                    weight=item.weight,
                )
                success = self.db_manager.add_food_log_record(
                    date=item.food_date or default_date,
                    calories_per_100g=calories_per_100g,
                    name=item.name,
                    name_en=name_en,
                    weight=item.weight,
                    is_drink=item.is_drink,
                )
                if success:
                    success_count += 1
                else:
                    error_count += 1
                    error_messages.append(f"Failed to add: {item.name}")
            except Exception as e:
                error_count += 1
                error_messages.append(f"Error adding {item.name}: {e}")

        if success_count > 0:
            self.update_food_data()
            self._arm_background_food_translate_timer()

        if error_count > 0:
            max_errors = 10
            error_text = f"Added {success_count} items successfully.\n\nErrors:\n" + "\n".join(
                error_messages[:max_errors]
            )
            if len(error_messages) > max_errors:
                error_text += f"\n... and {len(error_messages) - max_errors} more errors"
            message_box.warning(self, "Results", error_text)
        else:
            toast = toast_notification.ToastNotification(
                f"Successfully added {success_count} food items.",
                duration=2000,
                parent=self,
            )
            toast.present()

    def _prompt_calorie_thresholds_setup_if_needed(self) -> None:
        """Show the calorie-threshold dialog once when the configured flag is unset."""
        if self._is_closing or food_calorie_thresholds_are_configured(self._app_config):
            return
        self._run_calorie_thresholds_setup()

    def _prompt_eaten_percent_and_apply(self) -> None:
        """Ask for a percent eaten (default 50) and scale selected food log rows."""
        percent, ok = QInputDialog.getDouble(
            self,
            "I ate %",
            "Percent eaten:",
            50.0,
            0.1,
            100.0,
            1,
        )
        if not ok:
            return
        self._apply_eaten_fraction_to_selected_food_log(percent / 100.0)

    def _queue_range_macros_then_show(self, date_from: str, date_to: str, targets: list[str]) -> None:
        """Analyze `targets`, then open the period summary for `date_from` … `date_to`."""
        if self._bothub_state.worker is not None:
            self._start_day_macros_queue(targets)
            return
        self._macros_pending_range = (date_from, date_to)
        self._macros_open_range_after_queue = True
        self._start_day_macros_queue(targets)
        if not self._macros_analysis_queue and self._bothub_state.worker is None:
            self._macros_open_range_after_queue = False
            self._macros_pending_range = None

    def _range_day_hash_pairs(self, days: list[str]) -> list[tuple[str, str]]:
        """Return `(date, hash token)` pairs, including fiber so a period summary can go stale."""
        if self.db_manager is None or not days:
            return []
        analyses = {
            row.date: row for row in self.db_manager.get_food_day_nutrition_analyses_between(min(days), max(days))
        }
        pairs: list[tuple[str, str]] = []
        for day in days:
            analysis = analyses.get(day)
            pairs.append(
                (
                    day,
                    range_day_hash_token(
                        self.db_manager.get_food_day_input_hash(day),
                        None if analysis is None else analysis.fiber_g,
                        None if analysis is None else analysis.norm_fiber_g,
                    ),
                ),
            )
        return pairs

    def _recalculate_food_log_calories_queue(
        self,
        remaining: list[tuple[int, str]],
        *,
        updated: int,
        failed: list[str],
    ) -> None:
        """Send the next food log name to BotHub, then apply calories without changing mass."""
        if not remaining:
            if updated:
                self.update_food_data()
            if failed:
                max_names_in_message = 8
                preview = ", ".join(failed[:max_names_in_message])
                suffix = "…" if len(failed) > max_names_in_message else ""
                message_box.warning(
                    self,
                    "AI Response",
                    f"Could not recalculate calories for {len(failed)} item(s): {preview}{suffix}",
                )
            elif updated == 0:
                message_box.warning(self, "Error", "Failed to update selected food log rows")
            return

        record_id, food_name = remaining[0]
        rest = remaining[1:]
        try:
            prompt_text = build_prompt(self._app_config, "food_kcal_lookup", {"FOOD_NAME": food_name})
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        def on_success(response_text: str) -> None:
            result = parse_kcal_lookup_response(response_text)
            if result is None:
                self._recalculate_food_log_calories_queue(rest, updated=updated, failed=[*failed, food_name])
                return
            calories_per_100g = calories_from_kcal_lookup(result)
            ok = self.db_manager is not None and self.db_manager.update_food_log_calories(
                record_id,
                calories_per_100g,
            )
            if ok:
                self._recalculate_food_log_calories_queue(rest, updated=updated + 1, failed=failed)
                return
            self._recalculate_food_log_calories_queue(rest, updated=updated, failed=[*failed, food_name])

        total = updated + len(remaining)
        current = updated + 1
        toast_message = (
            f"Recalculating calories with AI ({current}/{total}): {food_name}…"
            if total > 1
            else f"Recalculating calories with AI ({food_name})…"
        )
        started = self._start_bothub_worker(prompt_text, on_success, toast_message=toast_message)
        if not started and updated:
            self.update_food_data()

    @requires_database()
    def _recalculate_selected_food_log_calories_with_ai(self) -> None:
        """Resend selected food names to AI and update calories, leaving weight unchanged."""
        if self.db_manager is None:
            return
        targets = [(record_id, name) for record_id, name in self._get_selected_food_log_recalc_targets() if name]
        if not targets:
            message_box.warning(self, "Food Name", "Select one or more food log rows with a name.")
            return
        self._recalculate_food_log_calories_queue(targets, updated=0, failed=[])

    def _reconnect_context_menu(self) -> None:
        """Reconnect the context menu signal after deletion."""
        self.tableView_food_log.customContextMenuRequested.connect(self._show_food_log_context_menu)

    def _refresh_food_log_calories_after_edit(
        self,
        top_left: QModelIndex,
        bottom_right: QModelIndex,
    ) -> None:
        """Update calculated and daily totals in the open food-log model.

        Reloads neither tables nor charts. Today/Yesterday labels refresh when
        the edit touches those dates.

        """
        source_model = ultimate_food_log_source(self.models.get("food_log"))
        if not isinstance(source_model, QStandardItemModel):
            return

        today = QDate.currentDate()
        summary_dates = {
            today.toString("yyyy-MM-dd"),
            today.addDays(-1).toString("yyyy-MM-dd"),
        }
        date_column_changed = top_left.column() <= FOOD_LOG_COL_DATE <= bottom_right.column()
        edited_summary_day = False
        for row in range(top_left.row(), bottom_right.row() + 1):
            date_item = source_model.item(row, FOOD_LOG_COL_DATE)
            if date_item is not None and date_item.text() in summary_dates:
                edited_summary_day = True
                break

        refresh_food_log_calorie_columns(source_model)
        self._apply_food_log_daily_total_colors(source_model)
        self._layout_food_log_day_totals()

        if date_column_changed or edited_summary_day:
            self.update_food_calories_today()

    def _refresh_food_log_macros_buttons(self) -> None:
        """Reload macros-button states for the days currently loaded in the food log."""
        view = self.tableView_food_log
        view_model = view.model()
        if view_model is None:
            self._day_total_delegate.set_statuses({})
            return
        source = ultimate_food_log_source(view_model)
        if not isinstance(source, QStandardItemModel):
            self._day_total_delegate.set_statuses({})
            return
        days: list[str] = []
        seen: set[str] = set()
        for row in range(source.rowCount()):
            date_item = source.item(row, FOOD_LOG_COL_DATE)
            day = str(date_item.text() if date_item is not None else "").strip()[:10]
            if day and day not in seen:
                seen.add(day)
                days.append(day)
        statuses = self._food_log_macros_statuses(days)
        self._day_total_delegate.set_statuses(statuses)
        if isinstance(view_model, FoodDayHeaderProxy):
            view_model.set_macros_statuses(statuses)
        view.viewport().update()

    def _refresh_food_stats_chart(
        self,
        kcal_data: list[list[Any]] | None = None,
        *,
        backfill_macros: bool = False,
    ) -> None:
        """Redraw the stats chart for the selected type without resetting selection."""
        if getattr(self, "db_manager", None) is None:
            return
        self._update_macros_analysis_table()
        self._update_macros_status_label()
        mode = self._current_food_chart_mode()
        self._food_chart_mode = mode
        self._sync_food_chart_toolbar_mode()
        if mode == "calories":
            self._update_food_calories_chart(kcal_data)
        elif mode == "food_weight":
            self._update_food_weight_chart()
        elif mode == "drinks":
            self._update_drinks_chart()
        elif mode in ("protein", "fat", "carb"):
            self._macros_chart_nutrient = mode
            if backfill_macros:
                self._request_macros_chart_with_optional_backfill()
            else:
                self._update_macros_chart()
        elif mode == "heatmap":
            self._update_food_heatmap_chart()
        elif mode == "compare_last":
            self._draw_food_compare_chart("compare_last")
        elif mode == "compare_same":
            self._draw_food_compare_chart("compare_same")

    def _refresh_open_day_macros_dialog(self) -> None:
        """Reload analysis into the open day macros dialog, if any."""
        dialog = self._day_macros_dialog
        if dialog is None or self.db_manager is None:
            return
        analysis = self.db_manager.get_food_day_nutrition_analysis(dialog.day)
        status = resolve_day_macros_status(analysis, self.db_manager.get_food_day_input_hash(dialog.day))
        dialog.set_analysis(analysis, status)
        dialog.set_busy(busy=False)

    def _refresh_open_range_macros_dialog(self) -> None:
        """Reload analysis into the open period macros dialog, if any."""
        dialog = self._range_macros_dialog
        if dialog is None or self.db_manager is None:
            return
        day_hashes = self._range_day_hash_pairs(
            self.db_manager.get_dates_with_food_log_between(dialog.date_from, dialog.date_to),
        )
        current_hash = food_range_input_hash(day_hashes)
        analysis = self.db_manager.get_food_range_nutrition_analysis(dialog.date_from, dialog.date_to)
        if analysis is None:
            status = DayMacrosStatus.MISSING
        elif analysis.input_hash == current_hash:
            status = DayMacrosStatus.OK
        else:
            status = DayMacrosStatus.STALE
        dialog.set_range_analysis(analysis, status)
        dialog.set_busy(busy=False)

    def _report_food_translate_completion(self, *, prefix: str = "") -> None:
        """Tell the user how many rows still lack name_en and offer another AI batch."""
        if self.db_manager is None:
            return

        remaining_rows = self.db_manager.count_food_log_rows_missing_name_en()
        if remaining_rows == 0:
            message = "All food log records have an English name. Everything is translated."
            if prefix:
                message = f"{prefix}\n\n{message}"
            message_box.information(self, "Translate with AI", message)
            return

        unique_names_limit = self._food_log_translate_names_limit()
        message = (
            f"{remaining_rows} food_log record(s) still have an empty or NULL English name.\n\n"
            f"Run Translate with AI again? The next batch processes up to "
            f"{unique_names_limit} unique untranslated names."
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

    def _request_macros_chart_with_optional_backfill(self) -> None:
        """Ask to analyze missing/stale days before showing a P/F/C chart."""
        if self.db_manager is None or not self._validate_database_connection():
            return
        targets = self._collect_day_macros_targets()
        if not targets:
            self._update_macros_chart()
            return
        missing = sum(
            1
            for day in targets
            if resolve_day_macros_status(
                self.db_manager.get_food_day_nutrition_analysis(day),
                self.db_manager.get_food_day_input_hash(day),
            )
            is DayMacrosStatus.MISSING
        )
        stale = len(targets) - missing
        parts: list[str] = []
        if missing:
            parts.append(f"{missing} day(s) have food log rows but no macros analysis")
        if stale:
            parts.append(f"{stale} day(s) changed since the last analysis")
        detail = "; ".join(parts)
        answer = message_box.question(
            self,
            "Macros chart",
            (f"{detail} in the selected range.\n\nRun AI analysis for those days now (only days with food log data)?"),
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.Yes,
        )
        if answer == QMessageBox.StandardButton.Yes:
            self._start_day_macros_queue(targets)
            return
        self._update_macros_chart()

    def _reselect_food_item_by_name(self, food_name: str) -> None:
        """Restore list selection after a filter reorder."""
        model = self.food_items_list_model
        if model is None or not food_name:
            return
        for row in range(model.rowCount()):
            item = model.item(row)
            if item is None:
                continue
            if extract_food_name_from_display(item.text()) == food_name:
                index = model.index(row, 0)
                self.listView_food_items.setCurrentIndex(index)
                return

    def _reset_food_log_pagination_state(self) -> None:
        """Reset pagination counters and display state for food log table."""
        self._food_log_pagination.reset()
        self._food_log_dates_with_totals = set()
        self._food_log_date_color_map = {}

    def _run_background_food_icons(self) -> None:
        """Assign missing `food_items.icon_lucide` values in the background."""
        if not isValid(self) or self._is_closing or self.db_manager is None:
            return
        if self._bg_food_icons_state.worker is not None:
            return
        if self._bg_food_translate_state.worker is not None:
            return

        rows = self.db_manager.get_food_item_names_missing_icon_lucide(limit=self._food_item_icons_limit())
        if not rows:
            self._clear_background_food_icons_status()
            return

        names_for_ai = [name for name, _is_drink in rows]
        food_names_text = "\n".join(names_for_ai)
        try:
            prompt_text = build_prompt(
                self._app_config,
                "food_item_icons",
                {
                    "FOOD_NAMES": food_names_text,
                    "ICON_CATALOG": compact_food_icon_catalog_for_prompt(),
                },
            )
        except ValueError:
            self._on_background_food_icons_failed()
            return

        if not isValid(self) or self._is_closing:
            return
        icons_status = format_translate_progress_status(
            _BACKGROUND_FOOD_ICONS_STATUS,
            len(names_for_ai),
            item_label="icons left",
        )
        self.statusBar().showMessage(icons_status)

        def on_success(response_text: str) -> None:
            if not isValid(self):
                return
            self._apply_background_food_icons_response(response_text, names_for_ai)

        def on_error(_message: str) -> None:
            if not isValid(self):
                return
            self._on_background_food_icons_failed()

        def on_cancelled() -> None:
            if not isValid(self):
                return
            self._on_background_food_icons_failed()

        started = run_bothub_request(
            self,
            self._app_config,
            prompt_text,
            on_success,
            toast_message=icons_status,
            is_busy=lambda: isValid(self) and self._bg_food_icons_state.worker is not None,
            state=self._bg_food_icons_state,
            on_error=on_error,
            on_cancelled=on_cancelled,
            offer_retry=False,
            owner_modal=False,
            show_toast=False,
            show_validation_errors=False,
        )
        if not started:
            self._on_background_food_icons_failed()

    def _run_background_food_translate(self) -> None:
        """Fill missing food_log name_en values in the background without dialogs or toasts."""
        if not isValid(self) or self._is_closing or self.db_manager is None:
            return
        if self._bg_food_translate_state.worker is not None:
            return

        unique_names_limit = self._food_log_translate_names_limit()
        names_for_ai: list[str] = []

        while True:
            names = self.db_manager.get_unique_food_log_names_missing_name_en(limit=unique_names_limit)
            if not names:
                self._clear_background_food_translate_status()
                self._stop_background_food_translate_timer()
                self._run_background_food_icons()
                return

            known_translations = self.db_manager.lookup_existing_name_en_for_names(names)
            if known_translations:
                self._commit_food_translate_translations(known_translations, show_completion=False)

            names_for_ai = [name for name in names if name not in known_translations]
            if names_for_ai:
                break
            # This batch was fully covered by existing DB translations; try the next batch.

        food_names_text = "\n".join(names_for_ai)
        try:
            prompt_text = build_prompt(
                self._app_config,
                "food_log_translate_names",
                {"FOOD_NAMES": food_names_text},
            )
        except ValueError:
            self._on_background_food_translate_failed()
            return

        if not isValid(self) or self._is_closing:
            return
        remaining = self.db_manager.count_food_log_rows_missing_name_en()
        translate_status = format_translate_progress_status(
            _BACKGROUND_FOOD_TRANSLATE_STATUS,
            remaining,
            item_label="names left",
        )
        self.statusBar().showMessage(translate_status)

        def on_success(response_text: str) -> None:
            if not isValid(self):
                return
            self._apply_background_food_translate_response(response_text, names_for_ai)

        def on_error(_message: str) -> None:
            if not isValid(self):
                return
            self._on_background_food_translate_failed()

        def on_cancelled() -> None:
            if not isValid(self):
                return
            self._on_background_food_translate_failed()

        started = run_bothub_request(
            self,
            self._app_config,
            prompt_text,
            on_success,
            toast_message=translate_status,
            is_busy=lambda: isValid(self) and self._bg_food_translate_state.worker is not None,
            state=self._bg_food_translate_state,
            on_error=on_error,
            on_cancelled=on_cancelled,
            offer_retry=False,
            owner_modal=False,
            show_toast=False,
            show_validation_errors=False,
        )
        if not started:
            self._on_background_food_translate_failed()

    def _run_calorie_thresholds_setup(self) -> None:
        """Estimate bands from body metrics, let the user edit them, and save to config."""
        if self._is_closing:
            return
        dialog = CalorieThresholdsSetupDialog(
            self,
            profile=load_food_person_profile_for_setup(self._app_config),
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        try:
            self._app_config = save_food_calorie_threshold_setup(
                thresholds=dialog.result_thresholds(),
                profile=dialog.result_profile(),
            )
        except Exception as exc:
            logger.exception("Failed to save food calorie thresholds")
            message_box.warning(
                self,
                "Calorie thresholds",
                f"Could not save calorie thresholds to config.json:\n{exc}",
            )
            return
        self.update_food_data()
        self._refresh_food_stats_chart()
        self._update_kcal_per_day_table()

    def _run_food_add_by_voice(self, *, large_ui: bool = False) -> None:
        """Record speech, transcribe via BotHub, convert to food log TSV, then open preview dialog."""
        recording_dialog = SimpleRecordingDialog(self, large_ui=large_ui)
        if recording_dialog.exec() != QDialog.DialogCode.Accepted:
            recording_dialog.release_multimedia()
            return

        audio_path = recording_dialog.get_audio_path()
        recording_dialog.release_multimedia()
        if not audio_path:
            return

        try:
            audio_data = audio_bytes_and_mime(audio_path)
        except ValueError as exc:
            message_box.critical(self, "Audio Error", str(exc))
            return

        def on_transcription_success(transcribed_text: str) -> None:
            if not transcribed_text.strip():
                message_box.critical(self, "BotHub Error", "Empty transcription from BotHub.")
                return

            try:
                prompt_text = build_prompt(
                    self._app_config,
                    "food_voice_log_to_tsv",
                    {"RAW_DATA": transcribed_text},
                )
            except ValueError as exc:
                show_bothub_prompt_build_error(self, exc)
                return

            def on_tsv_success(response_text: str) -> None:
                self._open_text_input_dialog(
                    self.dateEdit_food.date(),
                    initial_text=response_text,
                    focus_text_on_show=False,
                )

            self._start_bothub_worker(
                prompt_text,
                on_tsv_success,
                toast_message="Parsing food log…",
            )

        run_bothub_request(
            self,
            self._app_config,
            build_transcription_prompt(),
            on_transcription_success,
            audio=audio_data,
            model=get_speech_model(self._app_config),
            toast_message="Recognizing speech…",
            is_busy=lambda: self._bothub_state.worker is not None,
            state=self._bothub_state,
        )

    def _run_next_day_macros_request(self) -> None:
        """Send the next queued day to BotHub for macros analysis."""
        if self.db_manager is None:
            return
        if not self._macros_analysis_queue:
            pinned = bool(self._bothub_state.toast_pinned)
            self._end_day_macros_toast_pin_chain()
            self._update_macros_analysis_table()
            self._update_macros_status_label()
            self._refresh_food_log_macros_buttons()
            self._refresh_open_day_macros_dialog()
            self._refresh_food_stats_chart()
            open_range = self._macros_open_range_after_queue
            pending_range = self._macros_pending_range
            self._macros_open_range_after_queue = False
            self._macros_pending_range = None
            open_day = self._macros_open_day_after_queue
            self._macros_open_day_after_queue = None
            show_saved_day = bool(open_day) and not self._macros_analysis_failed and bool(self._macros_analysis_done)
            if self._macros_analysis_failed:
                preview = ", ".join(self._macros_analysis_failed[:_MACROS_FAILED_PREVIEW_LIMIT])
                suffix = "…" if len(self._macros_analysis_failed) > _MACROS_FAILED_PREVIEW_LIMIT else ""
                message_box.warning(
                    self,
                    "Macros analysis",
                    f"Failed for {len(self._macros_analysis_failed)} day(s): {preview}{suffix}",
                )
            elif self._macros_analysis_done and not show_saved_day:
                toast = toast_notification.ToastNotification(
                    f"Macros analysis saved for {self._macros_analysis_done} day(s).",
                    duration=2500,
                    parent=self,
                )
                toast.present(activate=not pinned, pinned=True if pinned else None)
            if show_saved_day and open_day:
                QTimer.singleShot(0, lambda day=open_day: self._open_day_macros_dialog(day))
            if open_range and not self._macros_analysis_failed:
                if pending_range is None:
                    pending_range = (
                        self.dateEdit_food_stats_from.date().toString("yyyy-MM-dd"),
                        self.dateEdit_food_stats_to.date().toString("yyyy-MM-dd"),
                    )
                date_from, date_to = pending_range
                QTimer.singleShot(0, lambda d0=date_from, d1=date_to: self._show_range_macros_dialog(d0, d1))
            return

        day = self._macros_analysis_queue[0]
        rest = self._macros_analysis_queue[1:]
        lines = self.db_manager.get_food_day_log_lines(day)
        if not lines:
            self._macros_analysis_queue = rest
            self._run_next_day_macros_request()
            return

        total_kcal = self.db_manager.get_food_calories_on_date(day)
        menu = format_day_menu_for_prompt(lines, total_kcal=total_kcal)
        input_hash = self.db_manager.get_food_day_input_hash(day)
        try:
            prompt_text = build_prompt(
                self._app_config,
                day_macros_prompt_key(),
                self._day_macros_prompt_vars(date=day, day_menu=menu),
            )
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            self._macros_analysis_queue = []
            self._macros_open_range_after_queue = False
            self._macros_pending_range = None
            self._macros_open_day_after_queue = None
            self._end_day_macros_toast_pin_chain()
            self._refresh_open_day_macros_dialog()
            return

        total = self._macros_analysis_done + len(self._macros_analysis_queue)
        current = self._macros_analysis_done + 1

        def on_success(response_text: str) -> None:
            self._macros_analysis_queue = rest
            parsed = parse_day_macros_response(response_text)
            if parsed is None or self.db_manager is None:
                self._macros_analysis_failed.append(day)
                self._run_next_day_macros_request()
                return
            analysis = FoodDayMacrosAnalysis(
                date=day,
                protein_g=parsed.protein_g,
                fat_g=parsed.fat_g,
                carb_g=parsed.carb_g,
                kcal=parsed.kcal,
                norm_protein_g=parsed.norm_protein_g,
                norm_fat_g=parsed.norm_fat_g,
                norm_carb_g=parsed.norm_carb_g,
                norm_kcal=parsed.norm_kcal,
                fiber_g=parsed.fiber_g,
                norm_fiber_g=parsed.norm_fiber_g,
                verdict=parsed.verdict,
                notes=parsed.notes,
                verdict_en=parsed.verdict_en,
                notes_en=parsed.notes_en,
                input_hash=input_hash,
                analyzed_at=datetime.now(UTC).replace(microsecond=0).isoformat(),
                prompt_key=day_macros_prompt_key(),
            )
            if self.db_manager.upsert_food_day_nutrition_analysis(analysis):
                self._macros_analysis_done += 1
                self._refresh_food_log_macros_buttons()
            else:
                self._macros_analysis_failed.append(day)
            self._run_next_day_macros_request()

        started = self._start_bothub_worker(
            prompt_text,
            on_success,
            toast_message=f"Analyzing macros ({current}/{total}): {day}…",
            on_cancelled=self._cancel_day_macros_queue,
            offer_retry=False,
        )
        if not started:
            self._macros_analysis_queue = []
            self._macros_open_range_after_queue = False
            self._macros_pending_range = None
            self._macros_open_day_after_queue = None
            self._end_day_macros_toast_pin_chain()
            self._refresh_open_day_macros_dialog()

    def _run_range_macros_request(self, date_from: str, date_to: str) -> None:
        """Request a multi-day macros summary for the stats range."""
        if self.db_manager is None or not self._validate_database_connection():
            return
        if self._bothub_state.worker is not None:
            message_box.warning(self, "Busy", "Wait for the current BotHub request to finish.")
            return
        analyses = self.db_manager.get_food_day_nutrition_analyses_between(date_from, date_to)
        if not analyses:
            message_box.information(self, "Period macros", "No day macros analyses in the selected range.")
            return
        day_hashes = self._range_day_hash_pairs([row.date for row in analyses])
        input_hash = food_range_input_hash(day_hashes)
        thresholds = calorie_thresholds_from_config(self._app_config)
        try:
            prompt_text = build_prompt(
                self._app_config,
                range_macros_prompt_key(),
                {
                    "DATE_FROM": date_from,
                    "DATE_TO": date_to,
                    "DAYS_SUMMARY": format_days_summary_for_range_prompt(analyses),
                    "LOCAL_LANGUAGE": get_apps_local_language_display_name(self._app_config),
                    "KCAL_LOW": f"{thresholds.low:g}",
                    "KCAL_MEDIUM_LOW": f"{thresholds.medium_low:g}",
                    "KCAL_MEDIUM_HIGH": f"{thresholds.medium_high:g}",
                },
            )
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        if self._range_macros_dialog is not None:
            self._range_macros_dialog.set_busy(busy=True)

        def on_success(response_text: str) -> None:
            parsed = parse_range_macros_response(response_text)
            if parsed is None or self.db_manager is None:
                message_box.warning(self, "Period macros", "Could not parse the AI period summary.")
                self._refresh_open_range_macros_dialog()
                return
            analysis = FoodRangeMacrosAnalysis(
                date_from=date_from,
                date_to=date_to,
                verdict=parsed.verdict,
                notes=parsed.notes,
                verdict_en=parsed.verdict_en,
                notes_en=parsed.notes_en,
                input_hash=input_hash,
                analyzed_at=datetime.now(UTC).replace(microsecond=0).isoformat(),
                prompt_key=range_macros_prompt_key(),
            )
            if not self.db_manager.upsert_food_range_nutrition_analysis(analysis):
                message_box.warning(self, "Period macros", "Failed to save the period summary.")
            self._refresh_open_range_macros_dialog()

        started = self._start_bothub_worker(
            prompt_text,
            on_success,
            toast_message=f"Analyzing period macros: {date_from} … {date_to}…",
        )
        if not started:
            self._refresh_open_range_macros_dialog()

    def _schedule_name_filter(self, *_args: object) -> None:
        """Restart debounce timer so the name filter runs after typing pauses."""
        self._update_clear_filter_button_visibility()
        self._name_filter_timer.start()

    def _selected_food_log_days(self) -> list[str]:
        """Return unique dates of the selected food-log rows, in table order.

        Day analysis then loads every food_log row for those dates, including rows
        that were not part of the selection.

        """
        model = self.tableView_food_log.model()
        selection_model = self.tableView_food_log.selectionModel()
        if model is None or selection_model is None:
            return []
        rows = sorted({index.row() for index in selection_model.selectedIndexes()})
        raw_dates: list[str] = []
        for row in rows:
            index = model.index(row, FOOD_LOG_COL_DATE)
            if is_food_day_or_month_header(index):
                continue
            raw_dates.append(str(model.data(index) or ""))
        return unique_calendar_days(raw_dates)

    def _send_food_log_to_ai(
        self,
        raw_text: str,
        images_data: list[tuple[bytes, str]] | None = None,
    ) -> None:
        """Send food source text and optional images to BotHub, then open the preview dialog."""
        try:
            prompt_text = build_prompt(self._app_config, "food_log_to_tsv", {"RAW_DATA": raw_text})
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        def on_success(response_text: str) -> None:
            self._open_text_input_dialog(
                self.dateEdit_food.date(),
                initial_text=response_text,
                focus_text_on_show=False,
            )

        self._start_bothub_worker(prompt_text, on_success, images=images_data or None)

    @requires_database()
    def _set_date_for_selected_food_log_records(
        self,
        record_ids: list[int],
        *,
        initial_date: str | None = None,
    ) -> None:
        """Change date for one or more food log rows after the user picks a date."""
        if not record_ids or self.db_manager is None:
            return
        if not self._validate_database_connection():
            return

        count = len(record_ids)
        from harrix_swiss_knife.apps.common.change_date_dialog import prompt_change_date  # noqa: PLC0415

        new_date = prompt_change_date(
            self,
            title="Change date" if count == 1 else "Change date for selected food log records",
            prompt=("New date for this food log record:" if count == 1 else f"New date for {count} food log records:"),
            initial_date=initial_date,
            fallback_date=self.dateEdit_food.date(),
        )
        if new_date is None:
            return
        if self.db_manager.update_food_log_records_date(record_ids, new_date):
            QTimer.singleShot(0, self.update_food_data)
        else:
            message_box.warning(self, "Date", "Could not update date for one or more food log records.")

    def _set_date_from_table(self, date_value: str) -> None:
        """Set the date from a food log row into `dateEdit_food`."""
        self._apply_date_string_to_widget(self.dateEdit_food, date_value)

    def _set_date_from_table_minus_one_day(self, date_value: str) -> None:
        """Set `dateEdit_food` to the food log row date minus one day."""
        self._apply_date_string_to_widget(
            self.dateEdit_food,
            date_value,
            day_offset=-1,
            log_label="date from table - 1 day",
        )

    def _set_date_from_table_plus_one_day(self, date_value: str) -> None:
        """Set `dateEdit_food` to the food log row date plus one day."""
        self._apply_date_string_to_widget(
            self.dateEdit_food,
            date_value,
            day_offset=1,
            log_label="date from table + 1 day",
        )

    def _set_food_chart_mode(self, mode: str, *, backfill: bool = False) -> None:
        """Select a chart type via radio and redraw."""
        self._food_chart_mode = mode
        radio = self._food_chart_radios.get(mode)
        if radio is not None and not radio.isChecked():
            radio.blockSignals(True)  # noqa: FBT003
            radio.setChecked(True)
            radio.blockSignals(False)  # noqa: FBT003
        if mode in ("protein", "fat", "carb"):
            self._macros_chart_nutrient = mode
        else:
            self._macros_chart_nutrient = None
        self._sync_food_chart_toolbar_mode()
        self._refresh_food_stats_chart(backfill_macros=backfill)

    def _set_food_day_summaries(
        self,
        today_calories: float,
        today_drinks: int,
        yesterday_calories: float,
        yesterday_drinks: int,
    ) -> None:
        """Paint today/yesterday food totals on cards or legacy labels."""
        thresholds = calorie_thresholds_from_config(self._app_config)
        today_card = getattr(self, "card_food_today", None)
        yesterday_card = getattr(self, "card_food_yesterday", None)
        if today_card is not None and yesterday_card is not None:
            apply_food_day_summary_card(
                today_card,
                today_calories,
                today_drinks,
                today=True,
                thresholds=thresholds,
            )
            apply_food_day_summary_card(
                yesterday_card,
                yesterday_calories,
                yesterday_drinks,
                today=False,
                thresholds=thresholds,
            )
            return
        apply_food_day_summary_label(self.label_food_today, today_calories, today_drinks, today=True)
        apply_food_day_summary_label(
            self.label_food_yesterday,
            yesterday_calories,
            yesterday_drinks,
            today=False,
        )

    def _set_food_stats_date_range(self, date_from: QDate, date_to: QDate) -> None:
        """Set From/To without firing mid-edit redraws, then refresh once."""
        date_edits = (self.dateEdit_food_stats_from, self.dateEdit_food_stats_to)
        for date_edit in date_edits:
            if date_edit is not None:
                date_edit.blockSignals(True)  # noqa: FBT003
        try:
            if self.dateEdit_food_stats_from is not None:
                self.dateEdit_food_stats_from.setDate(date_from)
            if self.dateEdit_food_stats_to is not None:
                self.dateEdit_food_stats_to.setDate(date_to)
        finally:
            for date_edit in date_edits:
                if date_edit is not None:
                    date_edit.blockSignals(False)  # noqa: FBT003
        self.on_food_stats_update()

    def _setup_autocomplete(self) -> None:
        """Set up autocomplete functionality for food name input."""
        self.food_completer_source_model = QStandardItemModel(self)
        self.food_completer_proxy = FoodNameAutocompleteProxyModel(self)
        self.food_completer_proxy.setSourceModel(self.food_completer_source_model)

        self.food_completer = QCompleter(self.food_completer_proxy, self)
        self.food_completer.setCaseSensitivity(Qt.CaseSensitivity.CaseInsensitive)
        self.food_completer.setFilterMode(Qt.MatchFlag.MatchContains)
        # Proxy already filters (incl. EN/RU layout); do not re-filter by literal prefix.
        self.food_completer.setCompletionMode(QCompleter.CompletionMode.UnfilteredPopupCompletion)
        self.food_completer.setCompletionRole(Qt.ItemDataRole.EditRole)

        self.lineEdit_food_manual_name.setCompleter(self.food_completer)
        setup_completer_item_tooltips(self.food_completer)

        self._update_autocomplete_data()

        self.lineEdit_food_manual_name.textEdited.connect(self._on_food_name_text_edited)
        self.food_completer.activated.connect(self._on_autocomplete_selected)

    def _setup_calorie_thresholds_action(self) -> None:
        """Add Commands → Recalculate calorie thresholds."""
        menu = getattr(self, "menuCommands", None)
        if menu is None:
            return
        menu.addSeparator()
        action = QAction("Recalculate calorie thresholds", self)
        action.setObjectName("action_calorie_thresholds_setup")
        action.triggered.connect(self.on_calorie_thresholds_setup)
        menu.addAction(action)
        set_action_text_with_lucide_icon(action, "Recalculate calorie thresholds", "flame")

    def _setup_macros_analysis_ui(self) -> None:
        """Add macros status badge, notes under the combined stats table, and buttons."""
        self.label_macros_status = QLabel("")
        self.label_macros_status.setObjectName("label_macros_status")
        self.label_macros_status.setWordWrap(True)
        self.label_macros_status.setAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)
        self.label_macros_status.setStyleSheet(muted_caption_qss(bold=False))
        today_card = getattr(self, "card_food_today", None)
        if today_card is not None:
            parent = today_card.parentWidget()
            stack = parent.layout() if parent is not None else None
            if stack is not None:
                stack.addWidget(self.label_macros_status)
            else:
                self.groupBox_food_today.layout().addWidget(self.label_macros_status)
        else:
            today_layout = self.groupBox_food_today.layout()
            if today_layout is not None:
                self.horizontalLayout_5.removeWidget(self.label_food_today)
                today_stack = QVBoxLayout()
                today_stack.setContentsMargins(0, 0, 0, 0)
                today_stack.setSpacing(2)
                today_stack.addWidget(self.label_food_today)
                today_stack.addWidget(self.label_macros_status)
                today_layout.addLayout(today_stack)

        self.tableView_kcal_per_day.setSelectionBehavior(QTableView.SelectionBehavior.SelectRows)
        self.tableView_kcal_per_day.setSelectionMode(QTableView.SelectionMode.SingleSelection)
        self.tableView_kcal_per_day.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.tableView_kcal_per_day.customContextMenuRequested.connect(self._show_kcal_per_day_context_menu)
        self.tableView_kcal_per_day.clicked.connect(self._on_macros_analysis_row_clicked)
        self.tableView_kcal_per_day.doubleClicked.connect(self._on_macros_analysis_row_double_clicked)
        self.label_macros_notes = QLabel("")
        self.label_macros_notes.setObjectName("label_macros_notes")
        self.label_macros_notes.setWordWrap(True)
        self.verticalLayout_3.addWidget(self.label_macros_notes)
        self._install_food_chart_shell()

    def _setup_open_photos_action(self) -> None:
        """Add Commands → Open photos (`path_photos` in the image viewer)."""
        menu = getattr(self, "menuCommands", None)
        if menu is None:
            return
        menu.addSeparator()
        export_json = QAction("Export selected as JSON", self)
        export_json.setObjectName("action_export_food_log_json")
        export_json.triggered.connect(self.on_export_food_log_json)
        menu.addAction(export_json)
        set_action_text_with_lucide_icon(export_json, "📤 Export selected as JSON")
        import_json = QAction("Import food log JSON", self)
        import_json.setObjectName("action_import_food_log_json")
        import_json.triggered.connect(self.on_import_food_log_json)
        menu.addAction(import_json)
        set_action_text_with_lucide_icon(import_json, "📥 Import food log JSON")
        menu.addSeparator()
        export_stats = QAction("Export stats table to Excel", self)
        export_stats.setObjectName("action_export_food_stats_excel")
        export_stats.triggered.connect(self.on_export_food_stats_excel)
        menu.addAction(export_stats)
        set_action_text_with_lucide_icon(export_stats, "📊 Export stats table to Excel")
        menu.addSeparator()
        action = QAction("Open photos", self)
        action.setObjectName("action_open_photos")
        action.triggered.connect(self.on_open_photos)
        menu.addAction(action)
        set_action_text_with_lucide_icon(action, "📸 Open photos")

    def _setup_status_bar(self) -> None:
        """Ensure status bar is visible and readable on Windows 11 Mica backdrop."""
        status_bar = self.statusBar()
        status_bar.setVisible(True)
        if self._food_log_list_status_label is None:
            self._food_log_list_status_label = QLabel("")
            self._food_log_list_status_label.setObjectName("food_log_list_status")
            status_bar.addPermanentWidget(self._food_log_list_status_label)
        if self._food_log_selection_status_label is None:
            self._food_log_selection_status_label = QLabel("")
            self._food_log_selection_status_label.setObjectName("food_log_selection_status")
            status_bar.addPermanentWidget(self._food_log_selection_status_label)
        self._update_food_log_list_status()

    def _setup_ui(self) -> None:
        """Set up additional UI elements after basic initialization."""
        self._place_menu_bar_on_tab_row()
        install_win11_caption(self)
        self._install_word_wrap_table_headers()
        self._setup_status_bar()
        self._setup_macros_analysis_ui()

        attach_date_edit_quick_controls(self.dateEdit_food)

        # Entry / stats buttons are polished by food_entry_chrome + layout_chrome.
        self.action_refresh.setText(f"🔄 {self.action_refresh.text()}")
        self.action_add_food_item.setText(f"➕ {self.action_add_food_item.text()}")  # noqa: RUF001
        self.action_show_food_items.setText(f"📋 {self.action_show_food_items.text()}")
        self.action_show_recipes.setText(f"🍳 {self.action_show_recipes.text()}")
        self.action_translate_with_ai.setText(f"🤖 {self.action_translate_with_ai.text()}")
        self.action_add_as_text.setText(f"📝 {self.action_add_as_text.text()}")
        self.action_show_all_records.setText(f"📊 {self.action_show_all_records.text()}")
        self.action_check.setText(f"🔍 {self.action_check.text()}")
        self._setup_calorie_thresholds_action()
        self._setup_open_photos_action()
        self._apply_exit_about_menu_emojis()
        self.pushButton_kcal_with_ai.setToolTip(
            "Look up calories, drink flag, weight, and entry mode via AI from the food name",
        )
        apply_lucide_button_icon(self.pushButton_kcal_with_ai, "sparkles")
        self.pushButton_kcal_with_ai.setText("")
        apply_lucide_button_icon(self.pushButton_portion_calories, "calculator")
        self.pushButton_portion_calories.setText("")
        self.pushButton_portion_calories.setToolTip(
            "From portion: enter weight and portion calories to compute kcal/100g",
        )
        portion_h = max(self.pushButton_portion_calories.sizeHint().height(), 24)
        self.pushButton_portion_calories.setFixedSize(portion_h, portion_h)
        self.pushButton_kcal_with_ai.setFixedSize(portion_h, portion_h)

        # Set decimal places for calorie spin boxes
        self.doubleSpinBox_food_calories.setDecimals(1)

        # Export button removed from UI

        # Filter bar above the food log has a wide sizeHint; without explicit
        # sizes QSplitter steals width from listView_food_items.
        self.widget_food_middle.setMinimumWidth(220)
        self.splitter_food.setStretchFactor(0, 0)  # frame_food_controls with fixed size
        self.splitter_food.setStretchFactor(1, 2)  # food items list
        self.splitter_food.setStretchFactor(2, 3)  # widget_food_log (filter + table)
        self._apply_food_splitter_sizes()
        QTimer.singleShot(60, self._apply_food_splitter_sizes)
        self.splitter_food.splitterMoved.connect(lambda *_args: self._adjust_food_log_table_columns())
        self.splitter_food_stats.setStretchFactor(0, 0)
        self.splitter_food_stats.setStretchFactor(1, 1)
        self._apply_food_stats_splitter_sizes()
        QTimer.singleShot(60, self._apply_food_stats_splitter_sizes)

        install_food_log_filter_chrome(self)
        self._init_filter_controls()
        self._update_clear_filter_button_visibility()
        refresh_food_log_filter_chips(self)
        apply_leading_chrome_buttons(self)
        match_layout_control_heights_many(
            (
                self.horizontalLayout_food_stats_period,
                self.horizontalLayout_food_stats_charts,
            ),
        )
        match_date_edit_form_height(
            self.dateEdit_food,
            self.dateEdit_food_stats_from,
            self.lineEdit_food_manual_name,
            self.spinBox_food_weight,
            self.doubleSpinBox_food_calories,
        )
        # Pull stats toolbar controls up if form inputs are taller than the period buttons.
        match_layout_control_heights(self.horizontalLayout_food_stats_period)

        self.update_calories_calculation()

        # Initialize food stats date range (will be set after database initialization)
        today = QDate.currentDate()
        month_ago = today.addMonths(-1)
        self.dateEdit_food_stats_from.setDate(month_ago)
        self.dateEdit_food_stats_to.setDate(today)

        # Keep default period as "Days" for food stats
        # (but date range will be set to last month)

        # Keep keyboard focus on the Food tab form only while that tab is current
        if self.tabWidget.currentWidget() is self.tab_food:
            self.lineEdit_food_manual_name.setFocus()

        # Initialize add button appearance
        self._update_add_button_appearance()

        QWidget.setTabOrder(self.lineEdit_food_manual_name, self.spinBox_food_weight)
        QWidget.setTabOrder(self.spinBox_food_weight, self.checkBox_food_is_drink)
        QWidget.setTabOrder(self.checkBox_food_is_drink, self.doubleSpinBox_food_calories)
        QWidget.setTabOrder(self.doubleSpinBox_food_calories, self.pushButton_portion_calories)
        QWidget.setTabOrder(self.pushButton_portion_calories, self.dateEdit_food)
        QWidget.setTabOrder(self.dateEdit_food, self.pushButton_food_add)
        install_shrinkable_tab_scroll(self, self.tabWidget)

    def _show_all_food_items(self) -> None:
        """Restore catalog order and clear dimming after the name filter is cleared."""
        self._apply_food_items_filter("")

    def _show_food_log_context_menu(self, position: QPoint) -> None:
        """Show context menu for food log table.

        Args:

        - `position` (`QPoint`): Position where context menu should appear.

        """
        selection_model = self.tableView_food_log.selectionModel()
        selected_indexes = selection_model.selectedIndexes() if selection_model else []
        unique_rows = {index.row() for index in selected_indexes}
        has_row_selection = bool(unique_rows) or self.tableView_food_log.currentIndex().isValid()
        if not has_row_selection:
            context_menu = QMenu(self)
            refresh_action = add_refresh_action(context_menu)
            export_action, export_excel_action = add_export_actions(context_menu)
            apply_leading_chrome_icons(context_menu)
            action = context_menu.exec_(self.tableView_food_log.mapToGlobal(position))
            if action == refresh_action:
                self.update_food_data()
            elif action == export_action:
                self.on_export_csv()
            elif action == export_excel_action:
                self.on_export_excel()
            return

        # Check if multiple rows are selected
        multiple_rows_selected = len(unique_rows) > 1
        selected_food_log_ids = self._get_selected_row_ids("food_log")

        # Calculate total calories from selected rows
        total_calories = 0.0
        if multiple_rows_selected:
            view_model = self.tableView_food_log.model()
            if view_model is not None:
                for row in unique_rows:
                    row_index = view_model.index(row, 0)
                    if is_food_day_or_month_header(row_index):
                        continue
                    source_index, source_model = map_food_log_index_to_source(row_index)
                    if not isinstance(source_model, QStandardItemModel) or not source_index.isValid():
                        continue
                    data_row = source_index.row()
                    weight_text = source_model.item(data_row, 2).text() if source_model.item(data_row, 2) else ""
                    kcal_text = (
                        source_model.item(data_row, FOOD_LOG_COL_CALORIES).text()
                        if source_model.item(data_row, FOOD_LOG_COL_CALORIES)
                        else ""
                    )
                    total_calories += calculate_food_log_calories(
                        parse_food_log_number(weight_text),
                        parse_food_log_number(kcal_text),
                    )

        context_menu = QMenu(self)
        index = self.tableView_food_log.currentIndex()
        model = self.tableView_food_log.model()

        filter_by_name_action = None
        filter_by_date_action = None
        set_date_action = None
        set_date_plus_one_action = None
        set_date_minus_one_action = None
        name_value = ""
        date_value = ""

        if index.isValid() and model is not None and not is_food_day_or_month_header(index):
            date_raw = model.data(model.index(index.row(), FOOD_LOG_COL_DATE))
            date_value = str(date_raw).strip() if date_raw is not None else ""

        if (
            not multiple_rows_selected
            and index.isValid()
            and model is not None
            and not is_food_day_or_month_header(index)
        ):
            name_raw = model.data(model.index(index.row(), 0))
            name_value = str(name_raw).strip() if name_raw is not None else ""

            if date_value:
                set_date_action, set_date_plus_one_action, set_date_minus_one_action = add_date_in_main_field_actions(
                    context_menu
                )

        add_food_item_action = None
        add_food_item_no_weight_action = None
        if not multiple_rows_selected:
            add_separator(context_menu)
            add_food_item_action = context_menu.addAction("➕ Add to Food Items (with weight)")  # noqa: RUF001
            add_food_item_no_weight_action = context_menu.addAction("➕ Add to Food Items (without weight)")  # noqa: RUF001

        create_dish_action = None
        if multiple_rows_selected:
            add_separator(context_menu)
            create_dish_action = context_menu.addAction("🔀 Merge into recipe")

        add_separator(context_menu)
        ate_half_action = context_menu.addAction("🍽️ I ate half")
        ate_third_action = context_menu.addAction("🍽️ I ate a third")
        ate_two_thirds_action = context_menu.addAction("🍽️ I ate two thirds")
        ate_percent_action = context_menu.addAction("🍽️ I ate %…")

        analyze_day_macros_action = None
        fill_macros_action = None
        recalculate_macros_action = None
        period_macros_action = None
        selected_days = self._selected_food_log_days() if multiple_rows_selected else []
        if multiple_rows_selected and selected_days:
            menu_actions = macros_context_actions(selected_days, self._food_log_macros_statuses(selected_days))
            add_separator(context_menu)
            if menu_actions.fill_count:
                fill_macros_action = context_menu.addAction(f"📊 Fill in macros ({menu_actions.fill_count})")
            recalculate_macros_action = context_menu.addAction(
                f"📊 Recalculate macros ({menu_actions.recalculate_count})"
            )
            if menu_actions.period_from:
                period_macros_action = context_menu.addAction(
                    f"📊 Period macros ({menu_actions.period_from} … {menu_actions.period_to})"
                )
        elif date_value:
            add_separator(context_menu)
            analyze_day_macros_action = context_menu.addAction("📊 Analyze day macros (whole calendar day)")

        add_separator(context_menu)
        recalc_calories_ai_action = context_menu.addAction("🤖 Recalculate calories with AI")

        change_date_action = None
        ids_for_date_change: list[int] = list(selected_food_log_ids)
        if not ids_for_date_change:
            single_id = self._get_selected_row_id("food_log")
            if single_id is not None:
                ids_for_date_change = [single_id]
        if ids_for_date_change:
            add_separator(context_menu)
            change_date_action = add_labeled_action(context_menu, LABEL_SET_DATE_SELECTED, ICON_SET_DATE_SELECTED)

        add_separator(context_menu)
        refresh_action = add_refresh_action(context_menu)
        export_action, export_excel_action = add_export_actions(context_menu)
        export_json_action = context_menu.addAction("📤 Export selected as JSON")

        if multiple_rows_selected:
            add_info_action(context_menu, f"📊 Total calories: {total_calories:.1f} kcal")

        begin_filters_block(context_menu)
        if name_value:
            filter_by_name_action = add_filter_action(context_menu, LABEL_FILTER_BY_NAME)
        if date_value:
            filter_by_date_action = add_filter_action(context_menu, LABEL_FILTER_BY_DATE)
        clear_filters_action = add_clear_filters_action(context_menu)

        delete_action = add_delete_action(context_menu)
        apply_leading_chrome_icons(context_menu)
        action = context_menu.exec_(self.tableView_food_log.mapToGlobal(position))

        # Process the action only if it was actually selected (not None)
        if action is None:
            # User clicked outside the menu or pressed Esc - do nothing
            return

        # Temporarily disconnect the context menu signal to prevent recursive calls
        self.tableView_food_log.customContextMenuRequested.disconnect()

        try:
            if action == refresh_action:
                self.update_food_data()
            elif action == filter_by_name_action and name_value:
                self._filter_food_log_by_column(0, name_value)
            elif action == filter_by_date_action and date_value:
                self._filter_food_log_by_column(FOOD_LOG_COL_DATE, date_value.strip()[:10])
            elif action == clear_filters_action:
                self.clear_filter()
            elif action == set_date_action and date_value:
                self._set_date_from_table(date_value)
            elif action == set_date_plus_one_action and date_value:
                self._set_date_from_table_plus_one_day(date_value)
            elif action == set_date_minus_one_action and date_value:
                self._set_date_from_table_minus_one_day(date_value)
            elif action == add_food_item_action:
                self._add_food_item_from_log_record(include_weight=True)
            elif action == add_food_item_no_weight_action:
                self._add_food_item_from_log_record(include_weight=False)
            elif action == create_dish_action:
                self._merge_selected_into_recipe()
            elif action == ate_half_action:
                self._apply_eaten_fraction_to_selected_food_log(ATE_HALF)
            elif action == ate_third_action:
                self._apply_eaten_fraction_to_selected_food_log(ATE_THIRD)
            elif action == ate_two_thirds_action:
                self._apply_eaten_fraction_to_selected_food_log(ATE_TWO_THIRDS)
            elif action == ate_percent_action:
                self._prompt_eaten_percent_and_apply()
            elif analyze_day_macros_action is not None and action == analyze_day_macros_action and date_value:
                self._open_day_macros_dialog(date_value.strip()[:10])
            elif fill_macros_action is not None and action == fill_macros_action:
                self._fill_selected_day_macros(selected_days)
            elif recalculate_macros_action is not None and action == recalculate_macros_action:
                self._start_day_macros_queue(selected_days)
            elif period_macros_action is not None and action == period_macros_action:
                self._open_selected_period_macros(selected_days)
            elif action == recalc_calories_ai_action:
                self._recalculate_selected_food_log_calories_with_ai()
            elif action == delete_action:
                # Perform the deletion
                if multiple_rows_selected:
                    self._delete_selected_food_log_rows(selected_food_log_ids)
                else:
                    self.delete_record("food_log")
            elif change_date_action is not None and action == change_date_action:
                self._set_date_for_selected_food_log_records(
                    ids_for_date_change,
                    initial_date=date_value or None,
                )
            elif action == export_action:
                self.on_export_csv()
            elif action == export_excel_action:
                self.on_export_excel()
            elif action == export_json_action:
                self.on_export_food_log_json()
        finally:
            # Reconnect the context menu signal after a short delay
            QTimer.singleShot(100, self._reconnect_context_menu)

    def _show_food_translate_preview(
        self,
        names: list[str],
        response_text: str,
        *,
        unique_names_limit: int,
        filled_from_existing: int = 0,
    ) -> None:
        """Parse BotHub TSV, show preview table, and apply on user confirmation."""
        translations = parse_food_translate_response(response_text)
        if not translations:
            preview = response_text.strip()[:300]
            message_box.warning(
                self,
                "AI Response",
                f"Could not parse BotHub response.\n\nExpected TSV: Name<TAB>EnglishName\n\nResponse:\n{preview}",
            )
            return

        dialog = FoodTranslatePreviewDialog(
            self,
            names,
            translations,
            unique_names_limit,
            filled_from_existing=filled_from_existing,
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            if filled_from_existing > 0:
                self._report_food_translate_completion(
                    prefix=(
                        f"Filled English names for {filled_from_existing} unique food name(s) "
                        "from existing translations in the database."
                    ),
                )
            return

        to_apply = dialog.get_translations_to_apply()
        if not to_apply:
            prefix = ""
            if filled_from_existing > 0:
                prefix = (
                    f"Filled English names for {filled_from_existing} unique food name(s) "
                    "from existing translations in the database."
                )
            message_box.information(self, "Translate with AI", "No translations selected to apply.")
            self._report_food_translate_completion(prefix=prefix)
            return

        prefix_parts: list[str] = []
        if filled_from_existing > 0:
            prefix_parts.append(
                f"Filled English names for {filled_from_existing} unique food name(s) "
                "from existing translations in the database."
            )
        self._commit_food_translate_translations(
            to_apply,
            prefix="\n\n".join(prefix_parts) if prefix_parts else "",
        )

    def _show_kcal_per_day_context_menu(self, position: QPoint) -> None:
        """Show context menu for the Daily calories & macros stats table.

        Period commands cover every day currently shown in the table. A click on one
        row adds the same View / Recalculate / Analyze command as the food-log total button.

        """
        displayed_days = self._kcal_per_day_displayed_days()
        focused_day = self._kcal_per_day_focused_day(position)
        status_days = [*displayed_days, focused_day] if focused_day else displayed_days
        menu_actions = macros_context_actions(
            displayed_days,
            self._food_log_macros_statuses(status_days),
            focused_day=focused_day,
        )
        context_menu = QMenu(self)
        day_action = context_menu.addAction(menu_actions.day_label) if menu_actions.day_label else None
        fill_action = None
        recalculate_action = None
        period_action = None
        if menu_actions.recalculate_count:
            if day_action is not None:
                add_separator(context_menu)
            if menu_actions.fill_count:
                fill_action = context_menu.addAction(f"📊 Fill in macros ({menu_actions.fill_count})")
            recalculate_action = context_menu.addAction(f"📊 Recalculate macros ({menu_actions.recalculate_count})")
            if menu_actions.period_from:
                period_action = context_menu.addAction(
                    f"📊 Period macros ({menu_actions.period_from} … {menu_actions.period_to})"
                )
        if day_action is not None or recalculate_action is not None:
            add_separator(context_menu)
        refresh_action = context_menu.addAction("🔄 Update table and chart")
        export_excel_action = context_menu.addAction("📊 Export to Excel")
        apply_leading_chrome_icons(context_menu)
        action = context_menu.exec_(self.tableView_kcal_per_day.mapToGlobal(position))
        if day_action is not None and action == day_action:
            self._on_food_log_day_total_macros(focused_day)
        elif fill_action is not None and action == fill_action:
            self._fill_selected_day_macros(displayed_days)
        elif recalculate_action is not None and action == recalculate_action:
            self._start_day_macros_queue(displayed_days)
        elif period_action is not None and action == period_action:
            self._open_selected_period_macros(displayed_days)
        elif action == refresh_action:
            self.on_food_stats_update()
        elif action == export_excel_action:
            self.on_export_food_stats_excel()

    def _show_kcal_with_ai_context_menu(self, position: QPoint) -> None:
        """Show context menu for the kcal AI button (manual entry helpers)."""
        context_menu = QMenu(self)
        portion_weight_action = context_menu.addAction("🤖 Determine portion weight from calories")
        global_pos: QPoint = self.pushButton_kcal_with_ai.mapToGlobal(position)
        action = context_menu.exec_(global_pos)
        if action == portion_weight_action:
            self.on_portion_weight_with_ai_from_calories()

    def _show_range_macros_dialog(self, date_from: str, date_to: str) -> None:
        if self.db_manager is None:
            return
        day_hashes = self._range_day_hash_pairs(
            self.db_manager.get_dates_with_food_log_between(date_from, date_to),
        )
        current_hash = food_range_input_hash(day_hashes)
        analysis = self.db_manager.get_food_range_nutrition_analysis(date_from, date_to)
        if analysis is None:
            status = DayMacrosStatus.MISSING
        elif analysis.input_hash == current_hash:
            status = DayMacrosStatus.OK
        else:
            status = DayMacrosStatus.STALE
        dialog = RangeMacrosDialog(
            self,
            date_from,
            date_to,
            analysis,
            status,
            local_language_label=get_apps_local_language_display_name(self._app_config),
        )
        self._range_macros_dialog = dialog
        dialog.refresh_requested.connect(lambda: self._run_range_macros_request(date_from, date_to))
        dialog.delete_requested.connect(lambda: self._delete_range_macros_analysis(date_from, date_to))
        dialog.finished.connect(lambda *_args: self._clear_range_macros_dialog(dialog))
        # Missing or stale period summaries are refreshed; an up-to-date cache is shown as-is.
        if status in {DayMacrosStatus.MISSING, DayMacrosStatus.STALE}:
            QTimer.singleShot(0, lambda: self._run_range_macros_request(date_from, date_to))
        dialog.exec()

    def _start_bothub_worker(
        self,
        prompt_text: str,
        on_success: Callable[[str], None],
        *,
        images: list[tuple[bytes, str]] | None = None,
        image: tuple[bytes, str] | None = None,
        toast_message: str = "Requesting BotHub…",
        on_cancelled: Callable[[], None] | None = None,
        offer_retry: bool = True,
    ) -> bool:
        """Run BotHub chat completion in a background worker."""
        return run_bothub_request(
            self,
            self._app_config,
            prompt_text,
            on_success,
            images=images,
            image=image,
            toast_message=toast_message,
            is_busy=lambda: self._bothub_state.worker is not None,
            state=self._bothub_state,
            on_cancelled=on_cancelled,
            offer_retry=offer_retry,
        )

    def _start_day_macros_queue(self, dates: list[str], *, open_day_when_done: str | None = None) -> None:
        """Queue day macros AI requests for `dates` (unique, non-empty log days)."""
        if self.db_manager is None or not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return
        if self._bothub_state.worker is not None:
            message_box.warning(self, "Busy", "Wait for the current BotHub request to finish.")
            return
        unique_dates: list[str] = []
        seen: set[str] = set()
        for day in dates:
            if not day or day in seen:
                continue
            seen.add(day)
            if not self.db_manager.get_food_day_log_lines(day):
                continue
            unique_dates.append(day)
        if not unique_dates:
            message_box.information(self, "Macros analysis", "No days to analyze in the selected range.")
            return
        self._macros_analysis_queue = unique_dates
        self._macros_analysis_done = 0
        self._macros_analysis_failed = []
        self._macros_open_day_after_queue = (open_day_when_done or "").strip()[:10] or None
        # Keep collapse/expand across sequential day-analysis toasts in this queue.
        self._bothub_state.toast_pin_chain = True
        self._bothub_state.toast_pinned = None
        if self._day_macros_dialog is not None:
            self._day_macros_dialog.set_busy(busy=True)
        self._run_next_day_macros_request()

    def _step_food_heatmap_period(self, step: int) -> None:
        """Move the heatmap period combo. Newest periods sit at the top."""
        toolbar = self._food_chart_toolbar
        combo = toolbar.combo_period if toolbar is not None else None
        if combo is None or self._current_food_chart_mode() != "heatmap":
            return
        index = combo.currentIndex() - step
        if 0 <= index < combo.count():
            combo.setCurrentIndex(index)

    def _stop_background_food_translate_timer(self) -> None:
        """Cancel the silent translate debounce timer."""
        self._bg_food_translate_timer.stop()

    def _sync_ai_screenshot_fab_from_settings(self) -> None:
        """Show FAB only on the Food tab when the window is visible and enabled."""
        fab = self._ai_screenshot_fab
        if fab is None:
            return
        # Minimized Food keeps a previously shown FAB (see hideEvent); do not toggle here.
        if self.isMinimized():
            return
        if self._ai_screenshot_fab_should_show():
            fab.show_for_food()
        else:
            fab.hide_for_food()

    def _sync_food_chart_toolbar_mode(self) -> None:
        """Show range vs compare toolbar slots for the active food chart type."""
        toolbar = self._food_chart_toolbar
        if toolbar is None:
            return
        mode = self._current_food_chart_mode()
        if mode == "compare_last":
            toolbar.set_mode("compare_last", show_extra=True)
        elif mode == "compare_same":
            toolbar.set_mode("compare_same", show_extra=True)
        elif mode == "heatmap":
            toolbar.set_mode("heatmap", show_extra=True)
        else:
            toolbar.set_mode("range", show_extra=False)
        self._sync_food_heatmap_period_choices(heatmap=mode == "heatmap")
        self._sync_food_heatmap_year_nav_buttons()

    def _sync_food_heatmap_period_choices(self, *, heatmap: bool) -> None:
        """Swap Days/Months/Years for Last 365 / years when entering heatmap mode."""
        toolbar = self._food_chart_toolbar
        if toolbar is None or toolbar.combo_period is None:
            return
        combo = toolbar.combo_period
        if heatmap == self._food_heatmap_mode_active:
            return
        if heatmap:
            self._food_range_period_label = combo.currentText() or "Months"
            metric = self._food_compare_metric_key()
            recorded = daily_metric_recorded(self._food_daily_points_for_metric(metric), metric)
            toolbar.set_period_choices(
                heatmap_period_choices(metric_years(recorded)),
                current=self._food_heatmap_period_label,
            )
        else:
            self._food_heatmap_period_label = combo.currentText() or LAST_365_LABEL
            toolbar.set_period_choices(range_period_choices(), current=self._food_range_period_label)
        self._food_heatmap_mode_active = heatmap

    def _sync_food_heatmap_year_nav_buttons(self) -> None:
        """Enable heatmap period arrows only when another period is available."""
        toolbar = self._food_chart_toolbar
        if toolbar is None:
            return
        combo = toolbar.combo_period
        prev_btn = toolbar.button_prev_year
        next_btn = toolbar.button_next_year
        if combo is None or prev_btn is None or next_btn is None:
            return
        if self._current_food_chart_mode() != "heatmap":
            prev_btn.setEnabled(False)
            next_btn.setEnabled(False)
            return
        index = combo.currentIndex()
        prev_btn.setEnabled(index < combo.count() - 1)
        next_btn.setEnabled(index > 0)

    def _transform_food_log_data(
        self, rows: list[list], *, append_state: bool = False, db_totals: bool = True
    ) -> list[list]:
        """Transform food_log rows for table display with colors and daily totals.

        Args:

        - `rows` (`list[list]`): Food log rows to display.
        - `append_state` (`bool`): Whether to continue colors from the previous page.
          Defaults to `False`.
        - `db_totals` (`bool`): Whether the daily total column reads whole-day totals
          from the database. Set to `False` for filtered views. Defaults to `True`.

        Returns:

        - `list[list]`: Rows ready for the table model.

        """
        date_to_color: dict[str, QColor] = dict(self._food_log_date_color_map) if append_state else {}
        dates_with_totals: set[str] = set(self._food_log_dates_with_totals) if append_state else set()
        color_index: int = len(date_to_color)

        date_to_total_calories = self._food_log_daily_totals(rows, from_database=db_totals)

        transformed_rows: list[list] = []
        for row in rows:
            calories_per_100g = row[3]
            date_str = row[1]

            if date_str not in date_to_color:
                date_to_color[date_str] = day_band_color(color_index)
                color_index += 1

            # Keep "0" visible for zero-kcal drinks (water); do not use truthiness.
            calories_display = "" if calories_per_100g is None else f"{float(calories_per_100g):g}"

            is_first_of_day = date_str not in dates_with_totals
            if is_first_of_day:
                dates_with_totals.add(date_str)

            total_per_day = date_to_total_calories.get(date_str, 0.0)
            total_per_day_display = f"{total_per_day:.1f}" if is_first_of_day else ""
            row_kcal = calculate_food_log_calories(
                parse_food_log_number(row[2]),
                parse_food_log_number(calories_per_100g),
            )

            transformed_row = [
                row[4],
                "1" if row[6] == 1 else "",
                row[2],
                calories_display,
                f"{row_kcal:.1f}",
                row[1],
                row[5],
                total_per_day_display,
            ]
            date_color = date_to_color.get(date_str, QColor(255, 255, 255))
            transformed_row.extend([row[0], date_color])
            transformed_rows.append(transformed_row)

        self._food_log_date_color_map = date_to_color
        self._food_log_dates_with_totals = dates_with_totals
        return transformed_rows

    def _update_add_button_appearance(self) -> None:
        """Update the appearance of the add button based on whether it's a drink or food."""
        is_drink = self.checkBox_food_is_drink.isChecked()
        self.pushButton_food_add.setStyleSheet(button_cta_cyan_qss())
        if is_drink:
            self.pushButton_food_add.setText("Add drink")
            apply_lucide_button_icon(self.pushButton_food_add, "coffee")
        else:
            self.pushButton_food_add.setText("Add food")
            apply_lucide_button_icon(self.pushButton_food_add, "utensils")

    def _update_autocomplete_data(self) -> None:
        """Update autocomplete data from database."""
        if not self._validate_database_connection():
            return

        if self.db_manager is None:
            return

        try:
            log_names = self.db_manager.get_recent_food_names_for_autocomplete(self.name_autocomplete_log_limit)
            item_names = self.db_manager.get_food_item_names_for_autocomplete()
            recipe_names = self.db_manager.get_recipe_names_for_autocomplete()
            # Catalog first so same-name log rows (e.g. half portion) keep the food-items entry.
            merged_entries = database_manager.merge_food_autocomplete_entries(
                item_names,
                log_names,
                recipe_names,
            )

            if self.food_completer_source_model is not None:
                self.food_completer_source_model.clear()
                for entry in merged_entries:
                    self.food_completer_source_model.appendRow(make_food_autocomplete_item(entry))
                self.food_completer_proxy.invalidateFilter()

        except Exception:
            logger.exception("Error updating autocomplete data")

    def _update_clear_filter_button_visibility(self) -> None:
        """Show the clear-filter button only while a food log filter is active."""
        self.pushButton_clear_filter.setVisible(self._food_log_filter_is_active())
        sync_food_log_filter_button(self)

    def _update_date_filter_controls_enabled(self, *_args: object) -> None:
        """Enable date edits only while the Use date checkbox is checked."""
        enabled = self.checkBox_use_date_filter.isChecked()
        self.label_filter_date.setEnabled(enabled)
        self.label_filter_to.setEnabled(enabled)
        self.dateEdit_filter_from.setEnabled(enabled)
        self.dateEdit_filter_to.setEnabled(enabled)

    def _update_drinks_chart(self) -> None:
        """Update the drinks chart with data from database."""
        if not self._validate_database_connection():
            logger.warning("Database connection not available for updating drinks chart")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Get date range from UI
            date_from = self.dateEdit_food_stats_from.date().toString("yyyy-MM-dd")
            date_to = self.dateEdit_food_stats_to.date().toString("yyyy-MM-dd")
            period = self.comboBox_food_stats_period.currentText()

            # Get drinks weight data for the selected period
            weight_data = self.db_manager.get_drinks_weight_per_day()

            # Filter data by date range
            filtered_data = []
            for row in weight_data:
                date_str = str(row[0]) if row[0] is not None else ""
                weight_grams = row[1] if row[1] is not None else 0.0

                if date_from <= date_str <= date_to:
                    # Convert grams to liters (1 liter = 1000 grams)
                    weight_liters = weight_grams / 1000.0
                    filtered_data.append((date_str, weight_liters))

            # Group data by period
            grouped_data = self._group_data_by_period(filtered_data, period, "float")

            # Convert to list of tuples for chart
            chart_data = [(date, value) for date, value in grouped_data.items()]

            # Create chart configuration
            chart_config = {
                "title": f"Drinks Consumed ({period})",
                "xlabel": "Date",
                "ylabel": "Volume (liters)",
                "color": None,
                "show_stats": True,
                "stats_unit": "L",
                "period": period,
                "fill_zero_periods": False,
                "date_from": date_from,
                "date_to": date_to,
                "is_calories_chart": False,
                "label_mode": label_mode_from_combo(self),
            }

            # Create chart
            layout = self.scrollAreaWidgetContents_food_stats.layout()
            if layout is not None:
                self._create_chart(layout, chart_data, chart_config)

        except Exception as e:
            logger.exception("Error updating drinks chart")
            message_box.warning(self, "Chart Error", f"Failed to create drinks chart: {e}")

    def _update_food_calories_chart(self, kcal_data: list[list[Any]] | None = None) -> None:
        """Update the food calories chart with data from database.

        Args:

        - `kcal_data` (`list[list[Any]] | None`): Pre-loaded `get_calories_per_day` rows.
          Pass these when the caller already has them to avoid repeating the aggregate.
          Defaults to `None`.

        """
        if not self._validate_database_connection():
            logger.warning("Database connection not available for updating food calories chart")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Get date range from UI
            date_from = self.dateEdit_food_stats_from.date().toString("yyyy-MM-dd")
            date_to = self.dateEdit_food_stats_to.date().toString("yyyy-MM-dd")
            period = self.comboBox_food_stats_period.currentText()

            if kcal_data is None:
                kcal_data = self.db_manager.get_calories_per_day()

            # Filter data by date range
            filtered_data = []
            for row in kcal_data:
                date_str = str(row[0]) if row[0] is not None else ""
                calories = row[1] if row[1] is not None else 0.0

                if date_from <= date_str <= date_to:
                    filtered_data.append((date_str, calories))

            # Group data by period
            grouped_data = self._group_data_by_period(filtered_data, period, "float")

            # Convert to list of tuples for chart
            chart_data = [(date, value) for date, value in grouped_data.items()]

            # Create chart configuration
            chart_config = {
                "title": f"Calories Consumed ({period})",
                "xlabel": "Date",
                "ylabel": "Calories (kcal)",
                "color": None,
                "show_stats": True,
                "stats_unit": "kcal",
                "period": period,
                "fill_zero_periods": False,
                "date_from": date_from,
                "date_to": date_to,
                "is_calories_chart": True,
                "label_mode": label_mode_from_combo(self),
            }

            # Create chart
            layout = self.scrollAreaWidgetContents_food_stats.layout()
            if layout is not None:
                self._create_chart(layout, chart_data, chart_config)

        except Exception as e:
            logger.exception("Error updating food calories chart")
            message_box.warning(self, "Chart Error", f"Failed to create calories chart: {e}")

    def _update_food_heatmap_chart(self) -> None:
        """Draw the calendar heatmap for the selected Metric."""
        if not self._validate_database_connection() or self.db_manager is None:
            return
        metric = self._food_compare_metric_key()
        title_name, unit = _FOOD_METRIC_UNITS.get(metric, ("Calories", "kcal"))
        points = self._food_daily_points_for_metric(metric)
        recorded = daily_metric_recorded(points, metric)
        toolbar = self._food_chart_toolbar
        combo = self.comboBox_food_stats_period
        if toolbar is not None and combo is not None:
            current = combo.currentText() or LAST_365_LABEL
            self._food_heatmap_period_label = current
            toolbar.set_period_choices(heatmap_period_choices(metric_years(recorded)), current=current)
        selection: object = LAST_365_LABEL
        if combo is not None:
            data = combo.currentData()
            selection = data if data is not None else (combo.currentText() or LAST_365_LABEL)
        present_food_heatmap(
            self.verticalLayout_food_stats_content,
            recorded,
            selection=selection,
            metric=metric,
            metric_title=title_name,
            unit=unit,
        )
        self._sync_food_heatmap_year_nav_buttons()

    def _update_food_items_list(self) -> None:
        """Refresh food items list view with data from database."""
        if not self._validate_database_connection():
            logger.warning("Database manager not available or connection not open")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Get food items sorted by name
            food_items_data = self.db_manager.get_all_food_items()

            # Block signals during model update
            selection_model = self.listView_food_items.selectionModel()
            if selection_model:
                selection_model.blockSignals(True)  # noqa: FBT003

            # Update food items list model
            if self.food_items_list_model is not None:
                self.food_items_list_model.clear()
                for food_item_row in food_items_data:
                    food_name = food_item_row[1]  # name is at index 1
                    is_drink = (
                        parse_is_drink_cell(food_item_row[_FOOD_ITEM_COL_IS_DRINK])
                        if len(food_item_row) > _FOOD_ITEM_COL_IS_DRINK
                        else False
                    )
                    calories_per_100g = food_item_row[4]
                    default_portion_calories = food_item_row[6]

                    display_name = food_name.strip()
                    item = QStandardItem(display_name)
                    icon_lucide = None
                    if len(food_item_row) > _FOOD_ITEM_COL_ICON_LUCIDE:
                        raw_icon = food_item_row[_FOOD_ITEM_COL_ICON_LUCIDE]
                        if raw_icon is not None and str(raw_icon).strip():
                            icon_lucide = str(raw_icon).strip()
                    if display_name:
                        item.setIcon(
                            create_food_catalog_icon(
                                icon_lucide,
                                is_drink=is_drink,
                            )
                        )
                    local_label = ""
                    if calories_per_100g is not None and str(calories_per_100g).strip() != "":
                        with contextlib.suppress(TypeError, ValueError):
                            local_label = f"{float(calories_per_100g):g} kcal/100g"
                    elif default_portion_calories is not None and str(default_portion_calories).strip() != "":
                        with contextlib.suppress(TypeError, ValueError):
                            local_label = f"{float(default_portion_calories):g} kcal/portion"
                    if local_label:
                        item.setData(local_label, NAME_LOCAL_ROLE)
                    tooltip_parts = [food_name]
                    local = item.data(NAME_LOCAL_ROLE)
                    if local:
                        tooltip_parts.append(str(local))
                    item.setToolTip(" · ".join(tooltip_parts))
                    item.setData(self.food_items_list_model.rowCount(), _FOOD_ITEM_ORDER_ROLE)
                    self.food_items_list_model.appendRow(item)

            # Unblock signals
            if selection_model:
                selection_model.blockSignals(False)  # noqa: FBT003

            search = getattr(self, "lineEdit_food_items_search", None)
            filter_text = search.text().strip() if isinstance(search, QLineEdit) else ""
            if filter_text:
                self._apply_food_items_filter(filter_text)

        except Exception:
            logger.exception("Error updating food items list")

    def _update_food_log_list_status(self) -> None:
        """Show filter and pagination context for the food log table."""
        label = getattr(self, "_food_log_list_status_label", None)
        pagination = getattr(self, "_food_log_pagination", None)
        if label is None or pagination is None:
            return
        label.setText(
            format_list_view_status(
                filtered=self._food_log_filter_is_active(),
                loaded_count=pagination.loaded_count if pagination.loaded_count > 0 else None,
                has_more=pagination.has_more,
            )
        )

    def _update_food_log_selection_status(self, *_args: object) -> None:
        """Show selected food-log row count and calorie sum."""
        label = self._food_log_selection_status_label
        if label is None:
            return

        proxy_model = self.models.get("food_log")
        if proxy_model is None:
            label.setText("")
            return

        source_model = ultimate_food_log_source(proxy_model)
        if not isinstance(source_model, QStandardItemModel):
            label.setText("")
            return

        selection_model = self.tableView_food_log.selectionModel()
        if selection_model is None:
            label.setText("")
            return

        source_rows: list[int] = []
        seen_source_rows: set[int] = set()
        for proxy_index in selection_model.selectedIndexes():
            if is_food_day_or_month_header(proxy_index):
                continue
            source_index, mapped_model = map_food_log_index_to_source(proxy_index)
            if mapped_model is not source_model or not source_index.isValid():
                continue
            row = source_index.row()
            if row in seen_source_rows:
                continue
            seen_source_rows.add(row)
            source_rows.append(row)

        total_kcal = 0.0
        for row in source_rows:
            weight_item = source_model.item(row, FOOD_LOG_COL_WEIGHT)
            kcal_item = source_model.item(row, FOOD_LOG_COL_CALORIES)
            total_kcal += calculate_food_log_calories(
                parse_food_log_number(weight_item.text() if weight_item else ""),
                parse_food_log_number(kcal_item.text() if kcal_item else ""),
            )
        label.setText(format_food_log_selection_status(len(source_rows), total_kcal))

    def _update_food_log_table(self) -> None:
        """Update the food log table based on current display state."""
        if not self._validate_database_connection():
            logger.warning("Database connection not available for updating food log table")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            self._load_food_log_page(reset=True)
            self._connect_table_selection_signals()
            self._connect_table_auto_save_signals()
        except Exception as e:
            logger.exception("Error updating food log table")
            message_box.warning(self, "Database Error", f"Failed to update food log table: {e}")

    def _update_food_log_table_with_data(self, food_log_rows: list[list]) -> None:
        """Update the food log table with specific data (no pagination)."""
        if not self._validate_database_connection():
            logger.warning("Database connection not available for updating food log table")
            return

        try:
            self._reset_food_log_pagination_state()
            transformed_food_log_data = self._transform_food_log_data(
                food_log_rows, append_state=False, db_totals=False
            )
            sort_proxy = self._create_colored_food_log_table_model(
                transformed_food_log_data, self.table_config["food_log"][2]
            )
            if self._food_log_uses_flat_history():
                self.tableView_food_log.setModel(sort_proxy)
                self.tableView_food_log.clearSpans()
                self.models["food_log"] = sort_proxy
            else:
                day_proxy = install_food_day_headers(self.tableView_food_log, sort_proxy)
                day_proxy.set_calorie_thresholds(calorie_thresholds_from_config(self._app_config))
                self.models["food_log"] = day_proxy
                if not self._food_day_header_macros_bound:
                    header_delegate = food_day_header_delegate_for_view(self.tableView_food_log)
                    if header_delegate is not None:
                        header_delegate.macros_requested.connect(self._on_food_log_day_total_macros)
                        self._food_day_header_macros_bound = True
            self.tableView_food_log.setEditTriggers(
                QTableView.EditTrigger.DoubleClicked | QTableView.EditTrigger.EditKeyPressed
            )
            apply_food_log_column_visibility(self)
            set_food_log_empty_visible(self, visible=False)
            food_log_header = self.tableView_food_log.horizontalHeader()
            for i in range(food_log_header.count()):
                food_log_header.setSectionResizeMode(i, food_log_header.ResizeMode.Interactive)
            self._adjust_food_log_table_columns()
            self._layout_food_log_day_totals()
            self._food_log_pagination.record_first_page(len(food_log_rows), None, pagination_enabled=False)
            self._connect_table_selection_signals()
            self._connect_table_auto_save_signals()
        except Exception as e:
            logger.exception("Error updating food log table")
            message_box.warning(self, "Database Error", f"Failed to update food log table: {e}")

    def _update_food_weight_chart(self) -> None:
        """Update the food weight chart with data from database."""
        if not self._validate_database_connection():
            logger.warning("Database connection not available for updating food weight chart")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Get date range from UI
            date_from = self.dateEdit_food_stats_from.date().toString("yyyy-MM-dd")
            date_to = self.dateEdit_food_stats_to.date().toString("yyyy-MM-dd")
            period = self.comboBox_food_stats_period.currentText()

            # Get food weight data for the selected period
            weight_data = self.db_manager.get_food_weight_per_day()

            # Filter data by date range
            filtered_data = []
            for row in weight_data:
                date_str = str(row[0]) if row[0] is not None else ""
                weight_grams = row[1] if row[1] is not None else 0.0

                if date_from <= date_str <= date_to:
                    # Convert grams to kilograms
                    weight_kg = weight_grams / 1000.0
                    filtered_data.append((date_str, weight_kg))

            # Group data by period
            grouped_data = self._group_data_by_period(filtered_data, period, "float")

            # Convert to list of tuples for chart
            chart_data = [(date, value) for date, value in grouped_data.items()]

            # Create chart configuration
            chart_config = {
                "title": f"Food Weight Consumed (excluding drinks) ({period})",
                "xlabel": "Date",
                "ylabel": "Weight (kg)",
                "color": None,
                "show_stats": True,
                "stats_unit": "kg",
                "period": period,
                "fill_zero_periods": False,
                "date_from": date_from,
                "date_to": date_to,
                "is_calories_chart": False,
                "label_mode": label_mode_from_combo(self),
            }

            # Create chart
            layout = self.scrollAreaWidgetContents_food_stats.layout()
            if layout is not None:
                self._create_chart(layout, chart_data, chart_config)

        except Exception as e:
            logger.exception("Error updating food weight chart")
            message_box.warning(self, "Chart Error", f"Failed to create food weight chart: {e}")

    def _update_kcal_per_day_table(self, kcal_per_day_data: list[list[Any]] | None = None) -> None:
        """Update the combined daily calories & macros table.

        Args:

        - `kcal_per_day_data` (`list[list[Any]] | None`): Unused; kept for callers that
          previously passed pre-loaded rows. Defaults to `None`.

        """
        _ = kcal_per_day_data
        self._update_macros_analysis_table()

    def _update_macros_analysis_table(self) -> None:
        """Refresh the combined daily calories & macros table for the stats date range.

        Days match the calories chart (From/To with food-log calorie totals). Macros
        columns are filled when analysis exists, otherwise shown as dashes.

        """
        if not hasattr(self, "tableView_kcal_per_day"):
            return
        if not self._validate_database_connection() or self.db_manager is None:
            return
        date_from = self.dateEdit_food_stats_from.date().toString("yyyy-MM-dd")
        date_to = self.dateEdit_food_stats_to.date().toString("yyyy-MM-dd")
        analyses = {
            row.date: row for row in self.db_manager.get_food_day_nutrition_analyses_between(date_from, date_to)
        }
        calories_by_day: dict[str, float] = {}
        for row in self.db_manager.get_calories_per_day():
            day = str(row[0] or "")[:10]
            if not day or day < date_from or day > date_to:
                continue
            try:
                calories_by_day[day] = float(row[1] or 0.0)
            except (ValueError, TypeError):
                calories_by_day[day] = 0.0
        chart_dates = sorted(calories_by_day, reverse=True)
        transformed_data: list[list[str]] = []
        calorie_values: list[float | None] = []
        macro_tones: list[tuple[MacroTone, MacroTone, MacroTone, MacroTone, MacroTone] | None] = []
        for day in chart_dates:
            analysis = analyses.get(day)
            calories = calories_by_day[day]
            if analysis is None:
                values = [day, f"{calories:.1f}", "—", "—", "—", "—", "—", ""]
                tones = None
            else:
                note = analysis.verdict.strip()
                if analysis.notes.strip():
                    note = f"{note}\n{analysis.notes}".strip() if note else analysis.notes.strip()
                fiber_text = "—" if analysis.fiber_g is None else f"{analysis.fiber_g:.1f}"
                values = [
                    day,
                    f"{calories:.1f}",
                    f"{analysis.protein_g:.1f}",
                    f"{analysis.fat_g:.1f}",
                    f"{analysis.carb_g:.1f}",
                    fiber_text,
                    f"{analysis.kcal:.0f}",
                    note,
                ]
                tones = (
                    macro_tone(analysis.protein_g, analysis.norm_protein_g),
                    macro_tone(analysis.fat_g, analysis.norm_fat_g),
                    macro_tone(analysis.carb_g, analysis.norm_carb_g),
                    fiber_tone(analysis.fiber_g, analysis.norm_fiber_g),
                    macro_tone(analysis.kcal, analysis.norm_kcal),
                )
            transformed_data.append(values)
            calorie_values.append(calories)
            macro_tones.append(tones)

        self.models["kcal_per_day"] = self._create_colored_kcal_per_day_table_model(
            transformed_data,
            self.table_config["kcal_per_day"][2],
            calorie_values=calorie_values,
            macro_tones=macro_tones,
        )
        self.tableView_kcal_per_day.setModel(self.models["kcal_per_day"])
        self.tableView_kcal_per_day.setColumnHidden(_STATS_DAY_NOTES_COLUMN, True)  # noqa: FBT003
        header = self.tableView_kcal_per_day.horizontalHeader()
        for i in range(header.count()):
            header.setSectionResizeMode(i, header.ResizeMode.Interactive)
        self._adjust_kcal_per_day_table_columns()
        if self.label_macros_notes is not None:
            self.label_macros_notes.clear()

    def _update_macros_chart(self) -> None:
        """Plot protein, fat, or carb totals from saved day analyses."""
        nutrient = self._macros_chart_nutrient
        if nutrient is None:
            return
        if not self._validate_database_connection() or self.db_manager is None:
            return
        try:
            date_from = self.dateEdit_food_stats_from.date().toString("yyyy-MM-dd")
            date_to = self.dateEdit_food_stats_to.date().toString("yyyy-MM-dd")
            period = self.comboBox_food_stats_period.currentText()
            analyses = self.db_manager.get_food_day_nutrition_analyses_between(date_from, date_to)
            attr = {"protein": "protein_g", "fat": "fat_g", "carb": "carb_g"}[nutrient]
            filtered: list[tuple[str, str | int | float]] = [(row.date, float(getattr(row, attr))) for row in analyses]
            grouped = self._group_data_by_period(filtered, period, "float")
            chart_data = list(grouped.items())
            titles = {"protein": "Protein", "fat": "Fat", "carb": "Carbohydrates"}
            colors = {"protein": "firebrick", "fat": "goldenrod", "carb": "seagreen"}
            chart_config = {
                "title": f"{titles[nutrient]} ({period})",
                "xlabel": "Date",
                "ylabel": f"{titles[nutrient]} (g)",
                "color": colors[nutrient],
                "show_stats": True,
                "stats_unit": "g",
                "period": period,
                "fill_zero_periods": False,
                "date_from": date_from,
                "date_to": date_to,
                "is_calories_chart": False,
                "label_mode": label_mode_from_combo(self),
            }
            layout = self.scrollAreaWidgetContents_food_stats.layout()
            if layout is not None:
                self._create_chart(layout, chart_data, chart_config)
        except Exception as e:
            logger.exception("Error updating macros chart")
            message_box.warning(self, "Chart Error", f"Failed to create macros chart: {e}")

    def _update_macros_status_label(self) -> None:
        """Show today's macros analysis status next to the Today summary."""
        label = self.label_macros_status
        if label is None:
            return
        if getattr(self, "db_manager", None) is None or not self._validate_database_connection():
            label.setText("")
            return
        day = QDate.currentDate().toString("yyyy-MM-dd")
        analysis = self.db_manager.get_food_day_nutrition_analysis(day)
        current_hash = self.db_manager.get_food_day_input_hash(day)
        status = resolve_day_macros_status(analysis, current_hash)
        if status is DayMacrosStatus.MISSING:
            if self.db_manager.get_food_day_log_lines(day):
                label.setText("Macros: not analyzed")
            else:
                label.setText("")
            return
        if status is DayMacrosStatus.STALE:
            label.setText("Macros: stale — refresh")
            return
        if analysis is None:
            label.setText("")
            return
        fiber_bit = "" if analysis.fiber_g is None else f" · Fi {analysis.fiber_g:.0f}"
        label.setText(
            f"P {analysis.protein_g:.0f} · F {analysis.fat_g:.0f} · C {analysis.carb_g:.0f}{fiber_bit} g",
        )

    def _write_food_log_transfer_json(self, items: list[FoodLogTransferItem]) -> None:
        """Ask for a save path / folder and write transfer JSON for `items`."""
        try:
            by_date = group_items_by_date(items)
            if len(by_date) == 1:
                day = next(iter(by_date))
                suggested = transfer_filename_for_date(day)
                filename, _selected = QFileDialog.getSaveFileName(
                    self,
                    "Export food log JSON",
                    suggested,
                    "Food log JSON (*.json);;All files (*)",
                )
                if not filename:
                    return
                path = Path(filename)
                if path.suffix.lower() != ".json":
                    path = path.with_suffix(".json")
                written = write_transfer_files(items, single_path=path)
            else:
                directory_str = QFileDialog.getExistingDirectory(
                    self,
                    "Choose folder for food-log JSON files (one per date)",
                )
                if not directory_str:
                    return
                written = write_transfer_files(items, directory=Path(directory_str))
        except (OSError, TypeError, ValueError) as exc:
            logger.exception("Food log JSON export failed")
            message_box.warning(self, "Export", f"Failed to export JSON: {exc}")
            return
        names = ", ".join(path.name for path in written[:_FOOD_LOG_JSON_EXPORT_NAME_PREVIEW])
        suffix = "…" if len(written) > _FOOD_LOG_JSON_EXPORT_NAME_PREVIEW else ""
        toast = toast_notification.ToastNotification(
            f"Exported {len(items)} item(s) to {len(written)} file(s): {names}{suffix}",
            duration=3000,
            parent=self,
        )
        toast.present()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, *, hide_on_close: bool = False, presentation_mode: bool = False) -> None
```

_No docstring provided._

<details>
<summary>Code:</summary>

```python
def __init__(self, *, hide_on_close: bool = False, presentation_mode: bool = False) -> None:  # noqa: D107
        super().__init__()
        self.presentation_mode = presentation_mode
        self._apply_fluent_window_chrome()
        self.setupUi(self)
        self._macros_analysis_queue: list[str] = []
        self._macros_analysis_done = 0
        self._macros_analysis_failed: list[str] = []
        self._macros_chart_nutrient: Literal["protein", "fat", "carb"] | None = None
        self._food_chart_mode: str = "calories"
        self._food_chart_radios: dict[str, QRadioButton] = {}
        self._food_chart_toolbar: ChartToolbar | None = None
        self._food_metric_combo: QComboBox | None = None
        self._food_heatmap_mode_active: bool = False
        self._food_heatmap_period_label: str = LAST_365_LABEL
        self._food_range_period_label: str = "Months"
        self._macros_open_range_after_queue = False
        self._macros_pending_range: tuple[str, str] | None = None
        self._macros_open_day_after_queue: str | None = None
        self._day_macros_dialog: DayMacrosDialog | None = None
        self._range_macros_dialog: RangeMacrosDialog | None = None
        self.label_macros_status: QLabel | None = None
        self.label_macros_notes: QLabel | None = None
        # Chart shell / status bar may fire during `_setup_ui`; keep these ready first.
        self.db_manager: database_manager.DatabaseManager | None = None
        self._app_config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        self.models: dict[str, QAbstractItemModel | None] = {
            "food_log": None,
            "kcal_per_day": None,
        }
        self._food_log_pagination = ScrollPagination()
        self._food_log_dates_with_totals: set[str] = set()
        self._food_log_date_color_map: dict[str, QColor] = {}
        self._food_day_header_macros_bound = False
        self._food_items_list_delegate_installed = False
        self._food_log_list_status_label: QLabel | None = None
        self._food_log_selection_status_label: QLabel | None = None
        self._food_log_selection_selection_model = None
        initial_count, load_more_count = get_apps_list_limits(self._app_config)
        self.count_food_records_to_show: int = initial_count
        self.food_log_load_more_count: int = load_more_count
        self.name_autocomplete_log_limit: int = initial_count
        self.show_all_food_records: bool = False
        self._setup_ui()
        self._finish_fluent_window_chrome()
        install_food_layout_chrome(self)
        install_food_entry_chrome(self)

        apply_window_icon(self)

        self._init_hide_on_close(hide_on_close=hide_on_close)

        # Initialize core attributes
        self._is_closing = False
        self._ai_screenshot_fab: FoodAiScreenshotFab | None = None
        self._ai_image_drop_zone: ImagePicker | None = None

        # Food items list model
        self.food_items_list_model: QStandardItemModel | None = None

        # Dialog state to prevent multiple dialogs
        self._food_item_dialog_open: bool = False
        self._bothub_state = BothubRequestState()
        self._bg_food_translate_state = BothubRequestState()
        self._bg_food_icons_state = BothubRequestState()
        self._bg_food_translate_timer = QTimer(self)
        self._bg_food_translate_timer.setSingleShot(True)
        self._bg_food_translate_timer.timeout.connect(self._on_background_food_translate_timer)
        self._name_filter_timer = QTimer(self)
        self._name_filter_timer.setSingleShot(True)
        self._name_filter_timer.setInterval(400)
        self._name_filter_timer.timeout.connect(self.apply_filter)

        # Table configuration mapping
        self.table_config: dict[str, tuple[QTableView, str, list[str]]] = {
            "food_log": (
                self.tableView_food_log,
                "food_log",
                [
                    "Name",
                    "Is Drink",
                    "Weight",
                    "kcal/100g",
                    "kcal",
                    "Date",
                    "English Name",
                    "Total per day",
                ],
            ),
            "kcal_per_day": (
                self.tableView_kcal_per_day,
                "kcal_per_day",
                list(_STATS_DAY_HEADERS),
            ),
        }

        # Define colors for different dates (expanded palette)

        # Chart configuration
        self.max_count_points_in_charts = 50

        # Initialize application
        self._init_database()
        self._setup_autocomplete()
        self._connect_signals()
        self._init_food_log_table_delegates()
        self._init_food_items_list()
        self.set_today_date()  # Set current date in dateEdit_food
        self.update_food_data()
        self._setup_window_size_and_position()

        # Initialize food stats date range with earliest date from database
        self._init_food_stats_dates()
        self._install_presentation_mode_ui()

        # Show once after this constructor returns, with columns already sized.
        QTimer.singleShot(0, self._finish_window_initialization)
```

</details>

### ⚙️ Method `apply_filter`

```python
def apply_filter(self, *_args: object) -> None
```

Reload the food log table from the database with the toolbar filters.

<details>
<summary>Code:</summary>

```python
def apply_filter(self, *_args: object) -> None:
        self._clear_food_log_table_filter()
        self._update_clear_filter_button_visibility()
        refresh_food_log_filter_chips(self)
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return
        self._update_food_log_table()
```

</details>

### ⚙️ Method `clear_filter`

```python
def clear_filter(self) -> None
```

Reset all food log toolbar filters and reload the table.

<details>
<summary>Code:</summary>

```python
def clear_filter(self) -> None:
        widgets = (
            self.comboBox_filter_type,
            self.lineEdit_filter_name,
            self.checkBox_use_date_filter,
            self.dateEdit_filter_from,
            self.dateEdit_filter_to,
        )
        for widget in widgets:
            widget.blockSignals(True)  # noqa: FBT003

        self.comboBox_filter_type.setCurrentIndex(0)
        self.lineEdit_filter_name.clear()
        self.checkBox_use_date_filter.setChecked(False)

        current_date: QDate = QDateTime.currentDateTime().date()
        self.dateEdit_filter_from.setDate(current_date.addMonths(-1))
        self.dateEdit_filter_to.setDate(current_date)

        for widget in widgets:
            widget.blockSignals(False)  # noqa: FBT003

        self._name_filter_timer.stop()
        self._clear_food_log_table_filter()
        self._update_date_filter_controls_enabled()
        self._update_clear_filter_button_visibility()
        refresh_food_log_filter_chips(self)
        self._update_food_log_table()
```

</details>

### ⚙️ Method `clear_food_log_date_filter`

```python
def clear_food_log_date_filter(self) -> None
```

Clear only the date-range filter chip.

<details>
<summary>Code:</summary>

```python
def clear_food_log_date_filter(self) -> None:
        self.checkBox_use_date_filter.blockSignals(True)  # noqa: FBT003
        self.checkBox_use_date_filter.setChecked(False)
        self.checkBox_use_date_filter.blockSignals(False)  # noqa: FBT003
        self._update_date_filter_controls_enabled()
        self.apply_filter()
```

</details>

### ⚙️ Method `clear_food_log_type_filter`

```python
def clear_food_log_type_filter(self) -> None
```

Clear only the food/drink type filter chip.

<details>
<summary>Code:</summary>

```python
def clear_food_log_type_filter(self) -> None:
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
        persist_food_splitter_sizes(self)
        persist_food_stats_splitter_sizes(self)
        self._stop_background_food_translate_timer()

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

Delete selected row from table using database manager methods.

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

        record_id = self._get_selected_row_id(table_name)
        if record_id is None:
            message_box.warning(self, "Error", "Select a record to delete")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Use appropriate database manager method
        success = False
        try:
            if table_name == "food_log":
                success = self.db_manager.delete_food_log_record(record_id)
        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to delete record: {e}")
            return

        if success:
            self.update_food_data()
        else:
            message_box.warning(self, "Error", f"Deletion failed in {table_name}")
```

</details>

### ⚙️ Method `hideEvent`

```python
def hideEvent(self, event: QHideEvent) -> None
```

Hide the floating AI screenshot control when Food is closed or hidden.

Minimizing Food keeps the floating button visible so meals can still be
captured while the tracker is in the background.

<details>
<summary>Code:</summary>

```python
def hideEvent(self, event: QHideEvent) -> None:  # noqa: N802
        super().hideEvent(event)
        if self.isMinimized():
            return
        fab = self._ai_screenshot_fab
        if fab is not None:
            fab.hide_for_food()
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
        if self._handle_ctrl_c_for_tables(event, [self.tableView_food_log]):
            return

        # Handle Enter key on various widgets to trigger add button
        if event.key() == Qt.Key.Key_Return or event.key() == Qt.Key.Key_Enter:
            focused_widget = QApplication.focusWidget()
            if focused_widget in (
                self.doubleSpinBox_food_calories,
                self.spinBox_food_weight,
                self.checkBox_food_is_drink,
                self.pushButton_food_add,
            ):
                self.pushButton_food_add.click()
                return

        # Handle Delete key on tableView_food_log to trigger delete button

        # Call parent implementation for other key events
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

### ⚙️ Method `on_add_as_text`

```python
def on_add_as_text(self) -> None
```

Open text input dialog and process entered food items.

<details>
<summary>Code:</summary>

```python
def on_add_as_text(self) -> None:
        if not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return
        self._open_text_input_dialog(self.dateEdit_food.date())
```

</details>

### ⚙️ Method `on_add_food_item`

```python
def on_add_food_item(self) -> None
```

Create a new food item via the edit dialog (prefilled from manual food entry form).

<details>
<summary>Code:</summary>

```python
def on_add_food_item(self) -> None:
        name = self.lineEdit_food_manual_name.text().strip()
        if not name:
            message_box.warning(self, "Error", "Enter food name")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            is_drink = self.checkBox_food_is_drink.isChecked()
            weight = float(self.spinBox_food_weight.value())
            calories_value = float(self.doubleSpinBox_food_calories.value())
            # Catalog items: keep 0 for drinks (water); food still treats 0 as empty.
            calories_per_100g = calories_per_100g_for_storage(calories_value, keep_zero=is_drink)

            prefill = database_manager.FoodLogItemByNameRow(
                name=name,
                name_en=None,
                is_drink=is_drink,
                calories_per_100g=calories_per_100g,
                weight=weight if weight > 0 else None,
            )

            dialog = FoodItemDialog(self, prefill, is_create=True)
            if dialog.exec() != QDialog.DialogCode.Accepted:
                return

            data = dialog.get_edited_data()
            if not self.db_manager.add_food_item(
                name=str(data["name"]),
                name_en=data["name_en"],
                is_drink=bool(data["is_drink"]),
                calories_per_100g=data["calories_per_100g"],
                default_portion_weight=data["default_portion_weight"],
                default_portion_calories=data["default_portion_calories"],
            ):
                message_box.warning(self, "Error", "Failed to add food item")
                return

            self.update_food_data()

        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to add food item: {e}")
```

</details>

### ⚙️ Method `on_add_food_log`

```python
def on_add_food_log(self) -> None
```

Insert a new food log record using database manager.

<details>
<summary>Code:</summary>

```python
def on_add_food_log(self) -> None:
        # Get values from UI
        food_name = capitalize_first_letter(self.lineEdit_food_manual_name.text())
        weight = self.spinBox_food_weight.value()
        calories = self.doubleSpinBox_food_calories.value()
        food_date = self.dateEdit_food.date().toString("yyyy-MM-dd")
        is_drink = self.checkBox_food_is_drink.isChecked()

        # Validate required fields
        if not food_name:
            message_box.warning(self, "Error", "Enter food name")
            return

        if weight <= 0:
            message_box.warning(self, "Error", "Weight is required")
            self.spinBox_food_weight.setFocus()
            self.spinBox_food_weight.selectAll()
            return

        # Validate the date
        if not self._is_valid_date(food_date):
            message_box.warning(self, "Error", "Invalid date format")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Persist the spinbox value as entered, including 0 kcal (e.g. water).
            calories_per_100g = calories_per_100g_for_storage(calories, keep_zero=True)

            # Reuse an existing English translation for the same food name, if any.
            known_translations = self.db_manager.lookup_existing_name_en_for_names([food_name])
            name_en = known_translations.get(food_name)

            # Use database manager method
            if self.db_manager.add_food_log_record(
                date=food_date,
                calories_per_100g=calories_per_100g,
                name=food_name,
                name_en=name_en,
                weight=weight,
                is_drink=is_drink,
            ):
                # Update UI - only food-related data
                self.update_food_data()

                # Clear form fields after successful addition
                self.lineEdit_food_manual_name.clear()
                self.spinBox_food_weight.setValue(0)
                self.doubleSpinBox_food_calories.setValue(0.0)
                self.checkBox_food_is_drink.setChecked(False)

                # Update button appearance and calories calculation
                self._update_add_button_appearance()
                self.update_calories_calculation()

                # Keep focus on food name field for next entry
                self.lineEdit_food_manual_name.setFocus()
                self._arm_background_food_translate_timer()

            else:
                message_box.warning(self, "Error", "Failed to add food log record")

        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to add food log record: {e}")
```

</details>

### ⚙️ Method `on_calorie_thresholds_setup`

```python
def on_calorie_thresholds_setup(self) -> None
```

Open the calorie-threshold setup dialog (Commands menu).

<details>
<summary>Code:</summary>

```python
def on_calorie_thresholds_setup(self) -> None:
        self._run_calorie_thresholds_setup()
```

</details>

### ⚙️ Method `on_check_problematic_records`

```python
def on_check_problematic_records(self) -> None
```

Filter food log table to show only problematic records.

<details>
<summary>Code:</summary>

```python
def on_check_problematic_records(self) -> None:
        if not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Get problematic records from database
            problematic_records = self.db_manager.get_problematic_food_records()

            if not problematic_records:
                message_box.information(self, "No Issues", "No problematic records found!")
                return

            # Update the food log table with only problematic records
            self._update_food_log_table_with_data(problematic_records)

            missing_weight = sum(1 for row in problematic_records if self._food_log_row_missing_weight(row))
            missing_calories = sum(1 for row in problematic_records if self._food_log_row_missing_calories(row))
            details = [
                f"Found {len(problematic_records)} problematic record(s).",
                f"• Missing or zero weight: {missing_weight}",
                f"• Missing calories (non-drink): {missing_calories}",
            ]
            message_box.information(self, "Problematic Records", "\n".join(details))

        except Exception as e:
            message_box.warning(self, "Error", f"Failed to check problematic records: {e}")
```

</details>

### ⚙️ Method `on_clear_food_manual_name`

```python
def on_clear_food_manual_name(self) -> None
```

Clear the food manual name input field.

<details>
<summary>Code:</summary>

```python
def on_clear_food_manual_name(self) -> None:
        self.lineEdit_food_manual_name.clear()
        # Reset drink checkbox and button appearance
        self.checkBox_food_is_drink.setChecked(False)
        self._update_add_button_appearance()
        # Move focus back to the cleared field
        self.lineEdit_food_manual_name.setFocus()
```

</details>

### ⚙️ Method `on_export_csv`

```python
def on_export_csv(self) -> None
```

Save current food log view as CSV (Excel is also offered).

<details>
<summary>Code:</summary>

```python
def on_export_csv(self) -> None:
        self._export_food_log_table(prefer="csv")
```

</details>

### ⚙️ Method `on_export_excel`

```python
def on_export_excel(self) -> None
```

Save current food log view as Excel (CSV is also offered).

<details>
<summary>Code:</summary>

```python
def on_export_excel(self) -> None:
        self._export_food_log_table(prefer="xlsx")
```

</details>

### ⚙️ Method `on_export_food_log_json`

```python
def on_export_food_log_json(self) -> None
```

Export selected food log rows to transfer JSON (one file per date).

<details>
<summary>Code:</summary>

```python
def on_export_food_log_json(self) -> None:
        self._export_selected_food_log_json()
```

</details>

### ⚙️ Method `on_export_food_stats_excel`

```python
def on_export_food_stats_excel(self) -> None
```

Export the Daily calories & macros stats table to Excel.

<details>
<summary>Code:</summary>

```python
def on_export_food_stats_excel(self) -> None:
        self._export_kcal_per_day_table(prefer="xlsx")
```

</details>

### ⚙️ Method `on_food_add_by_voice`

```python
def on_food_add_by_voice(self) -> None
```

Record speech, transcribe via BotHub, convert to food log TSV, then open preview dialog.

<details>
<summary>Code:</summary>

```python
def on_food_add_by_voice(self) -> None:
        self._run_food_add_by_voice()
```

</details>

### ⚙️ Method `on_food_add_with_ai`

```python
def on_food_add_with_ai(self, *, initial_image_path: str | None = None, initial_image_paths: list[str] | None = None) -> None
```

Collect text/images, call BotHub, then open food text dialog with AI result.

<details>
<summary>Code:</summary>

```python
def on_food_add_with_ai(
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
            self._open_text_input_dialog(self.dateEdit_food.date())
            return

        self._send_food_log_to_ai(
            source_dialog.get_raw_text(),
            source_dialog.get_images_bytes_and_mime(),
        )
```

</details>

### ⚙️ Method `on_food_analyze_macros`

```python
def on_food_analyze_macros(self) -> None
```

Fill missing/stale day macros for the current week, then open the week report.

An up-to-date week report is shown from the cache without calling BotHub again.

<details>
<summary>Code:</summary>

```python
def on_food_analyze_macros(self) -> None:
        if self.db_manager is None or not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return
        if self._bothub_state.worker is not None:
            message_box.warning(self, "Busy", "Wait for the current BotHub request to finish.")
            return
        date_from, date_to = calendar_week_bounds()
        log_dates = self.db_manager.get_dates_with_food_log_between(date_from, date_to)
        if not log_dates:
            message_box.information(
                self,
                "Analyze macros",
                f"No food log days in the current week ({date_from} … {date_to}).",
            )
            return
        targets = days_needing_macros(log_dates, self._food_log_macros_statuses(log_dates))
        if targets:
            self._queue_range_macros_then_show(date_from, date_to, targets)
            return
        self._show_range_macros_dialog(date_from, date_to)
```

</details>

### ⚙️ Method `on_food_item_double_clicked`

```python
def on_food_item_double_clicked(self, _index: QModelIndex) -> None
```

Handle double click on food item in the list view.

Args:

- `_index` (`QModelIndex`): Index of the double-clicked item.

<details>
<summary>Code:</summary>

```python
def on_food_item_double_clicked(self, _index: QModelIndex) -> None:
        # Prevent multiple dialogs from opening
        if self._food_item_dialog_open:
            return

        food_item = self._get_current_selected_food_item()
        if not food_item:
            return

        # Check if database manager is available and connection is open
        if not self._validate_database_connection():
            logger.warning("Database manager not available or connection not open")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Set dialog open flag
            self._food_item_dialog_open = True

            # Get food item data from food_items table
            food_item_data = self.db_manager.get_food_item_by_name(food_item)

            if food_item_data:
                dialog = FoodItemDialog(self, food_item_data, is_create=False)
            else:
                food_log_data = self.db_manager.get_food_log_item_by_name(food_item)
                if not food_log_data:
                    message_box.warning(
                        self,
                        "Error",
                        f"Food item '{food_item}' not found in database or food log!",
                    )
                    return
                dialog = FoodItemDialog(self, food_log_data, is_create=True)

            result = dialog.exec_()

            # Only process if dialog was accepted (not cancelled)
            if result == QDialog.DialogCode.Accepted:
                if hasattr(dialog, "delete_confirmed") and dialog.delete_confirmed:
                    if not isinstance(food_item_data, database_manager.FoodItemByNameRow):
                        return
                    food_id = food_item_data.id
                    if self.db_manager.delete_food_item(food_id):
                        message_box.information(self, "Success", f"Food item '{food_item}' deleted successfully!")
                        self.update_food_data()
                    else:
                        message_box.warning(self, "Error", f"Failed to delete food item '{food_item}'!")
                else:
                    edited_data = dialog.get_edited_data()
                    if food_item_data:
                        food_id = food_item_data.id
                        if self.db_manager.update_food_item(
                            food_item_id=food_id,
                            name=edited_data["name"],
                            name_en=edited_data["name_en"],
                            is_drink=edited_data["is_drink"],
                            calories_per_100g=edited_data["calories_per_100g"],
                            default_portion_weight=edited_data["default_portion_weight"],
                            default_portion_calories=edited_data["default_portion_calories"],
                        ):
                            message_box.information(
                                self, "Success", f"Food item '{edited_data['name']}' updated successfully!"
                            )
                            self.update_food_data()
                        else:
                            message_box.warning(self, "Error", f"Failed to update food item '{edited_data['name']}'!")
                    elif self.db_manager.add_food_item(
                        name=edited_data["name"],
                        name_en=edited_data["name_en"],
                        is_drink=edited_data["is_drink"],
                        calories_per_100g=edited_data["calories_per_100g"],
                        default_portion_weight=edited_data["default_portion_weight"],
                        default_portion_calories=edited_data["default_portion_calories"],
                    ):
                        message_box.information(
                            self, "Success", f"Food item '{edited_data['name']}' created successfully!"
                        )
                        self.update_food_data()
                    else:
                        message_box.warning(self, "Error", f"Failed to create food item '{edited_data['name']}'!")

            # If result is Rejected (Cancel), do nothing - just close the dialog
            # No need for additional logic here

        except Exception as e:
            logger.exception("Error in food item double clicked")
            message_box.warning(self, "Error", f"Error editing food item: {e}")
        finally:
            # Always reset the dialog open flag
            self._food_item_dialog_open = False
```

</details>

### ⚙️ Method `on_food_log_table_cell_clicked`

```python
def on_food_log_table_cell_clicked(self, index: QModelIndex) -> None
```

Handle food log table cell click and populate form fields with row data.

<details>
<summary>Code:</summary>

```python
def on_food_log_table_cell_clicked(self, index: QModelIndex) -> None:
        try:
            if not index.isValid() or is_food_day_or_month_header(index):
                return
            source_index, source_model = map_food_log_index_to_source(index)
            if not isinstance(source_model, QStandardItemModel) or not source_index.isValid():
                return

            row = source_index.row()
            row_id = source_model.verticalHeaderItem(row)
            if not row_id:
                return
            name = source_model.item(row, 0).text() if source_model.item(row, 0) else ""
            is_drink_item = source_model.item(row, 1)
            is_drink = parse_is_drink_cell(is_drink_item.data(Qt.ItemDataRole.EditRole)) if is_drink_item else False
            weight_str = source_model.item(row, 2).text() if source_model.item(row, 2) else "0"
            calories_per_100g_str = (
                source_model.item(row, FOOD_LOG_COL_CALORIES).text()
                if source_model.item(row, FOOD_LOG_COL_CALORIES)
                else "0"
            )

            weight = float(weight_str) if weight_str and weight_str != "" else 0
            calories_per_100g = (
                float(calories_per_100g_str) if calories_per_100g_str and calories_per_100g_str != "" else 0
            )

            self.lineEdit_food_manual_name.setText(name)
            self.spinBox_food_weight.setValue(int(weight) if weight > 0 else 0)
            self.checkBox_food_is_drink.setChecked(is_drink)
            self._update_add_button_appearance()
            self.doubleSpinBox_food_calories.setValue(calories_per_100g)
            self.update_calories_calculation()
            self.spinBox_food_weight.setFocus()
            self.spinBox_food_weight.selectAll()

        except Exception:
            logger.exception("Error in food log table cell clicked")
```

</details>

### ⚙️ Method `on_food_stats_all_time`

```python
def on_food_stats_all_time(self) -> None
```

Set date range to all available data and update chart.

<details>
<summary>Code:</summary>

```python
def on_food_stats_all_time(self) -> None:
        if not self.db_manager or not self._validate_database_connection():
            return

        try:
            # Get earliest date from database
            earliest_date_str = self.db_manager.get_earliest_food_log_date()
            if earliest_date_str:
                earliest_date = QDate.fromString(earliest_date_str, "yyyy-MM-dd")
                if QDate.isValid(earliest_date.year(), earliest_date.month(), earliest_date.day()):
                    from_date = earliest_date
                else:
                    from_date = QDate.currentDate().addYears(-10)
            else:
                from_date = QDate.currentDate().addYears(-10)

            self._set_food_stats_date_range(from_date, QDate.currentDate())
        except Exception:
            logger.exception("Error setting all time date range")
            today = QDate.currentDate()
            self._set_food_stats_date_range(today.addYears(-1), today)
```

</details>

### ⚙️ Method `on_food_stats_drink`

```python
def on_food_stats_drink(self) -> None
```

Show drinks chart.

<details>
<summary>Code:</summary>

```python
def on_food_stats_drink(self) -> None:
        self._set_food_chart_mode("drinks")
```

</details>

### ⚙️ Method `on_food_stats_food_weight`

```python
def on_food_stats_food_weight(self) -> None
```

Show food weight chart.

<details>
<summary>Code:</summary>

```python
def on_food_stats_food_weight(self) -> None:
        self._set_food_chart_mode("food_weight")
```

</details>

### ⚙️ Method `on_food_stats_last_month`

```python
def on_food_stats_last_month(self) -> None
```

Set date range to last month and update chart.

<details>
<summary>Code:</summary>

```python
def on_food_stats_last_month(self) -> None:
        today = QDate.currentDate()
        self._set_food_stats_date_range(today.addMonths(-1), today)
```

</details>

### ⚙️ Method `on_food_stats_last_week`

```python
def on_food_stats_last_week(self) -> None
```

Set date range to last week and update chart.

<details>
<summary>Code:</summary>

```python
def on_food_stats_last_week(self) -> None:
        today = QDate.currentDate()
        self._set_food_stats_date_range(today.addDays(-7), today)
```

</details>

### ⚙️ Method `on_food_stats_last_year`

```python
def on_food_stats_last_year(self) -> None
```

Set date range to last year and update chart.

<details>
<summary>Code:</summary>

```python
def on_food_stats_last_year(self) -> None:
        today = QDate.currentDate()
        self._set_food_stats_date_range(today.addYears(-1), today)
```

</details>

### ⚙️ Method `on_food_stats_macros_carb`

```python
def on_food_stats_macros_carb(self) -> None
```

Show carbohydrate chart from saved day analyses.

<details>
<summary>Code:</summary>

```python
def on_food_stats_macros_carb(self) -> None:
        self._set_food_chart_mode("carb", backfill=True)
```

</details>

### ⚙️ Method `on_food_stats_macros_fat`

```python
def on_food_stats_macros_fat(self) -> None
```

Show fat chart from saved day analyses.

<details>
<summary>Code:</summary>

```python
def on_food_stats_macros_fat(self) -> None:
        self._set_food_chart_mode("fat", backfill=True)
```

</details>

### ⚙️ Method `on_food_stats_macros_protein`

```python
def on_food_stats_macros_protein(self) -> None
```

Show protein chart from saved day analyses.

<details>
<summary>Code:</summary>

```python
def on_food_stats_macros_protein(self) -> None:
        self._set_food_chart_mode("protein", backfill=True)
```

</details>

### ⚙️ Method `on_food_stats_period_changed`

```python
def on_food_stats_period_changed(self) -> None
```

Handle period selection change and update chart.

<details>
<summary>Code:</summary>

```python
def on_food_stats_period_changed(self) -> None:
        self._refresh_food_stats_chart()
```

</details>

### ⚙️ Method `on_food_stats_update`

```python
def on_food_stats_update(self) -> None
```

Refresh the currently shown stats chart and macros table.

<details>
<summary>Code:</summary>

```python
def on_food_stats_update(self) -> None:
        self._refresh_food_stats_chart()
```

</details>

### ⚙️ Method `on_import_food_log_json`

```python
def on_import_food_log_json(self) -> None
```

Pick a transfer JSON file and open the add-food preview dialog.

<details>
<summary>Code:</summary>

```python
def on_import_food_log_json(self) -> None:
        filename, _selected = QFileDialog.getOpenFileName(
            self,
            "Import food log JSON",
            "",
            "Food log JSON (*.json);;All files (*)",
        )
        if not filename:
            return
        self._import_food_log_transfer_file(Path(filename))
```

</details>

### ⚙️ Method `on_kcal_with_ai`

```python
def on_kcal_with_ai(self) -> None
```

Look up calories, drink flag, mode, and weight via BotHub from the food name.

<details>
<summary>Code:</summary>

```python
def on_kcal_with_ai(self) -> None:
        food_name = self.lineEdit_food_manual_name.text().strip()
        if not food_name:
            message_box.warning(self, "Food Name", "Enter a food name first.")
            return

        try:
            prompt_text = build_prompt(self._app_config, "food_kcal_lookup", {"FOOD_NAME": food_name})
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        def on_success(response_text: str) -> None:
            result = parse_kcal_lookup_response(response_text)
            if result is None:
                preview = response_text.strip()[:200]
                message_box.warning(
                    self,
                    "AI Response",
                    "Could not parse BotHub response.\n\nExpected TSV: Calories, Mode, Drink, Weight\n\n"
                    f"Response:\n{preview}",
                )
                return
            self._apply_kcal_lookup_result(result)

        self._start_bothub_worker(prompt_text, on_success)
```

</details>

### ⚙️ Method `on_main_food_item_selection_changed`

```python
def on_main_food_item_selection_changed(self, current: QModelIndex, _previous: QModelIndex) -> None
```

Handle food item selection change in the list view.

Args:

- `current` (`QModelIndex`): Current selected index.
- `_previous` (`QModelIndex`): Previously selected index.

<details>
<summary>Code:</summary>

```python
def on_main_food_item_selection_changed(self, current: QModelIndex, _previous: QModelIndex) -> None:
        if not current.isValid():
            refresh_food_item_state_label(self, None)
            return

        if self.food_items_list_model:
            item = self.food_items_list_model.itemFromIndex(current)
            if item:
                food_name = extract_food_name_from_display(item.text())
                self._process_food_item_selection(food_name)
                refresh_food_item_state_label(self, food_name)
```

</details>

### ⚙️ Method `on_open_photos`

```python
def on_open_photos(self) -> None
```

Open `path_photos` from config in the configured image viewer.

<details>
<summary>Code:</summary>

```python
def on_open_photos(self) -> None:
        path_viewer = str(self._app_config.get("path_image_viewer") or "").strip()
        if not path_viewer:
            message_box.warning(
                self,
                "Photos",
                "path_image_viewer is not set in config.json.\n"
                "Set it to the full path of your image viewer executable.",
            )
            return
        viewer_path = Path(path_viewer)
        if not viewer_path.is_file():
            message_box.warning(
                self,
                "Photos",
                f"Image viewer not found:\n{path_viewer}",
            )
            return
        path_photos = str(self._app_config.get("path_photos") or "").strip()
        if not path_photos:
            message_box.warning(self, "Photos", "path_photos is not set in config.json.")
            return
        folder = Path(path_photos)
        if not folder.is_dir():
            message_box.warning(self, "Photos", f"Folder does not exist:\n{folder}")
            return
        try:
            subprocess.Popen([str(viewer_path), str(folder)], shell=False)
        except OSError as exc:
            message_box.warning(self, "Photos", f"Could not open photos:\n{exc}")
```

</details>

### ⚙️ Method `on_open_portion_calories_dialog`

```python
def on_open_portion_calories_dialog(self) -> None
```

Open portion weight/calories dialog and apply kcal/100g to the add form.

<details>
<summary>Code:</summary>

```python
def on_open_portion_calories_dialog(self) -> None:
        food_name = self.lineEdit_food_manual_name.text().strip()
        dialog = PortionCaloriesDialog(
            self,
            food_name=food_name,
            initial_weight=max(1, self.spinBox_food_weight.value() or 100),
            initial_portion_calories=0.0,
            is_drink=self.checkBox_food_is_drink.isChecked(),
            on_ai_weight=self._on_portion_dialog_ai_weight,
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        self.spinBox_food_weight.setValue(dialog.weight_g())
        kcal_per_100g = dialog.calories_per_100g()
        if kcal_per_100g is not None:
            self.doubleSpinBox_food_calories.setValue(kcal_per_100g)
        self.checkBox_food_is_drink.setChecked(dialog.is_drink)
        self.update_calories_calculation()
        self._update_add_button_appearance()
```

</details>

### ⚙️ Method `on_portion_weight_with_ai_from_calories`

```python
def on_portion_weight_with_ai_from_calories(self) -> None
```

Legacy entry: open portion dialog (AI runs inside the dialog).

<details>
<summary>Code:</summary>

```python
def on_portion_weight_with_ai_from_calories(self) -> None:
        self.on_open_portion_calories_dialog()
```

</details>

### ⚙️ Method `on_show_all_records_clicked`

```python
def on_show_all_records_clicked(self) -> None
```

Toggle between showing all records and last self.count_food_records_to_show records.

<details>
<summary>Code:</summary>

```python
def on_show_all_records_clicked(self) -> None:
        self.show_all_food_records = not self.show_all_food_records

        # Update menu action text
        if self.show_all_food_records:
            set_action_text_with_lucide_icon(
                self.action_show_all_records,
                f"📊 Show Last {self.count_food_records_to_show}",
            )
        else:
            set_action_text_with_lucide_icon(self.action_show_all_records, "📊 Show All Records")

        # Refresh the food log table
        self._update_food_log_table()
```

</details>

### ⚙️ Method `on_show_food_items`

```python
def on_show_food_items(self) -> None
```

Open a dialog with the editable food items catalog table.

<details>
<summary>Code:</summary>

```python
def on_show_food_items(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return
        dialog = FoodItemsDialog(self, self.db_manager)
        dialog.exec()
        if dialog.catalog_changed:
            self.update_food_data()
```

</details>

### ⚙️ Method `on_show_recipes`

```python
def on_show_recipes(self, *_args: object, select_recipe_id: int | None = None) -> None
```

Open the Recipes editor dialog (same UI as the former Recipes tab).

<details>
<summary>Code:</summary>

```python
def on_show_recipes(self, *_args: object, select_recipe_id: int | None = None) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return
        dialog = RecipesDialog(self, self.db_manager, select_recipe_id=select_recipe_id)
        dialog.recipes_widget.recipes_changed.connect(self._on_recipes_changed)
        dialog.exec()
```

</details>

### ⚙️ Method `on_translate_with_ai`

```python
def on_translate_with_ai(self) -> None
```

Translate missing food_log name_en values via BotHub from unique Russian names.

<details>
<summary>Code:</summary>

```python
def on_translate_with_ai(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        unique_names_limit = self._food_log_translate_names_limit()
        names = self.db_manager.get_unique_food_log_names_missing_name_en(limit=unique_names_limit)
        if not names:
            self._report_food_translate_completion()
            return

        known_translations = self.db_manager.lookup_existing_name_en_for_names(names)
        filled_from_existing = 0
        if known_translations:
            filled_from_existing = self._commit_food_translate_translations(
                known_translations,
                show_completion=False,
            )

        names_for_ai = [name for name in names if name not in known_translations]
        if not names_for_ai:
            prefix = ""
            if filled_from_existing > 0:
                prefix = (
                    f"Filled English names for {filled_from_existing} unique food name(s) "
                    "from existing translations in the database."
                )
            self._report_food_translate_completion(prefix=prefix)
            return

        food_names_text = "\n".join(names_for_ai)
        try:
            prompt_text = build_prompt(
                self._app_config,
                "food_log_translate_names",
                {"FOOD_NAMES": food_names_text},
            )
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        def on_success(response_text: str) -> None:
            self._show_food_translate_preview(
                names_for_ai,
                response_text,
                unique_names_limit=unique_names_limit,
                filled_from_existing=filled_from_existing,
            )

        self._start_bothub_worker(prompt_text, on_success)
```

</details>

### ⚙️ Method `resizeEvent`

```python
def resizeEvent(self, _event: QResizeEvent) -> None
```

Handle window resize event and adjust table column widths proportionally.

Args:

- `_event` (`QResizeEvent`): The resize event.

<details>
<summary>Code:</summary>

```python
def resizeEvent(self, _event: QResizeEvent) -> None:  # noqa: N802
        # Call parent resize event first
        super().resizeEvent(_event)

        # Adjust food log table column widths based on window size
        self._adjust_food_log_table_columns()
```

</details>

### ⚙️ Method `set_presentation_mode`

```python
def set_presentation_mode(self, *, enabled: bool) -> None
```

Switch between the real food database and a temporary fake one.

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
        self.update_food_data()
        self._init_food_stats_dates()
```

</details>

### ⚙️ Method `set_today_date`

```python
def set_today_date(self) -> None
```

Set today's date in the food date edit field.

<details>
<summary>Code:</summary>

```python
def set_today_date(self) -> None:
        today_qdate = QDate.currentDate()
        self.dateEdit_food.setDate(today_qdate)
```

</details>

### ⚙️ Method `showEvent`

```python
def showEvent(self, event: QShowEvent) -> None
```

Show the floating AI screenshot control with the Food window.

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

Populate all QTableViews using database manager methods.

<details>
<summary>Code:</summary>

```python
def show_tables(self) -> None:
        if not self._validate_database_connection():
            logger.warning("Database connection not available for showing tables")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            self._load_food_log_page(reset=True)
            self._connect_table_selection_signals()
            self._connect_table_auto_save_signals()
            self.update_food_calories_today()
        except Exception as e:
            logger.exception("Error showing tables")
            message_box.warning(self, "Database Error", f"Failed to load tables: {e}")
```

</details>

### ⚙️ Method `update_calories_calculation`

```python
def update_calories_calculation(self) -> None
```

Update the calories calculation label from weight and kcal/100g.

<details>
<summary>Code:</summary>

```python
def update_calories_calculation(self) -> None:
        weight = self.spinBox_food_weight.value()
        calories = self.doubleSpinBox_food_calories.value()
        if weight > 0 and calories > 0:
            calculated_calories = (weight * calories) / 100
            self.label_food_calories_calc.setText(f"Total: {calculated_calories:.1f} kcal")
        else:
            self.label_food_calories_calc.setText("Total: 0.0 kcal")
```

</details>

### ⚙️ Method `update_filter_comboboxes`

```python
def update_filter_comboboxes(self) -> None
```

Keep the food-log type combo static (All / Food / Drink).

<details>
<summary>Code:</summary>

```python
def update_filter_comboboxes(self) -> None:
```

</details>

### ⚙️ Method `update_food_calories_today`

```python
def update_food_calories_today(self) -> None
```

Update Today and Yesterday calorie/drink labels.

<details>
<summary>Code:</summary>

```python
def update_food_calories_today(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        if not self._validate_database_connection():
            self._set_food_day_summaries(0.0, 0, 0.0, 0)
            self._update_macros_status_label()
            return

        try:
            yesterday = QDate.currentDate().addDays(-1).toString("yyyy-MM-dd")
            self._set_food_day_summaries(
                self.db_manager.get_food_calories_today(),
                self.db_manager.get_drinks_weight_today(),
                self.db_manager.get_food_calories_on_date(yesterday),
                self.db_manager.get_drinks_weight_on_date(yesterday),
            )
            self._update_macros_status_label()
        except Exception:
            logger.exception("Error getting food calories for today and yesterday")
            self._set_food_day_summaries(0.0, 0, 0.0, 0)
            self._update_macros_status_label()
```

</details>

### ⚙️ Method `update_food_data`

```python
def update_food_data(self) -> None
```

Refresh food-related data only.

Updates food items lists and calories count.

<details>
<summary>Code:</summary>

```python
def update_food_data(self) -> None:
        if not self._validate_database_connection():
            logger.warning("Database connection not available for update_food_data")
            return

        # Update food items list
        self._update_food_items_list()
        self._update_autocomplete_data()
        self.update_food_calories_today()
        self.show_tables()
```

</details>
