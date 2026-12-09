package dev.harrix.hsk.visitedplaces

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class VisitPeriodTest {
    @Test
    fun pickerKeepsSingleDayTrailWhenEndMissingOrSameCivilDay() {
        val day = VisitDay.startOfDay(1_700_000_000_000L)
        assertEquals(VisitPeriod.day(day), VisitPeriod.fromPickerSelection(day, null))
        assertEquals(VisitPeriod.day(day), VisitPeriod.fromPickerSelection(day, day + 3_600_000L))
        assertTrue(VisitPeriod.fromPickerSelection(day, null).showsLiveTrail)
    }

    @Test
    fun pickerUsesAggregatedRangeAcrossDifferentDays() {
        val start = VisitDay.startOfDay(1_700_000_000_000L)
        val next = VisitDay.endOfDay(start)
        val period = VisitPeriod.fromPickerSelection(start, next)
        assertEquals(VisitPeriod.range(start, next), period)
        assertTrue(period is VisitPeriod.DateRange)
        assertEquals(false, period.showsLiveTrail)
    }
}
