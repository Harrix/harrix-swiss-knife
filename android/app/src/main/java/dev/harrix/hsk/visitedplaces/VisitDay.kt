package dev.harrix.hsk.visitedplaces

import java.util.Calendar
import java.util.TimeZone

/** Local-calendar day helpers for Live trail and Photos filtering. */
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

    /**
     * Material3 [androidx.compose.material3.DatePicker] returns UTC midnight for the chosen
     * civil date. Convert that to the matching local-day start millis.
     */
    fun fromUtcPickerMillis(utcMidnightMs: Long): Long {
        val utc = Calendar.getInstance(TimeZone.getTimeZone("UTC"))
        utc.timeInMillis = utcMidnightMs
        val local = Calendar.getInstance()
        local.clear()
        local.set(
            utc.get(Calendar.YEAR),
            utc.get(Calendar.MONTH),
            utc.get(Calendar.DAY_OF_MONTH),
        )
        return local.timeInMillis
    }

    /** Convert a local-day start to UTC midnight for Material3 date pickers. */
    fun toUtcPickerMillis(localDayStartMs: Long): Long {
        val local = Calendar.getInstance()
        local.timeInMillis = startOfDay(localDayStartMs)
        val utc = Calendar.getInstance(TimeZone.getTimeZone("UTC"))
        utc.clear()
        utc.set(
            local.get(Calendar.YEAR),
            local.get(Calendar.MONTH),
            local.get(Calendar.DAY_OF_MONTH),
        )
        return utc.timeInMillis
    }
}
