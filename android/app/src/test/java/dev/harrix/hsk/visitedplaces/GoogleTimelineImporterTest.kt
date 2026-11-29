package dev.harrix.hsk.visitedplaces

import org.junit.Assert.assertEquals
import org.junit.Test

class GoogleTimelineImporterTest {
    @Test
    fun parse_recordsJson_extractsPoints() {
        val json =
            """
            {
              "locations": [
                {
                  "latitudeE7": 557558000,
                  "longitudeE7": 376173000,
                  "timestamp": "2024-01-01T12:00:00Z"
                },
                {
                  "latitudeE7": 0,
                  "longitudeE7": 0,
                  "timestamp": "2024-01-01T12:01:00Z"
                }
              ]
            }
            """.trimIndent()
        val parsed = GoogleTimelineImporter.parsePoints(json)
        assertEquals("records", parsed.format)
        assertEquals(1, parsed.points.size)
        assertEquals(55.7558, parsed.points[0].latitude, 0.0001)
    }

    @Test
    fun parse_timelineObjects_placeVisit() {
        val json =
            """
            {
              "timelineObjects": [
                {
                  "placeVisit": {
                    "location": {
                      "latitudeE7": 557558000,
                      "longitudeE7": 376173000
                    },
                    "duration": {
                      "startTimestamp": "2024-06-01T10:00:00Z"
                    }
                  }
                }
              ]
            }
            """.trimIndent()
        val parsed = GoogleTimelineImporter.parsePoints(json)
        assertEquals("timelineObjects", parsed.format)
        assertEquals(1, parsed.points.size)
    }
}
