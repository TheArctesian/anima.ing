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
    private var app = if (name in ProotApp.recipes) ProotApp(context, id, name) else null
    var remoteApp = ""
        private set

    // Serialized with data requests and local shutdown. Never delete from the hub.
    private fun manage(action: String, paused: () -> Boolean): Pair<Int, ByteArray?> {
        val bundled = ProotApp.bundled(context)
        if (action != "status") {
            val recipe = action.substringAfter('-')
            if (recipe !in bundled) return 404 to null
            when (action) {
                "stop-$recipe" -> {
                    if (remoteApp != recipe) return 409 to null
                    app?.close()
                    app = null
                    remoteApp = ""
                }
                "deploy-$recipe", "start-$recipe" -> {
                    if (paused()) return 503 to null
                    val installed = ProotApp.installed(context, id, recipe)
                    if (app != null || installed != action.startsWith("start-")) return 409 to null
                    app = ProotApp(context, id, recipe)
                    remoteApp = recipe
                }
                else -> return 404 to null
            }
        }
        val installed = ProotApp.recipes.filter { ProotApp.installed(context, id, it) }
        val result = org.json.JSONObject()
            .put("active", remoteApp)
            .put("paused", paused())
            .put("bundled", org.json.JSONArray(bundled))
            .put("installed", org.json.JSONArray(installed))
        return 200 to result.toString().toByteArray()
    }

    fun alive() = app?.alive() != false
    private val linux = if (name == "linux") LinuxJobs(context) else null
    private val db = if (name == "store") {
        SQLiteDatabase.openOrCreateDatabase(file, null).apply {
            execSQL("CREATE TABLE IF NOT EXISTS entries (id TEXT PRIMARY KEY, value BLOB NOT NULL)")
        }
    } else null

    override fun close() {
        app?.close()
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
        val active = app
        val (status, result) = when {
            op == 'M' && name == "remote" && length == 0 -> manage(key, paused)
            paused() -> 503 to null
            active != null -> active.handle(op, key, payload)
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
