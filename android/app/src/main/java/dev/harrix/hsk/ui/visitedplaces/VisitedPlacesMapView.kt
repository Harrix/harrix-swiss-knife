package dev.harrix.hsk.ui.visitedplaces

import android.graphics.Color
import android.graphics.RectF
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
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
import org.maplibre.android.maps.MapView
import org.maplibre.android.maps.Style
import org.maplibre.android.style.layers.CircleLayer
import org.maplibre.android.style.layers.PropertyFactory.circleColor
import org.maplibre.android.style.layers.PropertyFactory.circleOpacity
import org.maplibre.android.style.layers.PropertyFactory.circleRadius
import org.maplibre.android.style.layers.PropertyFactory.circleStrokeColor
import org.maplibre.android.style.layers.PropertyFactory.circleStrokeWidth
import org.maplibre.android.style.sources.GeoJsonSource
import org.maplibre.geojson.Feature
import org.maplibre.geojson.FeatureCollection
import org.maplibre.geojson.Point

@Composable
fun VisitedPlacesMapView(
    cells: List<VisitedCell>,
    cameraLat: Double?,
    cameraLng: Double?,
    pickMode: Boolean,
    onMapClick: (lat: Double, lng: Double) -> Unit,
    onPhotoCellClick: (cellId: String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    remember(Unit) {
        MapLibre.getInstance(context.applicationContext)
        true
    }
    val mapView = remember { MapView(context) }
    var styleReady by remember { mutableStateOf(false) }
    var cameraApplied by remember { mutableStateOf(false) }
    val pickModeState = rememberUpdatedState(pickMode)
    val onMapClickState = rememberUpdatedState(onMapClick)
    val onPhotoCellClickState = rememberUpdatedState(onPhotoCellClick)

    DisposableEffect(mapView) {
        mapView.onCreate(null)
        mapView.onStart()
        mapView.onResume()
        mapView.getMapAsync { map ->
            map.uiSettings.isAttributionEnabled = true
            map.setStyle(Style.Builder().fromUri("asset://visited_places_osm_style.json")) { style ->
                VisitSource.entries.forEach { source ->
                    ensureSourceAndLayer(style, source)
                }
                styleReady = true
                applyAllCells(style, cells)
            }
            map.addOnMapClickListener { latLng ->
                if (pickModeState.value) {
                    onMapClickState.value(latLng.latitude, latLng.longitude)
                    return@addOnMapClickListener true
                }
                val screen = map.projection.toScreenLocation(latLng)
                val hitBox =
                    RectF(
                        screen.x - PHOTO_HIT_PAD_PX,
                        screen.y - PHOTO_HIT_PAD_PX,
                        screen.x + PHOTO_HIT_PAD_PX,
                        screen.y + PHOTO_HIT_PAD_PX,
                    )
                val features =
                    map.queryRenderedFeatures(
                        hitBox,
                        layerId(VisitSource.Photos),
                    )
                val cellId =
                    features
                        .asSequence()
                        .mapNotNull { it.getStringProperty("cell_id") }
                        .firstOrNull { it.isNotBlank() }
                if (cellId != null) {
                    onPhotoCellClickState.value(cellId)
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

    LaunchedEffect(cells, styleReady) {
        if (!styleReady) {
            return@LaunchedEffect
        }
        mapView.getMapAsync { map ->
            map.style?.let { applyAllCells(it, cells) }
        }
    }

    LaunchedEffect(cameraLat, cameraLng, styleReady) {
        if (!shouldMoveCamera(styleReady, cameraLat, cameraLng, cameraApplied)) {
            return@LaunchedEffect
        }
        mapView.getMapAsync { map ->
            map.moveCamera(
                CameraUpdateFactory.newLatLngZoom(LatLng(cameraLat!!, cameraLng!!), 13.0),
            )
            cameraApplied = true
        }
    }

    AndroidView(
        factory = { mapView },
        modifier = modifier,
    )
}

private fun shouldMoveCamera(
    styleReady: Boolean,
    cameraLat: Double?,
    cameraLng: Double?,
    cameraApplied: Boolean,
): Boolean = styleReady && cameraLat != null && cameraLng != null && !cameraApplied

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
                // ~19 m cells: slightly smaller dots so dense neighborhoods do not look solid.
                circleRadius(5.5f),
                circleColor(colorFor(source)),
                circleOpacity(0.7f),
                circleStrokeWidth(0.8f),
                circleStrokeColor(Color.WHITE),
            ),
        )
    }
}

private fun applyAllCells(
    style: Style,
    cells: List<VisitedCell>,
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
}

private fun sourceId(source: VisitSource): String = "visited-${source.storageKey}"

private fun layerId(source: VisitSource): String = "visited-${source.storageKey}-circles"

private fun colorFor(source: VisitSource): Int = when (source) {
    VisitSource.Live -> Color.parseColor("#3A78BC")
    VisitSource.Photos -> Color.parseColor("#4CAF50")
    VisitSource.Google -> Color.parseColor("#CC584C")
}

private const val PHOTO_HIT_PAD_PX = 28f
