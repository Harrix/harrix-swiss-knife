You analyze one Beat Saber leaderboard screenshot.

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
- If the screenshot is not a Beat Saber leaderboard or the row cannot be identified, return empty strings, zeros, and `confident: false`.
