---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `dialogs.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `AlbumSongsDialog`](#%EF%B8%8F-class-albumsongsdialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
- [🏛️ Class `SongDetailDialog`](#%EF%B8%8F-class-songdetaildialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-1)

</details>

## 🏛️ Class `AlbumSongsDialog`

```python
class AlbumSongsDialog(QDialog)
```

Modal dialog listing songs in one pack; opens song detail on activate.

<details>
<summary>Code:</summary>

```python
class AlbumSongsDialog(QDialog):

    def __init__(
        self,
        parent: QWidget | None,
        *,
        db_manager: DatabaseManager,
        pack: str,
    ) -> None:
        """Build the album songs dialog for `pack`."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self._db_manager = db_manager
        self.setWindowTitle(pack)
        self.resize(720, 560)

        songs = db_manager.list_pack_songs(pack)
        root = QVBoxLayout(self)

        header = QHBoxLayout()
        cover = QLabel(self)
        cover.setFixedSize(_COVER_EDGE, _COVER_EDGE)
        cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        level_ids = [song.level_id for song in songs]
        cover_path = covers.resolve_cached_pack_cover(db_manager.db_path, pack, level_ids)
        cover.setPixmap(_load_cover_pixmap(cover_path, _COVER_EDGE))
        header.addWidget(cover)
        meta = QVBoxLayout()
        title = QLabel(pack, self)
        title_font = title.font()
        title_font.setPointSize(title_font.pointSize() + 3)
        title_font.setBold(True)
        title.setFont(title_font)
        meta.addWidget(title)
        meta.addWidget(QLabel(f"{len(songs)} songs", self))
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        root.addLayout(header)

        self.list_widget = QListWidget(self)
        self.list_widget.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        self.list_widget.itemActivated.connect(self._open_song)
        self.list_widget.itemDoubleClicked.connect(self._open_song)
        for song in songs:
            self._add_song_item(song)
        root.addWidget(self.list_widget, stretch=1)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)

    def _add_song_item(self, song: PackSongSummary) -> None:
        item = QListWidgetItem()
        item.setData(_ROLE_LEVEL_ID, song.level_id)
        item.setText(f"{song.title}\n{song.summary}")
        thumb = covers.resolve_cached_song_cover(self._db_manager.db_path, song.level_id)
        item.setIcon(QIcon(_load_cover_pixmap(thumb, _THUMB_EDGE)))
        line_count = max(2, song.summary.count("\n") + 2)
        item.setSizeHint(QSize(240, max(_THUMB_EDGE + 18, 18 * line_count)))
        self.list_widget.addItem(item)

    def _open_song(self, item: QListWidgetItem) -> None:
        level_id = item.data(_ROLE_LEVEL_ID)
        if not isinstance(level_id, str) or not level_id:
            return
        dialog = SongDetailDialog(self, db_manager=self._db_manager, level_id=level_id)
        dialog.exec()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, *, db_manager: DatabaseManager, pack: str) -> None
```

Build the album songs dialog for `pack`.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None,
        *,
        db_manager: DatabaseManager,
        pack: str,
    ) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self._db_manager = db_manager
        self.setWindowTitle(pack)
        self.resize(720, 560)

        songs = db_manager.list_pack_songs(pack)
        root = QVBoxLayout(self)

        header = QHBoxLayout()
        cover = QLabel(self)
        cover.setFixedSize(_COVER_EDGE, _COVER_EDGE)
        cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        level_ids = [song.level_id for song in songs]
        cover_path = covers.resolve_cached_pack_cover(db_manager.db_path, pack, level_ids)
        cover.setPixmap(_load_cover_pixmap(cover_path, _COVER_EDGE))
        header.addWidget(cover)
        meta = QVBoxLayout()
        title = QLabel(pack, self)
        title_font = title.font()
        title_font.setPointSize(title_font.pointSize() + 3)
        title_font.setBold(True)
        title.setFont(title_font)
        meta.addWidget(title)
        meta.addWidget(QLabel(f"{len(songs)} songs", self))
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        root.addLayout(header)

        self.list_widget = QListWidget(self)
        self.list_widget.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        self.list_widget.itemActivated.connect(self._open_song)
        self.list_widget.itemDoubleClicked.connect(self._open_song)
        for song in songs:
            self._add_song_item(song)
        root.addWidget(self.list_widget, stretch=1)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)
```

</details>

## 🏛️ Class `SongDetailDialog`

```python
class SongDetailDialog(QDialog)
```

Modal dialog with cover, PC/Quest clears matrix, and recent history.

<details>
<summary>Code:</summary>

```python
class SongDetailDialog(QDialog):

    def __init__(
        self,
        parent: QWidget | None,
        *,
        db_manager: DatabaseManager,
        level_id: str,
    ) -> None:
        """Build the song detail dialog for `level_id`."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        detail = db_manager.song_detail(level_id)
        if detail is None:
            self.setWindowTitle("Song")
            layout = QVBoxLayout(self)
            layout.addWidget(QLabel("Song not found."))
            buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
            buttons.rejected.connect(self.reject)
            buttons.accepted.connect(self.accept)
            layout.addWidget(buttons)
            apply_lucide_dialog_buttons(buttons)
            return

        self.setWindowTitle(detail.title)
        self.resize(860, 640)
        root = QVBoxLayout(self)

        header = QHBoxLayout()
        cover = QLabel(self)
        cover.setFixedSize(_COVER_EDGE, _COVER_EDGE)
        cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        cover_path = covers.resolve_cached_song_cover(db_manager.db_path, detail.level_id)
        cover.setPixmap(_load_cover_pixmap(cover_path, _COVER_EDGE))
        header.addWidget(cover)

        meta = QVBoxLayout()
        title = QLabel(detail.title, self)
        title.setWordWrap(True)
        title_font = title.font()
        title_font.setPointSize(title_font.pointSize() + 4)
        title_font.setBold(True)
        title.setFont(title_font)
        meta.addWidget(title)
        pack_line = detail.pack or "—"
        meta.addWidget(QLabel(f"Pack: {pack_line}", self))
        meta.addWidget(QLabel(f"level_id: {detail.level_id}", self))
        new_pc = any(row.pc is not None and row.pc.is_new for row in detail.charts)
        new_quest = any(row.quest is not None and row.quest.is_new for row in detail.charts)
        if new_pc or new_quest:
            badges = QHBoxLayout()
            if new_pc:
                badges.addWidget(_source_badge_label(self, "PC", SELECTION_BORDER))
            if new_quest:
                badges.addWidget(_source_badge_label(self, "Quest", BUTTON_DANGER_BG))
            badges.addStretch(1)
            meta.addLayout(badges)
        legend = QLabel(
            "Green = SS + Full Combo · Amber = SS without Full Combo · "
            "Red = not SS or missing Full Combo · — = not cleared",
            self,
        )
        legend.setWordWrap(True)
        legend.setStyleSheet(f"color: {MUTED_TEXT};")
        meta.addWidget(legend)
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        root.addLayout(header)

        root.addWidget(QLabel("Clears (PC · Quest)", self))
        root.addWidget(_progress_table(self, detail.charts), stretch=3)

        history_pc = tuple(row for row in detail.history if row.source == "pc")
        history_quest = tuple(row for row in detail.history if row.source == "quest")
        history_row = QHBoxLayout()
        pc_col = QVBoxLayout()
        pc_col.addWidget(QLabel("Recent history · PC", self))
        pc_col.addWidget(_history_table(self, history_pc), stretch=1)
        quest_col = QVBoxLayout()
        quest_col.addWidget(QLabel("Recent history · Quest", self))
        quest_col.addWidget(_history_table(self, history_quest), stretch=1)
        history_row.addLayout(pc_col, stretch=1)
        history_row.addLayout(quest_col, stretch=1)
        root.addLayout(history_row, stretch=2)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, *, db_manager: DatabaseManager, level_id: str) -> None
```

Build the song detail dialog for `level_id`.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None,
        *,
        db_manager: DatabaseManager,
        level_id: str,
    ) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        detail = db_manager.song_detail(level_id)
        if detail is None:
            self.setWindowTitle("Song")
            layout = QVBoxLayout(self)
            layout.addWidget(QLabel("Song not found."))
            buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
            buttons.rejected.connect(self.reject)
            buttons.accepted.connect(self.accept)
            layout.addWidget(buttons)
            apply_lucide_dialog_buttons(buttons)
            return

        self.setWindowTitle(detail.title)
        self.resize(860, 640)
        root = QVBoxLayout(self)

        header = QHBoxLayout()
        cover = QLabel(self)
        cover.setFixedSize(_COVER_EDGE, _COVER_EDGE)
        cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        cover_path = covers.resolve_cached_song_cover(db_manager.db_path, detail.level_id)
        cover.setPixmap(_load_cover_pixmap(cover_path, _COVER_EDGE))
        header.addWidget(cover)

        meta = QVBoxLayout()
        title = QLabel(detail.title, self)
        title.setWordWrap(True)
        title_font = title.font()
        title_font.setPointSize(title_font.pointSize() + 4)
        title_font.setBold(True)
        title.setFont(title_font)
        meta.addWidget(title)
        pack_line = detail.pack or "—"
        meta.addWidget(QLabel(f"Pack: {pack_line}", self))
        meta.addWidget(QLabel(f"level_id: {detail.level_id}", self))
        new_pc = any(row.pc is not None and row.pc.is_new for row in detail.charts)
        new_quest = any(row.quest is not None and row.quest.is_new for row in detail.charts)
        if new_pc or new_quest:
            badges = QHBoxLayout()
            if new_pc:
                badges.addWidget(_source_badge_label(self, "PC", SELECTION_BORDER))
            if new_quest:
                badges.addWidget(_source_badge_label(self, "Quest", BUTTON_DANGER_BG))
            badges.addStretch(1)
            meta.addLayout(badges)
        legend = QLabel(
            "Green = SS + Full Combo · Amber = SS without Full Combo · "
            "Red = not SS or missing Full Combo · — = not cleared",
            self,
        )
        legend.setWordWrap(True)
        legend.setStyleSheet(f"color: {MUTED_TEXT};")
        meta.addWidget(legend)
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        root.addLayout(header)

        root.addWidget(QLabel("Clears (PC · Quest)", self))
        root.addWidget(_progress_table(self, detail.charts), stretch=3)

        history_pc = tuple(row for row in detail.history if row.source == "pc")
        history_quest = tuple(row for row in detail.history if row.source == "quest")
        history_row = QHBoxLayout()
        pc_col = QVBoxLayout()
        pc_col.addWidget(QLabel("Recent history · PC", self))
        pc_col.addWidget(_history_table(self, history_pc), stretch=1)
        quest_col = QVBoxLayout()
        quest_col.addWidget(QLabel("Recent history · Quest", self))
        quest_col.addWidget(_history_table(self, history_quest), stretch=1)
        history_row.addLayout(pc_col, stretch=1)
        history_row.addLayout(quest_col, stretch=1)
        root.addLayout(history_row, stretch=2)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close, self)
        buttons.rejected.connect(self.reject)
        buttons.accepted.connect(self.accept)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)
```

</details>
