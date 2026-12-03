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
        MainWindow.setWindowTitle(QCoreApplication.translate("MainWindow", "Habit tracker", None))
        self.actionExit.setText(QCoreApplication.translate("MainWindow", "Exit", None))
        self.actionAbout.setText(QCoreApplication.translate("MainWindow", "About", None))
        self.action_habits_refresh.setText(QCoreApplication.translate("MainWindow", "Refresh Habits", None))
        self.action_habits_delete.setText(QCoreApplication.translate("MainWindow", "Delete Habit", None))
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_dashboard), QCoreApplication.translate("MainWindow", "Dashboard", None)
        )
        self.groupBox_habits_5.setTitle(QCoreApplication.translate("MainWindow", "Commands", None))
        self.pushButton_habits_delete.setText(QCoreApplication.translate("MainWindow", "Delete selected", None))
        self.pushButton_habits_refresh.setText(QCoreApplication.translate("MainWindow", "Refresh Table", None))
        self.pushButton_habits_show_all_records.setText(
            QCoreApplication.translate("MainWindow", "Show All Records", None)
        )
        self.pushButton_habits_export_csv.setText(QCoreApplication.translate("MainWindow", "Export Table", None))
        self.groupBox_habits_2.setTitle(QCoreApplication.translate("MainWindow", "Add New Habit", None))
        self.label_habits_5.setText(QCoreApplication.translate("MainWindow", "Name:", None))
        self.label_habit_emoji.setText(QCoreApplication.translate("MainWindow", "Emoji:", None))
        self.lineEdit_habit_emoji.setPlaceholderText(QCoreApplication.translate("MainWindow", "Emoji", None))
        self.pushButton_habit_choose_emoji.setText(QCoreApplication.translate("MainWindow", "Choose\u2026", None))
        self.checkBox_habit_is_bool.setText(QCoreApplication.translate("MainWindow", "Boolean (0 or 1 only)", None))
        self.pushButton_habit_add_new.setText(QCoreApplication.translate("MainWindow", "Add", None))
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_sets_of_habits), QCoreApplication.translate("MainWindow", "Habits", None)
        )
        self.label_filter_habit.setText(QCoreApplication.translate("MainWindow", "Habit:", None))
        self.label_filter_habit_year.setText(QCoreApplication.translate("MainWindow", "Year:", None))
        # if QT_CONFIG(tooltip)
        self.pushButton_charts_heatmap_prev_year.setToolTip(
            QCoreApplication.translate("MainWindow", "Previous year", None)
        )
        # endif // QT_CONFIG(tooltip)
        self.pushButton_charts_heatmap_prev_year.setText(QCoreApplication.translate("MainWindow", "\u2190", None))
        # if QT_CONFIG(tooltip)
        self.pushButton_charts_heatmap_next_year.setToolTip(QCoreApplication.translate("MainWindow", "Next year", None))
        # endif // QT_CONFIG(tooltip)
        self.pushButton_charts_heatmap_next_year.setText(QCoreApplication.translate("MainWindow", "\u2192", None))
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_charts), QCoreApplication.translate("MainWindow", "Charts", None)
        )
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_ticktick_stats), QCoreApplication.translate("MainWindow", "TickTick", None)
        )
        self.menuFile.setTitle(QCoreApplication.translate("MainWindow", "File", None))
        self.menuCommands.setTitle(QCoreApplication.translate("MainWindow", "Commands", None))
        self.menuHelp.setTitle(QCoreApplication.translate("MainWindow", "Help", None))

    def setupUi(self, MainWindow):
        if not MainWindow.objectName():
            MainWindow.setObjectName("main_window")
        MainWindow.resize(972, 574)
        self.actionExit = QAction(MainWindow)
        self.actionExit.setObjectName("actionExit")
        self.actionAbout = QAction(MainWindow)
        self.actionAbout.setObjectName("actionAbout")
        self.action_habits_refresh = QAction(MainWindow)
        self.action_habits_refresh.setObjectName("action_habits_refresh")
        self.action_habits_delete = QAction(MainWindow)
        self.action_habits_delete.setObjectName("action_habits_delete")
        self.centralWidget = QWidget(MainWindow)
        self.centralWidget.setObjectName("centralWidget")
        self.horizontalLayout = QHBoxLayout(self.centralWidget)
        self.horizontalLayout.setObjectName("horizontalLayout")
        self.horizontalLayout.setContentsMargins(0, 0, 0, 0)
        self.tabWidget = QTabWidget(self.centralWidget)
        self.tabWidget.setObjectName("tabWidget")
        self.tab_dashboard = QWidget()
        self.tab_dashboard.setObjectName("tab_dashboard")
        self.verticalLayout_dashboard = QVBoxLayout(self.tab_dashboard)
        self.verticalLayout_dashboard.setObjectName("verticalLayout_dashboard")
        self.verticalLayout_dashboard.setContentsMargins(0, 0, 0, 0)
        self.tabWidget.addTab(self.tab_dashboard, "")
        self.tab_sets_of_habits = QWidget()
        self.tab_sets_of_habits.setObjectName("tab_sets_of_habits")
        self.horizontalLayout_27 = QHBoxLayout(self.tab_sets_of_habits)
        self.horizontalLayout_27.setObjectName("horizontalLayout_27")
        self.horizontalLayout_27.setContentsMargins(0, 0, 0, 0)
        self.splitter_habits = QSplitter(self.tab_sets_of_habits)
        self.splitter_habits.setObjectName("splitter_habits")
        self.splitter_habits.setOrientation(Qt.Orientation.Horizontal)
        self.frame_habits = QFrame(self.splitter_habits)
        self.frame_habits.setObjectName("frame_habits")
        self.frame_habits.setStyleSheet("QFrame#frame_habits { border: none; }")
        self.frame_habits.setMinimumSize(QSize(350, 0))
        self.frame_habits.setMaximumSize(QSize(16777215, 16777215))
        self.frame_habits.setFrameShape(QFrame.Shape.NoFrame)
        self.frame_habits.setFrameShadow(QFrame.Shadow.Plain)
        self.verticalLayout_23 = QVBoxLayout(self.frame_habits)
        self.verticalLayout_23.setObjectName("verticalLayout_23")
        self.groupBox_habits_5 = QGroupBox(self.frame_habits)
        self.groupBox_habits_5.setObjectName("groupBox_habits_5")
        self.groupBox_habits_5.setMinimumSize(QSize(0, 0))
        self.verticalLayout_22 = QVBoxLayout(self.groupBox_habits_5)
        self.verticalLayout_22.setObjectName("verticalLayout_22")
        self.horizontalLayout_habits_8 = QHBoxLayout()
        self.horizontalLayout_habits_8.setObjectName("horizontalLayout_habits_8")
        self.pushButton_habits_delete = QPushButton(self.groupBox_habits_5)
        self.pushButton_habits_delete.setObjectName("pushButton_habits_delete")
        self.pushButton_habits_delete.setMinimumSize(QSize(80, 0))

        self.horizontalLayout_habits_8.addWidget(self.pushButton_habits_delete)

        self.pushButton_habits_refresh = QPushButton(self.groupBox_habits_5)
        self.pushButton_habits_refresh.setObjectName("pushButton_habits_refresh")
        self.pushButton_habits_refresh.setMinimumSize(QSize(80, 0))

        self.horizontalLayout_habits_8.addWidget(self.pushButton_habits_refresh)

        self.verticalLayout_22.addLayout(self.horizontalLayout_habits_8)

        self.horizontalLayout_habits_25 = QHBoxLayout()
        self.horizontalLayout_habits_25.setObjectName("horizontalLayout_habits_25")
        self.pushButton_habits_show_all_records = QPushButton(self.groupBox_habits_5)
        self.pushButton_habits_show_all_records.setObjectName("pushButton_habits_show_all_records")

        self.horizontalLayout_habits_25.addWidget(self.pushButton_habits_show_all_records)

        self.pushButton_habits_export_csv = QPushButton(self.groupBox_habits_5)
        self.pushButton_habits_export_csv.setObjectName("pushButton_habits_export_csv")
        self.pushButton_habits_export_csv.setMinimumSize(QSize(80, 0))

        self.horizontalLayout_habits_25.addWidget(self.pushButton_habits_export_csv)

        self.verticalLayout_22.addLayout(self.horizontalLayout_habits_25)

        self.verticalLayout_23.addWidget(self.groupBox_habits_5)

        self.groupBox_habits_2 = QGroupBox(self.frame_habits)
        self.groupBox_habits_2.setObjectName("groupBox_habits_2")
        self.verticalLayout_habits_10 = QVBoxLayout(self.groupBox_habits_2)
        self.verticalLayout_habits_10.setObjectName("verticalLayout_habits_10")
        self.horizontalLayout_habits_17 = QHBoxLayout()
        self.horizontalLayout_habits_17.setObjectName("horizontalLayout_habits_17")
        self.label_habits_5 = QLabel(self.groupBox_habits_2)
        self.label_habits_5.setObjectName("label_habits_5")
        self.label_habits_5.setMinimumSize(QSize(90, 0))

        self.horizontalLayout_habits_17.addWidget(self.label_habits_5)

        self.lineEdit_habit_name = QLineEdit(self.groupBox_habits_2)
        self.lineEdit_habit_name.setObjectName("lineEdit_habit_name")
        self.lineEdit_habit_name.setMinimumSize(QSize(70, 0))

        self.horizontalLayout_habits_17.addWidget(self.lineEdit_habit_name)

        self.verticalLayout_habits_10.addLayout(self.horizontalLayout_habits_17)

        self.horizontalLayout_habit_emoji = QHBoxLayout()
        self.horizontalLayout_habit_emoji.setObjectName("horizontalLayout_habit_emoji")
        self.label_habit_emoji = QLabel(self.groupBox_habits_2)
        self.label_habit_emoji.setObjectName("label_habit_emoji")
        self.label_habit_emoji.setMinimumSize(QSize(90, 0))

        self.horizontalLayout_habit_emoji.addWidget(self.label_habit_emoji)

        self.lineEdit_habit_emoji = QLineEdit(self.groupBox_habits_2)
        self.lineEdit_habit_emoji.setObjectName("lineEdit_habit_emoji")
        self.lineEdit_habit_emoji.setMaximumSize(QSize(80, 16777215))
        self.lineEdit_habit_emoji.setMaxLength(16)

        self.horizontalLayout_habit_emoji.addWidget(self.lineEdit_habit_emoji)

        self.pushButton_habit_choose_emoji = QPushButton(self.groupBox_habits_2)
        self.pushButton_habit_choose_emoji.setObjectName("pushButton_habit_choose_emoji")

        self.horizontalLayout_habit_emoji.addWidget(self.pushButton_habit_choose_emoji)

        self.horizontalSpacer_habit_emoji = QSpacerItem(
            40, 20, QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum
        )

        self.horizontalLayout_habit_emoji.addItem(self.horizontalSpacer_habit_emoji)

        self.verticalLayout_habits_10.addLayout(self.horizontalLayout_habit_emoji)

        self.checkBox_habit_is_bool = QCheckBox(self.groupBox_habits_2)
        self.checkBox_habit_is_bool.setObjectName("checkBox_habit_is_bool")

        self.verticalLayout_habits_10.addWidget(self.checkBox_habit_is_bool)

        self.horizontalLayout_habits_19 = QHBoxLayout()
        self.horizontalLayout_habits_19.setObjectName("horizontalLayout_habits_19")
        self.horizontalSpacer_habits_4 = QSpacerItem(40, 20, QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum)

        self.horizontalLayout_habits_19.addItem(self.horizontalSpacer_habits_4)

        self.pushButton_habit_add_new = QPushButton(self.groupBox_habits_2)
        self.pushButton_habit_add_new.setObjectName("pushButton_habit_add_new")

        self.horizontalLayout_habits_19.addWidget(self.pushButton_habit_add_new)

        self.verticalLayout_habits_10.addLayout(self.horizontalLayout_habits_19)

        self.verticalLayout_23.addWidget(self.groupBox_habits_2)

        self.tableView_habits = QTableView(self.frame_habits)
        self.tableView_habits.setObjectName("tableView_habits")

        self.verticalLayout_23.addWidget(self.tableView_habits)

        self.splitter_habits.addWidget(self.frame_habits)
        self.tableView_process_habits = QTableView(self.splitter_habits)
        self.tableView_process_habits.setObjectName("tableView_process_habits")
        self.splitter_habits.addWidget(self.tableView_process_habits)

        self.horizontalLayout_27.addWidget(self.splitter_habits)

        self.tabWidget.addTab(self.tab_sets_of_habits, "")
        self.tab_charts = QWidget()
        self.tab_charts.setObjectName("tab_charts")
        self.horizontalLayout_charts = QHBoxLayout(self.tab_charts)
        self.horizontalLayout_charts.setObjectName("horizontalLayout_charts")
        self.horizontalLayout_charts.setContentsMargins(0, 0, 0, 0)
        self.splitter_charts = QSplitter(self.tab_charts)
        self.splitter_charts.setObjectName("splitter_charts")
        self.splitter_charts.setOrientation(Qt.Orientation.Horizontal)
        self.layoutWidget = QWidget(self.splitter_charts)
        self.layoutWidget.setObjectName("layoutWidget")
        self.layoutWidget.setMinimumSize(QSize(150, 0))
        self.verticalLayout_24 = QVBoxLayout(self.layoutWidget)
        self.verticalLayout_24.setObjectName("verticalLayout_24")
        self.verticalLayout_24.setContentsMargins(0, 0, 0, 0)
        self.label_filter_habit = QLabel(self.layoutWidget)
        self.label_filter_habit.setObjectName("label_filter_habit")

        self.verticalLayout_24.addWidget(self.label_filter_habit)

        self.listView_filter_habit = QListView(self.layoutWidget)
        self.listView_filter_habit.setObjectName("listView_filter_habit")

        self.verticalLayout_24.addWidget(self.listView_filter_habit)

        self.label_filter_habit_year = QLabel(self.layoutWidget)
        self.label_filter_habit_year.setObjectName("label_filter_habit_year")

        self.verticalLayout_24.addWidget(self.label_filter_habit_year)

        self.listView_filter_habit_year = QListView(self.layoutWidget)
        self.listView_filter_habit_year.setObjectName("listView_filter_habit_year")

        self.verticalLayout_24.addWidget(self.listView_filter_habit_year)

        self.splitter_charts.addWidget(self.layoutWidget)
        self.widget_charts_heatmap = QWidget(self.splitter_charts)
        self.widget_charts_heatmap.setObjectName("widget_charts_heatmap")
        self.verticalLayout_charts_heatmap = QVBoxLayout(self.widget_charts_heatmap)
        self.verticalLayout_charts_heatmap.setSpacing(8)
        self.verticalLayout_charts_heatmap.setObjectName("verticalLayout_charts_heatmap")
        self.verticalLayout_charts_heatmap.setContentsMargins(0, 0, 0, 0)
        self.horizontalLayout_charts_heatmap_year = QHBoxLayout()
        self.horizontalLayout_charts_heatmap_year.setObjectName("horizontalLayout_charts_heatmap_year")
        self.pushButton_charts_heatmap_prev_year = QPushButton(self.widget_charts_heatmap)
        self.pushButton_charts_heatmap_prev_year.setObjectName("pushButton_charts_heatmap_prev_year")
        self.pushButton_charts_heatmap_prev_year.setMinimumSize(QSize(34, 34))
        self.pushButton_charts_heatmap_prev_year.setMaximumSize(QSize(34, 34))

        self.horizontalLayout_charts_heatmap_year.addWidget(self.pushButton_charts_heatmap_prev_year)

        self.horizontalSpacer_charts_heatmap_year = QSpacerItem(
            40, 20, QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum
        )

        self.horizontalLayout_charts_heatmap_year.addItem(self.horizontalSpacer_charts_heatmap_year)

        self.pushButton_charts_heatmap_next_year = QPushButton(self.widget_charts_heatmap)
        self.pushButton_charts_heatmap_next_year.setObjectName("pushButton_charts_heatmap_next_year")
        self.pushButton_charts_heatmap_next_year.setMinimumSize(QSize(34, 34))
        self.pushButton_charts_heatmap_next_year.setMaximumSize(QSize(34, 34))

        self.horizontalLayout_charts_heatmap_year.addWidget(self.pushButton_charts_heatmap_next_year)

        self.verticalLayout_charts_heatmap.addLayout(self.horizontalLayout_charts_heatmap_year)

        self.scrollArea_charts_process_habits = QScrollArea(self.widget_charts_heatmap)
        self.scrollArea_charts_process_habits.setObjectName("scrollArea_charts_process_habits")
        self.scrollArea_charts_process_habits.setMinimumSize(QSize(0, 301))
        self.scrollArea_charts_process_habits.setWidgetResizable(True)
        self.scrollAreaWidgetContents_charts_process_habits = QWidget()
        self.scrollAreaWidgetContents_charts_process_habits.setObjectName(
            "scrollAreaWidgetContents_charts_process_habits"
        )
        self.scrollAreaWidgetContents_charts_process_habits.setGeometry(QRect(0, 0, 294, 425))
        self.verticalLayout_charts_process_habits_content = QVBoxLayout(
            self.scrollAreaWidgetContents_charts_process_habits
        )
        self.verticalLayout_charts_process_habits_content.setObjectName("verticalLayout_charts_process_habits_content")
        self.scrollArea_charts_process_habits.setWidget(self.scrollAreaWidgetContents_charts_process_habits)

        self.verticalLayout_charts_heatmap.addWidget(self.scrollArea_charts_process_habits)

        self.splitter_charts.addWidget(self.widget_charts_heatmap)

        self.horizontalLayout_charts.addWidget(self.splitter_charts)

        self.tabWidget.addTab(self.tab_charts, "")
        self.tab_ticktick_stats = QWidget()
        self.tab_ticktick_stats.setObjectName("tab_ticktick_stats")
        self.verticalLayout_ticktick_stats = QVBoxLayout(self.tab_ticktick_stats)
        self.verticalLayout_ticktick_stats.setObjectName("verticalLayout_ticktick_stats")
        self.verticalLayout_ticktick_stats.setContentsMargins(0, 0, 0, 0)
        self.tabWidget.addTab(self.tab_ticktick_stats, "")

        self.horizontalLayout.addWidget(self.tabWidget)

        MainWindow.setCentralWidget(self.centralWidget)
        self.menuBar = QMenuBar(MainWindow)
        self.menuBar.setObjectName("menuBar")
        self.menuBar.setGeometry(QRect(0, 0, 972, 33))
        self.menuFile = QMenu(self.menuBar)
        self.menuFile.setObjectName("menuFile")
        self.menuCommands = QMenu(self.menuBar)
        self.menuCommands.setObjectName("menuCommands")
        self.menuHelp = QMenu(self.menuBar)
        self.menuHelp.setObjectName("menuHelp")
        MainWindow.setMenuBar(self.menuBar)

        self.menuBar.addAction(self.menuFile.menuAction())
        self.menuBar.addAction(self.menuCommands.menuAction())
        self.menuBar.addAction(self.menuHelp.menuAction())
        self.menuFile.addAction(self.actionExit)
        self.menuCommands.addAction(self.action_habits_refresh)
        self.menuCommands.addAction(self.action_habits_delete)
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
        MainWindow.setWindowTitle(QCoreApplication.translate("MainWindow", "Habit tracker", None))
        self.actionExit.setText(QCoreApplication.translate("MainWindow", "Exit", None))
        self.actionAbout.setText(QCoreApplication.translate("MainWindow", "About", None))
        self.action_habits_refresh.setText(QCoreApplication.translate("MainWindow", "Refresh Habits", None))
        self.action_habits_delete.setText(QCoreApplication.translate("MainWindow", "Delete Habit", None))
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_dashboard), QCoreApplication.translate("MainWindow", "Dashboard", None)
        )
        self.groupBox_habits_5.setTitle(QCoreApplication.translate("MainWindow", "Commands", None))
        self.pushButton_habits_delete.setText(QCoreApplication.translate("MainWindow", "Delete selected", None))
        self.pushButton_habits_refresh.setText(QCoreApplication.translate("MainWindow", "Refresh Table", None))
        self.pushButton_habits_show_all_records.setText(
            QCoreApplication.translate("MainWindow", "Show All Records", None)
        )
        self.pushButton_habits_export_csv.setText(QCoreApplication.translate("MainWindow", "Export Table", None))
        self.groupBox_habits_2.setTitle(QCoreApplication.translate("MainWindow", "Add New Habit", None))
        self.label_habits_5.setText(QCoreApplication.translate("MainWindow", "Name:", None))
        self.label_habit_emoji.setText(QCoreApplication.translate("MainWindow", "Emoji:", None))
        self.lineEdit_habit_emoji.setPlaceholderText(QCoreApplication.translate("MainWindow", "Emoji", None))
        self.pushButton_habit_choose_emoji.setText(QCoreApplication.translate("MainWindow", "Choose\u2026", None))
        self.checkBox_habit_is_bool.setText(QCoreApplication.translate("MainWindow", "Boolean (0 or 1 only)", None))
        self.pushButton_habit_add_new.setText(QCoreApplication.translate("MainWindow", "Add", None))
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_sets_of_habits), QCoreApplication.translate("MainWindow", "Habits", None)
        )
        self.label_filter_habit.setText(QCoreApplication.translate("MainWindow", "Habit:", None))
        self.label_filter_habit_year.setText(QCoreApplication.translate("MainWindow", "Year:", None))
        # if QT_CONFIG(tooltip)
        self.pushButton_charts_heatmap_prev_year.setToolTip(
            QCoreApplication.translate("MainWindow", "Previous year", None)
        )
        # endif // QT_CONFIG(tooltip)
        self.pushButton_charts_heatmap_prev_year.setText(QCoreApplication.translate("MainWindow", "\u2190", None))
        # if QT_CONFIG(tooltip)
        self.pushButton_charts_heatmap_next_year.setToolTip(QCoreApplication.translate("MainWindow", "Next year", None))
        # endif // QT_CONFIG(tooltip)
        self.pushButton_charts_heatmap_next_year.setText(QCoreApplication.translate("MainWindow", "\u2192", None))
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_charts), QCoreApplication.translate("MainWindow", "Charts", None)
        )
        self.tabWidget.setTabText(
            self.tabWidget.indexOf(self.tab_ticktick_stats), QCoreApplication.translate("MainWindow", "TickTick", None)
        )
        self.menuFile.setTitle(QCoreApplication.translate("MainWindow", "File", None))
        self.menuCommands.setTitle(QCoreApplication.translate("MainWindow", "Commands", None))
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
        MainWindow.resize(972, 574)
        self.actionExit = QAction(MainWindow)
        self.actionExit.setObjectName("actionExit")
        self.actionAbout = QAction(MainWindow)
        self.actionAbout.setObjectName("actionAbout")
        self.action_habits_refresh = QAction(MainWindow)
        self.action_habits_refresh.setObjectName("action_habits_refresh")
        self.action_habits_delete = QAction(MainWindow)
        self.action_habits_delete.setObjectName("action_habits_delete")
        self.centralWidget = QWidget(MainWindow)
        self.centralWidget.setObjectName("centralWidget")
        self.horizontalLayout = QHBoxLayout(self.centralWidget)
        self.horizontalLayout.setObjectName("horizontalLayout")
        self.horizontalLayout.setContentsMargins(0, 0, 0, 0)
        self.tabWidget = QTabWidget(self.centralWidget)
        self.tabWidget.setObjectName("tabWidget")
        self.tab_dashboard = QWidget()
        self.tab_dashboard.setObjectName("tab_dashboard")
        self.verticalLayout_dashboard = QVBoxLayout(self.tab_dashboard)
        self.verticalLayout_dashboard.setObjectName("verticalLayout_dashboard")
        self.verticalLayout_dashboard.setContentsMargins(0, 0, 0, 0)
        self.tabWidget.addTab(self.tab_dashboard, "")
        self.tab_sets_of_habits = QWidget()
        self.tab_sets_of_habits.setObjectName("tab_sets_of_habits")
        self.horizontalLayout_27 = QHBoxLayout(self.tab_sets_of_habits)
        self.horizontalLayout_27.setObjectName("horizontalLayout_27")
        self.horizontalLayout_27.setContentsMargins(0, 0, 0, 0)
        self.splitter_habits = QSplitter(self.tab_sets_of_habits)
        self.splitter_habits.setObjectName("splitter_habits")
        self.splitter_habits.setOrientation(Qt.Orientation.Horizontal)
        self.frame_habits = QFrame(self.splitter_habits)
        self.frame_habits.setObjectName("frame_habits")
        self.frame_habits.setStyleSheet("QFrame#frame_habits { border: none; }")
        self.frame_habits.setMinimumSize(QSize(350, 0))
        self.frame_habits.setMaximumSize(QSize(16777215, 16777215))
        self.frame_habits.setFrameShape(QFrame.Shape.NoFrame)
        self.frame_habits.setFrameShadow(QFrame.Shadow.Plain)
        self.verticalLayout_23 = QVBoxLayout(self.frame_habits)
        self.verticalLayout_23.setObjectName("verticalLayout_23")
        self.groupBox_habits_5 = QGroupBox(self.frame_habits)
        self.groupBox_habits_5.setObjectName("groupBox_habits_5")
        self.groupBox_habits_5.setMinimumSize(QSize(0, 0))
        self.verticalLayout_22 = QVBoxLayout(self.groupBox_habits_5)
        self.verticalLayout_22.setObjectName("verticalLayout_22")
        self.horizontalLayout_habits_8 = QHBoxLayout()
        self.horizontalLayout_habits_8.setObjectName("horizontalLayout_habits_8")
        self.pushButton_habits_delete = QPushButton(self.groupBox_habits_5)
        self.pushButton_habits_delete.setObjectName("pushButton_habits_delete")
        self.pushButton_habits_delete.setMinimumSize(QSize(80, 0))

        self.horizontalLayout_habits_8.addWidget(self.pushButton_habits_delete)

        self.pushButton_habits_refresh = QPushButton(self.groupBox_habits_5)
        self.pushButton_habits_refresh.setObjectName("pushButton_habits_refresh")
        self.pushButton_habits_refresh.setMinimumSize(QSize(80, 0))

        self.horizontalLayout_habits_8.addWidget(self.pushButton_habits_refresh)

        self.verticalLayout_22.addLayout(self.horizontalLayout_habits_8)

        self.horizontalLayout_habits_25 = QHBoxLayout()
        self.horizontalLayout_habits_25.setObjectName("horizontalLayout_habits_25")
        self.pushButton_habits_show_all_records = QPushButton(self.groupBox_habits_5)
        self.pushButton_habits_show_all_records.setObjectName("pushButton_habits_show_all_records")

        self.horizontalLayout_habits_25.addWidget(self.pushButton_habits_show_all_records)

        self.pushButton_habits_export_csv = QPushButton(self.groupBox_habits_5)
        self.pushButton_habits_export_csv.setObjectName("pushButton_habits_export_csv")
        self.pushButton_habits_export_csv.setMinimumSize(QSize(80, 0))

        self.horizontalLayout_habits_25.addWidget(self.pushButton_habits_export_csv)

        self.verticalLayout_22.addLayout(self.horizontalLayout_habits_25)

        self.verticalLayout_23.addWidget(self.groupBox_habits_5)

        self.groupBox_habits_2 = QGroupBox(self.frame_habits)
        self.groupBox_habits_2.setObjectName("groupBox_habits_2")
        self.verticalLayout_habits_10 = QVBoxLayout(self.groupBox_habits_2)
        self.verticalLayout_habits_10.setObjectName("verticalLayout_habits_10")
        self.horizontalLayout_habits_17 = QHBoxLayout()
        self.horizontalLayout_habits_17.setObjectName("horizontalLayout_habits_17")
        self.label_habits_5 = QLabel(self.groupBox_habits_2)
        self.label_habits_5.setObjectName("label_habits_5")
        self.label_habits_5.setMinimumSize(QSize(90, 0))

        self.horizontalLayout_habits_17.addWidget(self.label_habits_5)

        self.lineEdit_habit_name = QLineEdit(self.groupBox_habits_2)
        self.lineEdit_habit_name.setObjectName("lineEdit_habit_name")
        self.lineEdit_habit_name.setMinimumSize(QSize(70, 0))

        self.horizontalLayout_habits_17.addWidget(self.lineEdit_habit_name)

        self.verticalLayout_habits_10.addLayout(self.horizontalLayout_habits_17)

        self.horizontalLayout_habit_emoji = QHBoxLayout()
        self.horizontalLayout_habit_emoji.setObjectName("horizontalLayout_habit_emoji")
        self.label_habit_emoji = QLabel(self.groupBox_habits_2)
        self.label_habit_emoji.setObjectName("label_habit_emoji")
        self.label_habit_emoji.setMinimumSize(QSize(90, 0))

        self.horizontalLayout_habit_emoji.addWidget(self.label_habit_emoji)

        self.lineEdit_habit_emoji = QLineEdit(self.groupBox_habits_2)
        self.lineEdit_habit_emoji.setObjectName("lineEdit_habit_emoji")
        self.lineEdit_habit_emoji.setMaximumSize(QSize(80, 16777215))
        self.lineEdit_habit_emoji.setMaxLength(16)

        self.horizontalLayout_habit_emoji.addWidget(self.lineEdit_habit_emoji)

        self.pushButton_habit_choose_emoji = QPushButton(self.groupBox_habits_2)
        self.pushButton_habit_choose_emoji.setObjectName("pushButton_habit_choose_emoji")

        self.horizontalLayout_habit_emoji.addWidget(self.pushButton_habit_choose_emoji)

        self.horizontalSpacer_habit_emoji = QSpacerItem(
            40, 20, QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum
        )

        self.horizontalLayout_habit_emoji.addItem(self.horizontalSpacer_habit_emoji)

        self.verticalLayout_habits_10.addLayout(self.horizontalLayout_habit_emoji)

        self.checkBox_habit_is_bool = QCheckBox(self.groupBox_habits_2)
        self.checkBox_habit_is_bool.setObjectName("checkBox_habit_is_bool")

        self.verticalLayout_habits_10.addWidget(self.checkBox_habit_is_bool)

        self.horizontalLayout_habits_19 = QHBoxLayout()
        self.horizontalLayout_habits_19.setObjectName("horizontalLayout_habits_19")
        self.horizontalSpacer_habits_4 = QSpacerItem(40, 20, QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum)

        self.horizontalLayout_habits_19.addItem(self.horizontalSpacer_habits_4)

        self.pushButton_habit_add_new = QPushButton(self.groupBox_habits_2)
        self.pushButton_habit_add_new.setObjectName("pushButton_habit_add_new")

        self.horizontalLayout_habits_19.addWidget(self.pushButton_habit_add_new)

        self.verticalLayout_habits_10.addLayout(self.horizontalLayout_habits_19)

        self.verticalLayout_23.addWidget(self.groupBox_habits_2)

        self.tableView_habits = QTableView(self.frame_habits)
        self.tableView_habits.setObjectName("tableView_habits")

        self.verticalLayout_23.addWidget(self.tableView_habits)

        self.splitter_habits.addWidget(self.frame_habits)
        self.tableView_process_habits = QTableView(self.splitter_habits)
        self.tableView_process_habits.setObjectName("tableView_process_habits")
        self.splitter_habits.addWidget(self.tableView_process_habits)

        self.horizontalLayout_27.addWidget(self.splitter_habits)

        self.tabWidget.addTab(self.tab_sets_of_habits, "")
        self.tab_charts = QWidget()
        self.tab_charts.setObjectName("tab_charts")
        self.horizontalLayout_charts = QHBoxLayout(self.tab_charts)
        self.horizontalLayout_charts.setObjectName("horizontalLayout_charts")
        self.horizontalLayout_charts.setContentsMargins(0, 0, 0, 0)
        self.splitter_charts = QSplitter(self.tab_charts)
        self.splitter_charts.setObjectName("splitter_charts")
        self.splitter_charts.setOrientation(Qt.Orientation.Horizontal)
        self.layoutWidget = QWidget(self.splitter_charts)
        self.layoutWidget.setObjectName("layoutWidget")
        self.layoutWidget.setMinimumSize(QSize(150, 0))
        self.verticalLayout_24 = QVBoxLayout(self.layoutWidget)
        self.verticalLayout_24.setObjectName("verticalLayout_24")
        self.verticalLayout_24.setContentsMargins(0, 0, 0, 0)
        self.label_filter_habit = QLabel(self.layoutWidget)
        self.label_filter_habit.setObjectName("label_filter_habit")

        self.verticalLayout_24.addWidget(self.label_filter_habit)

        self.listView_filter_habit = QListView(self.layoutWidget)
        self.listView_filter_habit.setObjectName("listView_filter_habit")

        self.verticalLayout_24.addWidget(self.listView_filter_habit)

        self.label_filter_habit_year = QLabel(self.layoutWidget)
        self.label_filter_habit_year.setObjectName("label_filter_habit_year")

        self.verticalLayout_24.addWidget(self.label_filter_habit_year)

        self.listView_filter_habit_year = QListView(self.layoutWidget)
        self.listView_filter_habit_year.setObjectName("listView_filter_habit_year")

        self.verticalLayout_24.addWidget(self.listView_filter_habit_year)

        self.splitter_charts.addWidget(self.layoutWidget)
        self.widget_charts_heatmap = QWidget(self.splitter_charts)
        self.widget_charts_heatmap.setObjectName("widget_charts_heatmap")
        self.verticalLayout_charts_heatmap = QVBoxLayout(self.widget_charts_heatmap)
        self.verticalLayout_charts_heatmap.setSpacing(8)
        self.verticalLayout_charts_heatmap.setObjectName("verticalLayout_charts_heatmap")
        self.verticalLayout_charts_heatmap.setContentsMargins(0, 0, 0, 0)
        self.horizontalLayout_charts_heatmap_year = QHBoxLayout()
        self.horizontalLayout_charts_heatmap_year.setObjectName("horizontalLayout_charts_heatmap_year")
        self.pushButton_charts_heatmap_prev_year = QPushButton(self.widget_charts_heatmap)
        self.pushButton_charts_heatmap_prev_year.setObjectName("pushButton_charts_heatmap_prev_year")
        self.pushButton_charts_heatmap_prev_year.setMinimumSize(QSize(34, 34))
        self.pushButton_charts_heatmap_prev_year.setMaximumSize(QSize(34, 34))

        self.horizontalLayout_charts_heatmap_year.addWidget(self.pushButton_charts_heatmap_prev_year)

        self.horizontalSpacer_charts_heatmap_year = QSpacerItem(
            40, 20, QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum
        )

        self.horizontalLayout_charts_heatmap_year.addItem(self.horizontalSpacer_charts_heatmap_year)

        self.pushButton_charts_heatmap_next_year = QPushButton(self.widget_charts_heatmap)
        self.pushButton_charts_heatmap_next_year.setObjectName("pushButton_charts_heatmap_next_year")
        self.pushButton_charts_heatmap_next_year.setMinimumSize(QSize(34, 34))
        self.pushButton_charts_heatmap_next_year.setMaximumSize(QSize(34, 34))

        self.horizontalLayout_charts_heatmap_year.addWidget(self.pushButton_charts_heatmap_next_year)

        self.verticalLayout_charts_heatmap.addLayout(self.horizontalLayout_charts_heatmap_year)

        self.scrollArea_charts_process_habits = QScrollArea(self.widget_charts_heatmap)
        self.scrollArea_charts_process_habits.setObjectName("scrollArea_charts_process_habits")
        self.scrollArea_charts_process_habits.setMinimumSize(QSize(0, 301))
        self.scrollArea_charts_process_habits.setWidgetResizable(True)
        self.scrollAreaWidgetContents_charts_process_habits = QWidget()
        self.scrollAreaWidgetContents_charts_process_habits.setObjectName(
            "scrollAreaWidgetContents_charts_process_habits"
        )
        self.scrollAreaWidgetContents_charts_process_habits.setGeometry(QRect(0, 0, 294, 425))
        self.verticalLayout_charts_process_habits_content = QVBoxLayout(
            self.scrollAreaWidgetContents_charts_process_habits
        )
        self.verticalLayout_charts_process_habits_content.setObjectName("verticalLayout_charts_process_habits_content")
        self.scrollArea_charts_process_habits.setWidget(self.scrollAreaWidgetContents_charts_process_habits)

        self.verticalLayout_charts_heatmap.addWidget(self.scrollArea_charts_process_habits)

        self.splitter_charts.addWidget(self.widget_charts_heatmap)

        self.horizontalLayout_charts.addWidget(self.splitter_charts)

        self.tabWidget.addTab(self.tab_charts, "")
        self.tab_ticktick_stats = QWidget()
        self.tab_ticktick_stats.setObjectName("tab_ticktick_stats")
        self.verticalLayout_ticktick_stats = QVBoxLayout(self.tab_ticktick_stats)
        self.verticalLayout_ticktick_stats.setObjectName("verticalLayout_ticktick_stats")
        self.verticalLayout_ticktick_stats.setContentsMargins(0, 0, 0, 0)
        self.tabWidget.addTab(self.tab_ticktick_stats, "")

        self.horizontalLayout.addWidget(self.tabWidget)

        MainWindow.setCentralWidget(self.centralWidget)
        self.menuBar = QMenuBar(MainWindow)
        self.menuBar.setObjectName("menuBar")
        self.menuBar.setGeometry(QRect(0, 0, 972, 33))
        self.menuFile = QMenu(self.menuBar)
        self.menuFile.setObjectName("menuFile")
        self.menuCommands = QMenu(self.menuBar)
        self.menuCommands.setObjectName("menuCommands")
        self.menuHelp = QMenu(self.menuBar)
        self.menuHelp.setObjectName("menuHelp")
        MainWindow.setMenuBar(self.menuBar)

        self.menuBar.addAction(self.menuFile.menuAction())
        self.menuBar.addAction(self.menuCommands.menuAction())
        self.menuBar.addAction(self.menuHelp.menuAction())
        self.menuFile.addAction(self.actionExit)
        self.menuCommands.addAction(self.action_habits_refresh)
        self.menuCommands.addAction(self.action_habits_delete)
        self.menuHelp.addAction(self.actionAbout)

        self.retranslateUi(MainWindow)

        self.tabWidget.setCurrentIndex(0)

        QMetaObject.connectSlotsByName(MainWindow)
```

</details>
