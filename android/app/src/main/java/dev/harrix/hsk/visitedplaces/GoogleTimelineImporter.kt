package dev.harrix.hsk.visitedplaces

import org.json.JSONArray
import org.json.JSONObject
import java.io.BufferedReader
import java.io.InputStream
import java.io.InputStreamReader

/** Parses Google Timeline / Takeout location JSON into `source=google` cells. */
class GoogleTimelineImporter(
    private val database: VisitedPlacesDatabase,
) {
    data class Result(
        val accepted: Int,
        val skipped: Int,
        val format: String,
    )

    data class Point(
        val latitude: Double,
        val longitude: Double,
        val timeMs: Long,
    )

    data class ParsedPoints(
        val points: List<Point>,
        val format: String,
    )

    fun importStream(
        input: InputStream,
        filesNote: String?,
    ): Result {
        val text =
            BufferedReader(InputStreamReader(input, Charsets.UTF_8)).use { it.readText() }
        val points = parsePoints(text)
        val runId = database.beginImportRun(VisitSource.Google)
        var accepted = 0
        var skipped = 0
        var last: LocationSampleFilter.AcceptedFix? = null
        for (point in points.points.sortedBy { it.timeMs }) {
            val filter =
                LocationSampleFilter.evaluateGoogleImport(
                    latitude = point.latitude,
                    longitude = point.longitude,
                    timeMs = point.timeMs,
                    lastAccepted = last,
                )
            if (filter is LocationFilterResult.Reject) {
                skipped++
                continue
            }
            val cellId =
                database.upsertVisit(
                    source = VisitSource.Google,
                    latitude = point.latitude,
                    longitude = point.longitude,
                    timeMs = point.timeMs,
                    visitIncrement = 1,
                )
            last =
                LocationSampleFilter.AcceptedFix(
                    latitude = point.latitude,
                    longitude = point.longitude,
                    timeMs = point.timeMs,
                    cellId = cellId,
                )
            accepted++
        }
        database.finishImportRun(runId, accepted, skipped, filesNote)
        return Result(accepted = accepted, skipped = skipped, format = points.format)
    }

    companion object {
        fun parsePoints(text: String): ParsedPoints {
            val trimmed = text.trim()
            if (trimmed.isEmpty()) {
                return ParsedPoints(emptyList(), "empty")
            }
            return when {
                trimmed.startsWith("[") -> parseSemanticArray(JSONArray(trimmed))

                else -> {
                    val root = JSONObject(trimmed)
                    when {
                        root.has("locations") -> parseRecords(root)
                        root.has("timelineObjects") -> parseTimelineObjects(root)
                        root.has("rawSignals") -> parseRawSignals(root)
                        else -> parseSemanticObject(root)
                    }
                }
            }
        }

        private fun parseRecords(root: JSONObject): ParsedPoints {
            val locations = root.optJSONArray("locations") ?: JSONArray()
            val out = mutableListOf<Point>()
            for (i in 0 until locations.length()) {
                val item = locations.optJSONObject(i) ?: continue
                parseE7Point(
                    latE7 = item.optLong("latitudeE7", Long.MIN_VALUE),
                    lngE7 = item.optLong("longitudeE7", Long.MIN_VALUE),
                    timeMs =
                    parseTime(item.optString("timestamp"), item.optString("timestampMs")),
                )?.let { out += it }
            }
            return ParsedPoints(out, "records")
        }

        private fun parseE7Point(
            latE7: Long,
            lngE7: Long,
            timeMs: Long?,
        ): Point? {
            if (latE7 == Long.MIN_VALUE || lngE7 == Long.MIN_VALUE || timeMs == null) {
                return null
            }
            if (latE7 == 0L && lngE7 == 0L) {
                return null
            }
            return Point(latE7 / 1e7, lngE7 / 1e7, timeMs)
        }

        private fun parseTimelineObjects(root: JSONObject): ParsedPoints {
            val objects = root.optJSONArray("timelineObjects") ?: JSONArray()
            val out = mutableListOf<Point>()
            for (i in 0 until objects.length()) {
                val obj = objects.optJSONObject(i) ?: continue
                val place = obj.optJSONObject("placeVisit")
                if (place != null) {
                    extractPlaceVisit(place)?.let { out += it }
                }
                val activity = obj.optJSONObject("activitySegment")
                if (activity != null) {
                    out += extractActivityPoints(activity)
                }
            }
            return ParsedPoints(out, "timelineObjects")
        }

        private fun parseRawSignals(root: JSONObject): ParsedPoints {
            val signals = root.optJSONArray("rawSignals") ?: JSONArray()
            val out = mutableListOf<Point>()
            for (i in 0 until signals.length()) {
                val signal = signals.optJSONObject(i) ?: continue
                parseRawSignalPoint(signal)?.let { out += it }
            }
            return ParsedPoints(out, "rawSignals")
        }

        private fun parseRawSignalPoint(signal: JSONObject): Point? {
            val position = signal.optJSONObject("position") ?: return null
            val point =
                position.optJSONObject("LatLng")
                    ?: position.optJSONObject("point")
                    ?: position
            val timeMs =
                parseTime(signal.optString("timestamp"), position.optString("timestamp"))
                    ?: return null
            val lat = point.optDouble("lat", Double.NaN)
            val lng = point.optDouble("lng", Double.NaN)
            if (!lat.isNaN() && !lng.isNaN()) {
                return Point(lat, lng, timeMs)
            }
            val latLng = parseLatLngString(point.optString("latLng")) ?: return null
            return Point(latLng.first, latLng.second, timeMs)
        }

        private fun parseSemanticArray(array: JSONArray): ParsedPoints {
            val out = mutableListOf<Point>()
            for (i in 0 until array.length()) {
                val obj = array.optJSONObject(i) ?: continue
                out += parseSemanticObject(obj).points
            }
            return ParsedPoints(out, "semanticArray")
        }

        private fun parseSemanticObject(root: JSONObject): ParsedPoints {
            val out = mutableListOf<Point>()
            root.optJSONArray("timelineObjects")?.let {
                return parseTimelineObjects(JSONObject().put("timelineObjects", it))
            }
            root.optJSONObject("placeVisit")?.let { extractPlaceVisit(it)?.let { p -> out += p } }
            root.optJSONObject("activitySegment")?.let { out += extractActivityPoints(it) }
            if (out.isEmpty() && root.has("locations")) {
                return parseRecords(root)
            }
            return ParsedPoints(out, "semantic")
        }

        private fun extractPlaceVisit(place: JSONObject): Point? {
            val location = place.optJSONObject("location") ?: return null
            val latE7 = location.optLong("latitudeE7", Long.MIN_VALUE)
            val lngE7 = location.optLong("longitudeE7", Long.MIN_VALUE)
            if (latE7 == Long.MIN_VALUE || lngE7 == Long.MIN_VALUE) {
                return null
            }
            val duration = place.optJSONObject("duration")
            val timeMs =
                parseTime(
                    duration?.optString("startTimestamp"),
                    duration?.optString("startTimestampMs"),
                ) ?: return null
            return Point(latE7 / 1e7, lngE7 / 1e7, timeMs)
        }

        private fun extractActivityPoints(activity: JSONObject): List<Point> {
            val out = mutableListOf<Point>()
            fun addWaypoint(obj: JSONObject?) {
                if (obj == null) {
                    return
                }
                val latE7 = obj.optLong("latitudeE7", Long.MIN_VALUE)
                val lngE7 = obj.optLong("longitudeE7", Long.MIN_VALUE)
                if (latE7 == Long.MIN_VALUE || lngE7 == Long.MIN_VALUE) {
                    return
                }
                val timeMs =
                    parseTime(obj.optString("timestamp"), obj.optString("timestampMs"))
                        ?: return
                out += Point(latE7 / 1e7, lngE7 / 1e7, timeMs)
            }
            addWaypoint(activity.optJSONObject("startLocation"))
            addWaypoint(activity.optJSONObject("endLocation"))
            val path = activity.optJSONObject("waypointPath")?.optJSONArray("waypoints")
            if (path != null) {
                for (i in 0 until path.length()) {
                    addWaypoint(path.optJSONObject(i))
                }
            }
            return out
        }

        private fun parseLatLngString(raw: String?): Pair<Double, Double>? {
            if (raw.isNullOrBlank()) {
                return null
            }
            val cleaned = raw.replace("°", " ").replace(",", " ").trim()
            val parts = cleaned.split(Regex("\\s+"))
            if (parts.size < 2) {
                return null
            }
            val lat = parts[0].toDoubleOrNull() ?: return null
            val lng = parts[1].toDoubleOrNull() ?: return null
            return lat to lng
        }

        private fun parseTime(
            isoOrEmpty: String?,
            millisOrEmpty: String?,
        ): Long? {
            val millis = millisOrEmpty?.trim().orEmpty()
            if (millis.isNotEmpty()) {
                millis.toLongOrNull()?.let { return it }
            }
            val iso = isoOrEmpty?.trim().orEmpty()
            if (iso.isEmpty()) {
                return null
            }
            iso.toLongOrNull()?.let { return it }
            return runCatching {
                java.time.Instant.parse(iso).toEpochMilli()
            }.getOrNull()
        }
    }
}
