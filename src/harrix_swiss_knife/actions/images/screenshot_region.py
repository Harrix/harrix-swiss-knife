"""Screenshot region capture action."""

from __future__ import annotations

from typing import Any

from harrix_swiss_knife.actions.common.base import ActionBase
from harrix_swiss_knife.screenshot import capture_region


class OnScreenshotRegion(ActionBase):
    """Capture a screen region to the clipboard.

    Starts in region-selection mode with Harrix app Windows visible so they can
    appear in the shot. The keep-Windows shutter button can hide them and
    re-grab. The left shutter column can also arrange the desktop, skip the
    preview (clipboard only), adjust the frame, or show guides; close cancels.

    """

    icon = "📷"
    icon_svg = "it__camera.svg"
    title = "Screenshot region"
    bold_title = False
    quick_launcher = True

    @ActionBase.handle_exceptions("screenshot region")
    def execute(self, *args: Any, **kwargs: Any) -> None:  # noqa: ARG002
        """Start region selection; camera toggles desktop mode, close cancels."""
        image = capture_region(show_preview=True, show_shutter_button=True)
        if image is None:
            self.add_line("Screenshot cancelled")
            return
        message = "Screenshot copied to clipboard"
        self.add_line(message)
        self.show_toast(message, collapsed=True)
