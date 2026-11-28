"""Tests for finance category suggestion scoring."""

from harrix_swiss_knife.apps.finance.category_suggest import suggest_categories

# Cyrillic fixtures via escapes (Harrix HP001 / ruff RUF001).
_CAFE_RU = "\u043a\u0430\u0444\u0435"
_COFFEE_RU = "\u043a\u043e\u0444\u0435"
_FOOD_RU = "\u0435\u0434\u0430"
_TRANSPORT_RU = "\u0442\u0440\u0430\u043d\u0441\u043f\u043e\u0440\u0442"
_HEALTH_RU = "\u0437\u0434\u043e\u0440\u043e\u0432\u044c\u0435"
_HOUSEHOLD_RU = "\u0445\u043e\u0437\u0442\u043e\u0432\u0430\u0440\u044b"
_EDUCATION_RU = "\u043e\u0431\u0440\u0430\u0437\u043e\u0432\u0430\u043d\u0438\u0435"
_MAGNIT = "\u043c\u0430\u0433\u043d\u0438\u0442"
_TAXI = "\u0442\u0430\u043a\u0441\u0438"
_YANDEX = "\u044f\u043d\u0434\u0435\u043a\u0441"
_LENTA = "\u043b\u0435\u043d\u0442\u0430"
_LENTE = "\u043b\u0435\u043d\u0442\u0435"
_PURCHASE_AT = "\u043f\u043e\u043a\u0443\u043f\u043a\u0430 \u0432"
_TODAY = "\u0441\u0435\u0433\u043e\u0434\u043d\u044f"
_PYATEROCHKA = "\u043f\u044f\u0442\u0435\u0440\u043e\u0447\u043a\u0430"
_PYATYOCHKA = "\u043f\u044f\u0442\u0451\u0440\u043e\u0447\u043a\u0430"
_KVARTPLATA = "\u043a\u0432\u0430\u0440\u0442\u043f\u043b\u0430\u0442\u0430"
_KVARTPL = "\u043a\u0432\u0430\u0440\u0442\u043f\u043b"
_APTEKA = "\u0430\u043f\u0442\u0435\u043a\u0430"

_CATEGORIES = ["Cafe", "Food", "Transport", "Healthcare", "Household Goods", "Education"]
_ALIASES = {
    "Cafe": ["Cafe", _CAFE_RU],
    "Food": ["Food", _FOOD_RU],
    "Transport": ["Transport", _TRANSPORT_RU],
    "Healthcare": ["Healthcare", _HEALTH_RU],
    "Household Goods": ["Household Goods", _HOUSEHOLD_RU],
    "Education": ["Education", _EDUCATION_RU],
}


def test_does_not_match_infix_noise() -> None:
    assert suggest_categories("tea", [("steak dinner", "Food", 3)], _CATEGORIES) == []


def test_matches_history_inside_longer_phrase() -> None:
    history = [(_LENTA.capitalize(), "Food", 15)]
    phrase = f"{_PURCHASE_AT} {_LENTE.capitalize()} {_TODAY}"
    suggested = suggest_categories(phrase, history, _CATEGORIES, category_aliases=_ALIASES)
    assert suggested[0] == "Food"


def test_matches_partial_prefix_while_typing() -> None:
    history = [(_KVARTPLATA.capitalize(), "Household Goods", 8)]
    suggested = suggest_categories(_KVARTPL, history, _CATEGORIES, category_aliases=_ALIASES)
    assert suggested[0] == "Household Goods"


def test_matches_punctuated_brand_to_history() -> None:
    history = [(_TAXI.capitalize(), "Transport", 10)]
    suggested = suggest_categories(f"\u044f.{_TAXI}", history, _CATEGORIES, category_aliases=_ALIASES)
    assert suggested[0] == "Transport"


def test_matches_standard_item_with_extra_words() -> None:
    history = [(_TAXI.capitalize(), "Transport", 25)]
    suggested = suggest_categories(
        f"{_TAXI} {_YANDEX}",
        history,
        _CATEGORIES,
        category_aliases=_ALIASES,
    )
    assert suggested[0] == "Transport"


def test_matches_yo_and_ye_variants() -> None:
    history = [(_PYATEROCHKA.capitalize(), "Food", 12)]
    suggested = suggest_categories(_PYATYOCHKA.capitalize(), history, _CATEGORIES, category_aliases=_ALIASES)
    assert suggested[0] == "Food"


def test_prefers_frequent_history_over_rare_same_text() -> None:
    history: list[tuple[str, str, int]] = [
        (_MAGNIT.capitalize(), "Household Goods", 1),
        (_MAGNIT.capitalize(), "Food", 20),
    ]
    suggested = suggest_categories(_MAGNIT, history, _CATEGORIES, category_aliases=_ALIASES)
    assert suggested[0] == "Food"


def test_prefers_history_over_weak_alias_name() -> None:
    history = [(_APTEKA.capitalize(), "Healthcare", 18)]
    suggested = suggest_categories(
        f"{_APTEKA} 36.6",
        history,
        _CATEGORIES,
        category_aliases=_ALIASES,
    )
    assert suggested[0] == "Healthcare"


def test_short_query_returns_nothing() -> None:
    assert suggest_categories("ab", [("Taxi", "Transport", 5)], _CATEGORIES) == []


def test_suggests_category_from_close_local_typo() -> None:
    suggested = suggest_categories(_COFFEE_RU, [], _CATEGORIES, category_aliases=_ALIASES)
    assert "Cafe" in suggested


def test_suggests_category_from_local_name() -> None:
    assert suggest_categories(_CAFE_RU, [], _CATEGORIES, category_aliases=_ALIASES)[0] == "Cafe"
