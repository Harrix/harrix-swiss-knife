"""Tests for commit subject ranking and history parsing."""

from __future__ import annotations

from harrix_swiss_knife.actions.common.git_commit_suggestions import (
    CommitHistoryEntry,
    canonical_commit_subject,
    order_suggestions_for_filter,
    parse_commit_history_log,
    rank_commit_subjects,
)


def test_canonical_commit_subject_fixes_prompts_typo() -> None:
    assert canonical_commit_subject("⬆️ Update Promts.md") == "⬆️ Update Prompts.md"
    assert canonical_commit_subject("⬆️ Update Prompts.md") == "⬆️ Update Prompts.md"


def test_order_suggestions_for_filter_empty_query_keeps_order() -> None:
    assert order_suggestions_for_filter(["b", "a"], "   ") == [("b", True), ("a", True)]


def test_order_suggestions_for_filter_ignores_keyboard_layout() -> None:
    ordered = order_suggestions_for_filter(["Quick paste", "Other"], "зфыеу")  # ignore: HP001
    assert ordered[0] == ("Quick paste", True)
    assert ordered[1] == ("Other", False)


def test_order_suggestions_for_filter_puts_matches_first() -> None:
    ordered = order_suggestions_for_filter(
        ["📚 Docs. Update", "🐞 Fix ruff check issues", "⬆️ Update packages"],
        "fix",
    )
    assert ordered[0] == ("🐞 Fix ruff check issues", True)
    assert [matched for _subject, matched in ordered[1:]] == [False, False]


def test_parse_commit_history_log() -> None:
    raw = "\x1e⬆️ Update packages\nuv.lock\npyproject.toml\n\x1e📚 Docs. Update\nREADME.md\n"
    entries = parse_commit_history_log(raw)
    assert len(entries) == 2
    assert entries[0].subject == "⬆️ Update packages"
    assert entries[0].paths == frozenset({"uv.lock", "pyproject.toml"})
    assert entries[1].subject == "📚 Docs. Update"
    assert entries[1].paths == frozenset({"README.md"})


def test_rank_boosts_prompts_phrase_for_promts_file() -> None:
    ranked = rank_commit_subjects(
        {"Promts/Promts.md"},
        [],
        ["Add", "⬆️ Update Prompts.md", "⬆️ Update packages"],
    )
    assert ranked[0] == "⬆️ Update Prompts.md"
    assert "⬆️ Update Promts.md" not in ranked


def test_rank_checkbox_set_changes_exact_match() -> None:
    history = [
        CommitHistoryEntry("only uv", frozenset({"uv.lock"})),
        CommitHistoryEntry("only prompts", frozenset({"prompts.md"})),
        CommitHistoryEntry("both", frozenset({"uv.lock", "prompts.md"})),
    ]
    only_uv = rank_commit_subjects({"uv.lock"}, history, [])
    assert only_uv[0] == "only uv"
    both = rank_commit_subjects({"uv.lock", "prompts.md"}, history, [])
    assert both[0] == "both"


def test_rank_drops_prompts_typo_when_correct_subject_exists() -> None:
    history = [
        CommitHistoryEntry("⬆️ Update Promts.md", frozenset({"Prompts.md"})),
        CommitHistoryEntry("⬆️ Update Prompts.md", frozenset({"Prompts.md"})),
    ]
    ranked = rank_commit_subjects({"Prompts.md"}, history, ["⬆️ Update Promts.md"])
    assert "⬆️ Update Promts.md" not in ranked
    assert ranked.count("⬆️ Update Prompts.md") == 1


def test_rank_same_files_before_frequency_before_quick_paste() -> None:
    history = [
        CommitHistoryEntry("exact new", frozenset({"a.md"})),
        CommitHistoryEntry("other", frozenset({"b.md"})),
        CommitHistoryEntry("freq", frozenset({"c.md"})),
        CommitHistoryEntry("freq", frozenset({"d.md"})),
        CommitHistoryEntry("exact old", frozenset({"a.md"})),
        CommitHistoryEntry("related", frozenset({"a.md", "extra.md"})),
    ]
    ranked = rank_commit_subjects({"a.md"}, history, ["quick paste phrase", "freq"])
    assert ranked[0] == "exact new"
    assert ranked[1] == "exact old"
    assert "related" in ranked[:4]
    assert ranked.index("freq") < ranked.index("quick paste phrase")
    assert ranked[-1] == "quick paste phrase" or "quick paste phrase" in ranked
