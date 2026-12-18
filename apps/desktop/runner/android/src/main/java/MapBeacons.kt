package ing.anima.runner

import android.app.Activity
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Build
import android.os.Handler
import android.os.Looper
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import org.json.JSONArray
import java.util.concurrent.Executors

internal class MapBeacons(
    private val activity: Activity,
    private val invoke: Invoke,
    private val completed: () -> Unit,
) : NsdManager.DiscoveryListener {
    companion object {
        fun empty() = JSObject().apply { put("names", JSONArray()) }
    }

    private val main = Handler(Looper.getMainLooper())
    private val worker = Executors.newSingleThreadExecutor()
    private val names = linkedSetOf<String>()
    private val timeout = Runnable { finish(true) }
    @Volatile private var network: Network? = null
    private var replied = false
    private val deadline = Runnable { reply(false) }
    private var nsd: NsdManager? = null
    @Volatile private var finished = false

    private fun wifi(): Network? {
        val connections = activity.getSystemService(ConnectivityManager::class.java) ?: return null
        val current = connections.activeNetwork ?: return null
        val caps = connections.getNetworkCapabilities(current) ?: return null
        if (!caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) ||
            !caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_VPN) ||
            caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN) ||
            caps.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR) ||
            caps.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET)) return null
        return current
    }

    fun start() {
        main.postDelayed(timeout, 7000)
        // Bound the bridge call even if an OS binder transaction stalls.
        main.postDelayed(deadline, 7500)
        worker.execute {
            try {
                val radio = wifi()
                val browser = activity.getSystemService(NsdManager::class.java)
                if (Build.VERSION.SDK_INT < 33 || radio == null || browser == null || finished) {
                    main.post { cancel() }
                    return@execute
                }
                network = radio
                browser.discoverServices("_anima-map._udp", NsdManager.PROTOCOL_DNS_SD,
                    radio, activity.mainExecutor, this)
                nsd = browser
            } catch (_: RuntimeException) {
                main.post { cancel() }
            }
        }
    }

    override fun onServiceFound(service: NsdServiceInfo) {
        if (finished || Build.VERSION.SDK_INT < 33 || service.network != network) return
        val name = service.serviceName ?: return
        if (name.toByteArray().size in 1..63 && names.add(name) && names.size > 32) cancel()
    }

    override fun onServiceLost(service: NsdServiceInfo) { names.remove(service.serviceName) }
    override fun onDiscoveryStarted(type: String) {}
    override fun onDiscoveryStopped(type: String) {}
    override fun onStartDiscoveryFailed(type: String, code: Int) = cancel()
    override fun onStopDiscoveryFailed(type: String, code: Int) = cancel()

    fun cancel() {
        reply(false)
        finish(false)
    }

    private fun reply(valid: Boolean) {
        if (replied) return
        replied = true
        main.removeCallbacks(deadline)
        val result = empty()
        if (valid && activity.hasWindowFocus()) result.put("names", JSONArray(names))
        invoke.resolve(result)
    }

    private fun finish(useResults: Boolean) {
        if (finished) return
        finished = true
        main.removeCallbacks(timeout)
        worker.execute {
            val valid = try {
                nsd?.stopServiceDiscovery(this)
                useResults && network != null && network == wifi()
            } catch (_: RuntimeException) {
                false
            }
            main.post {
                completed()
                reply(valid)
            }
        }
        worker.shutdown()
    }
}
