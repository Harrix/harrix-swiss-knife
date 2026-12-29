package dev.harrix.hsk.visitedplaces

/** Builds the map cell list and period-scoped hit lists for Visited Places. */
class VisitedPlacesMapQuery(
    private val database: VisitedPlacesDatabase,
) {
    fun cells(
        layerLive: Boolean,
        layerPhotos: Boolean,
        layerGoogle: Boolean,
        period: VisitPeriod,
        photosMode: PhotosPeriodMode,
    ): List<VisitedCell> {
        val out = mutableListOf<VisitedCell>()
        if (layerLive) {
            out += liveCells(period)
        }
        if (layerPhotos) {
            out += photoCells(period, photosMode)
        }
        if (layerGoogle) {
            out += database.listCells(setOf(VisitSource.Google))
        }
        return out
    }

    /** Chronological Live hits for the local calendar day that contains [nowMs]. */
    fun todayLiveCells(nowMs: Long = System.currentTimeMillis()): List<VisitedCell> {
        val start = VisitDay.startOfDay(nowMs)
        return database.listLiveCellsForDay(start, VisitDay.endOfDay(start))
    }

    fun todayLiveHits(
        cellId: String,
        nowMs: Long = System.currentTimeMillis(),
    ): List<LiveHit> {
        val start = VisitDay.startOfDay(nowMs)
        return database.listLiveHitsInPeriod(cellId, start, VisitDay.endOfDay(start))
    }

    fun liveHits(
        cellId: String,
        period: VisitPeriod,
    ): List<LiveHit> {
        val bounds = period.bounds()
        return if (bounds == null) {
            database.listLiveHits(cellId)
        } else {
            database.listLiveHitsInPeriod(cellId, bounds.first, bounds.second)
        }
    }

    fun photoHits(
        cellId: String,
        period: VisitPeriod,
        photosMode: PhotosPeriodMode,
    ): List<PhotoHit> {
        val bounds = period.bounds()
        return if (photosMode == PhotosPeriodMode.FilteredByPeriod && bounds != null) {
            database.listPhotoHitsInPeriod(cellId, bounds.first, bounds.second)
        } else {
            database.listPhotoHits(cellId)
        }
    }

    private fun liveCells(period: VisitPeriod): List<VisitedCell> = when (period) {
        VisitPeriod.All -> database.listCells(setOf(VisitSource.Live))
        is VisitPeriod.SingleDay -> database.listLiveCellsForDay(period.startMs, period.endExclusiveMs)
        is VisitPeriod.DateRange -> database.listLiveCellsForPeriod(period.startMs, period.endExclusiveMs)
    }

    private fun photoCells(
        period: VisitPeriod,
        photosMode: PhotosPeriodMode,
    ): List<VisitedCell> {
        val bounds = period.bounds()
        return if (photosMode == PhotosPeriodMode.FilteredByPeriod && bounds != null) {
            database.listPhotoCellsForPeriod(bounds.first, bounds.second)
        } else {
            database.listCells(setOf(VisitSource.Photos))
        }
    }
}
