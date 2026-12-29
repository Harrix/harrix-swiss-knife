---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `album_detail.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `AlbumDetailPanel`](#%EF%B8%8F-class-albumdetailpanel)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `clear`](#%EF%B8%8F-method-clear)
  - [⚙️ Method `current_pack`](#%EF%B8%8F-method-current_pack)
  - [⚙️ Method `set_clear_goal`](#%EF%B8%8F-method-set_clear_goal)
  - [⚙️ Method `set_pack`](#%EF%B8%8F-method-set_pack)
  - [⚙️ Method `set_require_screenshot`](#%EF%B8%8F-method-set_require_screenshot)
- [🏛️ Class `AlbumSongCard`](#%EF%B8%8F-class-albumsongcard)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-1)
  - [⚙️ Method `level_id`](#%EF%B8%8F-method-level_id)
  - [⚙️ Method `mousePressEvent`](#%EF%B8%8F-method-mousepressevent)
  - [⚙️ Method `mouseReleaseEvent`](#%EF%B8%8F-method-mousereleaseevent)

</details>

## 🏛️ Class `AlbumDetailPanel`

```python
class AlbumDetailPanel(QWidget)
```

Right-hand album panel: pack header plus Fluent song cards.

<details>
<summary>Code:</summary>

```python
class AlbumDetailPanel(QWidget):

    song_activated = Signal(str)

    def __init__(self, parent: QWidget | None = None) -> None:
        """Create an empty album detail panel."""
        super().__init__(parent)
        self._db_manager: DatabaseManager | None = None
        self._pack = ""
        self._clear_goal = CLEAR_GOAL_DEFAULT
        self._require_screenshot = False
        self.setMinimumWidth(360)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)

        root = QVBoxLayout(self)
        root.setContentsMargins(0, 0, 0, 0)
        root.setSpacing(SPACE_M)

        self._empty = QLabel("Select an album to see songs and clears.", self)
        self._empty.setWordWrap(True)
        self._empty.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._empty.setStyleSheet(f"color: {MUTED_TEXT}; padding: 24px;")
        root.addWidget(self._empty, stretch=1)

        self._content = QWidget(self)
        self._content.setVisible(False)
        content_layout = QVBoxLayout(self._content)
        content_layout.setContentsMargins(0, 0, 0, 0)
        content_layout.setSpacing(SPACE_M)

        header = QHBoxLayout()
        header.setSpacing(SPACE_M)
        self._pack_cover = QLabel(self._content)
        self._pack_cover.setFixedSize(_PACK_COVER_SLOT, _PACK_COVER_SLOT)
        self._pack_cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        header.addWidget(self._pack_cover)
        meta = QVBoxLayout()
        meta.setSpacing(SPACE_XS)
        self._pack_title = QLabel(self._content)
        self._pack_title.setWordWrap(True)
        title_font = self._pack_title.font()
        title_font.setBold(True)
        title_font.setPointSize(title_font.pointSize() + 2)
        self._pack_title.setFont(title_font)
        meta.addWidget(self._pack_title)
        self._pack_subtitle = QLabel(self._content)
        self._pack_subtitle.setStyleSheet(f"color: {MUTED_TEXT};")
        self._pack_subtitle.setWordWrap(True)
        meta.addWidget(self._pack_subtitle)
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        content_layout.addLayout(header)

        self._scroll = FluentScrollArea(self._content)
        self._songs_host = QWidget(self._scroll)
        self._songs_layout = QVBoxLayout(self._songs_host)
        self._songs_layout.setContentsMargins(0, 0, SPACE_S, 0)
        self._songs_layout.setSpacing(SPACE_S)
        self._songs_layout.addStretch(1)
        self._scroll.setWidget(self._songs_host)
        content_layout.addWidget(self._scroll, stretch=1)
        root.addWidget(self._content, stretch=1)

    def clear(self) -> None:
        """Show the empty state and drop the current pack."""
        self._pack = ""
        self._clear_song_cards()
        self._content.setVisible(False)
        self._empty.setVisible(True)

    def current_pack(self) -> str:
        """Return the pack currently shown, or an empty string."""
        return self._pack

    def set_clear_goal(self, goal: str) -> None:
        """Set how clears are colored on song cards (applied on the next `set_pack`)."""
        self._clear_goal = goal or CLEAR_GOAL_DEFAULT

    def set_pack(self, pack: str, db_manager: DatabaseManager) -> None:
        """Load songs for `pack` into Fluent cards."""
        self._db_manager = db_manager
        self._pack = pack
        songs = db_manager.list_pack_songs(pack)
        self._empty.setVisible(False)
        self._content.setVisible(True)
        self._pack_title.setText(pack)
        new_count = sum(1 for song in songs if song.is_new)
        subtitle = f"{len(songs)} songs"
        if new_count:
            subtitle = f"{subtitle} · {new_count} new"
            self._pack_subtitle.setToolTip(new_clear_tooltip())
        else:
            self._pack_subtitle.setToolTip("")
        self._pack_subtitle.setText(subtitle)
        cover_path = covers.resolve_cached_pack_cover(
            db_manager.db_path,
            pack,
            [song.level_id for song in songs],
        )
        pack_cover = cover_icon_with_badge_slot(
            _cover_pixmap(cover_path, _PACK_COVER_EDGE),
            show_badge=bool(new_count),
        )
        self._pack_cover.setPixmap(pack_cover)
        self._pack_cover.setToolTip(new_clear_tooltip() if new_count else "")
        self._clear_song_cards()
        for song in songs:
            card = AlbumSongCard(
                song,
                db_manager.db_path,
                self._songs_host,
                clear_goal=self._clear_goal,
                require_screenshot=self._require_screenshot,
            )
            card.clicked.connect(lambda level_id=song.level_id: self.song_activated.emit(level_id))
            self._songs_layout.insertWidget(self._songs_layout.count() - 1, card)

    def set_require_screenshot(self, *, require_screenshot: bool) -> None:
        """Set whether a missing screenshot keeps a clear below the goal."""
        self._require_screenshot = bool(require_screenshot)

    def _clear_song_cards(self) -> None:
        while self._songs_layout.count() > 1:
            item = self._songs_layout.takeAt(0)
            widget = item.widget()
            if widget is not None:
                widget.deleteLater()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None) -> None
```

Create an empty album detail panel.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self._db_manager: DatabaseManager | None = None
        self._pack = ""
        self._clear_goal = CLEAR_GOAL_DEFAULT
        self._require_screenshot = False
        self.setMinimumWidth(360)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)

        root = QVBoxLayout(self)
        root.setContentsMargins(0, 0, 0, 0)
        root.setSpacing(SPACE_M)

        self._empty = QLabel("Select an album to see songs and clears.", self)
        self._empty.setWordWrap(True)
        self._empty.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._empty.setStyleSheet(f"color: {MUTED_TEXT}; padding: 24px;")
        root.addWidget(self._empty, stretch=1)

        self._content = QWidget(self)
        self._content.setVisible(False)
        content_layout = QVBoxLayout(self._content)
        content_layout.setContentsMargins(0, 0, 0, 0)
        content_layout.setSpacing(SPACE_M)

        header = QHBoxLayout()
        header.setSpacing(SPACE_M)
        self._pack_cover = QLabel(self._content)
        self._pack_cover.setFixedSize(_PACK_COVER_SLOT, _PACK_COVER_SLOT)
        self._pack_cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        header.addWidget(self._pack_cover)
        meta = QVBoxLayout()
        meta.setSpacing(SPACE_XS)
        self._pack_title = QLabel(self._content)
        self._pack_title.setWordWrap(True)
        title_font = self._pack_title.font()
        title_font.setBold(True)
        title_font.setPointSize(title_font.pointSize() + 2)
        self._pack_title.setFont(title_font)
        meta.addWidget(self._pack_title)
        self._pack_subtitle = QLabel(self._content)
        self._pack_subtitle.setStyleSheet(f"color: {MUTED_TEXT};")
        self._pack_subtitle.setWordWrap(True)
        meta.addWidget(self._pack_subtitle)
        meta.addStretch(1)
        header.addLayout(meta, stretch=1)
        content_layout.addLayout(header)

        self._scroll = FluentScrollArea(self._content)
        self._songs_host = QWidget(self._scroll)
        self._songs_layout = QVBoxLayout(self._songs_host)
        self._songs_layout.setContentsMargins(0, 0, SPACE_S, 0)
        self._songs_layout.setSpacing(SPACE_S)
        self._songs_layout.addStretch(1)
        self._scroll.setWidget(self._songs_host)
        content_layout.addWidget(self._scroll, stretch=1)
        root.addWidget(self._content, stretch=1)
```

</details>

### ⚙️ Method `clear`

```python
def clear(self) -> None
```

Show the empty state and drop the current pack.

<details>
<summary>Code:</summary>

```python
def clear(self) -> None:
        self._pack = ""
        self._clear_song_cards()
        self._content.setVisible(False)
        self._empty.setVisible(True)
```

</details>

### ⚙️ Method `current_pack`

```python
def current_pack(self) -> str
```

Return the pack currently shown, or an empty string.

<details>
<summary>Code:</summary>

```python
def current_pack(self) -> str:
        return self._pack
```

</details>

### ⚙️ Method `set_clear_goal`

```python
def set_clear_goal(self, goal: str) -> None
```

Set how clears are colored on song cards (applied on the next [`set_pack`](#%EF%B8%8F-method-set_pack)).

<details>
<summary>Code:</summary>

```python
def set_clear_goal(self, goal: str) -> None:
        self._clear_goal = goal or CLEAR_GOAL_DEFAULT
```

</details>

### ⚙️ Method `set_pack`

```python
def set_pack(self, pack: str, db_manager: DatabaseManager) -> None
```

Load songs for `pack` into Fluent cards.

<details>
<summary>Code:</summary>

```python
def set_pack(self, pack: str, db_manager: DatabaseManager) -> None:
        self._db_manager = db_manager
        self._pack = pack
        songs = db_manager.list_pack_songs(pack)
        self._empty.setVisible(False)
        self._content.setVisible(True)
        self._pack_title.setText(pack)
        new_count = sum(1 for song in songs if song.is_new)
        subtitle = f"{len(songs)} songs"
        if new_count:
            subtitle = f"{subtitle} · {new_count} new"
            self._pack_subtitle.setToolTip(new_clear_tooltip())
        else:
            self._pack_subtitle.setToolTip("")
        self._pack_subtitle.setText(subtitle)
        cover_path = covers.resolve_cached_pack_cover(
            db_manager.db_path,
            pack,
            [song.level_id for song in songs],
        )
        pack_cover = cover_icon_with_badge_slot(
            _cover_pixmap(cover_path, _PACK_COVER_EDGE),
            show_badge=bool(new_count),
        )
        self._pack_cover.setPixmap(pack_cover)
        self._pack_cover.setToolTip(new_clear_tooltip() if new_count else "")
        self._clear_song_cards()
        for song in songs:
            card = AlbumSongCard(
                song,
                db_manager.db_path,
                self._songs_host,
                clear_goal=self._clear_goal,
                require_screenshot=self._require_screenshot,
            )
            card.clicked.connect(lambda level_id=song.level_id: self.song_activated.emit(level_id))
            self._songs_layout.insertWidget(self._songs_layout.count() - 1, card)
```

</details>

### ⚙️ Method `set_require_screenshot`

```python
def set_require_screenshot(self, *, require_screenshot: bool) -> None
```

Set whether a missing screenshot keeps a clear below the goal.

<details>
<summary>Code:</summary>

```python
def set_require_screenshot(self, *, require_screenshot: bool) -> None:
        self._require_screenshot = bool(require_screenshot)
```

</details>

## 🏛️ Class `AlbumSongCard`

```python
class AlbumSongCard(FluentInteractiveCard)
```

Song card with cover and a PC / Quest chart progress grid.

<details>
<summary>Code:</summary>

```python
class AlbumSongCard(FluentInteractiveCard):

    def __init__(
        self,
        song: PackSongSummary,
        db_path: Path,
        parent: QWidget | None = None,
        *,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> None:
        """Create a song card for `song`."""
        self._level_id = song.level_id
        super().__init__(parent)
        self.setMinimumHeight(_CARD_MIN_HEIGHT)
        self.setMinimumWidth(320)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum)
        # Soft success wash so New-badge songs stand out beside plain cards.
        self.set_success_tint(enabled=song.is_new)
        bind_theme(self, self.update)

        root = QHBoxLayout(self)
        root.setContentsMargins(SPACE_L, SPACE_M, SPACE_L, SPACE_M)
        root.setSpacing(SPACE_M)

        cover = QLabel(self)
        cover.setFixedSize(_COVER_SLOT, _COVER_SLOT)
        cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        cover_path = covers.resolve_cached_song_cover(db_path, song.level_id)
        cover_pixmap = cover_icon_with_badge_slot(
            _rounded_cover(cover_path, _COVER_EDGE),
            show_badge=song.is_new,
        )
        if song.is_new:
            cover.setToolTip(new_clear_tooltip())
        cover.setPixmap(cover_pixmap)
        cover.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        root.addWidget(cover, alignment=Qt.AlignmentFlag.AlignTop)

        body = QVBoxLayout()
        body.setSpacing(SPACE_XS)
        title_row = QHBoxLayout()
        title_row.setSpacing(SPACE_S)
        title = QLabel(song.title, self)
        title.setWordWrap(True)
        title.setFont(fluent_font(self.font(), TYPE_BODY, weight=QFont.Weight.DemiBold))
        title.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        title_row.addWidget(title, stretch=1)
        body.addLayout(title_row)
        body.addWidget(
            _ChartProgressGrid(
                song.charts,
                self,
                clear_goal=clear_goal,
                require_screenshot=require_screenshot,
            )
        )
        root.addLayout(body, stretch=1)

        chevron = QLabel(self)
        chevron.setPixmap(create_lucide_icon("chevron-right", ICON_SIZE, color=MUTED_TEXT).pixmap(ICON_SIZE, ICON_SIZE))
        chevron.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        root.addWidget(chevron, alignment=Qt.AlignmentFlag.AlignVCenter)

    def level_id(self) -> str:
        """Return the Beat Saber `level_id` for this card."""
        return self._level_id

    def mousePressEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Ignore presses that land on a place-screenshot button."""
        if _place_screenshot_button_at(self, event.position().toPoint()) is not None:
            event.accept()
            return
        super().mousePressEvent(event)

    def mouseReleaseEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Open the song unless the release landed on a place-screenshot button."""
        if _place_screenshot_button_at(self, event.position().toPoint()) is not None:
            self._pressed = False
            self.update()
            event.accept()
            return
        super().mouseReleaseEvent(event)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, song: PackSongSummary, db_path: Path, parent: QWidget | None = None, *, clear_goal: str = CLEAR_GOAL_DEFAULT, require_screenshot: bool = False) -> None
```

Create a song card for `song`.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        song: PackSongSummary,
        db_path: Path,
        parent: QWidget | None = None,
        *,
        clear_goal: str = CLEAR_GOAL_DEFAULT,
        require_screenshot: bool = False,
    ) -> None:
        self._level_id = song.level_id
        super().__init__(parent)
        self.setMinimumHeight(_CARD_MIN_HEIGHT)
        self.setMinimumWidth(320)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum)
        # Soft success wash so New-badge songs stand out beside plain cards.
        self.set_success_tint(enabled=song.is_new)
        bind_theme(self, self.update)

        root = QHBoxLayout(self)
        root.setContentsMargins(SPACE_L, SPACE_M, SPACE_L, SPACE_M)
        root.setSpacing(SPACE_M)

        cover = QLabel(self)
        cover.setFixedSize(_COVER_SLOT, _COVER_SLOT)
        cover.setAlignment(Qt.AlignmentFlag.AlignCenter)
        cover_path = covers.resolve_cached_song_cover(db_path, song.level_id)
        cover_pixmap = cover_icon_with_badge_slot(
            _rounded_cover(cover_path, _COVER_EDGE),
            show_badge=song.is_new,
        )
        if song.is_new:
            cover.setToolTip(new_clear_tooltip())
        cover.setPixmap(cover_pixmap)
        cover.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        root.addWidget(cover, alignment=Qt.AlignmentFlag.AlignTop)

        body = QVBoxLayout()
        body.setSpacing(SPACE_XS)
        title_row = QHBoxLayout()
        title_row.setSpacing(SPACE_S)
        title = QLabel(song.title, self)
        title.setWordWrap(True)
        title.setFont(fluent_font(self.font(), TYPE_BODY, weight=QFont.Weight.DemiBold))
        title.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        title_row.addWidget(title, stretch=1)
        body.addLayout(title_row)
        body.addWidget(
            _ChartProgressGrid(
                song.charts,
                self,
                clear_goal=clear_goal,
                require_screenshot=require_screenshot,
            )
        )
        root.addLayout(body, stretch=1)

        chevron = QLabel(self)
        chevron.setPixmap(create_lucide_icon("chevron-right", ICON_SIZE, color=MUTED_TEXT).pixmap(ICON_SIZE, ICON_SIZE))
        chevron.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        root.addWidget(chevron, alignment=Qt.AlignmentFlag.AlignVCenter)
```

</details>

### ⚙️ Method `level_id`

```python
def level_id(self) -> str
```

Return the Beat Saber `level_id` for this card.

<details>
<summary>Code:</summary>

```python
def level_id(self) -> str:
        return self._level_id
```

</details>

### ⚙️ Method `mousePressEvent`

```python
def mousePressEvent(self, event: QMouseEvent) -> None
```

Ignore presses that land on a place-screenshot button.

<details>
<summary>Code:</summary>

```python
def mousePressEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if _place_screenshot_button_at(self, event.position().toPoint()) is not None:
            event.accept()
            return
        super().mousePressEvent(event)
```

</details>

### ⚙️ Method `mouseReleaseEvent`

```python
def mouseReleaseEvent(self, event: QMouseEvent) -> None
```

Open the song unless the release landed on a place-screenshot button.

<details>
<summary>Code:</summary>

```python
def mouseReleaseEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if _place_screenshot_button_at(self, event.position().toPoint()) is not None:
            self._pressed = False
            self.update()
            event.accept()
            return
        super().mouseReleaseEvent(event)
```

</details>
