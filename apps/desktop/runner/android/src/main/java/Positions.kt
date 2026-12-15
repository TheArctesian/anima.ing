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
import android.os.Build
import android.os.Bundle
import app.tauri.plugin.JSObject

class PositionService : Service(), LocationListener {
    companion object {
        @Volatile var latest: JSObject? = null
        fun allowed(context: Context) = context.checkSelfPermission(
            Manifest.permission.ACCESS_COARSE_LOCATION) == PackageManager.PERMISSION_GRANTED
    }

    private val manager by lazy { getSystemService(LocationManager::class.java)!! }

    override fun onBind(intent: Intent?) = null

    @Suppress("DEPRECATION")
    override fun onCreate() {
        super.onCreate()
        val channel = "anima-position"
        val builder = if (Build.VERSION.SDK_INT >= 26) {
            getSystemService(NotificationManager::class.java)!!.createNotificationChannel(
                NotificationChannel(channel, "Location sharing", NotificationManager.IMPORTANCE_LOW))
            Notification.Builder(this, channel)
        } else Notification.Builder(this)
        startForeground(7384, builder.setContentTitle("Anima is sharing this device’s location")
            .setContentText("Turn off sharing in Devices.").setOngoing(true)
            .setSmallIcon(android.R.drawable.ic_menu_mylocation).build())
        if (!allowed(this)) return stopSelf()
        for (provider in listOf(LocationManager.NETWORK_PROVIDER, LocationManager.GPS_PROVIDER)) {
            if (provider !in manager.allProviders) continue
            try {
                manager.requestLocationUpdates(provider, 30000L, 0f, this)
            } catch (_: SecurityException) {
                // Approximate access may exclude GPS.
            }
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int) = START_NOT_STICKY
    override fun onLocationChanged(fix: Location) {
        if (!fix.hasAccuracy()) return
        latest = JSObject().apply {
            put("latitude", fix.latitude)
            put("longitude", fix.longitude)
            put("accuracy", fix.accuracy.toDouble())
            put("time", fix.time)
        }
    }

    override fun onProviderEnabled(provider: String) {}
    override fun onProviderDisabled(provider: String) {}
    override fun onStatusChanged(provider: String?, status: Int, extras: Bundle?) {}
    override fun onDestroy() {
        manager.removeUpdates(this)
        latest = null
        super.onDestroy()
    }
}
