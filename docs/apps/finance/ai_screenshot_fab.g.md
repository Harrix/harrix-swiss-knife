---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `ai_screenshot_fab.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `FinanceAiScreenshotFab`](#%EF%B8%8F-class-financeaiscreenshotfab)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `hide_for_finance`](#%EF%B8%8F-method-hide_for_finance)
  - [⚙️ Method `show_for_finance`](#%EF%B8%8F-method-show_for_finance)

</details>

## 🏛️ Class `FinanceAiScreenshotFab`

```python
class FinanceAiScreenshotFab(AiScreenshotFab)
```

Finance tracker floating camera control.

<details>
<summary>Code:</summary>

```python
class FinanceAiScreenshotFab(AiScreenshotFab):

    def __init__(
        self,
        on_click: Callable[[], None],
        *,
        on_enabled_changed: Callable[..., None] | None = None,
    ) -> None:
        """Create the floating button; call `show_for_finance` when Finance opens."""
        super().__init__(
            on_click,
            app_key="finance",
            caption="Finance",
            object_prefix="finance",
            settings=fab_settings,
            on_enabled_changed=on_enabled_changed,
        )

    def hide_for_finance(self) -> None:
        """Hide when Finance closes or the floating button is disabled."""
        self.hide_for_app()

    def show_for_finance(self) -> None:
        """Show and re-place the floating control when enabled."""
        self.show_for_app()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, on_click: Callable[[], None], *, on_enabled_changed: Callable[..., None] | None = None) -> None
```

Create the floating button; call [`show_for_finance`](#%EF%B8%8F-method-show_for_finance) when Finance opens.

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
            app_key="finance",
            caption="Finance",
            object_prefix="finance",
            settings=fab_settings,
            on_enabled_changed=on_enabled_changed,
        )
```

</details>

### ⚙️ Method `hide_for_finance`

```python
def hide_for_finance(self) -> None
```

Hide when Finance closes or the floating button is disabled.

<details>
<summary>Code:</summary>

```python
def hide_for_finance(self) -> None:
        self.hide_for_app()
```

</details>

### ⚙️ Method `show_for_finance`

```python
def show_for_finance(self) -> None
```

Show and re-place the floating control when enabled.

<details>
<summary>Code:</summary>

```python
def show_for_finance(self) -> None:
        self.show_for_app()
```

</details>
