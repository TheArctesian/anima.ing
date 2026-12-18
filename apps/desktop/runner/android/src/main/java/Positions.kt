package ing.anima.runner

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.location.Location
import android.location.LocationListener
import android.location.LocationManager
import android.location.LocationRequest
import android.os.Build
import android.os.Bundle
import app.tauri.plugin.JSObject

class PositionService : Service(), LocationListener {
    companion object {
        private var active: PositionService? = null
        fun clear() { active = null }
        fun read(context: Context): JSObject? {
            val session = active ?: return null
            if (!allowed(context) || session.precise != precise(context)) return null
            if (Build.VERSION.SDK_INT >= 28 && !session.manager.isLocationEnabled) return null
            return session.latest ?: JSObject()
        }
        private fun precise(context: Context) = context.checkSelfPermission(
            Manifest.permission.ACCESS_FINE_LOCATION) == PackageManager.PERMISSION_GRANTED
        fun allowed(context: Context) = context.checkSelfPermission(
            Manifest.permission.ACCESS_COARSE_LOCATION) == PackageManager.PERMISSION_GRANTED
    }

    private var latest: JSObject? = null
    private var precise = false
    private val manager by lazy { getSystemService(LocationManager::class.java)!! }

    override fun onBind(intent: Intent?) = null

    @Suppress("DEPRECATION")
    override fun onCreate() {
        super.onCreate()
        if (!allowed(this)) return stopSelf()
        precise = precise(this)
        val channel = "anima-position"
        val builder = if (Build.VERSION.SDK_INT >= 26) {
            getSystemService(NotificationManager::class.java)!!.createNotificationChannel(
                NotificationChannel(channel, "Location sharing", NotificationManager.IMPORTANCE_LOW))
            Notification.Builder(this, channel)
        } else Notification.Builder(this)
        try {
            startForeground(7384, builder.setContentTitle("Anima is sharing this device’s location")
                .setContentText("Turn off sharing in Devices.").setOngoing(true)
                .setSmallIcon(android.R.drawable.ic_menu_mylocation).build())
            subscribe()
            active = this
        } catch (_: SecurityException) {
            // Permission can change between the activity and service callbacks.
            stopSelf()
        }
    }

    private fun subscribe() {
        val providers = manager.allProviders
        if (Build.VERSION.SDK_INT >= 31 && LocationManager.FUSED_PROVIDER in providers &&
            manager.isProviderEnabled(LocationManager.FUSED_PROVIDER)) {
            val request = LocationRequest.Builder(60000L)
                .setQuality(LocationRequest.QUALITY_BALANCED_POWER_ACCURACY)
                .setMinUpdateIntervalMillis(15000L).build()
            manager.requestLocationUpdates(LocationManager.FUSED_PROVIDER, request, mainExecutor, this)
            return
        }
        // Older systems lack a balanced request. Accept movement from other
        // apps passively and keep a slower GPS fallback for network outages.
        if (LocationManager.NETWORK_PROVIDER in providers)
            manager.requestLocationUpdates(LocationManager.NETWORK_PROVIDER, 60000L, 0f, this)
        if (precise && LocationManager.GPS_PROVIDER in providers)
            manager.requestLocationUpdates(LocationManager.GPS_PROVIDER, 120000L, 0f, this)
        if (precise && LocationManager.PASSIVE_PROVIDER in providers)
            manager.requestLocationUpdates(LocationManager.PASSIVE_PROVIDER, 15000L, 50f, this)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int) = START_NOT_STICKY
    override fun onLocationChanged(fix: Location) {
        if (active !== this || !fix.hasAccuracy() || fix.accuracy < 0 ||
            !fix.accuracy.isFinite() || !fix.latitude.isFinite() || !fix.longitude.isFinite() ||
            fix.time <= (latest?.optLong("time") ?: 0L)) return
        latest = JSObject().apply {
            put("latitude", fix.latitude)
            put("longitude", fix.longitude)
            put("accuracy", fix.accuracy.toDouble())
            put("gps", fix.provider == LocationManager.GPS_PROVIDER)
            put("time", fix.time)
        }
    }

    override fun onProviderEnabled(provider: String) {}
    override fun onProviderDisabled(provider: String) {}
    @Deprecated("Required on Android versions before API 30")
    override fun onStatusChanged(provider: String?, status: Int, extras: Bundle?) {}
    override fun onDestroy() {
        manager.removeUpdates(this)
        if (active === this) clear()
        latest = null
        super.onDestroy()
    }
}
