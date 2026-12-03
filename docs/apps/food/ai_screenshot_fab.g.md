---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `ai_screenshot_fab.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `FoodAiScreenshotFab`](#%EF%B8%8F-class-foodaiscreenshotfab)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `hide_for_food`](#%EF%B8%8F-method-hide_for_food)
  - [⚙️ Method `show_for_food`](#%EF%B8%8F-method-show_for_food)

</details>

## 🏛️ Class `FoodAiScreenshotFab`

```python
class FoodAiScreenshotFab(AiScreenshotFab)
```

Food tracker floating camera control.

<details>
<summary>Code:</summary>

```python
class FoodAiScreenshotFab(AiScreenshotFab):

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
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, on_click: Callable[[], None], *, on_enabled_changed: Callable[..., None] | None = None) -> None
```

Create the floating button; call [`show_for_food`](#%EF%B8%8F-method-show_for_food) when the Food tab is open.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        on_click: Callable[[], None],
        *,
        on_enabled_changed: Callable[..., None] | None = None,
    ) -> None:
        super().__init__(
            on_click,
            app_key="food",
            caption="Food",
            object_prefix="food",
            settings=fab_settings,
            on_enabled_changed=on_enabled_changed,
        )
```

</details>

### ⚙️ Method `hide_for_food`

```python
def hide_for_food(self) -> None
```

Hide when Food closes, leaves the Food tab, or the floating button is disabled.

<details>
<summary>Code:</summary>

```python
def hide_for_food(self) -> None:
        self.hide_for_app()
```

</details>

### ⚙️ Method `show_for_food`

```python
def show_for_food(self) -> None
```

Show and re-place the floating control when enabled.

<details>
<summary>Code:</summary>

```python
def show_for_food(self) -> None:
        self.show_for_app()
```

</details>
