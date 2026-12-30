package dev.harrix.hsk.ui.visitedplaces

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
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
import org.maplibre.android.style.layers.Property
import org.maplibre.android.style.layers.PropertyFactory.circleColor
import org.maplibre.android.style.layers.PropertyFactory.circleOpacity
import org.maplibre.android.style.layers.PropertyFactory.circleRadius
import org.maplibre.android.style.layers.PropertyFactory.circleStrokeColor
import org.maplibre.android.style.layers.PropertyFactory.circleStrokeWidth
import org.maplibre.android.style.layers.PropertyFactory.iconAllowOverlap
import org.maplibre.android.style.layers.PropertyFactory.iconIgnorePlacement
import org.maplibre.android.style.layers.PropertyFactory.iconImage
import org.maplibre.android.style.layers.PropertyFactory.iconOpacity
import org.maplibre.android.style.layers.PropertyFactory.iconRotate
import org.maplibre.android.style.layers.PropertyFactory.iconRotationAlignment
import org.maplibre.android.style.layers.PropertyFactory.iconSize
import org.maplibre.android.style.layers.PropertyFactory.lineColor
import org.maplibre.android.style.layers.PropertyFactory.lineOpacity
import org.maplibre.android.style.layers.PropertyFactory.lineWidth
import org.maplibre.android.style.layers.SymbolLayer
import org.maplibre.android.style.sources.GeoJsonSource
import org.maplibre.geojson.Feature
import org.maplibre.geojson.FeatureCollection
import org.maplibre.geojson.LineString
import org.maplibre.geojson.Point

@Composable
fun VisitedPlacesMapView(
    cells: List<VisitedCell>,
    todayCells: List<VisitedCell>,
    cameraLat: Double?,
    cameraLng: Double?,
    cameraMoveToken: Int,
    pickMode: Boolean,
    showLiveTrail: Boolean,
    currentLat: Double?,
    currentLng: Double?,
    currentHeading: Float?,
    onMapClick: (lat: Double, lng: Double) -> Unit,
    onCellClick: (cellId: String, source: VisitSource, todayOverlay: Boolean) -> Unit,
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
                ensureTodayLayers(style)
                ensureCurrentLocationLayers(style)
                styleReady = true
                applyAllCells(style, cells, showLiveTrail)
                applyTodayCells(style, todayCells)
                applyCurrentLocation(style, currentLat, currentLng, currentHeading)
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
                val todayId =
                    map
                        .queryRenderedFeatures(hitBox, TODAY_LAYER_ID)
                        .asSequence()
                        .mapNotNull { it.getStringProperty("cell_id") }
                        .firstOrNull { it.isNotBlank() }
                if (todayId != null) {
                    onCellClickState.value(todayId, VisitSource.Live, true)
                    return@addOnMapClickListener true
                }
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
                    onCellClickState.value(hit.second, hit.first, false)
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

    LaunchedEffect(cells, todayCells, showLiveTrail, styleReady) {
        if (!styleReady) {
            return@LaunchedEffect
        }
        mapView.getMapAsync { map ->
            map.style?.let {
                applyAllCells(it, cells, showLiveTrail)
                applyTodayCells(it, todayCells)
            }
        }
    }

    LaunchedEffect(currentLat, currentLng, currentHeading, styleReady) {
        if (!styleReady) {
            return@LaunchedEffect
        }
        mapView.getMapAsync { map ->
            map.style?.let { applyCurrentLocation(it, currentLat, currentLng, currentHeading) }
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

private fun ensureTodayLayers(style: Style) {
    if (style.getSource(TODAY_SOURCE_ID) == null) {
        style.addSource(GeoJsonSource(TODAY_SOURCE_ID, FeatureCollection.fromFeatures(emptyArray())))
    }
    if (style.getSource(TODAY_PATH_SOURCE_ID) == null) {
        style.addSource(GeoJsonSource(TODAY_PATH_SOURCE_ID, FeatureCollection.fromFeatures(emptyArray())))
    }
    if (style.getLayer(TODAY_PATH_LAYER_ID) == null) {
        style.addLayer(
            LineLayer(TODAY_PATH_LAYER_ID, TODAY_PATH_SOURCE_ID).withProperties(
                lineColor(TODAY_COLOR),
                lineWidth(3.0f),
                lineOpacity(0.7f),
            ),
        )
    }
    if (style.getLayer(TODAY_LAYER_ID) == null) {
        style.addLayer(
            CircleLayer(TODAY_LAYER_ID, TODAY_SOURCE_ID).withProperties(
                circleRadius(5.0f),
                circleColor(TODAY_COLOR),
                circleOpacity(0.95f),
            ),
        )
    }
}

private fun applyTodayCells(
    style: Style,
    todayCells: List<VisitedCell>,
) {
    val features =
        todayCells
            .map { cell ->
                Feature.fromGeometry(Point.fromLngLat(cell.lng, cell.lat)).also { feature ->
                    feature.addStringProperty("cell_id", cell.cellId)
                    feature.addNumberProperty("count", cell.visitCount)
                }
            }.toTypedArray()
    style.getSourceAs<GeoJsonSource>(TODAY_SOURCE_ID)?.setGeoJson(
        FeatureCollection.fromFeatures(features),
    )
    style.getSourceAs<GeoJsonSource>(TODAY_PATH_SOURCE_ID)?.setGeoJson(
        FeatureCollection.fromFeatures(livePathFeatures(todayCells)),
    )
}

private fun ensureCurrentLocationLayers(style: Style) {
    if (style.getImage(HERE_HEADING_IMAGE_ID) == null) {
        style.addImage(HERE_HEADING_IMAGE_ID, headingArrowBitmap())
    }
    if (style.getSource(HERE_SOURCE_ID) == null) {
        style.addSource(GeoJsonSource(HERE_SOURCE_ID, FeatureCollection.fromFeatures(emptyArray())))
    }
    if (style.getLayer(HERE_CIRCLE_LAYER_ID) == null) {
        style.addLayer(
            CircleLayer(HERE_CIRCLE_LAYER_ID, HERE_SOURCE_ID).withProperties(
                circleRadius(7.0f),
                circleColor(Color.parseColor("#3A78BC")),
                circleOpacity(1.0f),
                circleStrokeWidth(2.0f),
                circleStrokeColor(Color.WHITE),
            ),
        )
    }
    if (style.getLayer(HERE_HEADING_LAYER_ID) == null) {
        style.addLayer(
            SymbolLayer(HERE_HEADING_LAYER_ID, HERE_SOURCE_ID).withProperties(
                iconImage(HERE_HEADING_IMAGE_ID),
                iconSize(0.7f),
                iconAllowOverlap(true),
                iconIgnorePlacement(true),
                iconRotationAlignment(Property.ICON_ROTATION_ALIGNMENT_MAP),
                iconRotate(0f),
                iconOpacity(0f),
            ),
        )
    }
}

private fun applyCurrentLocation(
    style: Style,
    latitude: Double?,
    longitude: Double?,
    heading: Float?,
) {
    val source = style.getSourceAs<GeoJsonSource>(HERE_SOURCE_ID) ?: return
    if (latitude == null || longitude == null) {
        source.setGeoJson(FeatureCollection.fromFeatures(emptyArray()))
        return
    }
    source.setGeoJson(Feature.fromGeometry(Point.fromLngLat(longitude, latitude)))
    val headingLayer = style.getLayer(HERE_HEADING_LAYER_ID) as? SymbolLayer ?: return
    if (heading == null) {
        headingLayer.setProperties(iconOpacity(0f), iconRotate(0f))
    } else {
        headingLayer.setProperties(iconOpacity(1f), iconRotate(heading))
    }
}

private fun headingArrowBitmap(): Bitmap {
    val size = 64
    val bitmap = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
    val canvas = Canvas(bitmap)
    val fill =
        Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = Color.parseColor("#3A78BC")
            style = Paint.Style.FILL
        }
    val stroke =
        Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = Color.WHITE
            style = Paint.Style.STROKE
            strokeWidth = 4f
            strokeJoin = Paint.Join.ROUND
        }
    val path =
        Path().apply {
            moveTo(32f, 6f)
            lineTo(54f, 52f)
            lineTo(32f, 40f)
            lineTo(10f, 52f)
            close()
        }
    canvas.drawPath(path, fill)
    canvas.drawPath(path, stroke)
    return bitmap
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
private const val TODAY_SOURCE_ID = "visited-today"
private const val TODAY_LAYER_ID = "visited-today-circles"
private const val TODAY_PATH_SOURCE_ID = "visited-today-path"
private const val TODAY_PATH_LAYER_ID = "visited-today-path-line"
private const val HERE_SOURCE_ID = "visited-here"
private const val HERE_CIRCLE_LAYER_ID = "visited-here-circle"
private const val HERE_HEADING_LAYER_ID = "visited-here-heading"
private const val HERE_HEADING_IMAGE_ID = "visited-here-arrow"

private fun colorFor(source: VisitSource): Int = when (source) {
    VisitSource.Live -> Color.parseColor("#3A78BC")
    VisitSource.Photos -> Color.parseColor("#4CAF50")
    VisitSource.Google -> Color.parseColor("#CC584C")
}

private val TODAY_COLOR: Int = Color.parseColor("#F59E0B")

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
