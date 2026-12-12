package ing.anima.runner

import android.app.Activity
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

@TauriPlugin
class RunnerPlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun workload(invoke: Invoke) {
        activity.runOnUiThread {
            try {
                val args = invoke.parseArgs(WorkloadArgs::class.java)
                invoke.resolve(WorkloadService.command(activity, args).json(activity))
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
