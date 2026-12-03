"""Always-on-top floating screenshot button for Food Add with AI."""

from __future__ import annotations

from typing import TYPE_CHECKING

from harrix_swiss_knife.apps.common.ai_screenshot_fab import AiScreenshotFab
from harrix_swiss_knife.apps.food import ai_screenshot_fab_settings as fab_settings

if TYPE_CHECKING:
    from collections.abc import Callable


class FoodAiScreenshotFab(AiScreenshotFab):
    """Food tracker floating camera control."""

    def __init__(
        self,
        on_click: Callable[[], None],
        *,
        on_enabled_changed: Callable[..., None] | None = None,
    ) -> None:
        """Create the floating button; call `show_for_food` when the Food tab is open."""
        super().__init__(
            on_click,
            app_key="food",
            caption="Food",
            object_prefix="food",
            settings=fab_settings,
            on_enabled_changed=on_enabled_changed,
        )

    def hide_for_food(self) -> None:
        """Hide when Food closes, leaves the Food tab, or the floating button is disabled."""
        self.hide_for_app()

    def show_for_food(self) -> None:
        """Show and re-place the floating control when enabled."""
        self.show_for_app()
