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

internal const val MAX_BYTES = 65536
internal const val MAX_KEYS = 256
internal val keyPattern = Regex("[a-zA-Z0-9_-]{1,64}")

// One serialized request per private connection. Only the app's own link can submit work.
internal class Workloads(private val context: Context, private val name: String, file: File, private val id: java.util.UUID) : Closeable {
    private val apps = linkedMapOf<String, ProotApp>().apply {
        if (name in ProotApp.recipes) put(name, ProotApp(context, id, name))
    }
    val running get() = apps.keys.toList()

    // Only the service worker touches processes, including during shutdown.
    fun change(action: String, paused: () -> Boolean): Int {
        val recipe = action.substringAfter('-')
        if (recipe !in ProotApp.bundled(context)) return 404
        try {
            when (action) {
                "stop-$recipe" -> {
                    val app = apps[recipe] ?: return 409
                    app.close()
                    apps.remove(recipe)
                }
                "deploy-$recipe", "start-$recipe" -> {
                    if (paused()) return 503
                    val installed = ProotApp.installed(context, id, recipe)
                    if (recipe in apps || installed != action.startsWith("start-")) return 409
                    apps[recipe] = ProotApp(context, id, recipe)
                }
                else -> return 404
            }
        } catch (_: Exception) {
            return 502
        }
        return 200
    }

    private fun manage(action: String, paused: () -> Boolean): Pair<Int, ByteArray?> {
        if (action != "status") {
            val status = change(action, paused)
            if (status != 200) return status to null
        }
        val bundled = ProotApp.bundled(context)
        val installed = ProotApp.recipes.filter { ProotApp.installed(context, id, it) }
        val result = org.json.JSONObject()
            .put("active", running.firstOrNull().orEmpty())
            .put("running", org.json.JSONArray(running))
            .put("paused", paused())
            .put("bundled", org.json.JSONArray(bundled))
            .put("installed", org.json.JSONArray(installed))
        return 200 to result.toString().toByteArray()
    }

    fun alive(): Boolean {
        for (recipe in running) {
            if (apps.getValue(recipe).alive()) continue
            apps.remove(recipe)?.close()
        }
        return name !in ProotApp.recipes || apps.isNotEmpty()
    }
    private val linux = if (name == "linux") LinuxJobs(context) else null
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

    fun handle(socket: LocalSocket, paused: () -> Boolean): Int {
        check(socket.peerCredentials.uid == android.os.Process.myUid())
        socket.soTimeout = 3000
        val input = DataInputStream(socket.inputStream)
        val op = input.readUnsignedByte().toChar()
        val keySize = input.readUnsignedByte()
        val length = input.readInt()
        require(keySize <= 64 && length in 0..MAX_BYTES)
        val key = ByteArray(keySize).also(input::readFully).toString(Charsets.US_ASCII)
        val payload = ByteArray(length).also(input::readFully)
        val active = when (op) {
            'R', 'W' -> apps["caddy"]
            'G', 'P', 'D' -> apps["valkey"]
            else -> null
        }
        val (status, result) = when {
            op == 'M' && name == "remote" && length == 0 -> manage(key, paused)
            paused() -> 503 to null
            active != null -> try {
                active.handle(op, key, payload)
            } catch (_: Exception) {
                // A broken upstream must not terminate its healthy sibling.
                502 to null
            }
            linux != null && key.isEmpty() -> linux.run(op, payload, paused)
            else -> execute(op, key, payload)
        }
        val out = DataOutputStream(socket.outputStream)
        out.writeShort(status)
        out.writeInt(result?.size ?: 0)
        if (result != null) out.write(result)
        out.flush()
        return status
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
