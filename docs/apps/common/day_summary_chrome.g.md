---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `day_summary_chrome.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `apply_commit_day_summary_card`](#-function-apply_commit_day_summary_card)
- [🔧 Function `apply_commit_day_summary_label`](#-function-apply_commit_day_summary_label)
- [🔧 Function `apply_day_summary_caption`](#-function-apply_day_summary_caption)
- [🔧 Function `apply_day_summary_value`](#-function-apply_day_summary_value)
- [🔧 Function `apply_expense_day_summary_card`](#-function-apply_expense_day_summary_card)
- [🔧 Function `apply_food_day_summary_card`](#-function-apply_food_day_summary_card)
- [🔧 Function `apply_food_day_summary_label`](#-function-apply_food_day_summary_label)
- [🔧 Function `apply_sets_day_summary_card`](#-function-apply_sets_day_summary_card)
- [🔧 Function `food_calorie_accent`](#-function-food_calorie_accent)
- [🔧 Function `format_commit_day_summary_html`](#-function-format_commit_day_summary_html)
- [🔧 Function `format_food_day_summary_html`](#-function-format_food_day_summary_html)

</details>

## 🔧 Function `apply_commit_day_summary_card`

```python
def apply_commit_day_summary_card(card: DaySummaryCard, total: int, public: int, private: int, *, today: bool, local: int = 0, other: int = 0) -> None
```

Fill a commit day-summary card with total and visibility breakdown.

<details>
<summary>Code:</summary>

```python
def apply_commit_day_summary_card(
    card: DaySummaryCard,
    total: int,
    public: int,
    private: int,
    *,
    today: bool,
    local: int = 0,
    other: int = 0,
) -> None:
    caption = "Today" if today else "Yesterday"
    detail_parts: list[str] = []
    if total > 0:
        detail_parts.extend([f"{public} public", f"{private} private"])
        if local:
            detail_parts.append(f"{local} local")
        if other:
            detail_parts.append(f"{other} other")
    card.set_summary(
        caption,
        str(total),
        detail=" · ".join(detail_parts),
        icon="git-commit-horizontal",
    )
```

</details>

## 🔧 Function `apply_commit_day_summary_label`

```python
def apply_commit_day_summary_label(label: QLabel, total: int, public: int, private: int, *, today: bool, local: int = 0, other: int = 0) -> None
```

Paint a large day total, then public and private counts on quieter lines.

<details>
<summary>Code:</summary>

```python
def apply_commit_day_summary_label(
    label: QLabel,
    total: int,
    public: int,
    private: int,
    *,
    today: bool,
    local: int = 0,
    other: int = 0,
) -> None:
    label.setTextFormat(Qt.TextFormat.RichText)
    label.setWordWrap(True)
    label.setAlignment(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignTop)
    label.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Preferred)
    apply_day_summary_value(label, today=today)
    label.setText(
        format_commit_day_summary_html(
            label,
            total,
            public,
            private,
            today=today,
            local=local,
            other=other,
        ),
    )
```

</details>

## 🔧 Function `apply_day_summary_caption`

```python
def apply_day_summary_caption(label: QLabel) -> None
```

Style a period caption (Today / Yesterday) smaller than the value.

<details>
<summary>Code:</summary>

```python
def apply_day_summary_caption(label: QLabel) -> None:
    label.setFont(fluent_font(_summary_base_font(label), _CAPTION_SCALE))
    label.setStyleSheet(muted_caption_qss())
    label.setAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)
    label.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Preferred)
```

</details>

## 🔧 Function `apply_day_summary_value`

```python
def apply_day_summary_value(label: QLabel, *, today: bool = True) -> None
```

Style a numeric day-summary value; today is the primary emphasis.

<details>
<summary>Code:</summary>

```python
def apply_day_summary_value(label: QLabel, *, today: bool = True) -> None:
    scale = _TODAY_VALUE_SCALE if today else _YESTERDAY_VALUE_SCALE
    label.setFont(fluent_font(_summary_base_font(label), scale, weight=QFont.Weight.DemiBold))
    palette = palette_for(label)
    color = css(mix(palette.window_bg, palette.text_primary))
    label.setStyleSheet(f"color: {color}; border: none; background: transparent;")
    label.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Preferred)
    metrics = label.fontMetrics()
    label.setMinimumHeight(max(label.minimumHeight(), metrics.height() + SPACE_XS))
```

</details>

## 🔧 Function `apply_expense_day_summary_card`

```python
def apply_expense_day_summary_card(card: DaySummaryCard, amount_text: str, *, today: bool) -> None
```

Fill an expense day-summary card.

<details>
<summary>Code:</summary>

```python
def apply_expense_day_summary_card(
    card: DaySummaryCard,
    amount_text: str,
    *,
    today: bool,
) -> None:
    card.set_summary(
        "Today" if today else "Yesterday",
        amount_text,
        icon="wallet" if today else "calendar-days",
    )
```

</details>

## 🔧 Function `apply_food_day_summary_card`

```python
def apply_food_day_summary_card(card: DaySummaryCard, calories: float, drinks_weight: int, *, today: bool, thresholds: CalorieThresholds | None = None) -> None
```

Fill a food day-summary card; optional kcal thresholds drive bar/accent.

<details>
<summary>Code:</summary>

```python
def apply_food_day_summary_card(
    card: DaySummaryCard,
    calories: float,
    drinks_weight: int,
    *,
    today: bool,
    thresholds: CalorieThresholds | None = None,
) -> None:
    drinks_liters = drinks_weight / 1000 if drinks_weight else 0.0
    progress: float | None = None
    accent = ""
    if thresholds is not None and thresholds.medium_high > 0:
        progress = min(100.0, max(0.0, (calories / thresholds.medium_high) * 100.0))
        accent = food_calorie_accent(calories, thresholds)
    card.set_summary(
        "Today" if today else "Yesterday",
        f"{calories:.1f} kcal",
        detail=f"{drinks_liters:.1f} L drinks",
        icon="flame" if today else "moon",
        progress=progress,
        accent=accent,
    )
```

</details>

## 🔧 Function `apply_food_day_summary_label`

```python
def apply_food_day_summary_label(label: QLabel, calories: float, drinks_weight: int, *, today: bool) -> None
```

Paint kcal (primary) and drink volume (secondary) with units bound to values.

<details>
<summary>Code:</summary>

```python
def apply_food_day_summary_label(
    label: QLabel,
    calories: float,
    drinks_weight: int,
    *,
    today: bool,
) -> None:
    label.setTextFormat(Qt.TextFormat.RichText)
    label.setWordWrap(True)
    label.setAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)
    label.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Preferred)
    # Font/min-height from the value role; HTML colors and sizes carry the hierarchy.
    apply_day_summary_value(label, today=today)
    label.setText(format_food_day_summary_html(label, calories, drinks_weight, today=today))
```

</details>

## 🔧 Function `apply_sets_day_summary_card`

```python
def apply_sets_day_summary_card(card: DaySummaryCard, count: int) -> None
```

Fill the fitness sets-today card.

<details>
<summary>Code:</summary>

```python
def apply_sets_day_summary_card(card: DaySummaryCard, count: int) -> None:
    card.set_summary("Sets today", str(count), icon="dumbbell")
```

</details>

## 🔧 Function `food_calorie_accent`

```python
def food_calorie_accent(calories: float, thresholds: CalorieThresholds) -> str
```

Return a solid accent for kcal vs configured bands (readable on white).

<details>
<summary>Code:</summary>

```python
def food_calorie_accent(calories: float, thresholds: CalorieThresholds) -> str:
    if calories <= 0:
        return ""
    if calories <= thresholds.low:
        return BUTTON_SUCCESS_BG
    if calories <= thresholds.medium_high:
        return SELECTION_BORDER
    return BUTTON_DANGER_BG
```

</details>

## 🔧 Function `format_commit_day_summary_html`

```python
def format_commit_day_summary_html(widget: QWidget, total: int, public: int, private: int, *, today: bool, local: int = 0, other: int = 0) -> str
```

Return rich text: large total, then public and private counts.

Local and other counts are extra lines when they are not zero, so the
total still adds up. A zero day is only the total.

<details>
<summary>Code:</summary>

```python
def format_commit_day_summary_html(
    widget: QWidget,
    total: int,
    public: int,
    private: int,
    *,
    today: bool,
    local: int = 0,
    other: int = 0,
) -> str:
    base = _summary_base_font(widget)
    value_font = fluent_font(
        base,
        _TODAY_VALUE_SCALE if today else _YESTERDAY_VALUE_SCALE,
        weight=QFont.Weight.DemiBold,
    )
    detail_font = fluent_font(
        base,
        _TODAY_SECONDARY_SCALE if today else _YESTERDAY_SECONDARY_SCALE,
        weight=QFont.Weight.DemiBold,
    )
    palette = palette_for(widget)
    primary = css(mix(palette.window_bg, palette.text_primary))
    secondary = css(mix(palette.window_bg, palette.text_secondary))
    lines = [_summary_html_line(str(total), value_font, primary, first=True)]
    if total <= 0:
        return "".join(lines)
    details = [f"{public}&nbsp;public", f"{private}&nbsp;private"]
    if local:
        details.append(f"{local}&nbsp;local")
    if other:
        details.append(f"{other}&nbsp;other")
    lines.extend(_summary_html_line(text, detail_font, secondary, first=False) for text in details)
    return "".join(lines)
```

</details>

## 🔧 Function `format_food_day_summary_html`

```python
def format_food_day_summary_html(widget: QWidget, calories: float, drinks_weight: int, *, today: bool) -> str
```

Return rich text: large kcal line, then drinks; nbsp keeps units with numbers.

<details>
<summary>Code:</summary>

```python
def format_food_day_summary_html(
    widget: QWidget,
    calories: float,
    drinks_weight: int,
    *,
    today: bool,
) -> str:
    drinks_liters = drinks_weight / 1000 if drinks_weight else 0.0
    base = _summary_base_font(widget)
    kcal_font = fluent_font(
        base,
        _TODAY_VALUE_SCALE if today else _YESTERDAY_VALUE_SCALE,
        weight=QFont.Weight.DemiBold,
    )
    drink_font = fluent_font(
        base,
        _TODAY_SECONDARY_SCALE if today else _YESTERDAY_SECONDARY_SCALE,
        weight=QFont.Weight.DemiBold,
    )
    palette = palette_for(widget)
    primary = css(mix(palette.window_bg, palette.text_primary))
    # Secondary line stays readable (not disabled); slightly quieter than kcal.
    secondary = css(mix(palette.window_bg, palette.text_secondary))
    kcal_text = f"{calories:.1f}&nbsp;kcal"
    drink_text = f"{drinks_liters:.1f}&nbsp;L"
    return (
        f'<div style="color:{primary}; font-size:{_font_size_css(kcal_font)}; '
        f'font-weight:600;">{kcal_text}</div>'
        f'<div style="color:{secondary}; font-size:{_font_size_css(drink_font)}; '
        f'font-weight:600; margin-top:2px;">{drink_text}</div>'
    )
```

</details>
