---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `exercises_list_filter.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `ExercisesListFilterProxy`](#%EF%B8%8F-class-exerciseslistfilterproxy)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `filterAcceptsRow`](#%EF%B8%8F-method-filteracceptsrow)
  - [⚙️ Method `set_query`](#%EF%B8%8F-method-set_query)

</details>

## 🏛️ Class `ExercisesListFilterProxy`

```python
class ExercisesListFilterProxy(QSortFilterProxyModel)
```

Show exercises whose English or local name matches the filter query.

<details>
<summary>Code:</summary>

```python
class ExercisesListFilterProxy(QSortFilterProxyModel):

    def __init__(self, parent: QObject | None = None) -> None:
        """Create an empty query proxy."""
        super().__init__(parent)
        self._query = ""
        self.setDynamicSortFilter(True)
        self.setFilterCaseSensitivity(Qt.CaseSensitivity.CaseInsensitive)

    def filterAcceptsRow(  # noqa: N802
        self,
        source_row: int,
        source_parent: QModelIndex | QPersistentModelIndex,
    ) -> bool:
        """Accept rows with no query, or when EN/local name matches autocomplete."""
        query = self._query
        if not query:
            return True
        model = self.sourceModel()
        if model is None:
            return False
        index = model.index(source_row, 0, source_parent)
        name = index.data(Qt.ItemDataRole.UserRole)
        name_text = str(name).strip() if name else str(index.data(Qt.ItemDataRole.DisplayRole) or "").strip()
        if name_text and text_matches_autocomplete(name_text, query):
            return True
        local = index.data(NAME_LOCAL_ROLE)
        local_text = str(local).strip() if local else ""
        return bool(local_text) and text_matches_autocomplete(local_text, query)

    def set_query(self, text: str) -> None:
        """Apply a new filter string and refresh visible rows."""
        query = text.strip()
        if query == self._query:
            return
        self._query = query
        self.beginFilterChange()
        self.endFilterChange()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QObject | None = None) -> None
```

Create an empty query proxy.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QObject | None = None) -> None:
        super().__init__(parent)
        self._query = ""
        self.setDynamicSortFilter(True)
        self.setFilterCaseSensitivity(Qt.CaseSensitivity.CaseInsensitive)
```

</details>

### ⚙️ Method `filterAcceptsRow`

```python
def filterAcceptsRow(self, source_row: int, source_parent: QModelIndex | QPersistentModelIndex) -> bool
```

Accept rows with no query, or when EN/local name matches autocomplete.

<details>
<summary>Code:</summary>

```python
def filterAcceptsRow(  # noqa: N802
        self,
        source_row: int,
        source_parent: QModelIndex | QPersistentModelIndex,
    ) -> bool:
        query = self._query
        if not query:
            return True
        model = self.sourceModel()
        if model is None:
            return False
        index = model.index(source_row, 0, source_parent)
        name = index.data(Qt.ItemDataRole.UserRole)
        name_text = str(name).strip() if name else str(index.data(Qt.ItemDataRole.DisplayRole) or "").strip()
        if name_text and text_matches_autocomplete(name_text, query):
            return True
        local = index.data(NAME_LOCAL_ROLE)
        local_text = str(local).strip() if local else ""
        return bool(local_text) and text_matches_autocomplete(local_text, query)
```

</details>

### ⚙️ Method `set_query`

```python
def set_query(self, text: str) -> None
```

Apply a new filter string and refresh visible rows.

<details>
<summary>Code:</summary>

```python
def set_query(self, text: str) -> None:
        query = text.strip()
        if query == self._query:
            return
        self._query = query
        self.beginFilterChange()
        self.endFilterChange()
```

</details>
