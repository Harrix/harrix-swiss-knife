"""Quest/PC leaderboard-place screenshots for the Beat Saber tracker."""

from __future__ import annotations

import json
import re
import shutil
import subprocess
from dataclasses import dataclass
from datetime import datetime
from difflib import SequenceMatcher
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import TYPE_CHECKING, Any

import harrix_pylib as h

from harrix_swiss_knife.actions.common.adb import adb_pull
from harrix_swiss_knife.actions.common.image_optimize import find_optimized_output, optimize_image_file
from harrix_swiss_knife.actions.common.subprocess_run import hidden_subprocess_kwargs
from harrix_swiss_knife.apps.beat_saber.covers import covers_root, safe_cover_stem
from harrix_swiss_knife.beat_saber_saves.chart_order import chart_label
from harrix_swiss_knife.beat_saber_saves.report import DIFFICULTY_NAMES
from harrix_swiss_knife.integrations.bothub import (
    build_image_place_prompt,
    image_bytes_and_mime,
    run_bothub_request_blocking,
)

if TYPE_CHECKING:
    from PySide6.QtWidgets import QWidget

    from harrix_swiss_knife.integrations.bothub import BothubRequestState

_ADB_TIMEOUT_SEC = 120.0
_ARCHIVE_SUFFIX = ".avif"
_QUEST_SCREENSHOTS_DIR = "/sdcard/Oculus/Screenshots"
_QUEST_SCREENSHOT_RE = re.compile(r"^com\.beatgames\.beatsaber-(\d{8})-(\d{6})\.(jpg|jpeg|png)$", re.IGNORECASE)
_COMMON_STAMP_PATTERNS: tuple[re.Pattern[str], ...] = (
    re.compile(r"(\d{4})[-_](\d{2})[-_](\d{2})[-_ ](\d{2})[-_:](\d{2})[-_:](\d{2})"),
    re.compile(r"(\d{4})(\d{2})(\d{2})[-_](\d{2})(\d{2})(\d{2})"),
)
_JSON_OBJECT_RE = re.compile(r"\{.*\}", re.DOTALL)
_DIGITS_RE = re.compile(r"\d+")
_MAX_CATALOG_LINES = 220
_DEFAULT_MAX_IMAGE_SIDE = 1600
_MIN_SONG_MATCH_SCORE = 0.72
_CHARACTERISTIC_ALIASES = {
    "standard": "Standard",
    "onesaber": "OneSaber",
    "one saber": "OneSaber",
    "noarrows": "NoArrows",
    "no arrows": "NoArrows",
    "90degree": "90Degree",
    "90 degree": "90Degree",
    "360degree": "360Degree",
    "360 degree": "360Degree",
}
_DIFFICULTY_ALIASES = {
    "easy": 0,
    "normal": 1,
    "hard": 2,
    "expert": 3,
    "expert+": 4,
    "expertplus": 4,
    "ex+": 4,
}


@dataclass(frozen=True, slots=True)
class OfficialSongCatalogEntry:
    """One official Beat Saber song from the local catalog."""

    level_id: str
    title: str
    pack: str


@dataclass(frozen=True, slots=True)
class ParsedLeaderboardPlace:
    """Parsed or prefilled leaderboard-place snapshot from one screenshot."""

    level_id: str
    song_title: str
    pack: str
    characteristic: str
    difficulty: int
    source: str
    place: int
    score: int
    observed_at: str
    screenshot_path: Path
    confident: bool
    parse_mode: str
    raw_response: str = ""

    @property
    def difficulty_name(self) -> str:
        """Return the user-facing difficulty label."""
        if 0 <= self.difficulty < len(DIFFICULTY_NAMES):
            return DIFFICULTY_NAMES[self.difficulty]
        return str(self.difficulty)


@dataclass(frozen=True, slots=True)
class PlaceImportResultRow:
    """One row for the place-import result summary table."""

    status: str
    song: str = ""
    pack: str = ""
    chart: str = ""
    place: str = ""
    score: str = ""
    source: str = ""
    parse_mode: str = ""
    observed_at: str = ""
    file_name: str = ""


@dataclass(frozen=True, slots=True)
class QuestScreenshotFile:
    """One headset screenshot in `/sdcard/Oculus/Screenshots`."""

    remote_name: str
    remote_path: str
    remote_size: int
    observed_at: str


def archive_place_screenshot(
    db_path: Path,
    *,
    staged_path: Path,
    pack: str,
    title: str,
    source: str,
    difficulty: int,
    observed_at: str,
) -> Path:
    """Store a staged screenshot in the places archive as AVIF and return the path."""
    ensure_places_dirs(db_path)
    filename = format_place_archive_name(
        pack=pack,
        title=title,
        source=source,
        difficulty=difficulty,
        observed_at=observed_at,
        suffix=_ARCHIVE_SUFFIX,
    )
    dest = unique_place_archive_path(db_path, filename)
    if staged_path.suffix.lower() == _ARCHIVE_SUFFIX:
        shutil.move(str(staged_path), dest)
        return dest
    convert_place_screenshot_to_avif(staged_path, dest)
    staged_path.unlink(missing_ok=True)
    return dest


def build_catalog_text(catalog: list[OfficialSongCatalogEntry]) -> str:
    """Return a compact catalog text block for the BotHub prompt."""
    lines = [f"{row.level_id} | {row.title} | {row.pack}" for row in catalog[:_MAX_CATALOG_LINES]]
    if len(catalog) > _MAX_CATALOG_LINES:
        lines.append(f"... {len(catalog) - _MAX_CATALOG_LINES} more songs omitted ...")
    return "\n".join(lines)


def convert_place_screenshot_to_avif(source: Path, dest: Path) -> Path:
    """Encode a PC/Quest place screenshot to high-quality AVIF at `dest`."""
    dest.parent.mkdir(parents=True, exist_ok=True)
    project_root = h.dev.get_project_root()
    with TemporaryDirectory(prefix="beat_saber_place_avif_") as temp_folder:
        output_folder = Path(temp_folder) / "out"
        output_folder.mkdir(parents=True, exist_ok=True)
        optimize_image_file(
            source,
            output_folder,
            project_root,
            quality=True,
            compare_png_avif=False,
            convert_png_to_avif=True,
        )
        optimized = find_optimized_output(output_folder, source.stem)
        if optimized is None or not optimized.is_file() or optimized.suffix.lower() != _ARCHIVE_SUFFIX:
            msg = f"Could not convert `{source.name}` to AVIF"
            raise RuntimeError(msg)
        shutil.copy2(optimized, dest)
    if not dest.is_file():
        msg = f"Could not write AVIF `{dest.name}`"
        raise RuntimeError(msg)
    return dest


def copy_pc_screenshot_to_inbox(db_path: Path, source_path: Path) -> Path:
    """Copy one PC screenshot into the places inbox and return the staged file path."""
    ensure_places_dirs(db_path)
    inbox = places_inbox_dir(db_path)
    target = inbox / source_path.name
    if target.exists():
        target = unique_inbox_path(inbox, source_path.name)
    shutil.copy2(source_path, target)
    return target


def difficulty_display_code(difficulty: int) -> str:
    """Return a compact difficulty code for filenames."""
    return {
        0: "Easy",
        1: "Normal",
        2: "Hard",
        3: "Expert",
        4: "ExPlus",
    }.get(difficulty, f"Diff{difficulty}")


def ensure_places_dirs(db_path: Path) -> Path:
    """Create `places` and `_inbox` folders; return the root."""
    root = places_root(db_path)
    root.mkdir(parents=True, exist_ok=True)
    (root / "_inbox").mkdir(parents=True, exist_ok=True)
    return root


def format_place_archive_name(
    *,
    pack: str,
    title: str,
    source: str,
    difficulty: int,
    observed_at: str,
    suffix: str,
) -> str:
    """Return the final archive filename for a parsed screenshot."""
    diff_name = difficulty_display_code(difficulty)
    stamp = format_place_timestamp(observed_at)
    return (
        f"{safe_cover_stem(pack or 'NoPack')}__"
        f"{safe_cover_stem(title or 'UnknownSong')}__"
        f"{safe_cover_stem(source or 'unknown')}__"
        f"{diff_name}__{stamp}{suffix.lower() or _ARCHIVE_SUFFIX}"
    )


def format_place_timestamp(observed_at: str) -> str:
    """Format ISO timestamp as `YYYY-MM-DD_HHMMSS` for archive filenames."""
    text = observed_at.strip().replace("Z", "+00:00")
    try:
        when = datetime.fromisoformat(text)
    except ValueError:
        return safe_cover_stem(observed_at).replace("__", "_")
    return when.strftime("%Y-%m-%d_%H%M%S")


def list_new_quest_screenshots(adb: Path, serial: str, seen_names: set[str]) -> list[QuestScreenshotFile]:
    """List unprocessed Beat Saber screenshots on the Quest headset."""
    process = _run_adb(adb, ["-s", serial, "shell", "ls", "-1", _QUEST_SCREENSHOTS_DIR])
    if process.returncode != 0:
        detail = "\n".join(part for part in (process.stdout.strip(), process.stderr.strip()) if part)
        msg = detail or f"adb ls failed with exit code {process.returncode}"
        raise RuntimeError(msg)

    out: list[QuestScreenshotFile] = []
    for raw_line in (process.stdout or "").splitlines():
        name = raw_line.strip()
        if not name or name in seen_names:
            continue
        match = _QUEST_SCREENSHOT_RE.fullmatch(name)
        if match is None:
            continue
        observed_at = _format_quest_stamp(match.group(1), match.group(2))
        out.append(
            QuestScreenshotFile(
                remote_name=name,
                remote_path=f"{_QUEST_SCREENSHOTS_DIR}/{name}",
                remote_size=0,
                observed_at=observed_at,
            )
        )
    out.sort(key=lambda item: (item.observed_at, item.remote_name), reverse=True)
    return out


def normalize_characteristic(value: str) -> str:
    """Normalize characteristic names from AI or manual prefill."""
    key = _norm_text(value).replace("_", "").replace("-", "").replace(" ", "")
    return _CHARACTERISTIC_ALIASES.get(key, "")


def normalize_difficulty(value: object) -> int | None:
    """Normalize difficulty names from AI or manual prefill."""
    if isinstance(value, int):
        return value if 0 <= value < len(DIFFICULTY_NAMES) else None
    text = str(value or "").strip()
    if not text:
        return None
    lowered = text.casefold().replace(" ", "")
    if lowered in _DIFFICULTY_ALIASES:
        return _DIFFICULTY_ALIASES[lowered]
    digits = parse_int_like(text)
    return digits if 0 <= digits < len(DIFFICULTY_NAMES) else None


def observed_at_from_name(name: str) -> str | None:
    """Extract screenshot timestamp from a Quest or common PC filename."""
    match = _QUEST_SCREENSHOT_RE.fullmatch(name)
    if match is not None:
        return _format_quest_stamp(match.group(1), match.group(2))
    for pattern in _COMMON_STAMP_PATTERNS:
        found = pattern.search(name)
        if found is None:
            continue
        year, month, day, hour, minute, second = found.groups()
        try:
            return (
                datetime(
                    int(year),
                    int(month),
                    int(day),
                    int(hour),
                    int(minute),
                    int(second),
                )
                .astimezone()
                .isoformat(timespec="seconds")
            )
        except ValueError:
            continue
    return None


def observed_at_from_path(path: Path) -> str:
    """Return the best timestamp for a screenshot path."""
    from_name = observed_at_from_name(path.name)
    if from_name:
        return from_name
    return datetime.fromtimestamp(path.stat().st_mtime).astimezone().isoformat(timespec="seconds")


def parse_int_like(value: object) -> int:
    """Parse `1,234` / `#1234` / `1234 pts` into an integer, or `0`."""
    text = str(value or "").strip()
    if not text:
        return 0
    digits = "".join(_DIGITS_RE.findall(text))
    if not digits:
        return 0
    try:
        return int(digits)
    except ValueError:
        return 0


def parse_leaderboard_place_response(
    response_text: str,
    *,
    catalog: list[OfficialSongCatalogEntry],
    screenshot_path: Path,
    source: str,
    observed_at: str,
) -> ParsedLeaderboardPlace:
    """Parse BotHub JSON into a normalized leaderboard-place record."""
    payload = _extract_json_object(response_text)
    if payload is None:
        msg = "Invalid JSON from BotHub."
        raise ValueError(msg)
    level_id_raw = str(payload.get("level_id") or "").strip()
    song_title = str(payload.get("song_title") or "").strip()
    pack = ""
    level_id = ""
    resolved = resolve_song_from_catalog(catalog, level_id=level_id_raw, song_title=song_title)
    if resolved is not None:
        level_id = resolved.level_id
        if not song_title:
            song_title = resolved.title
        pack = resolved.pack
    characteristic = normalize_characteristic(str(payload.get("characteristic") or ""))
    difficulty = normalize_difficulty(payload.get("difficulty"))
    place = parse_int_like(payload.get("place"))
    score = parse_int_like(payload.get("score"))
    confident = bool(payload.get("confident"))
    if not level_id or not characteristic or difficulty is None or place <= 0:
        confident = False
    return ParsedLeaderboardPlace(
        level_id=level_id,
        song_title=song_title,
        pack=pack,
        characteristic=characteristic or "Standard",
        difficulty=0 if difficulty is None else difficulty,
        source=source,
        place=place,
        score=score,
        observed_at=observed_at,
        screenshot_path=screenshot_path,
        confident=confident,
        parse_mode="ai",
        raw_response=response_text,
    )


def parse_leaderboard_place_with_ai(
    parent: QWidget | None,
    *,
    app_config: dict[str, Any],
    screenshot_path: Path,
    catalog: list[OfficialSongCatalogEntry],
    source: str,
    observed_at: str | None = None,
    toast_message: str = "Recognizing Beat Saber place…",
    show_toast: bool = True,
    bothub_state: BothubRequestState | None = None,
) -> ParsedLeaderboardPlace | None:
    """Run BotHub on a screenshot and return a normalized parse, or `None` if cancelled."""
    image_data = image_bytes_and_mime(
        screenshot_path,
        max_image_side=int(app_config.get("ai", {}).get("max_image_side") or _DEFAULT_MAX_IMAGE_SIDE),
    )
    prompt_text = build_image_place_prompt(app_config, build_catalog_text(catalog))
    response_text = run_bothub_request_blocking(
        parent,
        app_config,
        prompt_text,
        images=[image_data],
        toast_message=toast_message,
        state=bothub_state,
        show_toast=show_toast,
    )
    if response_text is None:
        return None
    return parse_leaderboard_place_response(
        response_text,
        catalog=catalog,
        screenshot_path=screenshot_path,
        source=source,
        observed_at=observed_at or observed_at_from_path(screenshot_path),
    )


def place_import_result_row(
    status: str,
    *,
    parsed: ParsedLeaderboardPlace | None = None,
    source: str = "",
    observed_at: str = "",
    file_name: str = "",
) -> PlaceImportResultRow:
    """Build a result-table row from an optional parsed place."""
    if parsed is None:
        return PlaceImportResultRow(
            status=status,
            source=source.upper() if source else "",
            observed_at=observed_at,
            file_name=file_name,
        )
    return PlaceImportResultRow(
        status=status,
        song=parsed.song_title,
        pack=parsed.pack,
        chart=chart_label(parsed.characteristic, parsed.difficulty),
        place=f"#{parsed.place}" if parsed.place > 0 else "",
        score=f"{parsed.score:,}" if parsed.score > 0 else "",
        source=(parsed.source or source).upper(),
        parse_mode=parsed.parse_mode,
        observed_at=parsed.observed_at or observed_at,
        file_name=file_name or parsed.screenshot_path.name,
    )


def places_inbox_dir(db_path: Path) -> Path:
    """Return the staging inbox for freshly imported screenshots."""
    return places_root(db_path) / "_inbox"


def places_root(db_path: Path) -> Path:
    """Return `{db.parent}/beat_saber_img/places` beside the tracker database."""
    return covers_root(db_path) / "places"


def pull_quest_screenshot(db_path: Path, adb: Path, serial: str, screenshot: QuestScreenshotFile) -> Path:
    """Pull one Quest screenshot into the local inbox and return its path."""
    ensure_places_dirs(db_path)
    local_path = unique_inbox_path(places_inbox_dir(db_path), screenshot.remote_name)
    process = adb_pull(adb, serial, screenshot.remote_path, local_path)
    if process.returncode != 0 or not local_path.is_file():
        detail = "\n".join(part for part in (process.stdout.strip(), process.stderr.strip()) if part)
        msg = detail or f"adb pull failed for `{screenshot.remote_name}`"
        raise RuntimeError(msg)
    return local_path


def quest_screenshot_gallery_caption(remote_name: str) -> str:
    """Return a short gallery label that keeps the Quest screenshot date visible."""
    name = Path(remote_name).name
    match = _QUEST_SCREENSHOT_RE.fullmatch(name)
    if match is None:
        return Path(name).stem
    date_part = match.group(1)
    time_part = match.group(2)
    return f"{date_part[:4]}-{date_part[4:6]}-{date_part[6:8]} {time_part[:2]}:{time_part[2:4]}:{time_part[4:6]}"


def resolve_place_screenshot_path(db_path: Path, screenshot_relpath: str) -> Path | None:
    """Resolve a stored place screenshot under the database parent, if the file exists."""
    rel = str(screenshot_relpath or "").strip()
    if not rel:
        return None
    path = (db_path.parent / Path(rel)).resolve()
    return path if path.is_file() else None


def resolve_song_from_catalog(
    catalog: list[OfficialSongCatalogEntry],
    *,
    level_id: str,
    song_title: str,
) -> OfficialSongCatalogEntry | None:
    """Resolve AI output to a known official song."""
    by_id = {row.level_id: row for row in catalog}
    if level_id and level_id in by_id:
        return by_id[level_id]
    wanted = _norm_text(song_title)
    if not wanted:
        return None
    best: tuple[float, OfficialSongCatalogEntry] | None = None
    for row in catalog:
        title_norm = _norm_text(row.title)
        if wanted == title_norm:
            return row
        score = _title_similarity(wanted, title_norm)
        if best is None or score > best[0]:
            best = (score, row)
    if best is None or best[0] < _MIN_SONG_MATCH_SCORE:
        return None
    return best[1]


def unique_inbox_path(inbox: Path, filename: str) -> Path:
    """Return a non-colliding path inside the inbox."""
    candidate = inbox / filename
    if not candidate.exists():
        return candidate
    stem = candidate.stem
    suffix = candidate.suffix
    index = 2
    while True:
        other = inbox / f"{stem}-{index}{suffix}"
        if not other.exists():
            return other
        index += 1


def unique_place_archive_path(db_path: Path, filename: str) -> Path:
    """Return a non-colliding archive path under `places/`."""
    root = places_root(db_path)
    candidate = root / filename
    if not candidate.exists():
        return candidate
    stem = candidate.stem
    suffix = candidate.suffix
    index = 2
    while True:
        other = root / f"{stem}-{index}{suffix}"
        if not other.exists():
            return other
        index += 1


def _extract_json_object(text: str) -> dict[str, Any] | None:
    cleaned = text.strip()
    if cleaned.startswith("```"):
        lines = cleaned.splitlines()
        if lines and lines[0].startswith("```"):
            lines = lines[1:]
        if lines and lines[-1].strip() == "```":
            lines = lines[:-1]
        cleaned = "\n".join(lines).strip()
    try:
        data = json.loads(cleaned)
    except json.JSONDecodeError:
        match = _JSON_OBJECT_RE.search(cleaned)
        if match is None:
            return None
        try:
            data = json.loads(match.group(0))
        except json.JSONDecodeError:
            return None
    return data if isinstance(data, dict) else None


def _format_quest_stamp(date_part: str, time_part: str) -> str:
    when = datetime.strptime(f"{date_part}{time_part}", "%Y%m%d%H%M%S").astimezone()
    return when.isoformat(timespec="seconds")


def _norm_text(value: str) -> str:
    return "".join(char for char in value.casefold() if char.isalnum())


def _run_adb(adb: Path, args: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [str(adb), *args],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=False,
        timeout=_ADB_TIMEOUT_SEC,
        **hidden_subprocess_kwargs(),
    )


def _title_similarity(left: str, right: str) -> float:
    if not left or not right:
        return 0.0
    if left in right or right in left:
        return 0.95
    return SequenceMatcher(a=left, b=right).ratio()
