package ing.anima.runner

import android.content.Context
import android.os.Build
import android.os.SystemClock
import java.io.Closeable
import java.io.File
import java.io.IOException
import java.util.UUID
import java.util.concurrent.TimeUnit

// PRoot shares the Android app UID. Only trusted APK assets may execute.
// Never use a shell, an uploaded executable or a request-derived argument.
internal class LinuxJobs(context: Context) : Closeable {
    companion object {
        // Pinned by prepare-proot.py. Presence is inventory, not a running job.
        fun version(context: Context): String? = if (available(context)) "5.1.107.95" else null

        fun available(context: Context): Boolean {
            val lib = context.applicationInfo.nativeLibraryDir
            return Build.VERSION.SDK_INT >= 26 &&
                File(lib, "libproot.so").canExecute() && File(lib, "libproot-loader.so").canExecute()
        }
    }

    private val lib = context.applicationInfo.nativeLibraryDir
    private val work = File(context.cacheDir, "linux-jobs")
    private val root = File(work, "root")

    init {
        check(available(context))
        // WorkloadService serializes owners of this directory across restarts.
        check(work.deleteRecursively())
        try {
            for (path in listOf("bin/busybox", "lib/ld-musl-aarch64.so.1")) {
                val file = File(root, path)
                check(file.parentFile!!.mkdirs())
                context.assets.open("alpine/$path").use { src ->
                    file.outputStream().use { src.copyTo(it) }
                }
                check(file.setExecutable(true, true))
            }
        } catch (error: Exception) {
            close()
            throw error
        }
    }

    override fun close() { work.deleteRecursively() }

    fun run(op: Char, data: ByteArray, paused: () -> Boolean): Pair<Int, ByteArray?> {
        val args = when (op) {
            'Z' -> listOf("gzip", "-c")
            'L' -> listOf("wc", "-l")
            'S' -> listOf("sort")
            else -> return 404 to null
        }
        // RequestPool bounds the number of children. Only the packaged binaries are shared.
        val job = File(work, "job-" + UUID.randomUUID())
        if (!job.mkdir()) return 503 to null
        val input = File(job, "stdin")
        val output = File(job, "stdout")
        try {
            input.writeBytes(data)
            val builder = ProcessBuilder(listOf("$lib/libproot.so", "--kill-on-exit",
                "-r", root.path, "-w", "/", "/bin/busybox") + args)
                .directory(job).redirectInput(input).redirectOutput(output)
                .redirectError(File("/dev/null"))
            builder.environment().apply {
                clear()
                put("PROOT_LOADER", "$lib/libproot-loader.so")
                put("PROOT_TMP_DIR", job.path)
                put("LC_ALL", "C")
            }
            if (paused()) return 503 to null
            val deadline = SystemClock.elapsedRealtime() + 2500
            val process = builder.start()
            try {
                // Unlink the streams once open so process death cannot leave job data cached.
                output.inputStream().use { result ->
                    input.delete()
                    output.delete()
                    while (!process.waitFor(100, TimeUnit.MILLISECONDS)) {
                        if (paused()) return 503 to null
                        if (SystemClock.elapsedRealtime() >= deadline) return 504 to null
                    }
                    if (process.exitValue() != 0) return 502 to null
                    if (result.channel.size() > MAX_BYTES) return 413 to null
                    return 200 to result.readBytes()
                }
            } finally {
                if (process.isAlive) process.destroyForcibly().waitFor(500, TimeUnit.MILLISECONDS)
            }
        } catch (_: IOException) {
            return 503 to null
        } finally {
            job.deleteRecursively()
        }
    }
}
