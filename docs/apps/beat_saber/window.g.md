---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `window.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `Ui_MainWindow`](#%EF%B8%8F-class-ui_mainwindow)
  - [⚙️ Method `retranslateUi`](#%EF%B8%8F-method-retranslateui)
  - [⚙️ Method `setupUi`](#%EF%B8%8F-method-setupui)

</details>

## 🏛️ Class `Ui_MainWindow`

```python
class Ui_MainWindow(object)
```

_No docstring provided._

<details>
<summary>Code:</summary>

```python
class Ui_MainWindow(object):
    # setupUi

    def retranslateUi(self, MainWindow):
        MainWindow.setWindowTitle(QCoreApplication.translate("MainWindow", "Beat Saber tracker", None))
        self.action_sync_pc.setText(QCoreApplication.translate("MainWindow", "Sync from PC", None))
        self.action_sync_quest.setText(QCoreApplication.translate("MainWindow", "Sync from Quest", None))
        self.action_import_backups.setText(QCoreApplication.translate("MainWindow", "Import backups\u2026", None))
        self.action_import_pc_places.setText(QCoreApplication.translate("MainWindow", "Import PC places\u2026", None))
        self.action_import_quest_places.setText(
            QCoreApplication.translate("MainWindow", "Import Quest places\u2026", None)
        )
        self.action_refresh_catalog.setText(QCoreApplication.translate("MainWindow", "Refresh catalog", None))
        self.action_download_covers.setText(
            QCoreApplication.translate("MainWindow", "Download song covers\u2026", None)
        )
        # if QT_CONFIG(tooltip)
        self.action_download_covers.setToolTip(
            QCoreApplication.translate(
                "MainWindow", "Cancel background cover fetch and download missing covers with a progress toast.", None
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.action_download_album_covers.setText(
            QCoreApplication.translate("MainWindow", "Download album covers from Spotify\u2026", None)
        )
        # if QT_CONFIG(tooltip)
        self.action_download_album_covers.setToolTip(
            QCoreApplication.translate(
                "MainWindow", "Fetch dedicated Beat Saber pack covers from curated public Spotify playlists.", None
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.action_refresh_views.setText(QCoreApplication.translate("MainWindow", "Refresh views", None))
        self.action_export_pc.setText(QCoreApplication.translate("MainWindow", "Export from PC\u2026", None))
        # if QT_CONFIG(tooltip)
        self.action_export_pc.setToolTip(
            QCoreApplication.translate(
                "MainWindow",
                "Backup PC save files into a ZIP (does not write to the game). Also updates the tracker. Sync from PC only reads PlayerData into the tracker, without a ZIP.",
                None,
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.action_export_quest.setText(QCoreApplication.translate("MainWindow", "Export from Quest\u2026", None))
        # if QT_CONFIG(tooltip)
        self.action_export_quest.setToolTip(
            QCoreApplication.translate(
                "MainWindow",
                "Pull Quest save files into a ZIP via adb (does not write to the headset). Also updates the tracker. Sync from Quest only reads PlayerData into the tracker, without a ZIP.",
                None,
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.action_import_pc.setText(QCoreApplication.translate("MainWindow", "Import to PC\u2026", None))
        # if QT_CONFIG(tooltip)
        self.action_import_pc.setToolTip(
            QCoreApplication.translate("MainWindow", "Overwrite PC Beat Saber saves from a ZIP backup.", None)
        )
        # endif // QT_CONFIG(tooltip)
        self.action_import_quest.setText(QCoreApplication.translate("MainWindow", "Import to Quest\u2026", None))
        # if QT_CONFIG(tooltip)
        self.action_import_quest.setToolTip(
            QCoreApplication.translate(
                "MainWindow", "Push a ZIP backup onto Quest over adb (overwrites headset saves).", None
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.action_backup_db.setText(QCoreApplication.translate("MainWindow", "Backup DB", None))
        self.actionExit.setText(QCoreApplication.translate("MainWindow", "Exit", None))
        self.actionAbout.setText(QCoreApplication.translate("MainWindow", "About", None))
        self.label_summary.setText(QCoreApplication.translate("MainWindow", "Summary", None))
        self.label_source.setText(QCoreApplication.translate("MainWindow", "Source", None))
        self.combo_source.setItemText(0, QCoreApplication.translate("MainWindow", "Best (PC or Quest)", None))
        self.combo_source.setItemText(1, QCoreApplication.translate("MainWindow", "PC", None))
        self.combo_source.setItemText(2, QCoreApplication.translate("MainWindow", "Quest", None))

        self.label_difficulty.setText(QCoreApplication.translate("MainWindow", "Difficulty", None))
        self.combo_difficulty.setItemText(0, QCoreApplication.translate("MainWindow", "All", None))
        self.combo_difficulty.setItemText(1, QCoreApplication.translate("MainWindow", "Easy", None))
        self.combo_difficulty.setItemText(2, QCoreApplication.translate("MainWindow", "Normal", None))
        self.combo_difficulty.setItemText(3, QCoreApplication.translate("MainWindow", "Hard", None))
        self.combo_difficulty.setItemText(4, QCoreApplication.translate("MainWindow", "Expert", None))
        self.combo_difficulty.setItemText(5, QCoreApplication.translate("MainWindow", "Expert+", None))

        self.line_search.setPlaceholderText(QCoreApplication.translate("MainWindow", "Search song or pack\u2026", None))
        self.check_require_fc.setText(QCoreApplication.translate("MainWindow", "Require full combo", None))
        self.combo_place_sort.setItemText(0, QCoreApplication.translate("MainWindow", "Best place", None))
        self.combo_place_sort.setItemText(1, QCoreApplication.translate("MainWindow", "Newest screenshot", None))
        self.combo_place_sort.setItemText(2, QCoreApplication.translate("MainWindow", "Stale first", None))
        self.radio_history.setText(QCoreApplication.translate("MainWindow", "History", None))
        # if QT_CONFIG(tooltip)
        self.radio_history.setToolTip(
            QCoreApplication.translate("MainWindow", "Recent clear events from sync and import history.", None)
        )
        # endif // QT_CONFIG(tooltip)
        self.radio_missing.setText(QCoreApplication.translate("MainWindow", "Missing", None))
        # if QT_CONFIG(tooltip)
        self.radio_missing.setToolTip(
            QCoreApplication.translate(
                "MainWindow", "Highlight charts you still need; already cleared rows stay visible but pale.", None
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.radio_compare.setText(QCoreApplication.translate("MainWindow", "Compare", None))
        # if QT_CONFIG(tooltip)
        self.radio_compare.setToolTip(
            QCoreApplication.translate(
                "MainWindow", "Compare PC and Quest ranks; charts with no clear on either stay pale.", None
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.radio_places.setText(QCoreApplication.translate("MainWindow", "Places", None))
        # if QT_CONFIG(tooltip)
        self.radio_places.setToolTip(
            QCoreApplication.translate(
                "MainWindow",
                "Leaderboard places imported from screenshots, with freshness against local dat scores.",
                None,
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.label_mode_caption.setText(
            QCoreApplication.translate("MainWindow", "History: recent clear events from sync and import.", None)
        )
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_albums), QCoreApplication.translate("MainWindow", "Albums", None)
        )
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_scores), QCoreApplication.translate("MainWindow", "Scores", None)
        )
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_charts), QCoreApplication.translate("MainWindow", "Charts", None)
        )
        self.menuFile.setTitle(QCoreApplication.translate("MainWindow", "File", None))
        self.menuSync.setTitle(QCoreApplication.translate("MainWindow", "Sync", None))
        self.menuSaves.setTitle(QCoreApplication.translate("MainWindow", "Saves", None))
        self.menuHelp.setTitle(QCoreApplication.translate("MainWindow", "Help", None))

    def setupUi(self, MainWindow):
        if not MainWindow.objectName():
            MainWindow.setObjectName("main_window")
        MainWindow.resize(1100, 700)
        self.action_sync_pc = QAction(MainWindow)
        self.action_sync_pc.setObjectName("action_sync_pc")
        self.action_sync_quest = QAction(MainWindow)
        self.action_sync_quest.setObjectName("action_sync_quest")
        self.action_import_backups = QAction(MainWindow)
        self.action_import_backups.setObjectName("action_import_backups")
        self.action_import_pc_places = QAction(MainWindow)
        self.action_import_pc_places.setObjectName("action_import_pc_places")
        self.action_import_quest_places = QAction(MainWindow)
        self.action_import_quest_places.setObjectName("action_import_quest_places")
        self.action_refresh_catalog = QAction(MainWindow)
        self.action_refresh_catalog.setObjectName("action_refresh_catalog")
        self.action_download_covers = QAction(MainWindow)
        self.action_download_covers.setObjectName("action_download_covers")
        self.action_download_album_covers = QAction(MainWindow)
        self.action_download_album_covers.setObjectName("action_download_album_covers")
        self.action_refresh_views = QAction(MainWindow)
        self.action_refresh_views.setObjectName("action_refresh_views")
        self.action_export_pc = QAction(MainWindow)
        self.action_export_pc.setObjectName("action_export_pc")
        self.action_export_quest = QAction(MainWindow)
        self.action_export_quest.setObjectName("action_export_quest")
        self.action_import_pc = QAction(MainWindow)
        self.action_import_pc.setObjectName("action_import_pc")
        self.action_import_quest = QAction(MainWindow)
        self.action_import_quest.setObjectName("action_import_quest")
        self.action_backup_db = QAction(MainWindow)
        self.action_backup_db.setObjectName("action_backup_db")
        self.actionExit = QAction(MainWindow)
        self.actionExit.setObjectName("action_exit")
        self.actionAbout = QAction(MainWindow)
        self.actionAbout.setObjectName("action_about")
        self.centralWidget = QWidget(MainWindow)
        self.centralWidget.setObjectName("centralWidget")
        self.verticalLayout_root = QVBoxLayout(self.centralWidget)
        self.verticalLayout_root.setSpacing(0)
        self.verticalLayout_root.setObjectName("verticalLayout_root")
        self.verticalLayout_root.setContentsMargins(0, 0, 0, 0)
        self.tabWidget = QTabWidget(self.centralWidget)
        self.tabWidget.setObjectName("tabWidget")
        self.tab_albums = QWidget()
        self.tab_albums.setObjectName("tab_albums")
        self.verticalLayout_albums = QVBoxLayout(self.tab_albums)
        self.verticalLayout_albums.setObjectName("verticalLayout_albums")
        self.verticalLayout_albums.setContentsMargins(9, 9, 9, 9)
        self.frame_header = QFrame(self.tab_albums)
        self.frame_header.setObjectName("frame_header")
        self.frame_header.setFrameShape(QFrame.Shape.NoFrame)
        self.verticalLayout_header = QVBoxLayout(self.frame_header)
        self.verticalLayout_header.setObjectName("verticalLayout_header")
        self.verticalLayout_header.setContentsMargins(0, 0, 0, 0)
        self.label_summary = QLabel(self.frame_header)
        self.label_summary.setObjectName("label_summary")
        self.label_summary.setWordWrap(True)

        self.verticalLayout_header.addWidget(self.label_summary)

        self.horizontalLayout_filters = QHBoxLayout()
        self.horizontalLayout_filters.setObjectName("horizontalLayout_filters")
        self.label_source = QLabel(self.frame_header)
        self.label_source.setObjectName("label_source")

        self.horizontalLayout_filters.addWidget(self.label_source)

        self.combo_source = QComboBox(self.frame_header)
        self.combo_source.addItem("")
        self.combo_source.addItem("")
        self.combo_source.addItem("")
        self.combo_source.setObjectName("combo_source")

        self.horizontalLayout_filters.addWidget(self.combo_source)

        self.label_difficulty = QLabel(self.frame_header)
        self.label_difficulty.setObjectName("label_difficulty")

        self.horizontalLayout_filters.addWidget(self.label_difficulty)

        self.combo_difficulty = QComboBox(self.frame_header)
        self.combo_difficulty.addItem("")
        self.combo_difficulty.addItem("")
        self.combo_difficulty.addItem("")
        self.combo_difficulty.addItem("")
        self.combo_difficulty.addItem("")
        self.combo_difficulty.addItem("")
        self.combo_difficulty.setObjectName("combo_difficulty")

        self.horizontalLayout_filters.addWidget(self.combo_difficulty)

        self.line_search = QLineEdit(self.frame_header)
        self.line_search.setObjectName("line_search")

        self.horizontalLayout_filters.addWidget(self.line_search)

        self.check_require_fc = QCheckBox(self.frame_header)
        self.check_require_fc.setObjectName("check_require_fc")

        self.horizontalLayout_filters.addWidget(self.check_require_fc)

        self.combo_place_sort = QComboBox(self.frame_header)
        self.combo_place_sort.addItem("")
        self.combo_place_sort.addItem("")
        self.combo_place_sort.addItem("")
        self.combo_place_sort.setObjectName("combo_place_sort")

        self.horizontalLayout_filters.addWidget(self.combo_place_sort)

        self.horizontalSpacer_filters = QSpacerItem(40, 20, QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum)

        self.horizontalLayout_filters.addItem(self.horizontalSpacer_filters)

        self.verticalLayout_header.addLayout(self.horizontalLayout_filters)

        self.horizontalLayout_modes = QHBoxLayout()
        self.horizontalLayout_modes.setObjectName("horizontalLayout_modes")
        self.radio_history = QRadioButton(self.frame_header)
        self.radio_history.setObjectName("radio_history")
        self.radio_history.setChecked(True)

        self.horizontalLayout_modes.addWidget(self.radio_history)

        self.radio_missing = QRadioButton(self.frame_header)
        self.radio_missing.setObjectName("radio_missing")

        self.horizontalLayout_modes.addWidget(self.radio_missing)

        self.radio_compare = QRadioButton(self.frame_header)
        self.radio_compare.setObjectName("radio_compare")

        self.horizontalLayout_modes.addWidget(self.radio_compare)

        self.radio_places = QRadioButton(self.frame_header)
        self.radio_places.setObjectName("radio_places")

        self.horizontalLayout_modes.addWidget(self.radio_places)

        self.horizontalSpacer_modes = QSpacerItem(40, 20, QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum)

        self.horizontalLayout_modes.addItem(self.horizontalSpacer_modes)

        self.verticalLayout_header.addLayout(self.horizontalLayout_modes)

        self.label_mode_caption = QLabel(self.frame_header)
        self.label_mode_caption.setObjectName("label_mode_caption")
        self.label_mode_caption.setWordWrap(True)

        self.verticalLayout_header.addWidget(self.label_mode_caption)

        self.verticalLayout_albums.addWidget(self.frame_header)

        self.list_albums = QListWidget(self.tab_albums)
        self.list_albums.setObjectName("list_albums")

        self.verticalLayout_albums.addWidget(self.list_albums)

        self.tabWidget.addTab(self.tab_albums, "")
        self.tab_scores = QWidget()
        self.tab_scores.setObjectName("tab_scores")
        self.verticalLayout_scores = QVBoxLayout(self.tab_scores)
        self.verticalLayout_scores.setObjectName("verticalLayout_scores")
        self.verticalLayout_scores.setContentsMargins(9, 9, 9, 9)
        self.tableView_scores = QTableView(self.tab_scores)
        self.tableView_scores.setObjectName("tableView_scores")

        self.verticalLayout_scores.addWidget(self.tableView_scores)

        self.tabWidget.addTab(self.tab_scores, "")
        self.tab_charts = QWidget()
        self.tab_charts.setObjectName("tab_charts")
        self.verticalLayout_charts = QVBoxLayout(self.tab_charts)
        self.verticalLayout_charts.setSpacing(0)
        self.verticalLayout_charts.setObjectName("verticalLayout_charts")
        self.verticalLayout_charts.setContentsMargins(0, 0, 0, 0)
        self.widget_charts_host = QWidget(self.tab_charts)
        self.widget_charts_host.setObjectName("widget_charts_host")
        sizePolicy = QSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        sizePolicy.setHorizontalStretch(0)
        sizePolicy.setVerticalStretch(0)
        sizePolicy.setHeightForWidth(self.widget_charts_host.sizePolicy().hasHeightForWidth())
        self.widget_charts_host.setSizePolicy(sizePolicy)

        self.verticalLayout_charts.addWidget(self.widget_charts_host)

        self.tabWidget.addTab(self.tab_charts, "")

        self.verticalLayout_root.addWidget(self.tabWidget)

        MainWindow.setCentralWidget(self.centralWidget)
        self.menuBar = QMenuBar(MainWindow)
        self.menuBar.setObjectName("menuBar")
        self.menuBar.setGeometry(QRect(0, 0, 1100, 22))
        self.menuFile = QMenu(self.menuBar)
        self.menuFile.setObjectName("menu_file")
        self.menuSync = QMenu(self.menuBar)
        self.menuSync.setObjectName("menu_sync")
        self.menuSaves = QMenu(self.menuBar)
        self.menuSaves.setObjectName("menu_saves")
        self.menuHelp = QMenu(self.menuBar)
        self.menuHelp.setObjectName("menu_help")
        MainWindow.setMenuBar(self.menuBar)

        self.menuBar.addAction(self.menuFile.menuAction())
        self.menuBar.addAction(self.menuSync.menuAction())
        self.menuBar.addAction(self.menuSaves.menuAction())
        self.menuBar.addAction(self.menuHelp.menuAction())
        self.menuFile.addAction(self.actionExit)
        self.menuSync.addAction(self.action_sync_pc)
        self.menuSync.addAction(self.action_sync_quest)
        self.menuSync.addAction(self.action_import_pc_places)
        self.menuSync.addAction(self.action_import_quest_places)
        self.menuSync.addAction(self.action_import_backups)
        self.menuSync.addAction(self.action_refresh_catalog)
        self.menuSync.addAction(self.action_download_covers)
        self.menuSync.addAction(self.action_download_album_covers)
        self.menuSync.addAction(self.action_refresh_views)
        self.menuSaves.addAction(self.action_export_pc)
        self.menuSaves.addAction(self.action_export_quest)
        self.menuSaves.addAction(self.action_import_pc)
        self.menuSaves.addAction(self.action_import_quest)
        self.menuSaves.addAction(self.action_backup_db)
        self.menuHelp.addAction(self.actionAbout)

        self.retranslateUi(MainWindow)

        self.tabWidget.setCurrentIndex(0)

        QMetaObject.connectSlotsByName(MainWindow)
```

</details>

### ⚙️ Method `retranslateUi`

```python
def retranslateUi(self, MainWindow)
```

_No docstring provided._

<details>
<summary>Code:</summary>

```python
def retranslateUi(self, MainWindow):
        MainWindow.setWindowTitle(QCoreApplication.translate("MainWindow", "Beat Saber tracker", None))
        self.action_sync_pc.setText(QCoreApplication.translate("MainWindow", "Sync from PC", None))
        self.action_sync_quest.setText(QCoreApplication.translate("MainWindow", "Sync from Quest", None))
        self.action_import_backups.setText(QCoreApplication.translate("MainWindow", "Import backups\u2026", None))
        self.action_import_pc_places.setText(QCoreApplication.translate("MainWindow", "Import PC places\u2026", None))
        self.action_import_quest_places.setText(
            QCoreApplication.translate("MainWindow", "Import Quest places\u2026", None)
        )
        self.action_refresh_catalog.setText(QCoreApplication.translate("MainWindow", "Refresh catalog", None))
        self.action_download_covers.setText(
            QCoreApplication.translate("MainWindow", "Download song covers\u2026", None)
        )
        # if QT_CONFIG(tooltip)
        self.action_download_covers.setToolTip(
            QCoreApplication.translate(
                "MainWindow", "Cancel background cover fetch and download missing covers with a progress toast.", None
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.action_download_album_covers.setText(
            QCoreApplication.translate("MainWindow", "Download album covers from Spotify\u2026", None)
        )
        # if QT_CONFIG(tooltip)
        self.action_download_album_covers.setToolTip(
            QCoreApplication.translate(
                "MainWindow", "Fetch dedicated Beat Saber pack covers from curated public Spotify playlists.", None
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.action_refresh_views.setText(QCoreApplication.translate("MainWindow", "Refresh views", None))
        self.action_export_pc.setText(QCoreApplication.translate("MainWindow", "Export from PC\u2026", None))
        # if QT_CONFIG(tooltip)
        self.action_export_pc.setToolTip(
            QCoreApplication.translate(
                "MainWindow",
                "Backup PC save files into a ZIP (does not write to the game). Also updates the tracker. Sync from PC only reads PlayerData into the tracker, without a ZIP.",
                None,
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.action_export_quest.setText(QCoreApplication.translate("MainWindow", "Export from Quest\u2026", None))
        # if QT_CONFIG(tooltip)
        self.action_export_quest.setToolTip(
            QCoreApplication.translate(
                "MainWindow",
                "Pull Quest save files into a ZIP via adb (does not write to the headset). Also updates the tracker. Sync from Quest only reads PlayerData into the tracker, without a ZIP.",
                None,
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.action_import_pc.setText(QCoreApplication.translate("MainWindow", "Import to PC\u2026", None))
        # if QT_CONFIG(tooltip)
        self.action_import_pc.setToolTip(
            QCoreApplication.translate("MainWindow", "Overwrite PC Beat Saber saves from a ZIP backup.", None)
        )
        # endif // QT_CONFIG(tooltip)
        self.action_import_quest.setText(QCoreApplication.translate("MainWindow", "Import to Quest\u2026", None))
        # if QT_CONFIG(tooltip)
        self.action_import_quest.setToolTip(
            QCoreApplication.translate(
                "MainWindow", "Push a ZIP backup onto Quest over adb (overwrites headset saves).", None
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.action_backup_db.setText(QCoreApplication.translate("MainWindow", "Backup DB", None))
        self.actionExit.setText(QCoreApplication.translate("MainWindow", "Exit", None))
        self.actionAbout.setText(QCoreApplication.translate("MainWindow", "About", None))
        self.label_summary.setText(QCoreApplication.translate("MainWindow", "Summary", None))
        self.label_source.setText(QCoreApplication.translate("MainWindow", "Source", None))
        self.combo_source.setItemText(0, QCoreApplication.translate("MainWindow", "Best (PC or Quest)", None))
        self.combo_source.setItemText(1, QCoreApplication.translate("MainWindow", "PC", None))
        self.combo_source.setItemText(2, QCoreApplication.translate("MainWindow", "Quest", None))

        self.label_difficulty.setText(QCoreApplication.translate("MainWindow", "Difficulty", None))
        self.combo_difficulty.setItemText(0, QCoreApplication.translate("MainWindow", "All", None))
        self.combo_difficulty.setItemText(1, QCoreApplication.translate("MainWindow", "Easy", None))
        self.combo_difficulty.setItemText(2, QCoreApplication.translate("MainWindow", "Normal", None))
        self.combo_difficulty.setItemText(3, QCoreApplication.translate("MainWindow", "Hard", None))
        self.combo_difficulty.setItemText(4, QCoreApplication.translate("MainWindow", "Expert", None))
        self.combo_difficulty.setItemText(5, QCoreApplication.translate("MainWindow", "Expert+", None))

        self.line_search.setPlaceholderText(QCoreApplication.translate("MainWindow", "Search song or pack\u2026", None))
        self.check_require_fc.setText(QCoreApplication.translate("MainWindow", "Require full combo", None))
        self.combo_place_sort.setItemText(0, QCoreApplication.translate("MainWindow", "Best place", None))
        self.combo_place_sort.setItemText(1, QCoreApplication.translate("MainWindow", "Newest screenshot", None))
        self.combo_place_sort.setItemText(2, QCoreApplication.translate("MainWindow", "Stale first", None))
        self.radio_history.setText(QCoreApplication.translate("MainWindow", "History", None))
        # if QT_CONFIG(tooltip)
        self.radio_history.setToolTip(
            QCoreApplication.translate("MainWindow", "Recent clear events from sync and import history.", None)
        )
        # endif // QT_CONFIG(tooltip)
        self.radio_missing.setText(QCoreApplication.translate("MainWindow", "Missing", None))
        # if QT_CONFIG(tooltip)
        self.radio_missing.setToolTip(
            QCoreApplication.translate(
                "MainWindow", "Highlight charts you still need; already cleared rows stay visible but pale.", None
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.radio_compare.setText(QCoreApplication.translate("MainWindow", "Compare", None))
        # if QT_CONFIG(tooltip)
        self.radio_compare.setToolTip(
            QCoreApplication.translate(
                "MainWindow", "Compare PC and Quest ranks; charts with no clear on either stay pale.", None
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.radio_places.setText(QCoreApplication.translate("MainWindow", "Places", None))
        # if QT_CONFIG(tooltip)
        self.radio_places.setToolTip(
            QCoreApplication.translate(
                "MainWindow",
                "Leaderboard places imported from screenshots, with freshness against local dat scores.",
                None,
            )
        )
        # endif // QT_CONFIG(tooltip)
        self.label_mode_caption.setText(
            QCoreApplication.translate("MainWindow", "History: recent clear events from sync and import.", None)
        )
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_albums), QCoreApplication.translate("MainWindow", "Albums", None)
        )
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_scores), QCoreApplication.translate("MainWindow", "Scores", None)
        )
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_charts), QCoreApplication.translate("MainWindow", "Charts", None)
        )
        self.menuFile.setTitle(QCoreApplication.translate("MainWindow", "File", None))
        self.menuSync.setTitle(QCoreApplication.translate("MainWindow", "Sync", None))
        self.menuSaves.setTitle(QCoreApplication.translate("MainWindow", "Saves", None))
        self.menuHelp.setTitle(QCoreApplication.translate("MainWindow", "Help", None))
```

</details>

### ⚙️ Method `setupUi`

```python
def setupUi(self, MainWindow)
```

_No docstring provided._

<details>
<summary>Code:</summary>

```python
def setupUi(self, MainWindow):
        if not MainWindow.objectName():
            MainWindow.setObjectName("main_window")
        MainWindow.resize(1100, 700)
        self.action_sync_pc = QAction(MainWindow)
        self.action_sync_pc.setObjectName("action_sync_pc")
        self.action_sync_quest = QAction(MainWindow)
        self.action_sync_quest.setObjectName("action_sync_quest")
        self.action_import_backups = QAction(MainWindow)
        self.action_import_backups.setObjectName("action_import_backups")
        self.action_import_pc_places = QAction(MainWindow)
        self.action_import_pc_places.setObjectName("action_import_pc_places")
        self.action_import_quest_places = QAction(MainWindow)
        self.action_import_quest_places.setObjectName("action_import_quest_places")
        self.action_refresh_catalog = QAction(MainWindow)
        self.action_refresh_catalog.setObjectName("action_refresh_catalog")
        self.action_download_covers = QAction(MainWindow)
        self.action_download_covers.setObjectName("action_download_covers")
        self.action_download_album_covers = QAction(MainWindow)
        self.action_download_album_covers.setObjectName("action_download_album_covers")
        self.action_refresh_views = QAction(MainWindow)
        self.action_refresh_views.setObjectName("action_refresh_views")
        self.action_export_pc = QAction(MainWindow)
        self.action_export_pc.setObjectName("action_export_pc")
        self.action_export_quest = QAction(MainWindow)
        self.action_export_quest.setObjectName("action_export_quest")
        self.action_import_pc = QAction(MainWindow)
        self.action_import_pc.setObjectName("action_import_pc")
        self.action_import_quest = QAction(MainWindow)
        self.action_import_quest.setObjectName("action_import_quest")
        self.action_backup_db = QAction(MainWindow)
        self.action_backup_db.setObjectName("action_backup_db")
        self.actionExit = QAction(MainWindow)
        self.actionExit.setObjectName("action_exit")
        self.actionAbout = QAction(MainWindow)
        self.actionAbout.setObjectName("action_about")
        self.centralWidget = QWidget(MainWindow)
        self.centralWidget.setObjectName("centralWidget")
        self.verticalLayout_root = QVBoxLayout(self.centralWidget)
        self.verticalLayout_root.setSpacing(0)
        self.verticalLayout_root.setObjectName("verticalLayout_root")
        self.verticalLayout_root.setContentsMargins(0, 0, 0, 0)
        self.tabWidget = QTabWidget(self.centralWidget)
        self.tabWidget.setObjectName("tabWidget")
        self.tab_albums = QWidget()
        self.tab_albums.setObjectName("tab_albums")
        self.verticalLayout_albums = QVBoxLayout(self.tab_albums)
        self.verticalLayout_albums.setObjectName("verticalLayout_albums")
        self.verticalLayout_albums.setContentsMargins(9, 9, 9, 9)
        self.frame_header = QFrame(self.tab_albums)
        self.frame_header.setObjectName("frame_header")
        self.frame_header.setFrameShape(QFrame.Shape.NoFrame)
        self.verticalLayout_header = QVBoxLayout(self.frame_header)
        self.verticalLayout_header.setObjectName("verticalLayout_header")
        self.verticalLayout_header.setContentsMargins(0, 0, 0, 0)
        self.label_summary = QLabel(self.frame_header)
        self.label_summary.setObjectName("label_summary")
        self.label_summary.setWordWrap(True)

        self.verticalLayout_header.addWidget(self.label_summary)

        self.horizontalLayout_filters = QHBoxLayout()
        self.horizontalLayout_filters.setObjectName("horizontalLayout_filters")
        self.label_source = QLabel(self.frame_header)
        self.label_source.setObjectName("label_source")

        self.horizontalLayout_filters.addWidget(self.label_source)

        self.combo_source = QComboBox(self.frame_header)
        self.combo_source.addItem("")
        self.combo_source.addItem("")
        self.combo_source.addItem("")
        self.combo_source.setObjectName("combo_source")

        self.horizontalLayout_filters.addWidget(self.combo_source)

        self.label_difficulty = QLabel(self.frame_header)
        self.label_difficulty.setObjectName("label_difficulty")

        self.horizontalLayout_filters.addWidget(self.label_difficulty)

        self.combo_difficulty = QComboBox(self.frame_header)
        self.combo_difficulty.addItem("")
        self.combo_difficulty.addItem("")
        self.combo_difficulty.addItem("")
        self.combo_difficulty.addItem("")
        self.combo_difficulty.addItem("")
        self.combo_difficulty.addItem("")
        self.combo_difficulty.setObjectName("combo_difficulty")

        self.horizontalLayout_filters.addWidget(self.combo_difficulty)

        self.line_search = QLineEdit(self.frame_header)
        self.line_search.setObjectName("line_search")

        self.horizontalLayout_filters.addWidget(self.line_search)

        self.check_require_fc = QCheckBox(self.frame_header)
        self.check_require_fc.setObjectName("check_require_fc")

        self.horizontalLayout_filters.addWidget(self.check_require_fc)

        self.combo_place_sort = QComboBox(self.frame_header)
        self.combo_place_sort.addItem("")
        self.combo_place_sort.addItem("")
        self.combo_place_sort.addItem("")
        self.combo_place_sort.setObjectName("combo_place_sort")

        self.horizontalLayout_filters.addWidget(self.combo_place_sort)

        self.horizontalSpacer_filters = QSpacerItem(40, 20, QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum)

        self.horizontalLayout_filters.addItem(self.horizontalSpacer_filters)

        self.verticalLayout_header.addLayout(self.horizontalLayout_filters)

        self.horizontalLayout_modes = QHBoxLayout()
        self.horizontalLayout_modes.setObjectName("horizontalLayout_modes")
        self.radio_history = QRadioButton(self.frame_header)
        self.radio_history.setObjectName("radio_history")
        self.radio_history.setChecked(True)

        self.horizontalLayout_modes.addWidget(self.radio_history)

        self.radio_missing = QRadioButton(self.frame_header)
        self.radio_missing.setObjectName("radio_missing")

        self.horizontalLayout_modes.addWidget(self.radio_missing)

        self.radio_compare = QRadioButton(self.frame_header)
        self.radio_compare.setObjectName("radio_compare")

        self.horizontalLayout_modes.addWidget(self.radio_compare)

        self.radio_places = QRadioButton(self.frame_header)
        self.radio_places.setObjectName("radio_places")

        self.horizontalLayout_modes.addWidget(self.radio_places)

        self.horizontalSpacer_modes = QSpacerItem(40, 20, QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum)

        self.horizontalLayout_modes.addItem(self.horizontalSpacer_modes)

        self.verticalLayout_header.addLayout(self.horizontalLayout_modes)

        self.label_mode_caption = QLabel(self.frame_header)
        self.label_mode_caption.setObjectName("label_mode_caption")
        self.label_mode_caption.setWordWrap(True)

        self.verticalLayout_header.addWidget(self.label_mode_caption)

        self.verticalLayout_albums.addWidget(self.frame_header)

        self.list_albums = QListWidget(self.tab_albums)
        self.list_albums.setObjectName("list_albums")

        self.verticalLayout_albums.addWidget(self.list_albums)

        self.tabWidget.addTab(self.tab_albums, "")
        self.tab_scores = QWidget()
        self.tab_scores.setObjectName("tab_scores")
        self.verticalLayout_scores = QVBoxLayout(self.tab_scores)
        self.verticalLayout_scores.setObjectName("verticalLayout_scores")
        self.verticalLayout_scores.setContentsMargins(9, 9, 9, 9)
        self.tableView_scores = QTableView(self.tab_scores)
        self.tableView_scores.setObjectName("tableView_scores")

        self.verticalLayout_scores.addWidget(self.tableView_scores)

        self.tabWidget.addTab(self.tab_scores, "")
        self.tab_charts = QWidget()
        self.tab_charts.setObjectName("tab_charts")
        self.verticalLayout_charts = QVBoxLayout(self.tab_charts)
        self.verticalLayout_charts.setSpacing(0)
        self.verticalLayout_charts.setObjectName("verticalLayout_charts")
        self.verticalLayout_charts.setContentsMargins(0, 0, 0, 0)
        self.widget_charts_host = QWidget(self.tab_charts)
        self.widget_charts_host.setObjectName("widget_charts_host")
        sizePolicy = QSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        sizePolicy.setHorizontalStretch(0)
        sizePolicy.setVerticalStretch(0)
        sizePolicy.setHeightForWidth(self.widget_charts_host.sizePolicy().hasHeightForWidth())
        self.widget_charts_host.setSizePolicy(sizePolicy)

        self.verticalLayout_charts.addWidget(self.widget_charts_host)

        self.tabWidget.addTab(self.tab_charts, "")

        self.verticalLayout_root.addWidget(self.tabWidget)

        MainWindow.setCentralWidget(self.centralWidget)
        self.menuBar = QMenuBar(MainWindow)
        self.menuBar.setObjectName("menuBar")
        self.menuBar.setGeometry(QRect(0, 0, 1100, 22))
        self.menuFile = QMenu(self.menuBar)
        self.menuFile.setObjectName("menu_file")
        self.menuSync = QMenu(self.menuBar)
        self.menuSync.setObjectName("menu_sync")
        self.menuSaves = QMenu(self.menuBar)
        self.menuSaves.setObjectName("menu_saves")
        self.menuHelp = QMenu(self.menuBar)
        self.menuHelp.setObjectName("menu_help")
        MainWindow.setMenuBar(self.menuBar)

        self.menuBar.addAction(self.menuFile.menuAction())
        self.menuBar.addAction(self.menuSync.menuAction())
        self.menuBar.addAction(self.menuSaves.menuAction())
        self.menuBar.addAction(self.menuHelp.menuAction())
        self.menuFile.addAction(self.actionExit)
        self.menuSync.addAction(self.action_sync_pc)
        self.menuSync.addAction(self.action_sync_quest)
        self.menuSync.addAction(self.action_import_pc_places)
        self.menuSync.addAction(self.action_import_quest_places)
        self.menuSync.addAction(self.action_import_backups)
        self.menuSync.addAction(self.action_refresh_catalog)
        self.menuSync.addAction(self.action_download_covers)
        self.menuSync.addAction(self.action_download_album_covers)
        self.menuSync.addAction(self.action_refresh_views)
        self.menuSaves.addAction(self.action_export_pc)
        self.menuSaves.addAction(self.action_export_quest)
        self.menuSaves.addAction(self.action_import_pc)
        self.menuSaves.addAction(self.action_import_quest)
        self.menuSaves.addAction(self.action_backup_db)
        self.menuHelp.addAction(self.actionAbout)

        self.retranslateUi(MainWindow)

        self.tabWidget.setCurrentIndex(0)

        QMetaObject.connectSlotsByName(MainWindow)
```

</details>
