package ing.anima.runner

import android.app.*
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.net.LocalServerSocket
import android.net.LocalSocket
import android.net.LocalSocketAddress
import android.os.*
import android.system.Os
import android.system.OsConstants
import android.system.StructPollfd
import androidx.core.app.NotificationCompat
import app.tauri.plugin.JSObject
import java.io.File
import java.util.concurrent.Executors

internal data class Run(val state: String, val name: String = "", val completed: Int = 0, val running: List<String> = emptyList(), val changeFailed: Boolean = false, val linuxEnabled: Boolean = false) {
    fun json(context: Context) = JSObject().also {
        it.put("linuxEnabled", linuxEnabled)
        it.put("linuxAvailable", LinuxJobs.available(context))
        it.put("remoteAvailable", LinuxJobs.available(context))
        it.put("running", org.json.JSONArray(running))
        it.put("changeFailed", changeFailed)
        it.put("state", state)
        it.put("name", name)
        it.put("completed", completed)
    }
}

class WorkloadService : Service() {
    companion object {
        private val lifecycle = Any()
        private const val CHANNEL = "anima.workloads"
        private const val STOP = "ing.anima.runner.STOP"
        @Volatile internal var current = Run("stopped")
            private set

        private var owner = ""
        private var pending: String? = null

        private fun queue(action: String): Run {
            check(pending == null)
            val stop = action.startsWith("stop-")
            check(current.state == "running" || (stop && current.state == "paused"))
            pending = action
            current = current.copy(state = if (stop) "stopping" else "starting", changeFailed = false)
            return current
        }

        @Synchronized internal fun command(context: Context, args: WorkloadArgs): Run {
            val intent = Intent(context, WorkloadService::class.java)
            val action = args.action
            val name = action.substringAfter('-')
            val active = current.state !in setOf("stopped", "failed")
            if (active && action in setOf("linux", "stop-linux", "remote")) {
                check(owner == args.device)
                when (action) {
                    "linux" -> {
                        check(!current.linuxEnabled && LinuxJobs.available(context))
                        check(current.name == "remote" || current.name in ProotApp.recipes)
                    }
                    "stop-linux" -> check(current.linuxEnabled)
                    "remote" -> check(current.name == "linux" && LinuxJobs.available(context))
                }
                return queue(action)
            }
            if (name in ProotApp.recipes) {
                val id = java.util.UUID.fromString(args.device)
                val installed = ProotApp.installed(context, id, name)
                if (active) {
                    check((current.name in ProotApp.recipes || current.name == "linux") && owner == args.device)
                    if (action == "stop-$name") {
                        check(name in current.running)
                    } else {
                        check(current.state == "running" && name !in current.running)
                        check(action == (if (installed) "start-$name" else "deploy-$name"))
                    }
                    return queue(action)
                }
                if (action == "remove-$name") {
                    check(installed && ProotApp.volume(context, id, name).deleteRecursively())
                    return current
                }
                check(name in ProotApp.bundled(context))
                check(action == (if (installed) "start-$name" else "deploy-$name"))
            } else require(action == name)
            when (name) {
                "apps" -> return current
                "status" -> return current
                "stop" -> {
                    context.stopService(intent)
                    return Run("stopped")
                }
                "store", "sha256", "linux", "remote", "valkey", "caddy" -> {
                    check(name != "remote" || LinuxJobs.available(context))
                    check(args.action != "linux" || LinuxJobs.available(context))
                    check(current.state in setOf("stopped", "failed"))
                    val start = intent.putExtra("name", name).putExtra("socket", args.socket)
                        .putExtra("device", args.device).putExtra("expires", args.expires)
                    if (Build.VERSION.SDK_INT >= 26) context.startForegroundService(start)
                    else context.startService(start)
                    owner = args.device
                    pending = null
                    current = Run("starting", name)
                    return current
                }
                else -> error("Unknown workload")
            }
        }
    }

    private val worker = Executors.newSingleThreadExecutor()
    @Volatile private var stopping = false
    private var started = false

    override fun onBind(intent: Intent?) = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent == null || intent.action == STOP) {
            stopSelf()
            return START_NOT_STICKY
        }
        if (started) return START_NOT_STICKY
        started = true
        val name = intent.getStringExtra("name") ?: error("Missing workload")
        current = Run("starting", name)
        startForeground(47102, notification(name))
        worker.execute {
            try {
                synchronized(lifecycle) { if (!stopping) serve(intent, name) }
            } catch (_: Exception) {
                publish(Run("failed", name))
            } finally {
                finishWorker()
            }
        }
        return START_NOT_STICKY
    }

    private var finished = false

    @Synchronized private fun finishWorker() {
        finished = true
        if (!stopping) stopSelf() else current = Run("stopped")
    }

    @Synchronized private fun publish(run: Run) {
        if (!stopping) current = run
    }

    @Synchronized override fun onDestroy() {
        stopping = true
        worker.shutdown()
        if (current.state != "failed") current = if (finished) Run("stopped") else Run("stopping", current.name)
        super.onDestroy()
    }

    private fun notification(name: String, linux: Boolean = false): Notification {
        if (Build.VERSION.SDK_INT >= 26) {
            getSystemService(NotificationManager::class.java)!!.createNotificationChannel(
                NotificationChannel(CHANNEL, "Server workloads", NotificationManager.IMPORTANCE_LOW)
            )
        }
        val stop = PendingIntent.getService(this, 0, Intent(this, WorkloadService::class.java)
            .setAction(STOP), PendingIntent.FLAG_IMMUTABLE)
        return NotificationCompat.Builder(this, CHANNEL).setSmallIcon(android.R.drawable.stat_notify_sync)
            .setContentTitle("Anima server").setContentText(when (name) {
                "remote" -> if (linux) "Remote deployments and Alpine jobs" else "Remote deployments enabled"
                "valkey", "caddy" -> if (linux) "Local applications and Alpine jobs" else "Local applications"
                "store" -> "SQLite store"
                "linux" -> "Alpine Linux jobs"
                else -> "SHA-256 checksums"
            })
            .setOngoing(true).addAction(0, "Stop", stop).build()
    }

    private fun serve(intent: Intent, name: String) {
        val path = File(requireNotNull(intent.getStringExtra("socket")))
        val id = java.util.UUID.fromString(intent.getStringExtra("device"))
        val expires = intent.getLongExtra("expires", 0)
        require(path.name.startsWith("work-") && path.parentFile!!.canonicalPath.startsWith(dataDir.canonicalPath + "/"))
        val file = File(noBackupFilesDir, "node-$id.db")
        path.delete()
        try {
            LocalSocket().use { socket ->
                socket.bind(LocalSocketAddress(path.absolutePath, LocalSocketAddress.Namespace.FILESYSTEM))
                val listener = LocalServerSocket(socket.fileDescriptor)
                Workloads(this, name, file, id).use { workload ->
                    val ended = { stopping || System.currentTimeMillis() >= expires }
                    RequestPool(workload, ended, ::constrained).use { requests ->
                        runLoop(listener, workload, name, expires, requests)
                    }
                }
            }
        } finally {
            path.delete()
        }
    }

    private fun runLoop(listener: LocalServerSocket, workload: Workloads, name: String, expires: Long, requests: RequestPool) {
        val poll = StructPollfd().apply {
            fd = listener.fileDescriptor
            events = OsConstants.POLLIN.toShort()
        }
        var changeFailed = false
        var notifiedLinux = name == "linux"
        while (!stopping && System.currentTimeMillis() < expires) {
            val action = synchronized(Companion) { pending }
            if (action != null) {
                changeFailed = workload.localChange(action, {
                    stopping || System.currentTimeMillis() >= expires
                }, ::constrained) != 200
                if (!changeFailed && !workload.remote && !workload.linuxEnabled && workload.running.isEmpty()) return
            }
            check(workload.alive())
            val paused = constrained()
            val running = workload.running
            val title = when {
                workload.remote -> "remote"
                running.isNotEmpty() -> running.first()
                workload.linuxEnabled -> "linux"
                else -> name
            }
            if ((action != null || notifiedLinux != workload.linuxEnabled) && !stopping) {
                notifiedLinux = workload.linuxEnabled
                getSystemService(NotificationManager::class.java)?.notify(47102, notification(title, notifiedLinux))
            }
            synchronized(Companion) {
                if (action != null) pending = null
                if (pending == null) publish(Run(if (paused) "paused" else "running", title, requests.completed, running, changeFailed, workload.linuxEnabled))
            }
            if (Os.poll(arrayOf(poll), 1000) == 0 || stopping) continue
            requests.submit(listener.accept())
        }
    }

    private fun constrained(): Boolean {
        val power = getSystemService(PowerManager::class.java)!!
        val battery = getSystemService(BatteryManager::class.java)!!
        val memory = ActivityManager.MemoryInfo()
        getSystemService(ActivityManager::class.java)!!.getMemoryInfo(memory)
        val plugged = if (power.isPowerSaveMode) {
            registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
                ?.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0) ?: 0
        } else 0
        return memory.lowMemory || (power.isPowerSaveMode && plugged == 0) ||
            battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY) in 0..15 ||
            (Build.VERSION.SDK_INT >= 29 && power.currentThermalStatus >= PowerManager.THERMAL_STATUS_MODERATE)
    }
}
