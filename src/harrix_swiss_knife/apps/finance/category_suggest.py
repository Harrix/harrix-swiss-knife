"""Category suggestions from description text, history, and category labels."""

from __future__ import annotations

import math
import re
from difflib import SequenceMatcher
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Mapping, Sequence

_DEFAULT_LIMIT = 3
_DEFAULT_MIN_LENGTH = 3
_HISTORY_MIN_SCORE = 0.4
_ALIAS_MIN_SCORE = 0.78
_MIN_TOKEN_LENGTH = 3
_PREFIX_MIN_RATIO = 0.55
_TYPO_MIN_RATIO = 0.7
_TYPO_MIN_LENGTH_RATIO = 0.65
_STEM_MIN_SHARED = 4
_STEM_MIN_RATIO = 0.7
_FREQUENCY_BONUS = 0.05
_HISTORY_RANK_BONUS = 0.12
_EXACT_TOKEN_FLOOR = 0.9
_STRONG_TOKEN_FLOOR = 0.82
_TOKEN_RE = re.compile(r"[\w]+", re.UNICODE)
_NON_TOKEN_RE = re.compile(r"[^\w]+", re.UNICODE)


def suggest_categories(
    description: str,
    history_pairs: Sequence[tuple[str, str, int]],
    category_names: Sequence[str],
    *,
    category_aliases: Mapping[str, Sequence[str]] | None = None,
    limit: int = _DEFAULT_LIMIT,
    min_score: float | None = None,
    min_length: int = _DEFAULT_MIN_LENGTH,
) -> list[str]:
    """Return up to `limit` category names suggested for `description`.

    Prefers close matches to past descriptions (weighted by how often that pair
    was used), then category English/local names. History matches use a lower
    threshold than label-only matches so store names and phrases from past
    transactions surface more reliably. Token equality, stems, prefixes, and
    typo-tolerant matches are used instead of loose full-string fuzzy matching.

    """
    query = _normalize(description)
    if len(query) < min_length:
        return []

    allowed = {name for name in category_names if name}
    if not allowed:
        return []

    history_min = _HISTORY_MIN_SCORE if min_score is None else min_score
    alias_min = _ALIAS_MIN_SCORE if min_score is None else max(min_score, _ALIAS_MIN_SCORE)

    scores: dict[str, float] = {}
    history_counts: dict[str, int] = {}
    from_history: set[str] = set()

    for row in history_pairs:
        category_name = row[1]
        if not category_name or category_name not in allowed:
            continue
        past = _normalize(str(row[0]))
        count = max(int(row[2]), 1)
        score = _score_texts(query, past)
        if score < history_min:
            continue
        previous = scores.get(category_name, 0.0)
        if score > previous:
            scores[category_name] = score
        history_counts[category_name] = history_counts.get(category_name, 0) + count
        from_history.add(category_name)

    for category_name in allowed:
        aliases = [category_name]
        if category_aliases is not None:
            aliases.extend(category_aliases.get(category_name, ()))
        best_alias = 0.0
        for alias in aliases:
            text = _normalize(str(alias))
            if not text:
                continue
            best_alias = max(best_alias, _score_texts(query, text))
            if _has_whole_phrase(query, text):
                best_alias = max(best_alias, 0.96)
        if best_alias < alias_min:
            continue
        previous = scores.get(category_name, 0.0)
        if best_alias > previous:
            scores[category_name] = best_alias

    ranked = sorted(
        scores.items(),
        key=lambda item: (
            -(
                item[1]
                + (_HISTORY_RANK_BONUS if item[0] in from_history else 0.0)
                + _FREQUENCY_BONUS * math.log10(1 + history_counts.get(item[0], 0))
            ),
            item[0].lower(),
        ),
    )
    return [name for name, _ in ranked[:limit]]


def _containment_score(query: str, candidate: str) -> float:
    if not query or not candidate or query == candidate:
        return 0.0
    if _has_whole_phrase(query, candidate) or _has_whole_phrase(candidate, query):
        shorter, longer = (query, candidate) if len(query) <= len(candidate) else (candidate, query)
        return 0.88 + 0.1 * (len(shorter) / len(longer))
    return 0.0


def _has_whole_phrase(haystack: str, needle: str) -> bool:
    if not needle or needle not in haystack:
        return False
    if haystack == needle:
        return True
    pattern = re.compile(rf"(?<!\w){re.escape(needle)}(?!\w)", re.UNICODE)
    return pattern.search(haystack) is not None


def _normalize(text: str) -> str:
    # Map Cyrillic yo to ye so store names match across both spellings.
    lowered = text.strip().casefold().replace("\u0451", "\u0435").replace("\u0401", "\u0435")
    collapsed = _NON_TOKEN_RE.sub(" ", lowered)
    return " ".join(collapsed.split())


def _prefix_score(query: str, candidate: str) -> float:
    shorter, longer = (query, candidate) if len(query) <= len(candidate) else (candidate, query)
    if len(shorter) < _MIN_TOKEN_LENGTH or not longer.startswith(shorter):
        return 0.0
    return 0.82 + 0.18 * (len(shorter) / len(longer))


def _score_texts(query: str, candidate: str) -> float:
    if not query or not candidate:
        return 0.0
    if query == candidate:
        return 1.0

    prefix = _prefix_score(query, candidate)
    containment = _containment_score(query, candidate)
    token_score = _token_score(query, candidate)
    typo = _similar_typo(query, candidate)
    return max(prefix, containment, token_score, typo)


def _similar_typo(left: str, right: str) -> float:
    if min(len(left), len(right)) < _MIN_TOKEN_LENGTH:
        return 0.0
    if min(len(left), len(right)) / max(len(left), len(right)) < _TYPO_MIN_LENGTH_RATIO:
        return 0.0
    ratio = SequenceMatcher(None, left, right).ratio()
    return ratio if ratio >= _TYPO_MIN_RATIO else 0.0


def _stem_score(left: str, right: str) -> float:
    """Score shared leading stem for Russian/English morphological endings."""
    if min(len(left), len(right)) < _STEM_MIN_SHARED:
        return 0.0
    shared = 0
    for a, b in zip(left, right, strict=False):
        if a != b:
            break
        shared += 1
    if shared < _STEM_MIN_SHARED:
        return 0.0
    shorter = min(len(left), len(right))
    if shared / shorter < _STEM_MIN_RATIO:
        return 0.0
    return 0.74 + 0.2 * (shared / max(len(left), len(right)))


def _token_pair_score(left: str, right: str) -> float:
    if left == right:
        return 1.0
    shorter, longer = (left, right) if len(left) <= len(right) else (right, left)
    if longer.startswith(shorter) and len(shorter) / len(longer) >= _PREFIX_MIN_RATIO:
        return 0.9
    return max(_similar_typo(left, right), _stem_score(left, right))


def _token_score(query: str, candidate: str) -> float:
    query_tokens = [token for token in _TOKEN_RE.findall(query) if len(token) >= _MIN_TOKEN_LENGTH]
    candidate_tokens = [token for token in _TOKEN_RE.findall(candidate) if len(token) >= _MIN_TOKEN_LENGTH]
    if not query_tokens or not candidate_tokens:
        return 0.0

    best_per_query: list[float] = []
    for q_token in query_tokens:
        best = 0.0
        for c_token in candidate_tokens:
            best = max(best, _token_pair_score(q_token, c_token))
        best_per_query.append(best)

    strongest = max(best_per_query)
    if strongest <= 0.0:
        return 0.0

    # Do not dilute a clear store/item hit with unmatched filler words in a long
    # description (e.g. "Purchase at Lenta today" vs history "Lenta").
    if strongest >= 1.0:
        extras = sum(1 for score in best_per_query if score >= _TYPO_MIN_RATIO) - 1
        return min(1.0, _EXACT_TOKEN_FLOOR + 0.03 * max(extras, 0))
    if strongest >= _STRONG_TOKEN_FLOOR:
        return strongest

    matched = sum(best_per_query)
    coverage = matched / len(query_tokens)
    candidate_coverage = matched / len(candidate_tokens)
    coverage = max(coverage, candidate_coverage)
    if coverage <= 0.0:
        return 0.0
    return 0.5 + 0.45 * coverage
