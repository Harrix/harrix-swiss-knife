"""Image optimization and management actions."""

from harrix_swiss_knife.actions.images.ask_screenshot_with_ai import OnAskScreenshotWithAI
from harrix_swiss_knife.actions.images.clear_images import OnClearImages
from harrix_swiss_knife.actions.images.convert_avif import OnConvertAvifToJpg, OnConvertAvifToPng
from harrix_swiss_knife.actions.images.convert_mp4 import OnConvertMp4ToGif
from harrix_swiss_knife.actions.images.open_images import OnOpenImages
from harrix_swiss_knife.actions.images.open_optimized_images import OnOpenOptimizedImages
from harrix_swiss_knife.actions.images.open_photos_in_viewer import OnOpenPhotosInViewer
from harrix_swiss_knife.actions.images.optimize import OnOptimize
from harrix_swiss_knife.actions.images.optimize_clipboard import OnOptimizeClipboard
from harrix_swiss_knife.actions.images.optimize_clipboard_dialog import OnOptimizeClipboardDialog
from harrix_swiss_knife.actions.images.optimize_dialog_replace import OnOptimizeDialogReplace
from harrix_swiss_knife.actions.images.optimize_quality import OnOptimizeQuality
from harrix_swiss_knife.actions.images.optimize_resize import OnOptimizeResize
from harrix_swiss_knife.actions.images.optimize_single_image import OnOptimizeSingleImage
from harrix_swiss_knife.actions.images.recognize_table_with_ai import OnRecognizeTableWithAI
from harrix_swiss_knife.actions.images.recognize_text_with_ai import OnRecognizeTextWithAI
from harrix_swiss_knife.actions.images.recognize_text_with_ocr import OnRecognizeTextWithOcr
from harrix_swiss_knife.actions.images.record_region import OnRecordRegion
from harrix_swiss_knife.actions.images.screenshot_region import OnScreenshotRegion
from harrix_swiss_knife.actions.images.screenshot_region_clipboard import OnScreenshotRegionClipboard
from harrix_swiss_knife.actions.images.screenshot_region_translate import OnScreenshotRegionTranslate

__all__ = [
    "OnAskScreenshotWithAI",
    "OnClearImages",
    "OnConvertAvifToJpg",
    "OnConvertAvifToPng",
    "OnConvertMp4ToGif",
    "OnOpenImages",
    "OnOpenOptimizedImages",
    "OnOpenPhotosInViewer",
    "OnOptimize",
    "OnOptimizeClipboard",
    "OnOptimizeClipboardDialog",
    "OnOptimizeDialogReplace",
    "OnOptimizeQuality",
    "OnOptimizeResize",
    "OnOptimizeSingleImage",
    "OnRecognizeTableWithAI",
    "OnRecognizeTextWithAI",
    "OnRecognizeTextWithOcr",
    "OnRecordRegion",
    "OnScreenshotRegion",
    "OnScreenshotRegionClipboard",
    "OnScreenshotRegionTranslate",
]
