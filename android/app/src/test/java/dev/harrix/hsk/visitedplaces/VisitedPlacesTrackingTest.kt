package dev.harrix.hsk.visitedplaces

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class VisitedPlacesTrackingTest {
    @Test
    fun whileInUsePermissionAllowsVisibleStartButNotBootRestore() {
        val access = TrackingAccess(precise = true, locationEnabled = true, background = false)
        assertTrue(access.allowsStart(fromBackground = false))
        assertFalse(access.allowsStart(fromBackground = true))
        assertTrue(access.copy(background = true).allowsStart(fromBackground = true))
    }

    @Test
    fun neitherBackgroundGrantNorVisibleActivityReplacesPreciseEnabledLocation() {
        val access = TrackingAccess(precise = true, locationEnabled = true, background = true)
        for (backgroundStart in listOf(false, true)) {
            assertFalse(access.copy(precise = false).allowsStart(backgroundStart))
            assertFalse(access.copy(locationEnabled = false).allowsStart(backgroundStart))
        }
    }

    @Test
    fun unconfirmedRegistrationTimesOutButSubscribedProviderCanWaitForFirstFix() {
        val pending = TrackingFixMonitor(startedMs = 100L)
        assertEquals(TrackingState.Starting, pending.state(101L))
        assertEquals(TrackingState.Unavailable, pending.state(100L + TrackingFixMonitor.START_TIMEOUT_MS))

        val subscribed = TrackingFixMonitor(startedMs = 100L)
        subscribed.registered = true
        assertEquals(TrackingState.WaitingForFix, subscribed.state(9_000_000L))
    }

    @Test
    fun freshSampleAndConfirmedRegistrationAreBothRequiredForRecording() {
        val monitor = TrackingFixMonitor(startedMs = 100L)
        assertTrue(monitor.noteFix(fixMs = 500L, nowMs = 501L))
        assertEquals(TrackingState.Starting, monitor.state(501L))
        monitor.registered = true
        assertEquals(TrackingState.Recording, monitor.state(501L))
        monitor.providerUnavailable()
        assertEquals(TrackingState.WaitingForFix, monitor.state(502L))
        assertTrue(monitor.noteFix(fixMs = 503L, nowMs = 503L))
        assertEquals(TrackingState.Recording, monitor.state(503L))
    }

    @Test
    fun silenceAndStaleOrInvalidCachedLocationsCannotClaimRecording() {
        val monitor = TrackingFixMonitor(startedMs = 100L)
        monitor.registered = true
        assertTrue(monitor.noteFix(fixMs = 200L, nowMs = 200L))
        val afterSleep = 3_600_200L
        assertEquals(TrackingState.WaitingForFix, monitor.state(afterSleep))
        assertFalse(monitor.noteFix(fixMs = 200L, nowMs = afterSleep))
        assertFalse(monitor.noteFix(fixMs = 0L, nowMs = afterSleep))
        assertFalse(monitor.noteFix(fixMs = afterSleep + 1L, nowMs = afterSleep))
        assertEquals(TrackingState.WaitingForFix, monitor.state(afterSleep))
        assertTrue(monitor.noteFix(fixMs = afterSleep, nowMs = afterSleep))
        assertEquals(TrackingState.Recording, monitor.state(afterSleep))
    }
}
