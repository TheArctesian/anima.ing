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
internal class Workloads(context: Context, private val name: String, file: File, id: java.util.UUID) : Closeable {
    private val app = if (name in ProotApp.recipes) ProotApp(context, id, name) else null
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
        val (status, result) = when {
            paused() -> 503 to null
            app != null -> app.handle(op, key, payload)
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
