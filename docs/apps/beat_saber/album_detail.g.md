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
  - [⚙️ Method `set_pack`](#%EF%B8%8F-method-set_pack)
- [🏛️ Class `AlbumSongCard`](#%EF%B8%8F-class-albumsongcard)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-1)
  - [⚙️ Method `level_id`](#%EF%B8%8F-method-level_id)
  - [⚙️ Method `paintEvent`](#%EF%B8%8F-method-paintevent)
  - [⚙️ Method `resizeEvent`](#%EF%B8%8F-method-resizeevent)
  - [⚙️ Method `sizeHint`](#%EF%B8%8F-method-sizehint)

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
        self.setMinimumWidth(320)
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
        self._pack_cover.setFixedSize(_PACK_COVER_EDGE, _PACK_COVER_EDGE)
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

    def set_pack(self, pack: str, db_manager: DatabaseManager) -> None:
        """Load songs for `pack` into Fluent cards."""
        self._db_manager = db_manager
        self._pack = pack
        songs = db_manager.list_pack_songs(pack)
        self._empty.setVisible(False)
        self._content.setVisible(True)
        self._pack_title.setText(pack)
        self._pack_subtitle.setText(f"{len(songs)} songs")
        cover_path = covers.resolve_cached_pack_cover(
            db_manager.db_path,
            pack,
            [song.level_id for song in songs],
        )
        self._pack_cover.setPixmap(_cover_pixmap(cover_path, _PACK_COVER_EDGE))
        self._clear_song_cards()
        for song in songs:
            card = AlbumSongCard(song, db_manager.db_path, self._songs_host)
            card.clicked.connect(lambda level_id=song.level_id: self.song_activated.emit(level_id))
            self._songs_layout.insertWidget(self._songs_layout.count() - 1, card)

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
        self.setMinimumWidth(320)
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
        self._pack_cover.setFixedSize(_PACK_COVER_EDGE, _PACK_COVER_EDGE)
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
        self._pack_subtitle.setText(f"{len(songs)} songs")
        cover_path = covers.resolve_cached_pack_cover(
            db_manager.db_path,
            pack,
            [song.level_id for song in songs],
        )
        self._pack_cover.setPixmap(_cover_pixmap(cover_path, _PACK_COVER_EDGE))
        self._clear_song_cards()
        for song in songs:
            card = AlbumSongCard(song, db_manager.db_path, self._songs_host)
            card.clicked.connect(lambda level_id=song.level_id: self.song_activated.emit(level_id))
            self._songs_layout.insertWidget(self._songs_layout.count() - 1, card)
```

</details>

## 🏛️ Class `AlbumSongCard`

```python
class AlbumSongCard(FluentInteractiveCard)
```

Fluent settings-style row with a large song cover and wrapped clear summary.

<details>
<summary>Code:</summary>

```python
class AlbumSongCard(FluentInteractiveCard):

    def __init__(self, song: PackSongSummary, db_path: Path, parent: QWidget | None = None) -> None:
        """Create a song card for `song`."""
        self._title = song.title
        self._content = song.summary
        self._level_id = song.level_id
        cover_path = covers.resolve_cached_song_cover(db_path, song.level_id)
        self._cover = _cover_pixmap(cover_path, _COVER_EDGE)
        super().__init__(parent)
        self.setMinimumHeight(_CARD_MIN_HEIGHT)
        self.setMinimumWidth(280)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum)
        self.setToolTip(f"{song.title}\n{song.summary}")
        bind_theme(self, self.update)

    def level_id(self) -> str:
        """Return the Beat Saber `level_id` for this card."""
        return self._level_id

    def paintEvent(self, _event: QPaintEvent) -> None:  # noqa: N802
        """Paint cover, title, wrapped summary, and trailing chevron."""
        palette = palette_for(self)
        painter = antialiased_painter(self)
        self.paint_background(painter, palette)
        left = SPACE_L
        cover_rect = QRect(
            left,
            (self.height() - _COVER_EDGE) // 2,
            _COVER_EDGE,
            _COVER_EDGE,
        )
        _paint_rounded_pixmap(painter, self._cover, cover_rect, palette)
        left += _COVER_EDGE + SPACE_L
        trailing = SPACE_L + ICON_SIZE
        width = max(0, self.width() - left - trailing - SPACE_S)
        title_font = fluent_font(self.font(), TYPE_BODY, weight=QFont.Weight.DemiBold)
        caption_font = fluent_font(self.font(), TYPE_CAPTION)
        title_metrics = QFontMetrics(title_font)
        caption_metrics = QFontMetrics(caption_font)
        title_lines = elide_lines(self._title, title_metrics, width, 2)
        content_lines = _wrap_multiline(self._content, caption_metrics, width, _MAX_SUMMARY_LINES)
        body_h = title_metrics.height() * len(title_lines)
        caption_h = caption_metrics.height() * len(content_lines) if content_lines else 0
        gap = SPACE_XS if content_lines else 0
        y = max(SPACE_M, (self.height() - body_h - caption_h - gap) / 2)
        painter.setFont(title_font)
        painter.setPen(palette.text_primary)
        for line in title_lines:
            painter.drawText(
                QRectF(left, y, width, title_metrics.height()),
                int(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter),
                line,
            )
            y += title_metrics.height()
        if content_lines:
            y += gap
            painter.setFont(caption_font)
            painter.setPen(palette.text_secondary)
            for line in content_lines:
                painter.drawText(
                    QRectF(left, y, width, caption_metrics.height()),
                    int(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter),
                    line,
                )
                y += caption_metrics.height()
        themed_icon("chevron-right", palette, palette.text_secondary, ICON_SIZE).paint(
            painter,
            self.width() - SPACE_L - ICON_SIZE,
            (self.height() - ICON_SIZE) // 2,
            ICON_SIZE,
            ICON_SIZE,
        )
        painter.end()

    def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        """Grow with wrapped summary text when the panel width changes."""
        hint_h = self.sizeHint().height()
        if self.height() != hint_h:
            self.setFixedHeight(hint_h)
        super().resizeEvent(event)

    def sizeHint(self) -> QSize:  # noqa: N802
        """Return a height that fits the wrapped summary."""
        width = max(280, self.width() or 360)
        text_width = max(80, width - SPACE_L - _COVER_EDGE - SPACE_L - SPACE_L - ICON_SIZE - SPACE_S)
        title_font = fluent_font(self.font(), TYPE_BODY, weight=QFont.Weight.DemiBold)
        caption_font = fluent_font(self.font(), TYPE_CAPTION)
        title_metrics = QFontMetrics(title_font)
        caption_metrics = QFontMetrics(caption_font)
        title_lines = elide_lines(self._title, title_metrics, text_width, 2)
        content_lines = _wrap_multiline(self._content, caption_metrics, text_width, _MAX_SUMMARY_LINES)
        text_h = title_metrics.height() * len(title_lines)
        if content_lines:
            text_h += SPACE_XS + caption_metrics.height() * len(content_lines)
        height = max(_CARD_MIN_HEIGHT, _COVER_EDGE + 2 * SPACE_M, text_h + 2 * SPACE_M)
        return QSize(width, height)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, song: PackSongSummary, db_path: Path, parent: QWidget | None = None) -> None
```

Create a song card for `song`.

<details>
<summary>Code:</summary>

```python
def __init__(self, song: PackSongSummary, db_path: Path, parent: QWidget | None = None) -> None:
        self._title = song.title
        self._content = song.summary
        self._level_id = song.level_id
        cover_path = covers.resolve_cached_song_cover(db_path, song.level_id)
        self._cover = _cover_pixmap(cover_path, _COVER_EDGE)
        super().__init__(parent)
        self.setMinimumHeight(_CARD_MIN_HEIGHT)
        self.setMinimumWidth(280)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Minimum)
        self.setToolTip(f"{song.title}\n{song.summary}")
        bind_theme(self, self.update)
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

### ⚙️ Method `paintEvent`

```python
def paintEvent(self, _event: QPaintEvent) -> None
```

Paint cover, title, wrapped summary, and trailing chevron.

<details>
<summary>Code:</summary>

```python
def paintEvent(self, _event: QPaintEvent) -> None:  # noqa: N802
        palette = palette_for(self)
        painter = antialiased_painter(self)
        self.paint_background(painter, palette)
        left = SPACE_L
        cover_rect = QRect(
            left,
            (self.height() - _COVER_EDGE) // 2,
            _COVER_EDGE,
            _COVER_EDGE,
        )
        _paint_rounded_pixmap(painter, self._cover, cover_rect, palette)
        left += _COVER_EDGE + SPACE_L
        trailing = SPACE_L + ICON_SIZE
        width = max(0, self.width() - left - trailing - SPACE_S)
        title_font = fluent_font(self.font(), TYPE_BODY, weight=QFont.Weight.DemiBold)
        caption_font = fluent_font(self.font(), TYPE_CAPTION)
        title_metrics = QFontMetrics(title_font)
        caption_metrics = QFontMetrics(caption_font)
        title_lines = elide_lines(self._title, title_metrics, width, 2)
        content_lines = _wrap_multiline(self._content, caption_metrics, width, _MAX_SUMMARY_LINES)
        body_h = title_metrics.height() * len(title_lines)
        caption_h = caption_metrics.height() * len(content_lines) if content_lines else 0
        gap = SPACE_XS if content_lines else 0
        y = max(SPACE_M, (self.height() - body_h - caption_h - gap) / 2)
        painter.setFont(title_font)
        painter.setPen(palette.text_primary)
        for line in title_lines:
            painter.drawText(
                QRectF(left, y, width, title_metrics.height()),
                int(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter),
                line,
            )
            y += title_metrics.height()
        if content_lines:
            y += gap
            painter.setFont(caption_font)
            painter.setPen(palette.text_secondary)
            for line in content_lines:
                painter.drawText(
                    QRectF(left, y, width, caption_metrics.height()),
                    int(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter),
                    line,
                )
                y += caption_metrics.height()
        themed_icon("chevron-right", palette, palette.text_secondary, ICON_SIZE).paint(
            painter,
            self.width() - SPACE_L - ICON_SIZE,
            (self.height() - ICON_SIZE) // 2,
            ICON_SIZE,
            ICON_SIZE,
        )
        painter.end()
```

</details>

### ⚙️ Method `resizeEvent`

```python
def resizeEvent(self, event: QResizeEvent) -> None
```

Grow with wrapped summary text when the panel width changes.

<details>
<summary>Code:</summary>

```python
def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        hint_h = self.sizeHint().height()
        if self.height() != hint_h:
            self.setFixedHeight(hint_h)
        super().resizeEvent(event)
```

</details>

### ⚙️ Method `sizeHint`

```python
def sizeHint(self) -> QSize
```

Return a height that fits the wrapped summary.

<details>
<summary>Code:</summary>

```python
def sizeHint(self) -> QSize:  # noqa: N802
        width = max(280, self.width() or 360)
        text_width = max(80, width - SPACE_L - _COVER_EDGE - SPACE_L - SPACE_L - ICON_SIZE - SPACE_S)
        title_font = fluent_font(self.font(), TYPE_BODY, weight=QFont.Weight.DemiBold)
        caption_font = fluent_font(self.font(), TYPE_CAPTION)
        title_metrics = QFontMetrics(title_font)
        caption_metrics = QFontMetrics(caption_font)
        title_lines = elide_lines(self._title, title_metrics, text_width, 2)
        content_lines = _wrap_multiline(self._content, caption_metrics, text_width, _MAX_SUMMARY_LINES)
        text_h = title_metrics.height() * len(title_lines)
        if content_lines:
            text_h += SPACE_XS + caption_metrics.height() * len(content_lines)
        height = max(_CARD_MIN_HEIGHT, _COVER_EDGE + 2 * SPACE_M, text_h + 2 * SPACE_M)
        return QSize(width, height)
```

</details>
