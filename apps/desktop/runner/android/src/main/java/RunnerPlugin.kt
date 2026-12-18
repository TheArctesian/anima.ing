package ing.anima.runner

import android.app.Activity
import android.Manifest
import android.content.Intent
import android.os.Build
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.plugin.JSObject
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin

@InvokeArg
internal class WorkloadArgs {
    lateinit var action: String
    var socket: String = ""
    var device: String = ""
    var expires: Long = 0
}

@InvokeArg
internal class PositionArgs { lateinit var action: String }

@TauriPlugin(permissions = [Permission(strings = [Manifest.permission.ACCESS_COARSE_LOCATION,
    Manifest.permission.ACCESS_FINE_LOCATION], alias = "position")])
class RunnerPlugin(private val activity: Activity) : Plugin(activity) {
    private var discovery: MapBeacons? = null

    @Deprecated("The runner has no direct AppCompat dependency. Tauri dispatches both overloads.")
    override fun onPause() {
        discovery?.cancel()
    }

    @Command
    fun location(invoke: Invoke) {
        activity.runOnUiThread {
            when (invoke.parseArgs(PositionArgs::class.java).action) {
                "discover" -> {
                    if (Build.VERSION.SDK_INT < 33 || discovery != null || !activity.hasWindowFocus()) {
                        invoke.resolve(MapBeacons.empty())
                    } else {
                        discovery = MapBeacons(activity, invoke) { discovery = null }
                        discovery?.start()
                    }
                }
                "start" -> if (PositionService.allowed(activity)) startPosition(invoke)
                    else requestPermissionForAlias("position", invoke, "startPosition")
                "stop" -> {
                    discovery?.cancel()
                    activity.stopService(Intent(activity, PositionService::class.java))
                    PositionService.clear()
                    invoke.resolve(JSObject())
                }
                "read" -> PositionService.read(activity)?.let { invoke.resolve(it) }
                    ?: invoke.reject("Location session unavailable.")
                else -> invoke.reject("Unknown location operation.")
            }
        }
    }

    @PermissionCallback
    private fun startPosition(invoke: Invoke) {
        if (!PositionService.allowed(activity)) return invoke.reject("Location permission denied.")
        try {
            val intent = Intent(activity, PositionService::class.java)
            if (Build.VERSION.SDK_INT >= 26) activity.startForegroundService(intent)
            else activity.startService(intent)
            invoke.resolve(JSObject())
        } catch (_: Exception) {
            invoke.reject("Could not start location sharing.")
        }
    }

    @Command
    fun workload(invoke: Invoke) {
        activity.runOnUiThread {
            try {
                val args = invoke.parseArgs(WorkloadArgs::class.java)
                val result = WorkloadService.command(activity, args).json(activity)
                if (args.action == "apps") {
                    val id = java.util.UUID.fromString(args.device)
                    result.put("bundled", org.json.JSONArray(ProotApp.bundled(activity)))
                    result.put("installed", org.json.JSONArray(ProotApp.recipes.filter {
                        ProotApp.installed(activity, id, it)
                    }))
                }
                invoke.resolve(result)
            } catch (_: Exception) {
                invoke.reject("Could not change the Android workload.")
            }
        }
    }

    @Command
    fun readCapabilities(invoke: Invoke) {
        activity.runOnUiThread {
            try {
                invoke.resolve(RunnerReport.read(activity))
            } catch (_: Exception) {
                invoke.reject("The Android runner report is unavailable.")
            }
        }
    }
}
