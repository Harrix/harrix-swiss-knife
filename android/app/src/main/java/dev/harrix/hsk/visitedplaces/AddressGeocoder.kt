package dev.harrix.hsk.visitedplaces

import android.content.Context
import android.location.Address
import android.location.Geocoder
import java.util.Locale

/** One forward-geocode hit suitable for moving the Visited Places map. */
data class AddressSearchResult(
    val latitude: Double,
    val longitude: Double,
    val label: String,
)

/** Forward geocoding via the platform [Geocoder]. */
object AddressGeocoder {
    private const val MaxResults = 5

    fun search(
        context: Context,
        query: String,
    ): List<AddressSearchResult> {
        val trimmed = query.trim()
        if (trimmed.isEmpty() || !Geocoder.isPresent()) {
            return emptyList()
        }
        return try {
            @Suppress("DEPRECATION")
            val geocoder = Geocoder(context.applicationContext, Locale.getDefault())

            @Suppress("DEPRECATION")
            val addresses = geocoder.getFromLocationName(trimmed, MaxResults).orEmpty()
            addresses.mapNotNull(::toResult)
        } catch (_: Exception) {
            emptyList()
        }
    }

    private fun toResult(address: Address): AddressSearchResult? {
        if (!address.hasLatitude() || !address.hasLongitude()) {
            return null
        }
        val label =
            (0..address.maxAddressLineIndex)
                .mapNotNull { index -> address.getAddressLine(index)?.takeIf { it.isNotBlank() } }
                .firstOrNull()
                ?: listOfNotNull(
                    address.featureName,
                    address.thoroughfare,
                    address.locality,
                    address.adminArea,
                    address.countryName,
                ).joinToString(", ")
                    .takeIf { it.isNotBlank() }
                ?: return null
        return AddressSearchResult(
            latitude = address.latitude,
            longitude = address.longitude,
            label = label,
        )
    }
}
