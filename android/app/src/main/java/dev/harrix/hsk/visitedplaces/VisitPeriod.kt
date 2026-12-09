package dev.harrix.hsk.visitedplaces

/**
 * Shared map date filter for Live trails and Photos.
 *
 * - [All]: overview — aggregated cells, no Live path line.
 * - [SingleDay]: Live shows that day's trail; Photos can filter to that day.
 * - [DateRange]: Live/Photos show aggregated cells only within the range (no path line).
 */
sealed class VisitPeriod {
    data object All : VisitPeriod()

    data class SingleDay(
        val dayStartMs: Long,
    ) : VisitPeriod() {
        val startMs: Long get() = VisitDay.startOfDay(dayStartMs)
        val endExclusiveMs: Long get() = VisitDay.endOfDay(startMs)
    }

    data class DateRange(
        val startMs: Long,
        val endExclusiveMs: Long,
    ) : VisitPeriod()

    /** Inclusive start / exclusive end, or `null` for [All]. */
    fun bounds(): Pair<Long, Long>? = when (this) {
        All -> null
        is SingleDay -> startMs to endExclusiveMs
        is DateRange -> startMs to endExclusiveMs
    }

    /** Live path polyline is only drawn for a single calendar day. */
    val showsLiveTrail: Boolean
        get() = this is SingleDay

    companion object {
        fun day(dayMs: Long): SingleDay = SingleDay(VisitDay.startOfDay(dayMs))

        fun range(
            startMs: Long,
            endMsInclusive: Long,
        ): DateRange {
            val start = VisitDay.startOfDay(startMs)
            val endExclusive = VisitDay.endOfDay(VisitDay.startOfDay(endMsInclusive))
            return if (endExclusive <= start) {
                DateRange(start, VisitDay.endOfDay(start))
            } else {
                DateRange(start, endExclusive)
            }
        }

        /**
         * Material calendar selection: one day keeps the Live trail; two different days
         * become an aggregated range.
         */
        fun fromPickerSelection(
            startLocalMs: Long,
            endLocalMs: Long?,
        ): VisitPeriod {
            val start = VisitDay.startOfDay(startLocalMs)
            if (endLocalMs == null || VisitDay.startOfDay(endLocalMs) == start) {
                return day(start)
            }
            return range(start, endLocalMs)
        }
    }
}

/** How the Photos layer uses [VisitPeriod]. */
enum class PhotosPeriodMode {
    /** Always show all photo cells, grouped by geohash. */
    AllGrouped,

    /** When a period is selected, show only photo cells with hits in that period. */
    FilteredByPeriod,
}
