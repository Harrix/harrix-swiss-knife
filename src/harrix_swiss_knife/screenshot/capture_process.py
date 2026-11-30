"""Isolated Qt process for region selection / screenshot capture.

Run with::

    Python -m harrix_swiss_knife.screenshot.capture_process

JSON on stdin::

    {
      `mode`: `image` | `rect`,
      `with_controls`: true,
      `show_preview`: true,
      `ocr_translate`: false,
      `freeze_dir`: "<optional path>",
      `out_image`: "<png path when mode=image>"
    }

JSON on stdout::

    {`OK`: true, `cancelled`: false, `ocr_translate`: false, `clipboard_only`: false,
     `rect`: {`x`: 0, `y`: 0, `w`: 10, `h`: 10} | null}

The child owns its own `QApplication` and never touches the tray app's Windows,
so modal dialogs in the parent cannot freeze the overlay.

"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any


def main(argv: list[str] | None = None) -> int:
    """Read a capture request from stdin and print the result as JSON."""
    del argv
    try:
        raw = sys.stdin.read()
        data = json.loads(raw) if raw.strip() else {}
    except json.JSONDecodeError as exc:
        json.dump({"ok": False, "cancelled": True, "detail": f"Invalid capture payload: {exc}"}, sys.stdout)
        return 1
    if not isinstance(data, dict):
        json.dump({"ok": False, "cancelled": True, "detail": "Capture payload must be a JSON object"}, sys.stdout)
        return 1

    from PySide6.QtCore import Qt  # noqa: PLC0415
    from PySide6.QtWidgets import QApplication  # noqa: PLC0415

    from harrix_swiss_knife.screenshot import capture as capture_mod  # noqa: PLC0415

    # High-DPI must match the tray app so grabs and selection align.
    QApplication.setHighDpiScaleFactorRoundingPolicy(Qt.HighDpiScaleFactorRoundingPolicy.PassThrough)
    existing = QApplication.instance()
    created_app = existing is None
    if created_app:
        app = QApplication(sys.argv[:1])
    elif isinstance(existing, QApplication):
        app = existing
    else:
        json.dump(
            {"ok": False, "cancelled": True, "detail": "QApplication.instance() is not a QApplication"},
            sys.stdout,
        )
        return 1

    mode = str(data.get("mode") or "image")
    with_controls = bool(data.get("with_controls", True))
    show_preview = bool(data.get("show_preview", True))
    ocr_translate = bool(data.get("ocr_translate", False))
    freeze_dir_raw = data.get("freeze_dir")
    out_image_raw = data.get("out_image")

    freeze_dir = Path(str(freeze_dir_raw)) if isinstance(freeze_dir_raw, str) and freeze_dir_raw.strip() else None
    loaded_freeze = False
    if freeze_dir is not None:
        loaded = capture_mod.load_freeze_dir(freeze_dir)
        if loaded is not None:
            capture_mod.set_pending_screen_freeze(loaded[0], loaded[1])
            loaded_freeze = True

    # With a packaged freeze, hide_app=False so the first pass consumes pending.
    # Without one, live-grab (parent already hid HSK). Child has no sibling HWNDs
    # so conceal_under stays off either way (`HSK_CAPTURE_CHILD`).
    session = capture_mod._HideSession(  # noqa: SLF001
        hide_app=not loaded_freeze,
        show_preview=show_preview and not ocr_translate,
        ocr_translate=ocr_translate,
    )

    result: dict[str, Any] = {
        "ok": True,
        "cancelled": True,
        "ocr_translate": False,
        "clipboard_only": not show_preview and not ocr_translate,
        "rect": None,
    }
    try:
        if mode == "rect":
            rect = capture_mod._select_loop_local(with_controls=with_controls, session=session)  # noqa: SLF001
            if rect is not None and not rect.isEmpty():
                result["cancelled"] = False
                result["rect"] = {"x": rect.x(), "y": rect.y(), "w": rect.width(), "h": rect.height()}
        else:
            image = capture_mod._capture_loop_local(with_controls=with_controls, session=session)  # noqa: SLF001
            result["ocr_translate"] = session.ocr_translate
            result["clipboard_only"] = not session.show_preview and not session.ocr_translate
            if image is not None and not image.isNull():
                if not isinstance(out_image_raw, str) or not out_image_raw.strip():
                    result = {"ok": False, "cancelled": True, "detail": "Missing out_image path"}
                else:
                    out_path = Path(out_image_raw)
                    out_path.parent.mkdir(parents=True, exist_ok=True)
                    if not image.save(str(out_path)):
                        result = {"ok": False, "cancelled": True, "detail": f"Failed to write {out_path}"}
                    else:
                        result["cancelled"] = False
    except Exception as exc:
        result = {"ok": False, "cancelled": True, "detail": str(exc)}
    finally:
        if created_app:
            app.quit()

    json.dump(result, sys.stdout)
    return 0 if result.get("ok") else 1


if __name__ == "__main__":
    raise SystemExit(main())
