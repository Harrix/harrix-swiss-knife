"""Filter proxy for the Sets-tab exercise list (`listView_exercises`)."""

from __future__ import annotations

from PySide6.QtCore import QModelIndex, QObject, QPersistentModelIndex, QSortFilterProxyModel, Qt

from harrix_swiss_knife.apps.common.delegates.name_local_list_delegate import NAME_LOCAL_ROLE
from harrix_swiss_knife.keyboard_layout_search import text_matches_autocomplete


class ExercisesListFilterProxy(QSortFilterProxyModel):
    """Show exercises whose English or local name matches the filter query."""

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
