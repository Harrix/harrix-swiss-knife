"""Tests for screenshot preview dated paths, canvas, and tabbed window."""

from __future__ import annotations

import json
import sys
from collections.abc import Iterator
from datetime import date
from pathlib import Path

import pytest
from PySide6.QtCore import QPoint, QPointF, QRect, QStandardPaths, Qt
from PySide6.QtGui import QColor, QImage, QKeyEvent, QMouseEvent
from PySide6.QtTest import QTest
from PySide6.QtWidgets import (
    QApplication,
    QDialog,
    QFileDialog,
    QLineEdit,
    QMenuBar,
    QMessageBox,
    QPushButton,
    QStyle,
    QTabWidget,
    QToolButton,
)

from harrix_swiss_knife.apps.common.qt_main_window import compute_app_window_geometry
from harrix_swiss_knife.fluent.tokens import CONTROL_HEIGHT, SPACE_XS
from harrix_swiss_knife.fluent.widgets.buttons import FluentSplitButton
from harrix_swiss_knife.screenshot import preview_canvas as canvas_module
from harrix_swiss_knife.screenshot import preview_dialog as preview_dialog_module
from harrix_swiss_knife.screenshot.annotations import (
    Annotation,
    AnnotationDocument,
    AnnotationStyle,
    AnnotationTool,
)
from harrix_swiss_knife.screenshot.color_info import EyedropperColorDialog, color_clipboard_formats
from harrix_swiss_knife.screenshot.dated_image_path import images_folder, next_dated_image_path
from harrix_swiss_knife.screenshot.preview_canvas import _ZOOM_STEP, ScreenshotPreviewCanvas
from harrix_swiss_knife.screenshot.preview_dialog import (
    _MIN_WINDOW_WIDTH,
    _SAVE_FILE_FILTERS,
    _STATUS_HINT,
    ScreenshotPreviewWindow,
    _filter_for_format,
    _format_from_selected_filter,
    _half_pixel_size,
    _is_ctrl_s,
    _max_side_pixel_size,
    _ReduceSizeDialog,
    _ScreenshotTab,
    preview_needs_close_confirm,
    show_screenshot_preview,
)
from harrix_swiss_knife.screenshot.tool_colors import load_tool_colors, save_tool_colors
from harrix_swiss_knife.win11_caption import CaptionButton


@pytest.fixture
def qapp() -> QApplication:
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_ask_ai_button_offers_menu(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.white)
    window = show_screenshot_preview(image)
    button = next(item for item in window.findChildren(FluentSplitButton) if item.text() == "Ask AI")
    menu = button.menu()
    assert menu is not None
    assert [action.text() for action in menu.actions()] == ["Ask AI", "Ask with note…"]
    assert all(not action.icon().isNull() for action in menu.actions())
    window.close()


def test_color_clipboard_formats_for_pure_red(qapp: QApplication) -> None:  # noqa: ARG001
    formats = dict(color_clipboard_formats(QColor("#ff0000")))
    assert formats == {
        "HEX": "#ff0000",
        "RGB": "rgb(255, 0, 0)",
        "HSL": "hsl(0, 100%, 50%)",
        "HSV": "hsv(0, 100%, 100%)",
        "CMYK": "cmyk(0%, 100%, 100%, 0%)",
        "RGBA": "rgba(255, 0, 0, 1)",
    }


def test_color_clipboard_formats_keep_alpha(qapp: QApplication) -> None:  # noqa: ARG001
    formats = dict(color_clipboard_formats(QColor(10, 20, 30, 128)))
    assert formats["HEX"] == "#0a141e"
    assert formats["RGB"] == "rgb(10, 20, 30)"
    assert formats["RGBA"] == "rgba(10, 20, 30, 0.5)"


def test_color_menu_choose_color_uses_standard_dialog(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(preview_dialog_module, "save_tool_colors", lambda _colors: None)
    image = QImage(20, 10, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.white)
    window = show_screenshot_preview(image)
    seen: dict[str, object] = {}

    def fake_get_color(initial: QColor, parent: object, title: str, *_args: object) -> QColor:
        seen["initial"] = QColor(initial).name()
        seen["parent"] = parent
        seen["title"] = title
        return QColor("#abcdef")

    monkeypatch.setattr(preview_dialog_module.QColorDialog, "getColor", fake_get_color)
    choose = next(action for action in window._color_menu.actions() if action.text() == "Choose color…")
    previous = window._annotation_color.name()
    choose.trigger()
    assert seen["title"] == "Choose color"
    assert seen["parent"] is window
    assert seen["initial"] == previous
    assert window._annotation_color.name() == "#abcdef"

    monkeypatch.setattr(preview_dialog_module.QColorDialog, "getColor", lambda *_args, **_kwargs: QColor())
    choose.trigger()
    assert window._annotation_color.name() == "#abcdef"
    window.close()


def test_color_menu_eyedropper_sets_tool_color_without_formats_window(
    qapp: QApplication,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(preview_dialog_module, "save_tool_colors", lambda _colors: None)
    image = QImage(20, 10, QImage.Format.Format_RGB32)
    image.fill(QColor("#112233"))
    image.setPixelColor(4, 3, QColor("#00aa00"))
    window = show_screenshot_preview(image)
    window.show()
    qapp.processEvents()
    labels = [action.text() for action in window._color_menu.actions() if not action.isSeparator()]
    assert labels[-2:] == ["Pick with eyedropper", "Choose color…"]
    window._set_tool(AnnotationTool.PEN)
    previous = window._annotation_color.name()
    clipboard = qapp.clipboard()
    assert clipboard is not None
    clipboard.setText("keep-me")
    eyedropper = next(action for action in window._color_menu.actions() if action.text() == "Pick with eyedropper")
    eyedropper.trigger()
    tab = window._current_tab()
    assert tab is not None
    assert tab.canvas.tool == AnnotationTool.EYEDROPPER
    QTest.keyClick(window, Qt.Key.Key_Escape)
    assert tab.canvas.tool == AnnotationTool.PEN
    assert window._annotation_color.name() == previous
    eyedropper.trigger()
    qapp.processEvents()
    _left_click(tab.canvas, _widget_pos_for_image_pixel(tab.canvas, 4, 3))
    qapp.processEvents()
    assert window._annotation_color.name() == "#00aa00"
    assert clipboard.text() == "keep-me"
    assert tab.canvas.tool == AnnotationTool.PEN
    assert window._color_dialog is None or not window._color_dialog.isVisible()
    window.close()


def test_confirm_crop_can_expand_canvas_with_white(qapp: QApplication) -> None:  # noqa: ARG001
    """Crop OK accepts a frame larger than the image and pads with white."""
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(QColor(7, 8, 9))
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(400, 300)
    document = AnnotationDocument(image)
    canvas.set_document(document)
    canvas.set_tool(AnnotationTool.CROP)
    canvas._crop_rect = QRect(-20, -10, 80, 50)
    canvas._crop_pending = True
    assert canvas.confirm_crop()
    assert document.base_image.width() == 80
    assert document.base_image.height() == 50
    assert document.base_image.pixelColor(0, 0) == QColor(255, 255, 255)
    assert document.base_image.pixelColor(20, 10) == QColor(7, 8, 9)
    canvas.close()


def test_confirm_full_image_crop_keeps_annotations(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.white)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(200, 100)
    document = AnnotationDocument(image)
    document.begin_draft(
        Annotation(
            tool=AnnotationTool.LINE,
            points=[QPointF(2, 2), QPointF(10, 10)],
            style=AnnotationStyle(),
        )
    )
    assert document.commit_draft()
    canvas.set_document(document)
    canvas.set_tool(AnnotationTool.CROP)
    assert canvas.confirm_crop()
    assert not canvas.crop_mode
    assert document.base_image.width() == 40
    assert document.base_image.height() == 20
    assert len(document.annotations) == 1
    canvas.close()


def test_context_menu_enables_commands_for_selection(qapp: QApplication) -> None:
    canvas_module._annotation_clipboard.clear()
    image = QImage(100, 80, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.white)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(100, 80)
    document = AnnotationDocument(image)
    document.begin_draft(
        Annotation(
            tool=AnnotationTool.ARROW,
            points=[QPointF(10, 40), QPointF(80, 40)],
            style=AnnotationStyle(),
        )
    )
    assert document.commit_draft()
    canvas.set_document(document)
    canvas.set_tool(AnnotationTool.NONE)
    qapp.processEvents()
    empty = canvas._annotation_menu()
    labels = {action.text(): action for action in empty.actions() if action.text()}
    assert not labels["Delete"].isEnabled()
    assert labels["Delete all"].isEnabled()
    assert not labels["Copy"].isEnabled()
    assert not labels["Paste"].isEnabled()
    assert "Copy text from image" in labels
    assert not labels["Copy text from image"].icon().isNull()
    assert "Snap to edges" in labels
    assert labels["Snap to edges"].isCheckable()
    assert labels["Snap to edges"].isChecked()
    canvas.set_snap_enabled(False)
    assert not canvas.snap_enabled
    assert not canvas._magnetic_snap_active()
    _click(canvas, QPointF(45, 40), Qt.KeyboardModifier.NoModifier)
    assert canvas.copy_selected()
    selected = canvas._annotation_menu()
    labels = {action.text(): action for action in selected.actions() if action.text()}
    assert labels["Delete"].isEnabled()
    assert labels["Copy"].isEnabled()
    assert labels["Paste"].isEnabled()
    assert labels["Copy"].shortcut().toString() == "Ctrl+C"
    canvas.close()


def test_crop_mode_keeps_snap_toggle_in_tools_rail(qapp: QApplication) -> None:
    """Crop hides drawing tools but leaves magnetic snap available in the rail."""
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    window = show_screenshot_preview(image)
    window.setAttribute(Qt.WidgetAttribute.WA_DontShowOnScreen, on=True)
    qapp.processEvents()
    crop = window._tool_buttons[AnnotationTool.CROP]
    crop.click()
    qapp.processEvents()
    assert window._crop_bar.isVisible()
    assert window._tools_host.isVisible()
    assert window._snap_button.isVisible()
    assert window._snap_button.isEnabled()
    assert not crop.isVisible()
    assert not window._undo_button.isVisible()
    assert not window._color_button.isVisible()
    assert not window._tool_buttons[AnnotationTool.ARROW].isVisible()

    window._snap_button.setChecked(False)
    qapp.processEvents()
    tab = window._current_tab()
    assert tab is not None
    assert not tab.canvas.snap_enabled

    window._cancel_crop()
    qapp.processEvents()
    assert not window._crop_bar.isVisible()
    assert crop.isVisible()
    assert window._snap_button.isVisible()
    assert window._undo_button.isVisible()
    window.close()


def test_crop_tool_selects_full_image_by_default(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(200, 100)
    document = AnnotationDocument(image)
    canvas.set_document(document)
    canvas.set_tool(AnnotationTool.CROP)
    assert canvas.crop_mode
    assert canvas.crop_pending
    assert canvas._crop_rect == QRect(0, 0, 40, 20)
    canvas.close()


def test_ctrl_left_drag_pans_the_canvas(qapp: QApplication) -> None:  # noqa: ARG001
    """Ctrl+left-drag moves the screenshot like middle-button pan."""
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(400, 300)
    document = AnnotationDocument(image)
    canvas.set_document(document)
    canvas.set_tool(AnnotationTool.RECTANGLE)
    before = QPointF(canvas._offset)
    start = QPointF(200, 150)
    end = QPointF(260, 190)
    canvas.mousePressEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseButtonPress,
            start,
            canvas.mapToGlobal(start.toPoint()),
            Qt.MouseButton.LeftButton,
            Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.ControlModifier,
        )
    )
    canvas.mouseMoveEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseMove,
            end,
            canvas.mapToGlobal(end.toPoint()),
            Qt.MouseButton.NoButton,
            Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.ControlModifier,
        )
    )
    canvas.mouseReleaseEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseButtonRelease,
            end,
            canvas.mapToGlobal(end.toPoint()),
            Qt.MouseButton.LeftButton,
            Qt.MouseButton.NoButton,
            Qt.KeyboardModifier.ControlModifier,
        )
    )
    assert canvas._offset.x() == pytest.approx(before.x() + 60.0)
    assert canvas._offset.y() == pytest.approx(before.y() + 40.0)
    assert canvas._pan_start is None
    assert document.draft is None
    assert document.annotations == []
    canvas.close()


def test_ctrl_plus_and_minus_zoom_like_wheel(qapp: QApplication) -> None:
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    window = show_screenshot_preview(image)
    window.show()
    qapp.processEvents()
    tab = window._current_tab()
    assert tab is not None
    assert tab.canvas.zoom == pytest.approx(1.0)
    QTest.keyClick(window, Qt.Key.Key_Plus, Qt.KeyboardModifier.ControlModifier)
    assert tab.canvas.zoom == pytest.approx(_ZOOM_STEP)
    QTest.keyClick(window, Qt.Key.Key_Minus, Qt.KeyboardModifier.ControlModifier)
    assert tab.canvas.zoom == pytest.approx(1.0)
    QTest.keyClick(
        window,
        Qt.Key.Key_Equal,
        Qt.KeyboardModifier.ControlModifier | Qt.KeyboardModifier.ShiftModifier,
    )
    assert tab.canvas.zoom == pytest.approx(_ZOOM_STEP)
    QTest.keyClick(window, Qt.Key.Key_Minus, Qt.KeyboardModifier.ControlModifier)
    assert tab.canvas.zoom == pytest.approx(1.0)
    window.close()


def test_cut_copy_paste_and_duplicate_annotations(qapp: QApplication) -> None:
    image = QImage(100, 80, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.white)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(100, 80)
    document = AnnotationDocument(image)
    document.begin_draft(
        Annotation(
            tool=AnnotationTool.HIGHLIGHT,
            points=[QPointF(10, 10), QPointF(30, 30)],
            style=AnnotationStyle(color=QColor(255, 0, 0)),
        )
    )
    assert document.commit_draft()
    canvas.set_document(document)
    canvas.set_tool(AnnotationTool.NONE)
    qapp.processEvents()
    _click(canvas, QPointF(20, 20), Qt.KeyboardModifier.NoModifier)
    assert canvas.selected_index == 0
    assert canvas.copy_selected()
    assert canvas.paste_clipboard()
    assert len(document.annotations) == 2
    assert document.annotations[1].points[0].x() == pytest.approx(20.0)
    assert canvas.duplicate_selected()
    assert len(document.annotations) == 3
    assert canvas.cut_selected()
    assert len(document.annotations) == 2
    assert canvas.paste_clipboard()
    assert len(document.annotations) == 3
    canvas.close()


def test_double_click_empty_margin_aligns_image_to_edge(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(400, 300)
    centered = canvas._image_rect()
    assert centered.top() > 1.0
    assert centered.bottom() < 299.0
    zoom_before = canvas.zoom
    _double_click(canvas, QPointF(200, 5))
    top_aligned = canvas._image_rect()
    assert canvas.zoom == pytest.approx(zoom_before)
    assert top_aligned.top() == pytest.approx(0.0, abs=0.5)
    assert top_aligned.center().x() == pytest.approx(200.0, abs=1.0)
    _double_click(canvas, QPointF(200, 295))
    bottom_aligned = canvas._image_rect()
    assert bottom_aligned.bottom() == pytest.approx(300.0, abs=0.5)
    assert bottom_aligned.center().x() == pytest.approx(200.0, abs=1.0)
    canvas.close()


def test_double_click_empty_margin_aligns_mid_edges_and_center(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(400, 300)
    # Park the image in the bottom-right so the left/top/center of the view are empty.
    canvas._offset = QPointF(160.0, 120.0)
    parked = canvas._image_rect()
    assert parked.left() > 200.0
    assert parked.top() > 150.0

    _double_click(canvas, QPointF(50, 150))
    left_mid = canvas._image_rect()
    assert left_mid.left() == pytest.approx(0.0, abs=0.5)
    assert left_mid.center().y() == pytest.approx(150.0, abs=1.0)

    _double_click(canvas, QPointF(350, 150))
    right_mid = canvas._image_rect()
    assert right_mid.right() == pytest.approx(400.0, abs=0.5)
    assert right_mid.center().y() == pytest.approx(150.0, abs=1.0)

    _double_click(canvas, QPointF(200, 20))
    top_mid = canvas._image_rect()
    assert top_mid.top() == pytest.approx(0.0, abs=0.5)
    assert top_mid.center().x() == pytest.approx(200.0, abs=1.0)

    _double_click(canvas, QPointF(200, 280))
    bottom_mid = canvas._image_rect()
    assert bottom_mid.bottom() == pytest.approx(300.0, abs=0.5)
    assert bottom_mid.center().x() == pytest.approx(200.0, abs=1.0)

    # Move off-center again, then double-click the empty view center.
    canvas._offset = QPointF(160.0, 120.0)
    _double_click(canvas, QPointF(200, 150))
    centered = canvas._image_rect()
    assert centered.center().x() == pytest.approx(200.0, abs=1.0)
    assert centered.center().y() == pytest.approx(150.0, abs=1.0)
    canvas.close()


def test_double_click_restores_large_image_without_upscaling(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(800, 400, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.blue)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(200, 200)
    canvas.zoom_by(3.0, anchor=QPointF(100, 100))
    _double_click(canvas, QPointF(100, 100))
    rect = canvas._image_rect()
    assert rect.width() == pytest.approx(200.0, abs=1.0)
    assert rect.height() == pytest.approx(100.0, abs=1.0)
    _double_click(canvas, QPointF(100, 100))
    again = canvas._image_rect()
    assert again.width() == pytest.approx(rect.width())
    assert again.height() == pytest.approx(rect.height())
    canvas.close()


def test_double_click_restores_zoom_then_fits_small_image(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(400, 200)
    canvas.zoom_by(2.0, anchor=QPointF(200, 100))
    _double_click(canvas, QPointF(200, 100))
    assert canvas.zoom == pytest.approx(1.0)
    native = canvas._image_rect()
    assert native.width() == pytest.approx(40.0)
    assert native.height() == pytest.approx(20.0)
    _double_click(canvas, QPointF(200, 100))
    fitted = canvas._image_rect()
    assert fitted.width() == pytest.approx(400.0, abs=1.0)
    assert fitted.height() == pytest.approx(200.0, abs=1.0)
    _double_click(canvas, QPointF(200, 100))
    assert canvas.zoom == pytest.approx(1.0)
    canvas.close()


def test_drawing_tool_starts_new_shape_over_existing(qapp: QApplication) -> None:
    """Drawing tools must draw, not select, when clicking an existing shape."""
    image = QImage(200, 160, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.white)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(100, 80)
    document = AnnotationDocument(image)
    document.begin_draft(
        Annotation(
            tool=AnnotationTool.ARROW,
            points=[QPointF(20, 80), QPointF(160, 80)],
            style=AnnotationStyle(),
        )
    )
    assert document.commit_draft()
    canvas.set_document(document)
    canvas.set_tool(AnnotationTool.ARROW)
    qapp.processEvents()
    start = QPointF(50, 40)
    end = QPointF(80, 60)
    canvas.mousePressEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseButtonPress,
            start,
            canvas.mapToGlobal(start.toPoint()),
            Qt.MouseButton.LeftButton,
            Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.NoModifier,
        )
    )
    assert canvas.selected_index is None
    assert canvas._draw_start is not None
    canvas.mouseMoveEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseMove,
            end,
            canvas.mapToGlobal(end.toPoint()),
            Qt.MouseButton.LeftButton,
            Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.NoModifier,
        )
    )
    canvas.mouseReleaseEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseButtonRelease,
            end,
            canvas.mapToGlobal(end.toPoint()),
            Qt.MouseButton.LeftButton,
            Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.NoModifier,
        )
    )
    assert len(document.annotations) == 2
    assert canvas.selected_index is None
    canvas.set_tool(AnnotationTool.NONE)
    qapp.processEvents()
    # First arrow only: left side, away from the second stroke.
    _left_click(canvas, QPointF(20, 40))
    assert canvas.selected_index == 0
    canvas.close()


def test_each_drawing_tool_keeps_its_own_color(
    qapp: QApplication,  # noqa: ARG001
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    stored = {
        "arrow": "#111111",
        "rectangle": "#de2b26",
        "ellipse": "#de2b26",
        "line": "#de2b26",
        "pen": "#de2b26",
        "text": "#222222",
        "highlight": "#ffe14a",
    }

    def save(colors: dict[str, str]) -> None:
        stored.clear()
        stored.update(colors)

    monkeypatch.setattr(preview_dialog_module, "load_tool_colors", lambda _text_color: dict(stored))
    monkeypatch.setattr(preview_dialog_module, "save_tool_colors", save)
    image = QImage(20, 10, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.white)
    window = show_screenshot_preview(image)
    assert AnnotationTool.HIGHLIGHT in window._tool_buttons
    assert window._annotation_color.name() == "#222222"
    window._set_tool(AnnotationTool.HIGHLIGHT)
    assert window._annotation_color.name() == "#ffe14a"
    window._set_annotation_color(QColor("#00aa00"))
    assert stored["highlight"] == "#00aa00"
    assert stored["text"] == "#222222"
    assert stored["arrow"] == "#111111"
    window._set_tool(AnnotationTool.ARROW)
    assert window._annotation_color.name() == "#111111"
    window._set_tool(AnnotationTool.HIGHLIGHT)
    assert window._annotation_color.name() == "#00aa00"
    window._set_tool(AnnotationTool.TEXT)
    assert window._annotation_color.name() == "#222222"
    window.close()


def test_expand_canvas_to_view_pads_with_white(qapp: QApplication) -> None:  # noqa: ARG001
    """Context-menu expand grows a small image to cover the visible canvas."""
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(QColor(12, 34, 56))
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(400, 300)
    document = AnnotationDocument(image)
    canvas.set_document(document)
    before = document.base_image.size()
    assert canvas.expand_canvas_to_view()
    after = document.base_image
    assert after.width() > before.width()
    assert after.height() > before.height()
    assert after.pixelColor(0, 0) == QColor(255, 255, 255)
    # Original pixels survive somewhere inside the expanded canvas.
    found_original = False
    for y in range(after.height()):
        for x in range(after.width()):
            if after.pixelColor(x, y) == QColor(12, 34, 56):
                found_original = True
                break
        if found_original:
            break
    assert found_original
    canvas.close()


def test_eyedropper_opens_color_formats_with_copy_buttons(qapp: QApplication) -> None:
    image = QImage(20, 10, QImage.Format.Format_ARGB32)
    image.fill(QColor("#112233"))
    image.setPixelColor(4, 3, QColor("#ff0000"))
    image.setPixelColor(1, 1, QColor("#00ff00"))
    window = show_screenshot_preview(image)
    window._set_tool(AnnotationTool.EYEDROPPER)
    tab = window._current_tab()
    assert tab is not None
    qapp.processEvents()
    _left_click(tab.canvas, _widget_pos_for_image_pixel(tab.canvas, 4, 3))
    qapp.processEvents()
    clipboard = qapp.clipboard()
    assert clipboard is not None
    assert clipboard.text() == "#ff0000"
    dialogs = window.findChildren(EyedropperColorDialog)
    assert len(dialogs) == 1
    dialog = dialogs[0]
    assert dialog.isVisible()
    hex_edit = dialog.findChild(QLineEdit, "value_HEX")
    hsl_edit = dialog.findChild(QLineEdit, "value_HSL")
    rgb_edit = dialog.findChild(QLineEdit, "value_RGB")
    assert hex_edit is not None
    assert hsl_edit is not None
    assert rgb_edit is not None
    assert hex_edit.text() == "#ff0000"
    assert rgb_edit.text() == "rgb(255, 0, 0)"
    assert hsl_edit.text() == "hsl(0, 100%, 50%)"
    hsl_button = dialog.findChild(QToolButton, "copy_HSL")
    assert hsl_button is not None
    QTest.mouseClick(hsl_button, Qt.MouseButton.LeftButton)
    assert clipboard.text() == "hsl(0, 100%, 50%)"
    hex_button = dialog.findChild(QToolButton, "copy_HEX")
    assert hex_button is not None
    QTest.mouseClick(hex_button, Qt.MouseButton.LeftButton)
    assert clipboard.text() == "#ff0000"
    _left_click(tab.canvas, _widget_pos_for_image_pixel(tab.canvas, 1, 1))
    qapp.processEvents()
    assert clipboard.text() == "#00ff00"
    assert len(window.findChildren(EyedropperColorDialog)) == 1
    assert hex_edit.text() == "#00ff00"
    window.close()


def test_eyedropper_samples_visible_pixel(qapp: QApplication) -> None:
    image = QImage(20, 10, QImage.Format.Format_RGB32)
    image.fill(QColor("#112233"))
    image.setPixelColor(4, 3, QColor("#ff8800"))
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(200, 100)
    document = AnnotationDocument(image)
    canvas.set_document(document)
    canvas.set_tool(AnnotationTool.EYEDROPPER)
    qapp.processEvents()
    color = canvas.sample_color_at(_widget_pos_for_image_pixel(canvas, 4, 3))
    assert color is not None
    assert color.name() == "#ff8800"
    assert canvas.sample_color_at(QPointF(-20, -20)) is None
    canvas.close()


def test_eyedropper_zoom_draws_unsmoothed_pixels(qapp: QApplication) -> None:
    image = QImage(2, 1, QImage.Format.Format_RGB32)
    image.setPixelColor(0, 0, QColor("#ff0000"))
    image.setPixelColor(1, 0, QColor("#0000ff"))
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(200, 100)
    canvas.set_document(AnnotationDocument(image))
    canvas.zoom_by(40.0)
    canvas.set_tool(AnnotationTool.NONE)
    assert not canvas._crisp_source_pixels()
    canvas.set_tool(AnnotationTool.EYEDROPPER)
    qapp.processEvents()
    assert canvas._crisp_source_pixels()
    rect = canvas._image_rect()
    grabbed = canvas.grab()
    pixels = grabbed.toImage()
    ratio = grabbed.devicePixelRatio()
    pixel_w = rect.width() / 2.0
    y = int(rect.center().y() * ratio)
    left_x = int((rect.left() + pixel_w - 2) * ratio)
    right_x = int((rect.left() + pixel_w + 2) * ratio)
    left = pixels.pixelColor(left_x, y)
    right = pixels.pixelColor(right_x, y)
    assert (left.red(), left.green(), left.blue()) == (255, 0, 0)
    assert (right.red(), right.green(), right.blue()) == (0, 0, 255)
    canvas.close()


def test_fit_to_view_scales_large_image_down(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(800, 400, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.blue)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(200, 200)
    canvas.zoom_by(3.0, anchor=QPointF(100, 100))
    canvas.fit_to_view()
    rect = canvas._image_rect()
    assert rect.width() == pytest.approx(200.0, abs=1.0)
    assert rect.height() == pytest.approx(100.0, abs=1.0)
    canvas.reset_to_original_size()
    restored = canvas._image_rect()
    assert restored.width() == pytest.approx(rect.width())
    assert restored.height() == pytest.approx(rect.height())
    canvas.close()


def test_images_folder_under_project_root() -> None:
    assert images_folder(Path("D:/proj")) == Path("D:/proj/temp/images")


def test_is_ctrl_s_accepts_key_s_and_yeru(qapp: QApplication) -> None:  # noqa: ARG001
    event_s = QKeyEvent(QKeyEvent.Type.KeyPress, Qt.Key.Key_S, Qt.KeyboardModifier.ControlModifier)
    assert _is_ctrl_s(event_s)
    event_yeru = QKeyEvent(QKeyEvent.Type.KeyPress, 0x042B, Qt.KeyboardModifier.ControlModifier)
    assert _is_ctrl_s(event_yeru)
    event_plain = QKeyEvent(QKeyEvent.Type.KeyPress, Qt.Key.Key_S, Qt.KeyboardModifier.NoModifier)
    assert not _is_ctrl_s(event_plain)


def test_next_dated_image_path_skips_existing_indices(tmp_path: Path) -> None:
    (tmp_path / "2026-08-29_01.png").write_bytes(b"x")
    (tmp_path / "2026-08-29_02.jpg").write_bytes(b"x")
    (tmp_path / "2026-08-28_99.png").write_bytes(b"x")
    path = next_dated_image_path(tmp_path, today=date(2026, 8, 29))
    assert path.name == "2026-08-29_03.png"


def test_next_dated_image_path_starts_at_01(tmp_path: Path) -> None:
    path = next_dated_image_path(tmp_path, today=date(2026, 8, 29))
    assert path.name == "2026-08-29_01.png"
    assert path.parent == tmp_path.resolve()


def test_preview_canvas_does_not_upscale_small_image(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(400, 300)
    rect = canvas._image_rect()
    assert rect.width() == pytest.approx(40.0)
    assert rect.height() == pytest.approx(20.0)
    canvas.close()


def test_preview_canvas_selects_and_deletes_arrow(qapp: QApplication) -> None:
    image = QImage(100, 80, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.white)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(100, 80)
    document = AnnotationDocument(image)
    document.begin_draft(
        Annotation(
            tool=AnnotationTool.ARROW,
            points=[QPointF(10, 40), QPointF(80, 40)],
            style=AnnotationStyle(),
        )
    )
    assert document.commit_draft()
    canvas.set_document(document)
    canvas.set_tool(AnnotationTool.NONE)
    qapp.processEvents()
    _left_click(canvas, QPointF(45, 40))
    assert canvas.selected_index == 0
    assert canvas.delete_selected()
    assert document.annotations == []
    assert canvas.selected_index is None
    canvas.close()


def test_preview_canvas_zoom_changes_factor(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(200, 100)
    assert canvas.zoom == 1.0
    canvas.zoom_by(2.0, anchor=QPointF(100, 50))
    assert canvas.zoom == pytest.approx(2.0)
    canvas.close()


def test_preview_close_prompts_when_single_tab_is_dirty(
    qapp: QApplication,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Closing one edited screenshot asks; declining keeps the window open."""
    assert qapp is not None
    answers = iter([QMessageBox.StandardButton.No, QMessageBox.StandardButton.Yes])
    monkeypatch.setattr(
        preview_dialog_module.message_box,
        "question",
        lambda *_args, **_kwargs: next(answers),
    )
    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.blue)
    window = show_screenshot_preview(image)
    tabs = window._iter_tabs()
    assert len(tabs) == 1
    tabs[0].dirty = True
    window.close()
    assert window.isVisible() or preview_dialog_module._preview_holder["window"] is window
    window.close()
    assert preview_dialog_module._preview_holder["window"] is None


def test_preview_footer_overflow_menu_and_inline_status(qapp: QApplication) -> None:
    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.cyan)
    window = show_screenshot_preview(image)
    window.showNormal()
    qapp.processEvents()
    assert not window._status_label.isVisible()
    assert window.status_message() == ""
    window._set_status("Copied to clipboard")
    qapp.processEvents()
    assert window._status_label.isVisible()
    assert window.status_message() == "Copied to clipboard"
    assert window._status_label.geometry().right() <= window._buttons_host.geometry().left() + 2
    window._set_status(_STATUS_HINT)
    qapp.processEvents()
    assert not window._status_label.isVisible()
    available = [button for button in window._action_buttons if button not in window._footer_unavailable]
    # Drive host width directly: window chrome may maximize/clamp resize in tests.
    needed = sum(max(button.sizeHint().width(), CONTROL_HEIGHT) for button in available)
    needed += max(0, len(available) - 1) * SPACE_XS
    window._buttons_host.setFixedWidth(max(1200, needed + 40))
    window._relayout_footer_actions()
    qapp.processEvents()
    assert all(button.isVisible() for button in available)
    assert not window._more.isVisible()
    for button in available:
        assert button.width() >= button.sizeHint().width() - 2
        assert "…" not in button.text() or button.text().endswith("…")
        assert button.width() >= button.fontMetrics().horizontalAdvance(button.text()[:8])
    window._buttons_host.setFixedWidth(_MIN_WINDOW_WIDTH - 40)
    window._relayout_footer_actions()
    qapp.processEvents()
    ok_button = window._action_buttons[-1]
    assert ok_button.isVisible()
    assert window._more.isVisible()
    assert window._more_menu.actions()
    for action in window._more_menu.actions():
        assert not action.icon().isNull(), action.text()
    assert window._buttons_host.height() <= CONTROL_HEIGHT + SPACE_XS * 2 + 8
    for button in window._action_buttons:
        if button is ok_button or button.isHidden():
            continue
        assert button.geometry().top() == ok_button.geometry().top()
    window._buttons_host.setMinimumWidth(0)
    window._buttons_host.setMaximumWidth(16777215)
    window.close()


def test_preview_needs_close_confirm_rules(qapp: QApplication) -> None:
    """One plain shot: no ask; one dirty: ask; multi unsaved: ask; multi saved clean: no ask."""
    assert qapp is not None
    image = QImage(4, 4, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    plain = _ScreenshotTab(image)
    assert preview_needs_close_confirm([plain]) is False

    dirty = _ScreenshotTab(image)
    dirty.dirty = True
    assert preview_needs_close_confirm([dirty]) is True

    first = _ScreenshotTab(image)
    second = _ScreenshotTab(image)
    assert preview_needs_close_confirm([first, second]) is True

    first.saved_as_path = Path("a.png")
    second.saved_as_path = Path("b.png")
    assert preview_needs_close_confirm([first, second]) is False

    second.dirty = True
    assert preview_needs_close_confirm([second]) is True
    assert preview_needs_close_confirm([first, second]) is True

    dirty.dirty = False
    dirty.saved_as_path = Path("c.png")
    assert preview_needs_close_confirm([dirty]) is False


def test_preview_resave_reuses_same_dated_path(
    qapp: QApplication,  # noqa: ARG001
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Repeated Save / Save to desktop overwrites the same file instead of allocating a new name."""
    monkeypatch.setattr(
        "harrix_swiss_knife.screenshot.preview_dialog.h.dev.get_project_root",
        lambda: tmp_path,
    )
    desktop = tmp_path / "Desktop"
    monkeypatch.setattr(
        ScreenshotPreviewWindow,
        "_desktop_folder",
        lambda _self: desktop,
    )
    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    window = show_screenshot_preview(image)
    window._save_to_images()
    images_dir = images_folder(tmp_path)
    first_images = sorted(images_dir.glob("*.png"))
    assert len(first_images) == 1
    first_path = first_images[0]
    first_mtime = first_path.stat().st_mtime_ns
    window._save_to_images()
    second_images = sorted(images_dir.glob("*.png"))
    assert second_images == first_images
    assert first_path.stat().st_mtime_ns >= first_mtime

    window._save_to_desktop()
    window._save_all_to_desktop()
    desktop_files = sorted(desktop.glob("*.png"))
    assert len(desktop_files) == 1
    window._save_to_desktop()
    assert sorted(desktop.glob("*.png")) == desktop_files
    window.close()


def test_preview_window_eyedropper_copies_color_without_changing_tool(
    qapp: QApplication,
) -> None:
    image = QImage(20, 10, QImage.Format.Format_RGB32)
    image.fill(QColor("#112233"))
    image.setPixelColor(4, 3, QColor("#aabbcc"))
    window = show_screenshot_preview(image)
    tool_color = window._annotation_color.name()
    window._set_tool(AnnotationTool.EYEDROPPER)
    tab = window._current_tab()
    assert tab is not None
    style_color = tab.canvas._style.color.name()
    qapp.processEvents()
    _left_click(tab.canvas, _widget_pos_for_image_pixel(tab.canvas, 4, 3))
    assert window._annotation_color.name() == tool_color
    assert tab.canvas._style.color.name() == style_color
    clipboard = qapp.clipboard()
    assert clipboard is not None
    assert clipboard.text() == "#aabbcc"
    window.close()


def test_preview_window_print_button_sends_image(
    qapp: QApplication,  # noqa: ARG001
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    image = QImage(12, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.cyan)
    window = show_screenshot_preview(image)
    print_buttons = [button for button in window.findChildren(QPushButton) if button.text() == "Print"]
    assert len(print_buttons) == 1

    pdf_path = tmp_path / "shot.pdf"

    class FakeDialog:
        def __init__(self, printer: preview_dialog_module.QPrinter, _parent: object = None) -> None:
            printer.setOutputFormat(preview_dialog_module.QPrinter.OutputFormat.PdfFormat)
            printer.setOutputFileName(str(pdf_path))

        def setWindowTitle(self, _title: str) -> None:  # noqa: N802
            return None

        def exec(self) -> int:
            return int(QDialog.DialogCode.Accepted)

    monkeypatch.setattr(preview_dialog_module, "QPrintDialog", FakeDialog)
    window._print_screenshot()
    assert pdf_path.is_file()
    assert pdf_path.stat().st_size > 0
    assert "printer" in window.status_message().casefold()
    window.close()


def test_preview_window_save_all_to_desktop(
    qapp: QApplication,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    desktop = tmp_path / "Desktop"
    desktop.mkdir()
    monkeypatch.setattr(
        QStandardPaths,
        "writableLocation",
        lambda _location: str(desktop),
    )
    first = QImage(8, 8, QImage.Format.Format_RGB32)
    first.fill(Qt.GlobalColor.red)
    second = QImage(10, 10, QImage.Format.Format_RGB32)
    second.fill(Qt.GlobalColor.blue)
    window = show_screenshot_preview(first)
    show_screenshot_preview(second)
    window.resize(max(window.width(), 1400), window.height())
    qapp.processEvents()
    window._relayout_footer_actions()
    save_all = next(
        button for button in window.findChildren(FluentSplitButton) if button.text() == "Save all to desktop"
    )
    assert save_all.isVisible()
    window._save_all_to_desktop()
    screenshots = desktop / "Screenshots"
    files = sorted(screenshots.glob("*.png"))
    assert len(files) == 2
    assert {path.stem[-3:] for path in files} == {"_01", "_02"}
    tabs = window.findChild(QTabWidget)
    assert tabs is not None
    assert tabs.count() == 2
    assert tabs.tabText(0) == files[0].name
    assert tabs.tabText(1) == files[1].name
    assert "Saved 2 images" in window.status_message()
    window.close()


def test_preview_window_saves_dated_png_and_updates_title(
    qapp: QApplication,  # noqa: ARG001
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.blue)
    monkeypatch.setattr(
        "harrix_swiss_knife.screenshot.preview_dialog.h.dev.get_project_root",
        lambda: tmp_path,
    )
    window = show_screenshot_preview(image)
    assert window.windowTitle() == "Screenshot"
    window._save_to_images()
    saved = tmp_path / "temp" / "images"
    files = list(saved.glob("*.png"))
    assert len(files) == 1
    assert files[0].stem.endswith("_01")
    assert window.windowTitle() == f"Screenshot — {files[0].name}"
    window.close()


def test_preview_window_saves_dated_png_to_desktop(
    qapp: QApplication,  # noqa: ARG001
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    desktop = tmp_path / "Desktop"
    desktop.mkdir()
    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.green)
    monkeypatch.setattr(
        QStandardPaths,
        "writableLocation",
        lambda _location: str(desktop),
    )
    window = show_screenshot_preview(image)
    desktop_buttons = [
        button for button in window.findChildren(FluentSplitButton) if button.text() == "Save to desktop"
    ]
    assert len(desktop_buttons) == 1
    save_all = [button for button in window.findChildren(FluentSplitButton) if button.text() == "Save all to desktop"]
    assert len(save_all) == 1
    assert not save_all[0].isVisible()
    window._save_to_desktop()
    screenshots = desktop / "Screenshots"
    files = sorted(screenshots.glob("*.png"))
    assert len(files) == 1
    assert files[0].stem.endswith("_01")
    assert window.windowTitle() == f"Screenshot — {files[0].name}"
    assert str(files[0]) in window.status_message()
    first_path = files[0]
    first_mtime = first_path.stat().st_mtime_ns
    window._save_to_desktop()
    files = sorted(screenshots.glob("*.png"))
    assert files == [first_path]
    assert first_path.stat().st_mtime_ns >= first_mtime
    window.close()


def test_preview_window_saves_jpeg_and_avif_formats(
    qapp: QApplication,  # noqa: ARG001
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    desktop = tmp_path / "Desktop"
    desktop.mkdir()
    monkeypatch.setattr(QStandardPaths, "writableLocation", lambda _location: str(desktop))
    qualities: list[bool] = []

    def fake_avif(
        source: Path,
        output_folder: Path,
        _project_root: Path,
        *,
        quality: bool = False,
        max_size: int | None = None,
    ) -> str:
        del max_size
        qualities.append(quality)
        destination = Path(output_folder) / f"{Path(source).stem}.avif"
        destination.write_bytes(b"avif")
        return "ok"

    monkeypatch.setattr("harrix_swiss_knife.screenshot.preview_dialog.process_png_to_avif", fake_avif)
    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.yellow)
    window = show_screenshot_preview(image)
    window._save_to_desktop("jpeg")
    screenshots = desktop / "Screenshots"
    jpeg_files = list(screenshots.glob("*.jpg"))
    assert len(jpeg_files) == 1
    assert jpeg_files[0].stat().st_size > 0
    window._save_to_desktop("avif_optimized")
    window._save_to_desktop("avif_hq")
    assert qualities == [False, True]
    assert len(list(screenshots.glob("*.avif"))) == 1
    assert len(list(screenshots.glob("*.png"))) == 0
    window.close()


def test_preview_window_title_follows_tab_saved_name(
    qapp: QApplication,  # noqa: ARG001
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(
        "harrix_swiss_knife.screenshot.preview_dialog.h.dev.get_project_root",
        lambda: tmp_path,
    )
    first = QImage(8, 8, QImage.Format.Format_RGB32)
    first.fill(Qt.GlobalColor.red)
    second = QImage(8, 8, QImage.Format.Format_RGB32)
    second.fill(Qt.GlobalColor.blue)
    window = show_screenshot_preview(first)
    window._save_to_images()
    saved_title = window.windowTitle()
    assert saved_title.startswith("Screenshot — ")
    show_screenshot_preview(second)
    assert window.windowTitle() == "Screenshot"
    tabs = window.findChild(QTabWidget)
    assert tabs is not None
    tabs.setCurrentIndex(0)
    assert window.windowTitle() == saved_title
    window.close()


def test_preview_window_uses_app_geometry_not_image_size(qapp: QApplication) -> None:
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    window = show_screenshot_preview(image)
    qapp.processEvents()
    qapp.processEvents()
    screen = window.screen()
    assert screen is not None
    available = screen.availableGeometry()
    target = compute_app_window_geometry(available)
    if target is None:
        assert bool(window.windowState() & Qt.WindowState.WindowMaximized)
    else:
        assert window.width() >= target.width() - 80
        assert window.height() >= target.height() - 80
    window.close()


def test_print_screenshot_image_scales_to_pdf(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(30, 10, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.blue)
    printer = preview_dialog_module.QPrinter(preview_dialog_module.QPrinter.PrinterMode.HighResolution)
    printer.setOutputFormat(preview_dialog_module.QPrinter.OutputFormat.PdfFormat)
    pdf_path = tmp_path / "scaled.pdf"
    printer.setOutputFileName(str(pdf_path))
    assert preview_dialog_module.print_screenshot_image(image, printer)
    assert pdf_path.stat().st_size > 0
    assert not preview_dialog_module.print_screenshot_image(QImage(), printer)


def test_recognize_button_offers_recognition_menu(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.white)
    window = show_screenshot_preview(image)
    button = next(item for item in window.findChildren(FluentSplitButton) if item.text() == "Recognize")
    menu = button.menu()
    assert menu is not None
    assert [action.text() for action in menu.actions()] == [
        "Recognize text (AI)",
        "Recognize table (AI)",
        "Recognize text (OCR)",
        "OCR + translate",
    ]
    assert all(not action.icon().isNull() for action in menu.actions())
    gone = {"Recognize text (AI)", "Recognize table (AI)", "Recognize text (OCR)", "OCR + translate"}
    assert not any(item.text() in gone for item in window.findChildren(QPushButton))
    window.close()


def test_reduce_size_button_offers_menu_and_halves_image(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    window = show_screenshot_preview(image)
    button = next(item for item in window.findChildren(FluentSplitButton) if item.text() == "Reduce size")
    menu = button.menu()
    assert menu is not None
    assert [action.text() for action in menu.actions()] == ["Half size", "Max 1024 px", "Custom size…"]
    assert all(not action.icon().isNull() for action in menu.actions())
    menu.actions()[0].trigger()
    tab = window._current_tab()
    assert tab is not None
    assert tab.document.base_image.width() == 20
    assert tab.document.base_image.height() == 10
    assert window.status_message() == "Reduced to 20 x 10"
    window.close()


def test_reduce_size_max_side_and_custom_dialog(qapp: QApplication) -> None:  # noqa: ARG001
    assert _half_pixel_size(40, 20) == (20, 10)
    assert _half_pixel_size(1, 1) is None
    assert _max_side_pixel_size(2000, 1000, 1024) == (1024, 512)
    assert _max_side_pixel_size(800, 600, 1024) is None
    dialog = _ReduceSizeDialog(200, 100)
    dialog._width.setValue(100)
    assert dialog.size_pixels() == (100, 50)
    assert dialog._ok.isEnabled()
    dialog.close()


def test_save_as_offers_all_format_filters(
    qapp: QApplication,  # noqa: ARG001
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    dialog_args: list[tuple[object, ...]] = []
    qualities: list[bool] = []

    def dialog(*args: object) -> tuple[str, str]:
        dialog_args.append(args)
        return str(tmp_path / "shot.avif"), _filter_for_format("avif_hq")

    def fake_avif(
        source: Path,
        output_folder: Path,
        _project_root: Path,
        *,
        quality: bool = False,
        max_size: int | None = None,
    ) -> str:
        del max_size
        qualities.append(quality)
        destination = Path(output_folder) / f"{Path(source).stem}.avif"
        destination.write_bytes(b"avif")
        return "ok"

    monkeypatch.setattr(QFileDialog, "getSaveFileName", dialog)
    monkeypatch.setattr("harrix_swiss_knife.screenshot.preview_dialog.process_png_to_avif", fake_avif)
    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.cyan)
    window = show_screenshot_preview(image)
    window._save_as("avif_optimized")
    assert len(dialog_args) == 1
    assert dialog_args[0][3] == _SAVE_FILE_FILTERS
    assert dialog_args[0][4] == _filter_for_format("avif_optimized")
    assert "PNG Image (*.png)" in _SAVE_FILE_FILTERS
    assert "JPEG Image (*.jpg *.jpeg)" in _SAVE_FILE_FILTERS
    assert "AVIF high quality (*.avif)" in _SAVE_FILE_FILTERS
    assert "AVIF optimized (*.avif)" in _SAVE_FILE_FILTERS
    assert _filter_for_format("avif_hq") != _filter_for_format("avif_optimized")
    assert _format_from_selected_filter(_filter_for_format("avif_hq"), "png") == "avif_hq"
    assert _format_from_selected_filter("", "jpeg") == "jpeg"
    assert qualities == [True]
    assert (tmp_path / "shot.avif").is_file()
    window.close()


def test_save_as_remembers_last_directory(
    qapp: QApplication,  # noqa: ARG001
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    config_dir = tmp_path / "config"
    config_dir.mkdir()
    (config_dir / "config.json").write_text("{}", encoding="utf-8")
    shots = tmp_path / "shots"
    shots.mkdir()
    (config_dir / "config-temp.json").write_text(
        json.dumps({"screenshot_last_save_dir": shots.as_posix()}),
        encoding="utf-8",
    )
    monkeypatch.setattr(preview_dialog_module.h.dev, "get_project_root", lambda: tmp_path)
    suggested: list[str] = []
    chosen = shots

    def dialog(*args: object) -> tuple[str, str]:
        start = str(args[2])
        suggested.append(start)
        return str(chosen / "kept.png"), ""

    monkeypatch.setattr(QFileDialog, "getSaveFileName", dialog)
    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.blue)
    window = show_screenshot_preview(image)
    window._save_as()
    assert Path(suggested[0]) == shots / "screenshot.png"
    assert (shots / "kept.png").is_file()
    stored = json.loads((config_dir / "config-temp.json").read_text(encoding="utf-8"))
    assert stored["screenshot_last_save_dir"] == shots.resolve().as_posix()

    window._save_as()
    assert Path(suggested[1]).resolve() == (shots / "kept.png").resolve()

    other = tmp_path / "other"
    other.mkdir()
    chosen = other
    window.add_image(image)
    window._save_as()
    assert Path(suggested[2]).parent == shots
    stored = json.loads((config_dir / "config-temp.json").read_text(encoding="utf-8"))
    assert stored["screenshot_last_save_dir"] == other.resolve().as_posix()

    missing = tmp_path / "gone"
    (config_dir / "config-temp.json").write_text(
        json.dumps({"screenshot_last_save_dir": missing.as_posix()}),
        encoding="utf-8",
    )
    window.add_image(image)
    window._save_as()
    assert suggested[3] == "screenshot.png"
    window.close()


def test_save_buttons_offer_format_menus(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.white)
    window = show_screenshot_preview(image)
    labels = ["PNG", "JPEG", "AVIF high quality", "AVIF optimized"]
    for text in ("Save as…", "Save to desktop", "Save all to desktop"):
        button = next(item for item in window.findChildren(FluentSplitButton) if item.text() == text)
        menu = button.menu()
        assert menu is not None
        assert [action.text() for action in menu.actions()] == labels
        assert all(not action.icon().isNull() for action in menu.actions())
        assert menu.style().pixelMetric(QStyle.PixelMetric.PM_SmallIconSize, None, menu) == 16
    window.close()


def test_screenshot_preview_dialog_alias() -> None:
    assert ScreenshotPreviewWindow is preview_dialog_module.ScreenshotPreviewDialog


@pytest.mark.skipif(sys.platform != "win32", reason="Win11 caption is Windows-only")
def test_screenshot_preview_merges_help_menu_into_win11_caption(qapp: QApplication) -> None:
    image = QImage(8, 8, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.blue)
    window = show_screenshot_preview(image)
    window.setAttribute(Qt.WidgetAttribute.WA_DontShowOnScreen, on=True)
    qapp.processEvents()
    assert window.windowFlags() & Qt.WindowType.FramelessWindowHint
    host = window.menuWidget()
    assert host is not None
    assert host.objectName() == "captionBar"
    close = window.findChild(CaptionButton, "captionCloseButton")
    assert close is not None
    assert host.isAncestorOf(close)
    menu_bars = host.findChildren(QMenuBar)
    assert menu_bars
    assert any("Help" in action.text().replace("&", "") for menu_bar in menu_bars for action in menu_bar.actions())
    window.close()


def test_shift_click_selects_several_shapes_to_move_and_delete(qapp: QApplication) -> None:
    image = QImage(100, 80, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.white)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(100, 80)
    document = AnnotationDocument(image)
    for y in (20.0, 50.0):
        document.begin_draft(
            Annotation(
                tool=AnnotationTool.ARROW,
                points=[QPointF(10, y), QPointF(40, y)],
                style=AnnotationStyle(),
            )
        )
        assert document.commit_draft()
    canvas.set_document(document)
    canvas.set_tool(AnnotationTool.NONE)
    qapp.processEvents()
    _click(canvas, QPointF(25, 20), Qt.KeyboardModifier.NoModifier)
    _click(canvas, QPointF(25, 50), Qt.KeyboardModifier.ShiftModifier)
    assert canvas.selected_indices == {0, 1}
    press = QPointF(25, 50)
    move = QPointF(40, 50)
    canvas.mousePressEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseButtonPress,
            press,
            canvas.mapToGlobal(press.toPoint()),
            Qt.MouseButton.LeftButton,
            Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.NoModifier,
        )
    )
    canvas.mouseMoveEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseMove,
            move,
            canvas.mapToGlobal(move.toPoint()),
            Qt.MouseButton.NoButton,
            Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.NoModifier,
        )
    )
    canvas.mouseReleaseEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseButtonRelease,
            move,
            canvas.mapToGlobal(move.toPoint()),
            Qt.MouseButton.LeftButton,
            Qt.MouseButton.NoButton,
            Qt.KeyboardModifier.NoModifier,
        )
    )
    assert document.annotations[0].points[0].x() == pytest.approx(25.0)
    assert document.annotations[1].points[0].x() == pytest.approx(25.0)
    assert canvas.delete_selected()
    assert document.annotations == []
    assert document.undo()
    assert len(document.annotations) == 2
    canvas.close()


def test_show_screenshot_preview_adds_tabs(qapp: QApplication) -> None:
    first = QImage(8, 8, QImage.Format.Format_RGB32)
    first.fill(Qt.GlobalColor.red)
    second = QImage(10, 10, QImage.Format.Format_RGB32)
    second.fill(Qt.GlobalColor.green)
    window = show_screenshot_preview(first)
    show_screenshot_preview(second)
    qapp.processEvents()
    tabs = window.findChild(QTabWidget)
    assert tabs is not None
    assert tabs.count() == 2
    assert not tabs.tabBar().isVisible()
    bar = window._tab_bar
    assert bar.isVisible()
    assert bar.mapToGlobal(QPoint(0, 0)).y() < window._tools_host.mapToGlobal(QPoint(0, 0)).y()
    assert window._tools_host.mapToGlobal(QPoint(0, 0)).x() <= tabs.mapToGlobal(QPoint(0, 0)).x()
    assert window._tools_host.width() == CONTROL_HEIGHT
    assert not bar.drawBase()
    assert "background:" in bar.styleSheet()
    window.close()


def test_text_settings_bar_shows_while_editing_even_if_another_tool_is_selected(
    qapp: QApplication,  # noqa: ARG001
) -> None:
    image = QImage(120, 80, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.white)
    window = show_screenshot_preview(image)
    tab = window._current_tab()
    assert tab is not None
    document = tab.canvas._document
    assert document is not None
    document.begin_draft(
        Annotation(
            tool=AnnotationTool.TEXT,
            points=[QPointF(10, 10), QPointF(100, 50)],
            text="Hello",
            style=AnnotationStyle(color=QColor("#de2b26"), font_family="Arial", font_size=16),
        )
    )
    assert document.commit_draft()
    window._set_tool(AnnotationTool.ARROW)
    assert not window._text_bar_host.isVisible()
    tab.canvas.begin_text_edit(0)
    assert window._text_bar_host.isVisible()
    tab.canvas.cancel_text_edit()
    assert not window._text_bar_host.isVisible()
    window._set_tool(AnnotationTool.TEXT)
    assert window._text_bar_host.isVisible()
    window.close()


def test_tool_colors_roundtrip_in_config_temp(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    config_dir = tmp_path / "config"
    config_dir.mkdir()
    (config_dir / "config.json").write_text("{}", encoding="utf-8")
    (config_dir / "config-temp.json").write_text("{}", encoding="utf-8")
    monkeypatch.setattr(preview_dialog_module.h.dev, "get_project_root", lambda: tmp_path)
    colors = load_tool_colors("#336699")
    assert colors["text"] == "#336699"
    assert colors["highlight"] == "#ffe14a"
    colors["highlight"] = "#00aa00"
    colors["arrow"] = "#111111"
    save_tool_colors(colors)
    loaded = load_tool_colors("#000000")
    assert loaded["highlight"] == "#00aa00"
    assert loaded["arrow"] == "#111111"
    assert loaded["text"] == "#336699"


def test_view_menu_restores_original_size_and_fits_small_image(qapp: QApplication) -> None:  # noqa: ARG001
    image = QImage(40, 20, QImage.Format.Format_RGB32)
    image.fill(Qt.GlobalColor.red)
    canvas = ScreenshotPreviewCanvas(image)
    canvas.resize(400, 200)
    assert [action.text() for action in canvas._view_menu().actions()] == [
        "Fit to view",
        "Expand canvas to view",
    ]
    canvas.zoom_by(2.0, anchor=QPointF(200, 100))
    menu = canvas._view_menu()
    assert [action.text() for action in menu.actions()] == [
        "Original size",
        "Fit to view",
        "Expand canvas to view",
    ]
    menu.actions()[0].trigger()
    assert canvas.zoom == pytest.approx(1.0)
    rect = canvas._image_rect()
    assert rect.width() == pytest.approx(40.0)
    assert rect.height() == pytest.approx(20.0)
    canvas._view_menu().actions()[0].trigger()
    fitted = canvas._image_rect()
    assert fitted.width() == pytest.approx(400.0, abs=1.0)
    assert fitted.height() == pytest.approx(200.0, abs=1.0)
    canvas.close()


@pytest.fixture(autouse=True)
def _auto_confirm_preview_close(monkeypatch: pytest.MonkeyPatch) -> None:
    """Existing tests close multi-tab Windows without answering a prompt."""
    monkeypatch.setattr(
        preview_dialog_module.message_box,
        "question",
        lambda *_args, **_kwargs: QMessageBox.StandardButton.Yes,
    )


def _click(canvas: ScreenshotPreviewCanvas, pos: QPointF, modifiers: Qt.KeyboardModifier) -> None:
    global_pos = canvas.mapToGlobal(pos.toPoint())
    canvas.mousePressEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseButtonPress,
            pos,
            global_pos,
            Qt.MouseButton.LeftButton,
            Qt.MouseButton.LeftButton,
            modifiers,
        )
    )
    canvas.mouseReleaseEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseButtonRelease,
            pos,
            global_pos,
            Qt.MouseButton.LeftButton,
            Qt.MouseButton.NoButton,
            modifiers,
        )
    )


def _double_click(canvas: ScreenshotPreviewCanvas, pos: QPointF) -> None:
    canvas.mouseDoubleClickEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseButtonDblClick,
            pos,
            canvas.mapToGlobal(pos.toPoint()),
            Qt.MouseButton.LeftButton,
            Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.NoModifier,
        )
    )


def _force_close_preview(window: object) -> None:
    if isinstance(window, ScreenshotPreviewWindow):
        window._discard_confirm_suppressed = True
        window.close()
        window.deleteLater()


def _left_click(canvas: ScreenshotPreviewCanvas, pos: QPointF) -> None:
    global_pos = canvas.mapToGlobal(pos.toPoint())
    canvas.mousePressEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseButtonPress,
            pos,
            global_pos,
            Qt.MouseButton.LeftButton,
            Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.NoModifier,
        )
    )
    canvas.mouseReleaseEvent(
        QMouseEvent(
            QMouseEvent.Type.MouseButtonRelease,
            pos,
            global_pos,
            Qt.MouseButton.LeftButton,
            Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.NoModifier,
        )
    )


@pytest.fixture(autouse=True)
def _reset_preview_singleton() -> Iterator[None]:
    window = preview_dialog_module._preview_holder["window"]
    preview_dialog_module._preview_holder["window"] = None
    if window is not None:
        _force_close_preview(window)
    QApplication.processEvents()
    yield
    window = preview_dialog_module._preview_holder["window"]
    preview_dialog_module._preview_holder["window"] = None
    if window is not None:
        _force_close_preview(window)
    QApplication.processEvents()


def _widget_pos_for_image_pixel(canvas: ScreenshotPreviewCanvas, x: float, y: float) -> QPointF:
    rect = canvas._image_rect()
    width, height = canvas._source_size()
    return QPointF(
        rect.left() + (x + 0.5) / width * rect.width(),
        rect.top() + (y + 0.5) / height * rect.height(),
    )
