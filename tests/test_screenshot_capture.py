"""Tests for screenshot capture restore and preview focus."""

from __future__ import annotations

import json
from pathlib import Path
from typing import TYPE_CHECKING, cast
from unittest.mock import MagicMock

import pytest
from PySide6.QtCore import QRect, Qt, QTimer
from PySide6.QtGui import QImage, QPixmap
from PySide6.QtWidgets import QApplication, QDialog, QMessageBox, QWidget

from harrix_swiss_knife.actions.images.screenshot_region import OnScreenshotRegion
from harrix_swiss_knife.actions.images.screenshot_region_clipboard import OnScreenshotRegionClipboard
from harrix_swiss_knife.actions.images.screenshot_region_translate import OnScreenshotRegionTranslate
from harrix_swiss_knife.screenshot import capture
from harrix_swiss_knife.screenshot.dpi import ScreenGrab
from harrix_swiss_knife.screenshot.region_overlay import RegionOverlay

if TYPE_CHECKING:
    from harrix_swiss_knife.screenshot.window_visibility import ConcealedWindow

_EXAMPLE_CONFIG = Path(__file__).resolve().parents[1] / "config" / "config.example.json"


@pytest.fixture
def qapp() -> QApplication:
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_capture_daemon_client_starts_and_shuts_down(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Warm daemon starts with offscreen Qt, emits ready, and exits cleanly."""
    from harrix_swiss_knife.screenshot.capture_daemon_client import CaptureDaemonClient  # noqa: PLC0415

    monkeypatch.setenv("QT_QPA_PLATFORM", "offscreen")
    client = CaptureDaemonClient()
    try:
        assert client.ensure_ready(timeout_ms=15_000) is True
        assert client.is_ready() is True
        client.clear_freeze()
    finally:
        client.shutdown()
    assert client.is_ready() is False


def test_capture_region_activates_restored_windows_when_preview_skipped(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    image = _sample_image()
    restore_kwargs: list[bool] = []

    monkeypatch.setattr(capture, "hide_app_windows", list)
    monkeypatch.setattr(capture, "_wait_ms", lambda _ms: None)
    monkeypatch.setattr(capture, "_capture_loop", lambda **_kwargs: image)
    monkeypatch.setattr(
        capture,
        "restore_app_windows",
        lambda _widgets, *, activate=True: restore_kwargs.append(activate),
    )
    monkeypatch.setattr(capture, "bring_window_to_foreground", lambda *_args, **_kwargs: None)
    monkeypatch.setattr(capture, "show_screenshot_preview", MagicMock)

    result = capture.capture_region(show_preview=False, show_shutter_button=False, hide_app=True)

    assert result is image
    assert restore_kwargs == [True]


def test_capture_region_closes_popups_before_hiding_windows(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    image = _sample_image()
    order: list[str] = []
    monkeypatch.setattr(capture, "close_active_popups", lambda: order.append("popup") or False)
    monkeypatch.setattr(capture, "hide_app_windows", lambda: order.append("hide") or [])
    monkeypatch.setattr(capture, "_wait_ms", lambda _ms: None)
    monkeypatch.setattr(capture, "_capture_loop", lambda **_kwargs: image)
    monkeypatch.setattr(capture, "restore_app_windows", lambda *_args, **_kwargs: None)
    monkeypatch.setattr(capture, "bring_window_to_foreground", lambda *_args, **_kwargs: None)
    monkeypatch.setattr(capture, "show_screenshot_preview", lambda _image: MagicMock())

    capture.capture_region(show_preview=True, show_shutter_button=False, hide_app=True)

    assert order[:2] == ["popup", "hide"]


def test_capture_region_hides_windows_when_requested(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    image = _sample_image()
    hide_calls: list[int] = []

    dialog = QDialog()
    dialog.setModal(True)
    dialog.show()
    QApplication.processEvents()

    monkeypatch.setattr(capture, "hide_app_windows", lambda: hide_calls.append(1) or [])
    monkeypatch.setattr(capture, "_wait_ms", lambda _ms: None)
    monkeypatch.setattr(capture, "_capture_loop", lambda **_kwargs: image)
    monkeypatch.setattr(capture, "restore_app_windows", lambda *_args, **_kwargs: None)
    monkeypatch.setattr(capture, "bring_window_to_foreground", lambda *_args, **_kwargs: None)
    monkeypatch.setattr(capture, "show_screenshot_preview", MagicMock)

    try:
        result = capture.capture_region(show_preview=False, show_shutter_button=False, hide_app=True)
        assert result is image
        assert hide_calls == [1]
    finally:
        dialog.close()


def test_capture_region_ignores_reentrant_call(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A second hotkey / FAB click while capture is active must not nest overlays."""
    nested_results: list[object] = []

    def fake_loop(**_kwargs: object) -> QImage:
        nested_results.append(capture.capture_region(show_preview=False, show_shutter_button=False))
        return _sample_image()

    monkeypatch.setattr(capture, "_prepare_freeze_for_capture", lambda **_kwargs: None)
    monkeypatch.setattr(capture, "close_active_popups", lambda: False)
    monkeypatch.setattr(capture, "_capture_loop", fake_loop)

    first = capture.capture_region(show_preview=False, show_shutter_button=False)
    assert first is not None
    assert nested_results == [None]


def test_capture_region_keeps_app_windows_visible_by_default(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    image = _sample_image()
    hide_calls: list[int] = []
    restore_calls: list[int] = []

    monkeypatch.setattr(capture, "hide_app_windows", lambda: hide_calls.append(1) or [])
    monkeypatch.setattr(capture, "_wait_ms", lambda _ms: None)
    monkeypatch.setattr(capture, "_capture_loop", lambda **_kwargs: image)
    monkeypatch.setattr(capture, "restore_app_windows", lambda *_args, **_kwargs: restore_calls.append(1))
    monkeypatch.setattr(capture, "bring_window_to_foreground", lambda *_args, **_kwargs: None)
    monkeypatch.setattr(capture, "show_screenshot_preview", MagicMock)

    result = capture.capture_region(show_preview=False, show_shutter_button=False)

    assert result is image
    assert hide_calls == []
    assert restore_calls == []


def test_capture_region_restores_without_activate_when_preview_opens(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    image = _sample_image()
    restore_kwargs: list[bool] = []
    brought: list[object] = []

    monkeypatch.setattr(capture, "hide_app_windows", list)
    monkeypatch.setattr(capture, "_wait_ms", lambda _ms: None)
    monkeypatch.setattr(capture, "_capture_loop", lambda **_kwargs: image)
    monkeypatch.setattr(
        capture,
        "restore_app_windows",
        lambda _widgets, *, activate=True: restore_kwargs.append(activate),
    )
    monkeypatch.setattr(capture, "bring_window_to_foreground", lambda dialog, **_kwargs: brought.append(dialog))

    fake_window = MagicMock()
    monkeypatch.setattr(capture, "show_screenshot_preview", lambda _image: fake_window)

    result = capture.capture_region(show_preview=True, show_shutter_button=False, hide_app=True)

    assert result is image
    assert restore_kwargs == [False]
    assert brought == [fake_window]


def test_capture_via_subprocess_leaves_show_app_windows_untouched(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Isolated helper owns its own QApplication, so show-app never hides HSK Windows."""
    image = _sample_image()
    hide_calls: list[int] = []
    restore_calls: list[bool] = []
    copied: list[QImage] = []
    seen_payload: dict[str, object] = {}

    monkeypatch.setattr(capture, "hide_app_windows", lambda: hide_calls.append(1) or ["stashed"])
    monkeypatch.setattr(
        capture,
        "restore_app_windows",
        lambda _widgets, *, activate=True: restore_calls.append(activate),
    )
    monkeypatch.setattr(capture, "_wait_ms", lambda _ms: None)
    monkeypatch.setattr(capture, "take_pending_screen_freeze", lambda: None)

    def fake_invoke(
        payload: dict[str, object],
        *,
        on_hide_toggle: object = None,
    ) -> dict[str, object]:
        seen_payload.update(payload)
        assert callable(on_hide_toggle)
        out = Path(str(payload["out_image"]))
        image.save(str(out))
        return {"ok": True, "cancelled": False, "ocr_translate": False, "clipboard_only": True}

    monkeypatch.setattr(capture, "_invoke_capture_process", fake_invoke)
    monkeypatch.setattr(capture, "_copy_image_to_clipboard", copied.append)

    session = capture._HideSession(hide_app=False, show_preview=False)
    result = capture._capture_via_subprocess(mode="image", with_controls=True, session=session)

    assert result is not None
    assert not result.isNull()
    assert seen_payload["mode"] == "image"
    assert seen_payload["hide_app"] is False
    assert hide_calls == []
    assert restore_calls == []
    assert len(copied) == 1


def test_capture_via_subprocess_supports_mid_session_hide_toggle(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Toggling Show Harrix app in the helper hides/restores parent Windows."""
    image = _sample_image()
    hide_calls: list[int] = []
    restore_calls: list[bool] = []

    monkeypatch.setattr(capture, "hide_app_windows", lambda: hide_calls.append(1) or [MagicMock(widget=MagicMock())])
    monkeypatch.setattr(
        capture,
        "restore_app_windows",
        lambda _widgets, *, activate=True: restore_calls.append(activate),
    )
    monkeypatch.setattr(capture, "_wait_ms", lambda _ms: None)
    monkeypatch.setattr(capture, "take_pending_screen_freeze", lambda: None)
    monkeypatch.setattr(capture, "_copy_image_to_clipboard", lambda _image: None)

    def fake_invoke(
        payload: dict[str, object],
        *,
        on_hide_toggle: object = None,
    ) -> dict[str, object]:
        assert callable(on_hide_toggle)
        on_hide_toggle(hide=True)
        on_hide_toggle(hide=False)
        out = Path(str(payload["out_image"]))
        image.save(str(out))
        return {"ok": True, "cancelled": False, "ocr_translate": False, "clipboard_only": True}

    monkeypatch.setattr(capture, "_invoke_capture_process", fake_invoke)

    session = capture._HideSession(hide_app=False, show_preview=False)
    result = capture._capture_via_subprocess(mode="image", with_controls=True, session=session)

    assert result is not None
    assert hide_calls == [1]
    assert restore_calls == [False]
    assert session.hide_app is False


def test_clipboard_action_skips_preview(qapp: QApplication, monkeypatch: pytest.MonkeyPatch) -> None:  # noqa: ARG001
    image = _sample_image()
    calls: list[dict[str, object]] = []

    def fake_capture_region(**kwargs: object) -> QImage:
        calls.append(kwargs)
        return image

    monkeypatch.setattr(
        "harrix_swiss_knife.actions.images.screenshot_region_clipboard.capture_region",
        fake_capture_region,
    )

    def _silent_toast(
        self: object,
        message: str = "",
        duration: int = 2000,
        *,
        collapsed: bool = False,
    ) -> None:
        del self, duration
        toasts.append({"message": message, "collapsed": collapsed})

    toasts: list[dict[str, object]] = []
    monkeypatch.setattr(OnScreenshotRegionClipboard, "show_toast", _silent_toast)
    OnScreenshotRegionClipboard()()
    assert calls == [
        {"show_preview": False, "show_shutter_button": True},
    ]
    assert toasts == [{"message": "Screenshot copied to clipboard", "collapsed": True}]


def test_example_config_binds_clipboard_screenshot_hotkeys() -> None:
    data = json.loads(_EXAMPLE_CONFIG.read_text(encoding="utf-8"))
    by_action = {entry["action"]: entry["hotkeys"] for entry in data["hotkeys"]}
    assert "Ctrl+Shift+4" in by_action["OnScreenshotRegionClipboard"]
    assert "OnScreenshotRegionTranslate" not in by_action
    assert OnScreenshotRegionClipboard.quick_launcher is True
    assert OnScreenshotRegionTranslate.quick_launcher is True


def test_example_config_does_not_bind_removed_keep_windows_actions() -> None:
    data = json.loads(_EXAMPLE_CONFIG.read_text(encoding="utf-8"))
    actions = {entry.get("action") for entry in data["hotkeys"]}
    assert "OnScreenshotRegionClipboardKeepWindows" not in actions
    assert "OnScreenshotRegionKeepWindows" not in actions


def test_exec_overlay_conceals_windows_under_show_app(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Show-app must fade live HWNDs for the overlay so Result cannot eat clicks."""
    hide_calls: list[int] = []
    restore_calls: list[bool] = []
    during: dict[str, object] = {}

    monkeypatch.setattr(capture, "hide_app_windows", lambda: hide_calls.append(1) or ["stashed"])
    monkeypatch.setattr(
        capture,
        "restore_app_windows",
        lambda _widgets, *, activate=True: restore_calls.append(activate),
    )
    monkeypatch.setattr(capture, "suspend_modal_blocking", list)
    monkeypatch.setattr(capture, "restore_modal_blocking", lambda _items: None)
    monkeypatch.setattr(capture, "close_active_popups", lambda: False)

    overlay = MagicMock()

    def _exec() -> int:
        during["hides"] = list(hide_calls)
        during["restores"] = list(restore_calls)
        return int(QDialog.DialogCode.Rejected)

    overlay.exec.side_effect = _exec

    result = capture._exec_overlay(overlay, conceal_under=True)
    assert result == int(QDialog.DialogCode.Rejected)
    assert during["hides"] == [1]
    assert during["restores"] == []
    assert hide_calls == [1]
    assert restore_calls == [False]


def test_exec_overlay_leaves_message_box_exec_running(qapp: QApplication) -> None:  # noqa: ARG001
    """An open error QMessageBox must stay modal after region capture starts."""
    owner = QWidget()
    owner.show()
    box = QMessageBox(owner)
    box.setText("AI error")
    box.setWindowModality(Qt.WindowModality.WindowModal)
    box.setStandardButtons(QMessageBox.StandardButton.Ok)
    seen: dict[str, object] = {}

    def close_box() -> None:
        seen["closed_by_test"] = True
        box.reject()

    def start() -> None:
        pixmap = QPixmap(80, 60)
        pixmap.fill(Qt.GlobalColor.black)
        overlay = RegionOverlay(pixmap, QRect(0, 0, 80, 60), with_shutter_controls=False)

        def finish_overlay() -> None:
            seen["during_visible"] = box.isVisible()
            seen["during_modality"] = box.windowModality()
            overlay.reject()

        # `suspend_modal_blocking` calls `processEvents()`, which would run a 0 ms
        # timer before `exec()` and reject the overlay too early.
        QTimer.singleShot(50, finish_overlay)
        capture._exec_overlay(overlay)
        seen["after_visible"] = box.isVisible()
        seen["after_modality"] = box.windowModality()
        QTimer.singleShot(0, close_box)

    QTimer.singleShot(0, start)
    box.exec()
    assert seen.get("during_visible") is True
    assert seen.get("during_modality") == Qt.WindowModality.WindowModal
    assert seen.get("after_visible") is True
    assert seen.get("after_modality") == Qt.WindowModality.WindowModal
    assert seen.get("closed_by_test") is True
    owner.close()


def test_exec_overlay_suspends_leftover_modal(qapp: QApplication) -> None:  # noqa: ARG001
    dialog = QDialog()
    dialog.setModal(True)
    dialog.show()
    QApplication.processEvents()
    seen: list[Qt.WindowModality] = []

    overlay = MagicMock()

    def _exec() -> int:
        seen.append(dialog.windowModality())
        assert dialog.testAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        return int(QDialog.DialogCode.Rejected)

    overlay.exec.side_effect = _exec

    try:
        result = capture._exec_overlay(overlay)
        assert result == int(QDialog.DialogCode.Rejected)
        assert seen == [Qt.WindowModality.NonModal]
        assert dialog.windowModality() == Qt.WindowModality.ApplicationModal
        assert not dialog.testAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
    finally:
        dialog.close()


def test_hide_session_toggles_keep_windows(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    hides: list[int] = []
    restores: list[bool] = []

    monkeypatch.setattr(capture, "hide_app_windows", lambda: hides.append(1) or ["hidden"])
    monkeypatch.setattr(
        capture,
        "restore_app_windows",
        lambda _widgets, *, activate=True: restores.append(activate),
    )
    monkeypatch.setattr(capture, "_wait_ms", lambda _ms: None)

    session = capture._HideSession(hide_app=True, hidden=cast("list[ConcealedWindow]", ["hidden"]))
    session.apply_keep_windows(keep=True)
    assert session.hide_app is False
    assert session.hidden == []
    assert restores == [False]

    session.apply_keep_windows(keep=False)
    assert session.hide_app is True
    assert hides == [1]
    assert session.hidden == ["hidden"]


def test_image_picker_capture_uses_returned_image_without_clipboard(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Finance compact ImagePicker must open Add with AI even if clipboard is empty."""
    from harrix_swiss_knife.apps.common.widgets.image_picker import ImagePicker, ImagePickerMode  # noqa: PLC0415

    received: list[list[str]] = []
    picker = ImagePicker(mode=ImagePickerMode.COMPACT, on_paths=received.append)
    monkeypatch.setattr(
        "harrix_swiss_knife.apps.common.widgets.image_picker.capture_region",
        lambda **_kwargs: _sample_image(),
    )
    # Simulate an empty / locked OS clipboard.
    QApplication.clipboard().clear()

    try:
        picker.capture_screenshot_region()
        assert len(received) == 1
        assert len(received[0]) == 1
        assert Path(received[0][0]).is_file()
    finally:
        for batch in received:
            for file_path in batch:
                Path(file_path).unlink(missing_ok=True)
        picker.close()


def test_screenshot_region_action_keeps_app_visible_by_default(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    image = _sample_image()
    calls: list[dict[str, object]] = []

    def fake_capture_region(**kwargs: object) -> QImage:
        calls.append(kwargs)
        return image

    monkeypatch.setattr(
        "harrix_swiss_knife.actions.images.screenshot_region.capture_region",
        fake_capture_region,
    )

    def _silent_toast(
        self: object,
        message: str = "",
        duration: int = 2000,
        *,
        collapsed: bool = False,
    ) -> None:
        del self, duration
        toasts.append({"message": message, "collapsed": collapsed})

    toasts: list[dict[str, object]] = []
    monkeypatch.setattr(OnScreenshotRegion, "show_toast", _silent_toast)
    OnScreenshotRegion()()
    assert calls == [
        {"show_preview": True, "show_shutter_button": True},
    ]
    assert toasts == [{"message": "Screenshot copied to clipboard", "collapsed": True}]


def test_show_toast_collapsed_starts_pinned(qapp: QApplication, monkeypatch: pytest.MonkeyPatch) -> None:
    assert qapp is not None
    presented: dict[str, object] = {}

    class _Toast:
        def __init__(self, message: str, duration: int = 2000, parent: object = None) -> None:
            del parent
            presented["message"] = message
            presented["duration"] = duration

        def present(self, *, activate: bool = True, pinned: bool | None = None) -> None:
            presented["activate"] = activate
            presented["pinned"] = pinned

    monkeypatch.setattr(
        "harrix_swiss_knife.actions.common.base.toast_notification.ToastNotification",
        _Toast,
    )
    OnScreenshotRegionClipboard().show_toast("Screenshot copied to clipboard", collapsed=True)
    assert presented == {
        "message": "Screenshot copied to clipboard",
        "duration": 2000,
        "activate": False,
        "pinned": True,
    }


def test_write_load_freeze_dir_roundtrip(qapp: QApplication, tmp_path: Path) -> None:  # noqa: ARG001
    pixmap = QPixmap(16, 12)
    pixmap.fill(Qt.GlobalColor.red)
    grabs = [
        ScreenGrab(geometry=QRect(0, 0, 16, 12), dpr=1.0, pixmap=pixmap),
    ]
    geometry = QRect(0, 0, 16, 12)
    freeze_dir = tmp_path / "freeze"
    capture.write_freeze_dir(grabs, geometry, freeze_dir)
    loaded = capture.load_freeze_dir(freeze_dir)
    assert loaded is not None
    loaded_grabs, loaded_geometry = loaded
    assert loaded_geometry == geometry
    assert len(loaded_grabs) == 1
    assert loaded_grabs[0].geometry == grabs[0].geometry
    assert not loaded_grabs[0].pixmap.isNull()


def _sample_image() -> QImage:

    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(0)
    return image
