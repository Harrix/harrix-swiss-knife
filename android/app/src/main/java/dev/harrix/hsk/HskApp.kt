package dev.harrix.hsk

import android.app.Application
import dev.harrix.hsk.ai.AiConfig
import dev.harrix.hsk.visitedplaces.VisitedPlacesTrackingBootstrap

class HskApp : Application() {
    override fun onCreate() {
        super.onCreate()
        AiConfig.attach(this)
        // Restore Live FGS after process death while the tracking toggle stays on.
        VisitedPlacesTrackingBootstrap.ensureRunning(this)
    }
}
