package dev.harrix.hsk.visitedplaces

import android.app.Application
import android.database.sqlite.SQLiteException
import dev.harrix.hsk.ui.visitedplaces.livePathFeatures
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.maplibre.geojson.LineString
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [28], manifest = Config.NONE, application = Application::class)
class LiveVisitHistoryTest {
    private val app: Application get() = RuntimeEnvironment.getApplication()
    private val database by lazy { VisitedPlacesDatabase(app) }
    private val map by lazy { VisitedPlacesMapQuery(database) }
    private val day = VisitPeriod.day(System.currentTimeMillis())
    private val a = Geohash.decodeCenter(Geohash.encode(55.0, 37.0))
    private val b = Geohash.decodeCenter(Geohash.encode(55.001, 37.001))

    @After
    fun closeDatabase() {
        database.close()
    }

    @Test
    fun dayPreservesReturnVisitsTieOrderAndGapsButRangeAndOverviewGroupByCell() {
        val start = day.startMs
        val aId = database.recordLiveHit(a.first, a.second, start - 1)
        // Insert out of order. Two hits have the same timestamp; id breaks their tie.
        val bId = database.recordLiveHit(b.first, b.second, start + 10)
        val returnLat = a.first + 0.000001
        database.recordLiveHit(returnLat, a.second, start + 10)
        database.recordLiveHit(a.first, a.second, start)
        val resumed = start + 11 * 60_000L
        database.recordLiveHit(a.first, a.second, resumed)
        database.recordLiveHit(b.first, b.second, resumed + 1)
        database.recordLiveHit(b.first, b.second, day.endExclusiveMs)
        database.insertLiveReject(b.first, b.second, 8f, resumed, "too_close")

        val points = cells(day)
        assertEquals(listOf(aId, bId, aId, aId, bId), points.map { it.cellId })
        assertEquals(listOf(start, start + 10, start + 10, resumed, resumed + 1), points.map { it.firstSeenMs })
        assertEquals(returnLat, points[2].lat, 0.0)
        val segments = livePathFeatures(points).map { (it.geometry() as LineString).coordinates().map { p -> p.latitude() } }
        assertEquals(listOf(listOf(a.first, b.first, returnLat), listOf(a.first, b.first)), segments)
        assertEquals(listOf(resumed, start + 10, start), map.liveHits(aId, day).map { it.timeMs })
        val rangeCounts = cells(VisitPeriod.DateRange(start, day.endExclusiveMs)).associate { it.cellId to it.visitCount }
        assertEquals(mapOf(aId to 3, bId to 2), rangeCounts)
        assertEquals(mapOf(aId to 4, bId to 3), cells(VisitPeriod.All).associate { it.cellId to it.visitCount })
        assertEquals(LiveSampleStats(5, 1, mapOf("too_close" to 1), 4), database.liveSampleStats(start, day.endExclusiveMs))
    }

    @Test
    fun legacyHitUsesCellCenterAfterUpgrade() {
        val cellId = database.upsertVisit(VisitSource.Live, a.first, a.second, day.startMs)
        database.writableDatabase.apply {
            execSQL("DROP TABLE live_hit")
            execSQL(
                """CREATE TABLE live_hit(id INTEGER PRIMARY KEY, cell_id TEXT NOT NULL,
                    time_ms INTEGER NOT NULL, manual INTEGER NOT NULL)""",
            )
            execSQL("INSERT INTO live_hit VALUES(1, ?, ?, 1)", arrayOf<Any>(cellId, day.startMs))
            version = 11
        }
        database.close()

        val point = cells(day).single()
        assertEquals(Triple(a.first, a.second, true), Triple(point.lat, point.lng, point.manual))
        val newLat = a.first + 0.000001
        database.recordLiveHit(newLat, a.second, day.startMs + 1)
        assertEquals(listOf(a.first, newLat), cells(day).map { it.lat })
        assertEquals(1, database.liveSampleStats().repeatCount)
    }

    @Test
    fun todayOverlayKeepsChronologicalHitsIndependentOfTheAllDatesFilter() {
        val start = day.startMs
        database.recordLiveHit(a.first, a.second, start - 1)
        database.recordLiveHit(a.first, a.second, start + 10)
        database.recordLiveHit(b.first, b.second, start + 20)
        val overview = cells(VisitPeriod.All)
        assertEquals(2, overview.size)
        val today = map.todayLiveCells(start + 30)
        assertEquals(listOf(start + 10, start + 20), today.map { it.firstSeenMs })
        assertEquals(listOf(start + 20), map.todayLiveHits(today[1].cellId, start + 30).map { it.timeMs })
    }

    @Test
    fun gpsCorrectionShiftsAutomaticFixesFromTheMarkedPoint() {
        val prefs = VisitedPlacesPreferences(app)
        val ingest = LiveVisitIngest(database, prefs)
        val markedLat = a.first + 0.001
        val markedLng = a.second + 0.001
        ingest.onLocation(markedLat, markedLng, 5f, day.startMs, manual = true, here = true)
        prefs.startGpsCorrection(markedLat, markedLng, a.first, a.second)
        val nextLat = a.first + 0.0003
        val nextLng = a.second + 0.0003
        assertTrue(ingest.onLocation(nextLat, nextLng, 10f, day.startMs + 20_000L))
        val hits = database.listLiveHits(Geohash.encode(markedLat, markedLng))
        assertEquals(true, hits.single().here)
        val shifted = prefs.corrected(nextLat, nextLng)
        val recorded = cells(day).last()
        assertEquals(shifted.first, recorded.lat, 1e-5)
        assertEquals(shifted.second, recorded.lng, 1e-5)
    }

    @Test
    fun standingJitterIsNotAcceptedOrPersistedAsReject() {
        val prefs = VisitedPlacesPreferences(app)
        val ingest = LiveVisitIngest(database, prefs)
        assertTrue(ingest.onLocation(a.first, a.second, 10f, day.startMs))
        assertEquals(false, ingest.onLocation(a.first, a.second + 0.00005, 10f, day.startMs + 5_000L))
        assertEquals(1, database.liveSampleStats(day.startMs, day.endExclusiveMs).acceptedCount)
        assertEquals(0, database.liveSampleStats(day.startMs, day.endExclusiveMs).rejectedCount)
        assertEquals("too_close", prefs.lastRejectReason)
    }

    @Test
    fun restorePromotesEveryEligibleHitOrRollsBackIncludingCoverageAndRejects() {
        val start = day.startMs
        val end = day.endExclusiveMs
        val ingest = LiveVisitIngest(database, VisitedPlacesPreferences(app))
        database.insertLiveReject(a.first, a.second, 5f, start, "too_close")
        database.insertLiveReject(a.first, a.second, 5f, start, "too_close")
        database.insertLiveReject(b.first, b.second, 5f, start + 1, "speed")
        database.insertLiveReject(b.first, b.second, 5f, start + 2, "stale")
        database.writableDatabase.execSQL(
            """CREATE TRIGGER fail_hit BEFORE INSERT ON live_hit WHEN NEW.time_ms > $start
               BEGIN SELECT RAISE(ABORT, 'write failed'); END""",
        )
        assertThrows(SQLiteException::class.java) { ingest.restoreRejectsInPeriod(start, end) }
        assertEquals(0, database.countBySource(VisitSource.Live))
        assertEquals(0, database.liveSampleStats().acceptedCount)
        assertEquals(4, database.liveSampleStats().rejectedCount)

        database.writableDatabase.execSQL("DROP TRIGGER fail_hit")
        assertEquals(3, ingest.restoreRejectsInPeriod(start, end))
        assertEquals(0, ingest.restoreRejectsInPeriod(start, end))
        assertEquals(LiveSampleStats(3, 1, mapOf("stale" to 1), 1), database.liveSampleStats(start, end))
        assertEquals(listOf(start, start, start + 1), cells(day).map { it.firstSeenMs })
    }

    private fun cells(period: VisitPeriod) = map.cells(true, false, false, period, PhotosPeriodMode.AllGrouped)
}
