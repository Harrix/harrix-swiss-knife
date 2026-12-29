"""Highlight drop zones while local files are dragged over the application."""

from __future__ import annotations

import weakref
from typing import TYPE_CHECKING

from PySide6.QtCore import QEvent, QObject, QTimer
from PySide6.QtGui import QDragEnterEvent, QDragMoveEvent, QDropEvent
from PySide6.QtWidgets import QApplication, QWidget
from shiboken6 import isValid

if TYPE_CHECKING:
    from collections.abc import Callable

_CLEAR_DELAY_MS = 80
_WINDOW_PROBE_PROP = "_hsk_file_drag_window_probe"
_OWNER_WATCH_PROP = "_hsk_file_drag_watch"
_MONITOR: _FileDragMonitor | None = None


class _FileDragMonitor(QObject):
    """Application-wide watcher for Explorer file drags."""

    def __init__(self) -> None:
        super().__init__()
        self._active = False
        self._clear_token = 0
        self._listeners: list[tuple[weakref.ref[QObject], Callable[[bool], None]]] = []
        self._app_filter_installed = False

    @property
    def active(self) -> bool:
        return self._active

    def add_listener(self, owner: QObject, on_active: Callable[[bool], None]) -> None:
        self._ensure_app_filter()
        self._listeners.append((weakref.ref(owner), on_active))

    def bump_active(self) -> None:
        self._clear_token += 1
        self._set_active(active=True)

    def clear_active(self) -> None:
        self._clear_token += 1
        self._set_active(active=False)

    def eventFilter(self, _watched: QObject, event: QEvent) -> bool:  # noqa: N802
        event_type = event.type()
        if event_type in {QEvent.Type.DragEnter, QEvent.Type.DragMove} and isinstance(
            event,
            (QDragEnterEvent, QDragMoveEvent),
        ):
            if mime_has_local_files(event):
                self.bump_active()
        elif event_type == QEvent.Type.Drop:
            self.clear_active()
        elif event_type == QEvent.Type.DragLeave:
            self.schedule_clear()
        return False

    def schedule_clear(self) -> None:
        self._clear_token += 1
        token = self._clear_token

        def _clear_if_current() -> None:
            if token == self._clear_token:
                self._set_active(active=False)

        QTimer.singleShot(_CLEAR_DELAY_MS, _clear_if_current)

    def _ensure_app_filter(self) -> None:
        if self._app_filter_installed:
            return
        app = QApplication.instance()
        if app is None:
            return
        app.installEventFilter(self)
        self._app_filter_installed = True

    def _set_active(self, *, active: bool) -> None:
        if self._active == active:
            return
        self._active = active
        alive: list[tuple[weakref.ref[QObject], Callable[[bool], None]]] = []
        for owner_ref, callback in self._listeners:
            owner = owner_ref()
            if owner is None or not isValid(owner):
                continue
            alive.append((owner_ref, callback))
            try:
                callback(active)
            except RuntimeError:
                continue
        self._listeners = alive


class _WindowFileDragProbe(QObject):
    """Accept file drags on empty window chrome so highlight stays on."""

    def eventFilter(self, _watched: QObject, event: QEvent) -> bool:  # noqa: N802
        event_type = event.type()
        if event_type == QEvent.Type.DragEnter and isinstance(event, QDragEnterEvent):
            if mime_has_local_files(event):
                event.acceptProposedAction()
                _monitor().bump_active()
                return True
            return False
        if event_type == QEvent.Type.DragMove and isinstance(event, QDragMoveEvent):
            if mime_has_local_files(event):
                event.acceptProposedAction()
                return True
            return False
        if event_type == QEvent.Type.DragLeave:
            _monitor().schedule_clear()
            return False
        if event_type == QEvent.Type.Drop and isinstance(event, QDropEvent):
            _monitor().clear_active()
            # Empty chrome is only a highlight probe — never consume the files.
            event.ignore()
            return True
        return False


def ensure_window_file_drag_probe(widget: QWidget) -> None:
    """Make `widget`'s top-level window accept file drags for highlight feedback."""
    window = widget.window()
    if window is None or window.property(_WINDOW_PROBE_PROP):
        return
    probe = _WindowFileDragProbe(window)
    window.setAcceptDrops(True)
    window.installEventFilter(probe)
    window.setProperty(_WINDOW_PROBE_PROP, probe)
    _monitor()  # ensure the app filter is installed


def external_file_drag_active() -> bool:
    """Return whether a local-file drag is currently over the application."""
    return _monitor().active


def mime_has_local_files(event: QDragEnterEvent | QDragMoveEvent | QDropEvent) -> bool:
    """Return `True` when `event` carries at least one local file URL."""
    try:
        mime = event.mimeData()
    except RuntimeError:
        return False
    if mime is None or not mime.hasUrls():
        return False
    try:
        return any(bool(url.toLocalFile()) for url in mime.urls())
    except RuntimeError:
        return False


def watch_external_file_drag(owner: QObject, on_active: Callable[[bool], None]) -> None:
    """Call `on_active` while local files are dragged over the app.

    Subscription lasts until `owner` is destroyed. Also arms a top-level window
    probe so empty chrome (not only the drop target) keeps the highlight alive.

    """
    if owner.property(_OWNER_WATCH_PROP):
        return
    owner.setProperty(_OWNER_WATCH_PROP, True)  # noqa: FBT003
    monitor = _monitor()
    monitor.add_listener(owner, on_active)
    if isinstance(owner, QWidget):
        ensure_window_file_drag_probe(owner)
    if monitor.active:
        on_active(True)  # noqa: FBT003


def _monitor() -> _FileDragMonitor:
    global _MONITOR  # noqa: PLW0603
    if _MONITOR is None:
        _MONITOR = _FileDragMonitor()
    return _MONITOR
