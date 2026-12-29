---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `pack_order.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `is_hidden_pack`](#-function-is_hidden_pack)
- [🔧 Function `pack_sort_key`](#-function-pack_sort_key)

</details>

## 🔧 Function `is_hidden_pack`

```python
def is_hidden_pack(pack: str) -> bool
```

Return `True` for catch-all packs that should not appear in Albums.

<details>
<summary>Code:</summary>

```python
def is_hidden_pack(pack: str) -> bool:
    return pack.strip() in _HIDDEN_PACKS
```

</details>

## 🔧 Function `pack_sort_key`

```python
def pack_sort_key(pack: str) -> tuple[int, str]
```

Return a sort key matching Beat Saber's music-pack ribbon order.

<details>
<summary>Code:</summary>

```python
def pack_sort_key(pack: str) -> tuple[int, str]:
    name = pack.strip()
    if name == UNASSIGNED_SONGS_PACK:
        return (len(BEAT_SABER_PACK_ORDER) + 1, "")
    index = _PACK_INDEX.get(name)
    if index is None:
        return (len(BEAT_SABER_PACK_ORDER), name.casefold())
    return (index, "")
```

</details>
