package ing.anima.runner

import android.content.ContentValues
import android.content.Context
import android.database.sqlite.SQLiteDatabase
import android.net.LocalSocket
import java.io.Closeable
import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.File
import java.security.MessageDigest
import java.util.concurrent.locks.ReentrantReadWriteLock
import kotlin.concurrent.withLock

internal const val MAX_BYTES = 65536
internal const val MAX_KEYS = 256
internal val keyPattern = Regex("[a-zA-Z0-9_-]{1,64}")

// One request per private connection. Only the app's own link can submit work.
internal class Workloads(private val context: Context, private val name: String, file: File, private val id: java.util.UUID) : Closeable {
    // Publish immutable snapshots so accepting traffic never waits for a deployment.
    @Volatile private var apps = if (name in ProotApp.recipes)
        mapOf(name to ProotApp(context, id, name)) else emptyMap()
    private val locks = (ProotApp.recipes + "store").associateWith { ReentrantReadWriteLock(true) }
    val running get() = apps.keys.toList()

    // Serialize changes and their receipts, but drain only the affected recipe.
    @Synchronized private fun change(action: String, ended: () -> Boolean, constrained: () -> Boolean): Int {
        val recipe = action.substringAfter('-')
        if (recipe !in ProotApp.bundled(context)) return 404
        try {
            when (action) {
                "stop-$recipe" -> {
                    val app = apps[recipe] ?: return 409
                    locks.getValue(recipe).writeLock().withLock {
                        if (ended()) return 503
                        app.close()
                        apps = apps - recipe
                    }
                }
                "deploy-$recipe", "start-$recipe" -> {
                    if (ended() || constrained()) return 503
                    val installed = ProotApp.installed(context, id, recipe)
                    if (recipe in apps || installed != action.startsWith("start-")) return 409
                    apps = apps + (recipe to ProotApp(context, id, recipe))
                }
                else -> return 404
            }
        } catch (_: Exception) {
            return 502
        }
        return 200
    }

    @Synchronized private fun manage(action: String, payload: ByteArray, ended: () -> Boolean, constrained: () -> Boolean): Pair<Int, ByteArray?> {
        if (ended()) return 503 to null
        val pipeline = action in setOf("jobs", "submit-job", "cancel-job")
        if (pipeline) {
            val queue = linux?.queue ?: return 409 to null
            val code = queue.change(action, payload) { ended() || constrained() }
            if (code != 200) return code to null
        } else if (payload.isNotEmpty()) return 404 to null
        else if (action != "status") {
            val status = when (action) {
                "start-alpine" -> localChange("linux", ended, constrained)
                "stop-alpine" -> localChange("stop-linux", ended, constrained)
                else -> change(action, ended, constrained)
            }
            if (status != 200) return status to null
        }
        val bundled = ProotApp.bundled(context)
        val installed = ProotApp.recipes.filter { ProotApp.installed(context, id, it) }
        val result = org.json.JSONObject()
            .put("active", running.firstOrNull().orEmpty())
            .put("running", org.json.JSONArray(running))
            .put("alpineEnabled", linuxEnabled)
            .put("paused", constrained())
            .put("bundled", org.json.JSONArray(bundled))
            .put("installed", org.json.JSONArray(installed))
        if (pipeline) result.put("jobs", linux?.queue?.snapshot())
        return 200 to result.toString().toByteArray()
    }

    fun alive(): Boolean {
        for ((recipe, app) in apps) {
            if (!app.alive()) reap(recipe, app)
        }
        return name == "store" || name == "sha256" || remote || linuxEnabled || apps.isNotEmpty()
    }

    @Synchronized private fun reap(recipe: String, app: ProotApp) {
        if (apps[recipe] !== app) return
        locks.getValue(recipe).writeLock().withLock {
            apps = apps - recipe
            app.close()
        }
    }

    @Volatile private var linux = if (name == "linux") LinuxJobs(context) else null
    private val jobsLock = ReentrantReadWriteLock(true)
    val linuxEnabled get() = linux != null
    @Volatile var remote = name == "remote"
        private set

    // Serialize phone and hub lifecycle changes. Only the phone can enable remote mode.
    @Synchronized fun localChange(action: String, ended: () -> Boolean, constrained: () -> Boolean): Int {
        if (ended()) return 503
        return when (action) {
            "linux" -> {
                if (linuxEnabled) return 409
                if (constrained()) return 503
                try {
                    linux = LinuxJobs(context)
                    200
                } catch (_: Exception) {
                    502
                }
            }
            "stop-linux" -> {
                val jobs = linux ?: return 409
                linux = null
                jobsLock.writeLock().withLock { jobs.close() }
                200
            }
            "remote" -> {
                if (constrained()) return 503
                remote = true
                200
            }
            else -> change(action, ended, constrained)
        }
    }

    private fun job(op: Char, payload: ByteArray, paused: () -> Boolean): Pair<Int, ByteArray?> {
        val jobs = linux ?: return 404 to null
        return jobsLock.readLock().withLock {
            if (linux !== jobs) return 404 to null
            jobs.run(op, payload) { linux !== jobs || paused() }
        }
    }

    private val db = if (name == "store") {
        SQLiteDatabase.openOrCreateDatabase(file, null).apply {
            execSQL("CREATE TABLE IF NOT EXISTS entries (id TEXT PRIMARY KEY, value BLOB NOT NULL)")
        }
    } else null

    override fun close() {
        apps.values.forEach { app -> runCatching { app.close() } }
        linux?.close()
        db?.close()
    }

    fun handle(socket: LocalSocket, ended: () -> Boolean, constrained: () -> Boolean): Int {
        check(socket.peerCredentials.uid == android.os.Process.myUid())
        socket.soTimeout = 3000
        val started = android.os.SystemClock.elapsedRealtime()
        val input = DataInputStream(socket.inputStream)
        val op = input.readUnsignedByte().toChar()
        val keySize = input.readUnsignedByte()
        val length = input.readInt()
        require(keySize <= 64 && length in 0..MAX_BYTES)
        val key = ByteArray(keySize).also(input::readFully).toString(Charsets.US_ASCII)
        val payload = ByteArray(length).also(input::readFully)
        // The private HTTP bridge has a five-second deadline. Do not start stale writes.
        val paused = { ended() || android.os.SystemClock.elapsedRealtime() - started >= 4500 || constrained() }
        val (status, result) = when {
            op == 'M' && remote -> manage(key, payload, ended, constrained)
            paused() -> 503 to null
            key.isEmpty() && op in "ZLS" -> job(op, payload, paused)
            else -> dispatch(op, key, payload, paused)
        }
        val out = DataOutputStream(socket.outputStream)
        out.writeShort(status)
        out.writeInt(result?.size ?: 0)
        if (result != null) out.write(result)
        out.flush()
        return status
    }

    private fun dispatch(op: Char, key: String, value: ByteArray, paused: () -> Boolean): Pair<Int, ByteArray?> {
        val recipe = when (op) {
            'R', 'W' -> "caddy"
            'G', 'P', 'D' -> if (db != null) "store" else "valkey"
            else -> return execute(op, key, value)
        }
        val app = apps[recipe]
        if (app == null && recipe != "store") return 404 to null
        val lock = locks.getValue(recipe)
        val access = if (op == 'G' || op == 'R') lock.readLock() else lock.writeLock()
        return access.withLock {
            if (paused()) return 503 to null
            if (app == null) return execute(op, key, value)
            // A waiter from before a stop must never write to a new instance.
            if (apps[recipe] !== app) return 404 to null
            try {
                app.handle(op, key, value)
            } catch (_: Exception) {
                502 to null
            }
        }
    }

    private fun execute(op: Char, key: String, value: ByteArray): Pair<Int, ByteArray?> {
        if (name == "sha256" && op == 'H' && key.isEmpty()) {
            val hash = MessageDigest.getInstance("SHA-256").digest(value)
            return 200 to hash.joinToString("") { "%02x".format(it) }.toByteArray()
        }
        val store = db ?: return 404 to null
        if (!keyPattern.matches(key)) return 404 to null
        return when (op) {
            'G' -> store.rawQuery("SELECT value FROM entries WHERE id=?", arrayOf(key)).use {
                if (it.moveToFirst()) 200 to it.getBlob(0) else 404 to null
            }
            'D' -> if (store.delete("entries", "id=?", arrayOf(key)) == 1) 204 to null else 404 to null
            'P' -> put(store, key, value) to null
            else -> 404 to null
        }
    }

    private fun put(store: SQLiteDatabase, key: String, value: ByteArray): Int {
        // The service owns one writer. Replacing a key is allowed even at capacity.
        val others = store.rawQuery("SELECT count(*) FROM entries WHERE id<>?", arrayOf(key)).use {
            it.moveToFirst()
            it.getInt(0)
        }
        if (others >= MAX_KEYS) return 507
        val row = ContentValues().apply { put("id", key); put("value", value) }
        store.replaceOrThrow("entries", null, row)
        return 204
    }
}
