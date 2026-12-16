"""Convert AVIF files to JPG or PNG via a drag-and-drop file dialog."""

from __future__ import annotations

from pathlib import Path
from typing import Any, ClassVar

from harrix_swiss_knife.actions.common.avif_convert import (
    AvifConvertFormat,
    AvifConvertResult,
    convert_avif,
)
from harrix_swiss_knife.actions.common.base import ActionBase


class ConvertAvifActionBase(ActionBase):
    """Ask for AVIF files, then convert them beside the sources."""

    icon = "🖼️"
    bold_title = False
    cli_available = False
    quick_launcher = False
    output_format: ClassVar[AvifConvertFormat]
    _dialog_title: ClassVar[str]
    _toast_label: ClassVar[str]

    @ActionBase.handle_exceptions("converting AVIF")
    def execute(self, *args: Any, **kwargs: Any) -> None:  # noqa: ARG002
        """Ask for AVIF files via drop dialog, then convert in a worker thread."""
        start = str(self.config.get("path_articles") or Path.home())
        selected = self.dialogs.get_open_filenames(
            self._dialog_title,
            start,
            "AVIF files (*.avif);;All files (*.*)",
        )
        if selected is None:
            return
        avifs = [path for path in selected if path.suffix.casefold() == ".avif"]
        if not avifs:
            self.add_line("⚠️ No AVIF files selected.")
            self.show_result()
            return
        self._sources = avifs
        self.start_thread(self.in_thread, self.thread_after, self.title)

    @ActionBase.handle_exceptions("converting AVIF thread")
    def in_thread(self) -> list[AvifConvertResult]:
        """Convert selected AVIF files in a background thread."""
        sources = getattr(self, "_sources", None)
        if not isinstance(sources, list) or not sources:
            msg = "No AVIF selected"
            raise TypeError(msg)
        results: list[AvifConvertResult] = []
        for source in sources:
            if not isinstance(source, Path):
                msg = "No AVIF selected"
                raise TypeError(msg)
            self.add_line(f"🔵 Converting AVIF to {self._toast_label}: {source}")
            results.append(convert_avif(source, output_format=self.output_format))
        return results

    @ActionBase.handle_exceptions("converting AVIF thread completion")
    def thread_after(self, result: Any) -> None:
        """Report output paths and open the result dialog."""
        if not isinstance(result, list) or not result:
            self.add_line(str(result))
            self.show_result()
            return
        for item in result:
            if not isinstance(item, AvifConvertResult):
                self.add_line(str(item))
                continue
            self.add_line(f"✅ Wrote {item.output}")
        last = result[-1]
        if isinstance(last, AvifConvertResult):
            if len(result) == 1:
                self.show_toast(f"Saved {last.output.name}")
            else:
                self.show_toast(f"Saved {len(result)} {self._toast_label} files")
        self.show_result()


class OnConvertAvifToJpg(ConvertAvifActionBase):
    """Convert selected AVIF files to JPG next to each source."""

    title = "Convert AVIF to JPG…"
    output_format = "jpeg"
    _dialog_title = "Select AVIF"
    _toast_label = "JPG"


class OnConvertAvifToPng(ConvertAvifActionBase):
    """Convert selected AVIF files to PNG next to each source."""

    title = "Convert AVIF to PNG…"
    output_format = "png"
    _dialog_title = "Select AVIF"
    _toast_label = "PNG"
