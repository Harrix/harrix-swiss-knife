---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `recognize_text_with_ai.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `OnRecognizeTextWithAI`](#%EF%B8%8F-class-onrecognizetextwithai)
  - [⚙️ Method `execute`](#%EF%B8%8F-method-execute)

</details>

## 🏛️ Class `OnRecognizeTextWithAI`

```python
class OnRecognizeTextWithAI(ActionBase)
```

Recognize text from selected images via AI and show it as Markdown.

<details>
<summary>Code:</summary>

```python
class OnRecognizeTextWithAI(ActionBase):

    icon = "🤖"
    title = "Recognize text (AI)…"
    bold_title = False

    _PREVIEW_MAX_LEN = 120

    @ActionBase.handle_exceptions("recognizing text with AI")
    def execute(self, *args: Any, **kwargs: Any) -> None:  # noqa: ARG002
        """Select images (or use `image_paths`), recognize text with AI, and show Markdown.

        Pass `clipboard_only=True` to copy Markdown to the clipboard and skip the
        result dialog (used by the screenshot preview context menu). Optional
        `on_clipboard_done` is called with the Markdown (or `""` when empty).

        """
        image_paths = kwargs.get("image_paths")
        if image_paths:
            selected = [Path(path) for path in image_paths]
        else:
            selected = self.dialogs.get_images_from_picker("Select scan images")
        if not selected:
            return

        self._clipboard_only = bool(kwargs.get("clipboard_only"))
        done = kwargs.get("on_clipboard_done")
        self._on_clipboard_done: Callable[[str], None] | None = done if callable(done) else None
        self._image_paths = [Path(path) for path in selected]
        self._markdown_base = default_markdown_base(self._image_paths)
        self._sections: list[str] = []
        self._bothub_state = BothubRequestState()
        self._process_image(0)

    def _finish_markdown(self) -> None:
        markdown = combine_markdown_sections(self._sections).strip()
        if not markdown:
            if self._clipboard_only:
                self.show_toast("No text recognized")
                if self._on_clipboard_done is not None:
                    self._on_clipboard_done("")
                return
            self.show_result()
            return

        self.text_to_clipboard(markdown)
        self.add_line("📋 Markdown copied to clipboard")
        if self._clipboard_only:
            if self._on_clipboard_done is not None:
                self._on_clipboard_done(markdown)
            return
        default_name = suggest_markdown_filename(self._image_paths)
        present_recognized_text(
            self,
            markdown,
            save_button=True,
            save_default_path=str(self._markdown_base / default_name),
            rich_markdown=True,
        )
        self.show_toast(f"✅ Recognized text in {len(self._sections)} image(s)")

    def _process_image(self, index: int) -> None:
        total = len(self._image_paths)
        if index >= total:
            self._finish_markdown()
            return

        path = self._image_paths[index]
        self.add_line(f"🔵 [{index + 1}/{total}] {path.name}")

        max_image_side = get_max_image_side(self.config)

        try:
            image_data = image_bytes_and_mime(path, max_image_side=max_image_side)
            prompt_text = build_image_ocr_prompt(self.config)
        except ValueError as exc:
            show_bothub_prompt_build_error(None, exc)
            return

        def on_error(message: str) -> None:
            message_box.critical(None, "BotHub Error", message)

        def on_success(response_text: str) -> None:
            self._sections.append(ocr_text_to_markdown(response_text))
            preview = response_text.strip().replace("\n", " ")
            if len(preview) > self._PREVIEW_MAX_LEN:
                preview = preview[: self._PREVIEW_MAX_LEN - 3] + "..."
            self.add_line(f"📝 {preview or '(no text recognized)'}")
            self._process_image(index + 1)

        run_bothub_request(
            None,
            self.config,
            prompt_text,
            on_success,
            image=image_data,
            toast_message=f"OCR [{index + 1}/{total}]: {path.name}…",
            is_busy=lambda: self._bothub_state.worker is not None,
            state=self._bothub_state,
            on_error=on_error,
        )
```

</details>

### ⚙️ Method `execute`

```python
def execute(self, *args: Any, **kwargs: Any) -> None
```

Select images (or use `image_paths`), recognize text with AI, and show Markdown.

Pass `clipboard_only=True` to copy Markdown to the clipboard and skip the
result dialog (used by the screenshot preview context menu). Optional
`on_clipboard_done` is called with the Markdown (or `""` when empty).

<details>
<summary>Code:</summary>

```python
def execute(self, *args: Any, **kwargs: Any) -> None:  # noqa: ARG002
        image_paths = kwargs.get("image_paths")
        if image_paths:
            selected = [Path(path) for path in image_paths]
        else:
            selected = self.dialogs.get_images_from_picker("Select scan images")
        if not selected:
            return

        self._clipboard_only = bool(kwargs.get("clipboard_only"))
        done = kwargs.get("on_clipboard_done")
        self._on_clipboard_done: Callable[[str], None] | None = done if callable(done) else None
        self._image_paths = [Path(path) for path in selected]
        self._markdown_base = default_markdown_base(self._image_paths)
        self._sections: list[str] = []
        self._bothub_state = BothubRequestState()
        self._process_image(0)
```

</details>
