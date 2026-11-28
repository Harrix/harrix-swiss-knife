---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `pack_order.py`

## 🔧 Function `pack_sort_key`

```python
def pack_sort_key(pack: str) -> tuple[int, str]
```

Return a sort key matching Beat Saber's music-pack ribbon order.

<details>
<summary>Code:</summary>

```python
def pack_sort_key(pack: str) -> tuple[int, str]:
    index = _PACK_INDEX.get(pack)
    if index is None:
        return (len(BEAT_SABER_PACK_ORDER), pack.casefold())
    return (index, "")
```

</details>
