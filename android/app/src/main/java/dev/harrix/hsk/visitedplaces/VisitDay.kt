package dev.harrix.hsk.visitedplaces

import java.util.Calendar

/** Local-calendar day helpers for Live trail filtering. */
object VisitDay {
    fun startOfDay(timeMs: Long): Long {
        val calendar = Calendar.getInstance()
        calendar.timeInMillis = timeMs
        calendar.set(Calendar.HOUR_OF_DAY, 0)
        calendar.set(Calendar.MINUTE, 0)
        calendar.set(Calendar.SECOND, 0)
        calendar.set(Calendar.MILLISECOND, 0)
        return calendar.timeInMillis
    }

    /** Exclusive end of the local day that contains [dayStartMs]. */
    fun endOfDay(dayStartMs: Long): Long {
        val calendar = Calendar.getInstance()
        calendar.timeInMillis = startOfDay(dayStartMs)
        calendar.add(Calendar.DAY_OF_MONTH, 1)
        return calendar.timeInMillis
    }
}
