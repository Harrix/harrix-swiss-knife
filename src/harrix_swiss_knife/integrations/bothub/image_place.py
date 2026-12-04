"""BotHub Beat Saber leaderboard-place extraction from a screenshot."""

from __future__ import annotations

from typing import Any

from harrix_swiss_knife.integrations.ai.config import get_ai_prompts, get_ai_section
from harrix_swiss_knife.integrations.bothub.prompts import build_prompt, get_prompt_template

PROMPT_KEY = "beat_saber_leaderboard_place"
PROMPT_MISSING_MSG = "Prompt beat_saber_leaderboard_place is not configured in config.json."

_DEFAULT_PROMPT = """You analyze one Beat Saber leaderboard screenshot.

Return JSON only. No markdown fences, comments, or extra text.

Use this schema:

{
  "level_id": "official Beat Saber level id from catalog, or empty string",
  "song_title": "song title as shown, or empty string",
  "characteristic": "Standard|OneSaber|NoArrows|90Degree|360Degree or empty string",
  "difficulty": "Easy|Normal|Hard|Expert|Expert+ or empty string",
  "place": 0,
  "score": 0,
  "confident": false
}

Rules:

- Use only one JSON object.
- Pick `level_id` only from this catalog:
{{CATALOG}}
- `song_title` should be the visible song title, not the pack name.
- `place` is the user's leaderboard place. Return digits only, no `#`, no spaces.
- `score` is the score shown for the user's row. Return digits only, no separators.
- If any key detail is unreadable or uncertain, keep what you can but set `confident` to false.
- Do not invent a song outside the catalog.
- If the screenshot is not a Beat Saber leaderboard, or the row cannot be identified,
  return empty strings, zeros, and `confident: false`.
"""


def build_image_place_prompt(config: dict[str, Any], catalog: str) -> str:
    """Build BotHub prompt for one Beat Saber leaderboard screenshot."""
    if get_prompt_template(config, PROMPT_KEY):
        return build_prompt(
            config,
            PROMPT_KEY,
            {"CATALOG": catalog},
            prompt_display_name=PROMPT_KEY,
        )
    ai_cfg = get_ai_section(config)
    return build_prompt(
        {**config, "ai": {**ai_cfg, "prompts": {**get_ai_prompts(config), PROMPT_KEY: _DEFAULT_PROMPT}}},
        PROMPT_KEY,
        {"CATALOG": catalog},
        prompt_display_name=PROMPT_KEY,
    )


def get_image_place_prompt_template(config: dict[str, Any]) -> str | None:
    """Return stripped `prompts.beat_saber_leaderboard_place` template, or `None` if missing."""
    return get_prompt_template(config, PROMPT_KEY)
