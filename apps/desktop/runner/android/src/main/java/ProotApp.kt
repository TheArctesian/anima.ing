package ing.anima.runner

import android.content.Context
import android.net.LocalSocket
import android.net.LocalSocketAddress
import android.os.SystemClock
import java.io.Closeable
import java.io.DataInputStream
import java.io.File
import java.io.IOException
import java.util.UUID
import java.util.concurrent.TimeUnit

// Only APK-owned recipes run under this UID. PRoot does not isolate untrusted code.
internal class ProotApp(context: Context, id: UUID, private val name: String) : Closeable {
    companion object {
        val recipes = setOf("valkey", "caddy")

        fun bundled(context: Context) = if (LinuxJobs.available(context))
            recipes.intersect(context.assets.list("servers").orEmpty().toSet()) else emptySet()

        fun volume(context: Context, id: UUID, name: String): File {
            require(name in recipes)
            return File(context.noBackupFilesDir, "apps/$id/$name")
        }

        fun installed(context: Context, id: UUID, name: String) =
            File(volume(context, id, name), "installed").isFile
    }

    private val root = File(context.cacheDir, "server-$name")
    private val socket = File(root, "s")
    private val volume = volume(context, id, name)
    private val data = File(volume, "data")
    private val process: Process
    @Volatile private var guest = 0

    init {
        check(name in bundled(context))
        check(root.deleteRecursively())
        check(data.mkdirs() || data.isDirectory)
        for (dir in listOf("bin", "lib", "tmp", "data", "dev")) check(File(root, dir).mkdirs())
        val loader = "lib/ld-musl-aarch64.so.1"
        for ((asset, dest) in listOf("alpine/$loader" to loader, "servers/$name" to "bin/$name")) {
            val file = File(root, dest)
            context.assets.open(asset).use { src -> file.outputStream().use { src.copyTo(it) } }
            check(file.setExecutable(true, true))
        }
        val command = if (name == "valkey") {
            File(root, "server.conf").writeText("""
                port 0
                unixsocket /s
                unixsocketperm 600
                dir /data
                save ""
                maxmemory 32mb
                maxmemory-policy noeviction
            """.trimIndent())
            listOf("/bin/valkey", "/server.conf")
        } else {
            val page = File(data, "index.txt")
            if (!page.exists()) page.writeText("Anima on Caddy")
            File(root, "server.json").writeText("""
                {"admin":{"disabled":true,"config":{"persist":false}},
                 "apps":{"http":{"servers":{"site":{"listen":["unix//s"],
                 "automatic_https":{"disable":true},
                 "routes":[{"handle":[{"handler":"file_server","root":"/data"}]}]}}}}}
            """.trimIndent())
            listOf("/bin/caddy", "run", "--config", "/server.json")
        }
        val lib = context.applicationInfo.nativeLibraryDir
        val builder = ProcessBuilder(listOf("$lib/libproot.so", "--kill-on-exit", "-r", root.path,
            "-w", "/", "-b", "${data.path}:/data", "-b", "/dev/null", "-b", "/dev/urandom", "-b", "/proc/self/smaps") + command)
            .directory(root).redirectErrorStream(true).redirectOutput(File("/dev/null"))
        builder.environment().apply {
            clear()
            put("PROOT_LOADER", "$lib/libproot-loader.so")
            put("PROOT_TMP_DIR", context.cacheDir.path)
            put("HOME", "/tmp")
            put("GOMAXPROCS", "2")
        }
        process = builder.start()
        try {
            val until = SystemClock.elapsedRealtime() + 8000
            while (true) {
                check(process.isAlive && SystemClock.elapsedRealtime() < until)
                try {
                    if (name == "valkey") check(resp("PING").first == "+PONG") else readPage()
                    break
                } catch (_: IOException) {
                    Thread.sleep(50)
                }
            }
            File(volume, "installed").createNewFile()
        } catch (e: Exception) {
            close()
            throw e
        }
    }

    fun alive() = process.isAlive

    override fun close() {
        if (guest > 0 && process.isAlive) {
            android.os.Process.sendSignal(guest, android.system.OsConstants.SIGTERM)
        }
        if (!process.waitFor(2, TimeUnit.SECONDS)) {
            process.destroyForcibly()
            check(process.waitFor(2, TimeUnit.SECONDS))
        }
        root.deleteRecursively()
    }

    private fun exchange(bytes: ByteArray, read: (DataInputStream) -> Pair<String, ByteArray?>) =
        LocalSocket().use { client ->
            client.connect(LocalSocketAddress(socket.path, LocalSocketAddress.Namespace.FILESYSTEM))
            val peer = client.peerCredentials
            check(peer.uid == android.os.Process.myUid() && peer.pid != android.os.Process.myPid())
            guest = peer.pid
            client.soTimeout = 2000
            client.outputStream.write(bytes)
            read(DataInputStream(client.inputStream.buffered()))
        }

    private fun DataInputStream.line(): String {
        val line = StringBuilder()
        while (line.length < 1024) {
            val c = readUnsignedByte().toChar()
            if (c == '\n') return line.toString().removeSuffix("\r")
            line.append(c)
        }
        throw IOException("Oversized server header")
    }

    private fun readPage(): ByteArray {
        val request = "GET /index.txt HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        return exchange(request.toByteArray()) { input ->
            check(input.line().startsWith("HTTP/1.1 200 "))
            var size = -1
            while (true) {
                val header = input.line()
                if (header.isEmpty()) break
                if (header.startsWith("Content-Length:", true)) size = header.substringAfter(':').trim().toInt()
            }
            require(size in 0..MAX_BYTES)
            "OK" to ByteArray(size).also(input::readFully)
        }.second!!
    }

    private fun resp(command: String, key: String? = null, value: ByteArray? = null): Pair<String, ByteArray?> {
        val args = listOfNotNull(command.toByteArray(), key?.toByteArray(), value)
        val request = java.io.ByteArrayOutputStream()
        request.write("*${args.size}\r\n".toByteArray())
        for (arg in args) {
            request.write("\$${arg.size}\r\n".toByteArray())
            request.write(arg)
            request.write("\r\n".toByteArray())
        }
        return exchange(request.toByteArray()) { input ->
            val reply = input.line()
            val size = reply.removePrefix("$").toIntOrNull()
            val body = if (size != null && size in 0..MAX_BYTES) ByteArray(size).also(input::readFully) else null
            reply to body
        }
    }

    fun handle(op: Char, key: String, value: ByteArray): Pair<Int, ByteArray?> {
        if (name == "caddy") {
            if (key.isNotEmpty()) return 404 to null
            return when (op) {
                'R' -> 200 to readPage()
                'W' -> {
                    val temp = File(data, "new")
                    temp.writeBytes(value)
                    (if (temp.renameTo(File(data, "index.txt"))) 204 else 507) to null
                }
                else -> 404 to null
            }
        }
        if (!keyPattern.matches(key)) return 404 to null
        when (op) {
            'G' -> {
                val (reply, bytes) = resp("GET", key)
                return when {
                    bytes != null -> 200 to bytes
                    reply == "$-1" -> 404 to null
                    else -> 502 to null
                }
            }
            'P' -> {
                if (resp("DBSIZE").first.removePrefix(":").toInt() >= MAX_KEYS &&
                    resp("EXISTS", key).first != ":1") return 507 to null
                if (resp("SET", key, value).first != "+OK") return 507 to null
            }
            'D' -> if (resp("DEL", key).first != ":1") return 404 to null
            else -> return 404 to null
        }
        return (if (resp("SAVE").first == "+OK") 204 else 507) to null
    }
}
