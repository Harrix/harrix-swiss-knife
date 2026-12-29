package dev.harrix.hsk.ui.visitedplaces

import android.graphics.Color
import android.graphics.RectF
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.viewinterop.AndroidView
import dev.harrix.hsk.visitedplaces.VisitSource
import dev.harrix.hsk.visitedplaces.VisitedCell
import org.maplibre.android.MapLibre
import org.maplibre.android.camera.CameraUpdateFactory
import org.maplibre.android.geometry.LatLng
import org.maplibre.android.geometry.LatLngBounds
import org.maplibre.android.maps.MapView
import org.maplibre.android.maps.Style
import org.maplibre.android.style.layers.CircleLayer
import org.maplibre.android.style.layers.LineLayer
import org.maplibre.android.style.layers.PropertyFactory.circleColor
import org.maplibre.android.style.layers.PropertyFactory.circleOpacity
import org.maplibre.android.style.layers.PropertyFactory.circleRadius
import org.maplibre.android.style.layers.PropertyFactory.lineColor
import org.maplibre.android.style.layers.PropertyFactory.lineOpacity
import org.maplibre.android.style.layers.PropertyFactory.lineWidth
import org.maplibre.android.style.sources.GeoJsonSource
import org.maplibre.geojson.Feature
import org.maplibre.geojson.FeatureCollection
import org.maplibre.geojson.LineString
import org.maplibre.geojson.Point

@Composable
fun VisitedPlacesMapView(
    cells: List<VisitedCell>,
    cameraLat: Double?,
    cameraLng: Double?,
    cameraMoveToken: Int,
    pickMode: Boolean,
    showLiveTrail: Boolean,
    onMapClick: (lat: Double, lng: Double) -> Unit,
    onCellClick: (cellId: String, source: VisitSource) -> Unit,
    modifier: Modifier = Modifier,
    fitBoundsToken: Int = 0,
) {
    val context = LocalContext.current
    remember(Unit) {
        MapLibre.getInstance(context.applicationContext)
        true
    }
    val mapView = remember { MapView(context) }
    var styleReady by remember { mutableStateOf(false) }
    var lastCameraToken by remember { mutableIntStateOf(-1) }
    var lastFitToken by remember { mutableIntStateOf(0) }
    val pickModeState = rememberUpdatedState(pickMode)
    val onMapClickState = rememberUpdatedState(onMapClick)
    val onCellClickState = rememberUpdatedState(onCellClick)

    DisposableEffect(mapView) {
        mapView.onCreate(null)
        mapView.onStart()
        mapView.onResume()
        mapView.getMapAsync { map ->
            map.uiSettings.isAttributionEnabled = true
            map.setStyle(Style.Builder().fromUri("asset://visited_places_osm_style.json")) { style ->
                CELL_LAYER_ORDER.forEach { source ->
                    ensureSourceAndLayer(style, source)
                }
                ensureLivePathLayer(style)
                styleReady = true
                applyAllCells(style, cells, showLiveTrail)
            }
            map.addOnMapClickListener { latLng ->
                if (pickModeState.value) {
                    onMapClickState.value(latLng.latitude, latLng.longitude)
                    return@addOnMapClickListener true
                }
                val screen = map.projection.toScreenLocation(latLng)
                val hitBox =
                    RectF(
                        screen.x - CELL_HIT_PAD_PX,
                        screen.y - CELL_HIT_PAD_PX,
                        screen.x + CELL_HIT_PAD_PX,
                        screen.y + CELL_HIT_PAD_PX,
                    )
                // Prefer the topmost marker: Live, then Photos, then Google.
                val hit =
                    CELL_HIT_PRIORITY
                        .asSequence()
                        .mapNotNull { source ->
                            val features =
                                map.queryRenderedFeatures(
                                    hitBox,
                                    layerId(source),
                                )
                            val cellId =
                                features
                                    .asSequence()
                                    .mapNotNull { it.getStringProperty("cell_id") }
                                    .firstOrNull { it.isNotBlank() }
                            if (cellId != null) source to cellId else null
                        }.firstOrNull()
                if (hit != null) {
                    onCellClickState.value(hit.second, hit.first)
                    true
                } else {
                    false
                }
            }
        }
        onDispose {
            mapView.onPause()
            mapView.onStop()
            mapView.onDestroy()
        }
    }

    LaunchedEffect(cells, showLiveTrail, styleReady) {
        if (!styleReady) {
            return@LaunchedEffect
        }
        mapView.getMapAsync { map ->
            map.style?.let { applyAllCells(it, cells, showLiveTrail) }
        }
    }

    LaunchedEffect(cameraLat, cameraLng, styleReady, cameraMoveToken) {
        if (!styleReady || cameraLat == null || cameraLng == null) {
            return@LaunchedEffect
        }
        if (cameraMoveToken == lastCameraToken) {
            return@LaunchedEffect
        }
        lastCameraToken = cameraMoveToken
        mapView.getMapAsync { map ->
            map.animateCamera(
                CameraUpdateFactory.newLatLngZoom(LatLng(cameraLat, cameraLng), 15.0),
            )
        }
    }

    LaunchedEffect(fitBoundsToken, cells, styleReady) {
        if (!styleReady || fitBoundsToken == 0 || fitBoundsToken == lastFitToken) {
            return@LaunchedEffect
        }
        lastFitToken = fitBoundsToken
        val live = cells.filter { it.source == VisitSource.Live }
        if (live.isEmpty()) {
            return@LaunchedEffect
        }
        mapView.getMapAsync { map ->
            if (live.size == 1) {
                map.animateCamera(
                    CameraUpdateFactory.newLatLngZoom(LatLng(live[0].lat, live[0].lng), 15.0),
                )
                return@getMapAsync
            }
            val bounds =
                LatLngBounds.Builder().apply {
                    live.forEach { include(LatLng(it.lat, it.lng)) }
                }.build()
            map.animateCamera(CameraUpdateFactory.newLatLngBounds(bounds, FIT_BOUNDS_PADDING_PX))
        }
    }

    AndroidView(
        factory = { mapView },
        modifier = modifier,
    )
}

private fun ensureSourceAndLayer(
    style: Style,
    source: VisitSource,
) {
    val sourceId = sourceId(source)
    val layerId = layerId(source)
    if (style.getSource(sourceId) == null) {
        style.addSource(
            GeoJsonSource(sourceId, FeatureCollection.fromFeatures(emptyArray())),
        )
    }
    if (style.getLayer(layerId) == null) {
        style.addLayer(
            CircleLayer(layerId, sourceId).withProperties(
                // ~geohash-9 cells: smaller dots so frequent walks in one place do not look solid.
                // No stroke: overlapping white outlines turn dense trails into a pale blot.
                circleRadius(4.0f),
                circleColor(colorFor(source)),
                circleOpacity(0.85f),
            ),
        )
    }
}

private fun ensureLivePathLayer(style: Style) {
    if (style.getSource(LIVE_PATH_SOURCE_ID) == null) {
        style.addSource(GeoJsonSource(LIVE_PATH_SOURCE_ID, FeatureCollection.fromFeatures(emptyArray())))
    }
    if (style.getLayer(LIVE_PATH_LAYER_ID) == null) {
        // Under Live circles so the trail reads as a walk, not on top of markers.
        val beforeId = layerId(VisitSource.Live)
        val lineLayer =
            LineLayer(LIVE_PATH_LAYER_ID, LIVE_PATH_SOURCE_ID).withProperties(
                lineColor(colorFor(VisitSource.Live)),
                lineWidth(3.0f),
                lineOpacity(0.55f),
            )
        if (style.getLayer(beforeId) != null) {
            style.addLayerBelow(lineLayer, beforeId)
        } else {
            style.addLayer(lineLayer)
        }
    }
}

private fun applyAllCells(
    style: Style,
    cells: List<VisitedCell>,
    showLiveTrail: Boolean,
) {
    VisitSource.entries.forEach { source ->
        val features =
            cells
                .filter { it.source == source }
                .map { cell ->
                    Feature.fromGeometry(Point.fromLngLat(cell.lng, cell.lat)).also { feature ->
                        feature.addStringProperty("cell_id", cell.cellId)
                        feature.addNumberProperty("count", cell.visitCount)
                    }
                }.toTypedArray()
        val geoSource = style.getSourceAs<GeoJsonSource>(sourceId(source))
        geoSource?.setGeoJson(FeatureCollection.fromFeatures(features))
    }
    applyLivePath(style, cells, showLiveTrail)
}

private fun applyLivePath(
    style: Style,
    cells: List<VisitedCell>,
    showLiveTrail: Boolean,
) {
    val features =
        if (showLiveTrail) {
            livePathFeatures(cells)
        } else {
            emptyArray()
        }
    style.getSourceAs<GeoJsonSource>(LIVE_PATH_SOURCE_ID)?.setGeoJson(
        FeatureCollection.fromFeatures(features),
    )
}

/** Day hits arrive in (time, id) order. Split on pauses, never on a return to a known cell. */
internal fun livePathFeatures(cells: List<VisitedCell>): Array<Feature> {
    val ordered = cells.filter { it.source == VisitSource.Live }
    if (ordered.size < 2) {
        return emptyArray()
    }
    val features = mutableListOf<Feature>()
    var segment = mutableListOf(Point.fromLngLat(ordered[0].lng, ordered[0].lat))
    for (index in 1 until ordered.size) {
        val previous = ordered[index - 1]
        val current = ordered[index]
        val gapMs = current.firstSeenMs - previous.firstSeenMs
        if (gapMs > LIVE_PATH_GAP_MS) {
            if (segment.size >= 2) {
                features += Feature.fromGeometry(LineString.fromLngLats(segment))
            }
            segment = mutableListOf(Point.fromLngLat(current.lng, current.lat))
        } else {
            segment += Point.fromLngLat(current.lng, current.lat)
        }
    }
    if (segment.size >= 2) {
        features += Feature.fromGeometry(LineString.fromLngLats(segment))
    }
    return features.toTypedArray()
}

private fun sourceId(source: VisitSource): String = "visited-${source.storageKey}"

private fun layerId(source: VisitSource): String = "visited-${source.storageKey}-circles"

private const val LIVE_PATH_SOURCE_ID = "visited-live-path"
private const val LIVE_PATH_LAYER_ID = "visited-live-path-line"
private const val LIVE_PATH_GAP_MS = 10 * 60_000L

private fun colorFor(source: VisitSource): Int = when (source) {
    VisitSource.Live -> Color.parseColor("#3A78BC")
    VisitSource.Photos -> Color.parseColor("#4CAF50")
    VisitSource.Google -> Color.parseColor("#CC584C")
}

private const val CELL_HIT_PAD_PX = 28f
private const val FIT_BOUNDS_PADDING_PX = 96

/** Bottom to top: Google, Photos, Live. */
private val CELL_LAYER_ORDER =
    listOf(
        VisitSource.Google,
        VisitSource.Photos,
        VisitSource.Live,
    )

private val CELL_HIT_PRIORITY =
    listOf(
        VisitSource.Live,
        VisitSource.Photos,
        VisitSource.Google,
    )
