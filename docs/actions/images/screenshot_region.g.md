---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `screenshot_region.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `OnScreenshotRegion`](#%EF%B8%8F-class-onscreenshotregion)
  - [⚙️ Method `execute`](#%EF%B8%8F-method-execute)

</details>

## 🏛️ Class `OnScreenshotRegion`

```python
class OnScreenshotRegion(ActionBase)
```

Capture a screen region to the clipboard.

Starts in region-selection mode with Harrix app Windows visible so they can
appear in the shot. The keep-Windows shutter button can hide them and
re-grab. The left shutter column can also arrange the desktop, skip the
preview (clipboard only), adjust the frame, or show guides; close cancels.

<details>
<summary>Code:</summary>

```python
class OnScreenshotRegion(ActionBase):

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
```

</details>

### ⚙️ Method `execute`

```python
def execute(self, *args: Any, **kwargs: Any) -> None
```

Start region selection; camera toggles desktop mode, close cancels.

<details>
<summary>Code:</summary>

```python
def execute(self, *args: Any, **kwargs: Any) -> None:  # noqa: ARG002
        image = capture_region(show_preview=True, show_shutter_button=True)
        if image is None:
            self.add_line("Screenshot cancelled")
            return
        message = "Screenshot copied to clipboard"
        self.add_line(message)
        self.show_toast(message, collapsed=True)
```

</details>
