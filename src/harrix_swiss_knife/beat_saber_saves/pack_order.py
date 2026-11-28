"""In-game Beat Saber music-pack order for the Albums grid."""

from __future__ import annotations

# Song-select pack ribbon: OST volumes first (as in Beat Saber), then Extras-like
# leftovers, then paid music packs by first in-game release date.
BEAT_SABER_PACK_ORDER: tuple[str, ...] = (
    "Original Soundtrack 1",
    "Original Soundtrack 2",
    "Original Soundtrack 3",
    "Original Soundtrack 4",
    "Original Soundtrack 5",
    "Original Soundtrack 6",
    "Original Soundtrack 7",
    "Original Soundtrack 8",
    "Original Soundtrack 9",
    "Official (from saves)",
    "Camellia",
    "Monstercat vol. 1",
    "Imagine Dragons",
    "Panic! At The Disco",
    "Rocket League x Monstercat",
    "Green Day",
    "Timbaland",
    "Linkin Park",
    "BTS",
    "Interscope Mixtape",
    "Skrillex",
    "Billie Eilish",
    "Lady Gaga",
    "Fall Out Boy",
    "Electronic Mixtape",
    "Lizzo",
    "Rock Mixtape",
    "Queen",
    "The Weeknd",
    "Linkin Park x Mike Shinoda",
    "The Rolling Stones",
    "Daft Punk",
    "Hip Hop Mixtape",
    "Britney Spears",
    "Monstercat Mixtape 2",
    "Metallica",
    "Coldplay",
    "The Prodigy",
    "Hip Hop Mixtape 2",
)

_PACK_INDEX = {name: index for index, name in enumerate(BEAT_SABER_PACK_ORDER)}


def pack_sort_key(pack: str) -> tuple[int, str]:
    """Return a sort key matching Beat Saber's music-pack ribbon order."""
    index = _PACK_INDEX.get(pack)
    if index is None:
        return (len(BEAT_SABER_PACK_ORDER), pack.casefold())
    return (index, "")
