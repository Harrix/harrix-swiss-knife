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
  - [⚙️ Method `clear_process_date_filter`](#%EF%B8%8F-method-clear_process_date_filter)
  - [⚙️ Method `clear_process_exercise_filter`](#%EF%B8%8F-method-clear_process_exercise_filter)
  - [⚙️ Method `clear_process_search_filter`](#%EF%B8%8F-method-clear_process_search_filter)
  - [⚙️ Method `clear_process_type_filter`](#%EF%B8%8F-method-clear_process_type_filter)
  - [⚙️ Method `closeEvent`](#%EF%B8%8F-method-closeevent)
  - [⚙️ Method `delete_record`](#%EF%B8%8F-method-delete_record)
  - [⚙️ Method `eventFilter`](#%EF%B8%8F-method-eventfilter)
  - [⚙️ Method `keyPressEvent`](#%EF%B8%8F-method-keypressevent)
  - [⚙️ Method `keyboard_shortcut_help_entries`](#%EF%B8%8F-method-keyboard_shortcut_help_entries)
  - [⚙️ Method `load_process_table`](#%EF%B8%8F-method-load_process_table)
  - [⚙️ Method `nativeEvent`](#%EF%B8%8F-method-nativeevent)
  - [⚙️ Method `on_add_dumbbell_weight_types`](#%EF%B8%8F-method-on_add_dumbbell_weight_types)
  - [⚙️ Method `on_add_exercise`](#%EF%B8%8F-method-on_add_exercise)
  - [⚙️ Method `on_add_record`](#%EF%B8%8F-method-on_add_record)
  - [⚙️ Method `on_add_type`](#%EF%B8%8F-method-on_add_type)
  - [⚙️ Method `on_add_weight`](#%EF%B8%8F-method-on_add_weight)
  - [⚙️ Method `on_chart_exercise_changed`](#%EF%B8%8F-method-on_chart_exercise_changed)
  - [⚙️ Method `on_chart_type_changed`](#%EF%B8%8F-method-on_chart_type_changed)
  - [⚙️ Method `on_check_steps`](#%EF%B8%8F-method-on_check_steps)
  - [⚙️ Method `on_compare_last_months`](#%EF%B8%8F-method-on_compare_last_months)
  - [⚙️ Method `on_compare_same_months`](#%EF%B8%8F-method-on_compare_same_months)
  - [⚙️ Method `on_edit_dumbbell_weights`](#%EF%B8%8F-method-on_edit_dumbbell_weights)
  - [⚙️ Method `on_exercise_selection_changed_list`](#%EF%B8%8F-method-on_exercise_selection_changed_list)
  - [⚙️ Method `on_exercise_type_changed`](#%EF%B8%8F-method-on_exercise_type_changed)
  - [⚙️ Method `on_export_csv`](#%EF%B8%8F-method-on_export_csv)
  - [⚙️ Method `on_export_excel`](#%EF%B8%8F-method-on_export_excel)
  - [⚙️ Method `on_fitness_add_by_voice`](#%EF%B8%8F-method-on_fitness_add_by_voice)
  - [⚙️ Method `on_open_exercise_image_lightbox`](#%EF%B8%8F-method-on_open_exercise_image_lightbox)
  - [⚙️ Method `on_open_exercise_images_folder`](#%EF%B8%8F-method-on_open_exercise_images_folder)
  - [⚙️ Method `on_process_selection_changed`](#%EF%B8%8F-method-on_process_selection_changed)
  - [⚙️ Method `on_radio_button_changed`](#%EF%B8%8F-method-on_radio_button_changed)
  - [⚙️ Method `on_refresh_statistics`](#%EF%B8%8F-method-on_refresh_statistics)
  - [⚙️ Method `on_select_exercise_button_clicked`](#%EF%B8%8F-method-on_select_exercise_button_clicked)
  - [⚙️ Method `on_show_exercise_goal_recommendations`](#%EF%B8%8F-method-on_show_exercise_goal_recommendations)
  - [⚙️ Method `on_show_last_exercises`](#%EF%B8%8F-method-on_show_last_exercises)
  - [⚙️ Method `on_statistics_exercise_combobox_changed`](#%EF%B8%8F-method-on_statistics_exercise_combobox_changed)
  - [⚙️ Method `on_statistics_selection_changed`](#%EF%B8%8F-method-on_statistics_selection_changed)
  - [⚙️ Method `on_sync_dumbbell_weight_types`](#%EF%B8%8F-method-on_sync_dumbbell_weight_types)
  - [⚙️ Method `on_tab_changed`](#%EF%B8%8F-method-on_tab_changed)
  - [⚙️ Method `on_toggle_show_all_records`](#%EF%B8%8F-method-on_toggle_show_all_records)
  - [⚙️ Method `on_weight_selection_changed`](#%EF%B8%8F-method-on_weight_selection_changed)
  - [⚙️ Method `resizeEvent`](#%EF%B8%8F-method-resizeevent)
  - [⚙️ Method `set_chart_all_time`](#%EF%B8%8F-method-set_chart_all_time)
  - [⚙️ Method `set_chart_last_month`](#%EF%B8%8F-method-set_chart_last_month)
  - [⚙️ Method `set_chart_last_week`](#%EF%B8%8F-method-set_chart_last_week)
  - [⚙️ Method `set_chart_last_year`](#%EF%B8%8F-method-set_chart_last_year)
  - [⚙️ Method `set_presentation_mode`](#%EF%B8%8F-method-set_presentation_mode)
  - [⚙️ Method `set_today_date`](#%EF%B8%8F-method-set_today_date)
  - [⚙️ Method `set_weight_all_time`](#%EF%B8%8F-method-set_weight_all_time)
  - [⚙️ Method `set_weight_last_month`](#%EF%B8%8F-method-set_weight_last_month)
  - [⚙️ Method `set_weight_last_week`](#%EF%B8%8F-method-set_weight_last_week)
  - [⚙️ Method `set_weight_last_year`](#%EF%B8%8F-method-set_weight_last_year)
  - [⚙️ Method `show_kcal_chart`](#%EF%B8%8F-method-show_kcal_chart)
  - [⚙️ Method `show_sets_chart`](#%EF%B8%8F-method-show_sets_chart)
  - [⚙️ Method `show_tables`](#%EF%B8%8F-method-show_tables)
  - [⚙️ Method `update_all`](#%EF%B8%8F-method-update_all)
  - [⚙️ Method `update_chart_comboboxes`](#%EF%B8%8F-method-update_chart_comboboxes)
  - [⚙️ Method `update_chart_type_listview`](#%EF%B8%8F-method-update_chart_type_listview)
  - [⚙️ Method `update_exercise_chart`](#%EF%B8%8F-method-update_exercise_chart)
  - [⚙️ Method `update_filter_comboboxes`](#%EF%B8%8F-method-update_filter_comboboxes)
  - [⚙️ Method `update_filter_type_combobox`](#%EF%B8%8F-method-update_filter_type_combobox)
  - [⚙️ Method `update_sets_count_today`](#%EF%B8%8F-method-update_sets_count_today)
  - [⚙️ Method `update_statistics_exercise_combobox`](#%EF%B8%8F-method-update_statistics_exercise_combobox)
  - [⚙️ Method `update_weight_chart`](#%EF%B8%8F-method-update_weight_chart)
- [🔧 Function `enqueue_deferred_exercise_icon`](#-function-enqueue_deferred_exercise_icon)
- [🔧 Function `exercise_names_from_name_column`](#-function-exercise_names_from_name_column)
- [🔧 Function `exercise_table_focus_column`](#-function-exercise_table_focus_column)
- [🔧 Function `is_exercise_table_image_column`](#-function-is_exercise_table_image_column)
- [🔧 Function `prioritize_deferred_exercise_icons`](#-function-prioritize_deferred_exercise_icons)

</details>

## 🏛️ Class `MainWindow`

```python
class MainWindow(QMainWindow, window.Ui_MainWindow, AppWindowMixin, TableOperations, ChartOperations, DateOperations, AutoSaveOperations, ValidationOperations)
```

Main application window for the fitness tracking application.

This class implements the main GUI window for the fitness tracker, providing
functionality to record exercises, weight measurements, and track progress.
It manages database operations for storing and retrieving fitness data.

Attributes:

- `_SAFE_TABLES` (`frozenset[str]`): Set of table names that can be safely modified,
  containing `process`, `exercises`, `types`, and `weight`.
- `db_manager` (`database_manager.DatabaseManager | None`): Database
  connection manager. Defaults to `None` until initialized.
- `models` (`dict[str, QSortFilterProxyModel | None]`): Dictionary of table models keyed
  by table name. All values default to `None` until tables are loaded.
- `table_config` (`dict[str, tuple[QTableView, str, list[str]]]`): Configuration for each
  table, mapping table names to tuples of (table view widget, model key, column headers).
- `exercises_list_model` (`QStandardItemModel | None`): Model for the exercises list view.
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
        {"process", "exercises", "types", "weight"},
    )
    about_app_name = "Fitness tracker"
    about_description = "Track workouts, exercises, weight, and progress."

    settings_app_id = "fitness"
    defer_initial_show = True

    def __init__(self, *, hide_on_close: bool = False, presentation_mode: bool = False) -> None:  # noqa: D107
        super().__init__()
        self._workouts_widget: WorkoutsWidget | None = None
        self._exercise_list_hover: ExerciseListHoverPreview | None = None
        self.presentation_mode = presentation_mode
        self._apply_fluent_window_chrome()
        self.setupUi(self)
        # Install event filter for chart info label to handle double-click
        self.label_chart_info.installEventFilter(self)
        self.label_exercise_avif.installEventFilter(self)
        self.label_exercise_avif.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.label_exercise_avif.setCursor(Qt.CursorShape.PointingHandCursor)
        self.label_exercise_avif.setToolTip("Double-click to open in lightbox")
        self.label_exercise_avif_5.installEventFilter(self)
        self.label_exercise_avif_5.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.label_exercise_avif_5.setCursor(Qt.CursorShape.PointingHandCursor)
        self.label_exercise_avif_5.setToolTip("Double-click to open in lightbox")

        # Attributes required before `_setup_ui` (status bar / pagination).
        self.db_manager: database_manager.DatabaseManager | None = None
        self._app_config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        self.models: dict[str, QAbstractProxyModel | None] = {
            "process": None,
            "exercises": None,
            "types": None,
            "weight": None,
            "statistics": None,
        }
        self._process_pagination = ScrollPagination()
        self._process_date_color_map: dict[str, QColor] = {}
        self._fitness_context_status_label: QLabel | None = None
        self._sets_today_count: int = 0
        self.exercises_list_model: QStandardItemModel | None = None
        self.exercises_list_proxy: ExercisesListFilterProxy | None = None
        initial_count, load_more_count = get_apps_list_limits(self._app_config)
        self.count_records_to_show: int = initial_count
        self.process_load_more_count: int = load_more_count
        self.exercises_frequency_window: int = load_more_count
        self.show_all_records = False

        self._setup_ui()
        self._finish_fluent_window_chrome()
        install_fitness_layout_chrome(self)
        install_fitness_entry_chrome(self)

        apply_window_icon(self)

        self._init_hide_on_close(hide_on_close=hide_on_close)

        # Initialize core attributes
        self._is_closing = False
        self._process_table_reveal_pending = False
        self.progress_calculator: ExerciseProgressCalculator | None = None
        self.current_movie: QMovie | None = None

        # AVIF manager will be initialized after database is ready
        self.avif_manager: avif_manager.AvifManager | None = None
        self._bothub_state = BothubRequestState()
        self._exercise_media_worker: ExerciseMediaSaveWorker | None = None
        self._min_thumbnail_rebuild_worker: MinThumbnailRebuildWorker | None = None
        self._static_thumbnail_rebuild_worker: StaticThumbnailRebuildWorker | None = None
        self._exercise_media_toast: toast_countdown_notification.ToastCountdownNotification | None = None
        self._exercise_media_success_message: str | None = None
        self._exercise_add_after_media: tuple[str, bool] | None = None
        self._exercise_add_deferred_media: tuple[str, bool, str] | None = None
        self._exercise_add_queue: list[PendingExerciseAdd] = []
        self._exercise_add_busy = False
        self._exercise_add_toast: toast_countdown_notification.ToastCountdownNotification | None = None

        # Cache of exercise icons keyed by exercise name
        self._exercise_icon_cache: dict[str, tuple[float, QIcon | None]] = {}
        self._exercise_avif_preview_cache: dict[tuple[str, int, int], tuple[float, QPixmap | None]] = {}
        self._dumbbell_exercise_names_cache: set[str] | None = None

        self._process_search_timer = QTimer(self)
        self._process_search_timer.setSingleShot(True)
        self._process_search_timer.setInterval(400)
        self._process_search_timer.timeout.connect(self.apply_filter)
        self.icon_size = 64
        self.table_icon_size = 64

        # Store default UI metrics for responsive adjustments
        self._default_label_exercise_avif_min_height = self.label_exercise_avif.minimumHeight()
        self._default_label_exercise_avif_max_height = self.label_exercise_avif.maximumHeight()
        inferred_height = max(self.label_exercise_avif.height(), self.label_exercise_avif.sizeHint().height(), 1)
        self._default_label_exercise_avif_height = inferred_height

        base_font = self.label_count_sets_today.font()
        self._default_count_sets_font = QFont(base_font)
        self._small_count_sets_font = QFont(base_font)
        if base_font.pointSizeF() > 0:
            reduced_point_size = max(base_font.pointSizeF() * 0.4, 1.0)
            self._small_count_sets_font.setPointSizeF(reduced_point_size)
        elif base_font.pixelSize() > 0:
            reduced_pixel_size = max(int(base_font.pixelSize() * 0.4), 1)
            self._small_count_sets_font.setPixelSize(reduced_pixel_size)
        self._is_small_window_layout: bool | None = None

        # Chart configuration
        self.max_count_points_in_charts = 40
        self.id_steps = 39  # ID for steps exercise

        # Statistics table mode tracking
        self.current_statistics_mode = None  # 'records', 'last_exercises', 'check_steps'

        # Flag to prevent recursive selection changes between list views
        self._syncing_selection = False
        # Filter-driven list selection must not steal focus from lineEdit_exercises_filter
        self._suppress_exercise_count_focus = False

        # Table configuration mapping
        self.table_config: dict[str, tuple[QTableView, str, list[str]]] = {
            "process": (
                self.tableView_process,
                "process",
                ["Exercise", "Exercise Type", "Quantity", "Date"],
            ),
            "exercises": (
                self.tableView_exercises,
                "exercises",
                ["", "Exercise", "Unit", "Type Required", "Calories per Unit", "Local"],
            ),
            "types": (
                self.tableView_exercise_types,
                "types",
                ["", "Exercise", "Exercise Type", "Calories Modifier", "Local"],
            ),
            "weight": (self.tableView_weight, "weight", ["Weight", "Date"]),
            "statistics": (self.tableView_statistics, "statistics", ["Exercise", "Type", "Value", "Unit", "Date"]),
        }

        # For charts
        self._chart_toolbar: ChartToolbar | None = None
        self._weight_chart_toolbar: ChartToolbar | None = None
        self._weight_chart_radios: dict[str, QRadioButton] = {}
        self._chart_update_timer = QTimer(self)
        self._chart_update_timer.setSingleShot(True)
        self._chart_update_timer.timeout.connect(self._update_chart_based_on_radio_button)
        self._exercise_catalog_refresh_timer = QTimer(self)
        self._exercise_catalog_refresh_timer.setSingleShot(True)
        self._exercise_catalog_refresh_timer.timeout.connect(self._flush_exercise_catalog_refresh)
        self._exercise_catalog_refresh_focus: str | None = None
        self._exercise_icons_defer_decode: OrderedDict[str, None] = OrderedDict()
        self._exercises_catalog_loaded = False

        # Initialize application
        self._init_database()
        if self._workouts_widget is not None:
            self._workouts_widget.set_database_manager(self.db_manager)
        self._connect_signals()
        self._init_table_date_delegates()
        self._init_filter_controls()
        self._init_weight_chart_controls()
        self._init_weight_controls()
        self._init_exercise_chart_controls()
        self._init_exercises_list()
        self._init_sets_count_display()
        self.update_all()
        self._install_presentation_mode_ui()

        # Load initial AVIF animations after UI is ready
        QTimer.singleShot(100, self._load_initial_avifs)
        QTimer.singleShot(300, self._start_missing_min_thumbnails_rebuild)
        QTimer.singleShot(400, self._start_missing_static_thumbnails_rebuild)

        # Set window size and position based on screen resolution
        self._setup_window_size_and_position()

        # Show once after this constructor returns, with columns already sized.
        QTimer.singleShot(0, self._finish_window_initialization)

    @requires_database()
    def apply_filter(self, *_args: object) -> None:
        """Apply combo-box/date filters to the process table."""
        self._update_clear_filter_button_visibility()
        refresh_process_filter_chips(self)
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        self._load_process_page(reset=True)

    def clear_filter(self) -> None:
        """Reset all process-table filters.

        Clears all filter selections and resets date ranges to default values:

        - Clears history search, exercise and type selections
        - Disables date filtering
        - Resets date range to the last month
        - Refreshes the table view

        Does not reset the new-set form, catalog selection, or splitter sizes.

        """
        widgets = (
            self.comboBox_filter_exercise,
            self.comboBox_filter_type,
            self.checkBox_use_date_filter,
            self.dateEdit_filter_from,
            self.dateEdit_filter_to,
        )
        for widget in widgets:
            widget.blockSignals(True)  # noqa: FBT003

        self.comboBox_filter_exercise.setCurrentIndex(0)
        self.comboBox_filter_type.setCurrentIndex(0)
        self.checkBox_use_date_filter.setChecked(False)

        current_date = QDateTime.currentDateTime().date()
        self.dateEdit_filter_from.setDate(current_date.addMonths(-1))
        self.dateEdit_filter_to.setDate(current_date)

        for widget in widgets:
            widget.blockSignals(False)  # noqa: FBT003

        search_edit = getattr(self, "lineEdit_process_search", None)
        if search_edit is not None:
            search_edit.blockSignals(True)  # noqa: FBT003
            search_edit.clear()
            search_edit.blockSignals(False)  # noqa: FBT003

        self._process_search_timer.stop()
        self._update_date_filter_controls_enabled()
        self._update_clear_filter_button_visibility()
        refresh_process_filter_chips(self)
        self.apply_filter()

    def clear_process_date_filter(self) -> None:
        """Clear only the date-range filter chip."""
        self.checkBox_use_date_filter.blockSignals(True)  # noqa: FBT003
        self.checkBox_use_date_filter.setChecked(False)
        self.checkBox_use_date_filter.blockSignals(False)  # noqa: FBT003
        self._update_date_filter_controls_enabled()
        self.apply_filter()

    def clear_process_exercise_filter(self) -> None:
        """Clear only the exercise filter chip."""
        self.comboBox_filter_exercise.blockSignals(True)  # noqa: FBT003
        self.comboBox_filter_exercise.setCurrentIndex(0)
        self.comboBox_filter_exercise.blockSignals(False)  # noqa: FBT003
        self.update_filter_type_combobox()
        self.apply_filter()

    def clear_process_search_filter(self) -> None:
        """Clear only the history search chip (not catalog Filter exercises)."""
        search_edit = getattr(self, "lineEdit_process_search", None)
        if search_edit is None:
            return
        search_edit.blockSignals(True)  # noqa: FBT003
        search_edit.clear()
        search_edit.blockSignals(False)  # noqa: FBT003
        self._process_search_timer.stop()
        self.apply_filter()

    def clear_process_type_filter(self) -> None:
        """Clear only the exercise-type filter chip."""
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
        persist_sets_splitter_sizes(self)
        persist_fitness_tabs_splitter_sizes(self)
        self._exercise_add_queue.clear()
        self._exercise_add_busy = False
        self._exercise_add_after_media = None
        self._exercise_add_deferred_media = None
        self._exercise_catalog_refresh_timer.stop()
        self._exercise_catalog_refresh_focus = None
        self._exercise_icons_defer_decode.clear()
        self._close_exercise_add_toast()
        self._close_exercise_media_toast()
        for background_worker in (
            self._exercise_media_worker,
            self._min_thumbnail_rebuild_worker,
            self._static_thumbnail_rebuild_worker,
        ):
            if background_worker is not None and background_worker.isRunning():
                background_worker.wait(3000)

        # Stop animations for all labels
        if self.current_movie:
            self.current_movie.stop()

        if self._exercise_list_hover is not None:
            self._exercise_list_hover.detach()
            self._exercise_list_hover = None

        if self.avif_manager:
            for label_key in list(self.avif_manager.avif_data):
                self.avif_manager.stop_animation(label_key)

        # Dispose Models
        self._dispose_models()

        # Close DB
        if self.db_manager:
            self.db_manager.close()
            self.db_manager = None
            self.progress_calculator = None

        super().closeEvent(event)

    @requires_database()
    def delete_record(self, table_name: str) -> None:
        r"""Delete selected row from table using database manager methods.

        Args:

        - `table_name` (`str`): Name of the table to delete from. Must be in \_SAFE_TABLES.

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
            if table_name == "process":
                success = self.db_manager.delete_process_record(record_id)
            elif table_name == "exercises":
                exercise_name = self.db_manager.get_exercise_name_by_id(record_id)
                display_name = exercise_name or f"#{record_id}"
                process_count = self.db_manager.count_process_records_for_exercise(record_id)
                if process_count > 0 and not self._confirm_delete_with_process_records(
                    "exercise",
                    display_name,
                    process_count,
                ):
                    return
                success = self.db_manager.delete_exercise(record_id)
                if success:
                    self._mark_exercises_changed()
                    if exercise_name and self.avif_manager:
                        self.avif_manager.delete_exercise_avif(exercise_name)
                        self._drop_exercise_icon_cache(exercise_name)
            elif table_name == "types":
                type_name = self.db_manager.get_exercise_type_name_by_id(record_id) or f"#{record_id}"
                process_count = self.db_manager.count_process_records_for_type(record_id)
                if process_count > 0 and not self._confirm_delete_with_process_records(
                    "exercise type",
                    type_name,
                    process_count,
                ):
                    return
                success = self.db_manager.delete_exercise_type(record_id)
                if success:
                    self._mark_exercises_changed()
            elif table_name == "weight":
                success = self.db_manager.delete_weight_record(record_id)
        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to delete record: {e}")
            return

        if success:
            self.update_all()
            self.update_sets_count_today()
        else:
            message_box.warning(self, "Error", f"Deletion failed in {table_name}")

    def eventFilter(self, obj: QObject, event: QEvent) -> bool:  # noqa: N802
        """Filter events to handle double-click on chart info and exercise image.

        Args:

        - `obj` (`QObject`): The object that received the event.
        - `event` (`QEvent`): The event that occurred.

        Returns:

        - `bool`: `True` if the event was handled, `False` otherwise.

        """
        # Handle double-click on label_chart_info safely
        if obj is self.label_chart_info and event.type() == QEvent.Type.MouseButtonDblClick:
            # Call your existing handler
            self._on_chart_info_double_clicked(cast("QMouseEvent", event))
            return True  # event handled

        if obj is self.label_exercise_avif and event.type() == QEvent.Type.MouseButtonDblClick:
            self._open_exercise_media_lightbox()
            return True

        if obj is self.label_exercise_avif_5 and event.type() == QEvent.Type.MouseButtonDblClick:
            self._open_exercise_media_lightbox(self._resolve_statistics_avif_exercise())
            return True

        return super().eventFilter(obj, event)

    def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        """Handle key press events for the main window.

        Args:

        - `event` (`QKeyEvent`): The key press event.

        """
        # Handle Enter key when pushButton_add is focused
        if event.key() == Qt.Key.Key_Return or event.key() == Qt.Key.Key_Enter:
            focused_widget = QApplication.focusWidget()
            if focused_widget == self.pushButton_add:
                self.pushButton_add.click()
                return

        if self._handle_ctrl_c_for_tables(
            event,
            [
                self.tableView_process,
                self.tableView_exercises,
                self.tableView_exercise_types,
                self.tableView_weight,
                self.tableView_statistics,
            ],
        ):
            return

        super().keyPressEvent(event)

    def keyboard_shortcut_help_entries(self) -> list[ShortcutHelpEntry]:
        """Return Fitness shortcuts including workouts Delete and lightbox Space."""
        return merge_shortcut_help(
            super().keyboard_shortcut_help_entries(),
            [
                ShortcutHelpEntry("Delete", "Remove selected items in the workout sets table", "Workouts"),
                ShortcutHelpEntry("Space", "Start or pause the timer in the exercise lightbox", "Lightbox"),
                ShortcutHelpEntry("F1", "Show this keyboard shortcuts help", "Help"),
            ],
        )

    @requires_database()
    def load_process_table(self) -> None:
        """Load process table data with appropriate limit based on show_all_records flag."""
        self._load_process_page(reset=True)

    def nativeEvent(self, event_type, message) -> tuple[bool, int]:  # noqa: ANN001, N802
        """Drag, resize, and size the client area for the custom caption bar."""
        handled = try_handle_win11_caption_native_event(self, event_type, message)
        if handled is not None:
            return handled
        return cast("tuple[bool, int]", super().nativeEvent(event_type, message))

    @requires_database()
    def on_add_dumbbell_weight_types(self) -> None:
        """Copy template dumbbell weights onto the selected exercise and require a type."""
        exercise_name = self._get_selected_exercise_from_table("exercises")
        if not exercise_name:
            message_box.warning(self, "Dumbbell Weight Types", "Select an exercise first.")
            return
        if is_template_exercise(exercise_name):
            message_box.information(
                self,
                "Dumbbell Weight Types",
                "The template exercise already defines the dumbbell weights.",
            )
            return
        added = self._add_dumbbell_weight_types_to_exercise(exercise_name)
        if added is None:
            return
        self._mark_exercises_changed()
        self.update_all(is_preserve_selections=True, current_exercise=exercise_name)
        self._ensure_types_table_shows_exercise(exercise_name)
        if added:
            message_box.information(
                self,
                "Dumbbell Weight Types",
                f"Added {added} dumbbell weight type(s) to '{exercise_name}'. Type is now required.",
            )
            return
        message_box.information(
            self,
            "Dumbbell Weight Types",
            f"'{exercise_name}' already has the template dumbbell weights. Type is now required.",
        )

    @requires_database()
    def on_add_exercise(self) -> None:
        """Queue a new exercise. Reopen Add only when the user chose Add Another."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        dialog = self._create_exercise_add_dialog()
        if dialog.exec() != dialog.DialogCode.Accepted:
            return
        result = dialog.get_result()
        if result is None:
            return
        add_another = dialog.add_another()
        job = PendingExerciseAdd.from_dialog_result(result)
        if self._show_duplicate_exercise_if_needed(job.name, job.name_local):
            if add_another and not self._is_closing:
                QTimer.singleShot(0, self.on_add_exercise)
            return
        self._exercise_add_queue.append(job)
        self._update_exercise_add_toast()
        if add_another and not self._is_closing:
            QTimer.singleShot(0, self.on_add_exercise)
        self._pump_exercise_add_queue()

    @requires_database()
    def on_add_record(self) -> None:
        """Insert a new process record using database manager."""
        exercise = self._get_current_selected_exercise()
        if not exercise:
            message_box.warning(self, "Error", "Please select an exercise")
            return
        self._commit_process_record(
            exercise,
            self.comboBox_type.currentText(),
            str(self._count_value()),
            self.dateEdit.date().toString("yyyy-MM-dd"),
            increment_date=True,
        )

    @requires_database()
    def on_add_type(self) -> None:
        """Open modal dialog and insert a new exercise type using database manager."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        exercises = self._demote_steps_from_first(
            self.db_manager.get_exercises_by_frequency(self.exercises_frequency_window)
        )
        if not exercises:
            message_box.warning(self, "Error", "No exercises available")
            return

        selected_exercise = self._get_selected_exercise_from_table("types") or ""
        dialog = ExerciseTypeAddDialog(
            self,
            exercises=exercises,
            selected_exercise=selected_exercise,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
        )
        if dialog.exec() != dialog.DialogCode.Accepted:
            return
        result = dialog.get_result()
        if result is None:
            return
        exercise, type_name, calories_modifier, name_local = result

        try:
            ex_id = self.db_manager.get_id("exercises", "name", exercise)
            if ex_id is None:
                message_box.warning(self, "Error", f"Exercise '{exercise}' not found")
                return

            if self.db_manager.exercise_type_name_exists(ex_id, type_name):
                message_box.warning(
                    self,
                    "Error",
                    f"Exercise type '{type_name}' already exists for '{exercise}'",
                )
                return

            if self.db_manager.add_exercise_type(ex_id, type_name, calories_modifier, name_local=name_local):
                self._mark_exercises_changed()
                self.update_all()
            else:
                message_box.warning(self, "Error", "Failed to add exercise type")

        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to add type: {e}")

    @requires_database()
    def on_add_weight(self) -> None:
        """Insert a new weight measurement using database manager."""
        weight_value = self.doubleSpinBox_weight.value()
        weight_date = self.dateEdit_weight.date().toString("yyyy-MM-dd")

        # Validate the date
        if not self._is_valid_date(weight_date):
            message_box.warning(self, "Error", "Invalid date format")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Use database manager method
            if self.db_manager.add_weight_record(weight_value, weight_date):
                # Apply date increment logic
                self._increment_date_widget(self.dateEdit_weight)

                # Update UI without resetting the weight value
                self.show_tables()

                # Update weight chart if we're on the weight tab
                if self.tabWidget.currentWidget() is self.tab_5:
                    self.update_weight_chart()
            else:
                message_box.warning(self, "Error", "Failed to add weight record")

        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to add weight: {e}")

    @requires_database()
    def on_chart_exercise_changed(
        self, current: QModelIndex | None = None, previous: QModelIndex | None = None
    ) -> None:
        """Handle chart exercise list view selection change.

        Args:

        - `current` (`QModelIndex | None`): Currently selected index. Defaults to invalid index.
        - `previous` (`QModelIndex | None`): Previously selected index. Defaults to invalid index.

        """
        if current is None:
            current = QModelIndex()
        if previous is None:
            previous = QModelIndex()
        self._update_charts_avif()
        exercise_name = self._get_selected_chart_exercise()
        if exercise_name:
            self._sync_exercise_selection(exercise_name, source="chart")

    @requires_database()
    def on_chart_type_changed(self, current: QModelIndex | None = None, previous: QModelIndex | None = None) -> None:
        """Handle chart type list view selection change.

        Args:

        - `current` (`QModelIndex | None`): Currently selected index. Defaults to invalid index.
        - `previous` (`QModelIndex | None`): Previously selected index. Defaults to invalid index.

        """
        if current is None:
            current = QModelIndex()
        if previous is None:
            previous = QModelIndex()
        self._schedule_chart_update(50)

    @requires_database()
    def on_check_steps(self) -> None:
        """Check for missing days and duplicate days in steps records."""
        # Set current mode to check_steps
        self.current_statistics_mode = "check_steps"

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Clear any existing spans from previous statistics view
            self.tableView_statistics.clearSpans()

            # Get steps exercise ID
            steps_exercise_id = self.id_steps

            # Check if steps exercise exists using database manager
            if not self.db_manager.check_exercise_exists(steps_exercise_id):
                message_box.warning(
                    self, "Steps Exercise Not Found", f"Exercise with ID {steps_exercise_id} not found in database."
                )
                return

            steps_exercise_name = self.db_manager.get_exercise_name_by_id(steps_exercise_id)
            if not steps_exercise_name:
                return

            # Get steps records using database manager
            steps_records = self.db_manager.get_exercise_steps_records(steps_exercise_id)

            if not steps_records:
                # Show empty table with message
                empty_data = [
                    ["No Data", "", f"No records found for exercise: {steps_exercise_name}", 0, QColor(255, 255, 255)]
                ]

                self.models["statistics"] = self._create_colored_table_model(
                    empty_data, ["Issue Type", "Date", "Details"]
                )
                self.tableView_statistics.setModel(self.models["statistics"])

                # Update statistics AVIF
                self._update_statistics_avif()
                return

            # Get date range: from first record to yesterday
            first_date_str = steps_records[0][0]
            yesterday = datetime.now(UTC).astimezone().date() - timedelta(days=1)

            try:
                first_date = datetime.fromisoformat(first_date_str).date()
            except ValueError:
                message_box.warning(
                    self, "Invalid Date Format", f"Invalid date format in first record: {first_date_str}"
                )
                return

            # Create a set of dates that have records
            recorded_dates = {record[0] for record in steps_records}

            # Find missing days
            missing_days = []
            current_date = first_date

            while current_date <= yesterday:
                date_str = current_date.strftime("%Y-%m-%d")
                if date_str not in recorded_dates:
                    missing_days.append(date_str)
                current_date = current_date + timedelta(days=1)

            # Find duplicate days (days with multiple records)
            duplicate_days = []
            for date_str, count, step_values in steps_records:
                if count > 1:
                    duplicate_days.append((date_str, count, step_values))

            # Prepare table data
            table_data = []

            # Add missing days
            for missing_date in missing_days:
                try:
                    date_obj = datetime.fromisoformat(missing_date).date()
                    formatted_date = date_obj.strftime("%Y-%m-%d (%b %d)")

                    # Calculate days ago
                    days_ago = (yesterday - date_obj).days
                    details = f"Missing record ({days_ago} days ago)"

                    table_data.append(
                        [
                            "Missing Day",
                            formatted_date,
                            details,
                            0,  # Dummy ID
                            QColor(255, 182, 193),  # Light pink for missing days
                        ]
                    )
                except ValueError:
                    continue

            # Add duplicate days
            for date_str, count, step_values in duplicate_days:
                try:
                    date_obj = datetime.fromisoformat(date_str).date()
                    formatted_date = date_obj.strftime("%Y-%m-%d (%b %d)")

                    # Calculate days ago
                    days_ago = (yesterday - date_obj).days
                    details = f"{count} records: {step_values} ({days_ago} days ago)"

                    table_data.append(
                        [
                            "Duplicate Day",
                            formatted_date,
                            details,
                            0,  # Dummy ID
                            QColor(255, 255, 182),  # Light yellow for duplicate days
                        ]
                    )
                except ValueError:
                    continue

            # Sort by date (most recent issues first)
            table_data.sort(key=lambda x: x[1], reverse=True)

            if not table_data:
                # No issues found
                table_data = [
                    [
                        "✅ All Good",
                        "",
                        f"No missing or duplicate days found for {steps_exercise_name}",
                        0,  # Dummy ID
                        QColor(144, 238, 144),  # Light green
                    ]
                ]

            # Create model using the standard method
            self.models["statistics"] = self._create_colored_table_model(table_data, ["Issue Type", "Date", "Details"])
            self.tableView_statistics.setModel(self.models["statistics"])

            # Connect selection signal for statistics table
            self._connect_table_signals("statistics", self.on_statistics_selection_changed)

            # Configure header with mixed approach: interactive + stretch last
            header = self.tableView_statistics.horizontalHeader()
            # Set first columns to interactive (resizable)
            for i in range(header.count() - 1):
                header.setSectionResizeMode(i, header.ResizeMode.Interactive)
            # Set last column to stretch to fill remaining space
            header.setSectionResizeMode(header.count() - 1, header.ResizeMode.Stretch)
            # Set default column widths for resizable columns
            for i in range(header.count() - 1):
                self.tableView_statistics.setColumnWidth(i, 150)

            # Disable alternating row colors since we have custom colors
            self.tableView_statistics.setAlternatingRowColors(False)
            apply_stored_table_header_sort(self.tableView_statistics)

            # Update statistics AVIF
            self._update_statistics_avif()

        except Exception as e:
            message_box.warning(self, "Steps Check Error", f"Failed to check steps: {e}")

    @requires_database()
    def on_compare_last_months(self) -> None:
        """Show comparison chart of exercise progress over the last few months.

        Creates a chart showing cumulative exercise values for the selected exercise
        over the last N months (where N is determined by spinBox_compare_last).
        The current month is highlighted in red, while previous months are shown
        in different shades of blue.

        """
        exercise = self._get_selected_chart_exercise()
        exercise_type = self._get_selected_chart_type()
        months_count = self.spinBox_compare_last.value()

        if not exercise:
            # Clear chart before showing message
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "Please select an exercise")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Get exercise unit for Y-axis label
        exercise_unit = self.db_manager.get_exercise_unit(exercise)

        # Use local time for current date
        today = datetime.now(UTC).astimezone()

        monthly_data = []
        colors = []
        labels = []
        max_days_in_all_months = 0

        for i in range(months_count):
            # Compute approximate month start/end
            # Note: month stepping is approximate (30 days), kept to match original logic
            # Calculate month i months ago
            month_date = today.replace(day=1, hour=0, minute=0, second=0, microsecond=0)
            for _ in range(i):
                if month_date.month == 1:
                    month_date = month_date.replace(year=month_date.year - 1, month=12)
                else:
                    month_date = month_date.replace(month=month_date.month - 1)
            month_start = month_date.replace(day=1, hour=0, minute=0, second=0, microsecond=0)
            days_in_month = calendar.monthrange(month_start.year, month_start.month)[1]
            # Track maximum days across all months for X-axis range
            if i == 0:
                max_days_in_all_months = max(max_days_in_all_months, min(today.day, days_in_month))
                month_end = today
            else:
                max_days_in_all_months = max(max_days_in_all_months, days_in_month)
                last_day = days_in_month
                month_end = month_start.replace(day=last_day, hour=23, minute=59, second=59, microsecond=999999)

            # Format for DB
            date_from = month_start.strftime("%Y-%m-%d")
            date_to = month_end.strftime("%Y-%m-%d")

            # Query data
            rows = self.db_manager.get_exercise_chart_data(
                exercise_name=exercise,
                exercise_type=exercise_type if exercise_type != "All types" else None,
                date_from=date_from,
                date_to=date_to,
            )

            # Build cumulative data for this month
            cumulative_data = []
            if rows:
                cumulative_value = 0.0
                for date_str, value_str in rows:
                    try:
                        date_obj = datetime.fromisoformat(date_str).replace(tzinfo=UTC)
                        value = float(value_str)
                        cumulative_value += value
                        # Use day of month for X axis
                        day_of_month = date_obj.day
                        cumulative_data.append((day_of_month, cumulative_value))
                    except (ValueError, TypeError):
                        continue

                # Extend horizontally to the end-of-visualization day (cosmetic)
                if cumulative_data:
                    last_day = cumulative_data[-1][0]
                    last_value = cumulative_data[-1][1]
                    # Use actual number of days in the month
                    max_day = min(today.day, days_in_month) if i == 0 else days_in_month
                    if last_day < max_day:
                        cumulative_data.append((max_day, last_value))

            # IMPORTANT: append month entry even if it is empty
            monthly_data.append(cumulative_data)

            # Build label/color for every month regardless of data presence
            if i == 0:
                colors.append(chart_compare_current_color())
                labels.append(f"{month_start.strftime('%B %Y')} (Current)")
            else:
                colors.append(chart_series_color(i - 1))
                labels.append(f"{month_start.strftime('%B %Y')}")

        # In on_compare_last_months, right before the early return where 'all months are empty'
        if all(len(d) == 0 for d in monthly_data):
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "No data for the selected period")
            # Explicitly say last N months:
            months_count = self.spinBox_compare_last.value()
            self._set_no_data_info_label(f"No data for the last {months_count} months.")
            return

        # Clear existing chart
        self._clear_layout(self.verticalLayout_charts_content)

        # Create matplotlib figure
        fig = themed_figure(figsize=(12, 6), dpi=100)
        canvas = create_chart_canvas(fig)
        ax = fig.add_subplot(111)

        # Plot non-current months first
        current_month_data = None
        current_month_color = None
        current_month_label = None

        for i, (data, color, label) in enumerate(zip(monthly_data, colors, labels, strict=False)):
            if not data:
                continue

            x_values = [item[0] for item in data]
            y_values = [item[1] for item in data]

            if i == 0:
                # Defer current month (draw on top)
                current_month_data = (x_values, y_values)
                current_month_color = color
                current_month_label = label
                continue

            # Plot non-current months (calmer; label only in legend to avoid pile-up)
            ax.plot(
                x_values,
                y_values,
                color=color,
                linestyle="--",
                linewidth=CHART_LINEWIDTH,
                alpha=0.88,
                label=label,
                marker="o" if len(x_values) <= _COMPARE_MARKER_MAX_POINTS else None,
                markersize=CHART_MARKERSIZE,
            )

        # Plot current month last to appear on top
        if current_month_data:
            x_values, y_values = current_month_data
            ax.plot(
                x_values,
                y_values,
                color=current_month_color,
                linestyle="-",
                linewidth=CHART_LINEWIDTH_EMPHASIS,
                alpha=0.95,
                label=current_month_label,
                marker="o" if len(x_values) <= _COMPARE_MARKER_MAX_POINTS else None,
                markersize=CHART_MARKERSIZE,
            )

            # Annotate last point for current month only
            if x_values and y_values and current_month_label is not None:
                last_x = x_values[-1]
                last_y = y_values[-1]
                month_year = current_month_label.replace(" (Current)", "")
                value_str = f"{last_y:.1f}".rstrip("0").rstrip(".")
                label_text = f"{month_year}: {value_str}"

                ax.annotate(
                    label_text,
                    (last_x, last_y),
                    textcoords="offset points",
                    xytext=(0, 10),
                    ha="center",
                    **chart_annotation_style(),
                )

        # Customize plot
        ax.set_xlabel("Day of Month", fontsize=CHART_LABEL_FONTSIZE)
        y_label = f"Cumulative Value ({exercise_unit})" if exercise_unit else "Cumulative Value"
        ax.set_ylabel(y_label, fontsize=CHART_LABEL_FONTSIZE)

        chart_title = f"{exercise}"
        if exercise_type and exercise_type != "All types":
            chart_title += f" - {exercise_type}"
        chart_title += f" (Last {months_count} months comparison)"
        ax.set_title(chart_title, fontsize=CHART_TITLE_FONTSIZE, fontweight="bold")

        ax.legend(loc="upper left", fontsize=CHART_LEGEND_FONTSIZE)
        style_axes(ax)

        # X axis range and ticks - use maximum days across all months
        # Use at least 31 if we have data, otherwise use the actual max
        max_x_limit = max_days_in_all_months if max_days_in_all_months > 0 else 31
        ax.set_xlim(1, max_x_limit)
        ax.set_xticks(range(1, max_x_limit + 1, 2))

        finish_chart_layout(fig)
        self.verticalLayout_charts_content.addWidget(canvas, stretch=1)
        canvas.draw()

        # Add recommendations based on prepared monthly_data
        self._add_exercise_recommendations_to_label(exercise, exercise_type, monthly_data, months_count, exercise_unit)

    @requires_database()
    def on_compare_same_months(self) -> None:
        """Show comparison chart of exercise progress for the same month across different years.

        Creates a chart showing cumulative exercise values for the selected exercise
        for the same month across different years. The current year is highlighted in red,
        while previous years are shown in different colors.

        """
        exercise = self._get_selected_chart_exercise()
        exercise_type = self._get_selected_chart_type()
        years_count = self.spinBox_compare_last.value()

        if not exercise:
            # Clear existing chart before showing no data message
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "Please select an exercise")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Get exercise unit for Y-axis label
        exercise_unit = self.db_manager.get_exercise_unit(exercise)

        # Get selected month and current year
        selected_month_index = self.comboBox_compare_same_months.currentIndex()
        selected_month_index = max(selected_month_index, 0)  # Default to January if nothing selected

        today = datetime.now(UTC).astimezone()
        selected_month = selected_month_index + 1  # Convert 0-11 to 1-12
        current_year = today.year

        # Get data for each year
        yearly_data = []
        colors = []
        labels = []

        for _i in range(years_count):
            # Calculate year
            year = current_year - _i

            # Calculate start and end of the same month for this year
            month_start = datetime(year, selected_month, 1, tzinfo=UTC)
            last_day = calendar.monthrange(month_start.year, month_start.month)[1]
            month_end = month_start.replace(day=last_day, hour=23, minute=59, second=59, microsecond=999999)

            # For current year, limit to today only if we're in the selected month or past it
            if year == current_year:
                # Check if the selected month has already started this year
                if today.month >= selected_month:
                    # If we're in the selected month, limit to today
                    if today.month == selected_month:
                        month_end = today
                else:
                    # If the selected month hasn't started yet this year, skip this year
                    continue

            # Format dates for database query
            date_from = month_start.strftime("%Y-%m-%d")
            date_to = month_end.strftime("%Y-%m-%d")

            # Get exercise data for this month
            rows = self.db_manager.get_exercise_chart_data(
                exercise_name=exercise,
                exercise_type=exercise_type if exercise_type != "All types" else None,
                date_from=date_from,
                date_to=date_to,
            )

            if rows:
                # Convert to datetime objects and calculate cumulative values
                cumulative_data = []
                cumulative_value = 0.0

                for date_str, value_str in rows:
                    try:
                        date_obj = datetime.fromisoformat(date_str).replace(tzinfo=UTC)
                        value = float(value_str)
                        cumulative_value += value

                        # Calculate day of month (1-31) for x-axis
                        day_of_month = date_obj.day
                        cumulative_data.append((day_of_month, cumulative_value))
                    except (ValueError, TypeError):
                        continue

                if cumulative_data:
                    # Extend the line horizontally to the end of the month if needed
                    last_day_point = cumulative_data[-1][0] if cumulative_data else 1
                    last_value = cumulative_data[-1][1] if cumulative_data else 0.0
                    days_in_month = calendar.monthrange(year, selected_month)[1]

                    # For current year in the selected month, extend to today; never past real month length
                    if year == current_year and today.month == selected_month:
                        max_day = min(today.day, days_in_month)
                    else:
                        max_day = days_in_month

                    # Add horizontal extension if needed
                    if last_day_point < max_day:
                        cumulative_data.append((max_day, last_value))

                    yearly_data.append(cumulative_data)

                    # Determine color based on whether it's current year or not
                    if year == current_year:
                        colors.append(chart_compare_current_color())
                        labels.append(f"{month_start.strftime('%B %Y')} (Current)")
                    else:
                        colors.append(chart_series_color(max(len(yearly_data) - 1, 0)))
                        labels.append(f"{month_start.strftime('%B %Y')}")

        # In on_compare_same_months, right before early return on 'not yearly_data'
        if not yearly_data:
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "No data for the selected period")
            years_count = self.spinBox_compare_last.value()
            # Tailored message for 'same months' mode:
            selected_month_name = self.comboBox_compare_same_months.currentText()
            self._set_no_data_info_label(f"No data for {selected_month_name.lower()} in the last {years_count} years.")
            return

        # Clear existing chart
        self._clear_layout(self.verticalLayout_charts_content)

        # Create matplotlib figure
        fig = themed_figure(figsize=(12, 6), dpi=100)
        canvas = create_chart_canvas(fig)
        ax = fig.add_subplot(111)

        # Plot each year's data
        # First, plot all non-current years (to ensure current year appears on top)
        current_year_data = None
        current_year_color = None
        current_year_label = None

        for _i, (data, color, label) in enumerate(zip(yearly_data, colors, labels, strict=False)):
            if data:
                x_values = [item[0] for item in data]
                y_values = [item[1] for item in data]

                # Check if this is the current year by looking at the label
                is_current_year = "(Current)" in label

                if is_current_year:
                    # Store current year data to plot last
                    current_year_data = (x_values, y_values)
                    current_year_color = color
                    current_year_label = label
                    continue

                ax.plot(
                    x_values,
                    y_values,
                    color=color,
                    linestyle="--",
                    linewidth=CHART_LINEWIDTH,
                    alpha=0.88,
                    label=label,
                    marker="o" if len(x_values) <= _COMPARE_MARKER_MAX_POINTS else None,
                    markersize=CHART_MARKERSIZE,
                )

        # Now plot the current year last (so it appears on top)
        if current_year_data:
            x_values, y_values = current_year_data

            ax.plot(
                x_values,
                y_values,
                color=current_year_color,
                linestyle="-",
                linewidth=CHART_LINEWIDTH_EMPHASIS,
                alpha=0.95,
                label=current_year_label,
                marker="o" if len(x_values) <= _COMPARE_MARKER_MAX_POINTS else None,
                markersize=CHART_MARKERSIZE,
            )

            if x_values and y_values and current_year_label is not None:
                last_x = x_values[-1]
                last_y = y_values[-1]
                month_year = current_year_label.replace(" (Current)", "")
                value_str = f"{last_y:.1f}".rstrip("0").rstrip(".")
                label_text = f"{month_year}: {value_str}"

                ax.annotate(
                    label_text,
                    (last_x, last_y),
                    textcoords="offset points",
                    xytext=(0, 10),
                    ha="center",
                    **chart_annotation_style(),
                )

        # Customize plot
        ax.set_xlabel("Day of Month", fontsize=CHART_LABEL_FONTSIZE)
        y_label = f"Cumulative Value ({exercise_unit})" if exercise_unit else "Cumulative Value"
        ax.set_ylabel(y_label, fontsize=CHART_LABEL_FONTSIZE)

        # Build title
        selected_month_name = self.comboBox_compare_same_months.currentText()
        chart_title = f"{exercise}"
        if exercise_type and exercise_type != "All types":
            chart_title += f" - {exercise_type}"
        chart_title += f" ({selected_month_name} comparison - last {years_count} years)"
        ax.set_title(chart_title, fontsize=CHART_TITLE_FONTSIZE, fontweight="bold")

        ax.legend(loc="upper left", fontsize=CHART_LEGEND_FONTSIZE)
        style_axes(ax)

        days_in_selected_month = calendar.monthrange(current_year, selected_month)[1]
        ax.set_xlim(1, days_in_selected_month)
        ax.set_xticks(range(1, days_in_selected_month + 1, 2))

        finish_chart_layout(fig)
        self.verticalLayout_charts_content.addWidget(canvas, stretch=1)
        canvas.draw()

        # Add same months recommendations to label_chart_info
        self._add_same_months_recommendations_to_label(exercise, exercise_type, exercise_unit, yearly_data, years_count)

    @requires_database()
    def on_edit_dumbbell_weights(self) -> None:
        """Edit the template dumbbell weights, then sync them to matching exercises."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return
        template_id = self._get_dumbbell_template_exercise_id()
        if template_id is None:
            return
        specs = self.db_manager.get_exercise_weight_type_specs(template_id)
        used_names = {spec.name for spec in specs if self.db_manager.count_process_records_for_type_name(spec.name) > 0}
        drafts = [
            WeightDraft(
                original_name=spec.name,
                name=spec.name,
                calories_modifier=spec.calories_modifier,
                name_local=spec.name_local,
            )
            for spec in specs
        ]
        dialog = DumbbellWeightsDialog(self, drafts, used_names=used_names)
        if dialog.exec() != dialog.DialogCode.Accepted:
            return
        plan = build_weight_edit_plan(dialog.drafts(), [spec.name for spec in specs])
        if isinstance(plan, str):
            message_box.warning(self, "Edit dumbbell weights", plan)
            return
        blocked = blocked_weight_deletes(plan.to_delete, used_names)
        if blocked:
            message_box.warning(
                self,
                "Edit dumbbell weights",
                "These weights are used in sets and cannot be deleted: " + ", ".join(blocked),
            )
            return
        if not self._apply_dumbbell_weight_edit_plan(plan, template_id):
            message_box.warning(self, "Edit dumbbell weights", "Failed to save dumbbell weights.")
            return
        self._mark_exercises_changed()
        added = self._sync_dumbbell_weight_types(notify=False)
        self.update_all()
        if added:
            message_box.information(
                self,
                "Edit dumbbell weights",
                f"Saved. Added {added} dumbbell weight type(s) to matching exercises.",
            )
            return
        message_box.information(self, "Edit dumbbell weights", "Dumbbell weights saved.")

    def on_exercise_selection_changed_list(self) -> None:
        """Handle exercise selection change in the list view."""
        exercise = self._get_current_selected_exercise()
        if not exercise:
            self.comboBox_type.setEnabled(False)
            refresh_exercise_state_label(self, None)
            self.label_unit.setText("")
            self.label_last_date_count_today.setText("")
            self._apply_count_input_mode("")
            self._update_fitness_status_bar()
            return

        # Check if database manager is available and connection is open
        if not self._validate_database_connection():
            logger.warning("Database manager not available or connection not open")
            self.comboBox_type.setEnabled(False)
            refresh_exercise_state_label(self, None)
            self.label_exercise.setText("Database error")
            self.label_unit.setText("")
            self.label_last_date_count_today.setText("")
            self._apply_count_input_mode("")
            self._update_fitness_status_bar()
            return

        # Update exercise name label
        refresh_exercise_state_label(
            self,
            format_favorite_exercise_label(
                exercise,
                favorite=exercise in (self.db_manager.get_favorite_exercise_names() if self.db_manager else set()),
                dumbbell=exercise in self._cached_dumbbell_exercise_names(),
            ),
        )

        # Check if a new AVIF needs to be loaded
        if self.avif_manager:
            current_avif_exercise = self.avif_manager.get_current_exercise("main")
            if current_avif_exercise != exercise:
                self._load_exercise_avif(exercise, "main")

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            ex_id = self.db_manager.get_id("exercises", "name", exercise)
            if ex_id is None:
                logger.info("%s", f"Exercise '{exercise}' not found in database")
                self.comboBox_type.setEnabled(False)
                self.label_unit.setText("")
                self.label_last_date_count_today.setText("")
                self._apply_count_input_mode("")
                self._update_fitness_status_bar()
                return

            # Get exercise unit and display it in separate label
            unit = self.db_manager.get_exercise_unit(exercise)
            self.label_unit.setText(unit)
            self._apply_count_input_mode(unit)

            # Get last exercise date (regardless of type)
            last_date = self.db_manager.get_last_exercise_date(ex_id)

            # Get total value for today
            total_today = self.db_manager.get_exercise_total_today(ex_id)

            # Format the date and count text for separate label
            date_parts = []

            if last_date:
                try:
                    date_obj = datetime.fromisoformat(last_date).replace(tzinfo=UTC)
                    formatted_date = date_obj.strftime("%b %d, %Y")  # e.g., "Dec 13, 2025"
                    date_parts.append(f"Last: {formatted_date}")
                except ValueError:
                    date_parts.append(f"Last: {last_date}")
            else:
                date_parts.append("Last: Never")

            # Add today's total if it's greater than 0
            if total_today > 0:
                # Format total based on whether it's an integer or float
                if total_today == int(total_today):
                    total_text = f"Today: {int(total_today)} {unit}"
                else:
                    total_text = f"Today: {total_today:.1f} {unit}"
                date_parts.append(total_text)

            # Join parts with comma and space
            self.label_last_date_count_today.setText(", ".join(date_parts))
            self._update_fitness_status_bar()

            # Get all types for this exercise
            types = self.db_manager.get_exercise_types(ex_id)

            # Find the most recently used type and value for this exercise
            try:
                last_type = ""
                last_value = ""
                last_record = self.db_manager.get_last_exercise_record(ex_id)
                if last_record:
                    last_type, last_value = last_record

                selected_type = default_exercise_type(
                    types,
                    preferred="",
                    last_used=last_type,
                    type_required=self.db_manager.is_exercise_type_required(ex_id),
                )
                set_combo_plain_items(
                    self.comboBox_type,
                    types,
                    leading_empty=True,
                    select=selected_type,
                )
                self.comboBox_type.setEnabled(len(types) > 0)

                if last_record:
                    # Set spinBox_count value based on exercise _id
                    if ex_id == self.id_steps:  # Steps exercise - set to 0 (empty)
                        self._set_count_value(0)

                        # For Steps exercise, set date to first day without records
                        current_date = self.dateEdit.date()
                        today = QDate.currentDate()
                        if current_date == today:
                            first_empty_date = self._get_first_day_without_steps_record(ex_id)
                            self.dateEdit.setDate(first_empty_date)
                    else:  # Other exercises - use last value
                        try:
                            value = int(float(last_value))
                            self._set_count_value(value)
                        except (ValueError, TypeError):
                            # If conversion fails, keep default value
                            logger.exception(
                                "Could not convert last value '%s' to int for exercise '%s'",
                                last_value,
                                exercise,
                            )
                elif ex_id == self.id_steps:  # Steps exercise - set to 0 (empty)
                    self._set_count_value(0)

                    # For Steps exercise, set date to first day without records
                    current_date = self.dateEdit.date()
                    today = QDate.currentDate()
                    if current_date == today:
                        first_empty_date = self._get_first_day_without_steps_record(ex_id)
                        self.dateEdit.setDate(first_empty_date)

            except Exception:
                logger.exception("%s", f"Error getting last exercise record for '{exercise}'")
                # Continue without setting last values

        except Exception:
            logger.exception("Error in exercise selection changed")
            self.comboBox_type.setEnabled(False)
            self.label_unit.setText("Error loading data")
            self.label_last_date_count_today.setText("Error loading data")
            self._apply_count_input_mode("")
            self._update_fitness_status_bar()

        if exercise:
            # Sync selection across widgets
            self._sync_exercise_selection(exercise, source="list")

            # Move focus to spinBox_count and select all text (not while typing a filter)
            if not self._suppress_exercise_count_focus:
                QTimer.singleShot(0, self._focus_and_select_spinbox_count)

    def on_exercise_type_changed(self, _index: int = -1) -> None:
        """Handle exercise type combobox selection change and sync with statistics.

        Args:

        - `_index` (`int`): Index from Qt signal (ignored, but required for signal compatibility). Defaults to `-1`.

        """
        # Get current exercise from list view
        current_exercise = self._get_current_selected_exercise()
        if not current_exercise:
            return

        # Update statistics exercise combobox if statistics tab is initialized
        if hasattr(self, "_statistics_initialized"):
            # Block signals to prevent recursive updates
            self.comboBox_records_select_exercise.blockSignals(True)  # noqa: FBT003

            # Find and select the current exercise in statistics combobox
            index = self.comboBox_records_select_exercise.findText(current_exercise)
            if index >= 0:
                self.comboBox_records_select_exercise.setCurrentIndex(index)

            # Unblock signals
            self.comboBox_records_select_exercise.blockSignals(False)  # noqa: FBT003

    def on_export_csv(self) -> None:
        """Save the process table as CSV (Excel is also offered in the dialog)."""
        self._export_named_table("process", prefer="csv")

    def on_export_excel(self) -> None:
        """Save the process table as Excel (CSV is also offered in the dialog)."""
        self._export_named_table("process", prefer="xlsx")

    def on_fitness_add_by_voice(self) -> None:
        """Record speech, transcribe via BotHub, convert to set TSV, then open preview dialog."""
        self._run_fitness_add_by_voice()

    def on_open_exercise_image_lightbox(self) -> None:
        """Open the selected exercise AVIF in a window-sized lightbox."""
        self._open_exercise_media_lightbox()

    def on_open_exercise_images_folder(self) -> None:
        """Open the `fitness_img` folder that stores exercise AVIF media."""
        img_dir = self._resolve_exercise_images_dir()
        if img_dir is None:
            message_box.warning(
                self,
                "Exercise Images",
                "Exercise images folder path is not available.",
            )
            return
        try:
            img_dir.mkdir(parents=True, exist_ok=True)
            h.file.open_file_or_folder(img_dir)
        except OSError as exc:
            message_box.warning(self, "Exercise Images", f"Could not open folder:\n{exc}")

    @requires_database()
    def on_process_selection_changed(self, current: QModelIndex, _previous: QModelIndex) -> None:
        """Handle process table selection change and update form fields.

        Updates the form fields (exercise, quantity, type, AVIF image) based on
        the currently selected process record in the table.

        Args:

        - `current` (`QModelIndex`): Currently selected index.
        - `_previous` (`QModelIndex`): Previously selected index.

        """
        if not current.isValid():
            # If no selection, keep current form state
            return
        if bool(current.data(IS_DAY_HEADER_ROLE)) or bool(current.data(IS_MONTH_HEADER_ROLE)):
            return

        try:
            source_index, source_model = map_process_index_to_source(current)
            if not source_index.isValid() or source_model is None:
                return

            row = source_index.row()
            exercise_name = parse_exercise_display_name(source_model.data(source_model.index(row, 0)) or "")
            type_name = source_model.data(source_model.index(row, 1)) or ""
            value_with_unit = source_model.data(source_model.index(row, 2)) or ""
            value_str = value_with_unit.split()[0] if value_with_unit else "0"

            if exercise_name:
                self._select_exercise_in_list(exercise_name)
                QTimer.singleShot(
                    50, lambda: self._update_form_from_process_selection(exercise_name, type_name, value_str)
                )

        except Exception:
            logger.exception("Error in process selection changed")

    def on_radio_button_changed(self) -> None:
        """Handle radio button selection change in chart type group."""
        btn = self.sender()
        if isinstance(btn, QRadioButton) and not btn.isChecked():
            return
        self._sync_fitness_chart_toolbar_mode()
        self._schedule_chart_update(50)

    @requires_database()
    def on_refresh_statistics(self) -> None:
        """Populate the statistics table view with records data using database manager."""
        # Set current mode to records
        self.current_statistics_mode = "records"

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Clear any existing spans before creating new view
            self.tableView_statistics.clearSpans()

            # Get selected exercise from comboBox_records_select_exercise
            selected_exercise = self.comboBox_records_select_exercise.currentText()
            record_count = self.spinBox_record_count.value()

            local_now = datetime.now(UTC).astimezone()
            one_year_ago_str = (local_now - timedelta(days=365)).strftime("%Y-%m-%d")

            # Top-N per exercise/type in SQL; loading the full process table here was
            # the main statistics-tab cost on large databases.
            rows = self.db_manager.get_filtered_statistics_data(
                exercise_name=selected_exercise or None,
                limit=record_count,
            )
            year_rows = self.db_manager.get_filtered_statistics_data(
                exercise_name=selected_exercise or None,
                limit=record_count,
                date_from=one_year_ago_str,
            )

            if not rows:
                # If no data, show empty table
                empty_model = QStandardItemModel()
                empty_model.setHorizontalHeaderLabels(
                    [
                        "Exercise",
                        "Type",
                        "All-Time Value",
                        "All-Time Unit",
                        "All-Time Date",
                        "Year Value",
                        "Year Unit",
                        "Year Date",
                    ]
                )
                self.tableView_statistics.setModel(empty_model)
                self.models["statistics"] = None  # Clear the model reference

                # Set up stretching for empty table too
                header = self.tableView_statistics.horizontalHeader()
                header.setSectionResizeMode(0, header.ResizeMode.Stretch)  # Exercise - stretches
                header.setSectionResizeMode(1, header.ResizeMode.Stretch)  # Type - stretches
                header.setSectionResizeMode(2, header.ResizeMode.ResizeToContents)  # All-Time Value - compact
                header.setSectionResizeMode(3, header.ResizeMode.ResizeToContents)  # All-Time Unit - compact
                header.setSectionResizeMode(4, header.ResizeMode.Stretch)  # All-Time Date - stretches
                header.setSectionResizeMode(5, header.ResizeMode.ResizeToContents)  # Year Value - compact
                header.setSectionResizeMode(6, header.ResizeMode.ResizeToContents)  # Year Unit - compact
                header.setSectionResizeMode(7, header.ResizeMode.Stretch)  # Year Date - stretches
                header.setStretchLastSection(False)

                # Update statistics AVIF
                self._update_statistics_avif()
                return

            # Calculate key date boundaries relative to local time
            today_date = local_now.date()
            yesterday_date = today_date - timedelta(days=1)
            thirty_days_ago = today_date - timedelta(days=30)
            year_days_ago = today_date - timedelta(days=365)

            today = today_date.strftime("%Y-%m-%d")
            yesterday = yesterday_date.strftime("%Y-%m-%d")

            # Group data by exercise and type combination
            grouped: defaultdict[str, list[tuple]] = defaultdict(list)
            grouped_year: defaultdict[str, list[tuple]] = defaultdict(list)

            for ex_name, tp_name, val, record_date in rows:
                _key = f"{ex_name} {tp_name}".strip()
                grouped[_key].append((ex_name, tp_name, val, record_date))

            for ex_name, tp_name, val, record_date in year_rows:
                _key = f"{ex_name} {tp_name}".strip()
                grouped_year[_key].append((ex_name, tp_name, val, record_date))

            # Prepare table data
            table_data = []
            span_info = []

            def _decorate_record_date(date_str: str, *, include_last_year_marker: bool = True) -> str:
                """Decorate record date with recency markers."""
                if not date_str:
                    return ""

                if date_str == today:
                    return f"{date_str} ← 🏆TODAY 📅"
                if date_str == yesterday:
                    return f"{date_str} ← 🏆YESTERDAY 📅"

                try:
                    record_date = datetime.fromisoformat(date_str).date()
                except ValueError:
                    return date_str

                if record_date >= thirty_days_ago:
                    return f"{date_str} ← 🏆LAST 30 DAYS 📅"
                if include_last_year_marker and record_date >= year_days_ago:
                    return f"{date_str} ← 🏆LAST 365 DAYS 📅"

                return date_str

            # Define base column colors
            base_column_colors = [
                QColor(240, 248, 255),  # Exercise column - Alice Blue
                QColor(248, 255, 240),  # Type column - Honeydew
                QColor(255, 248, 240),  # All-Time Value column - Seashell
                QColor(255, 248, 240),  # All-Time Unit column - Seashell
                QColor(255, 248, 240),  # All-Time Date column - Seashell
                QColor(248, 240, 255),  # Year Value column - Lavender
                QColor(248, 240, 255),  # Year Unit column - Lavender
                QColor(248, 240, 255),  # Year Date column - Lavender
            ]

            current_row = 0

            # One lookup for the whole table; per-row lookups cost two queries per row.
            exercise_units = self.db_manager.get_exercise_units()

            for exercise_group_index, (_key, entries) in enumerate(grouped.items()):
                # Sort all-time entries: first by value (descending), then by date (descending)
                entries.sort(key=lambda x: (x[2], x[3]), reverse=True)

                # Get year entries for this group and sort the same way
                year_entries = grouped_year.get(_key, [])
                year_entries.sort(key=lambda x: (x[2], x[3]), reverse=True)

                group_start_row = current_row

                # Determine if this exercise group should be light (even) or dark (odd)
                is_light_group = exercise_group_index % 2 == 0

                # Determine how many rows we need (max of both groups, up to spinBox_record_count value)
                record_count = self.spinBox_record_count.value()
                max_rows = min(max(len(entries), len(year_entries)), record_count)

                for i in range(max_rows):
                    # Get all-time data if available
                    if i < len(entries):
                        ex_name, tp_name, val, record_date = entries[i]
                        unit = exercise_units.get(ex_name, "times")
                        val_str = f"{val:g}"
                        date_display = _decorate_record_date(record_date)
                    else:
                        ex_name, tp_name = entries[0][:2] if entries else ("", "")
                        unit = ""
                        val_str = ""
                        date_display = ""

                    # Get year data if available
                    if i < len(year_entries):
                        _, _, year_val, year_date = year_entries[i]
                        year_unit = exercise_units.get(ex_name, "times") if ex_name else ""
                        year_val_str = f"{year_val:g}"
                        year_date_display = _decorate_record_date(year_date, include_last_year_marker=False)
                    else:
                        year_val_str = ""
                        year_unit = ""
                        year_date_display = ""

                    # For the first row of each group, include exercise and type names
                    # For subsequent rows, use empty strings (they will be spanned)
                    if i == 0:
                        exercise_display = format_favorite_exercise_label(
                            ex_name,
                            favorite=False,
                            dumbbell=ex_name in self._cached_dumbbell_exercise_names(),
                        )
                        type_display = tp_name or ""
                    else:
                        exercise_display = ""
                        type_display = ""

                    # Add row to table data
                    table_data.append(
                        [
                            exercise_display,
                            type_display,
                            val_str,
                            unit,
                            date_display,
                            year_val_str,
                            year_unit,
                            year_date_display,
                            is_light_group,  # Group brightness flag
                        ]
                    )

                    current_row += 1

                # Store span information for this group
                if max_rows > 1:
                    span_info.append((group_start_row, max_rows, ex_name, tp_name or ""))

            # Create and populate model
            model = QStandardItemModel()
            model.setHorizontalHeaderLabels(
                [
                    "Exercise",
                    "Type",
                    "All-Time Value",
                    "All-Time Unit",
                    "All-Time Date",
                    "Year Value",
                    "Year Unit",
                    "Year Date",
                ]
            )

            for row_data in table_data:
                items = []
                is_light_group = row_data[8]  # Group brightness flag

                # Create items for all columns except the brightness flag
                for col_idx, value in enumerate(row_data[:8]):  # Only first 8 elements (exclude flag)
                    item = QStandardItem(str(value))

                    # Get base column color
                    base_color = base_column_colors[col_idx]

                    # Modify color based on exercise group brightness
                    if is_light_group:
                        # Light group - use base color as is
                        final_color = base_color
                    else:
                        # Dark group - make color darker
                        final_color = QColor(
                            int(base_color.red() * 0.85), int(base_color.green() * 0.85), int(base_color.blue() * 0.85)
                        )

                    set_readable_cell_fill(item, final_color, band_index=0 if is_light_group else 1)

                    # For "TODAY" or "YESTERDAY" entries, make text bold
                    if any(marker in str(value) for marker in ("TODAY", "YESTERDAY", "LAST 30 DAYS", "LAST 365 DAYS")):
                        font = item.font()
                        font.setBold(True)
                        item.setFont(font)

                    items.append(item)

                model.appendRow(items)

            # Set model to table view
            self.tableView_statistics.setModel(model)
            self.models["statistics"] = None  # Clear the model reference since it's not a proxy model

            # Connect selection signal for statistics table
            selection_model = self.tableView_statistics.selectionModel()
            if selection_model:
                selection_model.currentRowChanged.connect(self.on_statistics_selection_changed)

            # Apply spans after setting the model
            for start_row, row_count, exercise_name, type_name in span_info:
                # Always span the Exercise column (column 0)
                self.tableView_statistics.setSpan(start_row, 0, row_count, 1)

                # Always span the Type column (column 1)
                self.tableView_statistics.setSpan(start_row, 1, row_count, 1)

                # Determine if this group is light or dark for spanned cells
                is_light_for_span = table_data[start_row][8]

                # Set the text for the spanned cells with proper background
                exercise_item = QStandardItem(
                    format_favorite_exercise_label(
                        exercise_name,
                        favorite=False,
                        dumbbell=exercise_name in self._cached_dumbbell_exercise_names(),
                    )
                )
                type_item = QStandardItem(type_name)

                if is_light_for_span:
                    set_readable_cell_fill(exercise_item, base_column_colors[0], band_index=0)
                    set_readable_cell_fill(type_item, base_column_colors[1], band_index=0)
                else:
                    dark_exercise_color = QColor(
                        int(base_column_colors[0].red() * 0.85),
                        int(base_column_colors[0].green() * 0.85),
                        int(base_column_colors[0].blue() * 0.85),
                    )
                    dark_type_color = QColor(
                        int(base_column_colors[1].red() * 0.85),
                        int(base_column_colors[1].green() * 0.85),
                        int(base_column_colors[1].blue() * 0.85),
                    )
                    set_readable_cell_fill(exercise_item, dark_exercise_color, band_index=1)
                    set_readable_cell_fill(type_item, dark_type_color, band_index=1)

                model.setItem(start_row, 0, exercise_item)
                model.setItem(start_row, 1, type_item)

            # Custom column width setup for statistics table
            header = self.tableView_statistics.horizontalHeader()

            # Set specific resize modes for each column
            header.setSectionResizeMode(0, header.ResizeMode.Interactive)  # Exercise - fixed width, resizable
            header.setSectionResizeMode(1, header.ResizeMode.Interactive)  # Type - fixed width, resizable
            header.setSectionResizeMode(2, header.ResizeMode.ResizeToContents)  # All-Time Value - compact
            header.setSectionResizeMode(3, header.ResizeMode.ResizeToContents)  # All-Time Unit - compact
            header.setSectionResizeMode(4, header.ResizeMode.Interactive)  # All-Time Date - fixed width, resizable
            header.setSectionResizeMode(5, header.ResizeMode.ResizeToContents)  # Year Value - compact
            header.setSectionResizeMode(6, header.ResizeMode.ResizeToContents)  # Year Unit - compact
            header.setSectionResizeMode(7, header.ResizeMode.Stretch)  # Year Date - stretches to fill remaining

            # Set specific widths for columns
            self.tableView_statistics.setColumnWidth(0, 120)  # Exercise - shorter
            self.tableView_statistics.setColumnWidth(1, 100)  # Type - shorter
            self.tableView_statistics.setColumnWidth(2, 80)  # All-Time Value - compact
            self.tableView_statistics.setColumnWidth(3, 60)  # All-Time Unit - compact
            self.tableView_statistics.setColumnWidth(4, 200)  # All-Time Date - wider
            self.tableView_statistics.setColumnWidth(5, 80)  # Year Value - compact
            self.tableView_statistics.setColumnWidth(6, 60)  # Year Unit - compact
            # Year Date column (7) will stretch to fill remaining space

            # Disable automatic last section stretching since we set it manually
            header.setStretchLastSection(True)

            # Set minimum widths for compact columns to ensure readability
            self.tableView_statistics.setColumnWidth(2, 80)  # All-Time Value
            self.tableView_statistics.setColumnWidth(3, 60)  # All-Time Unit
            self.tableView_statistics.setColumnWidth(5, 80)  # Year Value
            self.tableView_statistics.setColumnWidth(6, 60)  # Year Unit

            # Disable alternating row colors since we have custom colors
            self.tableView_statistics.setAlternatingRowColors(False)
            apply_stored_table_header_sort(self.tableView_statistics)

            # Update statistics AVIF
            self._update_statistics_avif()

            # Trigger initial AVIF load for first row if no selection
            QTimer.singleShot(100, self._update_statistics_avif)

        except Exception as e:
            message_box.warning(self, "Statistics Error", f"Failed to load statistics: {e}")

    def on_select_exercise_button_clicked(self) -> None:
        """Open a modal dialog to select an exercise with AVIF previews."""
        selected = self._open_select_exercise_dialog()
        if not selected:
            return
        selected_exercise = selected[0]
        if not self._select_exercise_in_list(selected_exercise):
            self._update_comboboxes(selected_exercise=selected_exercise)

        # Programmatic selection may not emit currentChanged (e.g. same row re-selected)
        self.on_exercise_selection_changed_list()

        selection_model = self.listView_exercises.selectionModel()
        if selection_model:
            current_index = selection_model.currentIndex()
            if current_index.isValid():
                self.listView_exercises.scrollTo(
                    current_index,
                    QAbstractItemView.ScrollHint.PositionAtCenter,
                )

    def on_show_exercise_goal_recommendations(self) -> None:
        """Show exercise goal recommendations for all exercises in the statistics table.

        This method generates a table showing goal recommendations for each exercise
        based on the compare_last functionality, displaying how much more is needed
        to reach previous month's goals and maximum goals over the last N months.

        """
        # Set current mode to exercise_goal_recommendations
        self.current_statistics_mode = "exercise_goal_recommendations"

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Clear any existing spans from previous statistics view
            self.tableView_statistics.clearSpans()

            # Get all exercises from database
            exercises_data = self.db_manager.get_all_exercises()

            if not exercises_data:
                # If no exercises, show empty table
                empty_model = QStandardItemModel()
                empty_model.setHorizontalHeaderLabels(
                    [
                        "Exercise",
                        "Unit",
                        "Current Progress",
                        "Last Month Goal",
                        "Max Goal",
                        "Remaining to Last Month",
                        "Remaining to Max",
                        "Daily Needed (Last Month)",
                        "Daily Needed (Max)",
                    ]
                )
                self.tableView_statistics.setModel(empty_model)
                self.models["statistics"] = None

                # Configure header
                header = self.tableView_statistics.horizontalHeader()
                for i in range(header.count() - 1):
                    header.setSectionResizeMode(i, header.ResizeMode.Interactive)
                header.setSectionResizeMode(header.count() - 1, header.ResizeMode.Stretch)
                for i in range(header.count() - 1):
                    self.tableView_statistics.setColumnWidth(i, 150)

                self._update_statistics_avif()
                return

            # Get months count from spinBox_compare_last
            months_count = self.spinBox_compare_last.value()

            # One query for the whole catalog; per-exercise queries here cost
            # len(exercises) * months_count round-trips.
            monthly_data_by_exercise = self._get_monthly_data_for_exercises(
                [str(record[1]) for record in exercises_data],
                months_count,
            )

            # Generate recommendations for each exercise
            table_data = []

            for exercise_record in exercises_data:
                # Extract exercise data from the record [_id, name, unit, is_type_required, calories_per_unit]
                exercise_name = exercise_record[1]  # name is at index 1
                exercise_unit = exercise_record[2]  # unit is at index 2
                unit_text = f" {exercise_unit}" if exercise_unit else ""

                try:
                    monthly_data = monthly_data_by_exercise.get(str(exercise_name), [])

                    if not monthly_data or not any(month_data for month_data in monthly_data):
                        # No data for this exercise
                        table_data.append(
                            [
                                exercise_name,
                                exercise_unit or "",
                                "0",
                                "No data",
                                "No data",
                                "N/A",
                                "N/A",
                                "N/A",
                                "N/A",
                                3,  # Dark red - no data
                            ]
                        )
                        continue

                    # Calculate goals and recommendations
                    recommendations = self._calculate_exercise_recommendations(
                        exercise_name, monthly_data, months_count, exercise_unit
                    )

                    # Determine exercise status for color coding
                    # 0 = green (all goals achieved), 1 = orange (incomplete goals),
                    # 2 = yellow (no records in current and previous month), 3 = dark red (no data)
                    if recommendations["last_month_value"] <= 0 and recommendations["max_value"] <= 0:
                        color_priority = 3  # Dark red - no data
                    elif recommendations["remaining_to_last_month"] <= 0 and recommendations["remaining_to_max"] <= 0:
                        color_priority = 0  # Green - all goals achieved
                    else:
                        # Check if there are records in current and previous month
                        current_month_has_data = len(monthly_data) > 0 and len(monthly_data[0]) > 0
                        previous_month_has_data = len(monthly_data) > 1 and len(monthly_data[1]) > 0

                        # Yellow - no records in current and previous month,
                        # Orange - incomplete goals but has recent records
                        color_priority = 2 if not current_month_has_data and not previous_month_has_data else 1

                    # Add row to table data with color information
                    table_data.append(
                        [
                            exercise_name,
                            exercise_unit or "",
                            f"{int(recommendations['current_progress'])}{unit_text}",
                            f"{int(recommendations['last_month_value'])}{unit_text}"
                            if recommendations["last_month_value"] > 0
                            else "No data",
                            f"{int(recommendations['max_value'])}{unit_text}",
                            f"{int(recommendations['remaining_to_last_month'])}{unit_text}"
                            if recommendations["remaining_to_last_month"] > 0
                            else "✅",
                            f"{int(recommendations['remaining_to_max'])}{unit_text}"
                            if recommendations["remaining_to_max"] > 0
                            else "✅",
                            f"{int(recommendations['daily_needed_last_month'])}{unit_text}"
                            if recommendations["daily_needed_last_month"] > 0
                            else "✅",
                            f"{int(recommendations['daily_needed_max'])}{unit_text}"
                            if recommendations["daily_needed_max"] > 0
                            else "✅",
                            color_priority,  # Add color priority as last element
                        ]
                    )

                except Exception:
                    logger.exception("❌ Error processing exercise %s", exercise_name)
                    # Add error row
                    table_data.append(
                        [
                            exercise_name,
                            "Error",
                            "Error",
                            "Error",
                            "Error",
                            "Error",
                            "Error",
                            "Error",
                            "Error",
                            3,  # Dark red - error
                        ]
                    )
                    continue

            # Sort table data by color priority: green (0), orange (1), yellow (2), dark red (3)
            table_data.sort(key=lambda x: x[-1])

            # Create and populate model
            model = QStandardItemModel()
            model.setHorizontalHeaderLabels(
                [
                    "Exercise",
                    "Unit",
                    "Current Progress",
                    "Last Month Goal",
                    "Max Goal",
                    "Remaining to Last Month",
                    "Remaining to Max",
                    "Daily Needed (Last Month)",
                    "Daily Needed (Max)",
                ]
            )

            color_priority_green = 0
            color_priority_orange = 1
            color_priority_yellow = 2
            color_priority_dark_red = 3

            for row_data in table_data:
                items = []
                color_priority = row_data[-1]  # Get color priority from last element

                # Create items for display columns only (exclude the color priority)
                for _col_idx, value in enumerate(row_data[:-1]):  # Exclude last element (color priority)
                    item = QStandardItem(str(value))

                    # Apply color based on priority
                    if color_priority == color_priority_green:  # Green - all goals achieved
                        set_readable_cell_fill(item, QColor(200, 255, 200))
                    elif color_priority == color_priority_orange:  # Orange - no records in current and previous month
                        set_readable_cell_fill(item, QColor(255, 255, 150))
                    elif color_priority == color_priority_yellow:  # Yellow - incomplete goals but has recent records
                        set_readable_cell_fill(item, QColor(255, 200, 150))
                    elif color_priority == color_priority_dark_red:  # Dark red - no data or error
                        set_readable_cell_fill(item, QColor(255, 150, 150))

                    items.append(item)
                model.appendRow(items)

            # Set model to table view
            self.tableView_statistics.setModel(model)
            self.models["statistics"] = None

            # Connect selection signal for statistics table
            self._connect_table_signals("statistics", self.on_statistics_selection_changed)

            # Configure header with mixed approach: interactive + stretch last
            header = self.tableView_statistics.horizontalHeader()
            # Set first columns to interactive (resizable)
            for i in range(header.count() - 1):
                header.setSectionResizeMode(i, header.ResizeMode.Interactive)
            # Set last column to stretch to fill remaining space
            header.setSectionResizeMode(header.count() - 1, header.ResizeMode.Stretch)
            # Set default column widths for resizable columns
            for i in range(header.count() - 1):
                self.tableView_statistics.setColumnWidth(i, 120)

            # Disable alternating row colors since we have custom color coding
            self.tableView_statistics.setAlternatingRowColors(False)
            apply_stored_table_header_sort(self.tableView_statistics)

            # Update statistics AVIF
            self._update_statistics_avif()

            # Trigger initial AVIF load for first row if no selection
            QTimer.singleShot(100, self._update_statistics_avif)

        except Exception as e:
            message_box.warning(
                self, "Exercise Goal Recommendations Error", f"Failed to load exercise goal recommendations: {e}"
            )

    @requires_database()
    def on_show_last_exercises(self) -> None:
        """Show last execution dates for all exercises in the statistics table."""
        # Set current mode to last_exercises
        self.current_statistics_mode = "last_exercises"

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Clear any existing spans from previous statistics view
            self.tableView_statistics.clearSpans()

            # Get last exercise dates using database manager
            exercise_dates = self.db_manager.get_last_exercise_dates()

            if not exercise_dates:
                # If no data, show empty table
                empty_model = QStandardItemModel()
                empty_model.setHorizontalHeaderLabels(["Exercise", "Last Execution Date", "Days Ago"])
                self.tableView_statistics.setModel(empty_model)
                self.models["statistics"] = None  # Clear the model reference

                # Configure header with mixed approach: interactive + stretch last
                header = self.tableView_statistics.horizontalHeader()
                # Set first columns to interactive (resizable)
                for i in range(header.count() - 1):
                    header.setSectionResizeMode(i, header.ResizeMode.Interactive)
                # Set last column to stretch to fill remaining space
                header.setSectionResizeMode(header.count() - 1, header.ResizeMode.Stretch)
                # Set default column widths for resizable columns
                for i in range(header.count() - 1):
                    self.tableView_statistics.setColumnWidth(i, 150)

                # Update statistics AVIF
                self._update_statistics_avif()
                return

            # Calculate days ago for each exercise
            today = datetime.now(UTC).astimezone().date()
            table_data: list[tuple[str, str, str, QColor]] = []

            for exercise_name, last_date_str in exercise_dates:
                try:
                    last_date = datetime.fromisoformat(last_date_str).date()
                    days_ago = (today - last_date).days

                    # Format the display date
                    formatted_date = last_date.strftime("%Y-%m-%d (%b %d)")

                    # Add emoji for recent activities
                    days_in_week = 7
                    days_in_month = 30
                    if days_ago == 0:
                        days_display = "Today 🔥"
                        row_color = QColor(144, 238, 144)  # Light green for today
                    elif days_ago == 1:
                        days_display = "1 day ago 👍"
                        row_color = QColor(173, 216, 230)  # Light blue for yesterday
                    elif days_ago <= days_in_week:
                        days_display = f"{days_ago} days ago ✅"
                        row_color = QColor(255, 255, 224)  # Light yellow for this week
                    elif days_ago <= days_in_month:
                        days_display = f"{days_ago} days ago ⚠️"
                        row_color = QColor(255, 228, 196)  # Light orange for this month
                    else:
                        days_display = f"{days_ago} days ago ❗"
                        row_color = QColor(255, 192, 203)  # Light pink for longer periods

                    table_data.append(
                        (
                            format_favorite_exercise_label(
                                exercise_name,
                                favorite=False,
                                dumbbell=exercise_name in self._cached_dumbbell_exercise_names(),
                            ),
                            formatted_date,
                            days_display,
                            row_color,
                        )
                    )

                except ValueError:
                    # Skip invalid dates
                    continue

            # Sort by days ago (ascending - most recent first)
            table_data.sort(key=lambda x: int(x[2].split()[0]) if x[2].split()[0].isdigit() else 0)

            # Create and populate model
            model = QStandardItemModel()
            model.setHorizontalHeaderLabels(["Exercise", "Last Execution Date", "Days Ago"])

            for row_data in table_data:
                items = []
                row_color = row_data[3]

                # Create items for display columns only (first 3 elements)
                for col_idx, value in enumerate(row_data[:3]):
                    item = QStandardItem(str(value))

                    set_readable_cell_fill(item, row_color)

                    # Make "Today" entries bold
                    id_col_date = 2
                    if col_idx == id_col_date and "Today" in str(value):
                        font = item.font()
                        font.setBold(True)
                        item.setFont(font)

                    items.append(item)

                model.appendRow(items)

            # Set model to table view
            self.tableView_statistics.setModel(model)
            self.models["statistics"] = None  # Clear the model reference

            # Connect selection signal for statistics table
            self._connect_table_signals("statistics", self.on_statistics_selection_changed)

            # Configure header with mixed approach: interactive + stretch last
            header = self.tableView_statistics.horizontalHeader()
            # Set first columns to interactive (resizable)
            for i in range(header.count() - 1):
                header.setSectionResizeMode(i, header.ResizeMode.Interactive)
            # Set last column to stretch to fill remaining space
            header.setSectionResizeMode(header.count() - 1, header.ResizeMode.Stretch)
            # Set default column widths for resizable columns
            for i in range(header.count() - 1):
                self.tableView_statistics.setColumnWidth(i, 150)

            # Disable alternating row colors since we have custom colors
            self.tableView_statistics.setAlternatingRowColors(False)
            apply_stored_table_header_sort(self.tableView_statistics)

            # Update statistics AVIF
            self._update_statistics_avif()

            # Trigger initial AVIF load for first row if no selection
            QTimer.singleShot(100, self._update_statistics_avif)

        except Exception as e:
            message_box.warning(self, "Last Exercises Error", f"Failed to load last exercises: {e}")

    def on_statistics_exercise_combobox_changed(self, _index: int = -1) -> None:
        """Handle statistics exercise combobox selection change."""
        exercise_name = self.comboBox_records_select_exercise.currentText().strip()
        if exercise_name:
            self._sync_exercise_selection(exercise_name, source="combo")

    def on_statistics_selection_changed(self, _current: QModelIndex, _previous: QModelIndex) -> None:
        """Handle statistics table selection change and update AVIF.

        Args:

        - `_current` (`QModelIndex`): Currently selected index.
        - `_previous` (`QModelIndex`): Previously selected index.

        """
        # Only update AVIF if not in check_steps mode (since check_steps always shows Steps exercise)
        if self.current_statistics_mode != "check_steps":
            self._update_statistics_avif()

    @requires_database()
    def on_sync_dumbbell_weight_types(self) -> None:
        """Add new template dumbbell weights to exercises that already use those types."""
        added = self._sync_dumbbell_weight_types()
        if added:
            self._mark_exercises_changed()
            self.update_all()

    def on_tab_changed(self, index: int) -> None:
        """React to `QTabWidget` index change.

        Args:

        - `index` (`int`): The index of the newly selected tab.

        """
        widget = self.tabWidget.widget(index)
        if widget is self.tab:
            QTimer.singleShot(0, self._apply_sets_splitter_sizes)
            QTimer.singleShot(0, self._adjust_process_table_columns)
            if not self._process_table_reveal_pending:
                QTimer.singleShot(50, self._adjust_process_table_columns)
            return
        if widget is self.tab_workouts:
            if self._workouts_widget is not None:
                self._workouts_widget.refresh()
            return
        if widget is self.tab_2:
            self._ensure_exercises_catalog_loaded()
            apply_exercises_splitter_sizes(self)
            QTimer.singleShot(0, lambda: apply_exercises_splitter_sizes(self))
            return
        if widget is self.tab_charts:  # Exercise Chart tab
            self.update_chart_comboboxes()
            self._load_default_exercise_chart()
            if not self._get_selected_chart_exercise():
                self._select_last_executed_exercise()
            self._update_charts_avif()
        elif widget is self.tab_5:  # Weight tab
            self.set_weight_all_time()
        elif widget is self.tab_4:  # Statistics tab
            self._load_default_statistics()
            # If statistics is already initialized, update with current exercise
            if hasattr(self, "_statistics_initialized"):
                current_exercise = self._get_current_selected_exercise()
                if current_exercise:
                    # Block signals to prevent recursive updates
                    self.comboBox_records_select_exercise.blockSignals(True)  # noqa: FBT003

                    # Find and select the current exercise in statistics combobox
                    index = self.comboBox_records_select_exercise.findText(current_exercise)
                    if index >= 0:
                        self.comboBox_records_select_exercise.setCurrentIndex(index)

                    # Unblock signals
                    self.comboBox_records_select_exercise.blockSignals(False)  # noqa: FBT003

                    # Refresh statistics with the selected exercise
                    self.on_refresh_statistics()

    @requires_database()
    def on_toggle_show_all_records(self) -> None:
        """Toggle between showing all records and limited records (self.count_records_to_show).

        When show_all_records is `False` (default), shows only the last self.count_records_to_show records.
        When `True`, shows all records from the database.

        """
        # Toggle the flag
        self.show_all_records = not self.show_all_records

        # Update button text to reflect current state
        if self.show_all_records:
            set_action_text_with_lucide_icon(
                self.actionShow_All_Set_Records,
                f"📋 Show Last {self.count_records_to_show} Set Records",
            )
        else:
            set_action_text_with_lucide_icon(self.actionShow_All_Set_Records, "📋 Show All Set Records")

        # Reload the process table with the appropriate data
        self.load_process_table()

    def on_weight_selection_changed(self, _current: QModelIndex, _previous: QModelIndex) -> None:
        """Update form fields when weight selection changes in the table.

        Synchronizes the form fields (weight value and date) with the currently
        selected weight record in the table.

        Args:

        - `_current` (`QModelIndex`): Currently selected index.
        - `_previous` (`QModelIndex`): Previously selected index.

        """
        index = self.tableView_weight.currentIndex()
        if not index.isValid():
            # Clear the fields if nothing is selected - use last weight
            last_weight = self._get_last_weight()
            self.doubleSpinBox_weight.setValue(last_weight)
            self.dateEdit_weight.setDate(QDate.currentDate())
            return

        model = self.models["weight"]
        row = index.row()

        # Fill in the fields with data from the selected row
        if model is None:
            return
        weight_value = model.data(model.index(row, 0)) or str(self._get_last_weight())
        weight_date = model.data(model.index(row, 1)) or QDate.currentDate().toString("yyyy-MM-dd")

        try:
            self.doubleSpinBox_weight.setValue(float(weight_value))
        except (ValueError, TypeError):
            self.doubleSpinBox_weight.setValue(self._get_last_weight())

        # Parse and set the date
        try:
            date_obj = QDate.fromString(weight_date, "yyyy-MM-dd")
            if not date_obj.isNull():
                self.dateEdit_weight.setDate(date_obj)
            else:
                self.dateEdit_weight.setDate(QDate.currentDate())
        except Exception:
            logger.exception("Error parsing weight date %s", weight_date)
            self.dateEdit_weight.setDate(QDate.currentDate())

    def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        """Handle window resize event and adjust table column widths proportionally.

        Args:

        - `event` (`QResizeEvent`): The resize event.

        """
        # Call parent resize event first
        super().resizeEvent(event)

        # Adjust process table column widths based on window size
        self._adjust_process_table_columns()
        self._update_layout_for_window_size()

    def set_chart_all_time(self) -> None:
        """Set chart date range to all available data using database manager."""
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, is_all_time=True)
        self._schedule_chart_update(50)

    def set_chart_last_month(self) -> None:
        """Set chart date range to last month."""
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, months=1)
        self._schedule_chart_update(50)

    def set_chart_last_week(self) -> None:
        """Set chart date range to last week."""
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, days=7)
        self._schedule_chart_update(50)

    def set_chart_last_year(self) -> None:
        """Set chart date range to last year."""
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, years=1)
        self._schedule_chart_update(50)

    def set_presentation_mode(self, *, enabled: bool) -> None:
        """Switch between the real fitness database and a temporary fake one."""
        if enabled == self.presentation_mode:
            return
        if self.db_manager is not None:
            self.db_manager.close()
            self.db_manager = None
        self.presentation_mode = enabled
        self._init_database()
        if self._workouts_widget is not None:
            self._workouts_widget.set_database_manager(self.db_manager)
        apply_presentation_window_title(self, enabled=enabled)
        sync_presentation_mode_action(self)
        self.update_all()

    def set_today_date(self) -> None:
        """Set today's date in the date edit fields and last weight value.

        Sets both the main date input field (QDateEdit) and the weight date input field
        (now also QDateEdit) to today's date. Also sets the weight spinbox to the last recorded weight.

        """
        today_qdate = QDate.currentDate()

        # Set the main QDateEdit to today's date
        self.dateEdit.setDate(today_qdate)

        # Set the weight QDateEdit to today's date
        self.dateEdit_weight.setDate(today_qdate)

        # Set the weight spinbox to the last recorded weight
        last_weight = self._get_last_weight()
        self.doubleSpinBox_weight.setValue(last_weight)

    def set_weight_all_time(self) -> None:
        """Set weight chart date range to all available data using database manager."""
        date_from = self.dateEdit_weight_from
        date_to = self.dateEdit_weight_to
        if date_from is None or date_to is None:
            return
        self._set_date_range(date_from, date_to, is_all_time=True)
        self.update_weight_chart()

    def set_weight_last_month(self) -> None:
        """Set weight chart date range to last month."""
        date_from = self.dateEdit_weight_from
        date_to = self.dateEdit_weight_to
        if date_from is None or date_to is None:
            return
        self._set_date_range(date_from, date_to, months=1)
        self.update_weight_chart()

    def set_weight_last_week(self) -> None:
        """Set weight chart date range to last week."""
        date_from = self.dateEdit_weight_from
        date_to = self.dateEdit_weight_to
        if date_from is None or date_to is None:
            return
        self._set_date_range(date_from, date_to, days=7)
        self.update_weight_chart()

    def set_weight_last_year(self) -> None:
        """Set weight chart date range to last year."""
        date_from = self.dateEdit_weight_from
        date_to = self.dateEdit_weight_to
        if date_from is None or date_to is None:
            return
        self._set_date_range(date_from, date_to, years=1)
        self.update_weight_chart()

    @requires_database()
    def show_kcal_chart(self) -> None:
        """Show chart of total calories using database manager."""
        period = self.comboBox_chart_period.currentText()
        date_from = self.dateEdit_chart_from.date().toString("yyyy-MM-dd")
        date_to = self.dateEdit_chart_to.date().toString("yyyy-MM-dd")
        use_max_value = self.checkBox_max_value.isChecked()  # Check if max value mode is enabled

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Get calories data using database manager
        rows = self.db_manager.get_kcal_chart_data(date_from, date_to)

        # Convert to datetime objects for processing
        datetime_data = []
        for date_str, calories in rows:
            try:
                date_obj = datetime.fromisoformat(date_str).replace(tzinfo=UTC)
                datetime_data.append((date_obj, float(calories)))
            except (ValueError, TypeError):
                continue

        # Group data by period with aggregation based on checkbox
        if use_max_value:
            # For calories chart, we need to convert the data format for max grouping
            # Convert from (date_str, calories) to (date_str, calories_str)
            string_rows = [(date_str, str(calories)) for date_str, calories in rows]
            grouped_data = self._group_data_by_period_with_max(string_rows, period, value_type="float")
        else:
            grouped_data = self._group_data_by_period(rows, period, value_type="float")

        # In show_kcal_chart, on no grouped_data
        if not grouped_data:
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "No calories data to display")
            self._set_no_data_info_label("No data for the selected period.")
            return

        # Prepare chart data
        chart_data = list(grouped_data.items())

        # For calories chart, respect the selected date range
        # But don't extend beyond today
        today = datetime.now(UTC).astimezone().strftime("%Y-%m-%d")
        chart_date_from = date_from
        chart_date_to = min(today, date_to)

        # Build chart title with aggregation type
        aggregation_type = "Max" if use_max_value else "Total"
        chart_title = f"Calories burned ({aggregation_type}, {period})"

        # Define custom statistics formatter for calories with aggregation type
        def format_calories_stats(values: list) -> str:
            min_val = min(values)
            max_val = max(values)
            avg_val = sum(values) / len(values)

            if use_max_value:
                # For max values, don't show total (it doesn't make sense)
                return f"Min: {min_val:.1f} kcal | Max: {max_val:.1f} kcal | Avg: {avg_val:.1f} kcal"
            # For sum values, show total
            total_val = sum(values)
            return (
                f"Min: {min_val:.1f} kcal | Max: {max_val:.1f} kcal | "
                f"Avg: {avg_val:.1f} kcal | Total: {total_val:.1f} kcal"
            )

        # Create chart configuration
        from harrix_swiss_knife.apps.common.chart_operations import label_mode_from_combo  # noqa: PLC0415

        chart_config = {
            "title": chart_title,
            "xlabel": "Date",
            "ylabel": f"{aggregation_type} calories (kcal)",
            "color": "orange",
            "show_stats": True,
            "period": period,
            "stats_formatter": format_calories_stats,
            "fill_zero_periods": True,  # Enable zero filling
            "date_from": chart_date_from,  # Use selected start date
            "date_to": chart_date_to,  # Don't go beyond today
            "label_mode": label_mode_from_combo(self),
        }

        self._create_chart(self.verticalLayout_charts_content, chart_data, chart_config)

        # Add calories recommendations to label_chart_info
        self._add_calories_recommendations_to_label()

    @requires_database()
    def show_sets_chart(self) -> None:
        """Show chart of total sets using database manager."""
        period = self.comboBox_chart_period.currentText()
        date_from = self.dateEdit_chart_from.date().toString("yyyy-MM-dd")
        date_to = self.dateEdit_chart_to.date().toString("yyyy-MM-dd")
        use_max_value = self.checkBox_max_value.isChecked()  # Check if max value mode is enabled

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Get sets data using database manager
        rows = self.db_manager.get_sets_chart_data(date_from, date_to)

        # Convert to datetime objects for processing
        datetime_data = []
        for date_str, count in rows:
            try:
                date_obj = datetime.fromisoformat(date_str).replace(tzinfo=UTC)
                datetime_data.append((date_obj, int(count)))
            except (ValueError, TypeError):
                continue

        # Group data by period with aggregation based on checkbox
        if use_max_value:
            # For sets chart, we need to convert the data format for max grouping
            # Convert from (date_str, count) to (date_str, count_str)
            string_rows = [(date_str, str(count)) for date_str, count in rows]
            grouped_data = self._group_data_by_period_with_max(string_rows, period, value_type="int")
        else:
            grouped_data = self._group_data_by_period(rows, period, value_type="int")

        # In show_sets_chart, on no grouped_data
        if not grouped_data:
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "No data to display")
            self._set_no_data_info_label("No data for the selected period.")
            return

        # Prepare chart data
        chart_data = list(grouped_data.items())

        # For sets chart, respect the selected date range
        # But don't extend beyond today
        today = datetime.now(UTC).astimezone().strftime("%Y-%m-%d")
        chart_date_from = date_from
        chart_date_to = min(today, date_to)

        # Build chart title with aggregation type
        aggregation_type = "Max" if use_max_value else "Total"
        chart_title = f"Training sets ({aggregation_type}, {period})"

        # Define custom statistics formatter for sets with aggregation type
        def format_sets_stats(values: list) -> str:
            min_val = int(min(values))
            max_val = int(max(values))
            avg_val = sum(values) / len(values)

            if use_max_value:
                # For max values, don't show total (it doesn't make sense)
                return f"Min: {min_val} | Max: {max_val} | Avg: {avg_val:.1f}"
            # For sum values, show total
            total_val = int(sum(values))
            return f"Min: {min_val} | Max: {max_val} | Avg: {avg_val:.1f} | Total: {total_val}"

        # Create chart configuration
        from harrix_swiss_knife.apps.common.chart_operations import label_mode_from_combo  # noqa: PLC0415

        chart_config = {
            "title": chart_title,
            "xlabel": "Date",
            "ylabel": f"{aggregation_type} number of sets",
            "color": "green",
            "show_stats": True,
            "period": period,
            "stats_formatter": format_sets_stats,
            "fill_zero_periods": True,  # Enable zero filling
            "date_from": chart_date_from,  # Use selected start date
            "date_to": chart_date_to,  # Don't go beyond today
            "label_mode": label_mode_from_combo(self),
        }

        self._create_chart(self.verticalLayout_charts_content, chart_data, chart_config)

        # Add sets recommendations to label_chart_info
        self._add_sets_recommendations_to_label()

    def show_tables(self) -> None:
        """Populate all QTableViews using database manager methods."""
        self._hide_exercise_list_hover_preview()
        if not self._validate_database_connection():
            logger.warning("Database connection not available for showing tables")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            if self._exercises_catalog_loaded:
                self._populate_exercises_catalog_tables()

            # Load process table data with appropriate limit
            self.load_process_table()

            # Refresh weight table (keeping original implementation)
            self._refresh_table("weight", self.db_manager.get_all_weight_records)

            # Configure weight table header - mixed approach: interactive + stretch last
            weight_header = self.tableView_weight.horizontalHeader()
            weight_header.setSectionResizeMode(0, weight_header.ResizeMode.Interactive)
            weight_header.setSectionResizeMode(1, weight_header.ResizeMode.Stretch)
            self.tableView_weight.setColumnWidth(0, 100)  # Weight
            enable_table_header_sorting(self.tableView_weight)
            apply_stored_table_header_sort(self.tableView_weight)

            # Configure exercises table header - image + interactive + stretch last
            if self._exercises_catalog_loaded:
                self._apply_exercise_image_table_stretch_layout(
                    self.tableView_exercises,
                    {
                        1: 200,
                        2: 120,
                        _EXERCISE_TABLE_TYPE_REQUIRED_COLUMN: 100,
                        4: 120,
                    },
                )
                apply_stored_table_header_sort(self.tableView_exercises)

            # Connect selection change signals after models are set
            self._connect_table_selection_signals()

            # Connect auto-save signals after all models are created
            self._connect_table_auto_save_signals()

            # Update sets count for today
            self.update_sets_count_today()

        except Exception as e:
            logger.exception("Error showing tables")
            message_box.warning(self, "Database Error", f"Failed to load tables: {e}")

    def update_all(
        self,
        *,
        is_skip_date_update: bool = False,
        is_preserve_selections: bool = False,
        current_exercise: str | None = None,
        current_type: str | None = None,
    ) -> None:
        """Refresh tables, list view and (optionally) dates."""
        if not self._validate_database_connection():
            logger.warning("Database connection not available for update_all")
            return

        # Reset show_all_records flag to default (show limited records)
        self.show_all_records = False
        set_action_text_with_lucide_icon(self.actionShow_All_Set_Records, "📋 Show All Set Records")

        if is_preserve_selections and current_exercise is None:
            current_exercise = self._get_current_selected_exercise()
            current_type = self.comboBox_type.currentText()

        self.show_tables()

        if is_preserve_selections and current_exercise:
            self._update_comboboxes(
                selected_exercise=current_exercise,
                selected_type=current_type,
            )
        else:
            self._update_comboboxes()

        if not is_skip_date_update:
            self.set_today_date()

        self.update_filter_comboboxes()

        # Update statistics exercise combobox if statistics tab is initialized
        if hasattr(self, "_statistics_initialized"):
            self.update_statistics_exercise_combobox()

        # Load AVIF for the currently selected exercise
        current_exercise_name = self._get_current_selected_exercise()
        if isinstance(current_exercise_name, str):
            self._load_exercise_avif(current_exercise_name, "main")

        # Update other AVIFs
        self._update_charts_avif()

    @requires_database(is_show_warning=False)
    def update_chart_comboboxes(self) -> None:
        """Update exercise and type list views for charts."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            previous_exercise = self._get_selected_chart_exercise()
            # Update exercise list view - sort by last execution date
            exercises = self.db_manager.get_exercises_by_last_execution()
            favorite_names = self.db_manager.get_favorite_exercise_names()

            # Create model for exercise list view
            exercise_model = QStandardItemModel()
            if exercises:
                goal_infos = self._exercise_goal_info_map()
                dumbbell_names = self._cached_dumbbell_exercise_names()
                for exercise in exercises:
                    display_text = format_favorite_exercise_label(
                        exercise,
                        favorite=exercise in favorite_names,
                        extra=goal_infos.get(exercise, ""),
                        dumbbell=exercise in dumbbell_names,
                    )
                    item = QStandardItem(display_text)

                    # Store original exercise name in item data for later retrieval
                    item.setData(exercise, Qt.UserRole)
                    exercise_model.appendRow(item)

            self.listView_chart_exercise.setModel(exercise_model)

            # Connect signals after setting model (disconnect first to avoid duplicates)
            selection_model = self.listView_chart_exercise.selectionModel()
            if selection_model:
                with contextlib.suppress(TypeError):
                    selection_model.currentChanged.disconnect()
                selection_model.currentChanged.connect(self.update_chart_type_listview)
                selection_model.currentChanged.connect(self.on_chart_exercise_changed)

            # Restore previous selection if possible, otherwise select the first item
            if previous_exercise:
                if not self._select_exercise_in_chart_list(previous_exercise) and exercise_model.rowCount() > 0:
                    self.listView_chart_exercise.setCurrentIndex(exercise_model.index(0, 0))
            elif exercise_model.rowCount() > 0:
                self.listView_chart_exercise.setCurrentIndex(exercise_model.index(0, 0))

            # Update type list view
            self.update_chart_type_listview()

        except Exception:
            logger.exception("Error updating chart list views")

    @requires_database(is_show_warning=False)
    def update_chart_type_listview(
        self, current: QModelIndex | None = None, previous: QModelIndex | None = None
    ) -> None:
        """Update chart type list view based on selected exercise.

        Args:

        - `current` (`QModelIndex | None`): Currently selected index. Defaults to invalid index.
        - `previous` (`QModelIndex | None`): Previously selected index. Defaults to invalid index.

        """
        # Avoid mutable or function call defaults; set to None and handle inside
        if current is None:
            current = QModelIndex()
        if previous is None:
            previous = QModelIndex()

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Create model for type list view
            type_model = QStandardItemModel()

            # Add "All types" option
            all_types_item = QStandardItem("All types")
            type_model.appendRow(all_types_item)

            # Get selected exercise from list view
            exercise = self._get_selected_chart_exercise()
            if exercise:
                ex_id = self.db_manager.get_id("exercises", "name", exercise)
                if ex_id is not None:
                    types = self.db_manager.get_exercise_types(ex_id)
                    for type_name in types:
                        item = QStandardItem(type_name)
                        type_model.appendRow(item)

            self.listView_chart_type.setModel(type_model)

            # Connect signals after setting model
            selection_model = self.listView_chart_type.selectionModel()
            if selection_model:
                with contextlib.suppress(TypeError):
                    selection_model.currentChanged.disconnect()
                selection_model.currentChanged.connect(self.on_chart_type_changed)

            # Select first item by default (All types)
            if type_model.rowCount() > 0:
                self.listView_chart_type.setCurrentIndex(type_model.index(0, 0))

        except Exception:
            logger.exception("Error updating chart type list view")

    @requires_database()
    def update_exercise_chart(self) -> None:
        """Update the exercise chart using database manager."""
        exercise = self._get_selected_chart_exercise()
        exercise_type = self._get_selected_chart_type()
        period = self.comboBox_chart_period.currentText()
        date_from = self.dateEdit_chart_from.date().toString("yyyy-MM-dd")
        date_to = self.dateEdit_chart_to.date().toString("yyyy-MM-dd")
        use_max_value = self.checkBox_max_value.isChecked()  # Check if max value mode is enabled

        if not exercise:
            # Clear existing chart before showing no data message
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "Please select an exercise")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Get exercise unit for Y-axis label
        exercise_unit = self.db_manager.get_exercise_unit(exercise)

        # Get chart data using database manager
        rows = self.db_manager.get_exercise_chart_data(
            exercise_name=exercise,
            exercise_type=exercise_type if exercise_type != "All types" else None,
            date_from=date_from,
            date_to=date_to,
        )

        # Convert to datetime objects for processing
        datetime_data = []
        for date_str, value_str in rows:
            try:
                date_obj = datetime.fromisoformat(date_str).replace(tzinfo=UTC)
                value = float(value_str)
                datetime_data.append((date_obj, value))
            except (ValueError, TypeError):
                continue

        # In update_exercise_chart, before every 'return' that indicates no data:
        if not datetime_data:
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "No data found for the selected filters")
            self._set_no_data_info_label("No data for the selected period.")
            return

        # Group data by period with aggregation based on checkbox
        if use_max_value:
            grouped_data = self._group_data_by_period_with_max(rows, period, value_type="float")
        else:
            grouped_data = self._group_data_by_period(rows, period, value_type="float")

        if not grouped_data:
            # Clear existing chart before showing no data message
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "No data for the selected period")
            return

        # Prepare chart data
        chart_data = list(grouped_data.items())

        # For exercise chart, respect the selected date range
        # But don't extend beyond today
        today = datetime.now(UTC).astimezone().strftime("%Y-%m-%d")
        chart_date_from = date_from
        chart_date_to = min(today, date_to)

        # Build chart title with aggregation type
        aggregation_type = "Max" if use_max_value else "Total"
        chart_title = f"{exercise}"
        if exercise_type and exercise_type != "All types":
            chart_title += f" - {exercise_type}"
        chart_title += f" ({aggregation_type}, {period})"

        # Define custom statistics formatter for exercise with aggregation type
        def format_exercise_stats(values: list) -> str:
            min_val = min(values)
            max_val = max(values)
            avg_val = sum(values) / len(values)

            summary = (
                f"Min: {fmt_number(min_val)} | Max: {fmt_number(max_val)} | Avg: {fmt_number(avg_val, decimals=1)}"
            )
            if use_max_value:
                return summary
            return f"{summary} | Total: {fmt_number(sum(values))}"

        # Create chart configuration
        from harrix_swiss_knife.apps.common.chart_operations import label_mode_from_combo  # noqa: PLC0415

        chart_config = {
            "title": chart_title,
            "xlabel": "Date",
            "ylabel": f"{aggregation_type} value ({exercise_unit})" if exercise_unit else f"{aggregation_type} value",
            "color": chart_series_color(0),
            "show_stats": True,
            "period": period,
            "stats_formatter": format_exercise_stats,
            "fill_zero_periods": True,  # Enable zero filling
            "date_from": chart_date_from,  # Use selected start date
            "date_to": chart_date_to,  # Don't go beyond today
            "label_mode": label_mode_from_combo(self),
        }

        self._create_chart(self.verticalLayout_charts_content, chart_data, chart_config)

        # Add exercise recommendations to label_chart_info using the same method as compare_last
        self._add_exercise_recommendations_to_label_for_standard_chart(exercise, exercise_type, exercise_unit)

    @requires_database(is_show_warning=False)
    def update_filter_comboboxes(self) -> None:
        """Refresh `exercise` and `type` combo-boxes in the filter group.

        Updates the exercise and type comboboxes in the filter section with
        the latest data from the database, attempting to preserve the current
        selections.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            current_exercise = selected_process_filter_value(self.comboBox_filter_exercise.currentText())
            exercises = self.db_manager.get_exercises_by_frequency(500)
            set_combo_plain_items(
                self.comboBox_filter_exercise,
                exercises,
                leading_empty=True,
                leading_empty_text=FILTER_ALL_EXERCISES,
                select=current_exercise,
            )
            self.update_filter_type_combobox()

        except Exception:
            logger.exception("Error updating filter comboboxes")

    @requires_database(is_show_warning=False)
    def update_filter_type_combobox(self, _index: int = -1, *, apply_type_default: bool = False) -> None:
        """Populate `type` filter based on the `exercise` filter selection.

        Updates the exercise type combobox in the filter section based on the
        currently selected exercise, attempting to preserve the current type
        selection if possible.

        Args:

        - `_index` (`int`): Index from Qt signal (ignored, but required for signal compatibility). Defaults to `-1`.
        - `apply_type_default` (`bool`): When `True` and the exercise requires a
          type, select the last used type or the first catalog type.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            current_type = selected_process_filter_value(self.comboBox_filter_type.currentText())

            exercise = selected_process_filter_value(self.comboBox_filter_exercise.currentText())
            types: list[str] = []
            ex_id: int | None = None
            if exercise:
                ex_id = self.db_manager.get_id("exercises", "name", exercise)
                if ex_id is not None:
                    types = self.db_manager.get_exercise_types(ex_id)

            selected_type = current_type
            if apply_type_default and ex_id is not None:
                last_used = ""
                last_record = self.db_manager.get_last_exercise_record(ex_id)
                if last_record:
                    last_used = last_record[0] or ""
                selected_type = default_exercise_type(
                    types,
                    preferred=current_type,
                    last_used=last_used,
                    type_required=self.db_manager.is_exercise_type_required(ex_id),
                )
            set_combo_plain_items(
                self.comboBox_filter_type,
                types,
                leading_empty=True,
                leading_empty_text=FILTER_ALL_TYPES,
                select=selected_type,
            )

        except Exception:
            logger.exception("Error updating filter type combobox")

    def update_sets_count_today(self) -> None:
        """Update the label showing count of sets done today."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        if not self._validate_database_connection():
            self._sets_today_count = 0
            self._set_sets_today_summary(0)
            self._update_fitness_status_bar()
            return

        try:
            count = self.db_manager.get_sets_count_today()
            self._sets_today_count = int(count)
            self._set_sets_today_summary(int(count))
        except Exception:
            logger.exception("Error getting sets count for today")
            self._sets_today_count = 0
            self._set_sets_today_summary(0)
        self._update_fitness_status_bar()

    @requires_database(is_show_warning=False)
    def update_statistics_exercise_combobox(self, _index: int = -1) -> None:
        """Update statistics exercise combobox with available exercises.

        Args:

        - `_index` (`int`): Index from Qt signal (ignored, but required for signal compatibility). Defaults to `-1`.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Get exercises sorted by frequency
            exercises = self.db_manager.get_exercises_by_frequency(500)
            current_exercise = self.comboBox_records_select_exercise.currentText()
            set_combo_plain_items(
                self.comboBox_records_select_exercise,
                exercises,
                leading_empty=True,
                select=current_exercise,
            )

        except Exception:
            logger.exception("Error updating statistics exercise combobox")

    @requires_database()
    def update_weight_chart(self) -> None:
        """Update the weight chart using database manager."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        self._sync_weight_chart_toolbar_mode()
        mode_key = next((key for key, radio in self._weight_chart_radios.items() if radio.isChecked()), "weight")
        if mode_key == "compare_last":
            self._draw_weight_compare_last_months()
            return
        if mode_key == "compare_same":
            self._draw_weight_compare_same_months()
            return

        weight_from = self.dateEdit_weight_from
        weight_to = self.dateEdit_weight_to
        if weight_from is None or weight_to is None:
            return
        date_from = weight_from.date().toString("yyyy-MM-dd")
        date_to = weight_to.date().toString("yyyy-MM-dd")

        # Get weight data using database manager
        rows = self.db_manager.get_weight_chart_data(date_from, date_to)

        if not rows:
            self._show_no_data_label(
                self.verticalLayout_weight_chart_content, "No weight data found for the selected period"
            )
            return

        # Parse data - convert to datetime objects for chart
        chart_data = [(datetime.fromisoformat(row[1]).replace(tzinfo=UTC), row[0]) for row in rows]

        # Define custom statistics formatter for weight
        def format_weight_stats(values: list) -> str:
            min_weight = min(values)
            max_weight = max(values)
            avg_weight = sum(values) / len(values)
            weight_change = values[-1] - values[0] if len(values) > 1 else 0

            return (
                f"Min: {fmt_number(min_weight)}\u00a0kg | Max: {fmt_number(max_weight)}\u00a0kg | "
                f"Avg: {fmt_number(avg_weight, decimals=1)}\u00a0kg | "
                f"Change: {weight_change:+.1f}\u00a0kg"
            )

        # Create chart configuration
        chart_config = {
            "title": "Weight Progress",
            "xlabel": "Date",
            "ylabel": "Weight (kg)",
            "color": chart_series_color(0),
            "show_stats": True,
            "stats_unit": "kg",
            "period": "Days",  # Weight chart always shows days
            "stats_formatter": format_weight_stats,
        }

        # Clear existing chart and create new one
        self._clear_layout(self.verticalLayout_weight_chart_content)

        # Create matplotlib figure with custom Y-axis formatting
        fig = themed_figure(figsize=(12, 6), dpi=100)
        canvas = create_chart_canvas(fig)
        ax = fig.add_subplot(111)

        # Extract data
        x_values = [item[0] for item in chart_data]
        y_values = [item[1] for item in chart_data]

        # Plot data
        self._plot_data(ax, x_values, y_values, str(chart_config.get("color", "b")), period="Days")

        # Add horizontal line for current weight (last weight value)
        if y_values:
            current_weight = y_values[-1]
            ax.axhline(y=current_weight, color="red", linestyle="-", linewidth=1, alpha=0.7)

            # Find all intersection points with the horizontal line
            tolerance = 0.01  # 0.01 kg tolerance for exact matches
            intersections = []  # List of (x_date, y_weight) tuples for all intersections

            # 1. Find exact matches (points where weight equals current weight within tolerance)
            for x_date, y_weight in zip(x_values, y_values, strict=True):
                if abs(y_weight - current_weight) <= tolerance:
                    intersections.append((x_date, y_weight))

            # 2. Find intersections between consecutive data points
            # where the line segment crosses the horizontal line
            for i in range(len(x_values) - 1):
                y1 = y_values[i]
                y2 = y_values[i + 1]
                x1 = x_values[i]
                x2 = x_values[i + 1]

                # Check if the line segment crosses the horizontal line
                # (one point above, one below, or vice versa)
                # Calculate intersection point using linear interpolation
                # Skip if already added as exact match (within tolerance)
                if (
                    (y1 - current_weight) * (y2 - current_weight) < 0
                    and abs(y1 - current_weight) > tolerance
                    and abs(y2 - current_weight) > tolerance
                ):
                    # Linear interpolation: t = (current_weight - y1) / (y2 - y1)
                    t = (current_weight - y1) / (y2 - y1)
                    # Interpolate date using timedelta (datetime + timedelta * float works)
                    intersection_date = x1 + (x2 - x1) * t
                    intersections.append((intersection_date, current_weight))
            # Filter intersections to show only one point per 5-day window
            filtered_intersections = []
            if intersections:
                # Sort intersections by date
                sorted_intersections = sorted(intersections, key=lambda x: x[0])

                # Start with the first point
                filtered_intersections.append(sorted_intersections[0])
                last_date = sorted_intersections[0][0]

                # Keep only points that are at least min_interval days apart
                min_interval = timedelta(days=30)
                for x_date, y_weight in sorted_intersections[1:]:
                    if x_date - last_date >= min_interval:
                        filtered_intersections.append((x_date, y_weight))
                        last_date = x_date

            # Annotate filtered intersection points
            for x_date, y_weight in filtered_intersections:
                # Format date as YYYY-MM-DD
                date_str = x_date.strftime("%Y-%m-%d")
                # Annotate the intersection point using date2num for consistency
                ax.annotate(
                    date_str,
                    (date2num(x_date), y_weight),
                    textcoords="offset points",
                    xytext=(0, -15),  # Position text below the point
                    ha="right",
                    va="top",
                    fontsize=8,
                    alpha=0.8,
                    color="red",
                    rotation=90,  # Vertical text
                )

        # Customize plot
        ax.set_xlabel(str(chart_config.get("xlabel", "X")), fontsize=12)
        ax.set_ylabel(str(chart_config.get("ylabel", "Y")), fontsize=12)
        ax.set_title(str(chart_config.get("title", "Chart")), fontsize=14, fontweight="bold")
        ax.grid(visible=True, alpha=0.3)

        # Add more detailed Y-axis grid for weight chart
        ax.yaxis.set_major_locator(MultipleLocator(1))  # Major divisions every 1 kg
        ax.yaxis.set_minor_locator(MultipleLocator(0.5))  # Minor divisions every 0.5 kg
        ax.grid(visible=True, which="major", alpha=0.3)  # Major grid
        ax.grid(visible=True, which="minor", alpha=0.1)  # Minor grid (more transparent)

        # Format x-axis dates
        self._format_chart_x_axis(ax, x_values, "Days")

        # Add statistics
        if len(y_values) > 1:
            stats_text = format_weight_stats(y_values)
            self._add_stats_box(ax, stats_text)

        finish_chart_layout(fig)
        self.verticalLayout_weight_chart_content.addWidget(canvas, stretch=1)
        canvas.draw()

    def _add_calories_recommendations_to_label(self) -> None:
        """Add calories recommendations to label_chart_info.

        Shows information about calories burned for current month, last month, and max month.

        """
        if self.db_manager is None:
            self.label_chart_info.setText("")
            return

        # Get current month data
        today = datetime.now(UTC).astimezone()

        # Calculate date ranges for current month
        month_start = today.replace(day=1)
        month_end = today

        # Get calories data for current month
        current_month_calories = self.db_manager.get_kcal_chart_data(
            month_start.strftime("%Y-%m-%d"), month_end.strftime("%Y-%m-%d")
        )
        current_calories = sum(float(calories) for _, calories in current_month_calories)

        # Get calories for today
        calories_today = self.db_manager.get_kcal_today()

        # Get data for last N months (from spinBox_compare_last)
        months_count = self.spinBox_compare_last.value()
        monthly_calories_data = []

        for i in range(months_count):
            # Calculate start and end of month
            # Calculate month i months ago
            month_date = today.replace(day=1, hour=0, minute=0, second=0, microsecond=0)
            for _ in range(i):
                if month_date.month == 1:
                    month_date = month_date.replace(year=month_date.year - 1, month=12)
                else:
                    month_date = month_date.replace(month=month_date.month - 1)
            month_start_i = month_date.replace(day=1, hour=0, minute=0, second=0, microsecond=0)
            if i == 0:
                month_end_i = today
            else:
                last_day = calendar.monthrange(month_start_i.year, month_start_i.month)[1]
                month_end_i = month_start_i.replace(day=last_day, hour=23, minute=59, second=59, microsecond=999999)

            # Get calories data for this month
            month_calories = self.db_manager.get_kcal_chart_data(
                month_start_i.strftime("%Y-%m-%d"), month_end_i.strftime("%Y-%m-%d")
            )
            month_total = sum(float(calories) for _, calories in month_calories)
            monthly_calories_data.append(month_total)

        if not monthly_calories_data or all(calories == 0 for calories in monthly_calories_data):
            months_count = self.spinBox_compare_last.value()
            self._set_no_data_info_label(f"No data for the last {months_count} months.")
            return

        # Find max and last month values
        max_calories = max(monthly_calories_data)
        last_month_calories = monthly_calories_data[1] if len(monthly_calories_data) > 1 else 0
        max_month_index = monthly_calories_data.index(max_calories)

        # Get remaining days info
        remaining_days = 0
        total_days_including_current = 1
        if self.progress_calculator:
            remaining_days, total_days_including_current = self.progress_calculator.get_remaining_days_info()

        # Calculate remaining calories needed
        remaining_to_max = max_calories - current_calories
        remaining_to_last_month = 0
        if last_month_calories > 0:
            remaining_to_last_month = last_month_calories - current_calories

        # Build recommendation text
        recommendation_text = "<b>📊 Calories Goal Recommendations</b><br><br>"
        recommendation_text += f"📈 Current calories this month: <b>{int(current_calories)} kcal</b><br>"

        # Add last month goal information first (only if it's different from max month)
        if last_month_calories > 0 and max_month_index != 1:
            recommendation_text += f"📅 Last month calories: <b>{int(last_month_calories)} kcal</b><br>"
            if remaining_to_last_month > 0:
                recommendation_text += f"📊 Remaining to last month: <b>{int(remaining_to_last_month)} kcal</b><br>"
                if remaining_days > 0:
                    daily_needed_last = remaining_to_last_month / remaining_days
                    daily_needed_last_rounded = int(daily_needed_last) + (1 if daily_needed_last % 1 > 0 else 0)
                    recommendation_text += (
                        f"📅 Needed per day for last month "
                        f"({remaining_days} left): "
                        f"<b>{daily_needed_last_rounded} kcal</b>"
                    )
                else:
                    recommendation_text += "⏰ Month ending - reach last month goal today!"
            else:
                recommendation_text += "🎉 Last month goal already achieved!"
            recommendation_text += "<br>"

        # Add max goal information second
        recommendation_text += f"🎯 Max calories over last {months_count} months: <b>{int(max_calories)} kcal</b><br>"
        if remaining_to_max > 0:
            recommendation_text += f"⬆️ Remaining to max: <b>{int(remaining_to_max)} kcal</b><br>"

            # Add daily goal including current day (second to last)
            if total_days_including_current > 0:
                # Calculate daily needed based on remaining amount
                daily_needed_including_current = remaining_to_max / total_days_including_current
                daily_needed_including_current_rounded = int(daily_needed_including_current) + (
                    1 if daily_needed_including_current % 1 > 0 else 0
                )
                recommendation_text += (
                    f"📊 Needed per day including today "
                    f"({total_days_including_current} days total): "
                    f"<b>{daily_needed_including_current_rounded} kcal</b><br>"
                )

                # Add remaining for today calculation
                remaining_for_today = daily_needed_including_current_rounded - calories_today
                if remaining_for_today > 0:
                    recommendation_text += f"🔥 Still needed today: <b>{int(remaining_for_today)} kcal</b><br>"
                else:
                    recommendation_text += f"✅ Today's goal achieved! (burned {int(calories_today)} kcal)<br>"

            # Add daily goal for max (last)
            if remaining_days > 0:
                daily_needed_max = remaining_to_max / remaining_days
                daily_needed_max_rounded = int(daily_needed_max) + (1 if daily_needed_max % 1 > 0 else 0)
                recommendation_text += (
                    f"📅 Needed per day for max ({remaining_days} left): <b>{daily_needed_max_rounded} kcal</b>"
                )
            else:
                recommendation_text += "⏰ Month ending - reach max goal today!"
        else:
            recommendation_text += "🎉 Max goal already achieved!"

        # Set text
        self.label_chart_info.setText(recommendation_text)
        self.label_chart_info.setStyleSheet(chart_info_panel_qss())

    def _add_catalog_exercise_to_workout(self, workout_id: int, exercise_name: str) -> bool:
        """Append one catalog exercise to `workout_id` using last type and value."""
        if self.db_manager is None:
            return False
        ex_id = self.db_manager.get_id("exercises", "name", exercise_name)
        if ex_id is None:
            return False
        types = self.db_manager.get_exercise_types(ex_id)
        last_type = ""
        last_value = ""
        last_record = self.db_manager.get_last_exercise_record(ex_id)
        if last_record:
            last_type, last_value = last_record
        type_name = default_exercise_type(
            types,
            preferred="",
            last_used=last_type,
            type_required=self.db_manager.is_exercise_type_required(ex_id),
        )
        type_id = -1
        if type_name:
            type_rows = self.db_manager.get_rows(
                "SELECT _id FROM types WHERE type = :name AND _id_exercises = :ex_id",
                {"name": type_name, "ex_id": ex_id},
            )
            if type_rows:
                type_id = int(type_rows[0][0])
        item_id = self.db_manager.add_workout_item(
            workout_id,
            database_manager.WorkoutItemInput(
                exercise_id=ex_id,
                type_id=type_id,
                exercise_name=exercise_name,
                type_name=type_name,
                target_value=str(last_value).strip(),
            ),
        )
        return item_id is not None

    def _add_dumbbell_weight_types_to_exercise(self, exercise_name: str) -> int | None:
        """Copy template dumbbell weights onto an exercise and require a type.

        Returns:

        - `int | None`: Number of types inserted, or `None` when the copy was aborted.

        """
        if self.db_manager is None:
            return None
        if is_template_exercise(exercise_name):
            return 0
        exercise_id = self.db_manager.get_id("exercises", "name", exercise_name)
        if exercise_id is None:
            message_box.warning(self, "Dumbbell Weight Types", f"Exercise '{exercise_name}' was not found.")
            return None
        if not self.db_manager.set_exercise_type_required(exercise_id, required=True):
            logger.error("Failed to set is_type_required for exercise %s", exercise_id)
        template = self._get_dumbbell_weight_template_specs()
        if template is None:
            return None
        added = self._copy_template_weight_types(exercise_id, template, require_type=True)
        if added:
            logger.info("Added %s dumbbell weight type(s) to '%s'", added, exercise_name)
        return added

    def _add_exercise_recommendations_to_label(
        self, exercise: str, exercise_type: str | None, monthly_data: list, months_count: int, exercise_unit: str
    ) -> None:
        """Add exercise recommendations to label_chart_info.

        Args:

        - `exercise` (`str`): Name of the selected exercise.
        - `exercise_type` (`str | None`): Type of the exercise or `None`.
        - `monthly_data` (`list`): List of monthly data from on_compare_last_months.
        - `months_count` (`int`): Number of months to compare.
        - `exercise_unit` (`str`): Unit of measurement.

        """
        if not monthly_data:
            months_count = self.spinBox_compare_last.value()
            self._set_no_data_info_label(f"No data for the last {months_count} months.")
            return

        # Find the maximum final value from all months and last month value
        max_value = 0.0
        last_month_value = 0.0
        max_month_index = 0
        for i, month_data in enumerate(monthly_data):
            if month_data:
                # Get the last (final) value from each month's data
                final_value = month_data[-1][1]  # (day, cumulative_value)
                if final_value > max_value:
                    max_value = final_value
                    max_month_index = i
                # Last month is the second item (index 1) if it exists
                if i == 1:
                    last_month_value = final_value

        if max_value <= 0 and not any(month_data for month_data in monthly_data):
            months_count = self.spinBox_compare_last.value()
            self._set_no_data_info_label(f"No data for the last {months_count} months.")
            return

        # Get current month progress
        current_month_data = monthly_data[0] if monthly_data else []  # First item is current month
        current_progress = current_month_data[-1][1] if current_month_data else 0.0

        # Get today's progress for this specific exercise
        exercise_id = None
        if self.db_manager:
            exercise_id = self.db_manager.get_id("exercises", "name", exercise)

        today_progress = 0.0
        if exercise_id and self.progress_calculator:
            today_progress = self.progress_calculator.get_today_progress(exercise_id, exercise, exercise_type)

        # Calculate how much more is needed to reach the max value
        remaining_to_max = max_value - current_progress

        # Calculate how much more is needed to reach the last month value
        remaining_to_last_month = 0.0
        if last_month_value > 0:
            remaining_to_last_month = last_month_value - current_progress

        # Get remaining days info
        remaining_days = 0
        total_days_including_current = 1
        if self.progress_calculator:
            remaining_days, total_days_including_current = self.progress_calculator.get_remaining_days_info()

        # Get unit
        unit_text = f" {exercise_unit}" if exercise_unit else ""

        # Compact primary metrics; secondary pacing stays in a muted details line.
        primary = [
            "<b>Exercise goals</b>",
            f"Current: <b>{int(current_progress)}{unit_text}</b>",
            f"Max ({months_count} mo): <b>{int(max_value)}{unit_text}</b>",
        ]
        if last_month_value > 0 and max_month_index != 1:
            primary.append(f"Last month: <b>{int(last_month_value)}{unit_text}</b>")

        details: list[str] = []
        if last_month_value > 0 and max_month_index != 1:
            if remaining_to_last_month > 0:
                details.append(f"To last month: {int(remaining_to_last_month)}{unit_text}")
                if remaining_days > 0:
                    daily_needed_last = remaining_to_last_month / remaining_days
                    daily_needed_last_rounded = int(daily_needed_last) + (1 if daily_needed_last % 1 > 0 else 0)
                    details.append(
                        f"Per day (last month, {remaining_days} left): {daily_needed_last_rounded}{unit_text}"
                    )
            else:
                details.append("Last month goal reached")

        if remaining_to_max > 0:
            details.append(f"To max: {int(remaining_to_max)}{unit_text}")
            if total_days_including_current > 0:
                daily_needed_including_current = remaining_to_max / total_days_including_current
                daily_needed_including_current_rounded = int(daily_needed_including_current) + (
                    1 if daily_needed_including_current % 1 > 0 else 0
                )
                details.append(
                    f"Per day incl. today ({total_days_including_current}d): "
                    f"{daily_needed_including_current_rounded}{unit_text}",
                )
                remaining_for_today = daily_needed_including_current_rounded - today_progress
                if remaining_for_today > 0:
                    details.append(f"Still today: {int(remaining_for_today)}{unit_text}")
                else:
                    details.append(f"Today done ({int(today_progress)}{unit_text})")
            if remaining_days > 0:
                daily_needed_max = remaining_to_max / remaining_days
                daily_needed_max_rounded = int(daily_needed_max) + (1 if daily_needed_max % 1 > 0 else 0)
                details.append(f"Per day for max ({remaining_days} left): {daily_needed_max_rounded}{unit_text}")
            else:
                details.append("Month ending — reach max today")
        else:
            details.append("Max goal reached")

        recommendation_text = " · ".join(primary)
        if details:
            recommendation_text += "<br><span style='opacity:0.75;font-size:90%'>" + " · ".join(details) + "</span>"

        self.label_chart_info.setText(recommendation_text)
        self.label_chart_info.setStyleSheet(chart_info_panel_qss())

    def _add_exercise_recommendations_to_label_for_standard_chart(
        self, exercise: str, exercise_type: str | None, exercise_unit: str
    ) -> None:
        """Add exercise recommendations to label_chart_info for standard chart.

        Uses the same logic as compare_last but for the selected exercise.

        Args:

        - `exercise` (`str`): Name of the exercise.
        - `exercise_type` (`str | None`): Type of the exercise or `None`.
        - `exercise_unit` (`str`): Unit of measurement.

        """
        if self.db_manager is None:
            self.label_chart_info.setText("")
            return

        # Get data for last N months (from spinBox_compare_last) in the same format as compare_last
        months_count = self.spinBox_compare_last.value()
        monthly_data = []

        today = datetime.now(UTC).astimezone()

        for i in range(months_count):
            # Calculate start and end of month
            # Calculate month i months ago
            month_date = today.replace(day=1, hour=0, minute=0, second=0, microsecond=0)
            for _ in range(i):
                if month_date.month == 1:
                    month_date = month_date.replace(year=month_date.year - 1, month=12)
                else:
                    month_date = month_date.replace(month=month_date.month - 1)
            month_start_i = month_date.replace(day=1, hour=0, minute=0, second=0, microsecond=0)
            if i == 0:
                month_end_i = today
            else:
                last_day = calendar.monthrange(month_start_i.year, month_start_i.month)[1]
                month_end_i = month_start_i.replace(day=last_day, hour=23, minute=59, second=59, microsecond=999999)

            # Get exercise data for this month
            month_data = self.db_manager.get_exercise_chart_data(
                exercise_name=exercise,
                exercise_type=exercise_type if exercise_type != "All types" else None,
                date_from=month_start_i.strftime("%Y-%m-%d"),
                date_to=month_end_i.strftime("%Y-%m-%d"),
            )

            # Convert to cumulative data format like in compare_last
            cumulative_data = []
            cumulative_value = 0.0
            for date_str, value_str in month_data:
                cumulative_value += float(value_str)
                # Convert date to day number in month using datetime
                day = datetime.fromisoformat(date_str).day
                cumulative_data.append((day, cumulative_value))

            monthly_data.append(cumulative_data)

        # Use the existing function with the same data format
        self._add_exercise_recommendations_to_label(exercise, exercise_type, monthly_data, months_count, exercise_unit)

    def _add_same_months_recommendations_to_label(
        self, exercise: str, exercise_type: str | None, exercise_unit: str, yearly_data: list, years_count: int
    ) -> None:
        """Add same months recommendations to label_chart_info.

        Shows information about exercise progress for the same month across different years.

        Args:

        - `exercise` (`str`): Name of the exercise.
        - `exercise_type` (`str | None`): Type of the exercise or `None`.
        - `exercise_unit` (`str`): Unit of measurement.
        - `yearly_data` (`list`): List of yearly data.
        - `years_count` (`int`): Number of years to compare.

        """
        if not yearly_data:
            self.label_chart_info.setText("")
            return

        # Find the maximum final value from all years and last year value
        max_value = 0.0
        last_year_value = 0.0
        max_year_index = 0
        current_year_value = 0.0

        for i, year_data in enumerate(yearly_data):
            if year_data:
                # Get the last (final) value from each year's data
                final_value = year_data[-1][1]  # (day, cumulative_value)
                if final_value > max_value:
                    max_value = final_value
                    max_year_index = i
                # Last year is the second item (index 1) if it exists
                if i == 1:
                    last_year_value = final_value
                # Current year is the first item (index 0)
                if i == 0:
                    current_year_value = final_value

        if max_value <= 0:
            years_count = self.spinBox_compare_last.value()
            selected_month_name = self.comboBox_compare_same_months.currentText()
            self._set_no_data_info_label(f"No data for {selected_month_name.lower()} in the last {years_count} years.")
            return

        # Get current progress (current year value)
        current_progress = current_year_value

        # Get today's progress for this specific exercise
        # We need to get the exercise ID first
        exercise_id = None
        if self.db_manager:
            exercise_id = self.db_manager.get_id("exercises", "name", exercise)

        today_progress = 0.0
        if exercise_id and self.progress_calculator:
            today_progress = self.progress_calculator.get_today_progress(exercise_id, exercise, exercise_type)

        # Get remaining days info
        remaining_days = 0
        total_days_including_current = 1
        if self.progress_calculator:
            remaining_days, total_days_including_current = self.progress_calculator.get_remaining_days_info()

        # Calculate how much more is needed to reach the max value
        remaining_to_max = max_value - current_progress

        # Calculate how much more is needed to reach the last year value
        remaining_to_last_year = 0.0
        if last_year_value > 0:
            remaining_to_last_year = last_year_value - current_progress

        # Get unit
        unit_text = f" {exercise_unit}" if exercise_unit else ""

        # Get selected month name
        selected_month_name = self.comboBox_compare_same_months.currentText()

        # Build recommendation text with integer values
        recommendation_text = f"<b>📊 {selected_month_name} Goal Recommendations</b><br><br>"
        recommendation_text += (
            f"📈 Current {selected_month_name.lower()} progress: <b>{int(current_progress)}{unit_text}</b><br>"
        )

        # Add last year goal information first (only if it's different from max year)
        if last_year_value > 0 and max_year_index != 1:
            recommendation_text += (
                f"📅 Last year {selected_month_name.lower()}: <b>{int(last_year_value)}{unit_text}</b><br>"
            )
            if remaining_to_last_year > 0:
                recommendation_text += f"📊 Remaining to last year: <b>{int(remaining_to_last_year)}{unit_text}</b><br>"
                if remaining_days > 0:
                    daily_needed_last = remaining_to_last_year / remaining_days
                    daily_needed_last_rounded = int(daily_needed_last) + (
                        1 if daily_needed_last % 1 > 0 else 0
                    )  # Round up to integer
                    recommendation_text += (
                        f"📅 Needed per day for last year ({remaining_days} left): "
                        f"<b>{daily_needed_last_rounded}{unit_text}</b>"
                    )
                else:
                    recommendation_text += "⏰ Month ending - reach last year goal today!"
            else:
                recommendation_text += "🎉 Last year goal already achieved!"
            recommendation_text += "<br>"

        # Add max goal information second
        recommendation_text += (
            f"🎯 Max {selected_month_name.lower()} over last {years_count} years: "
            f"<b>{int(max_value)}{unit_text}</b><br>"
        )
        if remaining_to_max > 0:
            recommendation_text += f"⬆️ Remaining to max: <b>{int(remaining_to_max)}{unit_text}</b><br>"

            # Add daily goal including current day (second to last)
            if total_days_including_current > 0:
                # Calculate daily needed based on remaining amount
                daily_needed_including_current = remaining_to_max / total_days_including_current
                daily_needed_including_current_rounded = int(daily_needed_including_current) + (
                    1 if daily_needed_including_current % 1 > 0 else 0
                )  # Round up to integer
                recommendation_text += (
                    f"📊 Needed per day including today "
                    f"({total_days_including_current} days total): "
                    f"<b>{daily_needed_including_current_rounded}{unit_text}</b><br>"
                )

                # Add remaining for today calculation
                remaining_for_today = daily_needed_including_current_rounded - today_progress
                if remaining_for_today > 0:
                    recommendation_text += f"🔥 Still needed today: <b>{int(remaining_for_today)}{unit_text}</b><br>"
                else:
                    recommendation_text += f"✅ Today's goal achieved! (completed {int(today_progress)}{unit_text})<br>"

            # Add daily goal for max (last)
            if remaining_days > 0:
                daily_needed_max = remaining_to_max / remaining_days
                daily_needed_max_rounded = int(daily_needed_max) + (
                    1 if daily_needed_max % 1 > 0 else 0
                )  # Round up to integer
                recommendation_text += (
                    f"📅 Needed per day for max ({remaining_days} left): <b>{daily_needed_max_rounded}{unit_text}</b>"
                )
            else:
                recommendation_text += "⏰ Month ending - reach max goal today!"
        else:
            recommendation_text += "🎉 Max goal already achieved!"

        # Set text
        self.label_chart_info.setText(recommendation_text)
        self.label_chart_info.setStyleSheet(chart_info_panel_qss())

    def _add_sets_recommendations_to_label(self) -> None:
        """Add sets recommendations to label_chart_info.

        Shows information about sets count for current month, last month, and max month.

        """
        if self.db_manager is None:
            self.label_chart_info.setText("")
            return

        # Get current month data
        today = datetime.now(UTC).astimezone()

        # Calculate date ranges for current month
        month_start = today.replace(day=1)
        month_end = today

        # Get sets data for current month
        current_month_sets = self.db_manager.get_sets_chart_data(
            month_start.strftime("%Y-%m-%d"), month_end.strftime("%Y-%m-%d")
        )
        current_sets = sum(int(count) for _, count in current_month_sets)

        # Get sets count for today
        sets_today = self.db_manager.get_sets_count_today()

        # Get data for last N months (from spinBox_compare_last)
        months_count = self.spinBox_compare_last.value()
        monthly_sets_data = []

        for i in range(months_count):
            # Calculate start and end of month
            # Calculate month i months ago
            month_date = today.replace(day=1, hour=0, minute=0, second=0, microsecond=0)
            for _ in range(i):
                if month_date.month == 1:
                    month_date = month_date.replace(year=month_date.year - 1, month=12)
                else:
                    month_date = month_date.replace(month=month_date.month - 1)
            month_start_i = month_date.replace(day=1, hour=0, minute=0, second=0, microsecond=0)
            if i == 0:
                month_end_i = today
            else:
                last_day = calendar.monthrange(month_start_i.year, month_start_i.month)[1]
                month_end_i = month_start_i.replace(day=last_day, hour=23, minute=59, second=59, microsecond=999999)

            # Get sets data for this month
            month_sets = self.db_manager.get_sets_chart_data(
                month_start_i.strftime("%Y-%m-%d"), month_end_i.strftime("%Y-%m-%d")
            )
            month_total = sum(int(count) for _, count in month_sets)
            monthly_sets_data.append(month_total)

        if not monthly_sets_data or all(sets == 0 for sets in monthly_sets_data):
            months_count = self.spinBox_compare_last.value()
            self._set_no_data_info_label(f"No data for the last {months_count} months.")
            return

        # Find max and last month values
        max_sets = max(monthly_sets_data)
        last_month_sets = monthly_sets_data[1] if len(monthly_sets_data) > 1 else 0
        max_month_index = monthly_sets_data.index(max_sets)

        # Get remaining days info
        remaining_days = 0
        total_days_including_current = 1
        if self.progress_calculator:
            remaining_days, total_days_including_current = self.progress_calculator.get_remaining_days_info()

        # Calculate remaining sets needed
        remaining_to_max = max_sets - current_sets
        remaining_to_last_month = 0
        if last_month_sets > 0:
            remaining_to_last_month = last_month_sets - current_sets

        # Build recommendation text
        recommendation_text = "<b>📊 Sets Goal Recommendations</b><br><br>"
        recommendation_text += f"📈 Current sets this month: <b>{current_sets}</b><br>"

        # Add last month goal information first (only if it's different from max month)
        if last_month_sets > 0 and max_month_index != 1:
            recommendation_text += f"📅 Last month sets: <b>{last_month_sets}</b><br>"
            if remaining_to_last_month > 0:
                recommendation_text += f"📊 Remaining to last month: <b>{remaining_to_last_month}</b><br>"
                if remaining_days > 0:
                    daily_needed_last = remaining_to_last_month / remaining_days
                    daily_needed_last_rounded = int(daily_needed_last) + (1 if daily_needed_last % 1 > 0 else 0)
                    recommendation_text += (
                        f"📅 Needed per day for last month ({remaining_days} left): <b>{daily_needed_last_rounded}</b>"
                    )
                else:
                    recommendation_text += "⏰ Month ending - reach last month goal today!"
            else:
                recommendation_text += "🎉 Last month goal already achieved!"
            recommendation_text += "<br>"

        # Add max goal information second
        recommendation_text += f"🎯 Max sets over last {months_count} months: <b>{max_sets}</b><br>"
        if remaining_to_max > 0:
            recommendation_text += f"⬆️ Remaining to max: <b>{remaining_to_max}</b><br>"

            # Add daily goal including current day (second to last)
            if total_days_including_current > 0:
                # Calculate daily needed based on remaining amount
                daily_needed_including_current = remaining_to_max / total_days_including_current
                daily_needed_including_current_rounded = int(daily_needed_including_current) + (
                    1 if daily_needed_including_current % 1 > 0 else 0
                )
                recommendation_text += (
                    f"📊 Needed per day including today "
                    f"({total_days_including_current} days total): "
                    f"<b>{daily_needed_including_current_rounded}</b><br>"
                )

                # Add remaining for today calculation
                remaining_for_today = daily_needed_including_current_rounded - sets_today
                if remaining_for_today > 0:
                    recommendation_text += f"🔥 Still needed today: <b>{int(remaining_for_today)} sets</b><br>"
                else:
                    recommendation_text += f"✅ Today's goal achieved! (completed {int(sets_today)} sets)<br>"

            # Add daily goal for max (last)
            if remaining_days > 0:
                daily_needed_max = remaining_to_max / remaining_days
                daily_needed_max_rounded = int(daily_needed_max) + (1 if daily_needed_max % 1 > 0 else 0)
                recommendation_text += (
                    f"📅 Needed per day for max ({remaining_days} left): <b>{daily_needed_max_rounded}</b>"
                )
            else:
                recommendation_text += "⏰ Month ending - reach max goal today!"
        else:
            recommendation_text += "🎉 Max goal already achieved!"

        # Set text
        self.label_chart_info.setText(recommendation_text)
        self.label_chart_info.setStyleSheet(chart_info_panel_qss())

    def _adjust_process_table_columns(self) -> None:
        """Size process columns so they fill the visible table viewport."""
        if not hasattr(self, "tableView_process") or not self.tableView_process.model():
            return
        apply_process_column_visibility(self)

    def _append_exercise_name_to_list_view(self, exercise: str, *, load_icon: bool) -> None:
        """Append one exercise to the Sets list when it is not already present."""
        if self.exercises_list_model is None or not exercise:
            return
        if exercise in self._exercise_names_from_item_model(self.exercises_list_model):
            return
        name_local = self.db_manager.get_exercise_name_local(exercise) if self.db_manager else ""
        favorite_names = self.db_manager.get_favorite_exercise_names() if self.db_manager else set()
        goal_extra = self._get_exercise_today_goal_info(exercise)
        display_text = format_favorite_exercise_label(
            exercise,
            favorite=exercise in favorite_names,
            extra=goal_extra,
            dumbbell=exercise in self._cached_dumbbell_exercise_names(),
        )
        item = QStandardItem(display_text)
        if load_icon:
            icon = self._get_exercise_icon(exercise)
            if icon is not None and not icon.isNull():
                item.setIcon(icon)
        item.setData(exercise, Qt.ItemDataRole.UserRole)
        if name_local.strip():
            item.setData(name_local.strip(), NAME_LOCAL_ROLE)
        item.setToolTip(GOAL_REMAINDER_TOOLTIP if goal_extra else "")
        self.exercises_list_model.appendRow(item)

    def _append_exercise_to_catalog_views(self, exercise: str) -> None:
        """Add the new exercise name to tables and lists without decoding media."""
        name = exercise.strip()
        if not name or self.db_manager is None:
            return
        enqueue_deferred_exercise_icon(self._exercise_icons_defer_decode, name)
        if self._scroll_table_to_exercise("exercises", name):
            self._append_exercise_name_to_list_view(name, load_icon=False)
            return
        rows = self.db_manager.get_rows(
            "SELECT _id, name, unit, is_type_required, calories_per_unit, IFNULL(name_local, '') "
            "FROM exercises WHERE name = :name",
            {"name": name},
        )
        if not rows:
            return
        row = rows[0]
        proxy = self.models.get("exercises")
        if proxy is not None:
            source = proxy.sourceModel()
            band_index = source.rowCount() if isinstance(source, QStandardItemModel) else proxy.rowCount()
            dumbbell_names = self._cached_dumbbell_exercise_names()
            append_colored_table_row(
                proxy,
                [
                    QIcon(),
                    format_favorite_exercise_label(
                        name,
                        favorite=False,
                        dumbbell=name in dumbbell_names,
                    ),
                    row[2],
                    str(row[3]),
                    f"{float(row[4] or 0):.1f}",
                    row[5] or "",
                    row[0],
                    day_band_color(band_index % 2),
                ],
            )
            self._update_exercises_catalog_count_labels()
        self._append_exercise_name_to_list_view(name, load_icon=False)
        self._scroll_table_to_exercise("exercises", name)

    def _append_exercises_to_list_view(self, exercise_names: list[str], *, defer_icons: bool = False) -> None:
        """Sync `listView_exercises` to `exercise_names` without clearing icons.

        Rows are moved in place (`takeRow` / `insertRow`) so existing `QIcon`
        instances stay on their items. New exercises still load icons from cache
        or the deferred decode queue.

        """
        if self.exercises_list_model is None:
            return

        # The list identifies exercises by name. Duplicate catalog names would
        # reuse a row while still advancing the insertion index past the model.
        exercise_names = list(dict.fromkeys(exercise_names))
        model = self.exercises_list_model
        name_locals = self.db_manager.get_exercise_name_local_map() if self.db_manager else {}
        favorite_names = self.db_manager.get_favorite_exercise_names() if self.db_manager else set()
        dumbbell_names = self._cached_dumbbell_exercise_names()
        goal_infos = self._exercise_goal_info_map()

        def _row_for(name: str) -> int | None:
            for row in range(model.rowCount()):
                item = model.item(row)
                if item is not None and item.data(Qt.ItemDataRole.UserRole) == name:
                    return row
            return None

        def _fill_icon(item: QStandardItem, exercise: str) -> None:
            if not item.icon().isNull():
                return
            if defer_icons:
                icon = self._exercise_icon_or_defer(exercise)
                if not icon.isNull():
                    item.setIcon(icon)
                return
            icon = self._get_exercise_icon(exercise)
            if icon is not None and not icon.isNull():
                item.setIcon(icon)

        def _apply_item_meta(item: QStandardItem, exercise: str) -> None:
            goal_extra = goal_infos.get(exercise, "")
            item.setText(
                format_favorite_exercise_label(
                    exercise,
                    favorite=exercise in favorite_names,
                    extra=goal_extra,
                    dumbbell=exercise in dumbbell_names,
                )
            )
            item.setData(exercise, Qt.ItemDataRole.UserRole)
            name_local = name_locals.get(exercise, "").strip()
            item.setData(name_local or None, NAME_LOCAL_ROLE)
            item.setToolTip(GOAL_REMAINDER_TOOLTIP if goal_extra else "")
            _fill_icon(item, exercise)

        for target_row, exercise in enumerate(exercise_names):
            current_row = _row_for(exercise)
            if current_row is None:
                item = QStandardItem()
                _apply_item_meta(item, exercise)
                model.insertRow(target_row, [item])
                continue
            if current_row != target_row:
                taken = model.takeRow(current_row)
                model.insertRow(target_row, taken)
            item = model.item(target_row)
            if item is not None:
                _apply_item_meta(item, exercise)

        desired = set(exercise_names)
        for row in range(model.rowCount() - 1, len(exercise_names) - 1, -1):
            item = model.item(row)
            name = item.data(Qt.ItemDataRole.UserRole) if item is not None else None
            if name not in desired:
                model.takeRow(row)
        while model.rowCount() > len(exercise_names):
            model.takeRow(model.rowCount() - 1)

    def _append_process_rows_to_model(self, model: QStandardItemModel, transformed_data: list[list]) -> None:
        """Append transformed process rows to an existing source model."""
        start_row_idx: int = model.rowCount()
        today = QDateTime.currentDateTime().toString("yyyy-MM-dd")

        for row_offset, row in enumerate(transformed_data):
            row_idx: int = start_row_idx + row_offset
            row_color: QColor = row[5]
            row_id = row[4]
            items: list[QStandardItem] = []

            id_col_date = 3
            for col_idx, value in enumerate(row[:4]):
                item = QStandardItem(str(value) if value is not None else "")
                set_day_band(item, row_color)
                if col_idx == PROCESS_COL_QUANTITY:
                    item.setTextAlignment(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)
                else:
                    item.setTextAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)

                if col_idx == id_col_date and str(value) == today:
                    font = item.font()
                    font.setBold(True)
                    item.setFont(font)

                items.append(item)

            model.appendRow(items)
            model.setVerticalHeaderItem(row_idx, day_band_id_item(row_id, row_color))

    def _apply_count_input_mode(self, unit: str) -> None:
        seconds_mode = is_seconds_exercise_unit(unit)
        self._count_input_is_seconds = seconds_mode
        self.spinBox_count.setVisible(not seconds_mode)
        self.spinBox_count_minutes.setVisible(seconds_mode)
        self.spinBox_count_seconds.setVisible(seconds_mode)
        self.label_unit.setVisible(not seconds_mode)

    def _apply_dumbbell_weight_edit_plan(self, plan: WeightEditPlan, template_id: int) -> bool:
        """Apply add/rename/delete operations from the dumbbell-weight editor."""
        if self.db_manager is None:
            return False
        for old_name, new_name in plan.to_rename:
            if not self.db_manager.rename_types_by_name(old_name, new_name):
                return False
        for name in plan.to_delete:
            if self.db_manager.count_process_records_for_type_name(name) > 0:
                return False
            if not self.db_manager.delete_types_by_name(name):
                return False
        for spec in plan.to_add:
            if not self.db_manager.add_exercise_type(
                template_id,
                spec.name,
                spec.calories_modifier,
                name_local=spec.name_local,
            ):
                return False
        return True

    def _apply_exercise_image_table_stretch_layout(
        self,
        table_view: QTableView,
        column_widths: dict[int, int],
    ) -> None:
        """Size the image column, keep middle columns interactive, stretch the last."""
        self._configure_exercise_image_table(table_view)
        header = table_view.horizontalHeader()
        last_column = header.count() - 1
        if last_column < 1:
            return
        for i in range(1, last_column):
            header.setSectionResizeMode(i, header.ResizeMode.Interactive)
        header.setSectionResizeMode(last_column, header.ResizeMode.Stretch)
        for column, width in column_widths.items():
            table_view.setColumnWidth(column, width)

    def _apply_sets_splitter_sizes(self) -> None:
        """Restore Sets-tab splitter widths so the exercise list is not squeezed."""
        if getattr(self, "_is_closing", False) or not hasattr(self, "splitter"):
            return

        total = self.splitter.width()
        if total <= 0:
            total = max(self.width(), 1200)

        left = max(self.frame.minimumWidth(), 350)
        remaining = max(total - left, 0)
        # Give the exercise list a larger share than process (≈ 1:2).
        min_process_width = 200
        middle = max(self.widget_middle.minimumWidth(), remaining // 3)
        right = remaining - middle
        if right < min_process_width:
            right = min(min_process_width, remaining // 2)
            middle = remaining - right
        self.splitter.setSizes([left, middle, right])

    def _attach_workouts_hover(self) -> None:
        """Watch workout-table thumbnails once both the table and hover preview exist."""
        if self._exercise_list_hover is None or self._workouts_widget is None:
            return
        self._exercise_list_hover.add_view(
            self._workouts_widget.table_items,
            self._workouts_widget.exercise_at_image,
        )

    def _cached_dumbbell_exercise_names(self) -> set[str]:
        """Return cached names of exercises that use template dumbbell weights."""
        if self._dumbbell_exercise_names_cache is None:
            self._dumbbell_exercise_names_cache = (
                self.db_manager.get_dumbbell_exercise_names() if self.db_manager is not None else set()
            )
        return self._dumbbell_exercise_names_cache

    def _calculate_exercise_recommendations(
        self, _exercise_name: str, monthly_data: list, _months_count: int, _exercise_unit: str
    ) -> dict:
        r"""Calculate exercise recommendations based on monthly data.

        Args:

        - `_exercise_name` (`str`): Name of the exercise.
        - `monthly_data` (`list`): Monthly data from \_get_monthly_data_for_exercise.
        - `_months_count` (`int`): Number of months analyzed.
        - `_exercise_unit` (`str`): Unit of measurement.

        Returns:

        - `dict`: Dictionary containing all recommendation values.

        """
        if self.progress_calculator is None:
            return {
                "current_progress": 0.0,
                "last_month_value": 0.0,
                "max_value": 0.0,
                "remaining_to_last_month": 0.0,
                "remaining_to_max": 0.0,
                "daily_needed_last_month": 0,
                "daily_needed_max": 0,
            }

        return self.progress_calculator.calculate_exercise_recommendations(monthly_data, _months_count)

    def _catalog_table_row_count(self, table_key: str) -> int:
        model = self.models.get(table_key)
        if model is None:
            return 0
        source = model.sourceModel()
        if source is not None:
            return source.rowCount()
        return model.rowCount()

    def _check_for_monthly_goal_achievement(self, ex_id: int, added_value: float, date_str: str) -> tuple[bool, float]:
        """Check if monthly goal was achieved when adding this record.

        Checks if `Remaining to Max` becomes 0 or less when adding this record.
        This uses the same logic as exercise goal recommendations (`_calculate_exercise_recommendations`).

        Args:

        - `ex_id` (`int`): Exercise ID.
        - `added_value` (`float`): Value that was added.
        - `date_str` (`str`): Date string in YYYY-MM-DD format.

        Returns:

        - `tuple[bool, float]`: Tuple of (`True` if monthly goal was achieved, current progress after adding).

        """
        if not self._validate_database_connection() or self.progress_calculator is None:
            return (False, 0.0)

        try:
            # Get exercise name
            exercise_rows = self.db_manager.get_rows(
                "SELECT name FROM exercises WHERE _id = :id",
                {"id": ex_id},
            )
            if exercise_rows:
                exercise_name = exercise_rows[0][0]
                months_count = self.spinBox_compare_last.value()
                return self.progress_calculator.check_monthly_goal_achievement(
                    ex_id, exercise_name, added_value, date_str, months_count
                )
        except Exception:
            logger.exception("Error checking for monthly goal achievement")

        return (False, 0.0)

    def _check_for_new_records(self, ex_id: int, type_id: int, current_value: float, type_name: str) -> dict | None:
        """Check if the current value would be a new all-time or yearly record.

        Args:

        - `ex_id` (`int`): Exercise ID.
        - `type_id` (`int`): Type ID.
        - `current_value` (`float`): Current value to check.
        - `type_name` (`str`): Type name.

        Returns:

        - `dict | None`: Record information if new record is found, `None` otherwise.

        """
        if not self._validate_database_connection() or self.progress_calculator is None:
            return None

        return self.progress_calculator.check_for_new_records(ex_id, type_id, current_value, type_name)

    def _cleanup_exercise_media_worker(self) -> None:
        """Drop finished exercise-media worker reference."""
        self._exercise_media_worker = None
        if self._try_start_deferred_exercise_add_media():
            return
        self._pump_exercise_add_queue()

    def _cleanup_min_thumbnail_rebuild_worker(self) -> None:
        """Drop finished min-thumbnail rebuild worker reference."""
        self._min_thumbnail_rebuild_worker = None

    def _cleanup_static_thumbnail_rebuild_worker(self) -> None:
        """Drop finished static-preview rebuild worker reference."""
        self._static_thumbnail_rebuild_worker = None

    def _close_exercise_add_toast(self) -> None:
        """Close the shared add-exercise queue toast if present."""
        toast = self._exercise_add_toast
        self._exercise_add_toast = None
        if toast is not None:
            toast.close()

    def _close_exercise_media_toast(self) -> None:
        """Close the exercise-media conversion toast if present."""
        toast = self._exercise_media_toast
        self._exercise_media_toast = None
        if toast is not None:
            toast.close()

    def _commit_new_exercise(
        self,
        exercise: str,
        unit: str,
        *,
        is_type_required: bool,
        calories_per_unit: float,
        name_local: str,
        is_favorite: bool,
        media_path: str,
        with_dumbbells: bool,
    ) -> None:
        """Insert a new exercise and start optional media conversion."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            self._on_exercise_add_job_finished()
            return
        if with_dumbbells:
            is_type_required = True
        if self._show_duplicate_exercise_if_needed(exercise, name_local, exclude_active_queue_job=True):
            self._on_exercise_add_job_finished()
            return
        try:
            if self.db_manager.add_exercise(
                exercise,
                unit,
                is_type_required=is_type_required,
                calories_per_unit=calories_per_unit,
                name_local=name_local,
                is_favorite=is_favorite,
            ):
                if with_dumbbells:
                    self._add_dumbbell_weight_types_to_exercise(exercise)
                self._mark_exercises_changed()
                self._finish_add_exercise(
                    exercise,
                    media_path=media_path,
                    with_dumbbells=with_dumbbells,
                )
            else:
                message_box.warning(self, "Error", "Failed to add exercise")
                self._on_exercise_add_job_finished()
        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to add exercise: {e}")
            self._on_exercise_add_job_finished()

    @requires_database()
    def _commit_process_record(
        self,
        exercise: str,
        type_name: str,
        value: str,
        date_str: str,
        *,
        increment_date: bool,
    ) -> None:
        """Insert a process record and refresh the Sets tab.

        Args:

        - `exercise` (`str`): Exercise name.
        - `type_name` (`str`): Optional type name.
        - `value` (`str`): Quantity to store.
        - `date_str` (`str`): Date in `YYYY-MM-DD` format.
        - `increment_date` (`bool`): Advance the Sets-tab date after a successful insert.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            ex_id = self.db_manager.get_id("exercises", "name", exercise)
            if ex_id is None:
                message_box.warning(self, "Error", f"Exercise '{exercise}' not found in database")
                return

            if self.db_manager.is_exercise_type_required(ex_id) and not type_name.strip():
                message_box.warning(self, "Error", f"Exercise type is required for '{exercise}'. Please select a type.")
                return

            if type_name:
                type_rows = self.db_manager.get_rows(
                    "SELECT _id FROM types WHERE type = :name AND _id_exercises = :ex_id",
                    {"name": type_name, "ex_id": ex_id},
                )
                type_id = type_rows[0][0] if type_rows else None
            else:
                type_id = -1

            current_value = float(value)
            record_info = self._check_for_new_records(
                ex_id, type_id if type_id is not None else -1, current_value, type_name
            )

            if self.db_manager.add_process_record(ex_id, type_id or -1, value, date_str):
                if record_info:
                    self._show_record_congratulations(exercise, record_info)

                monthly_goal_achieved, current_progress = self._check_for_monthly_goal_achievement(
                    ex_id, current_value, date_str
                )
                if monthly_goal_achieved:
                    self._show_monthly_goal_congratulations(exercise, type_name, current_progress)

                if increment_date:
                    self._increment_date_widget(self.dateEdit)

                self.show_tables()
                self._update_comboboxes(selected_exercise=exercise, selected_type=type_name)
                self.update_filter_comboboxes()
                self.update_sets_count_today()
                self.on_exercise_selection_changed_list()
            else:
                message_box.warning(self, "Error", "Failed to add process record")
        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to add record: {e}")

    def _complete_exercise_add_without_media(self, exercise: str, *, with_dumbbells: bool) -> None:
        """Apply table refresh after add when no media conversion is pending."""
        self._refresh_ui_after_exercise_add(exercise, with_dumbbells=with_dumbbells)
        self._close_exercise_media_toast()
        self._on_exercise_add_job_finished()

    def _configure_exercise_image_table(self, table_view: QTableView) -> None:
        """Show a fixed first column for the exercise still image."""
        table_view.setIconSize(QSize(self.table_icon_size, self.table_icon_size))
        table_view.verticalHeader().setDefaultSectionSize(self.table_icon_size + 8)
        header = table_view.horizontalHeader()
        header.setSectionResizeMode(_EXERCISE_TABLE_IMAGE_COLUMN, header.ResizeMode.Fixed)
        table_view.setColumnWidth(_EXERCISE_TABLE_IMAGE_COLUMN, self.table_icon_size + 12)

    def _confirm_delete_with_process_records(self, subject: str, name: str, process_count: int) -> bool:
        """Ask whether to delete an item that still has completed exercise records.

        Args:

        - `subject` (`str`): Human-readable item kind (`exercise` or `exercise type`).
        - `name` (`str`): Display name of the item being deleted.
        - `process_count` (`int`): Number of related process records.

        Returns:

        - `bool`: `True` if the user confirmed deletion.

        """
        record_word = "record" if process_count == 1 else "records"
        reply = message_box.question(
            self,
            "Confirm Delete",
            (
                f'"{name}" has {process_count} completed exercise {record_word} '
                f"in the process table.\n\n"
                f"Delete this {subject} and the related {record_word}?"
            ),
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        return reply == QMessageBox.StandardButton.Yes

    def _connect_signals(self) -> None:
        """Wire Qt widgets to their Python slots.

        Connects all UI elements to their respective handler methods, including:

        - Button click events for adding and deleting records
        - Tab change events
        - Statistics and export functionality
        - Auto-save signals for table data changes

        """
        self._connect_exit_about_actions()
        self._setup_open_exercise_images_action()
        self._setup_sync_dumbbell_weight_types_action()
        self._setup_open_exercise_lightbox_action()
        self.label_exercise_avif.customContextMenuRequested.connect(self._show_exercise_avif_label_menu)
        self.label_exercise_avif_5.customContextMenuRequested.connect(self._show_exercise_avif_label_menu)

        self.pushButton_add.clicked.connect(self.on_add_record)
        self.pushButton_add_by_voice.clicked.connect(self.on_fitness_add_by_voice)
        for count_spin in (self.spinBox_count, self.spinBox_count_minutes, self.spinBox_count_seconds):
            count_line = count_spin.lineEdit()
            if count_line is not None:
                count_line.returnPressed.connect(self.pushButton_add.click)

        # Window resize event is handled by overriding resizeEvent method

        # Connect delete and refresh buttons for all tables (except statistics and process)
        tables_with_controls = {"exercises", "types", "weight"}
        for table_name in tables_with_controls:
            # Delete buttons
            delete_btn_name = f"pushButton_{table_name}_delete"
            delete_button = getattr(self, delete_btn_name, None)
            if delete_button:
                delete_button.clicked.connect(partial(self.delete_record, table_name))

            # Refresh buttons
            refresh_btn_name = f"pushButton_{table_name}_refresh"
            refresh_button = getattr(self, refresh_btn_name, None)
            if refresh_button:
                refresh_button.clicked.connect(self.update_all)

        # Connect main menu actions for process table
        self.actionRefresh_Set_Table.triggered.connect(self.update_all)
        self.actionShow_All_Set_Records.triggered.connect(self.on_toggle_show_all_records)
        self.actionExport_Set_Table.triggered.connect(self.on_export_csv)
        self.actionAdd_Exercise.triggered.connect(self.on_add_exercise)
        self.pushButton_exercise_add.clicked.connect(self.on_add_exercise)
        self.actionRefresh_Exercises_Table.triggered.connect(self._refresh_exercises_catalog)
        self.actionAdd_Exercise_Type.triggered.connect(self.on_add_type)
        self.pushButton_type_add.clicked.connect(self.on_add_type)
        self.actionRefresh_Types_Table.triggered.connect(self.update_all)

        # Connect process table selection change signal
        # Note: This will be connected later in show_tables() after model is created

        # Add buttons
        self.pushButton_weight_add.clicked.connect(self.on_add_weight)
        self._setup_exercise_media_widgets()
        self.pushButton_select_exercise.clicked.connect(self.on_select_exercise_button_clicked)

        # Stats & export
        self.pushButton_statistics_refresh.clicked.connect(self.on_refresh_statistics)
        self.pushButton_last_exercises.clicked.connect(self.on_show_last_exercises)
        self.pushButton_check_steps.clicked.connect(self.on_check_steps)
        self.pushButton_exercise_goal_recommendations.clicked.connect(self.on_show_exercise_goal_recommendations)

        # Tab change
        self.tabWidget.currentChanged.connect(self.on_tab_changed)

        # Weight + exercise chart toolbars and type radios.
        self._install_fitness_chart_toolbar()
        self._install_weight_chart_shell()
        self.radioButton_type_of_chart_standart.toggled.connect(self.on_radio_button_changed)
        self.radioButton_type_of_chart_show_sets_chart.toggled.connect(self.on_radio_button_changed)
        self.radioButton_type_of_chart_kcal.toggled.connect(self.on_radio_button_changed)
        self.radioButton_type_of_chart_compare_last.toggled.connect(self.on_radio_button_changed)
        self.radioButton_type_of_chart_compare_same_months.toggled.connect(self.on_radio_button_changed)

        # Filter signals — apply immediately on change (no Apply button).
        self.comboBox_filter_exercise.currentIndexChanged.connect(self._on_filter_exercise_changed)
        self.comboBox_filter_type.currentIndexChanged.connect(self.apply_filter)
        self.dateEdit_filter_from.dateChanged.connect(self.apply_filter)
        self.dateEdit_filter_to.dateChanged.connect(self.apply_filter)
        self.pushButton_clear_filter.clicked.connect(self.clear_filter)
        search_edit = getattr(self, "lineEdit_process_search", None)
        if search_edit is not None:
            install_line_edit_search_chrome(search_edit, clear_tooltip="Clear search")
            search_edit.textChanged.connect(self._schedule_process_search_filter)

        # Exercise type combobox for statistics sync
        self.comboBox_type.currentIndexChanged.connect(self.on_exercise_type_changed)

        # Statistics exercise combobox — do not reconnect update_statistics_exercise_combobox
        # here; rebuilding the list on every index change caused flicker.
        self.comboBox_records_select_exercise.currentIndexChanged.connect(self._update_statistics_avif)
        self.comboBox_records_select_exercise.currentIndexChanged.connect(self.on_statistics_exercise_combobox_changed)

        # Connect double-click signal for exercises list to open the media lightbox
        self.listView_exercises.doubleClicked.connect(self._on_exercises_list_double_clicked)
        install_line_edit_search_chrome(self.lineEdit_exercises_filter, clear_tooltip="Clear filter")
        self.lineEdit_exercises_filter.textChanged.connect(self._filter_exercises_list)
        self.lineEdit_exercises_filter.textChanged.connect(self._hide_exercise_list_hover_preview)

        # Load more process records when scrolling near the bottom
        self.tableView_process.verticalScrollBar().valueChanged.connect(self._on_process_scroll)

        # Connect double-click signal for chart exercise list to open Sets tab
        self.listView_chart_exercise.doubleClicked.connect(self._on_chart_exercise_list_double_clicked)
        self.listView_chart_exercise.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.listView_chart_exercise.customContextMenuRequested.connect(
            partial(self._show_exercise_list_favorite_menu, self.listView_chart_exercise)
        )

        # Add context menu for process table
        self.tableView_process.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.tableView_process.customContextMenuRequested.connect(self._show_process_context_menu)

        # Add context menu for statistics table
        self.tableView_statistics.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.tableView_statistics.customContextMenuRequested.connect(self._show_statistics_context_menu)
        enable_table_header_sorting(self.tableView_statistics)

        # Add context menu for exercises table
        self.tableView_exercises.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.tableView_exercises.customContextMenuRequested.connect(self._show_exercises_context_menu)
        self.tableView_exercises.doubleClicked.connect(self._on_exercises_table_double_clicked)
        self._enable_exercise_table_header_sorting(self.tableView_exercises, "exercises")

        # Add context menu for exercise types table
        self.tableView_exercise_types.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.tableView_exercise_types.customContextMenuRequested.connect(self._show_exercise_types_context_menu)
        self.tableView_exercise_types.doubleClicked.connect(self._on_exercise_types_table_double_clicked)
        self._enable_exercise_table_header_sorting(self.tableView_exercise_types, "types")

        # Add context menu for weight table
        self.tableView_weight.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.tableView_weight.customContextMenuRequested.connect(self._show_weight_context_menu)
        enable_table_header_sorting(self.tableView_weight)
        enable_table_header_sorting(self.tableView_process)

    def _connect_table_selection_signals(self) -> None:
        """Connect selection change signals for all tables."""
        # Connect statistics table selection
        selection_model = self.tableView_statistics.selectionModel()
        if selection_model:
            selection_model.currentRowChanged.connect(self.on_statistics_selection_changed)

        # Connect process table selection
        self._connect_table_signals("process", self.on_process_selection_changed)

        # Connect weight table selection
        self._connect_table_signals("weight", self.on_weight_selection_changed)

    def _copy_template_weight_types(
        self,
        exercise_id: int,
        template: list[WeightTypeSpec],
        *,
        require_type: bool,
    ) -> int:
        """Add missing template weight types to one exercise.

        Args:

        - `exercise_id` (`int`): Target exercise ID.
        - `template` (`list[WeightTypeSpec]`): Types to copy.
        - `require_type` (`bool`): Whether to set `is_type_required`.

        Returns:

        - `int`: Number of types that were inserted.

        """
        if self.db_manager is None:
            return 0
        existing_names = [spec.name for spec in self.db_manager.get_exercise_weight_type_specs(exercise_id)]
        added = 0
        for spec in missing_weight_types(existing_names, template):
            if self.db_manager.add_exercise_type(
                exercise_id,
                spec.name,
                spec.calories_modifier,
                name_local=spec.name_local,
            ):
                added += 1
            else:
                logger.error("Failed to add type %s to exercise %s", spec.name, exercise_id)
        if require_type and not self.db_manager.set_exercise_type_required(exercise_id, required=True):
            logger.error("Failed to set is_type_required for exercise %s", exercise_id)
        return added

    def _count_focus_spinbox(self) -> QSpinBox:
        if self._count_input_is_seconds:
            if self.spinBox_count_minutes.value() > 0:
                return self.spinBox_count_minutes
            return self.spinBox_count_seconds
        return self.spinBox_count

    def _count_value(self) -> int:
        if self._count_input_is_seconds:
            return minutes_seconds_to_total(
                self.spinBox_count_minutes.value(),
                self.spinBox_count_seconds.value(),
            )
        return self.spinBox_count.value()

    def _create_colored_process_table_model(
        self,
        data: list[list],
        headers: list[str],
        _id_column: int = 4,  # ID is now at index 4 in transformed data
    ) -> QSortFilterProxyModel:
        """Return a proxy model filled with colored process data.

        Args:

        - `data` (`list[list]`): The table data with color information.
        - `headers` (`list[str]`): Column header names.
        - `_id_column` (`int`): Index of the ID column. Defaults to `4`.

        Returns:

        - `QSortFilterProxyModel`: A filterable and sortable model with colored data.

        """
        model = QStandardItemModel()
        model.setHorizontalHeaderLabels(headers)

        # Minimum row length: 4 display columns + ID (index 4) + color (index 5)
        min_row_length = 6

        for row_idx, row in enumerate(data):
            # Validate row structure - should have at least 6 elements
            if len(row) < min_row_length:
                logger.warning(
                    "%s",
                    f"Warning: Row {row_idx} has insufficient elements "
                    f"({len(row)}), expected {min_row_length}. Skipping.",
                )
                continue

            # Extract color information (last element) and ID
            row_color = row[5]  # Color is at index 5
            row_id = row[4]  # ID is at index 4

            # Create items for display columns only (first 4 elements)
            items = []
            for col_idx, value in enumerate(row[:4]):  # Only first 4 elements for display
                item = QStandardItem(str(value) if value is not None else "")
                set_day_band(item, row_color)
                if col_idx == PROCESS_COL_QUANTITY:
                    item.setTextAlignment(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)
                else:
                    item.setTextAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)

                # Check if this is today's record and make it bold
                today = QDateTime.currentDateTime().toString("yyyy-MM-dd")
                id_col_date = 3
                if col_idx == id_col_date and str(value) == today:  # Date column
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

    def _create_exercise_add_dialog(
        self,
        *,
        initial: dict[str, Any] | None = None,
        exclude_id: int | None = None,
    ) -> ExerciseAddDialog:
        """Build the add/edit exercise dialog with duplicate lookup wired.

        Args:

        - `initial` (`dict[str, Any] | None`): Existing exercise fields for edit mode.
        - `exclude_id` (`int | None`): Exercise ID to ignore when checking names.

        Returns:

        - `ExerciseAddDialog`: Configured add or edit dialog.

        """

        def find_duplicate(name: str, name_local: str) -> tuple[str, str] | None:
            return self._find_duplicate_exercise_names(
                name,
                name_local,
                exclude_id=exclude_id,
            )

        return ExerciseAddDialog(
            self,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
            initial=initial,
            avif_manager=self.avif_manager,
            find_duplicate=find_duplicate,
        )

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

    def _decode_next_deferred_exercise_icon(self) -> None:
        """Decode a time-budgeted batch of queued thumbnails, then continue on the next tick.

        Decoding in batches and applying the whole batch with one model pass keeps the
        UI responsive without re-scanning every model per thumbnail.

        """
        if self._is_closing or not self._exercise_icons_defer_decode:
            return
        deadline = time.perf_counter() + _ICON_DECODE_BUDGET_S
        decoded: set[str] = set()
        while self._exercise_icons_defer_decode:
            name, _ = self._exercise_icons_defer_decode.popitem(last=False)
            self._get_exercise_icon(name)
            decoded.add(name)
            if time.perf_counter() >= deadline:
                break
        self._update_table_exercise_icons_batch(decoded)
        self._update_list_view_exercise_icons_batch(decoded)
        if self._exercise_icons_defer_decode:
            QTimer.singleShot(0, self._decode_next_deferred_exercise_icon)

    @requires_database()
    def _delete_selected_process_rows(self, record_ids: list[int]) -> None:
        """Delete multiple selected rows from the process table.

        Args:

        - `record_ids` (`list[int]`): Database IDs of process rows to delete.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        if not record_ids:
            message_box.warning(self, "Error", "No valid rows to delete")
            return

        reply = message_box.question(
            self,
            "Confirm Deletion",
            f"Are you sure you want to delete {len(record_ids)} selected row(s)?",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        if reply != QMessageBox.StandardButton.Yes:
            return

        success_count = 0
        failed_count = 0
        for row_id in record_ids:
            try:
                if self.db_manager.delete_process_record(row_id):
                    success_count += 1
                else:
                    failed_count += 1
            except Exception:
                logger.exception("Error deleting process row %s", row_id)
                failed_count += 1

        if failed_count == 0:
            message_box.information(self, "Success", f"Successfully deleted {success_count} row(s)")
        else:
            message_box.warning(
                self,
                "Partial Success",
                f"Deleted {success_count} row(s), failed to delete {failed_count} row(s)",
            )

        self.update_all()
        self.update_sets_count_today()

    def _demote_steps_from_first(self, exercises: list[str]) -> list[str]:
        """Move Steps off index 0 so auto-selection does not override dateEdit.

        Args:

        - `exercises` (`list[str]`): Exercise names sorted by frequency.

        Returns:

        - `list[str]`: Same list, with Steps at index 1 when it was first and len > 1.

        """
        if len(exercises) <= 1:
            return exercises

        steps_name = self._get_exercise_name_by_id(self.id_steps)
        if not steps_name or exercises[0] != steps_name:
            return exercises

        reordered = exercises.copy()
        reordered.insert(1, reordered.pop(0))
        return reordered

    def _dispose_models(self) -> None:
        """Detach all models from QTableView and delete them."""
        for key, model in self.models.items():
            view = self.table_config[key][0]
            view.setModel(None)
            if model is not None:
                model.deleteLater()
            self.models[key] = None

        # list-view
        self.listView_exercises.setModel(None)
        if self.exercises_list_proxy is not None:
            self.exercises_list_proxy.deleteLater()
            self.exercises_list_proxy = None
        if self.exercises_list_model is not None:
            self.exercises_list_model.deleteLater()
            self.exercises_list_model = None

    def _draw_weight_compare_last_months(self) -> None:
        """Plot raw body weight by day of month for the last N months."""
        if self.db_manager is None:
            return
        months_count = self.spinBox_weight_compare.value() if self.spinBox_weight_compare is not None else 12
        today = datetime.now(UTC).astimezone()
        monthly_data: list[list[tuple[int, float]]] = []
        labels: list[str] = []
        colors: list[str] = []
        max_days = 0
        for i in range(months_count):
            month_date = today.replace(day=1, hour=0, minute=0, second=0, microsecond=0)
            for _ in range(i):
                if month_date.month == 1:
                    month_date = month_date.replace(year=month_date.year - 1, month=12)
                else:
                    month_date = month_date.replace(month=month_date.month - 1)
            days_in_month = calendar.monthrange(month_date.year, month_date.month)[1]
            month_end = today if i == 0 else month_date.replace(day=days_in_month)
            max_days = max(max_days, min(today.day, days_in_month) if i == 0 else days_in_month)
            rows = self.db_manager.get_weight_chart_data(
                month_date.strftime("%Y-%m-%d"),
                month_end.strftime("%Y-%m-%d"),
            )
            series: list[tuple[int, float]] = []
            for value, date_str in rows:
                try:
                    day = datetime.fromisoformat(date_str).replace(tzinfo=UTC).day
                    series.append((day, float(value)))
                except (ValueError, TypeError):
                    continue
            monthly_data.append(series)
            label = month_date.strftime("%B %Y")
            labels.append(f"{label} (Current)" if i == 0 else label)
            colors.append(chart_compare_current_color() if i == 0 else chart_series_color(i - 1))
        self._render_weight_compare_chart(
            monthly_data,
            labels,
            colors,
            max_days,
            title=f"Weight (Last {months_count} months comparison)",
        )

    def _draw_weight_compare_same_months(self) -> None:
        """Plot raw body weight by day for the same calendar month across years."""
        if self.db_manager is None:
            return
        years_count = self.spinBox_weight_compare.value() if self.spinBox_weight_compare is not None else 12
        month_number = (
            self.comboBox_weight_compare_month.currentData()
            if self.comboBox_weight_compare_month is not None
            else QDate.currentDate().month()
        )
        if not isinstance(month_number, int):
            month_number = QDate.currentDate().month()
        today = datetime.now(UTC).astimezone()
        yearly_data: list[list[tuple[int, float]]] = []
        labels: list[str] = []
        colors: list[str] = []
        max_days = calendar.monthrange(today.year, month_number)[1]
        for i in range(years_count):
            year = today.year - i
            days_in_month = calendar.monthrange(year, month_number)[1]
            max_days = max(max_days, days_in_month)
            start = date(year, month_number, 1)
            end = date(year, month_number, days_in_month)
            if year == today.year and month_number == today.month:
                end = today.date()
            rows = self.db_manager.get_weight_chart_data(start.isoformat(), end.isoformat())
            series: list[tuple[int, float]] = []
            for value, date_str in rows:
                try:
                    day = datetime.fromisoformat(date_str).replace(tzinfo=UTC).day
                    series.append((day, float(value)))
                except (ValueError, TypeError):
                    continue
            yearly_data.append(series)
            label = f"{calendar.month_name[month_number]} {year}"
            labels.append(f"{label} (Current)" if i == 0 else label)
            colors.append(chart_compare_current_color() if i == 0 else chart_series_color(i - 1))
        self._render_weight_compare_chart(
            yearly_data,
            labels,
            colors,
            max_days,
            title=f"Weight ({calendar.month_name[month_number]} comparison — last {years_count} years)",
        )

    def _drop_exercise_icon_cache(self, exercise_name: str) -> None:
        """Drop cached min and AVIF preview icons for one exercise."""
        self._exercise_icon_cache.pop(exercise_name, None)
        self._exercise_avif_preview_cache = {
            key: value for key, value in self._exercise_avif_preview_cache.items() if key[0] != exercise_name
        }

    def _enable_exercise_table_header_sorting(self, table_view: QTableView, table_key: str) -> None:
        """Allow header clicks to sort columns; the image column sorts by ID."""
        enable_table_header_sorting(table_view)
        if get_stored_table_header_sort(table_view) is None:
            default_section = _EXERCISE_TABLE_IMAGE_COLUMN if table_key == "exercises" else _EXERCISE_TABLE_NAME_COLUMN
            set_stored_table_header_sort(table_view, default_section, Qt.SortOrder.AscendingOrder)

    def _ensure_exercises_catalog_loaded(self) -> None:
        """Populate Exercises and Types tables on first visit to that tab."""
        if self._exercises_catalog_loaded:
            return
        if not self._validate_database_connection() or self.db_manager is None:
            return
        self._exercises_catalog_loaded = True
        try:
            self._populate_exercises_catalog_tables()
            self._connect_table_selection_signals()
            self._connect_table_auto_save_signals()
        except Exception:
            logger.exception("Error loading exercises catalog tables")
            self._exercises_catalog_loaded = False

    def _ensure_static_thumbnails_for_select_exercise(self) -> bool:
        """Start missing `static/*.webp` rebuild without blocking Select Exercise."""
        if self._is_closing:
            return False
        # Dialog can open immediately; stills fall back to AVIF until WebPs exist.
        self._start_missing_static_thumbnails_rebuild()
        return True

    def _ensure_types_table_shows_exercise(self, exercise_name: str) -> None:
        """Reload the types table so newly copied weights are visible."""
        if self._is_closing or not exercise_name:
            return
        self._mark_exercises_changed()
        self._reload_types_table()
        self._scroll_types_table_to_exercise(exercise_name)
        self._select_exercise_in_list(exercise_name)

    def _exec_fitness_lightbox(
        self,
        names: list[str],
        *,
        current_index: int,
        workout_items: list[database_manager.WorkoutItemRow] | None = None,
        workout_duration_min: int | None = None,
        auto_start_prepare: bool = False,
        initial_timer_state: ExerciseStopwatchState | None = None,
    ) -> None:
        """Open the Fitness lightbox for `names` and optionally a workout."""
        if self.avif_manager is None:
            message_box.warning(self, "Error", "AVIF manager is not initialized")
            return
        if not names:
            message_box.warning(self, "Error", "Select an exercise")
            return
        dialog = FitnessExerciseLightboxDialog(
            names,
            avif_manager=self.avif_manager,
            details_loader=self._fitness_lightbox_details,
            confirm_handler=self._save_fitness_lightbox_set,
            current_index=current_index,
            parent=self,
            countdown_seconds=get_apps_fitness_lightbox_countdown_seconds(self._app_config),
            workout_items=workout_items,
            workout_duration_min=workout_duration_min,
            auto_start_prepare=auto_start_prepare,
            initial_timer_state=initial_timer_state,
        )
        dialog.exec()
        self._persist_fitness_lightbox_timer(dialog)
        if dialog.should_open_sets_tab:
            sets_tab_index = self.tabWidget.indexOf(self.tab)
            if sets_tab_index >= 0:
                self.tabWidget.setCurrentIndex(sets_tab_index)

    def _exercise_goal_info_map(self) -> dict[str, str]:
        """Return today's goal label for every exercise in one bulk read.

        Returns:

        - `dict[str, str]`: Mapping of exercise name to goal label; missing keys mean no goal.

        """
        if self.progress_calculator is None:
            return {}
        return self.progress_calculator.get_today_goal_info_map(self.spinBox_compare_last.value())

    def _exercise_icon_or_defer(self, exercise_name: str) -> QIcon:
        """Return an already decoded icon, or queue a background decode and return a blank one.

        Decoding the whole catalog inline costs hundreds of milliseconds, so table
        population never blocks on files that are not cached yet.

        Args:

        - `exercise_name` (`str`): Exercise whose thumbnail is needed.

        Returns:

        - `QIcon`: Cached icon, or an empty icon while the decode is queued.

        """
        cached = self._exercise_icon_cache.get(exercise_name)
        if cached is not None:
            return cached[1] or QIcon()
        if exercise_name:
            enqueue_deferred_exercise_icon(self._exercise_icons_defer_decode, exercise_name)
        return QIcon()

    def _exercise_names_from_item_model(self, model: QStandardItemModel | None) -> list[str]:
        """Return exercise names stored in `UserRole` of a list model."""
        if model is None:
            return []
        names: list[str] = []
        for row in range(model.rowCount()):
            name = model.index(row, 0).data(Qt.ItemDataRole.UserRole)
            if name:
                names.append(str(name))
        return names

    def _exercise_names_from_table(self, table_name: str) -> list[str]:
        """Return unique exercise names from an Exercises or Types table."""
        return exercise_names_from_name_column(
            self.models.get(table_name),
            self._table_exercise_name_column(table_name),
        )

    def _exercises_list_proxy_index(self, source_index: QModelIndex) -> QModelIndex:
        """Map a source-model index to the exercises list proxy index."""
        if self.exercises_list_proxy is None or not source_index.isValid():
            return source_index
        return self.exercises_list_proxy.mapFromSource(source_index)

    def _exercises_list_source_index(self, view_index: QModelIndex) -> QModelIndex:
        """Map a `listView_exercises` index to the source exercises model."""
        if self.exercises_list_proxy is None or not view_index.isValid():
            return view_index
        if view_index.model() is self.exercises_list_proxy:
            return self.exercises_list_proxy.mapToSource(view_index)
        return view_index

    def _export_named_table(self, table_key: str, *, prefer: Literal["csv", "xlsx"]) -> None:
        """Export a named table as CSV or Excel."""
        export_table_via_dialog(
            self,
            self._model_for_table_export(table_key),
            prefer=prefer,
            sheet_name=table_key.replace("_", " ").title(),
        )

    def _extend_monthly_data_for_display(self, monthly_data: list) -> None:
        """Extend each month's last point to `max_day` in place, for chart display."""
        today = datetime.now(UTC).astimezone()
        for i, cumulative_data in enumerate(monthly_data):
            if not cumulative_data:
                continue
            last_day = cumulative_data[-1][0]
            last_value = cumulative_data[-1][1]
            max_day = min(today.day, 31) if i == 0 else 31
            if last_day < max_day:
                cumulative_data.append((max_day, last_value))

    def _favorite_menu_action(self, menu: QMenu, exercise_name: str) -> QAction:
        """Add an add/remove favorite action for `exercise_name`."""
        is_fav = False
        enabled = False
        if exercise_name and self.db_manager is not None:
            exercise_id = self.db_manager.get_id("exercises", "name", exercise_name)
            if exercise_id is not None:
                enabled = True
                is_fav = self.db_manager.is_exercise_favorite(exercise_id)
        label = "⭐ Remove from favorites" if is_fav else "⭐ Add to favorites"
        action = menu.addAction(label)
        action.setEnabled(enabled)
        return action

    def _fetch_process_rows(self, limit: int | None, offset: int) -> list[list[Any]]:
        """Fetch process rows with optional filters and pagination."""
        if self.db_manager is None:
            return []

        if self._process_filter_is_active():
            filter_params: dict[str, str | None] = self._get_process_filter_params()
            return self.db_manager.get_filtered_process_records(**filter_params, limit=limit, offset=offset)
        if limit is None:
            return self.db_manager.get_all_process_records()
        return self.db_manager.get_limited_process_records(limit, offset)

    def _filter_exercises_list(self, text: str = "") -> None:
        """Filter `listView_exercises` to English/local names matching the query.

        Uses a `QSortFilterProxyModel` (not `setRowHidden`) so rare catalog hits such as
        never-used `Stepper` stay in the viewport instead of disappearing into blank
        space below hidden rows.

        Args:

        - `text` (`str`): Filter query. Defaults to `""`.

        """
        if self.exercises_list_proxy is None:
            return
        query = text.strip()
        self.exercises_list_proxy.set_query(query)
        if not query or self.exercises_list_proxy.rowCount() <= 0:
            return
        index = self.exercises_list_proxy.index(0, 0)
        # Keep caret/selection in the filter field; only highlight the first match.
        self._suppress_exercise_count_focus = True
        try:
            self.listView_exercises.setCurrentIndex(index)
            self.listView_exercises.scrollTo(index, QAbstractItemView.ScrollHint.PositionAtTop)
            self.listView_exercises.verticalScrollBar().setValue(0)
        finally:
            self._suppress_exercise_count_focus = False

    def _filter_process_by_date(self, date_value: str) -> None:
        """Apply process table filter for a single date from a table row."""
        date_text = date_value.strip()[:10]
        parsed = QDate.fromString(date_text, "yyyy-MM-dd")
        if parsed.toString("yyyy-MM-dd") != date_text:
            message_box.warning(self, "Filter", f"Could not parse date:\n{date_value}")
            return
        self.dateEdit_filter_from.setDate(parsed)
        self.dateEdit_filter_to.setDate(parsed)
        self.checkBox_use_date_filter.setChecked(True)
        self.apply_filter()

    def _filter_process_by_exercise(self, exercise_name: str) -> None:
        """Apply process table filter for the given exercise name."""
        name = exercise_name.strip()
        if not name:
            return
        index = self.comboBox_filter_exercise.findText(name)
        if index < 0:
            self.comboBox_filter_exercise.addItem(name)
            index = self.comboBox_filter_exercise.findText(name)
        self.comboBox_filter_exercise.setCurrentIndex(index)
        self.update_filter_type_combobox()
        self.comboBox_filter_type.setCurrentIndex(0)
        self.apply_filter()

    def _filter_process_by_type(self, type_name: str, *, exercise_name: str | None = None) -> None:
        """Apply process table filter for the given exercise type.

        Args:

        - `type_name` (`str`): Exercise type to filter by.
        - `exercise_name` (`str | None`): Optional exercise to set first so the type list
          matches that exercise. Defaults to `None`.

        """
        name = type_name.strip()
        if not name:
            return

        if exercise_name and exercise_name.strip():
            exercise = exercise_name.strip()
            exercise_index = self.comboBox_filter_exercise.findText(exercise)
            if exercise_index < 0:
                self.comboBox_filter_exercise.addItem(exercise)
                exercise_index = self.comboBox_filter_exercise.findText(exercise)
            self.comboBox_filter_exercise.setCurrentIndex(exercise_index)
            self.update_filter_type_combobox()

        index = self.comboBox_filter_type.findText(name)
        if index < 0:
            self.comboBox_filter_type.addItem(name)
            index = self.comboBox_filter_type.findText(name)
        self.comboBox_filter_type.setCurrentIndex(index)
        self.apply_filter()

    def _find_duplicate_exercise_names(
        self,
        name: str,
        name_local: str,
        *,
        exclude_id: int | None = None,
        exclude_active_queue_job: bool = False,
    ) -> tuple[str, str] | None:
        """Return catalog or queued names that already use `name` or `name_local`."""
        if self.db_manager is not None:
            found = self.db_manager.find_duplicate_exercise(
                name=name,
                name_local=name_local,
                exclude_id=exclude_id,
            )
            if found is not None:
                return found
        job = find_queued_exercise_conflict(
            self._queued_exercise_add_jobs(exclude_active=exclude_active_queue_job),
            name,
            name_local,
        )
        if job is None:
            return None
        return job.name, job.name_local

    def _finish_add_exercise(
        self,
        exercise: str,
        *,
        media_path: str | None,
        with_dumbbells: bool,
    ) -> None:
        """Refresh UI under a toast, then process the next queued add."""
        if media_path:
            if self._start_exercise_media_save(exercise, media_path, quiet_if_busy=True, show_toast=False):
                self._exercise_add_after_media = (exercise, with_dumbbells)
                self._update_exercise_add_toast()
                return
            worker = self._exercise_media_worker
            if worker is not None and worker.isRunning():
                self._exercise_add_deferred_media = (exercise, with_dumbbells, media_path)
                self._update_exercise_add_toast()
                return
            self._complete_exercise_add_without_media(exercise, with_dumbbells=with_dumbbells)
            return
        QTimer.singleShot(
            0,
            lambda name=exercise, dumbbells=with_dumbbells: self._complete_exercise_add_without_media(
                name,
                with_dumbbells=dumbbells,
            ),
        )

    def _finish_window_initialization(self) -> None:
        """Show the window only after splitter and process columns match the final size."""
        if self._is_closing:
            return
        self._process_table_reveal_pending = True
        try:
            self._prepare_layout_before_first_show(
                self._update_layout_for_window_size,
                self._apply_sets_splitter_sizes,
                self._adjust_process_table_columns,
            )
            if self._is_closing:
                return
            self._show_placed_window()
            if not self._is_closing:
                self.raise_()
                self.activateWindow()
        finally:
            self._process_table_reveal_pending = False
        QTimer.singleShot(120, self._maybe_prompt_missing_exercise_images)

    def _fitness_lightbox_details(self, exercise_name: str, workout_item_id: int | None) -> FitnessLightboxDetails:
        """Load types, unit, and the default value for the lightbox form."""
        empty = FitnessLightboxDetails(unit="", types=[], selected_type="", value=0)
        if self.db_manager is None:
            return empty
        unit = self.db_manager.get_exercise_unit(exercise_name)
        ex_id = self.db_manager.get_id("exercises", "name", exercise_name)
        type_rows = self.db_manager.get_exercise_types_with_local(ex_id) if ex_id is not None else []
        types = [name for name, _local in type_rows]
        type_locals = {name: local for name, local in type_rows if local}
        last_type = ""
        last_value = 0
        if ex_id is not None:
            last_record = self.db_manager.get_last_exercise_record(ex_id)
            if last_record:
                last_type, last_value_text = last_record
                last_value = parse_exercise_value(last_value_text)
        preferred = ""
        value = last_value
        if workout_item_id is not None:
            item = self.db_manager.get_workout_item_by_id(workout_item_id)
            if item is not None:
                preferred = item.type_name
                if item.target_value:
                    value = parse_exercise_value(item.target_value)
        type_required = False
        if ex_id is not None:
            type_required = self.db_manager.is_exercise_type_required(ex_id)
        selected = default_exercise_type(
            types,
            preferred=preferred,
            last_used=last_type,
            type_required=type_required,
        )
        return FitnessLightboxDetails(
            unit=unit,
            types=types,
            selected_type=selected,
            value=value,
            type_locals=type_locals,
        )

    def _fitness_prompt_replacements(self, raw_text: str) -> dict[str, str]:
        """Build BotHub placeholders for set-logging prompts."""
        selected_exercise = self._get_current_selected_exercise() or ""
        selected_type = self.comboBox_type.currentText().strip()
        catalog = []
        if self.db_manager is not None and self._validate_database_connection():
            catalog = build_exercise_catalog(
                self.db_manager.get_all_exercises(),
                self.db_manager.get_all_exercise_types(),
            )
        return {
            "RAW_DATA": raw_text,
            "EXERCISES": format_exercise_catalog(catalog),
            "SELECTED_EXERCISE": selected_exercise or "(none)",
            "SELECTED_TYPE": selected_type or "(none)",
        }

    def _flush_exercise_catalog_refresh(self) -> None:
        """Run one full catalog refresh after queued adds settle."""
        if self._is_closing:
            return
        if self._exercise_add_queue or self._exercise_add_busy:
            self._schedule_exercise_catalog_refresh()
            return
        focus = self._exercise_catalog_refresh_focus
        self._exercise_catalog_refresh_focus = None
        selected = self._get_current_selected_exercise()
        preserve = selected if isinstance(selected, str) and selected else focus
        self.update_all(is_preserve_selections=True, current_exercise=preserve)
        if isinstance(preserve, str) and preserve:
            self._scroll_table_to_exercise("exercises", preserve)
        if self._exercise_icons_defer_decode:
            prioritize_deferred_exercise_icons(
                self._exercise_icons_defer_decode,
                self._exercise_names_from_item_model(self.exercises_list_model)[:_ICON_DECODE_LIST_PRIORITY],
            )
            QTimer.singleShot(0, self._decode_next_deferred_exercise_icon)

    def _focus_and_select_spinbox_count(self) -> None:
        """Move focus to the count or minutes/seconds field and select all text.

        This method is called after exercise selection to provide better UX
        by automatically focusing the count input field and selecting its content.

        """
        try:
            if self.lineEdit_exercises_filter.hasFocus():
                return
            if self._suppress_exercise_count_focus:
                return
            target = self._count_focus_spinbox()
            target.setFocus()
            target.selectAll()
        except Exception:
            logger.exception("Error focusing spinBox_count")

    def _get_current_selected_exercise(self) -> str | None:
        """Get the currently selected exercise from the list view.

        Returns:

        - `str | None`: The name of the selected exercise, or `None` if nothing is selected.

        """
        selection_model = self.listView_exercises.selectionModel()
        if not selection_model or not self.exercises_list_model:
            return None

        current_index = selection_model.currentIndex()
        if not current_index.isValid():
            return None
        source_index = self._exercises_list_source_index(current_index)
        item = self.exercises_list_model.itemFromIndex(source_index)
        if item:
            # Try to get original exercise name from UserRole first
            original_name = item.data(Qt.ItemDataRole.UserRole)
            if original_name:
                return original_name
            # Fallback to display text
            return parse_exercise_display_name(item.text()) or None
        return None

    def _get_dumbbell_template_exercise_id(self) -> int | None:
        """Return the template exercise ID, or `None` when it is missing."""
        if self.db_manager is None:
            return None
        template_id = self.db_manager.get_id("exercises", "name", DUMBBELL_WEIGHT_TEMPLATE_EXERCISE)
        if template_id is None:
            message_box.warning(
                self,
                "Dumbbell Weight Types",
                f"Template exercise '{DUMBBELL_WEIGHT_TEMPLATE_EXERCISE}' was not found.",
            )
        return template_id

    def _get_dumbbell_weight_template_specs(self) -> list[WeightTypeSpec] | None:
        """Load weight types from the dumbbell template exercise.

        Returns:

        - `list[WeightTypeSpec] | None`: Template types, or `None` when they cannot be loaded.

        """
        if self.db_manager is None:
            return None
        template_id = self._get_dumbbell_template_exercise_id()
        if template_id is None:
            return None
        specs = self.db_manager.get_exercise_weight_type_specs(template_id)
        if not specs:
            message_box.warning(
                self,
                "Dumbbell Weight Types",
                f"Template exercise '{DUMBBELL_WEIGHT_TEMPLATE_EXERCISE}' has no weight types.",
            )
            return None
        return specs

    def _get_exercise_avif_path(self, exercise_name: str) -> Path | None:
        """Get the path to the AVIF file for the given exercise.

        Args:

        - `exercise_name` (`str`): Name of the exercise.

        Returns:

        - `Path | None`: Path to the AVIF file if it exists, `None` otherwise.

        """
        if not exercise_name or not self.avif_manager:
            return None

        return self.avif_manager.get_exercise_avif_path(exercise_name)

    def _get_exercise_avif_preview_pixmap(self, exercise_name: str, target_size: QSize) -> QPixmap | None:
        """Return a still preview pixmap for the Select Exercise dialog.

        Prefers `static/*.webp` so opening the dialog does not probe AVIF animation
        metadata for every exercise. Falls back to the hover AVIF only when no static
        preview exists.

        """
        if not exercise_name or not self.avif_manager:
            return None
        if target_size.width() <= 0 or target_size.height() <= 0:
            return None

        static_path = self.avif_manager.get_exercise_dialog_static_path(exercise_name)
        # Only open AVIF (and check animation) when the static WebP is missing.
        avif_path = None if static_path is not None else self.avif_manager.get_exercise_hover_avif_path(exercise_name)
        if static_path is None and avif_path is None:
            return None

        cache_source = static_path or avif_path
        if cache_source is None:
            return None
        try:
            mtime = cache_source.stat().st_mtime
        except OSError:
            return None

        cache_key = (exercise_name, target_size.width(), target_size.height())
        cache_entry = self._exercise_avif_preview_cache.get(cache_key)
        if cache_entry is not None and cache_entry[0] == mtime:
            return cache_entry[1]

        pixmap = self.avif_manager.load_exercise_first_frame_pixmap(exercise_name, target_size)
        if pixmap is not None and pixmap.isNull():
            pixmap = None
        self._exercise_avif_preview_cache[cache_key] = (mtime, pixmap)
        return pixmap

    def _get_exercise_icon(self, exercise_name: str) -> QIcon | None:
        """Return a cached icon for the exercise, loading it from AVIF if needed."""
        if not exercise_name:
            return None

        cache_entry = self._exercise_icon_cache.get(exercise_name)
        image_path = self.avif_manager.get_exercise_thumbnail_path(exercise_name) if self.avif_manager else None

        if image_path is None:
            if cache_entry is None or cache_entry[0] != -1.0:
                self._exercise_icon_cache[exercise_name] = (-1.0, None)
            return None

        try:
            mtime = image_path.stat().st_mtime
        except OSError:
            self._exercise_icon_cache[exercise_name] = (-1.0, None)
            return None

        if cache_entry is not None and cache_entry[0] == mtime:
            return cache_entry[1]
        if exercise_name in self._exercise_icons_defer_decode:
            return None

        pixmap = self.avif_manager.load_avif_pixmap(image_path) if self.avif_manager else None
        icon: QIcon | None = None
        if pixmap and not pixmap.isNull():
            if pixmap.width() > self.icon_size or pixmap.height() > self.icon_size:
                scaled_pixmap = pixmap.scaled(
                    self.icon_size,
                    self.icon_size,
                    Qt.AspectRatioMode.KeepAspectRatio,
                    Qt.TransformationMode.SmoothTransformation,
                )
            else:
                scaled_pixmap = pixmap
            final_pixmap = QPixmap(self.icon_size, self.icon_size)
            final_pixmap.fill(Qt.GlobalColor.white)
            painter = QPainter(final_pixmap)
            x_offset = max((self.icon_size - scaled_pixmap.width()) // 2, 0)
            y_offset = max((self.icon_size - scaled_pixmap.height()) // 2, 0)
            painter.drawPixmap(x_offset, y_offset, scaled_pixmap)
            painter.end()
            icon = QIcon(final_pixmap)

        self._exercise_icon_cache[exercise_name] = (mtime, icon)
        return icon

    def _get_exercise_name_by_id(self, exercise_id: int) -> str | None:
        """Get exercise name by ID.

        Args:

        - `exercise_id` (`int`): Exercise ID.

        Returns:

        - `str | None`: Exercise name or `None` if not found.

        """
        if not self._validate_database_connection() or self.db_manager is None:
            return None

        return self.db_manager.get_exercise_name_by_id(exercise_id)

    def _get_exercise_today_goal_info(self, exercise: str) -> str:
        """Get today's goal information for an exercise.

        Args:

        - `exercise` (`str`): Name of the exercise.

        Returns:

        - `str`: Empty string if no data, checkmark with count if goal achieved,
          or remaining count if goal not achieved.

        """
        if self.progress_calculator is None:
            return ""

        months_count = self.spinBox_compare_last.value()
        return self.progress_calculator.get_today_goal_info(exercise, months_count)

    def _get_first_day_without_steps_record(self, exercise_id: int) -> QDate:
        """Get the first day without Steps records (next day after last record).

        Args:

        - `exercise_id` (`int`): Exercise ID for Steps.

        Returns:

        - `QDate`: The first day without Steps records.

        """
        if self.db_manager is None:
            return QDate.currentDate()

        last_date_str = self.db_manager.get_last_exercise_date(exercise_id)
        if last_date_str:
            last_date = QDate.fromString(last_date_str, "yyyy-MM-dd")
            if QDate.isValid(last_date.year(), last_date.month(), last_date.day()):
                return last_date.addDays(1)

        return QDate.currentDate()

    def _get_last_weight(self) -> float:
        """Get the last recorded weight value from database.

        Returns:

        - `float`: The last recorded weight value, or 89.0 as default.

        """
        initial_weight = 89.0
        if not self._validate_database_connection():
            logger.warning("Database manager not available or connection not open")
            return initial_weight
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return initial_weight

        try:
            last_weight = self.db_manager.get_last_weight()
        except Exception:
            logger.exception("Error getting last weight")
            return initial_weight
        else:
            return last_weight if last_weight is not None else initial_weight

    def _get_monthly_data_for_exercise(self, exercise_name: str, months_count: int) -> list:
        """Get monthly data for a specific exercise using the same logic as compare_last.

        Args:

        - `exercise_name` (`str`): Name of the exercise.
        - `months_count` (`int`): Number of months to analyze.

        Returns:

        - `list`: Monthly data in the same format as compare_last.

        """
        if self.progress_calculator is None:
            return []

        monthly_data = self.progress_calculator.get_monthly_data_for_exercise(exercise_name, months_count)
        self._extend_monthly_data_for_display(monthly_data)
        return monthly_data

    def _get_monthly_data_for_exercises(self, exercise_names: list[str], months_count: int) -> dict[str, list]:
        """Get monthly data for many exercises at once, in the same format as compare_last.

        Args:

        - `exercise_names` (`list[str]`): Exercise names to build data for.
        - `months_count` (`int`): Number of months to analyze.

        Returns:

        - `dict[str, list]`: Exercise name to its monthly data.

        """
        if self.progress_calculator is None:
            return {}

        data_by_exercise = self.progress_calculator.get_monthly_data_for_exercises(exercise_names, months_count)
        for monthly_data in data_by_exercise.values():
            self._extend_monthly_data_for_display(monthly_data)
        return data_by_exercise

    def _get_process_filter_params(self) -> dict[str, str | None]:
        """Return current process table filter parameters."""
        use_date_filter: bool = self.checkBox_use_date_filter.isChecked()
        exercise = selected_process_filter_value(self.comboBox_filter_exercise.currentText())
        exercise_type = selected_process_filter_value(self.comboBox_filter_type.currentText())
        search = process_history_search_text(self)
        return {
            "exercise_name": exercise or None,
            "exercise_type": exercise_type or None,
            "date_from": self.dateEdit_filter_from.date().toString("yyyy-MM-dd") if use_date_filter else None,
            "date_to": self.dateEdit_filter_to.date().toString("yyyy-MM-dd") if use_date_filter else None,
            "search_text": search or None,
        }

    def _get_selected_chart_exercise(self) -> str:
        """Get the currently selected exercise from the chart exercise list view."""
        current_index = self.listView_chart_exercise.currentIndex()
        if current_index.isValid():
            model = self.listView_chart_exercise.model()
            if model:
                # Try to get original exercise name from UserRole first
                original_name = model.data(current_index, Qt.UserRole)
                if original_name:
                    return original_name
                # Fallback to display text
                return parse_exercise_display_name(model.data(current_index) or "")
        return ""

    def _get_selected_chart_type(self) -> str:
        """Get the currently selected type from the chart type list view."""
        current_index = self.listView_chart_type.currentIndex()
        if current_index.isValid():
            model = self.listView_chart_type.model()
            if model:
                return model.data(current_index) or ""
        return ""

    def _get_selected_exercise_from_statistics_table(self) -> str | None:
        """Get selected exercise name from statistics table.

        Returns:

        - `str | None`: Exercise name or `None` if nothing selected.

        """
        current_index = self.tableView_statistics.currentIndex()

        if not current_index.isValid():
            # Get first row exercise name as default
            model = self.tableView_statistics.model()
            if model and model.rowCount() > 0:
                first_index = model.index(0, 0)
                exercise_name = model.data(first_index, Qt.ItemDataRole.DisplayRole)
                name = parse_exercise_display_name(exercise_name or "")
                return name or None
            return None

        # Get exercise name from selected row (first column)
        model = self.tableView_statistics.model()
        if model:
            exercise_index = model.index(current_index.row(), 0)
            exercise_name = model.data(exercise_index, Qt.ItemDataRole.DisplayRole)
            name = parse_exercise_display_name(exercise_name or "")
            return name or None

        return None

    def _get_selected_exercise_from_table(self, table_name: str) -> str | None:
        """Get selected exercise name from a table.

        Args:

        - `table_name` (`str`): Name of the table (`exercises` or `types`).

        Returns:

        - `str | None`: Exercise name or `None` if nothing selected.

        """
        if table_name not in self.table_config:
            return None

        table_view = self.table_config[table_name][0]
        current_index = table_view.currentIndex()

        name_column = self._table_exercise_name_column(table_name)
        if not current_index.isValid():
            # Get first row exercise name as default
            model = self.models[table_name]
            if model and model.rowCount() > 0:
                first_index = model.index(0, name_column)
                name = parse_exercise_display_name(model.data(first_index, Qt.ItemDataRole.DisplayRole) or "")
                return name or None
            return None

        # Get exercise name from selected row
        model = self.models[table_name]
        if model:
            exercise_index = model.index(current_index.row(), name_column)
            name = parse_exercise_display_name(model.data(exercise_index, Qt.ItemDataRole.DisplayRole) or "")
            return name or None

        return None

    def _hide_exercise_list_hover_preview(self, *_args: object) -> None:
        """Hide the enlarged exercise hover popup (e.g. when the filter changes)."""
        if self._exercise_list_hover is not None:
            self._exercise_list_hover.hide_preview()

    def _import_exercise_images_from_private_data(self, zip_path: Path) -> None:
        """Import exercise catalog and images via Transfer private data.

        Args:

        - `zip_path` (`Path`): Private-data ZIP that contains fitness images.

        """
        from harrix_swiss_knife.actions.development.transfer_private_data import (  # noqa: PLC0415
            OnTransferPrivateData,
        )

        action = OnTransferPrivateData()
        action(
            mode="import",
            zip_path=str(zip_path),
            include_fitness=True,
            parts_specified=True,
        )

    def _init_avif_manager(self) -> None:
        """Initialize AVIF manager after database is ready.

        Exercise images always come from the real configured fitness DB folder
        (`fitness_img`), including presentation mode (temp DB has no media).

        """
        if not self.db_manager:
            return

        configured = Path(self._app_config["sqlite_fitness"])
        real_db = QtSqliteDatabaseManagerBase.resolve_db_path_with_fallback(configured, "fitness")
        avif_dir = real_db.parent / "fitness_img"
        self.avif_manager = avif_manager.AvifManager(avif_dir)

    def _init_database(self) -> None:
        """Open the SQLite file from app config (create from `recover.sql` if missing)."""
        app_dir = Path(__file__).parent

        def _on_db_opened(db_manager: database_manager.DatabaseManager) -> None:
            self.progress_calculator = ExerciseProgressCalculator(db_manager)

        if self.presentation_mode:
            path = create_presentation_database("fitness")
            self.db_manager = database_manager.DatabaseManager(str(path))
            _on_db_opened(self.db_manager)
            opened_path = path
        else:
            db_path = Path(self._app_config["sqlite_fitness"])
            if db_path.exists():
                ensure_fitness_schema(db_path)
                ensure_fitness_indexes(db_path)
                migrate_minute_exercise_units_to_seconds(db_path)

            self.db_manager = init_tracker_database(
                self,
                Path(self._app_config["sqlite_fitness"]),
                "fitness",
                app_dir / "recover.sql",
                database_manager.DatabaseManager,
                has_required_tables=lambda dm: dm.table_exists("process"),
                missing_table_label="process table",
                on_opened=_on_db_opened,
            )
            opened_path = Path(getattr(self.db_manager, "_db_filename", "") or db_path)
        if opened_path.exists():
            ensure_fitness_schema(opened_path)
            ensure_fitness_indexes(opened_path)
            migrate_minute_exercise_units_to_seconds(opened_path)
        self._dumbbell_exercise_names_cache = None
        self._init_avif_manager()

    def _init_exercise_chart_controls(self) -> None:
        """Initialize exercise chart controls."""
        current_date = QDate.currentDate()
        self.dateEdit_chart_from.setDate(current_date.addMonths(-1))
        self.dateEdit_chart_to.setDate(current_date)

        # Chart type radios stay at the top of the left pane.
        if hasattr(self, "verticalLayout_18") and hasattr(self, "groupBox_type_of_charts"):
            move_layout_widget(self.verticalLayout_18, self.groupBox_type_of_charts, 0)
            polish_chart_type_group(self.groupBox_type_of_charts)

        # Make listView_chart_exercise items non-editable
        self.listView_chart_exercise.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)

        # Initialize exercise and type list views
        self.update_chart_comboboxes()

        # Initialize same months comparison combobox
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

        # Set current month as default
        current_month_index = current_date.month() - 1  # QDate.month() returns 1-12, we need 0-11
        self.comboBox_compare_same_months.setCurrentIndex(current_month_index)

        # Set default radio button
        self.radioButton_type_of_chart_compare_last.setChecked(True)

        # Set default value for compare last spinbox
        self.spinBox_compare_last.setValue(12)
        self._sync_fitness_chart_toolbar_mode()

    def _init_exercises_list(self) -> None:
        """Initialize the exercises list view with a model and connect signals."""
        self.exercises_list_model = QStandardItemModel()
        self.exercises_list_proxy = ExercisesListFilterProxy(self)
        self.exercises_list_proxy.setSourceModel(self.exercises_list_model)
        self.listView_exercises.setModel(self.exercises_list_proxy)
        self.listView_exercises.setIconSize(QSize(EXERCISE_LIST_ICON_SIZE, EXERCISE_LIST_ICON_SIZE))
        self.listView_exercises.setItemDelegate(
            NameLocalListDelegate(self.listView_exercises, layout=NameLocalLayout.LIST)
        )

        # Disable editing for exercises list
        self.listView_exercises.setEditTriggers(QListView.EditTrigger.NoEditTriggers)
        self.listView_exercises.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.listView_exercises.customContextMenuRequested.connect(
            partial(self._show_exercise_list_favorite_menu, self.listView_exercises)
        )

        # Initialize labels with default values
        refresh_exercise_state_label(self, None)
        self.label_unit.setText("")
        self.label_last_date_count_today.setText("")

        # Connect selection change signal after model is set
        selection_model = self.listView_exercises.selectionModel()
        if selection_model:
            selection_model.currentChanged.connect(self.on_exercise_selection_changed_list)

        self._exercise_list_hover = ExerciseListHoverPreview(
            self.listView_exercises,
            get_avif_manager=lambda: self.avif_manager,
            parent=self,
        )
        self._exercise_list_hover.add_view(
            self.tableView_exercises,
            lambda pos: (
                parse_exercise_display_name(
                    exercise_at_table_image(
                        self.tableView_exercises,
                        pos,
                        image_column=_EXERCISE_TABLE_IMAGE_COLUMN,
                        name_column=_EXERCISE_TABLE_NAME_COLUMN,
                    )
                    or ""
                )
                or None
            ),
        )
        self._exercise_list_hover.add_view(
            self.tableView_exercise_types,
            lambda pos: (
                parse_exercise_display_name(
                    exercise_at_table_image(
                        self.tableView_exercise_types,
                        pos,
                        image_column=_EXERCISE_TABLE_IMAGE_COLUMN,
                        name_column=_EXERCISE_TABLE_NAME_COLUMN,
                    )
                    or ""
                )
                or None
            ),
        )
        self._attach_workouts_hover()

    def _init_filter_controls(self) -> None:
        """Prepare widgets on the `Filters` group box.

        Initializes the filter controls with default values:

        - Sets the date range to the last month
        - Disables date filtering by default
        - Connects filter-related signals to their handlers

        """
        current_date = QDateTime.currentDateTime().date()
        self.dateEdit_filter_from.blockSignals(True)  # noqa: FBT003
        self.dateEdit_filter_to.blockSignals(True)  # noqa: FBT003
        self.dateEdit_filter_from.setDate(current_date.addMonths(-1))
        self.dateEdit_filter_to.setDate(current_date)
        self.dateEdit_filter_from.blockSignals(False)  # noqa: FBT003
        self.dateEdit_filter_to.blockSignals(False)  # noqa: FBT003

        self.checkBox_use_date_filter.blockSignals(True)  # noqa: FBT003
        self.checkBox_use_date_filter.setChecked(False)
        self.checkBox_use_date_filter.blockSignals(False)  # noqa: FBT003
        self.checkBox_use_date_filter.toggled.connect(self._on_use_date_filter_toggled)
        self._update_date_filter_controls_enabled()

    def _init_sets_count_display(self) -> None:
        """Initialize the sets count display."""
        self.update_sets_count_today()

    def _init_table_date_delegates(self) -> None:
        """Install table delegates for dates and the Type Required checkbox."""
        process_date_delegate = DateDelegate(self.tableView_process)
        self.tableView_process.setItemDelegateForColumn(3, process_date_delegate)

        weight_date_delegate = DateDelegate(self.tableView_weight)
        self.tableView_weight.setItemDelegateForColumn(1, weight_date_delegate)

        type_required_delegate = CheckboxDisplayDelegate(self.tableView_exercises)
        self.tableView_exercises.setItemDelegateForColumn(
            _EXERCISE_TABLE_TYPE_REQUIRED_COLUMN,
            type_required_delegate,
        )

    def _init_weight_chart_controls(self) -> None:
        """Initialize weight chart date controls."""
        current_date = QDate.currentDate()
        self.dateEdit_weight_from.setDate(current_date.addMonths(-1))
        self.dateEdit_weight_to.setDate(current_date)
        viewport = self.scrollArea_weight_chart.viewport()
        viewport.setAutoFillBackground(False)
        viewport.setStyleSheet("")

    def _init_weight_controls(self) -> None:
        """Initialize weight input controls with last recorded values."""
        last_weight = self._get_last_weight()
        self.doubleSpinBox_weight.setValue(last_weight)
        self.dateEdit_weight.setDate(QDate.currentDate())

    def _initial_workout_duration_min(self) -> int:
        """Return the duration to prefill in New workout (last used, else last saved)."""
        stored = get_apps_fitness_workout_duration_min(self._app_config)
        if stored is not None:
            return stored
        if self.db_manager is not None:
            workouts = self.db_manager.get_all_workouts()
            if workouts:
                return max(10, min(int(workouts[0].duration_min), 240))
        return DEFAULT_FITNESS_WORKOUT_DURATION_MIN

    def _insert_parsed_set_row(
        self,
        row: ParsedSetRow,
        date_str: str,
        catalog: list[ExerciseCatalogEntry],
    ) -> str | None:
        """Insert one parsed set. Return an error message, or `None` on success."""
        if self.db_manager is None:
            return f"{row.exercise}: database is not available"
        entry = match_exercise(row.exercise, catalog)
        if entry is None:
            return f"{row.exercise}: exercise not found in catalog"
        type_name = match_type(row.type_name, entry)
        if type_name is None:
            return f"{entry.name}: type '{row.type_name}' not found"
        if entry.type_required and not type_name:
            return f"{entry.name}: exercise type is required"
        ex_id = self.db_manager.get_id("exercises", "name", entry.name)
        if ex_id is None:
            return f"{entry.name}: exercise not found in database"
        if type_name:
            type_rows = self.db_manager.get_rows(
                "SELECT _id FROM types WHERE type = :name AND _id_exercises = :ex_id",
                {"name": type_name, "ex_id": ex_id},
            )
            if not type_rows:
                return f"{entry.name}: type '{type_name}' not found"
            type_id = type_rows[0][0]
        else:
            type_id = -1
        if not self.db_manager.add_process_record(ex_id, type_id, row.value, date_str):
            return f"{entry.name}: failed to add process record"
        return None

    def _install_fitness_chart_toolbar(self) -> None:
        """Bind the shared chart toolbar on the Charts tab."""
        install_chart_label_mode_combo(self, self.horizontalLayout_charts_controls_1)
        toolbar = ChartToolbar()
        toolbar.bind_host(self, extra_slot=getattr(self, "checkBox_max_value", None))
        toolbar.polish()
        toolbar.connect_changed(self._update_chart_based_on_radio_button)
        toolbar.connect_refresh(self._update_chart_based_on_radio_button)
        toolbar.connect_presets(
            last_week=self.set_chart_last_week,
            last_month=self.set_chart_last_month,
            last_year=self.set_chart_last_year,
            all_time=self.set_chart_all_time,
        )
        self._chart_toolbar = toolbar
        self._sync_fitness_chart_toolbar_mode()

    def _install_presentation_mode_ui(self) -> None:
        """Add Commands → Presentation mode and sync the window title."""
        apply_presentation_window_title(self, enabled=self.presentation_mode)
        install_presentation_mode_action(
            self,
            getattr(self, "menuCommanda", None),
            get_enabled=lambda: self.presentation_mode,
            set_enabled=self.set_presentation_mode,
        )

    def _install_weight_chart_shell(self) -> None:
        """Add Chart radios and a shared toolbar on the Weight tab."""
        left_layout = getattr(self, "verticalLayout_9", None)
        if left_layout is not None and not hasattr(self, "groupBox_weight_charts"):
            group = QGroupBox("Chart", self.frame_4)
            group.setObjectName("groupBox_weight_charts")
            group_layout = QVBoxLayout(group)
            button_group, radios = build_chart_type_radios(
                group,
                (
                    ("weight", "Weight"),
                    ("compare_last", "Compare last months"),
                    ("compare_same", "Compare same months"),
                ),
                checked_key="weight",
            )
            for radio in radios.values():
                group_layout.addWidget(radio)
                radio.toggled.connect(self._on_weight_chart_type_changed)
            polish_chart_type_group(group)
            left_layout.insertWidget(0, group)
            self.groupBox_weight_charts = group
            self._weight_chart_button_group = button_group
            self._weight_chart_radios = radios

        old_frame = getattr(self, "frame_weight_controls", None)
        parent_layout = getattr(self, "verticalLayout_6", None)
        toolbar = ChartToolbar()
        frame = toolbar.build(self.tab_5)
        frame.setMaximumHeight(120)
        if parent_layout is not None and old_frame is not None:
            index = parent_layout.indexOf(old_frame)
            old_frame.hide()
            parent_layout.insertWidget(max(index, 0), frame)
        self.frame_weight_controls = frame
        self.dateEdit_weight_from = toolbar.date_from
        self.dateEdit_weight_to = toolbar.date_to
        self.spinBox_weight_compare = toolbar.spin_count
        self.comboBox_weight_compare_month = toolbar.combo_month
        self.pushButton_update_weight_chart = toolbar.refresh_button
        toolbar.polish()
        toolbar.connect_changed(self.update_weight_chart)
        toolbar.connect_refresh(self.update_weight_chart)
        toolbar.connect_presets(
            last_week=self.set_weight_last_week,
            last_month=self.set_weight_last_month,
            last_year=self.set_weight_last_year,
            all_time=self.set_weight_all_time,
        )
        self._weight_chart_toolbar = toolbar
        self._sync_weight_chart_toolbar_mode()

    def _lightbox_source_model(self, list_view: QListView | None) -> QStandardItemModel | None:
        """Return the list model that should drive lightbox navigation."""
        if list_view is not None:
            model = list_view.model()
            return model if isinstance(model, QStandardItemModel) else None
        return self.exercises_list_model

    def _load_default_exercise_chart(self) -> None:
        """Load default exercise chart on first set to charts tab."""
        if not hasattr(self, "_charts_initialized"):
            self._charts_initialized = True

            if self.db_manager is None:
                logger.error("❌ Database manager is not initialized")
                return

            # Set period to Months
            self.comboBox_chart_period.setCurrentText("Months")

            # Try to get the last executed exercise from process table
            if self._validate_database_connection():
                last_exercise_name = self.db_manager.get_last_executed_exercise()

                if last_exercise_name:
                    # Find and select the last executed exercise in the list view
                    if self._select_exercise_in_chart_list(last_exercise_name):
                        # Update type list view after selecting exercise
                        self.update_chart_type_listview()
                else:
                    # Fallback to Steps exercise if no records found
                    rows = self.db_manager.get_rows(
                        "SELECT name FROM exercises WHERE _id = :id",
                        {"id": self.id_steps},
                    )
                    if rows:
                        exercise_name = rows[0][0]
                        # Find and select the exercise in the list view
                        if self._select_exercise_in_chart_list(exercise_name):
                            # Update type list view after selecting exercise
                            self.update_chart_type_listview()

            # Load chart with all time data
            self.set_chart_all_time()

    def _load_default_statistics(self) -> None:
        """Load default statistics on first visit to statistics tab."""
        if not hasattr(self, "_statistics_initialized"):
            self._statistics_initialized = True
            # Initialize statistics exercise combobox
            self.update_statistics_exercise_combobox()

            # Get current exercise from main tab and set it in statistics combobox
            current_exercise = self._get_current_selected_exercise()
            if current_exercise:
                # Block signals to prevent recursive updates
                self.comboBox_records_select_exercise.blockSignals(True)  # noqa: FBT003

                # Find and select the current exercise in statistics combobox
                index = self.comboBox_records_select_exercise.findText(current_exercise)
                if index >= 0:
                    self.comboBox_records_select_exercise.setCurrentIndex(index)

                # Unblock signals
                self.comboBox_records_select_exercise.blockSignals(False)  # noqa: FBT003

            # Automatically refresh statistics on first visit
            self.on_refresh_statistics()

    def _load_exercise_avif(self, exercise_name: str, label_key: str = "main") -> None:
        """Load and display AVIF animation for the given exercise using Pillow with AVIF support.

        Args:

        - `exercise_name` (`str`): Name of the exercise to load AVIF for.
        - `label_key` (`str`): Key identifying which label to update
          (`main`, `charts`, `statistics`). Defaults to `main`.

        """
        if not self.avif_manager:
            return

        # Get the appropriate label widget
        label_widgets = {
            "main": self.label_exercise_avif,
            "charts": self.label_exercise_avif_4,
            "statistics": self.label_exercise_avif_5,
        }

        label_widget = label_widgets.get(label_key)
        if not label_widget:
            logger.info("%s", f"Unknown label key: {label_key}")
            return

        self.avif_manager.load_exercise_avif(exercise_name, label_widget, label_key)

    def _load_initial_avifs(self) -> None:
        """Load AVIF for all labels after complete UI initialization."""
        # Load main exercise AVIF
        current_exercise_name = self._get_current_selected_exercise()
        if isinstance(current_exercise_name, str):
            self._load_exercise_avif(current_exercise_name, "main")
            # Trigger the selection change to update labels
            self.on_exercise_selection_changed_list()

        # Load charts combobox AVIF
        self._update_charts_avif()

        # Statistics AVIF will be loaded when statistics tab is accessed

    def _load_more_process(self) -> None:
        """Append the next page of process records when scrolling to the bottom."""
        if self.show_all_records or self.db_manager is None or self.models["process"] is None:
            return

        def append_rows(rows: list[list]) -> None:
            transformed_data: list[list] = self._transform_process_data(rows, append_state=True)
            proxy = self.models["process"]
            source_model = cast("QStandardItemModel", ultimate_process_source(proxy))
            self._append_process_rows_to_model(source_model, transformed_data)
            if isinstance(self.tableView_process.model(), ProcessDayHeaderProxy):
                apply_process_day_header_spans(self.tableView_process)

        self._process_pagination.load_more(
            load_more_count=self.process_load_more_count,
            fetch_rows=self._fetch_process_rows,
            append_rows=append_rows,
        )
        self._update_fitness_status_bar()

    def _load_process_page(self, *, reset: bool = True) -> None:
        """Load the first page of process records (with optional active filters)."""
        if self.db_manager is None:
            return

        if reset:
            self._reset_process_pagination_state()

        limit: int | None = None if self.show_all_records else self.count_records_to_show
        rows: list[list] = self._fetch_process_rows(limit, 0)
        transformed_data: list[list] = self._transform_process_data(rows, append_state=False)

        sort_proxy = self._create_colored_process_table_model(transformed_data, self.table_config["process"][2])
        self.tableView_process.setModel(sort_proxy)
        # Filters / incompatible sorts: flat list with Date visible.
        if self._process_uses_flat_history():
            self.tableView_process.clearSpans()
            self.models["process"] = sort_proxy
        else:
            day_proxy = install_process_day_headers(self.tableView_process, sort_proxy)
            self.models["process"] = day_proxy
        self._setup_process_table_header()
        set_process_empty_visible(
            self,
            visible=self._process_filter_is_active() and len(rows) == 0,
        )

        self._process_pagination.record_first_page(
            len(rows),
            limit,
            pagination_enabled=not self.show_all_records,
        )
        self._update_fitness_status_bar()

    def _mark_exercises_changed(self) -> None:
        """Mark that exercises data has changed and needs refresh."""
        self._exercises_changed = True
        self._dumbbell_exercise_names_cache = None

    def _mark_workout_item_done(self, item_id: int) -> None:
        """Log a completed workout item into `process` and mark it done."""
        if self.db_manager is None or not self._validate_database_connection():
            return
        item = self.db_manager.get_workout_item_by_id(item_id)
        if item is None or item.is_done:
            return
        date_str = QDate.currentDate().toString("yyyy-MM-dd")
        process_id = self.db_manager.add_process_record_returning_id(
            item.exercise_id,
            item.type_id,
            item.target_value,
            date_str,
        )
        if process_id is None:
            message_box.warning(self, "Error", "Failed to add process record")
            if self._workouts_widget is not None:
                self._workouts_widget.refresh()
            return
        if not self.db_manager.mark_workout_item_done(item_id, process_id):
            message_box.warning(self, "Error", "Failed to mark workout item done")
        self.show_tables()
        self.update_sets_count_today()
        if self._workouts_widget is not None:
            self._workouts_widget.refresh()
            self._workouts_widget.notify_workout_progress()

    def _maybe_prompt_missing_exercise_images(self) -> None:
        """Tell the user how to add exercise images when none were found at startup."""
        if self._is_closing:
            return
        manager = self.avif_manager
        if manager is None or manager.has_any_exercise_avif():
            return

        from harrix_swiss_knife.actions.common.private_data import (  # noqa: PLC0415
            find_importable_fitness_private_data_zip,
        )

        add_hint = (
            "No exercise images were found.\n\n"
            "You can add them by dropping a photo or video onto an exercise "
            "(or in the add/edit exercise dialog)."
        )
        zip_path = find_importable_fitness_private_data_zip(get_project_root())
        if zip_path is None:
            message_box.information(
                self,
                "Exercise Images",
                f"{add_hint}\n\n"
                "You can also import a catalog and images with Transfer private data "
                "from the Development menu.",
            )
            return

        reply = message_box.question(
            self,
            "Exercise Images",
            f"{add_hint}\n\n"
            "A private-data ZIP with exercise images was found. "
            "Import it now with Transfer private data?",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.Yes,
        )
        if reply != QMessageBox.StandardButton.Yes:
            return
        self._import_exercise_images_from_private_data(zip_path)
        if manager.has_any_exercise_avif():
            self.update_all()
            self._load_initial_avifs()

    def _model_for_table_export(self, table_key: str) -> QAbstractItemModel | None:
        """Return the source model used when exporting a named table."""
        if table_key == "statistics":
            return self.tableView_statistics.model()
        model = self.models.get(table_key)
        if table_key == "process" and model is not None:
            return ultimate_process_source(model)
        if isinstance(model, QAbstractProxyModel):
            source = model.sourceModel()
            return source if source is not None else model
        return model

    def _on_chart_exercise_list_double_clicked(self, _index: QModelIndex) -> None:
        """Handle double-click on chart exercise list to open Sets tab.

        Args:

        - `_index` (`QModelIndex`): Index of the double-clicked item.

        """
        sets_tab_index = self.tabWidget.indexOf(self.tab)
        if sets_tab_index >= 0:
            self.tabWidget.setCurrentIndex(sets_tab_index)

    def _on_chart_info_double_clicked(self, _event: QMouseEvent) -> None:
        """Handle double-click on chart info label to copy text to clipboard.

        Args:

        - `_event` (`QMouseEvent`): Mouse event.

        """
        # Get the text from the label
        html_text = self.label_chart_info.text()
        if html_text.strip():  # Only copy if there's actual text
            # Convert HTML to plain text
            doc = QTextDocument()
            doc.setHtml(html_text)
            plain_text = doc.toPlainText()

            # Create clipboard data
            clipboard = QApplication.clipboard()
            clipboard.setText(plain_text)

            # Optional: Show a brief notification (you can remove this if not needed)
            # You could add a toast notification here if you have one

    def _on_exercise_add_job_finished(self) -> None:
        """Drop the active add-exercise job and start the next queued one."""
        if self._exercise_add_busy and self._exercise_add_queue:
            self._exercise_add_queue.pop(0)
        self._exercise_add_busy = False
        if self._is_closing:
            return
        self._update_exercise_add_toast()
        QTimer.singleShot(0, self._pump_exercise_add_queue)

    def _on_exercise_media_save_completed(self, exercise_name: str, _target_path: str) -> None:
        """Refresh previews after background media conversion succeeds."""
        pending_add = self._exercise_add_after_media
        self._exercise_add_after_media = None
        if pending_add is not None:
            name, with_dumbbells = pending_add
            self._refresh_ui_after_exercise_add(name, with_dumbbells=with_dumbbells)
        else:
            self._refresh_exercise_media_ui(exercise_name)
        self._close_exercise_media_toast()
        success_message = self._exercise_media_success_message
        self._exercise_media_success_message = None
        if success_message:
            message_box.information(self, "Media Saved", success_message)
        if pending_add is not None:
            self._on_exercise_add_job_finished()

    def _on_exercise_media_save_failed(self, exercise_name: str, error_message: str) -> None:
        """Show conversion failure after background media save."""
        pending_add = self._exercise_add_after_media
        self._exercise_add_after_media = None
        if pending_add is not None:
            name, with_dumbbells = pending_add
            self._refresh_ui_after_exercise_add(name, with_dumbbells=with_dumbbells)
        self._close_exercise_media_toast()
        self._exercise_media_success_message = None
        message_box.warning(
            self,
            "Media Error",
            f"Failed to save media for '{exercise_name}':\n{error_message}",
        )
        if pending_add is not None:
            self._on_exercise_add_job_finished()

    def _on_exercise_preview_media_dropped(self, paths: list[str], *, table_name: str = "exercises") -> None:
        """Save dropped media for the exercise selected in `table_name`.

        Args:

        - `paths` (`list[str]`): Dropped file paths. The first valid path is used.
        - `table_name` (`str`): Table that provides the selected exercise. Defaults to `exercises`.

        """
        if not paths:
            return
        exercise_name = self._get_selected_exercise_from_table(table_name)
        if not exercise_name:
            message_box.warning(self, "Error", "Select an exercise in the table")
            return
        self._start_exercise_media_save(
            exercise_name,
            paths[0],
            success_message=f"Media saved for '{exercise_name}'",
        )

    def _on_exercise_types_table_double_clicked(self, index: QModelIndex) -> None:
        """Open lightbox on the thumbnail, or the type edit dialog otherwise."""
        if not index.isValid():
            return
        if is_exercise_table_image_column(index.column()):
            name = self._get_selected_exercise_from_table("types")
            self._open_exercise_media_lightbox(name, table_name="types")
            return
        self._open_exercise_type_edit_dialog()

    def _on_exercises_list_double_clicked(self, index: QModelIndex) -> None:
        """Open the exercise media lightbox for the double-clicked list item.

        Args:

        - `index` (`QModelIndex`): Index of the double-clicked item.

        """
        if not index.isValid() or not self.exercises_list_model:
            return

        item = self.exercises_list_model.itemFromIndex(self._exercises_list_source_index(index))
        if not item:
            return

        exercise_name = item.data(Qt.ItemDataRole.UserRole) or item.text()
        if not exercise_name:
            return

        self._open_exercise_media_lightbox(str(exercise_name), list_view=self.listView_exercises)

    def _on_exercises_table_double_clicked(self, index: QModelIndex) -> None:
        """Open lightbox on the thumbnail, or the exercise edit dialog otherwise."""
        if not index.isValid():
            return
        if is_exercise_table_image_column(index.column()):
            name = self._get_selected_exercise_from_table("exercises")
            self._open_exercise_media_lightbox(name, table_name="exercises")
            return
        self._open_exercise_edit_dialog()

    def _on_filter_exercise_changed(self, *_args: object) -> None:
        """Refresh type options and apply the process filter when exercise changes."""
        self.update_filter_type_combobox(apply_type_default=True)
        self.apply_filter()

    def _on_min_thumbnails_rebuilt(self, result: object) -> None:
        """Refresh table and list icons after background min thumbnail generation."""
        if not isinstance(result, RebuildMinThumbnailResult) or not result.rebuilt:
            return
        for name in result.rebuilt:
            self._drop_exercise_icon_cache(name)
            self._update_table_exercise_icons(name)
            self._update_list_view_exercise_icon(name)
            if self._workouts_widget is not None:
                self._workouts_widget.update_exercise_icon(name, self._get_exercise_icon(name))

    def _on_process_header_sort_clicked(self, _section: int) -> None:
        """Reload process history when sort mode flips between grouped and flat."""
        want_flat = self._process_uses_flat_history()
        is_flat = not isinstance(self.tableView_process.model(), ProcessDayHeaderProxy)
        if want_flat != is_flat:
            self._load_process_page(reset=True)

    def _on_process_scroll(self, value: int) -> None:
        """Trigger loading more process rows when scrolled near the bottom."""
        scrollbar = self.tableView_process.verticalScrollBar()
        on_scroll_load_more(value, scrollbar.maximum(), self._load_more_process)

    def _on_static_thumbnails_rebuilt(self, result: object) -> None:
        """Clear dialog preview cache after background static preview generation."""
        if not isinstance(result, RebuildStaticThumbnailResult) or not result.rebuilt:
            return
        for name in result.rebuilt:
            self._exercise_avif_preview_cache = {
                key: value for key, value in self._exercise_avif_preview_cache.items() if key[0] != name
            }

    def _on_use_date_filter_toggled(self, *_args: object) -> None:
        """Toggle date edit widgets and refresh the process table filter."""
        self._update_date_filter_controls_enabled()
        self.apply_filter()

    def _on_weight_chart_type_changed(self) -> None:
        """Refresh the weight chart when its Chart radio changes."""
        sender = self.sender()
        if isinstance(sender, QRadioButton) and not sender.isChecked():
            return
        self._sync_weight_chart_toolbar_mode()
        self.update_weight_chart()

    def _on_workout_add_exercise_requested(self, workout_id: int) -> None:
        """Add one or more catalog exercises to the selected workout."""
        if self.db_manager is None or not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return
        selected = self._open_select_exercise_dialog(multi_select=True)
        if not selected:
            return
        failed = [name for name in selected if not self._add_catalog_exercise_to_workout(workout_id, name)]
        if self._workouts_widget is not None:
            self._workouts_widget.refresh()
        if failed:
            message_box.warning(self, "Error", "Failed to add: " + ", ".join(failed))

    def _on_workout_empty_requested(self) -> None:
        """Create a workout with no exercises so the user can add them manually."""
        if self.db_manager is None or not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return
        default_name = f"Workout {QDate.currentDate().toString('yyyy-MM-dd')}"
        name, accepted = QInputDialog.getText(self, "Empty workout", "Workout name:", text=default_name)
        if not accepted:
            return
        name = name.strip()
        if not name:
            message_box.warning(self, "Error", "Enter workout name")
            return
        gender = get_apps_fitness_workout_gender(self._app_config) or "male"
        duration_min = self._initial_workout_duration_min()
        workout_id = self.db_manager.save_workout(
            name,
            gender,
            duration_min,
            [],
            created_date=QDate.currentDate().toString("yyyy-MM-dd"),
        )
        if workout_id is None:
            message_box.warning(self, "Error", "Failed to create empty workout")
            return
        if self._workouts_widget is not None:
            self._workouts_widget.refresh()
            self._workouts_widget.select_workout_by_id(workout_id)

    def _on_workout_generate_requested(self) -> None:
        """Ask for gender (once) and duration, then generate a workout with BotHub."""
        if self.db_manager is None or not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return
        stored_gender = get_apps_fitness_workout_gender(self._app_config)
        dialog = WorkoutGenerateDialog(
            self,
            show_gender=stored_gender is None,
            initial_gender=stored_gender,
            initial_duration_min=self._initial_workout_duration_min(),
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        gender = dialog.gender()
        if stored_gender is None:
            try:
                set_apps_fitness_workout_gender(gender, config=self._app_config)
            except (OSError, TypeError, ValueError) as exc:
                logger.warning("Could not save fitness workout gender to config: %s", exc)
        duration_min = dialog.duration_min()
        try:
            set_apps_fitness_workout_duration_min(duration_min, config=self._app_config)
        except (OSError, TypeError, ValueError) as exc:
            logger.warning("Could not save fitness workout duration to config: %s", exc)
        preferences = dialog.preferences()
        try:
            prompt_text = build_prompt(
                self._app_config,
                "fitness_workout_generate",
                self._workout_prompt_replacements(gender, duration_min, preferences),
            )
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        def on_success(response_text: str) -> None:
            self._open_workout_preview_and_save(response_text, gender, duration_min, preferences)

        run_bothub_request(
            self,
            self._app_config,
            prompt_text,
            on_success,
            is_busy=lambda: self._bothub_state.worker is not None,
            state=self._bothub_state,
            toast_message="Generating workout…",
        )

    def _on_workout_item_done(self, item_id: int, *, checked: bool) -> None:
        """Log or undo a workout item in `process` when Done is toggled."""
        if checked:
            self._mark_workout_item_done(item_id)
        else:
            self._unmark_workout_item_done(item_id)

    def _on_workout_session_started(self, item_id: int) -> None:
        """Open the lightbox for the next workout exercise while a session is active."""
        if self._workouts_widget is None or not self._workouts_widget.is_workout_session_active():
            return
        self._open_workout_item_lightbox(item_id)

    def _open_exercise_chart_tab(self, exercise_name: str) -> None:
        """Switch to the Exercise Chart tab and select `exercise_name`.

        Args:

        - `exercise_name` (`str`): Exercise to show on the Charts tab.

        """
        name = exercise_name.strip()
        if not name:
            return

        chart_tab_index = self.tabWidget.indexOf(self.tab_charts)
        if chart_tab_index < 0:
            return

        self.tabWidget.setCurrentIndex(chart_tab_index)
        self.update_chart_comboboxes()
        if self._select_exercise_in_chart_list(name):
            self.update_chart_type_listview()
            self._update_chart_based_on_radio_button()

    @requires_database()
    def _open_exercise_edit_dialog(self) -> None:
        """Edit the selected exercise via modal dialog."""
        if self.db_manager is None:
            return
        record_id = self._get_selected_row_id("exercises")
        if record_id is None:
            message_box.warning(self, "Error", "Select an exercise to edit")
            return

        model = self.models.get("exercises")
        index = self.tableView_exercises.currentIndex()
        if model is None or not index.isValid():
            message_box.warning(self, "Error", "Select an exercise to edit")
            return

        row = index.row()
        old_name = parse_exercise_display_name(model.data(model.index(row, _EXERCISE_TABLE_NAME_COLUMN)) or "")
        unit = str(model.data(model.index(row, 2)) or "")
        is_type_required = str(model.data(model.index(row, 3)) or "0") == "1"
        try:
            calories = float(model.data(model.index(row, 4)) or 0.0)
        except (TypeError, ValueError):
            calories = 0.0
        name_local = str(model.data(model.index(row, 5)) or "")

        dialog = self._create_exercise_add_dialog(
            initial={
                "name": old_name,
                "unit": unit,
                "is_type_required": is_type_required,
                "calories_per_unit": calories,
                "name_local": name_local,
            },
            exclude_id=record_id,
        )
        if dialog.exec() != dialog.DialogCode.Accepted:
            return
        result = dialog.get_result()
        if result is None:
            return
        (
            new_name,
            new_unit,
            new_type_required,
            new_calories,
            new_name_local,
            _new_favorite,
            media_path,
            _with_dumbbells,
        ) = result

        if self._show_duplicate_exercise_if_needed(new_name, new_name_local, exclude_id=record_id):
            return

        try:
            if not self.db_manager.update_exercise(
                record_id,
                new_name,
                new_unit,
                is_type_required=new_type_required,
                calories_per_unit=new_calories,
                name_local=new_name_local,
            ):
                message_box.warning(self, "Database Error", "Failed to save exercise")
                return
        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to save exercise: {e}")
            return

        self._rename_exercise_media(old_name, new_name)

        self._mark_exercises_changed()
        self.update_all()
        if media_path:
            self._start_exercise_media_save(
                new_name,
                media_path,
                success_message=f"Media saved for '{new_name}'",
            )

    def _open_exercise_media_lightbox(
        self,
        exercise_name: str | None = None,
        *,
        list_view: QListView | None = None,
        table_name: str | None = None,
    ) -> None:
        """Open the exercise AVIF in a lightbox that covers the app window."""
        self._hide_exercise_list_hover_preview()
        name = (exercise_name or "").strip() or self._resolve_selected_exercise_for_lightbox() or ""
        if not name:
            message_box.warning(self, "Error", "Select an exercise")
            return
        if not self.avif_manager:
            message_box.warning(self, "Error", "AVIF manager is not initialized")
            return
        if self._get_exercise_avif_path(name) is None:
            message_box.warning(self, "Error", f"No media file found for '{name}'")
            return

        source_names = (
            self._exercise_names_from_table(table_name)
            if table_name
            else self._exercise_names_from_item_model(self._lightbox_source_model(list_view))
        )
        names = [item for item in source_names if self._get_exercise_avif_path(item)]
        if name not in names:
            names = [name]
        self._exec_fitness_lightbox(names, current_index=names.index(name))

    @requires_database()
    def _open_exercise_type_edit_dialog(self) -> None:
        """Edit the selected exercise type via modal dialog."""
        if self.db_manager is None:
            return
        record_id = self._get_selected_row_id("types")
        if record_id is None:
            message_box.warning(self, "Error", "Select an exercise type to edit")
            return

        model = self.models.get("types")
        index = self.tableView_exercise_types.currentIndex()
        if model is None or not index.isValid():
            message_box.warning(self, "Error", "Select an exercise type to edit")
            return

        row = index.row()
        exercise_name = parse_exercise_display_name(model.data(model.index(row, _EXERCISE_TABLE_NAME_COLUMN)) or "")
        type_name = str(model.data(model.index(row, 2)) or "").strip()
        try:
            calories_modifier = float(model.data(model.index(row, 3)) or 1.0)
        except (TypeError, ValueError):
            calories_modifier = 1.0
        name_local = str(model.data(model.index(row, 4)) or "")

        exercises = self.db_manager.get_exercises_by_frequency(self.exercises_frequency_window)
        if exercise_name and exercise_name not in exercises:
            exercises = [exercise_name, *exercises]

        dialog = ExerciseTypeAddDialog(
            self,
            exercises=exercises,
            selected_exercise=exercise_name,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
            initial={
                "exercise_name": exercise_name,
                "type_name": type_name,
                "calories_modifier": calories_modifier,
                "name_local": name_local,
            },
        )
        if dialog.exec() != dialog.DialogCode.Accepted:
            return
        result = dialog.get_result()
        if result is None:
            return
        new_exercise, new_type_name, new_modifier, new_name_local = result
        ex_id = self.db_manager.get_id("exercises", "name", new_exercise)
        if ex_id is None:
            message_box.warning(self, "Error", f"Exercise '{new_exercise}' not found")
            return

        if self.db_manager.exercise_type_name_exists(ex_id, new_type_name, exclude_id=record_id):
            message_box.warning(
                self,
                "Error",
                f"Exercise type '{new_type_name}' already exists for '{new_exercise}'",
            )
            return

        try:
            if not self.db_manager.update_exercise_type(
                record_id,
                ex_id,
                new_type_name,
                new_modifier,
                name_local=new_name_local,
            ):
                message_box.warning(self, "Database Error", "Failed to save exercise type")
                return
        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to save exercise type: {e}")
            return

        self._mark_exercises_changed()
        self.update_all()

    def _open_select_exercise_dialog(self, *, multi_select: bool = False) -> list[str]:
        """Open the same Select Exercise dialog as `pushButton_select_exercise`."""
        if not self._validate_database_connection() or self.db_manager is None:
            message_box.warning(self, "Database Error", "Database connection is not available.")
            return []

        title = "Select Exercises" if multi_select else "Select Exercise"
        load_error: str | None = None
        exercises: list[str] = []
        dialog: ExerciseSelectionDialog | None = None
        with app_loading_toast_scope(title):
            try:
                exercises = self.db_manager.get_exercises_by_frequency(500)
            except Exception as exc:
                load_error = f"Failed to load exercises: {exc}"
            else:
                if exercises and self._ensure_static_thumbnails_for_select_exercise():
                    label_height = self.label_exercise_avif.height()
                    preview_edge = max(0, label_height)
                    preview_edge = max(min(preview_edge, 512), 160)
                    preview_size = QSize(preview_edge, preview_edge)
                    current_selection = None if multi_select else self._get_current_selected_exercise()
                    dumbbell_names = self._cached_dumbbell_exercise_names()
                    dialog = ExerciseSelectionDialog(
                        self,
                        exercises=exercises,
                        pixmap_provider=lambda name: self._get_exercise_avif_preview_pixmap(name, preview_size),
                        preview_size=preview_size,
                        current_selection=current_selection,
                        avif_manager=self.avif_manager,
                        name_locals=self.db_manager.get_exercise_name_local_map(),
                        display_names={
                            name: format_favorite_exercise_label(
                                name,
                                favorite=False,
                                dumbbell=name in dumbbell_names,
                            )
                            for name in exercises
                        },
                        multi_select=multi_select,
                    )
                    dialog_width = max(int(self.width() * 0.95), preview_size.width())
                    dialog_height = max(int(self.height() * 0.95), preview_size.height())
                    dialog.resize(dialog_width, dialog_height)
                    dialog.setMinimumSize(preview_size)

        if load_error:
            message_box.warning(self, "Database Error", load_error)
            return []
        if not exercises:
            message_box.information(self, "No Exercises", "No exercises are available to select.")
            return []
        if dialog is None:
            return []
        if dialog.exec() == QDialog.DialogCode.Accepted:
            return list(dialog.selected_exercises)
        return []

    def _open_sets_preview_dialog(self, initial_text: str) -> None:
        """Show the TSV preview dialog and save accepted set rows."""
        dialog = TextInputDialog(
            self,
            title="Add sets",
            description=(
                "Review and edit set rows before saving. One set per line: "
                "Exercise, Type, Value (tab-separated). Type may be empty. "
                "Exercise names must match the catalog."
            ),
            placeholder="Pull-up\t\t12\nSquat\t\t20\n",
            show_date=True,
            default_date=QDate.currentDate(),
            initial_text=initial_text,
            focus_text_on_show=False,
            min_width=800,
            min_height=480,
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        text = dialog.get_text()
        date_str = dialog.get_date()
        if not text or not date_str:
            return
        self._process_set_items(parse_sets_tsv(text), date_str)

    def _open_workout_item_lightbox(self, item_id: int) -> None:
        """Open the Fitness lightbox for a workout row and its siblings."""
        self._hide_exercise_list_hover_preview()
        if self.db_manager is None or not self._validate_database_connection():
            return
        if self.avif_manager is None:
            message_box.warning(self, "Error", "AVIF manager is not initialized")
            return
        item = self.db_manager.get_workout_item_by_id(item_id)
        if item is None:
            message_box.warning(self, "Error", "Workout item not found")
            return
        workout = self.db_manager.get_workout_by_id(item.workout_id)
        items = self.db_manager.get_workout_items(item.workout_id)
        names = [row.exercise_name for row in items if row.exercise_name]
        if not names:
            message_box.warning(self, "Error", "Select an exercise")
            return
        current_index = next((index for index, row in enumerate(items) if row.id == item_id), 0)
        session_active = self._workouts_widget is not None and self._workouts_widget.is_workout_session_active()
        timer_state = None
        if session_active and self._workouts_widget is not None:
            timer_state = self._workouts_widget.pop_exercise_timer_state(item_id)
        auto_start_prepare = session_active and timer_state is None
        self._exec_fitness_lightbox(
            names,
            current_index=current_index,
            workout_items=items,
            workout_duration_min=workout.duration_min if workout is not None else None,
            auto_start_prepare=auto_start_prepare,
            initial_timer_state=timer_state,
        )

    def _open_workout_preview_and_save(
        self,
        response_text: str,
        gender: str,
        duration_min: int,
        preferences: WorkoutGeneratePreferences,
    ) -> None:
        """Show generated workout TSV and save when the user confirms."""
        if self.db_manager is None:
            return
        parsed = parse_workout_tsv(response_text)
        base_title = parsed.title or f"Workout {QDate.currentDate().toString('yyyy-MM-dd')}"
        default_title = apply_workout_preferences_to_title(base_title, preferences)
        preview = WorkoutPreviewDialog(default_title, parsed.rows, self)
        if preview.exec() != QDialog.DialogCode.Accepted:
            return
        title = preview.title_text() or default_title
        rows = preview.rows()
        if not rows:
            message_box.warning(self, "Error", "Workout has no exercises")
            return
        catalog = build_exercise_catalog(
            self.db_manager.get_all_exercises(),
            self.db_manager.get_all_exercise_types(),
        )
        exercise_ids: dict[str, int] = {}
        for row in self.db_manager.get_all_exercises():
            if row and row[0] is not None and row[1]:
                exercise_ids[str(row[1])] = int(row[0])
        type_ids: dict[tuple[str, str], int] = {}
        type_name_index = 2
        for row in self.db_manager.get_all_exercise_types():
            if len(row) > type_name_index and row[0] is not None and row[1] and row[2]:
                type_ids[(str(row[1]), str(row[2]))] = int(row[0])
        drafts: list[database_manager.WorkoutItemInput] = []
        errors: list[str] = []
        for row in rows:
            draft, error = resolve_workout_item(row, catalog, exercise_ids, type_ids)
            if error or draft is None:
                errors.append(error or "Unknown error")
                continue
            drafts.append(
                database_manager.WorkoutItemInput(
                    exercise_id=draft.exercise_id,
                    type_id=draft.type_id,
                    exercise_name=draft.exercise_name,
                    type_name=draft.type_name,
                    target_value=draft.target_value,
                )
            )
        if errors:
            message_box.warning(self, "Error", "Could not save some exercises:\n" + "\n".join(errors[:8]))
        if not drafts:
            return
        workout_id = self.db_manager.save_workout(
            title,
            gender,
            duration_min,
            drafts,
            created_date=QDate.currentDate().toString("yyyy-MM-dd"),
        )
        if workout_id is None:
            message_box.warning(self, "Error", "Failed to save workout")
            return
        if self._workouts_widget is not None:
            self._workouts_widget.refresh()
            self._workouts_widget.select_workout_by_id(workout_id)
        message_box.information(self, "Saved", f"Workout '{title}' saved")

    def _persist_fitness_lightbox_timer(self, dialog: FitnessExerciseLightboxDialog) -> None:
        """Save the exercise stopwatch when a session lightbox closes mid-exercise."""
        if self._workouts_widget is None or not self._workouts_widget.is_workout_session_active():
            return
        item_id, state = dialog.captured_timer_state()
        if item_id is None or state is None:
            self._workouts_widget.clear_exercise_timer_state()
            return
        if self.db_manager is not None:
            item = self.db_manager.get_workout_item_by_id(item_id)
            if item is None or item.is_done:
                self._workouts_widget.clear_exercise_timer_state()
                return
        countdown_seconds, limit_seconds, stop_at_limit = dialog.exercise_timer_config()
        self._workouts_widget.save_exercise_timer_state(
            item_id,
            state,
            countdown_seconds=countdown_seconds,
            limit_seconds=limit_seconds,
            stop_at_limit=stop_at_limit,
        )

    def _populate_exercises_catalog_tables(self) -> None:
        """Rebuild Exercises and Types tables from the database."""
        if self.db_manager is None:
            return
        exercises_data = self.db_manager.get_all_exercises()
        exercises_transformed_data = []
        dumbbell_names = self._cached_dumbbell_exercise_names()

        for band_index, row in enumerate(exercises_data):
            exercise_name = str(row[1] or "")
            transformed_row = [
                self._exercise_icon_or_defer(exercise_name),
                format_favorite_exercise_label(
                    exercise_name,
                    favorite=False,
                    dumbbell=exercise_name in dumbbell_names,
                ),
                row[2],
                str(row[3]),
                f"{row[4]:.1f}",
                row[5] or "",
                row[0],
                day_band_color(band_index % 2),
            ]
            exercises_transformed_data.append(transformed_row)

        self.models["exercises"] = self._create_colored_table_model(
            exercises_transformed_data, self.table_config["exercises"][2]
        )
        self.tableView_exercises.setModel(self.models["exercises"])
        self.tableView_exercises.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        self._apply_exercise_image_table_stretch_layout(
            self.tableView_exercises,
            {
                1: 200,
                2: 120,
                _EXERCISE_TABLE_TYPE_REQUIRED_COLUMN: 100,
                4: 120,
            },
        )
        apply_stored_table_header_sort(self.tableView_exercises)
        self._reload_types_table(dumbbell_names=dumbbell_names)
        self._update_exercises_catalog_count_labels()
        if self._exercise_icons_defer_decode:
            prioritize_deferred_exercise_icons(
                self._exercise_icons_defer_decode,
                self._exercise_names_from_item_model(self.exercises_list_model)[:_ICON_DECODE_LIST_PRIORITY],
            )
            QTimer.singleShot(0, self._decode_next_deferred_exercise_icon)

    def _process_filter_is_active(self) -> bool:
        """Return whether any process history filter/search is currently applied."""
        if process_history_search_text(self):
            return True
        if selected_process_filter_value(self.comboBox_filter_exercise.currentText()):
            return True
        if selected_process_filter_value(self.comboBox_filter_type.currentText()):
            return True
        return self.checkBox_use_date_filter.isChecked()

    @requires_database()
    def _process_set_items(self, rows: list[ParsedSetRow], date_str: str) -> None:
        """Insert parsed set rows for `date_str` and refresh the UI."""
        if self.db_manager is None:
            return
        if not rows:
            message_box.information(self, "No Sets", "No valid set rows found.")
            return

        catalog = build_exercise_catalog(
            self.db_manager.get_all_exercises(),
            self.db_manager.get_all_exercise_types(),
        )
        success_count = 0
        last_exercise = ""
        last_type = ""
        errors: list[str] = []

        for row in rows:
            error = self._insert_parsed_set_row(row, date_str, catalog)
            if error:
                errors.append(error)
                continue
            success_count += 1
            entry = match_exercise(row.exercise, catalog)
            if entry is not None:
                last_exercise = entry.name
                last_type = match_type(row.type_name, entry) or ""

        if success_count > 0:
            self.show_tables()
            self._update_comboboxes(
                selected_exercise=last_exercise or None,
                selected_type=last_type or None,
            )
            self.update_filter_comboboxes()
            self.update_sets_count_today()
            self.on_exercise_selection_changed_list()

        if errors:
            max_errors = 10
            error_text = f"Added {success_count} set(s).\n\nErrors:\n" + "\n".join(errors[:max_errors])
            if len(errors) > max_errors:
                error_text += f"\n... and {len(errors) - max_errors} more errors"
            message_box.warning(self, "Results", error_text)
        elif success_count > 0:
            toast = toast_notification.ToastNotification(
                f"Successfully added {success_count} set(s).",
                duration=2000,
                parent=self,
            )
            toast.present()

    def _process_sort_requires_flat(self) -> bool:
        """Return `True` when header sort is incompatible with date day/month grouping."""
        from harrix_swiss_knife.apps.common.table_models import (  # noqa: PLC0415
            get_stored_table_header_sort,
        )

        stored = get_stored_table_header_sort(self.tableView_process)
        if stored is None:
            return False
        section, _order = stored
        # Default SQL order and Date column keep consecutive date runs.
        return section != PROCESS_COL_DATE

    def _process_table_available_width(self) -> int:
        """Return a usable process-table width, including while the window is hidden."""
        viewport_width = self.tableView_process.viewport().width()
        if viewport_width > 0:
            return viewport_width
        table_width = self.tableView_process.width()
        if table_width > 0:
            return table_width
        if hasattr(self, "splitter"):
            sizes = self.splitter.sizes()
            process_pane = 2
            if len(sizes) > process_pane and sizes[process_pane] > 0:
                return sizes[process_pane]
        return max(self.width() // 2, 0)

    def _process_uses_flat_history(self) -> bool:
        """Return `True` for flat history (Date column) instead of day/month grouping."""
        return self._process_filter_is_active() or self._process_sort_requires_flat()

    def _pump_exercise_add_queue(self) -> None:
        """Start the next queued add when AI, media, and the previous job are idle."""
        if self._is_closing or self._exercise_add_busy or not self._exercise_add_queue:
            return
        if self._exercise_add_deferred_media is not None:
            return
        worker = self._exercise_media_worker
        if worker is not None and worker.isRunning():
            return
        job = self._exercise_add_queue[0]
        if job.auto_fill:
            if self._bothub_state.worker is not None:
                QTimer.singleShot(250, self._pump_exercise_add_queue)
                return
            self._exercise_add_busy = True
            self._update_exercise_add_toast()
            if self._start_add_exercise_auto_fill(job):
                return
            if self._exercise_add_busy:
                self._on_exercise_add_job_finished()
            return
        self._exercise_add_busy = True
        self._update_exercise_add_toast()
        self._commit_new_exercise(
            job.name,
            job.unit,
            is_type_required=job.is_type_required,
            calories_per_unit=job.calories_per_unit,
            name_local=job.name_local,
            is_favorite=job.is_favorite,
            media_path=job.media_path,
            with_dumbbells=job.with_dumbbells,
        )

    def _queued_exercise_add_jobs(self, *, exclude_active: bool = False) -> list[PendingExerciseAdd]:
        """Return queued add jobs, optionally skipping the one being committed."""
        jobs = list(self._exercise_add_queue)
        if exclude_active and self._exercise_add_busy and jobs:
            return jobs[1:]
        return jobs

    def _refresh_exercise_media_ui(self, exercise_name: str) -> None:
        """Reload labels/icons after AVIF for `exercise_name` changed."""
        if not self.avif_manager:
            return
        self._drop_exercise_icon_cache(exercise_name)
        for label_key in ("main", "charts", "statistics"):
            if self.avif_manager.get_current_exercise(label_key) == exercise_name:
                self._load_exercise_avif(exercise_name, label_key)
        self._update_list_view_exercise_icon(exercise_name)
        self._update_table_exercise_icons(exercise_name)

    def _refresh_exercises_catalog(self) -> None:
        """Refresh catalog tables after explicit user action."""
        self._exercises_catalog_loaded = True
        self.update_all()

    def _refresh_ui_after_exercise_add(self, exercise: str, *, with_dumbbells: bool) -> None:
        """Show the new exercise immediately, then defer a full catalog refresh."""
        del with_dumbbells
        self._append_exercise_to_catalog_views(exercise)
        self._exercise_catalog_refresh_focus = exercise
        self._schedule_exercise_catalog_refresh()

    def _reload_types_table(
        self,
        *,
        dumbbell_names: set[str] | None = None,
        defer_icons: bool = False,
    ) -> None:
        """Rebuild the exercise types table from the database."""
        if self.db_manager is None:
            return
        names = dumbbell_names if dumbbell_names is not None else self._cached_dumbbell_exercise_names()
        types_data = self.db_manager.get_all_exercise_types()
        types_transformed_data = []
        for band_index, row in enumerate(types_data):
            exercise_name = str(row[1] or "")
            if defer_icons and exercise_name:
                enqueue_deferred_exercise_icon(self._exercise_icons_defer_decode, exercise_name)
            types_transformed_data.append(
                [
                    QIcon() if defer_icons else self._exercise_icon_or_defer(exercise_name),
                    format_favorite_exercise_label(
                        exercise_name,
                        favorite=False,
                        dumbbell=exercise_name in names,
                    ),
                    row[2],
                    f"{float(row[3] or 0):.1f}",
                    row[4] or "",
                    row[0],
                    day_band_color(band_index % 2),
                ]
            )
        self.models["types"] = self._create_colored_table_model(types_transformed_data, self.table_config["types"][2])
        self.tableView_exercise_types.setModel(self.models["types"])
        self.tableView_exercise_types.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        self._apply_exercise_image_table_stretch_layout(
            self.tableView_exercise_types,
            {
                1: 200,
                2: 150,
                3: 120,
            },
        )
        apply_stored_table_header_sort(self.tableView_exercise_types)
        self._connect_table_auto_save_signal("types")
        self._update_exercises_catalog_count_labels()

    def _rename_exercise_media(self, old_name: str, new_name: str) -> None:
        """Rename the exercise AVIF when the English name changes."""
        previous = old_name.strip()
        updated = new_name.strip()
        if not previous or previous == updated or self.avif_manager is None:
            return
        self.avif_manager.rename_exercise_avif(previous, updated)
        self._drop_exercise_icon_cache(previous)
        self._refresh_exercise_media_ui(updated)

    def _render_weight_compare_chart(
        self,
        series_list: list[list[tuple[int, float]]],
        labels: list[str],
        colors: list[str],
        max_days: int,
        *,
        title: str,
    ) -> None:
        """Draw day-of-month weight comparison lines (raw kg, not cumulative)."""
        self._clear_layout(self.verticalLayout_weight_chart_content)
        if all(len(series) == 0 for series in series_list):
            self._show_no_data_label(
                self.verticalLayout_weight_chart_content,
                "No weight data found for the selected period",
            )
            return
        fig = themed_figure(figsize=(12, 6), dpi=100)
        canvas = create_chart_canvas(fig)
        ax = fig.add_subplot(111)
        for index in range(len(series_list) - 1, -1, -1):
            series = series_list[index]
            if not series:
                continue
            xs = [point[0] for point in series]
            ys = [point[1] for point in series]
            linewidth = CHART_LINEWIDTH_EMPHASIS if index == 0 else CHART_LINEWIDTH
            ax.plot(
                xs,
                ys,
                color=colors[index],
                linewidth=linewidth,
                linestyle="-" if index == 0 else "--",
                marker="o",
                markersize=CHART_MARKERSIZE,
                label=labels[index],
            )
        ax.set_title(title, fontsize=CHART_TITLE_FONTSIZE)
        ax.set_xlabel("Day of Month")
        ax.set_ylabel("Weight (kg)")
        ax.set_xlim(1, max(max_days, 1))
        ax.legend(fontsize=CHART_LEGEND_FONTSIZE, loc="best")
        style_axes(ax)
        finish_chart_layout(fig)
        self.verticalLayout_weight_chart_content.addWidget(canvas, stretch=1)

    def _reset_process_pagination_state(self) -> None:
        """Reset pagination counters and color map for process table."""
        self._process_pagination.reset()
        self._process_date_color_map = {}

    def _resolve_exercise_images_dir(self) -> Path | None:
        """Return the `fitness_img` directory next to the fitness database."""
        if self.avif_manager is not None:
            return Path(self.avif_manager.avif_dir)
        db_path = self._resolve_database_path()
        if db_path is None:
            return None
        return db_path.parent / "fitness_img"

    def _resolve_selected_exercise_for_lightbox(self) -> str | None:
        """Return the exercise selected on the current tab, if any."""
        return self._get_current_selected_exercise()

    def _resolve_statistics_avif_exercise(self) -> str | None:
        """Return the exercise currently shown on `label_exercise_avif_5`."""
        if self.avif_manager is not None:
            current = self.avif_manager.get_current_exercise("statistics")
            if current:
                return current
        selected = self.comboBox_records_select_exercise.currentText().strip()
        return selected or None

    def _reveal_exercise_media_in_explorer(self, exercise_name: str) -> None:
        """Open File Explorer with the exercise AVIF selected."""
        if not exercise_name:
            message_box.warning(self, "Error", "Select a record with an exercise name")
            return
        if not self.avif_manager:
            message_box.warning(self, "Error", "AVIF manager is not initialized")
            return
        avif_path = self.avif_manager.get_exercise_avif_path(exercise_name)
        if avif_path is None:
            message_box.warning(self, "Error", f"No media file found for '{exercise_name}'")
            return
        try:
            reveal_in_file_explorer(avif_path)
        except (FileNotFoundError, OSError) as error:
            message_box.warning(self, "Error", f"Could not open File Explorer:\n{error}")

    def _run_fitness_add_by_voice(self, *, large_ui: bool = False) -> None:
        """Record speech, transcribe via BotHub, then parse sets into TSV."""
        if not self._validate_database_connection():
            message_box.warning(self, "Error", "Database connection not available")
            return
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
            self._send_sets_to_ai(transcribed_text, prompt_key="fitness_voice_sets_to_tsv")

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

    def _save_fitness_lightbox_set(self, payload: FitnessLightboxConfirm) -> bool:
        """Log the lightbox set into `process` and mark a workout item done."""
        if self.db_manager is None or not self._validate_database_connection():
            return False
        exercise = payload.exercise_name.strip()
        if not exercise:
            message_box.warning(self, "Error", "Select an exercise")
            return False
        ex_id = self.db_manager.get_id("exercises", "name", exercise)
        if ex_id is None:
            message_box.warning(self, "Error", f"Exercise '{exercise}' not found in database")
            return False
        type_name = payload.type_name.strip()
        if self.db_manager.is_exercise_type_required(ex_id) and not type_name:
            message_box.warning(
                self,
                "Error",
                f"Exercise type is required for '{exercise}'. Please select a type.",
            )
            return False
        if type_name:
            type_rows = self.db_manager.get_rows(
                "SELECT _id FROM types WHERE type = :name AND _id_exercises = :ex_id",
                {"name": type_name, "ex_id": ex_id},
            )
            type_id = type_rows[0][0] if type_rows else -1
        else:
            type_id = -1
        date_str = QDate.currentDate().toString("yyyy-MM-dd")
        try:
            current_value = float(payload.value)
        except (TypeError, ValueError):
            current_value = 0.0
        record_info = self._check_for_new_records(ex_id, type_id, current_value, type_name)
        process_id = self.db_manager.add_process_record_returning_id(ex_id, type_id, payload.value, date_str)
        if process_id is None:
            message_box.warning(self, "Error", "Failed to add process record")
            return False
        if record_info:
            self._show_record_congratulations(exercise, record_info)
        if payload.workout_item_id is not None:
            item = self.db_manager.get_workout_item_by_id(payload.workout_item_id)
            if (
                item is not None
                and not item.is_done
                and not self.db_manager.mark_workout_item_done(payload.workout_item_id, process_id)
            ):
                message_box.warning(self, "Error", "Failed to mark workout item done")
        self.show_tables()
        self.update_sets_count_today()
        if self._workouts_widget is not None:
            self._workouts_widget.refresh()
            self._workouts_widget.notify_workout_progress()
        return True

    def _schedule_chart_update(self, delay_ms: int = 50) -> None:
        """Schedule a chart update with the specified delay.

        Args:

        - `delay_ms` (`int`): Delay in milliseconds before updating the chart. Defaults to `50`.

        """
        # Ensure timer exists (defensive programming)
        if not hasattr(self, "_chart_update_timer") or self._chart_update_timer is None:
            self._chart_update_timer = QTimer(self)
            self._chart_update_timer.setSingleShot(True)
            self._chart_update_timer.timeout.connect(self._update_chart_based_on_radio_button)

        self._chart_update_timer.start(delay_ms)

    def _schedule_exercise_catalog_refresh(self) -> None:
        """Debounce `update_all` until the add queue is idle."""
        if self._is_closing:
            return
        delay_ms = 800 if self._exercise_add_queue or self._exercise_add_busy else 250
        self._exercise_catalog_refresh_timer.start(delay_ms)

    def _schedule_process_search_filter(self, *_args: object) -> None:
        """Debounce history search so typing does not reload on every key."""
        self._update_clear_filter_button_visibility()
        sync_process_filter_button(self)
        self._process_search_timer.start()

    def _scroll_table_to_exercise(self, table_name: str, exercise_name: str) -> bool:
        """Select and scroll to the first row for `exercise_name` in `table_name`."""
        if table_name not in self.table_config or not exercise_name:
            return False
        table_view = self.table_config[table_name][0]
        model = self.models.get(table_name)
        if model is None:
            return False
        name_column = self._table_exercise_name_column(table_name)
        focus_column = exercise_table_focus_column(table_name)
        for row in range(model.rowCount()):
            name_index = model.index(row, name_column)
            name = parse_exercise_display_name(str(model.data(name_index) or ""))
            if name != exercise_name:
                continue
            index = model.index(row, focus_column)
            table_view.setCurrentIndex(index)
            table_view.scrollTo(index, QAbstractItemView.ScrollHint.PositionAtCenter)
            return True
        return False

    def _scroll_types_table_to_exercise(self, exercise_name: str) -> None:
        """Select and scroll to the first types-table row for `exercise_name`."""
        self._scroll_table_to_exercise("types", exercise_name)

    def _select_exercise_in_chart_list(self, exercise_name: str) -> bool:
        """Select an exercise in the chart exercise list view by name.

        Args:

        - `exercise_name` (`str`): Name of the exercise to select.

        Returns:

        - `bool`: Whether the selection was changed.

        """
        if not exercise_name:
            return False

        model = self.listView_chart_exercise.model()
        if not model:
            return False

        target_name = exercise_name.strip()

        # Find the item with the matching exercise name
        for row in range(model.rowCount()):
            index = model.index(row, 0)
            original_name = model.data(index, Qt.UserRole)
            display_name = model.data(index, Qt.ItemDataRole.DisplayRole)

            if original_name == target_name or (original_name is None and display_name == target_name):
                selection_model = self.listView_chart_exercise.selectionModel()
                if selection_model:
                    selection_model.setCurrentIndex(index, selection_model.SelectionFlag.ClearAndSelect)
                else:
                    self.listView_chart_exercise.setCurrentIndex(index)
                return True

        return False

    def _select_exercise_in_list(self, exercise_name: str) -> bool:
        """Select an exercise in the list view by name.

        Args:

        - `exercise_name` (`str`): Name of the exercise to select.

        Returns:

        - `bool`: Whether the selection was changed.

        """
        if not self.exercises_list_model or not exercise_name:
            return False

        # Find the item with the matching exercise name
        for row in range(self.exercises_list_model.rowCount()):
            item = self.exercises_list_model.item(row)
            if item:
                # Check UserRole first (original name), then fallback to text
                original_name = item.data(Qt.ItemDataRole.UserRole)
                item_name = original_name or item.text()

                if item_name == exercise_name:
                    index = self._exercises_list_proxy_index(self.exercises_list_model.indexFromItem(item))
                    selection_model = self.listView_exercises.selectionModel()
                    if selection_model:
                        selection_model.setCurrentIndex(index, selection_model.SelectionFlag.ClearAndSelect)
                    else:
                        self.listView_exercises.setCurrentIndex(index)
                    return True

        return False

    def _select_exercise_in_statistics_combobox(self, exercise_name: str) -> bool:
        """Select an exercise in the statistics combobox by name.

        Args:

        - `exercise_name` (`str`): Name of the exercise to select.

        Returns:

        - `bool`: Whether the selection was changed.

        """
        if not exercise_name:
            return False

        combobox = self.comboBox_records_select_exercise
        target_index = combobox.findText(exercise_name)

        if target_index < 0 or combobox.currentIndex() == target_index:
            return False

        combobox.blockSignals(True)  # noqa: FBT003
        try:
            combobox.setCurrentIndex(target_index)
        finally:
            combobox.blockSignals(False)  # noqa: FBT003

        return True

    def _select_last_executed_exercise(self) -> None:
        """Select the last executed exercise in the chart exercise list view."""
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        if not self._validate_database_connection():
            return

        try:
            last_exercise_name = self.db_manager.get_last_executed_exercise()

            if last_exercise_name and self._select_exercise_in_chart_list(last_exercise_name):
                # Update type list view after selecting exercise
                self.update_chart_type_listview()
        except Exception:
            logger.exception("Error selecting last executed exercise")

    def _send_sets_to_ai(self, raw_text: str, *, prompt_key: str) -> None:
        """Send workout text to BotHub, then open the set preview dialog."""
        try:
            prompt_text = build_prompt(self._app_config, prompt_key, self._fitness_prompt_replacements(raw_text))
        except ValueError as exc:
            show_bothub_prompt_build_error(self, exc)
            return

        def on_success(response_text: str) -> None:
            self._open_sets_preview_dialog(response_text)

        run_bothub_request(
            self,
            self._app_config,
            prompt_text,
            on_success,
            is_busy=lambda: self._bothub_state.worker is not None,
            state=self._bothub_state,
            toast_message="Parsing sets…",
        )

    def _set_count_value(self, value: int) -> None:
        amount = max(0, int(value))
        if self._count_input_is_seconds:
            minutes, seconds = split_total_seconds(amount)
            self.spinBox_count_minutes.setValue(minutes)
            self.spinBox_count_seconds.setValue(seconds)
            return
        self.spinBox_count.setValue(amount)

    @requires_database()
    def _set_date_for_selected_process_records(
        self,
        record_ids: list[int],
        *,
        initial_date: str | None = None,
    ) -> None:
        """Change date for one or more process rows after the user picks a date."""
        if not record_ids or self.db_manager is None:
            return
        if not self._validate_database_connection():
            return

        count = len(record_ids)
        from harrix_swiss_knife.apps.common.change_date_dialog import prompt_change_date  # noqa: PLC0415

        new_date = prompt_change_date(
            self,
            title="Change date" if count == 1 else "Change date for selected process records",
            prompt=("New date for this process record:" if count == 1 else f"New date for {count} process records:"),
            initial_date=initial_date,
            fallback_date=self.dateEdit.date(),
        )
        if new_date is None:
            return
        if self.db_manager.update_process_records_date(record_ids, new_date):
            QTimer.singleShot(0, self.load_process_table)
            self.update_sets_count_today()
        else:
            message_box.warning(self, "Date", "Could not update date for one or more process records.")

    def _set_date_from_table(self, date_value: str) -> None:
        """Set the date from a process row into the main `dateEdit` field."""
        self._apply_date_string_to_widget(self.dateEdit, date_value)

    def _set_date_from_table_minus_one_day(self, date_value: str) -> None:
        """Set main `dateEdit` to the process row date minus one day."""
        self._apply_date_string_to_widget(
            self.dateEdit,
            date_value,
            day_offset=-1,
            log_label="date from table - 1 day",
        )

    def _set_date_from_table_plus_one_day(self, date_value: str) -> None:
        """Set main `dateEdit` to the process row date plus one day."""
        self._apply_date_string_to_widget(
            self.dateEdit,
            date_value,
            day_offset=1,
            log_label="date from table + 1 day",
        )

    # Add to MainWindow class (near other small helpers)
    def _set_no_data_info_label(self, text: str | None = None) -> None:
        """Set a unified `no data` message into label_chart_info.

        Args:

        - `text` (`str | None`): Message text to display. If `None`, uses default message based
          on spinBox_compare_last value. Defaults to `None`.

        """
        # Default message uses the spinner value for months when appropriate
        if text is None:
            months = self.spinBox_compare_last.value() if hasattr(self, "spinBox_compare_last") else 0
            text = f"No data for the last {months} months." if months > 0 else "No data for the selected period."

        self.label_chart_info.setText(text)
        self.label_chart_info.setStyleSheet(chart_info_panel_qss())

    def _set_sets_today_summary(self, count: int) -> None:
        """Paint sets-today on the summary card or legacy label."""
        card = getattr(self, "card_sets_today", None)
        if card is not None:
            apply_sets_day_summary_card(card, count)
            return
        self.label_count_sets_today.setText(str(count))

    def _setup_exercise_media_widgets(self) -> None:
        """Install drop handlers so media can be assigned from the exercise tables."""
        install_url_drop_handlers(
            self.tableView_exercises,
            self._on_exercise_preview_media_dropped,
            filter_path=is_exercise_media_path,
        )
        install_url_drop_handlers(
            self.tableView_exercise_types,
            lambda paths: self._on_exercise_preview_media_dropped(paths, table_name="types"),
            filter_path=is_exercise_media_path,
        )

    def _setup_open_exercise_images_action(self) -> None:
        """Add File → Open exercise images folder next to the database action."""
        menu_file = getattr(self, "menuFile", None)
        if menu_file is None:
            return
        action = QAction("Open exercise images folder", self)
        action.setObjectName("action_open_exercise_images_folder")
        action.triggered.connect(self.on_open_exercise_images_folder)
        menu_file.insertAction(self.actionExit, action)
        set_action_text_with_lucide_icon(action, "📂 Open exercise images folder")

    def _setup_open_exercise_lightbox_action(self) -> None:
        """Add Commands → Open image in lightbox."""
        menu = getattr(self, "menuCommanda", None)
        if menu is None:
            return
        action = QAction(LABEL_OPEN_LIGHTBOX, self)
        action.setObjectName("action_open_exercise_image_lightbox")
        action.triggered.connect(self.on_open_exercise_image_lightbox)
        menu.addAction(action)
        set_action_text_with_lucide_icon(action, action.text(), ICON_OPEN_LIGHTBOX)

    def _setup_process_table_header(self) -> None:
        """Configure process table header and column widths."""
        apply_process_column_visibility(self)
        enable_table_header_sorting(self.tableView_process)
        apply_stored_table_header_sort(self.tableView_process)
        if not getattr(self, "_process_sort_reload_bound", False):
            self.tableView_process.horizontalHeader().sectionClicked.connect(
                self._on_process_header_sort_clicked,
            )
            self._process_sort_reload_bound = True

    def _setup_seconds_count_inputs(self) -> None:
        self._count_input_is_seconds = False
        style = self.spinBox_count.styleSheet()
        font = self.spinBox_count.font()
        alignment = self.spinBox_count.alignment()
        parent = self.spinBox_count.parentWidget()

        count_height = max(self.spinBox_count.minimumHeight(), self.spinBox_count.sizeHint().height())

        self.spinBox_count_minutes = QSpinBox(parent)
        self.spinBox_count_minutes.setObjectName("spinBox_count_minutes")
        self.spinBox_count_minutes.setFont(font)
        self.spinBox_count_minutes.setStyleSheet(style)
        self.spinBox_count_minutes.setAlignment(alignment)
        self.spinBox_count_minutes.setRange(0, 10000)
        self.spinBox_count_minutes.setSuffix(" min")
        self.spinBox_count_minutes.setMinimumHeight(count_height)
        self.spinBox_count_minutes.hide()

        self.spinBox_count_seconds = QSpinBox(parent)
        self.spinBox_count_seconds.setObjectName("spinBox_count_seconds")
        self.spinBox_count_seconds.setFont(font)
        self.spinBox_count_seconds.setStyleSheet(style)
        self.spinBox_count_seconds.setAlignment(alignment)
        self.spinBox_count_seconds.setRange(0, 59)
        self.spinBox_count_seconds.setSuffix(" sec")
        self.spinBox_count_seconds.setMinimumHeight(count_height)
        self.spinBox_count_seconds.hide()

        unit_index = self.horizontalLayout_14.indexOf(self.label_unit)
        insert_at = unit_index if unit_index >= 0 else self.horizontalLayout_14.count()
        self.horizontalLayout_14.insertWidget(insert_at, self.spinBox_count_minutes)
        self.horizontalLayout_14.insertWidget(insert_at + 1, self.spinBox_count_seconds)

    def _setup_status_bar(self) -> None:
        """Ensure status bar is visible with today / exercise / process context."""
        status_bar = self.statusBar()
        status_bar.setVisible(True)
        if self._fitness_context_status_label is None:
            self._fitness_context_status_label = QLabel("")
            self._fitness_context_status_label.setObjectName("fitness_context_status")
            status_bar.addPermanentWidget(self._fitness_context_status_label)
        self._update_fitness_status_bar()

    def _setup_sync_dumbbell_weight_types_action(self) -> None:
        """Add Commands → Sync and Edit dumbbell weights after the types-table actions."""
        menu = getattr(self, "menuCommanda", None)
        if menu is None:
            return
        sync_action = QAction("🏋️ Sync dumbbell weight types", self)
        sync_action.setObjectName("action_sync_dumbbell_weight_types")
        sync_action.triggered.connect(self.on_sync_dumbbell_weight_types)
        edit_action = QAction("🏋️ Edit dumbbell weights", self)
        edit_action.setObjectName("action_edit_dumbbell_weights")
        edit_action.triggered.connect(self.on_edit_dumbbell_weights)
        menu.addSeparator()
        menu.addAction(sync_action)
        menu.addAction(edit_action)
        set_action_text_with_lucide_icon(sync_action, sync_action.text())
        set_action_text_with_lucide_icon(edit_action, edit_action.text())

    def _setup_ui(self) -> None:
        """Set up additional UI elements after basic initialization."""
        self._place_menu_bar_on_tab_row()
        install_win11_caption(self)
        self._setup_status_bar()
        self._install_word_wrap_table_headers()
        self._apply_exit_about_menu_emojis()
        self._setup_seconds_count_inputs()

        attach_date_edit_quick_controls(self.dateEdit)
        attach_date_edit_quick_controls(self.dateEdit_weight)

        install_process_filter_chrome(self)
        self._update_clear_filter_button_visibility()
        refresh_process_filter_chips(self)
        # Secondary-tab buttons are polished by install_fitness_layout_chrome.
        apply_leading_chrome_buttons(self)
        match_date_edit_form_height(self.dateEdit, self.spinBox_count)
        match_date_edit_form_height(self.dateEdit_weight, self.doubleSpinBox_weight)
        match_layout_control_heights_many(
            (
                self.horizontalLayout_charts_controls_1,
                self.horizontalLayout_charts_controls_2,
                self.horizontalLayout_weight_controls,
            ),
        )

        # Configure splitter proportions.
        # Filter bar above the process table has a wide sizeHint; without explicit
        # sizes QSplitter steals width from listView_exercises.
        self.widget_middle.setMinimumWidth(340)
        self.splitter.setStretchFactor(0, 0)  # frame with fixed size
        self.splitter.setStretchFactor(1, 2)  # exercise list
        self.splitter.setStretchFactor(2, 3)  # process filters + table
        self.splitter.splitterMoved.connect(lambda *_args: self._adjust_process_table_columns())
        self._apply_sets_splitter_sizes()
        self._setup_workouts_tab()
        install_shrinkable_tab_scroll(self, self.tabWidget)

    def _setup_workouts_tab(self) -> None:
        """Fill the Workouts tab with the saved-plan widget."""
        self._workouts_widget = WorkoutsWidget(self)
        self._workouts_widget.configure_exercise_images(
            icon_size=getattr(self, "table_icon_size", 64),
            icon_getter=self._get_exercise_icon,
        )
        self._workouts_widget.generate_requested.connect(self._on_workout_generate_requested)
        self._workouts_widget.empty_requested.connect(self._on_workout_empty_requested)
        self._workouts_widget.add_exercise_requested.connect(self._on_workout_add_exercise_requested)
        self._workouts_widget.item_done_requested.connect(
            lambda item_id, checked: self._on_workout_item_done(item_id, checked=checked),
        )
        self._workouts_widget.exercise_lightbox_requested.connect(self._open_workout_item_lightbox)
        self._workouts_widget.workout_session_started.connect(self._on_workout_session_started)
        self._workouts_widget.items_reloading.connect(self._hide_exercise_list_hover_preview)
        self.verticalLayout_workouts.setContentsMargins(0, 0, 0, 0)
        self.verticalLayout_workouts.addWidget(self._workouts_widget, 1)

    def _show_duplicate_exercise_if_needed(
        self,
        name: str,
        name_local: str,
        *,
        exclude_id: int | None = None,
        exclude_active_queue_job: bool = False,
    ) -> bool:
        """Show the duplicate-exercise warning when a catalog name is already taken.

        Args:

        - `name` (`str`): English name to check.
        - `name_local` (`str`): Local name to check.
        - `exclude_id` (`int | None`): Exercise ID to ignore. Defaults to `None`.
        - `exclude_active_queue_job` (`bool`): Skip the job currently being committed.

        Returns:

        - `bool`: `True` when a duplicate was shown.

        """
        found = self._find_duplicate_exercise_names(
            name,
            name_local,
            exclude_id=exclude_id,
            exclude_active_queue_job=exclude_active_queue_job,
        )
        if found is None:
            return False
        show_exercise_already_exists(
            self,
            name=found[0],
            name_local=found[1],
            avif_manager=self.avif_manager,
        )
        return True

    def _show_exercise_avif_label_menu(self, position: QPoint) -> None:
        """Show the lightbox command for an exercise AVIF label."""
        label = self.sender()
        if label is self.label_exercise_avif_5:
            exercise_name = self._resolve_statistics_avif_exercise() or ""
            map_widget = self.label_exercise_avif_5
        else:
            exercise_name = self._get_current_selected_exercise() or ""
            map_widget = self.label_exercise_avif
        context_menu = QMenu(self)
        lightbox_action = add_lightbox_action(context_menu)
        lightbox_action.setEnabled(self._get_exercise_avif_path(exercise_name) is not None)
        apply_leading_chrome_icons(context_menu)
        action = context_menu.exec_(map_widget.mapToGlobal(position))
        if action == lightbox_action:
            self._open_exercise_media_lightbox(exercise_name)

    def _show_exercise_list_favorite_menu(self, list_view: QListView, position: QPoint) -> None:
        """Show lightbox, chart, and favorite actions for an exercise list view."""
        index = list_view.indexAt(position)
        if not index.isValid():
            return
        list_view.setCurrentIndex(index)
        name = index.data(Qt.ItemDataRole.UserRole)
        exercise_name = str(name) if name else ""
        if not exercise_name:
            return
        context_menu = QMenu(self)
        lightbox_action = add_lightbox_action(context_menu)
        lightbox_action.setEnabled(self._get_exercise_avif_path(exercise_name) is not None)
        chart_action = None
        if list_view is self.listView_exercises:
            chart_action = add_labeled_action(context_menu, LABEL_OPEN_EXERCISE_CHART, ICON_OPEN_EXERCISE_CHART)
        favorite_action = self._favorite_menu_action(context_menu, exercise_name)
        apply_leading_chrome_icons(context_menu)
        action = context_menu.exec_(list_view.mapToGlobal(position))
        if action == favorite_action:
            self._toggle_exercise_favorite_by_name(exercise_name)
        elif action == lightbox_action:
            self._open_exercise_media_lightbox(exercise_name, list_view=list_view)
        elif chart_action is not None and action == chart_action:
            self._open_exercise_chart_tab(exercise_name)

    def _show_exercise_types_context_menu(self, position: QPoint) -> None:
        """Show context menu for exercise types table.

        Args:

        - `position` (`QPoint`): Position where context menu should appear.

        """
        index = self.tableView_exercise_types.indexAt(position)
        if index.isValid():
            self.tableView_exercise_types.setCurrentIndex(index)

        context_menu = QMenu(self)
        edit_action = add_edit_action(context_menu)
        lightbox_action = add_lightbox_action(context_menu)
        reveal_action = add_reveal_in_explorer_action(context_menu)
        add_separator(context_menu)
        context_menu.addAction(self.actionAdd_Exercise_Type)
        context_menu.addAction(self.actionRefresh_Types_Table)
        export_action, export_excel_action = add_export_actions(context_menu)
        delete_action = add_delete_action(context_menu)
        exercise_name = self._get_selected_exercise_from_table("types") or ""
        lightbox_action.setEnabled(self._get_exercise_avif_path(exercise_name) is not None)
        apply_leading_chrome_icons(context_menu)

        action = context_menu.exec_(self.tableView_exercise_types.mapToGlobal(position))
        if action is None or action in {self.actionAdd_Exercise_Type, self.actionRefresh_Types_Table}:
            return
        if action == edit_action:
            self._open_exercise_type_edit_dialog()
        elif action == delete_action:
            self.delete_record("types")
        elif action == lightbox_action:
            self._open_exercise_media_lightbox(exercise_name, table_name="types")
        elif action == reveal_action:
            self._reveal_exercise_media_in_explorer(exercise_name)
        elif action == export_action:
            self._export_named_table("types", prefer="csv")
        elif action == export_excel_action:
            self._export_named_table("types", prefer="xlsx")

    def _show_exercises_context_menu(self, position: QPoint) -> None:
        """Show context menu for exercises table.

        Args:

        - `position` (`QPoint`): Position where context menu should appear.

        """
        index = self.tableView_exercises.indexAt(position)
        if index.isValid():
            self.tableView_exercises.setCurrentIndex(index)

        record_id = self._get_selected_row_id("exercises")
        selected_name = ""
        if record_id is not None and self.db_manager is not None:
            selected_name = self.db_manager.get_exercise_name_by_id(record_id) or ""

        context_menu = QMenu(self)
        edit_action = add_edit_action(context_menu)
        favorite_action = self._favorite_menu_action(context_menu, selected_name)
        add_weights_action = add_labeled_action(
            context_menu,
            LABEL_ADD_DUMBBELL_WEIGHT_TYPES,
            ICON_ADD_DUMBBELL_WEIGHT_TYPES,
        )
        add_weights_action.setEnabled(bool(selected_name) and not is_template_exercise(selected_name))
        lightbox_action = add_lightbox_action(context_menu)
        reveal_action = add_reveal_in_explorer_action(context_menu)
        add_separator(context_menu)
        context_menu.addAction(self.actionAdd_Exercise)
        context_menu.addAction(self.actionRefresh_Exercises_Table)
        export_action, export_excel_action = add_export_actions(context_menu)
        delete_action = add_delete_action(context_menu)
        lightbox_name = self._get_selected_exercise_from_table("exercises") or selected_name
        lightbox_action.setEnabled(self._get_exercise_avif_path(lightbox_name) is not None)
        apply_leading_chrome_icons(context_menu)

        action = context_menu.exec_(self.tableView_exercises.mapToGlobal(position))
        if action is None or action in {self.actionAdd_Exercise, self.actionRefresh_Exercises_Table}:
            return
        if action == edit_action:
            self._open_exercise_edit_dialog()
        elif action == favorite_action:
            self._toggle_exercise_favorite_by_name(selected_name)
        elif action == add_weights_action:
            self.on_add_dumbbell_weight_types()
        elif action == delete_action:
            self.delete_record("exercises")
        elif action == lightbox_action:
            self._open_exercise_media_lightbox(lightbox_name, table_name="exercises")
        elif action == reveal_action:
            self._reveal_exercise_media_in_explorer(lightbox_name)
        elif action == export_action:
            self._export_named_table("exercises", prefer="csv")
        elif action == export_excel_action:
            self._export_named_table("exercises", prefer="xlsx")

    def _show_monthly_goal_congratulations(self, exercise: str, type_name: str, current_value: float) -> None:
        """Show congratulations message for achieving monthly goal.

        Args:

        - `exercise` (`str`): Exercise name.
        - `type_name` (`str`): Type name.
        - `current_value` (`float`): Current value that achieved the goal.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            play_fitness_timer_cue("applause")
            unit = self.db_manager.get_exercise_unit(exercise)
            achievement_dialog.show_monthly_goal_congratulations(self, exercise, type_name, current_value, unit or None)
        except Exception:
            logger.exception("Error showing monthly goal congratulations")

    def _show_process_context_menu(self, position: QPoint) -> None:
        """Show context menu for process table.

        Args:

        - `position` (`QPoint`): Position where context menu should appear.

        """
        context_menu = QMenu(self)
        index = self.tableView_process.indexAt(position)
        model = self.tableView_process.model()

        filter_by_exercise_action = None
        filter_by_type_action = None
        filter_by_date_action = None
        set_date_action = None
        set_date_plus_one_action = None
        set_date_minus_one_action = None
        exercise_value = ""
        type_value = ""
        date_value = ""

        if (
            index.isValid()
            and model is not None
            and not bool(index.data(IS_DAY_HEADER_ROLE))
            and not bool(index.data(IS_MONTH_HEADER_ROLE))
        ):
            source_index, source_model = map_process_index_to_source(index)
            data_model = source_model if source_index.isValid() and source_model is not None else model
            data_row = source_index.row() if source_index.isValid() else index.row()
            exercise_raw = data_model.data(data_model.index(data_row, 0))
            type_raw = data_model.data(data_model.index(data_row, 1))
            date_raw = data_model.data(data_model.index(data_row, PROCESS_COL_DATE))
            exercise_value = parse_exercise_display_name(str(exercise_raw) if exercise_raw is not None else "")
            type_value = str(type_raw).strip() if type_raw is not None else ""
            date_value = str(date_raw).strip() if date_raw is not None else ""

            if date_value:
                set_date_action, set_date_plus_one_action, set_date_minus_one_action = add_date_in_main_field_actions(
                    context_menu
                )

        selected_process_ids = self._get_selected_row_ids("process")
        change_date_action = None
        ids_for_date_change: list[int] = list(selected_process_ids)
        if not ids_for_date_change:
            single_id = self._get_selected_row_id("process")
            if single_id is not None:
                ids_for_date_change = [single_id]
        if ids_for_date_change:
            add_separator(context_menu)
            change_date_action = add_labeled_action(context_menu, LABEL_SET_DATE_SELECTED, ICON_SET_DATE_SELECTED)

        add_separator(context_menu)
        refresh_action = add_refresh_action(context_menu)
        export_action, export_excel_action = add_export_actions(context_menu)

        begin_filters_block(context_menu)
        if exercise_value:
            filter_by_exercise_action = add_filter_action(context_menu, LABEL_FILTER_BY_EXERCISE)
        if type_value:
            filter_by_type_action = add_filter_action(context_menu, LABEL_FILTER_BY_TYPE)
        if date_value:
            filter_by_date_action = add_filter_action(context_menu, LABEL_FILTER_BY_DATE)
        clear_filters_action = add_clear_filters_action(context_menu)

        delete_action = add_delete_action(context_menu)
        apply_leading_chrome_icons(context_menu)

        action = context_menu.exec_(self.tableView_process.mapToGlobal(position))
        if action is None:
            return

        if action == refresh_action:
            self.update_all()
        elif action == filter_by_exercise_action and exercise_value:
            self._filter_process_by_exercise(exercise_value)
        elif action == filter_by_type_action and type_value:
            self._filter_process_by_type(type_value, exercise_name=exercise_value or None)
        elif action == filter_by_date_action and date_value:
            self._filter_process_by_date(date_value)
        elif action == set_date_action and date_value:
            self._set_date_from_table(date_value)
        elif action == set_date_plus_one_action and date_value:
            self._set_date_from_table_plus_one_day(date_value)
        elif action == set_date_minus_one_action and date_value:
            self._set_date_from_table_minus_one_day(date_value)
        elif action == clear_filters_action:
            self.clear_filter()
        elif action == export_action:
            logger.debug("🔧 Context menu: Export to CSV action triggered")
            self._export_named_table("process", prefer="csv")
        elif action == export_excel_action:
            logger.debug("🔧 Context menu: Export to Excel action triggered")
            self._export_named_table("process", prefer="xlsx")
        elif action == delete_action:
            if len(selected_process_ids) > 1:
                self._delete_selected_process_rows(selected_process_ids)
            elif self.tableView_process.currentIndex().isValid():
                logger.debug("🔧 Context menu: Delete action triggered")
                self.delete_record("process")
            else:
                logger.debug("⚠️ Context menu: No row selected for deletion")
        elif change_date_action is not None and action == change_date_action:
            self._set_date_for_selected_process_records(
                ids_for_date_change,
                initial_date=date_value or None,
            )

    def _show_record_congratulations(self, exercise: str, record_info: dict) -> None:
        """Show congratulations message for new records.

        Args:

        - `exercise` (`str`): Exercise name.
        - `record_info` (`dict`): Record information from `_check_for_new_records`.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            play_fitness_timer_cue("applause")
            unit = self.db_manager.get_exercise_unit(exercise)
            achievement_dialog.show_record_congratulations(self, exercise, record_info, unit or None)
        except Exception:
            logger.exception("Error showing record congratulations")

    def _show_statistics_context_menu(self, position: QPoint) -> None:
        """Show context menu for statistics table.

        Args:

        - `position` (`QPoint`): Position where context menu should appear.

        """
        context_menu = QMenu(self)
        export_action, export_excel_action = add_export_actions(context_menu)
        apply_leading_chrome_icons(context_menu)
        action = context_menu.exec_(self.tableView_statistics.mapToGlobal(position))

        # Process the action only if it was actually selected (not None)
        if action is None:
            # User clicked outside the menu or pressed Esc - do nothing
            return

        if action == export_action:
            logger.debug("🔧 Context menu: Export to CSV action triggered")
            self._export_named_table("statistics", prefer="csv")
        elif action == export_excel_action:
            logger.debug("🔧 Context menu: Export to Excel action triggered")
            self._export_named_table("statistics", prefer="xlsx")

    def _show_weight_context_menu(self, position: QPoint) -> None:
        """Show context menu for weight table.

        Args:

        - `position` (`QPoint`): Position where context menu should appear.

        """
        context_menu = QMenu(self)
        export_action, export_excel_action = add_export_actions(context_menu)
        apply_leading_chrome_icons(context_menu)
        action = context_menu.exec_(self.tableView_weight.mapToGlobal(position))

        # Process the action only if it was actually selected (not None)
        if action is None:
            # User clicked outside the menu or pressed Esc - do nothing
            return

        if action == export_action:
            logger.debug("🔧 Context menu: Export to CSV action triggered")
            self._export_named_table("weight", prefer="csv")
        elif action == export_excel_action:
            logger.debug("🔧 Context menu: Export to Excel action triggered")
            self._export_named_table("weight", prefer="xlsx")

    def _start_add_exercise_auto_fill(self, job: PendingExerciseAdd) -> bool:
        """Fill English fields after the add dialog closes, without blocking the UI."""

        def on_filled(result: ExerciseFillResult) -> None:
            self._commit_new_exercise(
                result.name,
                result.unit,
                is_type_required=job.is_type_required,
                calories_per_unit=result.calories_per_unit,
                name_local=result.name_local,
                is_favorite=job.is_favorite,
                media_path=job.media_path,
                with_dumbbells=job.with_dumbbells,
            )

        return request_exercise_fill_from_values(
            self,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
            name=job.name,
            name_local=job.name_local,
            media_path=job.media_path,
            on_filled=on_filled,
            on_idle=self._on_exercise_add_job_finished,
            owner_modal=False,
            show_toast=False,
        )

    def _start_exercise_media_save(
        self,
        exercise_name: str,
        source_path: str,
        *,
        success_message: str | None = None,
        quiet_if_busy: bool = False,
        show_toast: bool = True,
    ) -> bool:
        """Convert exercise media in a worker thread and show a countdown toast.

        Args:

        - `success_message` (`str | None`): Optional info box after a successful save.
        - `quiet_if_busy` (`bool`): Skip the "already in progress" warning.
        - `show_toast` (`bool`): When `False`, skip a dedicated converting toast.

        Returns:

        - `bool`: `True` when the worker started.

        """
        if not self.avif_manager:
            message_box.warning(self, "Error", "AVIF manager is not initialized")
            return False
        worker = self._exercise_media_worker
        if worker is not None and worker.isRunning():
            if not quiet_if_busy:
                message_box.warning(self, "Please Wait", "Media conversion is already in progress")
            return False

        self._exercise_media_success_message = success_message
        if show_toast:
            self._exercise_media_toast = toast_countdown_notification.ToastCountdownNotification(
                f"Converting media for '{exercise_name}'…",
            )
            self._exercise_media_toast.start_countdown(pinned=True, activate=False)

        max_size = get_apps_fitness_image_max_size(self._app_config)
        high_max_size = get_apps_fitness_image_high_max_size(self._app_config)
        min_max_size = get_apps_fitness_image_min_max_size(self._app_config)
        static_max_size = get_apps_fitness_image_static_max_size(self._app_config)
        self._exercise_media_worker = ExerciseMediaSaveWorker(
            source_path,
            exercise_name,
            self.avif_manager.avif_dir,
            max_size=max_size,
            high_max_size=high_max_size,
            min_max_size=min_max_size,
            static_max_size=static_max_size,
            project_root=get_project_root(),
            parent=self,
        )
        self._exercise_media_worker.save_completed.connect(self._on_exercise_media_save_completed)
        self._exercise_media_worker.save_failed.connect(self._on_exercise_media_save_failed)
        self._exercise_media_worker.finished.connect(self._cleanup_exercise_media_worker)
        self._exercise_media_worker.start()
        return True

    def _start_missing_min_thumbnails_rebuild(self) -> None:
        """Generate missing `min/*.webp` icons in the background on startup."""
        if self._is_closing or self.avif_manager is None:
            return
        worker = self._min_thumbnail_rebuild_worker
        if worker is not None and worker.isRunning():
            return
        avif_dir = self.avif_manager.avif_dir
        min_max_size = get_apps_fitness_image_min_max_size(self._app_config)
        self._min_thumbnail_rebuild_worker = MinThumbnailRebuildWorker(
            avif_dir,
            min_max_size=min_max_size,
            parent=self,
        )
        self._min_thumbnail_rebuild_worker.rebuild_completed.connect(self._on_min_thumbnails_rebuilt)
        self._min_thumbnail_rebuild_worker.rebuild_failed.connect(
            lambda message: logger.warning("Min thumbnail rebuild failed: %s", message),
        )
        self._min_thumbnail_rebuild_worker.finished.connect(self._cleanup_min_thumbnail_rebuild_worker)
        self._min_thumbnail_rebuild_worker.finished.connect(self._min_thumbnail_rebuild_worker.deleteLater)
        self._min_thumbnail_rebuild_worker.start()

    def _start_missing_static_thumbnails_rebuild(self) -> None:
        """Generate missing `static/*.webp` previews in the background on startup."""
        if self._is_closing or self.avif_manager is None:
            return
        worker = self._static_thumbnail_rebuild_worker
        if worker is not None and worker.isRunning():
            return
        avif_dir = self.avif_manager.avif_dir
        static_max_size = get_apps_fitness_image_static_max_size(self._app_config)
        self._static_thumbnail_rebuild_worker = StaticThumbnailRebuildWorker(
            avif_dir,
            static_max_size=static_max_size,
            parent=self,
        )
        self._static_thumbnail_rebuild_worker.rebuild_completed.connect(self._on_static_thumbnails_rebuilt)
        self._static_thumbnail_rebuild_worker.rebuild_failed.connect(
            lambda message: logger.warning("Static preview rebuild failed: %s", message),
        )
        self._static_thumbnail_rebuild_worker.finished.connect(self._cleanup_static_thumbnail_rebuild_worker)
        self._static_thumbnail_rebuild_worker.finished.connect(self._static_thumbnail_rebuild_worker.deleteLater)
        self._static_thumbnail_rebuild_worker.start()

    def _sync_dumbbell_weight_types(self, *, notify: bool = True) -> int:
        """Copy missing template dumbbell weights onto matching exercises.

        Args:

        - `notify` (`bool`): Whether to show the unchanged / failure messages.
          Defaults to `True`.

        Returns:

        - `int`: Number of types inserted across all matching exercises.

        """
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return 0

        template = self._get_dumbbell_weight_template_specs()
        if template is None:
            return 0

        snapshots: list[ExerciseWeightSnapshot] = []
        for row in self.db_manager.get_all_exercises():
            exercise_id = int(row[0])
            name = str(row[1] or "").strip()
            specs = self.db_manager.get_exercise_weight_type_specs(exercise_id)
            snapshots.append(
                ExerciseWeightSnapshot(
                    exercise_id=exercise_id,
                    name=name,
                    type_names=tuple(spec.name for spec in specs),
                )
            )

        targets = exercises_needing_weight_sync(snapshots, template)
        if not targets:
            if notify:
                message_box.information(
                    self,
                    "Dumbbell Weight Types",
                    "Matching exercises already have the template dumbbell weights.",
                )
            return 0

        added_total = 0
        updated_exercises = 0
        for exercise, missing in targets:
            added = self._copy_template_weight_types(exercise.exercise_id, missing, require_type=False)
            if added:
                added_total += added
                updated_exercises += 1

        if added_total and notify:
            message_box.information(
                self,
                "Dumbbell Weight Types",
                f"Added {added_total} dumbbell weight type(s) to {updated_exercises} exercise(s).",
            )
        elif not added_total and notify:
            message_box.warning(self, "Dumbbell Weight Types", "Failed to add dumbbell weight types.")
        return added_total

    def _sync_exercise_selection(self, exercise_name: str, *, source: str) -> None:
        """Synchronize exercise selection across widgets.

        Args:

        - `exercise_name` (`str`): Name of the exercise to synchronize.
        - `source` (`str`): Identifier of the widget initiating the sync.

        """
        if not exercise_name or self._syncing_selection:
            return

        self._syncing_selection = True
        try:
            if source != "list":
                self._select_exercise_in_list(exercise_name)
            if source != "chart":
                self._select_exercise_in_chart_list(exercise_name)
            if source != "combo":
                selection_changed = self._select_exercise_in_statistics_combobox(exercise_name)
                if selection_changed and hasattr(self, "_statistics_initialized"):
                    self._update_statistics_avif()
        finally:
            self._syncing_selection = False

    def _sync_fitness_chart_toolbar_mode(self) -> None:
        """Show only toolbar slots that apply to the selected exercise chart type."""
        toolbar = self._chart_toolbar
        if toolbar is None:
            return
        if self.radioButton_type_of_chart_compare_last.isChecked():
            toolbar.set_mode("compare_last")
        elif self.radioButton_type_of_chart_compare_same_months.isChecked():
            toolbar.set_mode("compare_same")
        else:
            toolbar.set_mode("range")

    def _sync_weight_chart_toolbar_mode(self) -> None:
        """Show only toolbar slots that apply to the selected weight chart type."""
        toolbar = self._weight_chart_toolbar
        if toolbar is None:
            return
        mode_key = next((key for key, radio in self._weight_chart_radios.items() if radio.isChecked()), "weight")
        if mode_key == "compare_last":
            toolbar.set_mode("compare_last")
        elif mode_key == "compare_same":
            toolbar.set_mode("compare_same")
        else:
            toolbar.set_mode("range")

    def _table_exercise_name_column(self, table_name: str) -> int:
        """Return the exercise-name column for a table that may have a leading image."""
        if table_name in {"exercises", "types"}:
            return _EXERCISE_TABLE_NAME_COLUMN
        return 0

    def _toggle_exercise_favorite_by_name(self, exercise_name: str) -> None:
        """Pin or unpin an exercise and rebuild lists so favorites stay on top."""
        if not exercise_name or self.db_manager is None:
            return
        exercise_id = self.db_manager.get_id("exercises", "name", exercise_name)
        if exercise_id is None:
            return
        current = self.db_manager.is_exercise_favorite(exercise_id)
        if not self.db_manager.set_exercise_favorite(exercise_id, favorite=not current):
            message_box.warning(self, "Database Error", "Failed to update favorite")
            return
        self._mark_exercises_changed()
        self.update_all(is_preserve_selections=True, current_exercise=exercise_name)
        self.update_chart_comboboxes()

    def _transform_process_data(self, rows: list[list], *, append_state: bool = False) -> list[list]:
        """Transform process rows for table display with date-based coloring."""
        date_to_color: dict[str, QColor] = dict(self._process_date_color_map) if append_state else {}
        color_index: int = len(date_to_color)

        transformed_rows: list[list] = []
        for row in rows:
            date_str = row[5]
            if date_str and date_str not in date_to_color:
                date_to_color[date_str] = day_band_color(color_index)
                color_index += 1

            date_color = date_to_color.get(date_str, QColor(255, 255, 255))
            exercise_name = str(row[1] or "")
            transformed_row = [
                format_favorite_exercise_label(
                    exercise_name,
                    favorite=False,
                    dumbbell=exercise_name in self._cached_dumbbell_exercise_names(),
                ),
                row[2],
                f"{row[3]} {row[4] or 'times'}",
                row[5],
                row[0],
                date_color,
            ]
            transformed_rows.append(transformed_row)

        self._process_date_color_map = date_to_color
        return transformed_rows

    def _try_start_deferred_exercise_add_media(self) -> bool:
        """Start media conversion for an add that waited on another worker."""
        deferred = self._exercise_add_deferred_media
        if deferred is None or self._is_closing:
            return False
        exercise, with_dumbbells, media_path = deferred
        if not self._start_exercise_media_save(exercise, media_path, quiet_if_busy=True, show_toast=False):
            return False
        self._exercise_add_deferred_media = None
        self._exercise_add_after_media = (exercise, with_dumbbells)
        self._update_exercise_add_toast()
        return True

    def _unmark_workout_item_done(self, item_id: int) -> None:
        """Remove the Sets row linked to a workout item and clear Done."""
        if self.db_manager is None or not self._validate_database_connection():
            return
        item = self.db_manager.get_workout_item_by_id(item_id)
        if item is None or not item.is_done:
            if self._workouts_widget is not None:
                self._workouts_widget.refresh()
            return
        if item.process_id is not None and not self.db_manager.delete_process_record(item.process_id):
            message_box.warning(self, "Error", "Failed to delete process record")
            if self._workouts_widget is not None:
                self._workouts_widget.refresh()
            return
        if not self.db_manager.unmark_workout_item_done(item_id):
            message_box.warning(self, "Error", "Failed to unmark workout item")
        self.show_tables()
        self.update_sets_count_today()
        if self._workouts_widget is not None:
            self._workouts_widget.refresh()

    def _update_chart_based_on_radio_button(self) -> None:
        """Update chart based on selected radio button."""
        self._sync_fitness_chart_toolbar_mode()
        if self.radioButton_type_of_chart_standart.isChecked():
            self.update_exercise_chart()
        elif self.radioButton_type_of_chart_show_sets_chart.isChecked():
            self.show_sets_chart()
        elif self.radioButton_type_of_chart_kcal.isChecked():
            self.show_kcal_chart()
        elif self.radioButton_type_of_chart_compare_last.isChecked():
            self.on_compare_last_months()
        elif self.radioButton_type_of_chart_compare_same_months.isChecked():
            self.on_compare_same_months()

    def _update_charts_avif(self) -> None:
        """Update AVIF for charts list view selection."""
        exercise_name = self._get_selected_chart_exercise()
        if exercise_name:
            self._load_exercise_avif(exercise_name, "charts")

    def _update_clear_filter_button_visibility(self) -> None:
        """Show the clear-filter button only while a process filter is active."""
        self.pushButton_clear_filter.setVisible(self._process_filter_is_active())
        sync_process_filter_button(self)

    def _update_comboboxes(
        self,
        *,
        selected_exercise: str | None = None,
        selected_type: str | None = None,
        defer_icons: bool = True,
    ) -> None:
        """Refresh exercise list and type combo-box (optionally keep a selection).

        Args:

        - `selected_exercise` (`str | None`): Exercise to keep selected. Defaults to `None`.
        - `selected_type` (`str | None`): Exercise type to keep selected. Defaults to `None`.
        - `defer_icons` (`bool`): Use cached icons immediately and queue only missing
          thumbnails for background decode. Defaults to `True`; decoding the whole
          catalog inline stalls the UI.

        """
        if not self._validate_database_connection():
            logger.warning("Database manager not available or connection not open")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            exercises = self._demote_steps_from_first(
                self.db_manager.get_exercises_by_frequency(self.exercises_frequency_window)
            )

            # Block signals during model update
            selection_model = self.listView_exercises.selectionModel()
            if selection_model:
                selection_model.blockSignals(True)  # noqa: FBT003

            if self.exercises_list_model is not None:
                self._append_exercises_to_list_view(exercises, defer_icons=defer_icons)
                self._filter_exercises_list(self.lineEdit_exercises_filter.text())
                if defer_icons:
                    prioritize_deferred_exercise_icons(
                        self._exercise_icons_defer_decode,
                        exercises[:_ICON_DECODE_LIST_PRIORITY],
                    )

            # Unblock signals
            if selection_model:
                selection_model.blockSignals(False)  # noqa: FBT003

            if selected_exercise and selected_exercise in exercises:
                # Select the exercise in the list view
                self._select_exercise_in_list(selected_exercise)

                ex_id = self.db_manager.get_id("exercises", "name", selected_exercise)
                if ex_id is not None:
                    types = self.db_manager.get_exercise_types(ex_id)
                    last_used = ""
                    last_record = self.db_manager.get_last_exercise_record(ex_id)
                    if last_record:
                        last_used = last_record[0] or ""
                    chosen_type = default_exercise_type(
                        types,
                        preferred=selected_type or "",
                        last_used=last_used,
                        type_required=self.db_manager.is_exercise_type_required(ex_id),
                    )
                    set_combo_plain_items(
                        self.comboBox_type,
                        types,
                        leading_empty=True,
                        select=chosen_type,
                    )
                    self.comboBox_type.setEnabled(len(types) > 0)
            # If no specific selection, select the first exercise by default
            elif exercises:
                self._select_exercise_in_list(exercises[0])

            if self._exercise_icons_defer_decode:
                QTimer.singleShot(0, self._decode_next_deferred_exercise_icon)

        except Exception:
            logger.exception("Error updating comboboxes")

    def _update_date_filter_controls_enabled(self, *_args: object) -> None:
        """Enable date edits only while the Use date checkbox is checked."""
        enabled = self.checkBox_use_date_filter.isChecked()
        self.label_filter_date.setEnabled(enabled)
        self.label_filter_to.setEnabled(enabled)
        self.dateEdit_filter_from.setEnabled(enabled)
        self.dateEdit_filter_to.setEnabled(enabled)

    def _update_exercise_add_toast(self) -> None:
        """Show or refresh one collapsed toast for the add-exercise queue."""
        if self._is_closing:
            self._close_exercise_add_toast()
            return
        count = len(self._exercise_add_queue)
        if count == 0 and not self._exercise_add_busy:
            self._close_exercise_add_toast()
            return
        stage = ""
        if self._exercise_add_after_media is not None or self._exercise_add_deferred_media is not None:
            stage = "converting"
        elif (
            self._exercise_add_busy
            and self._exercise_add_queue
            and self._exercise_add_queue[0].auto_fill
            and self._bothub_state.worker is not None
        ):
            stage = "filling"
        message = format_exercise_add_queue_toast(count, stage=stage)
        toast = self._exercise_add_toast
        if toast is None:
            toast = toast_countdown_notification.ToastCountdownNotification(message)
            self._exercise_add_toast = toast
            toast.start_countdown(pinned=True, activate=False)
            return
        toast.set_message(message)

    def _update_exercises_catalog_count_labels(self) -> None:
        """Show exercise and type counts next to the Exercises catalog labels."""
        self.label_exercises_table.setText(f"Exercises: ({self._catalog_table_row_count('exercises')})")
        self.label_exercise_types_table.setText(
            f"Exercise Types: ({self._catalog_table_row_count('types')})",
        )

    def _update_fitness_status_bar(self) -> None:
        """Show sets today, selected exercise, and process list context."""
        label = getattr(self, "_fitness_context_status_label", None)
        pagination = getattr(self, "_process_pagination", None)
        if label is None or pagination is None:
            return
        sets_today = int(getattr(self, "_sets_today_count", 0) or 0)
        sets_part = f"{sets_today} sets today"
        exercise = self._get_current_selected_exercise()
        exercise_part = exercise.strip() if exercise else ""
        list_part = format_list_view_status(
            filtered=self._process_filter_is_active(),
            loaded_count=pagination.loaded_count if pagination.loaded_count > 0 else None,
            has_more=pagination.has_more,
        )
        label.setText(join_status_parts(sets_part, exercise_part, list_part))

    def _update_form_from_process_selection(self, _exercise_name: str, type_name: str, value_str: str) -> None:
        """Update form fields after process selection change.

        Args:

        - `_exercise_name` (`str`): Name of the selected exercise.
        - `type_name` (`str`): Type of the selected exercise.
        - `value_str` (`str`): Value as string from the selected record.

        """
        try:
            if self.db_manager is not None and _exercise_name:
                self._apply_count_input_mode(self.db_manager.get_exercise_unit(_exercise_name))
            # Update spinBox_count with the selected value
            try:
                value = int(float(value_str))
                self._set_count_value(value)
            except (ValueError, TypeError):
                logger.exception("%s", f"Could not convert value '{value_str}' to int")

            # Update comboBox_type selection
            if type_name:
                type_index = self.comboBox_type.findText(type_name)
                if type_index >= 0:
                    self.comboBox_type.setCurrentIndex(type_index)
                else:
                    # If type not found, clear selection
                    self.comboBox_type.setCurrentIndex(0)
            else:
                # No type, select empty option
                self.comboBox_type.setCurrentIndex(0)

        except Exception:
            logger.exception("Error updating form from process selection")

    def _update_layout_for_window_size(self) -> None:
        """Adjust key widgets based on current window height."""
        small_window_threshold = 911
        is_small = self.height() < small_window_threshold
        if self._is_small_window_layout == is_small:
            return

        self._is_small_window_layout = is_small

        if is_small:
            new_height = max(int(self._default_label_exercise_avif_height / 2), 1)
            self.label_exercise_avif.setMinimumHeight(new_height)
            self.label_exercise_avif.setMaximumHeight(new_height)
        else:
            self.label_exercise_avif.setMinimumHeight(self._default_label_exercise_avif_min_height)
            self.label_exercise_avif.setMaximumHeight(self._default_label_exercise_avif_max_height)
        # Keep Sets-today number compact (chrome-sized); do not reapply the old 20pt dashboard font.

        self.label_exercise_avif.updateGeometry()
        if self.avif_manager:
            current_exercise = self.avif_manager.get_current_exercise("main")
            if isinstance(current_exercise, str):
                self._load_exercise_avif(current_exercise, "main")

    def _update_list_view_exercise_icon(self, exercise_name: str) -> None:
        """Refresh the icon for one exercise in the main exercises list view."""
        if not exercise_name:
            return
        self._update_list_view_exercise_icons_batch({exercise_name})

    def _update_list_view_exercise_icons_batch(self, exercise_names: set[str]) -> None:
        """Refresh icons for several exercises with a single pass over the list model.

        Args:

        - `exercise_names` (`set[str]`): Exercises whose icons should be re-applied.

        """
        if not self.exercises_list_model or not exercise_names:
            return
        icons = {name: self._get_exercise_icon(name) for name in exercise_names}
        remaining = set(exercise_names)
        for row in range(self.exercises_list_model.rowCount()):
            if not remaining:
                break
            item = self.exercises_list_model.item(row)
            if item is None:
                continue
            stored_name = item.data(Qt.ItemDataRole.UserRole)
            name = stored_name if stored_name in remaining else parse_exercise_display_name(item.text())
            if name not in remaining:
                continue
            remaining.discard(name)
            icon = icons.get(name)
            if icon is not None:
                item.setIcon(icon)

    def _update_statistics_avif(self) -> None:
        """Update AVIF for statistics table based on current mode."""
        if self.current_statistics_mode == "check_steps":
            # Always show Steps exercise for check_steps mode
            steps_exercise_name = self._get_exercise_name_by_id(self.id_steps)
            if isinstance(steps_exercise_name, str):
                self._load_exercise_avif(steps_exercise_name, "statistics")
        elif self.current_statistics_mode == "records":
            # For records mode, use selected exercise from comboBox_records_select_exercise
            selected_exercise = self.comboBox_records_select_exercise.currentText()
            if selected_exercise:
                self._load_exercise_avif(selected_exercise, "statistics")
            else:
                # If no exercise selected in combobox, use selected exercise from table
                exercise_name = self._get_selected_exercise_from_statistics_table()
                if isinstance(exercise_name, str):
                    self._load_exercise_avif(exercise_name, "statistics")
        else:
            # For other modes, use selected exercise from statistics table
            exercise_name = self._get_selected_exercise_from_statistics_table()
            if isinstance(exercise_name, str):
                self._load_exercise_avif(exercise_name, "statistics")

    def _update_table_exercise_icons(self, exercise_name: str) -> None:
        """Refresh the image column for one exercise in Exercises, Types, and Workouts."""
        if not exercise_name:
            return
        self._update_table_exercise_icons_batch({exercise_name})

    def _update_table_exercise_icons_batch(self, exercise_names: set[str]) -> None:
        """Refresh the image column for several exercises with one pass per model.

        Scanning the models once per batch keeps the deferred-decode pass linear in the
        catalog size instead of quadratic.

        Args:

        - `exercise_names` (`set[str]`): Exercises whose icons should be re-applied.

        """
        if not exercise_names:
            return
        icons = {name: self._get_exercise_icon(name) or QIcon() for name in exercise_names}
        for table_name in ("exercises", "types"):
            proxy = self.models.get(table_name)
            if proxy is None:
                continue
            source = proxy.sourceModel()
            if not isinstance(source, QStandardItemModel):
                continue
            name_column = self._table_exercise_name_column(table_name)
            for row in range(source.rowCount()):
                name = parse_exercise_display_name(source.data(source.index(row, name_column)) or "")
                icon = icons.get(name)
                if icon is None:
                    continue
                item = source.item(row, _EXERCISE_TABLE_IMAGE_COLUMN)
                if item is not None:
                    item.setIcon(icon)
        if self._workouts_widget is not None:
            for name, icon in icons.items():
                self._workouts_widget.update_exercise_icon(name, icon)

    def _workout_prompt_replacements(
        self,
        gender: str,
        duration_min: int,
        preferences: WorkoutGeneratePreferences,
    ) -> dict[str, str]:
        """Build BotHub placeholders for workout generation."""
        catalog: list[ExerciseCatalogEntry] = []
        recent: list[list[Any]] = []
        if self.db_manager is not None and self._validate_database_connection():
            catalog = build_exercise_catalog(
                self.db_manager.get_all_exercises(),
                self.db_manager.get_all_exercise_types(),
            )
            history_count = get_apps_fitness_workout_history_count(self._app_config)
            recent = self.db_manager.get_limited_process_records(history_count)
        return {
            "GENDER": gender,
            "DURATION_MIN": str(duration_min),
            "WORKOUT_PREFERENCES": format_workout_preferences_for_prompt(
                preferences,
                catalog=catalog,
                recent_rows=recent,
            ),
            "EXERCISES": format_workout_exercise_catalog(catalog),
            "RECENT_SETS": format_recent_sets(recent),
        }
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
        self._workouts_widget: WorkoutsWidget | None = None
        self._exercise_list_hover: ExerciseListHoverPreview | None = None
        self.presentation_mode = presentation_mode
        self._apply_fluent_window_chrome()
        self.setupUi(self)
        # Install event filter for chart info label to handle double-click
        self.label_chart_info.installEventFilter(self)
        self.label_exercise_avif.installEventFilter(self)
        self.label_exercise_avif.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.label_exercise_avif.setCursor(Qt.CursorShape.PointingHandCursor)
        self.label_exercise_avif.setToolTip("Double-click to open in lightbox")
        self.label_exercise_avif_5.installEventFilter(self)
        self.label_exercise_avif_5.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.label_exercise_avif_5.setCursor(Qt.CursorShape.PointingHandCursor)
        self.label_exercise_avif_5.setToolTip("Double-click to open in lightbox")

        # Attributes required before `_setup_ui` (status bar / pagination).
        self.db_manager: database_manager.DatabaseManager | None = None
        self._app_config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        self.models: dict[str, QAbstractProxyModel | None] = {
            "process": None,
            "exercises": None,
            "types": None,
            "weight": None,
            "statistics": None,
        }
        self._process_pagination = ScrollPagination()
        self._process_date_color_map: dict[str, QColor] = {}
        self._fitness_context_status_label: QLabel | None = None
        self._sets_today_count: int = 0
        self.exercises_list_model: QStandardItemModel | None = None
        self.exercises_list_proxy: ExercisesListFilterProxy | None = None
        initial_count, load_more_count = get_apps_list_limits(self._app_config)
        self.count_records_to_show: int = initial_count
        self.process_load_more_count: int = load_more_count
        self.exercises_frequency_window: int = load_more_count
        self.show_all_records = False

        self._setup_ui()
        self._finish_fluent_window_chrome()
        install_fitness_layout_chrome(self)
        install_fitness_entry_chrome(self)

        apply_window_icon(self)

        self._init_hide_on_close(hide_on_close=hide_on_close)

        # Initialize core attributes
        self._is_closing = False
        self._process_table_reveal_pending = False
        self.progress_calculator: ExerciseProgressCalculator | None = None
        self.current_movie: QMovie | None = None

        # AVIF manager will be initialized after database is ready
        self.avif_manager: avif_manager.AvifManager | None = None
        self._bothub_state = BothubRequestState()
        self._exercise_media_worker: ExerciseMediaSaveWorker | None = None
        self._min_thumbnail_rebuild_worker: MinThumbnailRebuildWorker | None = None
        self._static_thumbnail_rebuild_worker: StaticThumbnailRebuildWorker | None = None
        self._exercise_media_toast: toast_countdown_notification.ToastCountdownNotification | None = None
        self._exercise_media_success_message: str | None = None
        self._exercise_add_after_media: tuple[str, bool] | None = None
        self._exercise_add_deferred_media: tuple[str, bool, str] | None = None
        self._exercise_add_queue: list[PendingExerciseAdd] = []
        self._exercise_add_busy = False
        self._exercise_add_toast: toast_countdown_notification.ToastCountdownNotification | None = None

        # Cache of exercise icons keyed by exercise name
        self._exercise_icon_cache: dict[str, tuple[float, QIcon | None]] = {}
        self._exercise_avif_preview_cache: dict[tuple[str, int, int], tuple[float, QPixmap | None]] = {}
        self._dumbbell_exercise_names_cache: set[str] | None = None

        self._process_search_timer = QTimer(self)
        self._process_search_timer.setSingleShot(True)
        self._process_search_timer.setInterval(400)
        self._process_search_timer.timeout.connect(self.apply_filter)
        self.icon_size = 64
        self.table_icon_size = 64

        # Store default UI metrics for responsive adjustments
        self._default_label_exercise_avif_min_height = self.label_exercise_avif.minimumHeight()
        self._default_label_exercise_avif_max_height = self.label_exercise_avif.maximumHeight()
        inferred_height = max(self.label_exercise_avif.height(), self.label_exercise_avif.sizeHint().height(), 1)
        self._default_label_exercise_avif_height = inferred_height

        base_font = self.label_count_sets_today.font()
        self._default_count_sets_font = QFont(base_font)
        self._small_count_sets_font = QFont(base_font)
        if base_font.pointSizeF() > 0:
            reduced_point_size = max(base_font.pointSizeF() * 0.4, 1.0)
            self._small_count_sets_font.setPointSizeF(reduced_point_size)
        elif base_font.pixelSize() > 0:
            reduced_pixel_size = max(int(base_font.pixelSize() * 0.4), 1)
            self._small_count_sets_font.setPixelSize(reduced_pixel_size)
        self._is_small_window_layout: bool | None = None

        # Chart configuration
        self.max_count_points_in_charts = 40
        self.id_steps = 39  # ID for steps exercise

        # Statistics table mode tracking
        self.current_statistics_mode = None  # 'records', 'last_exercises', 'check_steps'

        # Flag to prevent recursive selection changes between list views
        self._syncing_selection = False
        # Filter-driven list selection must not steal focus from lineEdit_exercises_filter
        self._suppress_exercise_count_focus = False

        # Table configuration mapping
        self.table_config: dict[str, tuple[QTableView, str, list[str]]] = {
            "process": (
                self.tableView_process,
                "process",
                ["Exercise", "Exercise Type", "Quantity", "Date"],
            ),
            "exercises": (
                self.tableView_exercises,
                "exercises",
                ["", "Exercise", "Unit", "Type Required", "Calories per Unit", "Local"],
            ),
            "types": (
                self.tableView_exercise_types,
                "types",
                ["", "Exercise", "Exercise Type", "Calories Modifier", "Local"],
            ),
            "weight": (self.tableView_weight, "weight", ["Weight", "Date"]),
            "statistics": (self.tableView_statistics, "statistics", ["Exercise", "Type", "Value", "Unit", "Date"]),
        }

        # For charts
        self._chart_toolbar: ChartToolbar | None = None
        self._weight_chart_toolbar: ChartToolbar | None = None
        self._weight_chart_radios: dict[str, QRadioButton] = {}
        self._chart_update_timer = QTimer(self)
        self._chart_update_timer.setSingleShot(True)
        self._chart_update_timer.timeout.connect(self._update_chart_based_on_radio_button)
        self._exercise_catalog_refresh_timer = QTimer(self)
        self._exercise_catalog_refresh_timer.setSingleShot(True)
        self._exercise_catalog_refresh_timer.timeout.connect(self._flush_exercise_catalog_refresh)
        self._exercise_catalog_refresh_focus: str | None = None
        self._exercise_icons_defer_decode: OrderedDict[str, None] = OrderedDict()
        self._exercises_catalog_loaded = False

        # Initialize application
        self._init_database()
        if self._workouts_widget is not None:
            self._workouts_widget.set_database_manager(self.db_manager)
        self._connect_signals()
        self._init_table_date_delegates()
        self._init_filter_controls()
        self._init_weight_chart_controls()
        self._init_weight_controls()
        self._init_exercise_chart_controls()
        self._init_exercises_list()
        self._init_sets_count_display()
        self.update_all()
        self._install_presentation_mode_ui()

        # Load initial AVIF animations after UI is ready
        QTimer.singleShot(100, self._load_initial_avifs)
        QTimer.singleShot(300, self._start_missing_min_thumbnails_rebuild)
        QTimer.singleShot(400, self._start_missing_static_thumbnails_rebuild)

        # Set window size and position based on screen resolution
        self._setup_window_size_and_position()

        # Show once after this constructor returns, with columns already sized.
        QTimer.singleShot(0, self._finish_window_initialization)
```

</details>

### ⚙️ Method `apply_filter`

```python
def apply_filter(self, *_args: object) -> None
```

Apply combo-box/date filters to the process table.

<details>
<summary>Code:</summary>

```python
def apply_filter(self, *_args: object) -> None:
        self._update_clear_filter_button_visibility()
        refresh_process_filter_chips(self)
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        self._load_process_page(reset=True)
```

</details>

### ⚙️ Method `clear_filter`

```python
def clear_filter(self) -> None
```

Reset all process-table filters.

Clears all filter selections and resets date ranges to default values:

- Clears history search, exercise and type selections
- Disables date filtering
- Resets date range to the last month
- Refreshes the table view

Does not reset the new-set form, catalog selection, or splitter sizes.

<details>
<summary>Code:</summary>

```python
def clear_filter(self) -> None:
        widgets = (
            self.comboBox_filter_exercise,
            self.comboBox_filter_type,
            self.checkBox_use_date_filter,
            self.dateEdit_filter_from,
            self.dateEdit_filter_to,
        )
        for widget in widgets:
            widget.blockSignals(True)  # noqa: FBT003

        self.comboBox_filter_exercise.setCurrentIndex(0)
        self.comboBox_filter_type.setCurrentIndex(0)
        self.checkBox_use_date_filter.setChecked(False)

        current_date = QDateTime.currentDateTime().date()
        self.dateEdit_filter_from.setDate(current_date.addMonths(-1))
        self.dateEdit_filter_to.setDate(current_date)

        for widget in widgets:
            widget.blockSignals(False)  # noqa: FBT003

        search_edit = getattr(self, "lineEdit_process_search", None)
        if search_edit is not None:
            search_edit.blockSignals(True)  # noqa: FBT003
            search_edit.clear()
            search_edit.blockSignals(False)  # noqa: FBT003

        self._process_search_timer.stop()
        self._update_date_filter_controls_enabled()
        self._update_clear_filter_button_visibility()
        refresh_process_filter_chips(self)
        self.apply_filter()
```

</details>

### ⚙️ Method `clear_process_date_filter`

```python
def clear_process_date_filter(self) -> None
```

Clear only the date-range filter chip.

<details>
<summary>Code:</summary>

```python
def clear_process_date_filter(self) -> None:
        self.checkBox_use_date_filter.blockSignals(True)  # noqa: FBT003
        self.checkBox_use_date_filter.setChecked(False)
        self.checkBox_use_date_filter.blockSignals(False)  # noqa: FBT003
        self._update_date_filter_controls_enabled()
        self.apply_filter()
```

</details>

### ⚙️ Method `clear_process_exercise_filter`

```python
def clear_process_exercise_filter(self) -> None
```

Clear only the exercise filter chip.

<details>
<summary>Code:</summary>

```python
def clear_process_exercise_filter(self) -> None:
        self.comboBox_filter_exercise.blockSignals(True)  # noqa: FBT003
        self.comboBox_filter_exercise.setCurrentIndex(0)
        self.comboBox_filter_exercise.blockSignals(False)  # noqa: FBT003
        self.update_filter_type_combobox()
        self.apply_filter()
```

</details>

### ⚙️ Method `clear_process_search_filter`

```python
def clear_process_search_filter(self) -> None
```

Clear only the history search chip (not catalog Filter exercises).

<details>
<summary>Code:</summary>

```python
def clear_process_search_filter(self) -> None:
        search_edit = getattr(self, "lineEdit_process_search", None)
        if search_edit is None:
            return
        search_edit.blockSignals(True)  # noqa: FBT003
        search_edit.clear()
        search_edit.blockSignals(False)  # noqa: FBT003
        self._process_search_timer.stop()
        self.apply_filter()
```

</details>

### ⚙️ Method `clear_process_type_filter`

```python
def clear_process_type_filter(self) -> None
```

Clear only the exercise-type filter chip.

<details>
<summary>Code:</summary>

```python
def clear_process_type_filter(self) -> None:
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
        persist_sets_splitter_sizes(self)
        persist_fitness_tabs_splitter_sizes(self)
        self._exercise_add_queue.clear()
        self._exercise_add_busy = False
        self._exercise_add_after_media = None
        self._exercise_add_deferred_media = None
        self._exercise_catalog_refresh_timer.stop()
        self._exercise_catalog_refresh_focus = None
        self._exercise_icons_defer_decode.clear()
        self._close_exercise_add_toast()
        self._close_exercise_media_toast()
        for background_worker in (
            self._exercise_media_worker,
            self._min_thumbnail_rebuild_worker,
            self._static_thumbnail_rebuild_worker,
        ):
            if background_worker is not None and background_worker.isRunning():
                background_worker.wait(3000)

        # Stop animations for all labels
        if self.current_movie:
            self.current_movie.stop()

        if self._exercise_list_hover is not None:
            self._exercise_list_hover.detach()
            self._exercise_list_hover = None

        if self.avif_manager:
            for label_key in list(self.avif_manager.avif_data):
                self.avif_manager.stop_animation(label_key)

        # Dispose Models
        self._dispose_models()

        # Close DB
        if self.db_manager:
            self.db_manager.close()
            self.db_manager = None
            self.progress_calculator = None

        super().closeEvent(event)
```

</details>

### ⚙️ Method `delete_record`

```python
def delete_record(self, table_name: str) -> None
```

Delete selected row from table using database manager methods.

Args:

- `table_name` (`str`): Name of the table to delete from. Must be in \_SAFE_TABLES.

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
            if table_name == "process":
                success = self.db_manager.delete_process_record(record_id)
            elif table_name == "exercises":
                exercise_name = self.db_manager.get_exercise_name_by_id(record_id)
                display_name = exercise_name or f"#{record_id}"
                process_count = self.db_manager.count_process_records_for_exercise(record_id)
                if process_count > 0 and not self._confirm_delete_with_process_records(
                    "exercise",
                    display_name,
                    process_count,
                ):
                    return
                success = self.db_manager.delete_exercise(record_id)
                if success:
                    self._mark_exercises_changed()
                    if exercise_name and self.avif_manager:
                        self.avif_manager.delete_exercise_avif(exercise_name)
                        self._drop_exercise_icon_cache(exercise_name)
            elif table_name == "types":
                type_name = self.db_manager.get_exercise_type_name_by_id(record_id) or f"#{record_id}"
                process_count = self.db_manager.count_process_records_for_type(record_id)
                if process_count > 0 and not self._confirm_delete_with_process_records(
                    "exercise type",
                    type_name,
                    process_count,
                ):
                    return
                success = self.db_manager.delete_exercise_type(record_id)
                if success:
                    self._mark_exercises_changed()
            elif table_name == "weight":
                success = self.db_manager.delete_weight_record(record_id)
        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to delete record: {e}")
            return

        if success:
            self.update_all()
            self.update_sets_count_today()
        else:
            message_box.warning(self, "Error", f"Deletion failed in {table_name}")
```

</details>

### ⚙️ Method `eventFilter`

```python
def eventFilter(self, obj: QObject, event: QEvent) -> bool
```

Filter events to handle double-click on chart info and exercise image.

Args:

- `obj` (`QObject`): The object that received the event.
- `event` (`QEvent`): The event that occurred.

Returns:

- `bool`: `True` if the event was handled, `False` otherwise.

<details>
<summary>Code:</summary>

```python
def eventFilter(self, obj: QObject, event: QEvent) -> bool:  # noqa: N802
        # Handle double-click on label_chart_info safely
        if obj is self.label_chart_info and event.type() == QEvent.Type.MouseButtonDblClick:
            # Call your existing handler
            self._on_chart_info_double_clicked(cast("QMouseEvent", event))
            return True  # event handled

        if obj is self.label_exercise_avif and event.type() == QEvent.Type.MouseButtonDblClick:
            self._open_exercise_media_lightbox()
            return True

        if obj is self.label_exercise_avif_5 and event.type() == QEvent.Type.MouseButtonDblClick:
            self._open_exercise_media_lightbox(self._resolve_statistics_avif_exercise())
            return True

        return super().eventFilter(obj, event)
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
        # Handle Enter key when pushButton_add is focused
        if event.key() == Qt.Key.Key_Return or event.key() == Qt.Key.Key_Enter:
            focused_widget = QApplication.focusWidget()
            if focused_widget == self.pushButton_add:
                self.pushButton_add.click()
                return

        if self._handle_ctrl_c_for_tables(
            event,
            [
                self.tableView_process,
                self.tableView_exercises,
                self.tableView_exercise_types,
                self.tableView_weight,
                self.tableView_statistics,
            ],
        ):
            return

        super().keyPressEvent(event)
```

</details>

### ⚙️ Method `keyboard_shortcut_help_entries`

```python
def keyboard_shortcut_help_entries(self) -> list[ShortcutHelpEntry]
```

Return Fitness shortcuts including workouts Delete and lightbox Space.

<details>
<summary>Code:</summary>

```python
def keyboard_shortcut_help_entries(self) -> list[ShortcutHelpEntry]:
        return merge_shortcut_help(
            super().keyboard_shortcut_help_entries(),
            [
                ShortcutHelpEntry("Delete", "Remove selected items in the workout sets table", "Workouts"),
                ShortcutHelpEntry("Space", "Start or pause the timer in the exercise lightbox", "Lightbox"),
                ShortcutHelpEntry("F1", "Show this keyboard shortcuts help", "Help"),
            ],
        )
```

</details>

### ⚙️ Method `load_process_table`

```python
def load_process_table(self) -> None
```

Load process table data with appropriate limit based on show_all_records flag.

<details>
<summary>Code:</summary>

```python
def load_process_table(self) -> None:
        self._load_process_page(reset=True)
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

### ⚙️ Method `on_add_dumbbell_weight_types`

```python
def on_add_dumbbell_weight_types(self) -> None
```

Copy template dumbbell weights onto the selected exercise and require a type.

<details>
<summary>Code:</summary>

```python
def on_add_dumbbell_weight_types(self) -> None:
        exercise_name = self._get_selected_exercise_from_table("exercises")
        if not exercise_name:
            message_box.warning(self, "Dumbbell Weight Types", "Select an exercise first.")
            return
        if is_template_exercise(exercise_name):
            message_box.information(
                self,
                "Dumbbell Weight Types",
                "The template exercise already defines the dumbbell weights.",
            )
            return
        added = self._add_dumbbell_weight_types_to_exercise(exercise_name)
        if added is None:
            return
        self._mark_exercises_changed()
        self.update_all(is_preserve_selections=True, current_exercise=exercise_name)
        self._ensure_types_table_shows_exercise(exercise_name)
        if added:
            message_box.information(
                self,
                "Dumbbell Weight Types",
                f"Added {added} dumbbell weight type(s) to '{exercise_name}'. Type is now required.",
            )
            return
        message_box.information(
            self,
            "Dumbbell Weight Types",
            f"'{exercise_name}' already has the template dumbbell weights. Type is now required.",
        )
```

</details>

### ⚙️ Method `on_add_exercise`

```python
def on_add_exercise(self) -> None
```

Queue a new exercise. Reopen Add only when the user chose Add Another.

<details>
<summary>Code:</summary>

```python
def on_add_exercise(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        dialog = self._create_exercise_add_dialog()
        if dialog.exec() != dialog.DialogCode.Accepted:
            return
        result = dialog.get_result()
        if result is None:
            return
        add_another = dialog.add_another()
        job = PendingExerciseAdd.from_dialog_result(result)
        if self._show_duplicate_exercise_if_needed(job.name, job.name_local):
            if add_another and not self._is_closing:
                QTimer.singleShot(0, self.on_add_exercise)
            return
        self._exercise_add_queue.append(job)
        self._update_exercise_add_toast()
        if add_another and not self._is_closing:
            QTimer.singleShot(0, self.on_add_exercise)
        self._pump_exercise_add_queue()
```

</details>

### ⚙️ Method `on_add_record`

```python
def on_add_record(self) -> None
```

Insert a new process record using database manager.

<details>
<summary>Code:</summary>

```python
def on_add_record(self) -> None:
        exercise = self._get_current_selected_exercise()
        if not exercise:
            message_box.warning(self, "Error", "Please select an exercise")
            return
        self._commit_process_record(
            exercise,
            self.comboBox_type.currentText(),
            str(self._count_value()),
            self.dateEdit.date().toString("yyyy-MM-dd"),
            increment_date=True,
        )
```

</details>

### ⚙️ Method `on_add_type`

```python
def on_add_type(self) -> None
```

Open modal dialog and insert a new exercise type using database manager.

<details>
<summary>Code:</summary>

```python
def on_add_type(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        exercises = self._demote_steps_from_first(
            self.db_manager.get_exercises_by_frequency(self.exercises_frequency_window)
        )
        if not exercises:
            message_box.warning(self, "Error", "No exercises available")
            return

        selected_exercise = self._get_selected_exercise_from_table("types") or ""
        dialog = ExerciseTypeAddDialog(
            self,
            exercises=exercises,
            selected_exercise=selected_exercise,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
        )
        if dialog.exec() != dialog.DialogCode.Accepted:
            return
        result = dialog.get_result()
        if result is None:
            return
        exercise, type_name, calories_modifier, name_local = result

        try:
            ex_id = self.db_manager.get_id("exercises", "name", exercise)
            if ex_id is None:
                message_box.warning(self, "Error", f"Exercise '{exercise}' not found")
                return

            if self.db_manager.exercise_type_name_exists(ex_id, type_name):
                message_box.warning(
                    self,
                    "Error",
                    f"Exercise type '{type_name}' already exists for '{exercise}'",
                )
                return

            if self.db_manager.add_exercise_type(ex_id, type_name, calories_modifier, name_local=name_local):
                self._mark_exercises_changed()
                self.update_all()
            else:
                message_box.warning(self, "Error", "Failed to add exercise type")

        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to add type: {e}")
```

</details>

### ⚙️ Method `on_add_weight`

```python
def on_add_weight(self) -> None
```

Insert a new weight measurement using database manager.

<details>
<summary>Code:</summary>

```python
def on_add_weight(self) -> None:
        weight_value = self.doubleSpinBox_weight.value()
        weight_date = self.dateEdit_weight.date().toString("yyyy-MM-dd")

        # Validate the date
        if not self._is_valid_date(weight_date):
            message_box.warning(self, "Error", "Invalid date format")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Use database manager method
            if self.db_manager.add_weight_record(weight_value, weight_date):
                # Apply date increment logic
                self._increment_date_widget(self.dateEdit_weight)

                # Update UI without resetting the weight value
                self.show_tables()

                # Update weight chart if we're on the weight tab
                if self.tabWidget.currentWidget() is self.tab_5:
                    self.update_weight_chart()
            else:
                message_box.warning(self, "Error", "Failed to add weight record")

        except Exception as e:
            message_box.warning(self, "Database Error", f"Failed to add weight: {e}")
```

</details>

### ⚙️ Method `on_chart_exercise_changed`

```python
def on_chart_exercise_changed(self, current: QModelIndex | None = None, previous: QModelIndex | None = None) -> None
```

Handle chart exercise list view selection change.

Args:

- `current` (`QModelIndex | None`): Currently selected index. Defaults to invalid index.
- `previous` (`QModelIndex | None`): Previously selected index. Defaults to invalid index.

<details>
<summary>Code:</summary>

```python
def on_chart_exercise_changed(
        self, current: QModelIndex | None = None, previous: QModelIndex | None = None
    ) -> None:
        if current is None:
            current = QModelIndex()
        if previous is None:
            previous = QModelIndex()
        self._update_charts_avif()
        exercise_name = self._get_selected_chart_exercise()
        if exercise_name:
            self._sync_exercise_selection(exercise_name, source="chart")
```

</details>

### ⚙️ Method `on_chart_type_changed`

```python
def on_chart_type_changed(self, current: QModelIndex | None = None, previous: QModelIndex | None = None) -> None
```

Handle chart type list view selection change.

Args:

- `current` (`QModelIndex | None`): Currently selected index. Defaults to invalid index.
- `previous` (`QModelIndex | None`): Previously selected index. Defaults to invalid index.

<details>
<summary>Code:</summary>

```python
def on_chart_type_changed(self, current: QModelIndex | None = None, previous: QModelIndex | None = None) -> None:
        if current is None:
            current = QModelIndex()
        if previous is None:
            previous = QModelIndex()
        self._schedule_chart_update(50)
```

</details>

### ⚙️ Method `on_check_steps`

```python
def on_check_steps(self) -> None
```

Check for missing days and duplicate days in steps records.

<details>
<summary>Code:</summary>

```python
def on_check_steps(self) -> None:
        # Set current mode to check_steps
        self.current_statistics_mode = "check_steps"

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Clear any existing spans from previous statistics view
            self.tableView_statistics.clearSpans()

            # Get steps exercise ID
            steps_exercise_id = self.id_steps

            # Check if steps exercise exists using database manager
            if not self.db_manager.check_exercise_exists(steps_exercise_id):
                message_box.warning(
                    self, "Steps Exercise Not Found", f"Exercise with ID {steps_exercise_id} not found in database."
                )
                return

            steps_exercise_name = self.db_manager.get_exercise_name_by_id(steps_exercise_id)
            if not steps_exercise_name:
                return

            # Get steps records using database manager
            steps_records = self.db_manager.get_exercise_steps_records(steps_exercise_id)

            if not steps_records:
                # Show empty table with message
                empty_data = [
                    ["No Data", "", f"No records found for exercise: {steps_exercise_name}", 0, QColor(255, 255, 255)]
                ]

                self.models["statistics"] = self._create_colored_table_model(
                    empty_data, ["Issue Type", "Date", "Details"]
                )
                self.tableView_statistics.setModel(self.models["statistics"])

                # Update statistics AVIF
                self._update_statistics_avif()
                return

            # Get date range: from first record to yesterday
            first_date_str = steps_records[0][0]
            yesterday = datetime.now(UTC).astimezone().date() - timedelta(days=1)

            try:
                first_date = datetime.fromisoformat(first_date_str).date()
            except ValueError:
                message_box.warning(
                    self, "Invalid Date Format", f"Invalid date format in first record: {first_date_str}"
                )
                return

            # Create a set of dates that have records
            recorded_dates = {record[0] for record in steps_records}

            # Find missing days
            missing_days = []
            current_date = first_date

            while current_date <= yesterday:
                date_str = current_date.strftime("%Y-%m-%d")
                if date_str not in recorded_dates:
                    missing_days.append(date_str)
                current_date = current_date + timedelta(days=1)

            # Find duplicate days (days with multiple records)
            duplicate_days = []
            for date_str, count, step_values in steps_records:
                if count > 1:
                    duplicate_days.append((date_str, count, step_values))

            # Prepare table data
            table_data = []

            # Add missing days
            for missing_date in missing_days:
                try:
                    date_obj = datetime.fromisoformat(missing_date).date()
                    formatted_date = date_obj.strftime("%Y-%m-%d (%b %d)")

                    # Calculate days ago
                    days_ago = (yesterday - date_obj).days
                    details = f"Missing record ({days_ago} days ago)"

                    table_data.append(
                        [
                            "Missing Day",
                            formatted_date,
                            details,
                            0,  # Dummy ID
                            QColor(255, 182, 193),  # Light pink for missing days
                        ]
                    )
                except ValueError:
                    continue

            # Add duplicate days
            for date_str, count, step_values in duplicate_days:
                try:
                    date_obj = datetime.fromisoformat(date_str).date()
                    formatted_date = date_obj.strftime("%Y-%m-%d (%b %d)")

                    # Calculate days ago
                    days_ago = (yesterday - date_obj).days
                    details = f"{count} records: {step_values} ({days_ago} days ago)"

                    table_data.append(
                        [
                            "Duplicate Day",
                            formatted_date,
                            details,
                            0,  # Dummy ID
                            QColor(255, 255, 182),  # Light yellow for duplicate days
                        ]
                    )
                except ValueError:
                    continue

            # Sort by date (most recent issues first)
            table_data.sort(key=lambda x: x[1], reverse=True)

            if not table_data:
                # No issues found
                table_data = [
                    [
                        "✅ All Good",
                        "",
                        f"No missing or duplicate days found for {steps_exercise_name}",
                        0,  # Dummy ID
                        QColor(144, 238, 144),  # Light green
                    ]
                ]

            # Create model using the standard method
            self.models["statistics"] = self._create_colored_table_model(table_data, ["Issue Type", "Date", "Details"])
            self.tableView_statistics.setModel(self.models["statistics"])

            # Connect selection signal for statistics table
            self._connect_table_signals("statistics", self.on_statistics_selection_changed)

            # Configure header with mixed approach: interactive + stretch last
            header = self.tableView_statistics.horizontalHeader()
            # Set first columns to interactive (resizable)
            for i in range(header.count() - 1):
                header.setSectionResizeMode(i, header.ResizeMode.Interactive)
            # Set last column to stretch to fill remaining space
            header.setSectionResizeMode(header.count() - 1, header.ResizeMode.Stretch)
            # Set default column widths for resizable columns
            for i in range(header.count() - 1):
                self.tableView_statistics.setColumnWidth(i, 150)

            # Disable alternating row colors since we have custom colors
            self.tableView_statistics.setAlternatingRowColors(False)
            apply_stored_table_header_sort(self.tableView_statistics)

            # Update statistics AVIF
            self._update_statistics_avif()

        except Exception as e:
            message_box.warning(self, "Steps Check Error", f"Failed to check steps: {e}")
```

</details>

### ⚙️ Method `on_compare_last_months`

```python
def on_compare_last_months(self) -> None
```

Show comparison chart of exercise progress over the last few months.

Creates a chart showing cumulative exercise values for the selected exercise
over the last N months (where N is determined by spinBox_compare_last).
The current month is highlighted in red, while previous months are shown
in different shades of blue.

<details>
<summary>Code:</summary>

```python
def on_compare_last_months(self) -> None:
        exercise = self._get_selected_chart_exercise()
        exercise_type = self._get_selected_chart_type()
        months_count = self.spinBox_compare_last.value()

        if not exercise:
            # Clear chart before showing message
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "Please select an exercise")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Get exercise unit for Y-axis label
        exercise_unit = self.db_manager.get_exercise_unit(exercise)

        # Use local time for current date
        today = datetime.now(UTC).astimezone()

        monthly_data = []
        colors = []
        labels = []
        max_days_in_all_months = 0

        for i in range(months_count):
            # Compute approximate month start/end
            # Note: month stepping is approximate (30 days), kept to match original logic
            # Calculate month i months ago
            month_date = today.replace(day=1, hour=0, minute=0, second=0, microsecond=0)
            for _ in range(i):
                if month_date.month == 1:
                    month_date = month_date.replace(year=month_date.year - 1, month=12)
                else:
                    month_date = month_date.replace(month=month_date.month - 1)
            month_start = month_date.replace(day=1, hour=0, minute=0, second=0, microsecond=0)
            days_in_month = calendar.monthrange(month_start.year, month_start.month)[1]
            # Track maximum days across all months for X-axis range
            if i == 0:
                max_days_in_all_months = max(max_days_in_all_months, min(today.day, days_in_month))
                month_end = today
            else:
                max_days_in_all_months = max(max_days_in_all_months, days_in_month)
                last_day = days_in_month
                month_end = month_start.replace(day=last_day, hour=23, minute=59, second=59, microsecond=999999)

            # Format for DB
            date_from = month_start.strftime("%Y-%m-%d")
            date_to = month_end.strftime("%Y-%m-%d")

            # Query data
            rows = self.db_manager.get_exercise_chart_data(
                exercise_name=exercise,
                exercise_type=exercise_type if exercise_type != "All types" else None,
                date_from=date_from,
                date_to=date_to,
            )

            # Build cumulative data for this month
            cumulative_data = []
            if rows:
                cumulative_value = 0.0
                for date_str, value_str in rows:
                    try:
                        date_obj = datetime.fromisoformat(date_str).replace(tzinfo=UTC)
                        value = float(value_str)
                        cumulative_value += value
                        # Use day of month for X axis
                        day_of_month = date_obj.day
                        cumulative_data.append((day_of_month, cumulative_value))
                    except (ValueError, TypeError):
                        continue

                # Extend horizontally to the end-of-visualization day (cosmetic)
                if cumulative_data:
                    last_day = cumulative_data[-1][0]
                    last_value = cumulative_data[-1][1]
                    # Use actual number of days in the month
                    max_day = min(today.day, days_in_month) if i == 0 else days_in_month
                    if last_day < max_day:
                        cumulative_data.append((max_day, last_value))

            # IMPORTANT: append month entry even if it is empty
            monthly_data.append(cumulative_data)

            # Build label/color for every month regardless of data presence
            if i == 0:
                colors.append(chart_compare_current_color())
                labels.append(f"{month_start.strftime('%B %Y')} (Current)")
            else:
                colors.append(chart_series_color(i - 1))
                labels.append(f"{month_start.strftime('%B %Y')}")

        # In on_compare_last_months, right before the early return where 'all months are empty'
        if all(len(d) == 0 for d in monthly_data):
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "No data for the selected period")
            # Explicitly say last N months:
            months_count = self.spinBox_compare_last.value()
            self._set_no_data_info_label(f"No data for the last {months_count} months.")
            return

        # Clear existing chart
        self._clear_layout(self.verticalLayout_charts_content)

        # Create matplotlib figure
        fig = themed_figure(figsize=(12, 6), dpi=100)
        canvas = create_chart_canvas(fig)
        ax = fig.add_subplot(111)

        # Plot non-current months first
        current_month_data = None
        current_month_color = None
        current_month_label = None

        for i, (data, color, label) in enumerate(zip(monthly_data, colors, labels, strict=False)):
            if not data:
                continue

            x_values = [item[0] for item in data]
            y_values = [item[1] for item in data]

            if i == 0:
                # Defer current month (draw on top)
                current_month_data = (x_values, y_values)
                current_month_color = color
                current_month_label = label
                continue

            # Plot non-current months (calmer; label only in legend to avoid pile-up)
            ax.plot(
                x_values,
                y_values,
                color=color,
                linestyle="--",
                linewidth=CHART_LINEWIDTH,
                alpha=0.88,
                label=label,
                marker="o" if len(x_values) <= _COMPARE_MARKER_MAX_POINTS else None,
                markersize=CHART_MARKERSIZE,
            )

        # Plot current month last to appear on top
        if current_month_data:
            x_values, y_values = current_month_data
            ax.plot(
                x_values,
                y_values,
                color=current_month_color,
                linestyle="-",
                linewidth=CHART_LINEWIDTH_EMPHASIS,
                alpha=0.95,
                label=current_month_label,
                marker="o" if len(x_values) <= _COMPARE_MARKER_MAX_POINTS else None,
                markersize=CHART_MARKERSIZE,
            )

            # Annotate last point for current month only
            if x_values and y_values and current_month_label is not None:
                last_x = x_values[-1]
                last_y = y_values[-1]
                month_year = current_month_label.replace(" (Current)", "")
                value_str = f"{last_y:.1f}".rstrip("0").rstrip(".")
                label_text = f"{month_year}: {value_str}"

                ax.annotate(
                    label_text,
                    (last_x, last_y),
                    textcoords="offset points",
                    xytext=(0, 10),
                    ha="center",
                    **chart_annotation_style(),
                )

        # Customize plot
        ax.set_xlabel("Day of Month", fontsize=CHART_LABEL_FONTSIZE)
        y_label = f"Cumulative Value ({exercise_unit})" if exercise_unit else "Cumulative Value"
        ax.set_ylabel(y_label, fontsize=CHART_LABEL_FONTSIZE)

        chart_title = f"{exercise}"
        if exercise_type and exercise_type != "All types":
            chart_title += f" - {exercise_type}"
        chart_title += f" (Last {months_count} months comparison)"
        ax.set_title(chart_title, fontsize=CHART_TITLE_FONTSIZE, fontweight="bold")

        ax.legend(loc="upper left", fontsize=CHART_LEGEND_FONTSIZE)
        style_axes(ax)

        # X axis range and ticks - use maximum days across all months
        # Use at least 31 if we have data, otherwise use the actual max
        max_x_limit = max_days_in_all_months if max_days_in_all_months > 0 else 31
        ax.set_xlim(1, max_x_limit)
        ax.set_xticks(range(1, max_x_limit + 1, 2))

        finish_chart_layout(fig)
        self.verticalLayout_charts_content.addWidget(canvas, stretch=1)
        canvas.draw()

        # Add recommendations based on prepared monthly_data
        self._add_exercise_recommendations_to_label(exercise, exercise_type, monthly_data, months_count, exercise_unit)
```

</details>

### ⚙️ Method `on_compare_same_months`

```python
def on_compare_same_months(self) -> None
```

Show comparison chart of exercise progress for the same month across different years.

Creates a chart showing cumulative exercise values for the selected exercise
for the same month across different years. The current year is highlighted in red,
while previous years are shown in different colors.

<details>
<summary>Code:</summary>

```python
def on_compare_same_months(self) -> None:
        exercise = self._get_selected_chart_exercise()
        exercise_type = self._get_selected_chart_type()
        years_count = self.spinBox_compare_last.value()

        if not exercise:
            # Clear existing chart before showing no data message
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "Please select an exercise")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Get exercise unit for Y-axis label
        exercise_unit = self.db_manager.get_exercise_unit(exercise)

        # Get selected month and current year
        selected_month_index = self.comboBox_compare_same_months.currentIndex()
        selected_month_index = max(selected_month_index, 0)  # Default to January if nothing selected

        today = datetime.now(UTC).astimezone()
        selected_month = selected_month_index + 1  # Convert 0-11 to 1-12
        current_year = today.year

        # Get data for each year
        yearly_data = []
        colors = []
        labels = []

        for _i in range(years_count):
            # Calculate year
            year = current_year - _i

            # Calculate start and end of the same month for this year
            month_start = datetime(year, selected_month, 1, tzinfo=UTC)
            last_day = calendar.monthrange(month_start.year, month_start.month)[1]
            month_end = month_start.replace(day=last_day, hour=23, minute=59, second=59, microsecond=999999)

            # For current year, limit to today only if we're in the selected month or past it
            if year == current_year:
                # Check if the selected month has already started this year
                if today.month >= selected_month:
                    # If we're in the selected month, limit to today
                    if today.month == selected_month:
                        month_end = today
                else:
                    # If the selected month hasn't started yet this year, skip this year
                    continue

            # Format dates for database query
            date_from = month_start.strftime("%Y-%m-%d")
            date_to = month_end.strftime("%Y-%m-%d")

            # Get exercise data for this month
            rows = self.db_manager.get_exercise_chart_data(
                exercise_name=exercise,
                exercise_type=exercise_type if exercise_type != "All types" else None,
                date_from=date_from,
                date_to=date_to,
            )

            if rows:
                # Convert to datetime objects and calculate cumulative values
                cumulative_data = []
                cumulative_value = 0.0

                for date_str, value_str in rows:
                    try:
                        date_obj = datetime.fromisoformat(date_str).replace(tzinfo=UTC)
                        value = float(value_str)
                        cumulative_value += value

                        # Calculate day of month (1-31) for x-axis
                        day_of_month = date_obj.day
                        cumulative_data.append((day_of_month, cumulative_value))
                    except (ValueError, TypeError):
                        continue

                if cumulative_data:
                    # Extend the line horizontally to the end of the month if needed
                    last_day_point = cumulative_data[-1][0] if cumulative_data else 1
                    last_value = cumulative_data[-1][1] if cumulative_data else 0.0
                    days_in_month = calendar.monthrange(year, selected_month)[1]

                    # For current year in the selected month, extend to today; never past real month length
                    if year == current_year and today.month == selected_month:
                        max_day = min(today.day, days_in_month)
                    else:
                        max_day = days_in_month

                    # Add horizontal extension if needed
                    if last_day_point < max_day:
                        cumulative_data.append((max_day, last_value))

                    yearly_data.append(cumulative_data)

                    # Determine color based on whether it's current year or not
                    if year == current_year:
                        colors.append(chart_compare_current_color())
                        labels.append(f"{month_start.strftime('%B %Y')} (Current)")
                    else:
                        colors.append(chart_series_color(max(len(yearly_data) - 1, 0)))
                        labels.append(f"{month_start.strftime('%B %Y')}")

        # In on_compare_same_months, right before early return on 'not yearly_data'
        if not yearly_data:
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "No data for the selected period")
            years_count = self.spinBox_compare_last.value()
            # Tailored message for 'same months' mode:
            selected_month_name = self.comboBox_compare_same_months.currentText()
            self._set_no_data_info_label(f"No data for {selected_month_name.lower()} in the last {years_count} years.")
            return

        # Clear existing chart
        self._clear_layout(self.verticalLayout_charts_content)

        # Create matplotlib figure
        fig = themed_figure(figsize=(12, 6), dpi=100)
        canvas = create_chart_canvas(fig)
        ax = fig.add_subplot(111)

        # Plot each year's data
        # First, plot all non-current years (to ensure current year appears on top)
        current_year_data = None
        current_year_color = None
        current_year_label = None

        for _i, (data, color, label) in enumerate(zip(yearly_data, colors, labels, strict=False)):
            if data:
                x_values = [item[0] for item in data]
                y_values = [item[1] for item in data]

                # Check if this is the current year by looking at the label
                is_current_year = "(Current)" in label

                if is_current_year:
                    # Store current year data to plot last
                    current_year_data = (x_values, y_values)
                    current_year_color = color
                    current_year_label = label
                    continue

                ax.plot(
                    x_values,
                    y_values,
                    color=color,
                    linestyle="--",
                    linewidth=CHART_LINEWIDTH,
                    alpha=0.88,
                    label=label,
                    marker="o" if len(x_values) <= _COMPARE_MARKER_MAX_POINTS else None,
                    markersize=CHART_MARKERSIZE,
                )

        # Now plot the current year last (so it appears on top)
        if current_year_data:
            x_values, y_values = current_year_data

            ax.plot(
                x_values,
                y_values,
                color=current_year_color,
                linestyle="-",
                linewidth=CHART_LINEWIDTH_EMPHASIS,
                alpha=0.95,
                label=current_year_label,
                marker="o" if len(x_values) <= _COMPARE_MARKER_MAX_POINTS else None,
                markersize=CHART_MARKERSIZE,
            )

            if x_values and y_values and current_year_label is not None:
                last_x = x_values[-1]
                last_y = y_values[-1]
                month_year = current_year_label.replace(" (Current)", "")
                value_str = f"{last_y:.1f}".rstrip("0").rstrip(".")
                label_text = f"{month_year}: {value_str}"

                ax.annotate(
                    label_text,
                    (last_x, last_y),
                    textcoords="offset points",
                    xytext=(0, 10),
                    ha="center",
                    **chart_annotation_style(),
                )

        # Customize plot
        ax.set_xlabel("Day of Month", fontsize=CHART_LABEL_FONTSIZE)
        y_label = f"Cumulative Value ({exercise_unit})" if exercise_unit else "Cumulative Value"
        ax.set_ylabel(y_label, fontsize=CHART_LABEL_FONTSIZE)

        # Build title
        selected_month_name = self.comboBox_compare_same_months.currentText()
        chart_title = f"{exercise}"
        if exercise_type and exercise_type != "All types":
            chart_title += f" - {exercise_type}"
        chart_title += f" ({selected_month_name} comparison - last {years_count} years)"
        ax.set_title(chart_title, fontsize=CHART_TITLE_FONTSIZE, fontweight="bold")

        ax.legend(loc="upper left", fontsize=CHART_LEGEND_FONTSIZE)
        style_axes(ax)

        days_in_selected_month = calendar.monthrange(current_year, selected_month)[1]
        ax.set_xlim(1, days_in_selected_month)
        ax.set_xticks(range(1, days_in_selected_month + 1, 2))

        finish_chart_layout(fig)
        self.verticalLayout_charts_content.addWidget(canvas, stretch=1)
        canvas.draw()

        # Add same months recommendations to label_chart_info
        self._add_same_months_recommendations_to_label(exercise, exercise_type, exercise_unit, yearly_data, years_count)
```

</details>

### ⚙️ Method `on_edit_dumbbell_weights`

```python
def on_edit_dumbbell_weights(self) -> None
```

Edit the template dumbbell weights, then sync them to matching exercises.

<details>
<summary>Code:</summary>

```python
def on_edit_dumbbell_weights(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return
        template_id = self._get_dumbbell_template_exercise_id()
        if template_id is None:
            return
        specs = self.db_manager.get_exercise_weight_type_specs(template_id)
        used_names = {spec.name for spec in specs if self.db_manager.count_process_records_for_type_name(spec.name) > 0}
        drafts = [
            WeightDraft(
                original_name=spec.name,
                name=spec.name,
                calories_modifier=spec.calories_modifier,
                name_local=spec.name_local,
            )
            for spec in specs
        ]
        dialog = DumbbellWeightsDialog(self, drafts, used_names=used_names)
        if dialog.exec() != dialog.DialogCode.Accepted:
            return
        plan = build_weight_edit_plan(dialog.drafts(), [spec.name for spec in specs])
        if isinstance(plan, str):
            message_box.warning(self, "Edit dumbbell weights", plan)
            return
        blocked = blocked_weight_deletes(plan.to_delete, used_names)
        if blocked:
            message_box.warning(
                self,
                "Edit dumbbell weights",
                "These weights are used in sets and cannot be deleted: " + ", ".join(blocked),
            )
            return
        if not self._apply_dumbbell_weight_edit_plan(plan, template_id):
            message_box.warning(self, "Edit dumbbell weights", "Failed to save dumbbell weights.")
            return
        self._mark_exercises_changed()
        added = self._sync_dumbbell_weight_types(notify=False)
        self.update_all()
        if added:
            message_box.information(
                self,
                "Edit dumbbell weights",
                f"Saved. Added {added} dumbbell weight type(s) to matching exercises.",
            )
            return
        message_box.information(self, "Edit dumbbell weights", "Dumbbell weights saved.")
```

</details>

### ⚙️ Method `on_exercise_selection_changed_list`

```python
def on_exercise_selection_changed_list(self) -> None
```

Handle exercise selection change in the list view.

<details>
<summary>Code:</summary>

```python
def on_exercise_selection_changed_list(self) -> None:
        exercise = self._get_current_selected_exercise()
        if not exercise:
            self.comboBox_type.setEnabled(False)
            refresh_exercise_state_label(self, None)
            self.label_unit.setText("")
            self.label_last_date_count_today.setText("")
            self._apply_count_input_mode("")
            self._update_fitness_status_bar()
            return

        # Check if database manager is available and connection is open
        if not self._validate_database_connection():
            logger.warning("Database manager not available or connection not open")
            self.comboBox_type.setEnabled(False)
            refresh_exercise_state_label(self, None)
            self.label_exercise.setText("Database error")
            self.label_unit.setText("")
            self.label_last_date_count_today.setText("")
            self._apply_count_input_mode("")
            self._update_fitness_status_bar()
            return

        # Update exercise name label
        refresh_exercise_state_label(
            self,
            format_favorite_exercise_label(
                exercise,
                favorite=exercise in (self.db_manager.get_favorite_exercise_names() if self.db_manager else set()),
                dumbbell=exercise in self._cached_dumbbell_exercise_names(),
            ),
        )

        # Check if a new AVIF needs to be loaded
        if self.avif_manager:
            current_avif_exercise = self.avif_manager.get_current_exercise("main")
            if current_avif_exercise != exercise:
                self._load_exercise_avif(exercise, "main")

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            ex_id = self.db_manager.get_id("exercises", "name", exercise)
            if ex_id is None:
                logger.info("%s", f"Exercise '{exercise}' not found in database")
                self.comboBox_type.setEnabled(False)
                self.label_unit.setText("")
                self.label_last_date_count_today.setText("")
                self._apply_count_input_mode("")
                self._update_fitness_status_bar()
                return

            # Get exercise unit and display it in separate label
            unit = self.db_manager.get_exercise_unit(exercise)
            self.label_unit.setText(unit)
            self._apply_count_input_mode(unit)

            # Get last exercise date (regardless of type)
            last_date = self.db_manager.get_last_exercise_date(ex_id)

            # Get total value for today
            total_today = self.db_manager.get_exercise_total_today(ex_id)

            # Format the date and count text for separate label
            date_parts = []

            if last_date:
                try:
                    date_obj = datetime.fromisoformat(last_date).replace(tzinfo=UTC)
                    formatted_date = date_obj.strftime("%b %d, %Y")  # e.g., "Dec 13, 2025"
                    date_parts.append(f"Last: {formatted_date}")
                except ValueError:
                    date_parts.append(f"Last: {last_date}")
            else:
                date_parts.append("Last: Never")

            # Add today's total if it's greater than 0
            if total_today > 0:
                # Format total based on whether it's an integer or float
                if total_today == int(total_today):
                    total_text = f"Today: {int(total_today)} {unit}"
                else:
                    total_text = f"Today: {total_today:.1f} {unit}"
                date_parts.append(total_text)

            # Join parts with comma and space
            self.label_last_date_count_today.setText(", ".join(date_parts))
            self._update_fitness_status_bar()

            # Get all types for this exercise
            types = self.db_manager.get_exercise_types(ex_id)

            # Find the most recently used type and value for this exercise
            try:
                last_type = ""
                last_value = ""
                last_record = self.db_manager.get_last_exercise_record(ex_id)
                if last_record:
                    last_type, last_value = last_record

                selected_type = default_exercise_type(
                    types,
                    preferred="",
                    last_used=last_type,
                    type_required=self.db_manager.is_exercise_type_required(ex_id),
                )
                set_combo_plain_items(
                    self.comboBox_type,
                    types,
                    leading_empty=True,
                    select=selected_type,
                )
                self.comboBox_type.setEnabled(len(types) > 0)

                if last_record:
                    # Set spinBox_count value based on exercise _id
                    if ex_id == self.id_steps:  # Steps exercise - set to 0 (empty)
                        self._set_count_value(0)

                        # For Steps exercise, set date to first day without records
                        current_date = self.dateEdit.date()
                        today = QDate.currentDate()
                        if current_date == today:
                            first_empty_date = self._get_first_day_without_steps_record(ex_id)
                            self.dateEdit.setDate(first_empty_date)
                    else:  # Other exercises - use last value
                        try:
                            value = int(float(last_value))
                            self._set_count_value(value)
                        except (ValueError, TypeError):
                            # If conversion fails, keep default value
                            logger.exception(
                                "Could not convert last value '%s' to int for exercise '%s'",
                                last_value,
                                exercise,
                            )
                elif ex_id == self.id_steps:  # Steps exercise - set to 0 (empty)
                    self._set_count_value(0)

                    # For Steps exercise, set date to first day without records
                    current_date = self.dateEdit.date()
                    today = QDate.currentDate()
                    if current_date == today:
                        first_empty_date = self._get_first_day_without_steps_record(ex_id)
                        self.dateEdit.setDate(first_empty_date)

            except Exception:
                logger.exception("%s", f"Error getting last exercise record for '{exercise}'")
                # Continue without setting last values

        except Exception:
            logger.exception("Error in exercise selection changed")
            self.comboBox_type.setEnabled(False)
            self.label_unit.setText("Error loading data")
            self.label_last_date_count_today.setText("Error loading data")
            self._apply_count_input_mode("")
            self._update_fitness_status_bar()

        if exercise:
            # Sync selection across widgets
            self._sync_exercise_selection(exercise, source="list")

            # Move focus to spinBox_count and select all text (not while typing a filter)
            if not self._suppress_exercise_count_focus:
                QTimer.singleShot(0, self._focus_and_select_spinbox_count)
```

</details>

### ⚙️ Method `on_exercise_type_changed`

```python
def on_exercise_type_changed(self, _index: int = -1) -> None
```

Handle exercise type combobox selection change and sync with statistics.

Args:

- `_index` (`int`): Index from Qt signal (ignored, but required for signal compatibility). Defaults to `-1`.

<details>
<summary>Code:</summary>

```python
def on_exercise_type_changed(self, _index: int = -1) -> None:
        # Get current exercise from list view
        current_exercise = self._get_current_selected_exercise()
        if not current_exercise:
            return

        # Update statistics exercise combobox if statistics tab is initialized
        if hasattr(self, "_statistics_initialized"):
            # Block signals to prevent recursive updates
            self.comboBox_records_select_exercise.blockSignals(True)  # noqa: FBT003

            # Find and select the current exercise in statistics combobox
            index = self.comboBox_records_select_exercise.findText(current_exercise)
            if index >= 0:
                self.comboBox_records_select_exercise.setCurrentIndex(index)

            # Unblock signals
            self.comboBox_records_select_exercise.blockSignals(False)  # noqa: FBT003
```

</details>

### ⚙️ Method `on_export_csv`

```python
def on_export_csv(self) -> None
```

Save the process table as CSV (Excel is also offered in the dialog).

<details>
<summary>Code:</summary>

```python
def on_export_csv(self) -> None:
        self._export_named_table("process", prefer="csv")
```

</details>

### ⚙️ Method `on_export_excel`

```python
def on_export_excel(self) -> None
```

Save the process table as Excel (CSV is also offered in the dialog).

<details>
<summary>Code:</summary>

```python
def on_export_excel(self) -> None:
        self._export_named_table("process", prefer="xlsx")
```

</details>

### ⚙️ Method `on_fitness_add_by_voice`

```python
def on_fitness_add_by_voice(self) -> None
```

Record speech, transcribe via BotHub, convert to set TSV, then open preview dialog.

<details>
<summary>Code:</summary>

```python
def on_fitness_add_by_voice(self) -> None:
        self._run_fitness_add_by_voice()
```

</details>

### ⚙️ Method `on_open_exercise_image_lightbox`

```python
def on_open_exercise_image_lightbox(self) -> None
```

Open the selected exercise AVIF in a window-sized lightbox.

<details>
<summary>Code:</summary>

```python
def on_open_exercise_image_lightbox(self) -> None:
        self._open_exercise_media_lightbox()
```

</details>

### ⚙️ Method `on_open_exercise_images_folder`

```python
def on_open_exercise_images_folder(self) -> None
```

Open the `fitness_img` folder that stores exercise AVIF media.

<details>
<summary>Code:</summary>

```python
def on_open_exercise_images_folder(self) -> None:
        img_dir = self._resolve_exercise_images_dir()
        if img_dir is None:
            message_box.warning(
                self,
                "Exercise Images",
                "Exercise images folder path is not available.",
            )
            return
        try:
            img_dir.mkdir(parents=True, exist_ok=True)
            h.file.open_file_or_folder(img_dir)
        except OSError as exc:
            message_box.warning(self, "Exercise Images", f"Could not open folder:\n{exc}")
```

</details>

### ⚙️ Method `on_process_selection_changed`

```python
def on_process_selection_changed(self, current: QModelIndex, _previous: QModelIndex) -> None
```

Handle process table selection change and update form fields.

Updates the form fields (exercise, quantity, type, AVIF image) based on
the currently selected process record in the table.

Args:

- `current` (`QModelIndex`): Currently selected index.
- `_previous` (`QModelIndex`): Previously selected index.

<details>
<summary>Code:</summary>

```python
def on_process_selection_changed(self, current: QModelIndex, _previous: QModelIndex) -> None:
        if not current.isValid():
            # If no selection, keep current form state
            return
        if bool(current.data(IS_DAY_HEADER_ROLE)) or bool(current.data(IS_MONTH_HEADER_ROLE)):
            return

        try:
            source_index, source_model = map_process_index_to_source(current)
            if not source_index.isValid() or source_model is None:
                return

            row = source_index.row()
            exercise_name = parse_exercise_display_name(source_model.data(source_model.index(row, 0)) or "")
            type_name = source_model.data(source_model.index(row, 1)) or ""
            value_with_unit = source_model.data(source_model.index(row, 2)) or ""
            value_str = value_with_unit.split()[0] if value_with_unit else "0"

            if exercise_name:
                self._select_exercise_in_list(exercise_name)
                QTimer.singleShot(
                    50, lambda: self._update_form_from_process_selection(exercise_name, type_name, value_str)
                )

        except Exception:
            logger.exception("Error in process selection changed")
```

</details>

### ⚙️ Method `on_radio_button_changed`

```python
def on_radio_button_changed(self) -> None
```

Handle radio button selection change in chart type group.

<details>
<summary>Code:</summary>

```python
def on_radio_button_changed(self) -> None:
        btn = self.sender()
        if isinstance(btn, QRadioButton) and not btn.isChecked():
            return
        self._sync_fitness_chart_toolbar_mode()
        self._schedule_chart_update(50)
```

</details>

### ⚙️ Method `on_refresh_statistics`

```python
def on_refresh_statistics(self) -> None
```

Populate the statistics table view with records data using database manager.

<details>
<summary>Code:</summary>

```python
def on_refresh_statistics(self) -> None:
        # Set current mode to records
        self.current_statistics_mode = "records"

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Clear any existing spans before creating new view
            self.tableView_statistics.clearSpans()

            # Get selected exercise from comboBox_records_select_exercise
            selected_exercise = self.comboBox_records_select_exercise.currentText()
            record_count = self.spinBox_record_count.value()

            local_now = datetime.now(UTC).astimezone()
            one_year_ago_str = (local_now - timedelta(days=365)).strftime("%Y-%m-%d")

            # Top-N per exercise/type in SQL; loading the full process table here was
            # the main statistics-tab cost on large databases.
            rows = self.db_manager.get_filtered_statistics_data(
                exercise_name=selected_exercise or None,
                limit=record_count,
            )
            year_rows = self.db_manager.get_filtered_statistics_data(
                exercise_name=selected_exercise or None,
                limit=record_count,
                date_from=one_year_ago_str,
            )

            if not rows:
                # If no data, show empty table
                empty_model = QStandardItemModel()
                empty_model.setHorizontalHeaderLabels(
                    [
                        "Exercise",
                        "Type",
                        "All-Time Value",
                        "All-Time Unit",
                        "All-Time Date",
                        "Year Value",
                        "Year Unit",
                        "Year Date",
                    ]
                )
                self.tableView_statistics.setModel(empty_model)
                self.models["statistics"] = None  # Clear the model reference

                # Set up stretching for empty table too
                header = self.tableView_statistics.horizontalHeader()
                header.setSectionResizeMode(0, header.ResizeMode.Stretch)  # Exercise - stretches
                header.setSectionResizeMode(1, header.ResizeMode.Stretch)  # Type - stretches
                header.setSectionResizeMode(2, header.ResizeMode.ResizeToContents)  # All-Time Value - compact
                header.setSectionResizeMode(3, header.ResizeMode.ResizeToContents)  # All-Time Unit - compact
                header.setSectionResizeMode(4, header.ResizeMode.Stretch)  # All-Time Date - stretches
                header.setSectionResizeMode(5, header.ResizeMode.ResizeToContents)  # Year Value - compact
                header.setSectionResizeMode(6, header.ResizeMode.ResizeToContents)  # Year Unit - compact
                header.setSectionResizeMode(7, header.ResizeMode.Stretch)  # Year Date - stretches
                header.setStretchLastSection(False)

                # Update statistics AVIF
                self._update_statistics_avif()
                return

            # Calculate key date boundaries relative to local time
            today_date = local_now.date()
            yesterday_date = today_date - timedelta(days=1)
            thirty_days_ago = today_date - timedelta(days=30)
            year_days_ago = today_date - timedelta(days=365)

            today = today_date.strftime("%Y-%m-%d")
            yesterday = yesterday_date.strftime("%Y-%m-%d")

            # Group data by exercise and type combination
            grouped: defaultdict[str, list[tuple]] = defaultdict(list)
            grouped_year: defaultdict[str, list[tuple]] = defaultdict(list)

            for ex_name, tp_name, val, record_date in rows:
                _key = f"{ex_name} {tp_name}".strip()
                grouped[_key].append((ex_name, tp_name, val, record_date))

            for ex_name, tp_name, val, record_date in year_rows:
                _key = f"{ex_name} {tp_name}".strip()
                grouped_year[_key].append((ex_name, tp_name, val, record_date))

            # Prepare table data
            table_data = []
            span_info = []

            def _decorate_record_date(date_str: str, *, include_last_year_marker: bool = True) -> str:
                """Decorate record date with recency markers."""
                if not date_str:
                    return ""

                if date_str == today:
                    return f"{date_str} ← 🏆TODAY 📅"
                if date_str == yesterday:
                    return f"{date_str} ← 🏆YESTERDAY 📅"

                try:
                    record_date = datetime.fromisoformat(date_str).date()
                except ValueError:
                    return date_str

                if record_date >= thirty_days_ago:
                    return f"{date_str} ← 🏆LAST 30 DAYS 📅"
                if include_last_year_marker and record_date >= year_days_ago:
                    return f"{date_str} ← 🏆LAST 365 DAYS 📅"

                return date_str

            # Define base column colors
            base_column_colors = [
                QColor(240, 248, 255),  # Exercise column - Alice Blue
                QColor(248, 255, 240),  # Type column - Honeydew
                QColor(255, 248, 240),  # All-Time Value column - Seashell
                QColor(255, 248, 240),  # All-Time Unit column - Seashell
                QColor(255, 248, 240),  # All-Time Date column - Seashell
                QColor(248, 240, 255),  # Year Value column - Lavender
                QColor(248, 240, 255),  # Year Unit column - Lavender
                QColor(248, 240, 255),  # Year Date column - Lavender
            ]

            current_row = 0

            # One lookup for the whole table; per-row lookups cost two queries per row.
            exercise_units = self.db_manager.get_exercise_units()

            for exercise_group_index, (_key, entries) in enumerate(grouped.items()):
                # Sort all-time entries: first by value (descending), then by date (descending)
                entries.sort(key=lambda x: (x[2], x[3]), reverse=True)

                # Get year entries for this group and sort the same way
                year_entries = grouped_year.get(_key, [])
                year_entries.sort(key=lambda x: (x[2], x[3]), reverse=True)

                group_start_row = current_row

                # Determine if this exercise group should be light (even) or dark (odd)
                is_light_group = exercise_group_index % 2 == 0

                # Determine how many rows we need (max of both groups, up to spinBox_record_count value)
                record_count = self.spinBox_record_count.value()
                max_rows = min(max(len(entries), len(year_entries)), record_count)

                for i in range(max_rows):
                    # Get all-time data if available
                    if i < len(entries):
                        ex_name, tp_name, val, record_date = entries[i]
                        unit = exercise_units.get(ex_name, "times")
                        val_str = f"{val:g}"
                        date_display = _decorate_record_date(record_date)
                    else:
                        ex_name, tp_name = entries[0][:2] if entries else ("", "")
                        unit = ""
                        val_str = ""
                        date_display = ""

                    # Get year data if available
                    if i < len(year_entries):
                        _, _, year_val, year_date = year_entries[i]
                        year_unit = exercise_units.get(ex_name, "times") if ex_name else ""
                        year_val_str = f"{year_val:g}"
                        year_date_display = _decorate_record_date(year_date, include_last_year_marker=False)
                    else:
                        year_val_str = ""
                        year_unit = ""
                        year_date_display = ""

                    # For the first row of each group, include exercise and type names
                    # For subsequent rows, use empty strings (they will be spanned)
                    if i == 0:
                        exercise_display = format_favorite_exercise_label(
                            ex_name,
                            favorite=False,
                            dumbbell=ex_name in self._cached_dumbbell_exercise_names(),
                        )
                        type_display = tp_name or ""
                    else:
                        exercise_display = ""
                        type_display = ""

                    # Add row to table data
                    table_data.append(
                        [
                            exercise_display,
                            type_display,
                            val_str,
                            unit,
                            date_display,
                            year_val_str,
                            year_unit,
                            year_date_display,
                            is_light_group,  # Group brightness flag
                        ]
                    )

                    current_row += 1

                # Store span information for this group
                if max_rows > 1:
                    span_info.append((group_start_row, max_rows, ex_name, tp_name or ""))

            # Create and populate model
            model = QStandardItemModel()
            model.setHorizontalHeaderLabels(
                [
                    "Exercise",
                    "Type",
                    "All-Time Value",
                    "All-Time Unit",
                    "All-Time Date",
                    "Year Value",
                    "Year Unit",
                    "Year Date",
                ]
            )

            for row_data in table_data:
                items = []
                is_light_group = row_data[8]  # Group brightness flag

                # Create items for all columns except the brightness flag
                for col_idx, value in enumerate(row_data[:8]):  # Only first 8 elements (exclude flag)
                    item = QStandardItem(str(value))

                    # Get base column color
                    base_color = base_column_colors[col_idx]

                    # Modify color based on exercise group brightness
                    if is_light_group:
                        # Light group - use base color as is
                        final_color = base_color
                    else:
                        # Dark group - make color darker
                        final_color = QColor(
                            int(base_color.red() * 0.85), int(base_color.green() * 0.85), int(base_color.blue() * 0.85)
                        )

                    set_readable_cell_fill(item, final_color, band_index=0 if is_light_group else 1)

                    # For "TODAY" or "YESTERDAY" entries, make text bold
                    if any(marker in str(value) for marker in ("TODAY", "YESTERDAY", "LAST 30 DAYS", "LAST 365 DAYS")):
                        font = item.font()
                        font.setBold(True)
                        item.setFont(font)

                    items.append(item)

                model.appendRow(items)

            # Set model to table view
            self.tableView_statistics.setModel(model)
            self.models["statistics"] = None  # Clear the model reference since it's not a proxy model

            # Connect selection signal for statistics table
            selection_model = self.tableView_statistics.selectionModel()
            if selection_model:
                selection_model.currentRowChanged.connect(self.on_statistics_selection_changed)

            # Apply spans after setting the model
            for start_row, row_count, exercise_name, type_name in span_info:
                # Always span the Exercise column (column 0)
                self.tableView_statistics.setSpan(start_row, 0, row_count, 1)

                # Always span the Type column (column 1)
                self.tableView_statistics.setSpan(start_row, 1, row_count, 1)

                # Determine if this group is light or dark for spanned cells
                is_light_for_span = table_data[start_row][8]

                # Set the text for the spanned cells with proper background
                exercise_item = QStandardItem(
                    format_favorite_exercise_label(
                        exercise_name,
                        favorite=False,
                        dumbbell=exercise_name in self._cached_dumbbell_exercise_names(),
                    )
                )
                type_item = QStandardItem(type_name)

                if is_light_for_span:
                    set_readable_cell_fill(exercise_item, base_column_colors[0], band_index=0)
                    set_readable_cell_fill(type_item, base_column_colors[1], band_index=0)
                else:
                    dark_exercise_color = QColor(
                        int(base_column_colors[0].red() * 0.85),
                        int(base_column_colors[0].green() * 0.85),
                        int(base_column_colors[0].blue() * 0.85),
                    )
                    dark_type_color = QColor(
                        int(base_column_colors[1].red() * 0.85),
                        int(base_column_colors[1].green() * 0.85),
                        int(base_column_colors[1].blue() * 0.85),
                    )
                    set_readable_cell_fill(exercise_item, dark_exercise_color, band_index=1)
                    set_readable_cell_fill(type_item, dark_type_color, band_index=1)

                model.setItem(start_row, 0, exercise_item)
                model.setItem(start_row, 1, type_item)

            # Custom column width setup for statistics table
            header = self.tableView_statistics.horizontalHeader()

            # Set specific resize modes for each column
            header.setSectionResizeMode(0, header.ResizeMode.Interactive)  # Exercise - fixed width, resizable
            header.setSectionResizeMode(1, header.ResizeMode.Interactive)  # Type - fixed width, resizable
            header.setSectionResizeMode(2, header.ResizeMode.ResizeToContents)  # All-Time Value - compact
            header.setSectionResizeMode(3, header.ResizeMode.ResizeToContents)  # All-Time Unit - compact
            header.setSectionResizeMode(4, header.ResizeMode.Interactive)  # All-Time Date - fixed width, resizable
            header.setSectionResizeMode(5, header.ResizeMode.ResizeToContents)  # Year Value - compact
            header.setSectionResizeMode(6, header.ResizeMode.ResizeToContents)  # Year Unit - compact
            header.setSectionResizeMode(7, header.ResizeMode.Stretch)  # Year Date - stretches to fill remaining

            # Set specific widths for columns
            self.tableView_statistics.setColumnWidth(0, 120)  # Exercise - shorter
            self.tableView_statistics.setColumnWidth(1, 100)  # Type - shorter
            self.tableView_statistics.setColumnWidth(2, 80)  # All-Time Value - compact
            self.tableView_statistics.setColumnWidth(3, 60)  # All-Time Unit - compact
            self.tableView_statistics.setColumnWidth(4, 200)  # All-Time Date - wider
            self.tableView_statistics.setColumnWidth(5, 80)  # Year Value - compact
            self.tableView_statistics.setColumnWidth(6, 60)  # Year Unit - compact
            # Year Date column (7) will stretch to fill remaining space

            # Disable automatic last section stretching since we set it manually
            header.setStretchLastSection(True)

            # Set minimum widths for compact columns to ensure readability
            self.tableView_statistics.setColumnWidth(2, 80)  # All-Time Value
            self.tableView_statistics.setColumnWidth(3, 60)  # All-Time Unit
            self.tableView_statistics.setColumnWidth(5, 80)  # Year Value
            self.tableView_statistics.setColumnWidth(6, 60)  # Year Unit

            # Disable alternating row colors since we have custom colors
            self.tableView_statistics.setAlternatingRowColors(False)
            apply_stored_table_header_sort(self.tableView_statistics)

            # Update statistics AVIF
            self._update_statistics_avif()

            # Trigger initial AVIF load for first row if no selection
            QTimer.singleShot(100, self._update_statistics_avif)

        except Exception as e:
            message_box.warning(self, "Statistics Error", f"Failed to load statistics: {e}")
```

</details>

### ⚙️ Method `on_select_exercise_button_clicked`

```python
def on_select_exercise_button_clicked(self) -> None
```

Open a modal dialog to select an exercise with AVIF previews.

<details>
<summary>Code:</summary>

```python
def on_select_exercise_button_clicked(self) -> None:
        selected = self._open_select_exercise_dialog()
        if not selected:
            return
        selected_exercise = selected[0]
        if not self._select_exercise_in_list(selected_exercise):
            self._update_comboboxes(selected_exercise=selected_exercise)

        # Programmatic selection may not emit currentChanged (e.g. same row re-selected)
        self.on_exercise_selection_changed_list()

        selection_model = self.listView_exercises.selectionModel()
        if selection_model:
            current_index = selection_model.currentIndex()
            if current_index.isValid():
                self.listView_exercises.scrollTo(
                    current_index,
                    QAbstractItemView.ScrollHint.PositionAtCenter,
                )
```

</details>

### ⚙️ Method `on_show_exercise_goal_recommendations`

```python
def on_show_exercise_goal_recommendations(self) -> None
```

Show exercise goal recommendations for all exercises in the statistics table.

This method generates a table showing goal recommendations for each exercise
based on the compare_last functionality, displaying how much more is needed
to reach previous month's goals and maximum goals over the last N months.

<details>
<summary>Code:</summary>

```python
def on_show_exercise_goal_recommendations(self) -> None:
        # Set current mode to exercise_goal_recommendations
        self.current_statistics_mode = "exercise_goal_recommendations"

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Clear any existing spans from previous statistics view
            self.tableView_statistics.clearSpans()

            # Get all exercises from database
            exercises_data = self.db_manager.get_all_exercises()

            if not exercises_data:
                # If no exercises, show empty table
                empty_model = QStandardItemModel()
                empty_model.setHorizontalHeaderLabels(
                    [
                        "Exercise",
                        "Unit",
                        "Current Progress",
                        "Last Month Goal",
                        "Max Goal",
                        "Remaining to Last Month",
                        "Remaining to Max",
                        "Daily Needed (Last Month)",
                        "Daily Needed (Max)",
                    ]
                )
                self.tableView_statistics.setModel(empty_model)
                self.models["statistics"] = None

                # Configure header
                header = self.tableView_statistics.horizontalHeader()
                for i in range(header.count() - 1):
                    header.setSectionResizeMode(i, header.ResizeMode.Interactive)
                header.setSectionResizeMode(header.count() - 1, header.ResizeMode.Stretch)
                for i in range(header.count() - 1):
                    self.tableView_statistics.setColumnWidth(i, 150)

                self._update_statistics_avif()
                return

            # Get months count from spinBox_compare_last
            months_count = self.spinBox_compare_last.value()

            # One query for the whole catalog; per-exercise queries here cost
            # len(exercises) * months_count round-trips.
            monthly_data_by_exercise = self._get_monthly_data_for_exercises(
                [str(record[1]) for record in exercises_data],
                months_count,
            )

            # Generate recommendations for each exercise
            table_data = []

            for exercise_record in exercises_data:
                # Extract exercise data from the record [_id, name, unit, is_type_required, calories_per_unit]
                exercise_name = exercise_record[1]  # name is at index 1
                exercise_unit = exercise_record[2]  # unit is at index 2
                unit_text = f" {exercise_unit}" if exercise_unit else ""

                try:
                    monthly_data = monthly_data_by_exercise.get(str(exercise_name), [])

                    if not monthly_data or not any(month_data for month_data in monthly_data):
                        # No data for this exercise
                        table_data.append(
                            [
                                exercise_name,
                                exercise_unit or "",
                                "0",
                                "No data",
                                "No data",
                                "N/A",
                                "N/A",
                                "N/A",
                                "N/A",
                                3,  # Dark red - no data
                            ]
                        )
                        continue

                    # Calculate goals and recommendations
                    recommendations = self._calculate_exercise_recommendations(
                        exercise_name, monthly_data, months_count, exercise_unit
                    )

                    # Determine exercise status for color coding
                    # 0 = green (all goals achieved), 1 = orange (incomplete goals),
                    # 2 = yellow (no records in current and previous month), 3 = dark red (no data)
                    if recommendations["last_month_value"] <= 0 and recommendations["max_value"] <= 0:
                        color_priority = 3  # Dark red - no data
                    elif recommendations["remaining_to_last_month"] <= 0 and recommendations["remaining_to_max"] <= 0:
                        color_priority = 0  # Green - all goals achieved
                    else:
                        # Check if there are records in current and previous month
                        current_month_has_data = len(monthly_data) > 0 and len(monthly_data[0]) > 0
                        previous_month_has_data = len(monthly_data) > 1 and len(monthly_data[1]) > 0

                        # Yellow - no records in current and previous month,
                        # Orange - incomplete goals but has recent records
                        color_priority = 2 if not current_month_has_data and not previous_month_has_data else 1

                    # Add row to table data with color information
                    table_data.append(
                        [
                            exercise_name,
                            exercise_unit or "",
                            f"{int(recommendations['current_progress'])}{unit_text}",
                            f"{int(recommendations['last_month_value'])}{unit_text}"
                            if recommendations["last_month_value"] > 0
                            else "No data",
                            f"{int(recommendations['max_value'])}{unit_text}",
                            f"{int(recommendations['remaining_to_last_month'])}{unit_text}"
                            if recommendations["remaining_to_last_month"] > 0
                            else "✅",
                            f"{int(recommendations['remaining_to_max'])}{unit_text}"
                            if recommendations["remaining_to_max"] > 0
                            else "✅",
                            f"{int(recommendations['daily_needed_last_month'])}{unit_text}"
                            if recommendations["daily_needed_last_month"] > 0
                            else "✅",
                            f"{int(recommendations['daily_needed_max'])}{unit_text}"
                            if recommendations["daily_needed_max"] > 0
                            else "✅",
                            color_priority,  # Add color priority as last element
                        ]
                    )

                except Exception:
                    logger.exception("❌ Error processing exercise %s", exercise_name)
                    # Add error row
                    table_data.append(
                        [
                            exercise_name,
                            "Error",
                            "Error",
                            "Error",
                            "Error",
                            "Error",
                            "Error",
                            "Error",
                            "Error",
                            3,  # Dark red - error
                        ]
                    )
                    continue

            # Sort table data by color priority: green (0), orange (1), yellow (2), dark red (3)
            table_data.sort(key=lambda x: x[-1])

            # Create and populate model
            model = QStandardItemModel()
            model.setHorizontalHeaderLabels(
                [
                    "Exercise",
                    "Unit",
                    "Current Progress",
                    "Last Month Goal",
                    "Max Goal",
                    "Remaining to Last Month",
                    "Remaining to Max",
                    "Daily Needed (Last Month)",
                    "Daily Needed (Max)",
                ]
            )

            color_priority_green = 0
            color_priority_orange = 1
            color_priority_yellow = 2
            color_priority_dark_red = 3

            for row_data in table_data:
                items = []
                color_priority = row_data[-1]  # Get color priority from last element

                # Create items for display columns only (exclude the color priority)
                for _col_idx, value in enumerate(row_data[:-1]):  # Exclude last element (color priority)
                    item = QStandardItem(str(value))

                    # Apply color based on priority
                    if color_priority == color_priority_green:  # Green - all goals achieved
                        set_readable_cell_fill(item, QColor(200, 255, 200))
                    elif color_priority == color_priority_orange:  # Orange - no records in current and previous month
                        set_readable_cell_fill(item, QColor(255, 255, 150))
                    elif color_priority == color_priority_yellow:  # Yellow - incomplete goals but has recent records
                        set_readable_cell_fill(item, QColor(255, 200, 150))
                    elif color_priority == color_priority_dark_red:  # Dark red - no data or error
                        set_readable_cell_fill(item, QColor(255, 150, 150))

                    items.append(item)
                model.appendRow(items)

            # Set model to table view
            self.tableView_statistics.setModel(model)
            self.models["statistics"] = None

            # Connect selection signal for statistics table
            self._connect_table_signals("statistics", self.on_statistics_selection_changed)

            # Configure header with mixed approach: interactive + stretch last
            header = self.tableView_statistics.horizontalHeader()
            # Set first columns to interactive (resizable)
            for i in range(header.count() - 1):
                header.setSectionResizeMode(i, header.ResizeMode.Interactive)
            # Set last column to stretch to fill remaining space
            header.setSectionResizeMode(header.count() - 1, header.ResizeMode.Stretch)
            # Set default column widths for resizable columns
            for i in range(header.count() - 1):
                self.tableView_statistics.setColumnWidth(i, 120)

            # Disable alternating row colors since we have custom color coding
            self.tableView_statistics.setAlternatingRowColors(False)
            apply_stored_table_header_sort(self.tableView_statistics)

            # Update statistics AVIF
            self._update_statistics_avif()

            # Trigger initial AVIF load for first row if no selection
            QTimer.singleShot(100, self._update_statistics_avif)

        except Exception as e:
            message_box.warning(
                self, "Exercise Goal Recommendations Error", f"Failed to load exercise goal recommendations: {e}"
            )
```

</details>

### ⚙️ Method `on_show_last_exercises`

```python
def on_show_last_exercises(self) -> None
```

Show last execution dates for all exercises in the statistics table.

<details>
<summary>Code:</summary>

```python
def on_show_last_exercises(self) -> None:
        # Set current mode to last_exercises
        self.current_statistics_mode = "last_exercises"

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Clear any existing spans from previous statistics view
            self.tableView_statistics.clearSpans()

            # Get last exercise dates using database manager
            exercise_dates = self.db_manager.get_last_exercise_dates()

            if not exercise_dates:
                # If no data, show empty table
                empty_model = QStandardItemModel()
                empty_model.setHorizontalHeaderLabels(["Exercise", "Last Execution Date", "Days Ago"])
                self.tableView_statistics.setModel(empty_model)
                self.models["statistics"] = None  # Clear the model reference

                # Configure header with mixed approach: interactive + stretch last
                header = self.tableView_statistics.horizontalHeader()
                # Set first columns to interactive (resizable)
                for i in range(header.count() - 1):
                    header.setSectionResizeMode(i, header.ResizeMode.Interactive)
                # Set last column to stretch to fill remaining space
                header.setSectionResizeMode(header.count() - 1, header.ResizeMode.Stretch)
                # Set default column widths for resizable columns
                for i in range(header.count() - 1):
                    self.tableView_statistics.setColumnWidth(i, 150)

                # Update statistics AVIF
                self._update_statistics_avif()
                return

            # Calculate days ago for each exercise
            today = datetime.now(UTC).astimezone().date()
            table_data: list[tuple[str, str, str, QColor]] = []

            for exercise_name, last_date_str in exercise_dates:
                try:
                    last_date = datetime.fromisoformat(last_date_str).date()
                    days_ago = (today - last_date).days

                    # Format the display date
                    formatted_date = last_date.strftime("%Y-%m-%d (%b %d)")

                    # Add emoji for recent activities
                    days_in_week = 7
                    days_in_month = 30
                    if days_ago == 0:
                        days_display = "Today 🔥"
                        row_color = QColor(144, 238, 144)  # Light green for today
                    elif days_ago == 1:
                        days_display = "1 day ago 👍"
                        row_color = QColor(173, 216, 230)  # Light blue for yesterday
                    elif days_ago <= days_in_week:
                        days_display = f"{days_ago} days ago ✅"
                        row_color = QColor(255, 255, 224)  # Light yellow for this week
                    elif days_ago <= days_in_month:
                        days_display = f"{days_ago} days ago ⚠️"
                        row_color = QColor(255, 228, 196)  # Light orange for this month
                    else:
                        days_display = f"{days_ago} days ago ❗"
                        row_color = QColor(255, 192, 203)  # Light pink for longer periods

                    table_data.append(
                        (
                            format_favorite_exercise_label(
                                exercise_name,
                                favorite=False,
                                dumbbell=exercise_name in self._cached_dumbbell_exercise_names(),
                            ),
                            formatted_date,
                            days_display,
                            row_color,
                        )
                    )

                except ValueError:
                    # Skip invalid dates
                    continue

            # Sort by days ago (ascending - most recent first)
            table_data.sort(key=lambda x: int(x[2].split()[0]) if x[2].split()[0].isdigit() else 0)

            # Create and populate model
            model = QStandardItemModel()
            model.setHorizontalHeaderLabels(["Exercise", "Last Execution Date", "Days Ago"])

            for row_data in table_data:
                items = []
                row_color = row_data[3]

                # Create items for display columns only (first 3 elements)
                for col_idx, value in enumerate(row_data[:3]):
                    item = QStandardItem(str(value))

                    set_readable_cell_fill(item, row_color)

                    # Make "Today" entries bold
                    id_col_date = 2
                    if col_idx == id_col_date and "Today" in str(value):
                        font = item.font()
                        font.setBold(True)
                        item.setFont(font)

                    items.append(item)

                model.appendRow(items)

            # Set model to table view
            self.tableView_statistics.setModel(model)
            self.models["statistics"] = None  # Clear the model reference

            # Connect selection signal for statistics table
            self._connect_table_signals("statistics", self.on_statistics_selection_changed)

            # Configure header with mixed approach: interactive + stretch last
            header = self.tableView_statistics.horizontalHeader()
            # Set first columns to interactive (resizable)
            for i in range(header.count() - 1):
                header.setSectionResizeMode(i, header.ResizeMode.Interactive)
            # Set last column to stretch to fill remaining space
            header.setSectionResizeMode(header.count() - 1, header.ResizeMode.Stretch)
            # Set default column widths for resizable columns
            for i in range(header.count() - 1):
                self.tableView_statistics.setColumnWidth(i, 150)

            # Disable alternating row colors since we have custom colors
            self.tableView_statistics.setAlternatingRowColors(False)
            apply_stored_table_header_sort(self.tableView_statistics)

            # Update statistics AVIF
            self._update_statistics_avif()

            # Trigger initial AVIF load for first row if no selection
            QTimer.singleShot(100, self._update_statistics_avif)

        except Exception as e:
            message_box.warning(self, "Last Exercises Error", f"Failed to load last exercises: {e}")
```

</details>

### ⚙️ Method `on_statistics_exercise_combobox_changed`

```python
def on_statistics_exercise_combobox_changed(self, _index: int = -1) -> None
```

Handle statistics exercise combobox selection change.

<details>
<summary>Code:</summary>

```python
def on_statistics_exercise_combobox_changed(self, _index: int = -1) -> None:
        exercise_name = self.comboBox_records_select_exercise.currentText().strip()
        if exercise_name:
            self._sync_exercise_selection(exercise_name, source="combo")
```

</details>

### ⚙️ Method `on_statistics_selection_changed`

```python
def on_statistics_selection_changed(self, _current: QModelIndex, _previous: QModelIndex) -> None
```

Handle statistics table selection change and update AVIF.

Args:

- `_current` (`QModelIndex`): Currently selected index.
- `_previous` (`QModelIndex`): Previously selected index.

<details>
<summary>Code:</summary>

```python
def on_statistics_selection_changed(self, _current: QModelIndex, _previous: QModelIndex) -> None:
        # Only update AVIF if not in check_steps mode (since check_steps always shows Steps exercise)
        if self.current_statistics_mode != "check_steps":
            self._update_statistics_avif()
```

</details>

### ⚙️ Method `on_sync_dumbbell_weight_types`

```python
def on_sync_dumbbell_weight_types(self) -> None
```

Add new template dumbbell weights to exercises that already use those types.

<details>
<summary>Code:</summary>

```python
def on_sync_dumbbell_weight_types(self) -> None:
        added = self._sync_dumbbell_weight_types()
        if added:
            self._mark_exercises_changed()
            self.update_all()
```

</details>

### ⚙️ Method `on_tab_changed`

```python
def on_tab_changed(self, index: int) -> None
```

React to `QTabWidget` index change.

Args:

- `index` (`int`): The index of the newly selected tab.

<details>
<summary>Code:</summary>

```python
def on_tab_changed(self, index: int) -> None:
        widget = self.tabWidget.widget(index)
        if widget is self.tab:
            QTimer.singleShot(0, self._apply_sets_splitter_sizes)
            QTimer.singleShot(0, self._adjust_process_table_columns)
            if not self._process_table_reveal_pending:
                QTimer.singleShot(50, self._adjust_process_table_columns)
            return
        if widget is self.tab_workouts:
            if self._workouts_widget is not None:
                self._workouts_widget.refresh()
            return
        if widget is self.tab_2:
            self._ensure_exercises_catalog_loaded()
            apply_exercises_splitter_sizes(self)
            QTimer.singleShot(0, lambda: apply_exercises_splitter_sizes(self))
            return
        if widget is self.tab_charts:  # Exercise Chart tab
            self.update_chart_comboboxes()
            self._load_default_exercise_chart()
            if not self._get_selected_chart_exercise():
                self._select_last_executed_exercise()
            self._update_charts_avif()
        elif widget is self.tab_5:  # Weight tab
            self.set_weight_all_time()
        elif widget is self.tab_4:  # Statistics tab
            self._load_default_statistics()
            # If statistics is already initialized, update with current exercise
            if hasattr(self, "_statistics_initialized"):
                current_exercise = self._get_current_selected_exercise()
                if current_exercise:
                    # Block signals to prevent recursive updates
                    self.comboBox_records_select_exercise.blockSignals(True)  # noqa: FBT003

                    # Find and select the current exercise in statistics combobox
                    index = self.comboBox_records_select_exercise.findText(current_exercise)
                    if index >= 0:
                        self.comboBox_records_select_exercise.setCurrentIndex(index)

                    # Unblock signals
                    self.comboBox_records_select_exercise.blockSignals(False)  # noqa: FBT003

                    # Refresh statistics with the selected exercise
                    self.on_refresh_statistics()
```

</details>

### ⚙️ Method `on_toggle_show_all_records`

```python
def on_toggle_show_all_records(self) -> None
```

Toggle between showing all records and limited records (self.count_records_to_show).

When show_all_records is `False` (default), shows only the last self.count_records_to_show records.
When `True`, shows all records from the database.

<details>
<summary>Code:</summary>

```python
def on_toggle_show_all_records(self) -> None:
        # Toggle the flag
        self.show_all_records = not self.show_all_records

        # Update button text to reflect current state
        if self.show_all_records:
            set_action_text_with_lucide_icon(
                self.actionShow_All_Set_Records,
                f"📋 Show Last {self.count_records_to_show} Set Records",
            )
        else:
            set_action_text_with_lucide_icon(self.actionShow_All_Set_Records, "📋 Show All Set Records")

        # Reload the process table with the appropriate data
        self.load_process_table()
```

</details>

### ⚙️ Method `on_weight_selection_changed`

```python
def on_weight_selection_changed(self, _current: QModelIndex, _previous: QModelIndex) -> None
```

Update form fields when weight selection changes in the table.

Synchronizes the form fields (weight value and date) with the currently
selected weight record in the table.

Args:

- `_current` (`QModelIndex`): Currently selected index.
- `_previous` (`QModelIndex`): Previously selected index.

<details>
<summary>Code:</summary>

```python
def on_weight_selection_changed(self, _current: QModelIndex, _previous: QModelIndex) -> None:
        index = self.tableView_weight.currentIndex()
        if not index.isValid():
            # Clear the fields if nothing is selected - use last weight
            last_weight = self._get_last_weight()
            self.doubleSpinBox_weight.setValue(last_weight)
            self.dateEdit_weight.setDate(QDate.currentDate())
            return

        model = self.models["weight"]
        row = index.row()

        # Fill in the fields with data from the selected row
        if model is None:
            return
        weight_value = model.data(model.index(row, 0)) or str(self._get_last_weight())
        weight_date = model.data(model.index(row, 1)) or QDate.currentDate().toString("yyyy-MM-dd")

        try:
            self.doubleSpinBox_weight.setValue(float(weight_value))
        except (ValueError, TypeError):
            self.doubleSpinBox_weight.setValue(self._get_last_weight())

        # Parse and set the date
        try:
            date_obj = QDate.fromString(weight_date, "yyyy-MM-dd")
            if not date_obj.isNull():
                self.dateEdit_weight.setDate(date_obj)
            else:
                self.dateEdit_weight.setDate(QDate.currentDate())
        except Exception:
            logger.exception("Error parsing weight date %s", weight_date)
            self.dateEdit_weight.setDate(QDate.currentDate())
```

</details>

### ⚙️ Method `resizeEvent`

```python
def resizeEvent(self, event: QResizeEvent) -> None
```

Handle window resize event and adjust table column widths proportionally.

Args:

- `event` (`QResizeEvent`): The resize event.

<details>
<summary>Code:</summary>

```python
def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        # Call parent resize event first
        super().resizeEvent(event)

        # Adjust process table column widths based on window size
        self._adjust_process_table_columns()
        self._update_layout_for_window_size()
```

</details>

### ⚙️ Method `set_chart_all_time`

```python
def set_chart_all_time(self) -> None
```

Set chart date range to all available data using database manager.

<details>
<summary>Code:</summary>

```python
def set_chart_all_time(self) -> None:
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, is_all_time=True)
        self._schedule_chart_update(50)
```

</details>

### ⚙️ Method `set_chart_last_month`

```python
def set_chart_last_month(self) -> None
```

Set chart date range to last month.

<details>
<summary>Code:</summary>

```python
def set_chart_last_month(self) -> None:
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, months=1)
        self._schedule_chart_update(50)
```

</details>

### ⚙️ Method `set_chart_last_week`

```python
def set_chart_last_week(self) -> None
```

Set chart date range to last week.

<details>
<summary>Code:</summary>

```python
def set_chart_last_week(self) -> None:
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, days=7)
        self._schedule_chart_update(50)
```

</details>

### ⚙️ Method `set_chart_last_year`

```python
def set_chart_last_year(self) -> None
```

Set chart date range to last year.

<details>
<summary>Code:</summary>

```python
def set_chart_last_year(self) -> None:
        self._set_date_range(self.dateEdit_chart_from, self.dateEdit_chart_to, years=1)
        self._schedule_chart_update(50)
```

</details>

### ⚙️ Method `set_presentation_mode`

```python
def set_presentation_mode(self, *, enabled: bool) -> None
```

Switch between the real fitness database and a temporary fake one.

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
        if self._workouts_widget is not None:
            self._workouts_widget.set_database_manager(self.db_manager)
        apply_presentation_window_title(self, enabled=enabled)
        sync_presentation_mode_action(self)
        self.update_all()
```

</details>

### ⚙️ Method `set_today_date`

```python
def set_today_date(self) -> None
```

Set today's date in the date edit fields and last weight value.

Sets both the main date input field (QDateEdit) and the weight date input field
(now also QDateEdit) to today's date. Also sets the weight spinbox to the last recorded weight.

<details>
<summary>Code:</summary>

```python
def set_today_date(self) -> None:
        today_qdate = QDate.currentDate()

        # Set the main QDateEdit to today's date
        self.dateEdit.setDate(today_qdate)

        # Set the weight QDateEdit to today's date
        self.dateEdit_weight.setDate(today_qdate)

        # Set the weight spinbox to the last recorded weight
        last_weight = self._get_last_weight()
        self.doubleSpinBox_weight.setValue(last_weight)
```

</details>

### ⚙️ Method `set_weight_all_time`

```python
def set_weight_all_time(self) -> None
```

Set weight chart date range to all available data using database manager.

<details>
<summary>Code:</summary>

```python
def set_weight_all_time(self) -> None:
        date_from = self.dateEdit_weight_from
        date_to = self.dateEdit_weight_to
        if date_from is None or date_to is None:
            return
        self._set_date_range(date_from, date_to, is_all_time=True)
        self.update_weight_chart()
```

</details>

### ⚙️ Method `set_weight_last_month`

```python
def set_weight_last_month(self) -> None
```

Set weight chart date range to last month.

<details>
<summary>Code:</summary>

```python
def set_weight_last_month(self) -> None:
        date_from = self.dateEdit_weight_from
        date_to = self.dateEdit_weight_to
        if date_from is None or date_to is None:
            return
        self._set_date_range(date_from, date_to, months=1)
        self.update_weight_chart()
```

</details>

### ⚙️ Method `set_weight_last_week`

```python
def set_weight_last_week(self) -> None
```

Set weight chart date range to last week.

<details>
<summary>Code:</summary>

```python
def set_weight_last_week(self) -> None:
        date_from = self.dateEdit_weight_from
        date_to = self.dateEdit_weight_to
        if date_from is None or date_to is None:
            return
        self._set_date_range(date_from, date_to, days=7)
        self.update_weight_chart()
```

</details>

### ⚙️ Method `set_weight_last_year`

```python
def set_weight_last_year(self) -> None
```

Set weight chart date range to last year.

<details>
<summary>Code:</summary>

```python
def set_weight_last_year(self) -> None:
        date_from = self.dateEdit_weight_from
        date_to = self.dateEdit_weight_to
        if date_from is None or date_to is None:
            return
        self._set_date_range(date_from, date_to, years=1)
        self.update_weight_chart()
```

</details>

### ⚙️ Method `show_kcal_chart`

```python
def show_kcal_chart(self) -> None
```

Show chart of total calories using database manager.

<details>
<summary>Code:</summary>

```python
def show_kcal_chart(self) -> None:
        period = self.comboBox_chart_period.currentText()
        date_from = self.dateEdit_chart_from.date().toString("yyyy-MM-dd")
        date_to = self.dateEdit_chart_to.date().toString("yyyy-MM-dd")
        use_max_value = self.checkBox_max_value.isChecked()  # Check if max value mode is enabled

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Get calories data using database manager
        rows = self.db_manager.get_kcal_chart_data(date_from, date_to)

        # Convert to datetime objects for processing
        datetime_data = []
        for date_str, calories in rows:
            try:
                date_obj = datetime.fromisoformat(date_str).replace(tzinfo=UTC)
                datetime_data.append((date_obj, float(calories)))
            except (ValueError, TypeError):
                continue

        # Group data by period with aggregation based on checkbox
        if use_max_value:
            # For calories chart, we need to convert the data format for max grouping
            # Convert from (date_str, calories) to (date_str, calories_str)
            string_rows = [(date_str, str(calories)) for date_str, calories in rows]
            grouped_data = self._group_data_by_period_with_max(string_rows, period, value_type="float")
        else:
            grouped_data = self._group_data_by_period(rows, period, value_type="float")

        # In show_kcal_chart, on no grouped_data
        if not grouped_data:
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "No calories data to display")
            self._set_no_data_info_label("No data for the selected period.")
            return

        # Prepare chart data
        chart_data = list(grouped_data.items())

        # For calories chart, respect the selected date range
        # But don't extend beyond today
        today = datetime.now(UTC).astimezone().strftime("%Y-%m-%d")
        chart_date_from = date_from
        chart_date_to = min(today, date_to)

        # Build chart title with aggregation type
        aggregation_type = "Max" if use_max_value else "Total"
        chart_title = f"Calories burned ({aggregation_type}, {period})"

        # Define custom statistics formatter for calories with aggregation type
        def format_calories_stats(values: list) -> str:
            min_val = min(values)
            max_val = max(values)
            avg_val = sum(values) / len(values)

            if use_max_value:
                # For max values, don't show total (it doesn't make sense)
                return f"Min: {min_val:.1f} kcal | Max: {max_val:.1f} kcal | Avg: {avg_val:.1f} kcal"
            # For sum values, show total
            total_val = sum(values)
            return (
                f"Min: {min_val:.1f} kcal | Max: {max_val:.1f} kcal | "
                f"Avg: {avg_val:.1f} kcal | Total: {total_val:.1f} kcal"
            )

        # Create chart configuration
        from harrix_swiss_knife.apps.common.chart_operations import label_mode_from_combo  # noqa: PLC0415

        chart_config = {
            "title": chart_title,
            "xlabel": "Date",
            "ylabel": f"{aggregation_type} calories (kcal)",
            "color": "orange",
            "show_stats": True,
            "period": period,
            "stats_formatter": format_calories_stats,
            "fill_zero_periods": True,  # Enable zero filling
            "date_from": chart_date_from,  # Use selected start date
            "date_to": chart_date_to,  # Don't go beyond today
            "label_mode": label_mode_from_combo(self),
        }

        self._create_chart(self.verticalLayout_charts_content, chart_data, chart_config)

        # Add calories recommendations to label_chart_info
        self._add_calories_recommendations_to_label()
```

</details>

### ⚙️ Method `show_sets_chart`

```python
def show_sets_chart(self) -> None
```

Show chart of total sets using database manager.

<details>
<summary>Code:</summary>

```python
def show_sets_chart(self) -> None:
        period = self.comboBox_chart_period.currentText()
        date_from = self.dateEdit_chart_from.date().toString("yyyy-MM-dd")
        date_to = self.dateEdit_chart_to.date().toString("yyyy-MM-dd")
        use_max_value = self.checkBox_max_value.isChecked()  # Check if max value mode is enabled

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Get sets data using database manager
        rows = self.db_manager.get_sets_chart_data(date_from, date_to)

        # Convert to datetime objects for processing
        datetime_data = []
        for date_str, count in rows:
            try:
                date_obj = datetime.fromisoformat(date_str).replace(tzinfo=UTC)
                datetime_data.append((date_obj, int(count)))
            except (ValueError, TypeError):
                continue

        # Group data by period with aggregation based on checkbox
        if use_max_value:
            # For sets chart, we need to convert the data format for max grouping
            # Convert from (date_str, count) to (date_str, count_str)
            string_rows = [(date_str, str(count)) for date_str, count in rows]
            grouped_data = self._group_data_by_period_with_max(string_rows, period, value_type="int")
        else:
            grouped_data = self._group_data_by_period(rows, period, value_type="int")

        # In show_sets_chart, on no grouped_data
        if not grouped_data:
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "No data to display")
            self._set_no_data_info_label("No data for the selected period.")
            return

        # Prepare chart data
        chart_data = list(grouped_data.items())

        # For sets chart, respect the selected date range
        # But don't extend beyond today
        today = datetime.now(UTC).astimezone().strftime("%Y-%m-%d")
        chart_date_from = date_from
        chart_date_to = min(today, date_to)

        # Build chart title with aggregation type
        aggregation_type = "Max" if use_max_value else "Total"
        chart_title = f"Training sets ({aggregation_type}, {period})"

        # Define custom statistics formatter for sets with aggregation type
        def format_sets_stats(values: list) -> str:
            min_val = int(min(values))
            max_val = int(max(values))
            avg_val = sum(values) / len(values)

            if use_max_value:
                # For max values, don't show total (it doesn't make sense)
                return f"Min: {min_val} | Max: {max_val} | Avg: {avg_val:.1f}"
            # For sum values, show total
            total_val = int(sum(values))
            return f"Min: {min_val} | Max: {max_val} | Avg: {avg_val:.1f} | Total: {total_val}"

        # Create chart configuration
        from harrix_swiss_knife.apps.common.chart_operations import label_mode_from_combo  # noqa: PLC0415

        chart_config = {
            "title": chart_title,
            "xlabel": "Date",
            "ylabel": f"{aggregation_type} number of sets",
            "color": "green",
            "show_stats": True,
            "period": period,
            "stats_formatter": format_sets_stats,
            "fill_zero_periods": True,  # Enable zero filling
            "date_from": chart_date_from,  # Use selected start date
            "date_to": chart_date_to,  # Don't go beyond today
            "label_mode": label_mode_from_combo(self),
        }

        self._create_chart(self.verticalLayout_charts_content, chart_data, chart_config)

        # Add sets recommendations to label_chart_info
        self._add_sets_recommendations_to_label()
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
        self._hide_exercise_list_hover_preview()
        if not self._validate_database_connection():
            logger.warning("Database connection not available for showing tables")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            if self._exercises_catalog_loaded:
                self._populate_exercises_catalog_tables()

            # Load process table data with appropriate limit
            self.load_process_table()

            # Refresh weight table (keeping original implementation)
            self._refresh_table("weight", self.db_manager.get_all_weight_records)

            # Configure weight table header - mixed approach: interactive + stretch last
            weight_header = self.tableView_weight.horizontalHeader()
            weight_header.setSectionResizeMode(0, weight_header.ResizeMode.Interactive)
            weight_header.setSectionResizeMode(1, weight_header.ResizeMode.Stretch)
            self.tableView_weight.setColumnWidth(0, 100)  # Weight
            enable_table_header_sorting(self.tableView_weight)
            apply_stored_table_header_sort(self.tableView_weight)

            # Configure exercises table header - image + interactive + stretch last
            if self._exercises_catalog_loaded:
                self._apply_exercise_image_table_stretch_layout(
                    self.tableView_exercises,
                    {
                        1: 200,
                        2: 120,
                        _EXERCISE_TABLE_TYPE_REQUIRED_COLUMN: 100,
                        4: 120,
                    },
                )
                apply_stored_table_header_sort(self.tableView_exercises)

            # Connect selection change signals after models are set
            self._connect_table_selection_signals()

            # Connect auto-save signals after all models are created
            self._connect_table_auto_save_signals()

            # Update sets count for today
            self.update_sets_count_today()

        except Exception as e:
            logger.exception("Error showing tables")
            message_box.warning(self, "Database Error", f"Failed to load tables: {e}")
```

</details>

### ⚙️ Method `update_all`

```python
def update_all(self, *, is_skip_date_update: bool = False, is_preserve_selections: bool = False, current_exercise: str | None = None, current_type: str | None = None) -> None
```

Refresh tables, list view and (optionally) dates.

<details>
<summary>Code:</summary>

```python
def update_all(
        self,
        *,
        is_skip_date_update: bool = False,
        is_preserve_selections: bool = False,
        current_exercise: str | None = None,
        current_type: str | None = None,
    ) -> None:
        if not self._validate_database_connection():
            logger.warning("Database connection not available for update_all")
            return

        # Reset show_all_records flag to default (show limited records)
        self.show_all_records = False
        set_action_text_with_lucide_icon(self.actionShow_All_Set_Records, "📋 Show All Set Records")

        if is_preserve_selections and current_exercise is None:
            current_exercise = self._get_current_selected_exercise()
            current_type = self.comboBox_type.currentText()

        self.show_tables()

        if is_preserve_selections and current_exercise:
            self._update_comboboxes(
                selected_exercise=current_exercise,
                selected_type=current_type,
            )
        else:
            self._update_comboboxes()

        if not is_skip_date_update:
            self.set_today_date()

        self.update_filter_comboboxes()

        # Update statistics exercise combobox if statistics tab is initialized
        if hasattr(self, "_statistics_initialized"):
            self.update_statistics_exercise_combobox()

        # Load AVIF for the currently selected exercise
        current_exercise_name = self._get_current_selected_exercise()
        if isinstance(current_exercise_name, str):
            self._load_exercise_avif(current_exercise_name, "main")

        # Update other AVIFs
        self._update_charts_avif()
```

</details>

### ⚙️ Method `update_chart_comboboxes`

```python
def update_chart_comboboxes(self) -> None
```

Update exercise and type list views for charts.

<details>
<summary>Code:</summary>

```python
def update_chart_comboboxes(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            previous_exercise = self._get_selected_chart_exercise()
            # Update exercise list view - sort by last execution date
            exercises = self.db_manager.get_exercises_by_last_execution()
            favorite_names = self.db_manager.get_favorite_exercise_names()

            # Create model for exercise list view
            exercise_model = QStandardItemModel()
            if exercises:
                goal_infos = self._exercise_goal_info_map()
                dumbbell_names = self._cached_dumbbell_exercise_names()
                for exercise in exercises:
                    display_text = format_favorite_exercise_label(
                        exercise,
                        favorite=exercise in favorite_names,
                        extra=goal_infos.get(exercise, ""),
                        dumbbell=exercise in dumbbell_names,
                    )
                    item = QStandardItem(display_text)

                    # Store original exercise name in item data for later retrieval
                    item.setData(exercise, Qt.UserRole)
                    exercise_model.appendRow(item)

            self.listView_chart_exercise.setModel(exercise_model)

            # Connect signals after setting model (disconnect first to avoid duplicates)
            selection_model = self.listView_chart_exercise.selectionModel()
            if selection_model:
                with contextlib.suppress(TypeError):
                    selection_model.currentChanged.disconnect()
                selection_model.currentChanged.connect(self.update_chart_type_listview)
                selection_model.currentChanged.connect(self.on_chart_exercise_changed)

            # Restore previous selection if possible, otherwise select the first item
            if previous_exercise:
                if not self._select_exercise_in_chart_list(previous_exercise) and exercise_model.rowCount() > 0:
                    self.listView_chart_exercise.setCurrentIndex(exercise_model.index(0, 0))
            elif exercise_model.rowCount() > 0:
                self.listView_chart_exercise.setCurrentIndex(exercise_model.index(0, 0))

            # Update type list view
            self.update_chart_type_listview()

        except Exception:
            logger.exception("Error updating chart list views")
```

</details>

### ⚙️ Method `update_chart_type_listview`

```python
def update_chart_type_listview(self, current: QModelIndex | None = None, previous: QModelIndex | None = None) -> None
```

Update chart type list view based on selected exercise.

Args:

- `current` (`QModelIndex | None`): Currently selected index. Defaults to invalid index.
- `previous` (`QModelIndex | None`): Previously selected index. Defaults to invalid index.

<details>
<summary>Code:</summary>

```python
def update_chart_type_listview(
        self, current: QModelIndex | None = None, previous: QModelIndex | None = None
    ) -> None:
        # Avoid mutable or function call defaults; set to None and handle inside
        if current is None:
            current = QModelIndex()
        if previous is None:
            previous = QModelIndex()

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Create model for type list view
            type_model = QStandardItemModel()

            # Add "All types" option
            all_types_item = QStandardItem("All types")
            type_model.appendRow(all_types_item)

            # Get selected exercise from list view
            exercise = self._get_selected_chart_exercise()
            if exercise:
                ex_id = self.db_manager.get_id("exercises", "name", exercise)
                if ex_id is not None:
                    types = self.db_manager.get_exercise_types(ex_id)
                    for type_name in types:
                        item = QStandardItem(type_name)
                        type_model.appendRow(item)

            self.listView_chart_type.setModel(type_model)

            # Connect signals after setting model
            selection_model = self.listView_chart_type.selectionModel()
            if selection_model:
                with contextlib.suppress(TypeError):
                    selection_model.currentChanged.disconnect()
                selection_model.currentChanged.connect(self.on_chart_type_changed)

            # Select first item by default (All types)
            if type_model.rowCount() > 0:
                self.listView_chart_type.setCurrentIndex(type_model.index(0, 0))

        except Exception:
            logger.exception("Error updating chart type list view")
```

</details>

### ⚙️ Method `update_exercise_chart`

```python
def update_exercise_chart(self) -> None
```

Update the exercise chart using database manager.

<details>
<summary>Code:</summary>

```python
def update_exercise_chart(self) -> None:
        exercise = self._get_selected_chart_exercise()
        exercise_type = self._get_selected_chart_type()
        period = self.comboBox_chart_period.currentText()
        date_from = self.dateEdit_chart_from.date().toString("yyyy-MM-dd")
        date_to = self.dateEdit_chart_to.date().toString("yyyy-MM-dd")
        use_max_value = self.checkBox_max_value.isChecked()  # Check if max value mode is enabled

        if not exercise:
            # Clear existing chart before showing no data message
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "Please select an exercise")
            return

        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        # Get exercise unit for Y-axis label
        exercise_unit = self.db_manager.get_exercise_unit(exercise)

        # Get chart data using database manager
        rows = self.db_manager.get_exercise_chart_data(
            exercise_name=exercise,
            exercise_type=exercise_type if exercise_type != "All types" else None,
            date_from=date_from,
            date_to=date_to,
        )

        # Convert to datetime objects for processing
        datetime_data = []
        for date_str, value_str in rows:
            try:
                date_obj = datetime.fromisoformat(date_str).replace(tzinfo=UTC)
                value = float(value_str)
                datetime_data.append((date_obj, value))
            except (ValueError, TypeError):
                continue

        # In update_exercise_chart, before every 'return' that indicates no data:
        if not datetime_data:
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "No data found for the selected filters")
            self._set_no_data_info_label("No data for the selected period.")
            return

        # Group data by period with aggregation based on checkbox
        if use_max_value:
            grouped_data = self._group_data_by_period_with_max(rows, period, value_type="float")
        else:
            grouped_data = self._group_data_by_period(rows, period, value_type="float")

        if not grouped_data:
            # Clear existing chart before showing no data message
            self._clear_layout(self.verticalLayout_charts_content)
            self._show_no_data_label(self.verticalLayout_charts_content, "No data for the selected period")
            return

        # Prepare chart data
        chart_data = list(grouped_data.items())

        # For exercise chart, respect the selected date range
        # But don't extend beyond today
        today = datetime.now(UTC).astimezone().strftime("%Y-%m-%d")
        chart_date_from = date_from
        chart_date_to = min(today, date_to)

        # Build chart title with aggregation type
        aggregation_type = "Max" if use_max_value else "Total"
        chart_title = f"{exercise}"
        if exercise_type and exercise_type != "All types":
            chart_title += f" - {exercise_type}"
        chart_title += f" ({aggregation_type}, {period})"

        # Define custom statistics formatter for exercise with aggregation type
        def format_exercise_stats(values: list) -> str:
            min_val = min(values)
            max_val = max(values)
            avg_val = sum(values) / len(values)

            summary = (
                f"Min: {fmt_number(min_val)} | Max: {fmt_number(max_val)} | Avg: {fmt_number(avg_val, decimals=1)}"
            )
            if use_max_value:
                return summary
            return f"{summary} | Total: {fmt_number(sum(values))}"

        # Create chart configuration
        from harrix_swiss_knife.apps.common.chart_operations import label_mode_from_combo  # noqa: PLC0415

        chart_config = {
            "title": chart_title,
            "xlabel": "Date",
            "ylabel": f"{aggregation_type} value ({exercise_unit})" if exercise_unit else f"{aggregation_type} value",
            "color": chart_series_color(0),
            "show_stats": True,
            "period": period,
            "stats_formatter": format_exercise_stats,
            "fill_zero_periods": True,  # Enable zero filling
            "date_from": chart_date_from,  # Use selected start date
            "date_to": chart_date_to,  # Don't go beyond today
            "label_mode": label_mode_from_combo(self),
        }

        self._create_chart(self.verticalLayout_charts_content, chart_data, chart_config)

        # Add exercise recommendations to label_chart_info using the same method as compare_last
        self._add_exercise_recommendations_to_label_for_standard_chart(exercise, exercise_type, exercise_unit)
```

</details>

### ⚙️ Method `update_filter_comboboxes`

```python
def update_filter_comboboxes(self) -> None
```

Refresh `exercise` and `type` combo-boxes in the filter group.

Updates the exercise and type comboboxes in the filter section with
the latest data from the database, attempting to preserve the current
selections.

<details>
<summary>Code:</summary>

```python
def update_filter_comboboxes(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            current_exercise = selected_process_filter_value(self.comboBox_filter_exercise.currentText())
            exercises = self.db_manager.get_exercises_by_frequency(500)
            set_combo_plain_items(
                self.comboBox_filter_exercise,
                exercises,
                leading_empty=True,
                leading_empty_text=FILTER_ALL_EXERCISES,
                select=current_exercise,
            )
            self.update_filter_type_combobox()

        except Exception:
            logger.exception("Error updating filter comboboxes")
```

</details>

### ⚙️ Method `update_filter_type_combobox`

```python
def update_filter_type_combobox(self, _index: int = -1, *, apply_type_default: bool = False) -> None
```

Populate `type` filter based on the `exercise` filter selection.

Updates the exercise type combobox in the filter section based on the
currently selected exercise, attempting to preserve the current type
selection if possible.

Args:

- `_index` (`int`): Index from Qt signal (ignored, but required for signal compatibility). Defaults to `-1`.
- `apply_type_default` (`bool`): When `True` and the exercise requires a
  type, select the last used type or the first catalog type.

<details>
<summary>Code:</summary>

```python
def update_filter_type_combobox(self, _index: int = -1, *, apply_type_default: bool = False) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            current_type = selected_process_filter_value(self.comboBox_filter_type.currentText())

            exercise = selected_process_filter_value(self.comboBox_filter_exercise.currentText())
            types: list[str] = []
            ex_id: int | None = None
            if exercise:
                ex_id = self.db_manager.get_id("exercises", "name", exercise)
                if ex_id is not None:
                    types = self.db_manager.get_exercise_types(ex_id)

            selected_type = current_type
            if apply_type_default and ex_id is not None:
                last_used = ""
                last_record = self.db_manager.get_last_exercise_record(ex_id)
                if last_record:
                    last_used = last_record[0] or ""
                selected_type = default_exercise_type(
                    types,
                    preferred=current_type,
                    last_used=last_used,
                    type_required=self.db_manager.is_exercise_type_required(ex_id),
                )
            set_combo_plain_items(
                self.comboBox_filter_type,
                types,
                leading_empty=True,
                leading_empty_text=FILTER_ALL_TYPES,
                select=selected_type,
            )

        except Exception:
            logger.exception("Error updating filter type combobox")
```

</details>

### ⚙️ Method `update_sets_count_today`

```python
def update_sets_count_today(self) -> None
```

Update the label showing count of sets done today.

<details>
<summary>Code:</summary>

```python
def update_sets_count_today(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        if not self._validate_database_connection():
            self._sets_today_count = 0
            self._set_sets_today_summary(0)
            self._update_fitness_status_bar()
            return

        try:
            count = self.db_manager.get_sets_count_today()
            self._sets_today_count = int(count)
            self._set_sets_today_summary(int(count))
        except Exception:
            logger.exception("Error getting sets count for today")
            self._sets_today_count = 0
            self._set_sets_today_summary(0)
        self._update_fitness_status_bar()
```

</details>

### ⚙️ Method `update_statistics_exercise_combobox`

```python
def update_statistics_exercise_combobox(self, _index: int = -1) -> None
```

Update statistics exercise combobox with available exercises.

Args:

- `_index` (`int`): Index from Qt signal (ignored, but required for signal compatibility). Defaults to `-1`.

<details>
<summary>Code:</summary>

```python
def update_statistics_exercise_combobox(self, _index: int = -1) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        try:
            # Get exercises sorted by frequency
            exercises = self.db_manager.get_exercises_by_frequency(500)
            current_exercise = self.comboBox_records_select_exercise.currentText()
            set_combo_plain_items(
                self.comboBox_records_select_exercise,
                exercises,
                leading_empty=True,
                select=current_exercise,
            )

        except Exception:
            logger.exception("Error updating statistics exercise combobox")
```

</details>

### ⚙️ Method `update_weight_chart`

```python
def update_weight_chart(self) -> None
```

Update the weight chart using database manager.

<details>
<summary>Code:</summary>

```python
def update_weight_chart(self) -> None:
        if self.db_manager is None:
            logger.error("❌ Database manager is not initialized")
            return

        self._sync_weight_chart_toolbar_mode()
        mode_key = next((key for key, radio in self._weight_chart_radios.items() if radio.isChecked()), "weight")
        if mode_key == "compare_last":
            self._draw_weight_compare_last_months()
            return
        if mode_key == "compare_same":
            self._draw_weight_compare_same_months()
            return

        weight_from = self.dateEdit_weight_from
        weight_to = self.dateEdit_weight_to
        if weight_from is None or weight_to is None:
            return
        date_from = weight_from.date().toString("yyyy-MM-dd")
        date_to = weight_to.date().toString("yyyy-MM-dd")

        # Get weight data using database manager
        rows = self.db_manager.get_weight_chart_data(date_from, date_to)

        if not rows:
            self._show_no_data_label(
                self.verticalLayout_weight_chart_content, "No weight data found for the selected period"
            )
            return

        # Parse data - convert to datetime objects for chart
        chart_data = [(datetime.fromisoformat(row[1]).replace(tzinfo=UTC), row[0]) for row in rows]

        # Define custom statistics formatter for weight
        def format_weight_stats(values: list) -> str:
            min_weight = min(values)
            max_weight = max(values)
            avg_weight = sum(values) / len(values)
            weight_change = values[-1] - values[0] if len(values) > 1 else 0

            return (
                f"Min: {fmt_number(min_weight)}\u00a0kg | Max: {fmt_number(max_weight)}\u00a0kg | "
                f"Avg: {fmt_number(avg_weight, decimals=1)}\u00a0kg | "
                f"Change: {weight_change:+.1f}\u00a0kg"
            )

        # Create chart configuration
        chart_config = {
            "title": "Weight Progress",
            "xlabel": "Date",
            "ylabel": "Weight (kg)",
            "color": chart_series_color(0),
            "show_stats": True,
            "stats_unit": "kg",
            "period": "Days",  # Weight chart always shows days
            "stats_formatter": format_weight_stats,
        }

        # Clear existing chart and create new one
        self._clear_layout(self.verticalLayout_weight_chart_content)

        # Create matplotlib figure with custom Y-axis formatting
        fig = themed_figure(figsize=(12, 6), dpi=100)
        canvas = create_chart_canvas(fig)
        ax = fig.add_subplot(111)

        # Extract data
        x_values = [item[0] for item in chart_data]
        y_values = [item[1] for item in chart_data]

        # Plot data
        self._plot_data(ax, x_values, y_values, str(chart_config.get("color", "b")), period="Days")

        # Add horizontal line for current weight (last weight value)
        if y_values:
            current_weight = y_values[-1]
            ax.axhline(y=current_weight, color="red", linestyle="-", linewidth=1, alpha=0.7)

            # Find all intersection points with the horizontal line
            tolerance = 0.01  # 0.01 kg tolerance for exact matches
            intersections = []  # List of (x_date, y_weight) tuples for all intersections

            # 1. Find exact matches (points where weight equals current weight within tolerance)
            for x_date, y_weight in zip(x_values, y_values, strict=True):
                if abs(y_weight - current_weight) <= tolerance:
                    intersections.append((x_date, y_weight))

            # 2. Find intersections between consecutive data points
            # where the line segment crosses the horizontal line
            for i in range(len(x_values) - 1):
                y1 = y_values[i]
                y2 = y_values[i + 1]
                x1 = x_values[i]
                x2 = x_values[i + 1]

                # Check if the line segment crosses the horizontal line
                # (one point above, one below, or vice versa)
                # Calculate intersection point using linear interpolation
                # Skip if already added as exact match (within tolerance)
                if (
                    (y1 - current_weight) * (y2 - current_weight) < 0
                    and abs(y1 - current_weight) > tolerance
                    and abs(y2 - current_weight) > tolerance
                ):
                    # Linear interpolation: t = (current_weight - y1) / (y2 - y1)
                    t = (current_weight - y1) / (y2 - y1)
                    # Interpolate date using timedelta (datetime + timedelta * float works)
                    intersection_date = x1 + (x2 - x1) * t
                    intersections.append((intersection_date, current_weight))
            # Filter intersections to show only one point per 5-day window
            filtered_intersections = []
            if intersections:
                # Sort intersections by date
                sorted_intersections = sorted(intersections, key=lambda x: x[0])

                # Start with the first point
                filtered_intersections.append(sorted_intersections[0])
                last_date = sorted_intersections[0][0]

                # Keep only points that are at least min_interval days apart
                min_interval = timedelta(days=30)
                for x_date, y_weight in sorted_intersections[1:]:
                    if x_date - last_date >= min_interval:
                        filtered_intersections.append((x_date, y_weight))
                        last_date = x_date

            # Annotate filtered intersection points
            for x_date, y_weight in filtered_intersections:
                # Format date as YYYY-MM-DD
                date_str = x_date.strftime("%Y-%m-%d")
                # Annotate the intersection point using date2num for consistency
                ax.annotate(
                    date_str,
                    (date2num(x_date), y_weight),
                    textcoords="offset points",
                    xytext=(0, -15),  # Position text below the point
                    ha="right",
                    va="top",
                    fontsize=8,
                    alpha=0.8,
                    color="red",
                    rotation=90,  # Vertical text
                )

        # Customize plot
        ax.set_xlabel(str(chart_config.get("xlabel", "X")), fontsize=12)
        ax.set_ylabel(str(chart_config.get("ylabel", "Y")), fontsize=12)
        ax.set_title(str(chart_config.get("title", "Chart")), fontsize=14, fontweight="bold")
        ax.grid(visible=True, alpha=0.3)

        # Add more detailed Y-axis grid for weight chart
        ax.yaxis.set_major_locator(MultipleLocator(1))  # Major divisions every 1 kg
        ax.yaxis.set_minor_locator(MultipleLocator(0.5))  # Minor divisions every 0.5 kg
        ax.grid(visible=True, which="major", alpha=0.3)  # Major grid
        ax.grid(visible=True, which="minor", alpha=0.1)  # Minor grid (more transparent)

        # Format x-axis dates
        self._format_chart_x_axis(ax, x_values, "Days")

        # Add statistics
        if len(y_values) > 1:
            stats_text = format_weight_stats(y_values)
            self._add_stats_box(ax, stats_text)

        finish_chart_layout(fig)
        self.verticalLayout_weight_chart_content.addWidget(canvas, stretch=1)
        canvas.draw()
```

</details>

## 🔧 Function `enqueue_deferred_exercise_icon`

```python
def enqueue_deferred_exercise_icon(pending: OrderedDict[str, None], exercise_name: str) -> None
```

Append `exercise_name` to the deferred icon queue if it is not already there.

<details>
<summary>Code:</summary>

```python
def enqueue_deferred_exercise_icon(pending: OrderedDict[str, None], exercise_name: str) -> None:
    name = exercise_name.strip()
    if not name or name in pending:
        return
    pending[name] = None
```

</details>

## 🔧 Function `exercise_names_from_name_column`

```python
def exercise_names_from_name_column(model: QAbstractItemModel | None, name_column: int) -> list[str]
```

Return unique exercise names from `name_column`, in model order.

<details>
<summary>Code:</summary>

```python
def exercise_names_from_name_column(model: QAbstractItemModel | None, name_column: int) -> list[str]:
    if model is None:
        return []
    names: list[str] = []
    seen: set[str] = set()
    for row in range(model.rowCount()):
        name = parse_exercise_display_name(model.data(model.index(row, name_column)) or "")
        if name and name not in seen:
            seen.add(name)
            names.append(name)
    return names
```

</details>

## 🔧 Function `exercise_table_focus_column`

```python
def exercise_table_focus_column(table_name: str) -> int
```

Return the cell to select when jumping to a row in Exercises or Types.

<details>
<summary>Code:</summary>

```python
def exercise_table_focus_column(table_name: str) -> int:
    if table_name in {"exercises", "types"}:
        return _EXERCISE_TABLE_IMAGE_COLUMN
    return 0
```

</details>

## 🔧 Function `is_exercise_table_image_column`

```python
def is_exercise_table_image_column(column: int) -> bool
```

Return whether a table click landed on the exercise thumbnail.

<details>
<summary>Code:</summary>

```python
def is_exercise_table_image_column(column: int) -> bool:
    return column == _EXERCISE_TABLE_IMAGE_COLUMN
```

</details>

## 🔧 Function `prioritize_deferred_exercise_icons`

```python
def prioritize_deferred_exercise_icons(pending: OrderedDict[str, None], priority_names: Sequence[str]) -> None
```

Move still-pending names from `priority_names` to the front, keeping that order.

<details>
<summary>Code:</summary>

```python
def prioritize_deferred_exercise_icons(
    pending: OrderedDict[str, None],
    priority_names: Sequence[str],
) -> None:
    front = [name for name in priority_names if name in pending]
    for name in reversed(front):
        pending.move_to_end(name, last=False)
```

</details>
