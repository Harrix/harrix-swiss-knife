---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `capture_process.py`

## 🔧 Function `main`

```python
def main(argv: list[str] | None = None) -> int
```

Entry point for daemon (`--daemon`) and legacy one-shot capture modes.

<details>
<summary>Code:</summary>

```python
def main(argv: list[str] | None = None) -> int:
    args = sys.argv[1:] if argv is None else list(argv)
    if "--daemon" in args:
        return _run_daemon()
    return _run_oneshot()
```

</details>
