---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `image_place.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `build_image_place_prompt`](#-function-build_image_place_prompt)
- [🔧 Function `get_image_place_prompt_template`](#-function-get_image_place_prompt_template)

</details>

## 🔧 Function `build_image_place_prompt`

```python
def build_image_place_prompt(config: dict[str, Any], catalog: str) -> str
```

Build BotHub prompt for one Beat Saber leaderboard screenshot.

<details>
<summary>Code:</summary>

```python
def build_image_place_prompt(config: dict[str, Any], catalog: str) -> str:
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
```

</details>

## 🔧 Function `get_image_place_prompt_template`

```python
def get_image_place_prompt_template(config: dict[str, Any]) -> str | None
```

Return stripped `prompts.beat_saber_leaderboard_place` template, or `None` if missing.

<details>
<summary>Code:</summary>

```python
def get_image_place_prompt_template(config: dict[str, Any]) -> str | None:
    return get_prompt_template(config, PROMPT_KEY)
```

</details>
