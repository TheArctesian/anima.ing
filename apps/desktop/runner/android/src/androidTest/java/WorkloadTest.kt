package ing.anima.runner

import android.net.LocalSocket
import android.net.LocalSocketAddress
import android.os.SystemClock
import androidx.test.platform.app.InstrumentationRegistry
import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.File
import java.util.UUID
import org.junit.After
import org.junit.Test

class WorkloadTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val path = File(context.filesDir, "work-test.sock")
    private val id = UUID.randomUUID().toString()

    private fun command(action: String, ttl: Long = 180000) {
        val args = WorkloadArgs().apply {
            this.action = action
            socket = path.absolutePath
            device = id
            expires = System.currentTimeMillis() + ttl
        }
        WorkloadService.command(context, args)
    }

    private fun await(state: String) {
        val end = SystemClock.elapsedRealtime() + 14000
        do {
            val run = WorkloadService.current
            check(run.state != "failed") { "Failed: $run" }
            if (run.state == state && path.exists() == (state != "stopped")) return
            Thread.sleep(50)
        } while (SystemClock.elapsedRealtime() < end)
        error("Expected $state, got ${WorkloadService.current}")
    }

    private fun request(op: Char, key: String, value: ByteArray = byteArrayOf(), expected: Int = 204): ByteArray {
        val (status, data) = exchange(op, key, value)
        check(status == expected) { "Expected $expected, got $status" }
        return data
    }

    private fun exchange(op: Char, key: String, value: ByteArray): Pair<Int, ByteArray> {
        LocalSocket().use { socket ->
            socket.connect(LocalSocketAddress(path.absolutePath, LocalSocketAddress.Namespace.FILESYSTEM))
            socket.soTimeout = 5000
            DataOutputStream(socket.outputStream).apply {
                writeByte(op.code)
                writeByte(key.length)
                writeInt(value.size)
                write(key.toByteArray())
                write(value)
                flush()
            }
            val input = DataInputStream(socket.inputStream)
            val status = input.readUnsignedShort()
            return status to ByteArray(input.readInt()).also(input::readFully)
        }
    }

    @Test fun operatorPipelines() {
        if (!LinuxJobs.available(context)) return
        command("remote")
        await("running")
        request('M', "jobs", expected = 409)
        request('M', "start-alpine", expected = 200)
        fun spec(steps: List<String>, input: String = "Zoo\nant\nANT\n") =
            org.json.JSONObject().put("id", UUID.randomUUID().toString())
                .put("steps", org.json.JSONArray(steps)).put("input", input).toString().toByteArray()
        fun history() = org.json.JSONObject(request('M', "jobs", expected = 200).decodeToString()).getJSONArray("jobs")
        fun finish(): org.json.JSONObject {
            repeat(150) {
                val job = history().getJSONObject(0)
                if (job.getString("state") != "running") return job
                Thread.sleep(50)
            }
            error("Job did not finish")
        }
        request('M', "submit-job", spec(listOf("sh")), 400)
        request('M', "submit-job", spec(List(17) { "sort" }), 400)
        request('M', "submit-job", spec(listOf("sort"), "a".repeat(4097)), 413)
        val first = spec(listOf("lower", "sort", "unique"))
        request('M', "submit-job", first, 200)
        request('M', "submit-job", first, 409)
        check(finish().getString("output") == "YW50Cnpvbwo=")
        request('M', "submit-job", spec(listOf("base64"), "a".repeat(4096)), 200)
        check(finish().getString("state") == "output limit")
        val long = spec(List(16) { "sort" })
        request('M', "submit-job", long, 200)
        request('M', "cancel-job", long, 200)
        check(finish().getString("state") == "cancelled")
        for (step in LinuxJobs.commands.keys) {
            request('M', "submit-job", spec(listOf(step)), 200)
            check(finish().getString("state") == "succeeded") { step }
        }
        check(history().length() == 8)
        repeat(2) { request('M', "submit-job", spec(List(16) { "sort" }), 200) }
        request('M', "submit-job", spec(listOf("words")), 503)
        request('M', "stop-alpine", expected = 200)
        check(!File(context.cacheDir, "linux-jobs").exists())
        request('M', "start-alpine", expected = 200)
        check(history().length() == 0)
    }

    @After fun stop() {
        command("stop")
        await("stopped")
        File(context.noBackupFilesDir, "node-$id.db").delete()
    }

    private fun incomplete() = LocalSocket().apply {
        connect(LocalSocketAddress(path.absolutePath, LocalSocketAddress.Namespace.FILESYSTEM))
        soTimeout = 1500
        outputStream.write('G'.code)
    }

    @Test fun stalledReadersDoNotBlockOtherRequestsOrShutdown() {
        if (ProotApp.bundled(context).isEmpty()) return
        command("remote")
        await("running")
        request('M', "deploy-valkey", expected = 200)
        request('M', "deploy-caddy", expected = 200)
        val stalled = List(3) { incomplete() }
        try {
            val start = SystemClock.elapsedRealtime()
            request('P', "live", byteArrayOf(1))
            request('W', "", byteArrayOf(2))
            check(request('G', "live", expected = 200).single() == 1.toByte())
            check(request('R', "", expected = 200).single() == 2.toByte())
            check(SystemClock.elapsedRealtime() - start < 2500)
            // Complete one earlier frame to prove it stayed open throughout.
            stalled.first().apply {
                outputStream.write(byteArrayOf(4, 0, 0, 0, 0) + "live".toByteArray())
                check(DataInputStream(inputStream).readUnsignedShort() == 200)
            }
            command("stop")
            await("stopped")
        } finally {
            stalled.forEach { it.close() }
        }
        command("remove-valkey")
        command("remove-caddy")
    }

    @Test fun poolRejectsExcessAndRecovers() {
        command("store")
        await("running")
        val held = List(REQUEST_LIMIT) { incomplete() }
        try {
            LocalSocket().use {
                it.connect(LocalSocketAddress(path.absolutePath, LocalSocketAddress.Namespace.FILESYSTEM))
                it.soTimeout = 1500
                check(it.inputStream.read() == -1)
            }
        } finally {
            held.forEach { it.close() }
        }
        Thread.sleep(150)
        request('P', "recovered", byteArrayOf(3))
        check(request('G', "recovered", expected = 200).single() == 3.toByte())
    }

    @Test fun storeSurvivesRestartAndEnforcesCapacity() {
        command("store")
        await("running")
        val value = ByteArray(65536) { it.toByte() }
        request('P', "blob", value)
        request('H', "", expected = 404)
        command("stop")
        await("stopped")
        command("store")
        await("running")
        check(request('G', "blob", expected = 200).contentEquals(value))
        repeat(254) { request('P', "key$it") }
        // Four concurrent inserts compete for the last slot. Exactly one can win.
        val pool = java.util.concurrent.Executors.newFixedThreadPool(4)
        val start = java.util.concurrent.CyclicBarrier(4)
        try {
            val inserts = List(4) { index ->
                pool.submit<Int> {
                    start.await(5, java.util.concurrent.TimeUnit.SECONDS)
                    exchange('P', "race$index", byteArrayOf(1)).first
                }
            }
            check(inserts.map { it.get() }.sorted() == listOf(204, 507, 507, 507))
        } finally {
            pool.shutdownNow()
        }
        request('P', "overflow", expected = 507)
        request('P', "blob", "new".toByteArray())
        request('D', "blob")
        request('G', "blob", expected = 404)
        request('P', "overflow")
    }

    @Test fun deployApps() {
        val mode = InstrumentationRegistry.getArguments().getString("servers")
        if (mode == "disabled" || (mode != "required" && ProotApp.bundled(context).isEmpty())) {
            check(ProotApp.bundled(context).isEmpty())
            for (name in ProotApp.recipes) {
                check(runCatching { command("deploy-$name") }.isFailure)
            }
            check(!path.exists())
            return
        }
        check(ProotApp.bundled(context) == ProotApp.recipes)
        val blob = ByteArray(65536) { it.toByte() }
        for (name in ProotApp.recipes) {
            val key = if (name == "valkey") "blob" else ""
            val get = if (name == "valkey") 'G' else 'R'
            check(runCatching { command("start-$name") }.isFailure)
            command("deploy-$name")
            await("running")
            check(ProotApp.installed(context, UUID.fromString(id), name))
            check(runCatching { command("start-$name") }.isFailure)
            check(!ProotApp.installed(context, UUID.randomUUID(), name))
            check(runCatching { command("remove-$name") }.isFailure)
            request('H', "", expected = 404)
            request(if (name == "valkey") 'P' else 'W', key, blob)
            check(request(get, key, expected = 200).contentEquals(blob))
            command("stop")
            await("stopped")
            check(runCatching { command("deploy-$name") }.isFailure)
            command("start-$name")
            await("running")
            check(request(get, key, expected = 200).contentEquals(blob))
            if (name == "valkey") {
                request('D', key)
                request(get, key, expected = 404)
            }
            command("stop")
            await("stopped")
            command("remove-$name")
            check(!ProotApp.volume(context, UUID.fromString(id), name).exists())
        }
    }

    @Test fun remoteControlRequiresOptIn() {
        command("store")
        await("running")
        request('M', "deploy-valkey", expected = 404)
        command("stop")
        await("stopped")
        if (ProotApp.bundled(context).isEmpty()) {
            if (!LinuxJobs.available(context)) check(runCatching { command("remote") }.isFailure)
            return
        }
        command("remote")
        await("running")
        request('M', "remove-valkey", expected = 404)
        request('M', "deploy-unknown", expected = 404)
        request('M', "start-valkey", expected = 409)
        request('M', "deploy-valkey", byteArrayOf(0), 404)
        val state = request('M', "deploy-valkey", expected = 200)
        check(org.json.JSONObject(state.decodeToString()).getString("active") == "valkey")
        request('M', "stop-caddy", expected = 409)
        val both = request('M', "deploy-caddy", expected = 200)
        check(org.json.JSONObject(both.decodeToString()).getJSONArray("running").join(",") == "\"valkey\",\"caddy\"")
        request('M', "start-caddy", expected = 409)
        request('P', "saved", byteArrayOf(42))
        request('W', "", byteArrayOf(7))
        request('M', "stop-valkey", expected = 200)
        request('G', "saved", expected = 404)
        check(request('R', "", expected = 200).single() == 7.toByte())
        request('M', "start-valkey", expected = 200)
        request('M', "stop-caddy", expected = 200)
        request('R', "", expected = 404)
        check(request('G', "saved", expected = 200).single() == 42.toByte())
        request('M', "start-caddy", expected = 200)
        check(request('R', "", expected = 200).single() == 7.toByte())
        command("stop")
        await("stopped")
        command("remote")
        await("running")
        request('M', "start-valkey", expected = 200)
        check(request('G', "saved", expected = 200).contentEquals(byteArrayOf(42)))
        request('M', "stop-valkey", expected = 200)
        request('G', "saved", expected = 404)
        command("stop")
        await("stopped")
        command("remove-valkey")
        command("remove-caddy")
    }

    @Test fun failedSecondDeployPreservesFirst() {
        if (ProotApp.bundled(context).isEmpty()) return
        command("remote")
        await("running")
        request('M', "deploy-valkey", expected = 200)
        request('P', "saved", byteArrayOf(12))
        val blocked = ProotApp.volume(context, UUID.fromString(id), "caddy")
        check(blocked.createNewFile())
        try {
            request('M', "deploy-caddy", expected = 502)
            check(request('G', "saved", expected = 200).single() == 12.toByte())
        } finally {
            check(blocked.delete())
        }
        request('M', "deploy-caddy", expected = 200)
        command("stop")
        await("stopped")
        command("remove-valkey")
        command("remove-caddy")
    }

    @Test fun concurrentLocalApps() {
        if (ProotApp.bundled(context).isEmpty()) return
        command("deploy-caddy")
        await("running")
        val other = WorkloadArgs().apply {
            device = UUID.randomUUID().toString()
            action = "deploy-valkey"
        }
        check(runCatching { WorkloadService.command(context, other) }.isFailure)
        request('M', "deploy-valkey", expected = 404)
        command("deploy-valkey")
        await("running")
        check(WorkloadService.current.running == listOf("caddy", "valkey"))
        val pool = java.util.concurrent.Executors.newFixedThreadPool(2)
        try {
            val requests = listOf(
                pool.submit {
                    repeat(50) {
                        val value = "store-$it".toByteArray()
                        request('P', "key", value)
                        check(request('G', "key", expected = 200).contentEquals(value))
                    }
                },
                pool.submit {
                    repeat(50) {
                        val value = "site-$it".toByteArray()
                        request('W', "", value)
                        check(request('R', "", expected = 200).contentEquals(value))
                    }
                }
            )
            requests.forEach { it.get(60, java.util.concurrent.TimeUnit.SECONDS) }
        } finally {
            pool.shutdownNow()
        }
        command("stop-caddy")
        await("running")
        check(WorkloadService.current.running == listOf("valkey"))
        check(request('G', "key", expected = 200).decodeToString() == "store-49")
        command("stop-valkey")
        await("stopped")
        command("remove-valkey")
        command("remove-caddy")
    }

    @Test fun remoteAlpineLifecycle() {
        if (!LinuxJobs.available(context)) return
        command("linux")
        await("running")
        request('M', "stop-alpine", expected = 404)
        command("stop")
        await("stopped")
        command("remote")
        await("running")
        fun enabled(action: String) = org.json.JSONObject(
            request('M', action, expected = 200).decodeToString()
        ).getBoolean("alpineEnabled")
        check(!enabled("status"))
        request('M', "deploy-alpine", expected = 404)
        request('M', "start-alpine", byteArrayOf(1), 404)
        request('M', "stop-alpine", expected = 409)
        check(enabled("start-alpine"))
        request('M', "start-alpine", expected = 409)
        check(request('S', "", "b\na\n".toByteArray(), 200).decodeToString() == "a\nb\n")
        check(!enabled("stop-alpine"))
        request('S', "", expected = 404)
        check(!File(context.cacheDir, "linux-jobs").exists())
        check(enabled("start-alpine"))
        command("stop")
        await("stopped")
        check(!File(context.cacheDir, "linux-jobs").exists())
    }

    @Test fun alpineAlongsideRemoteApps() {
        if (ProotApp.bundled(context).isEmpty()) return
        command("remote")
        await("running")
        request('M', "deploy-valkey", expected = 200)
        request('M', "deploy-caddy", expected = 200)
        request('M', "linux", expected = 404)
        request('L', "", expected = 404)
        val other = WorkloadArgs().apply {
            device = UUID.randomUUID().toString()
            action = "linux"
        }
        check(runCatching { WorkloadService.command(context, other) }.isFailure)
        command("linux")
        await("running")
        check(WorkloadService.current.linuxEnabled && WorkloadService.current.name == "remote")
        check(runCatching { command("linux") }.isFailure)
        request('M', "stop-linux", expected = 404)
        val pool = java.util.concurrent.Executors.newFixedThreadPool(3)
        val start = java.util.concurrent.CyclicBarrier(3)
        try {
            val requests = List(3) { client ->
                pool.submit {
                    repeat(10) { i ->
                        start.await(5, java.util.concurrent.TimeUnit.SECONDS)
                        val data = "z$i\na$i\n".repeat(1000).toByteArray()
                        when (client) {
                            0 -> {
                                request('P', "item", data)
                                check(request('G', "item", expected = 200).contentEquals(data))
                            }
                            1 -> {
                                request('W', "", data)
                                check(request('R', "", expected = 200).contentEquals(data))
                            }
                            else -> check(request('L', "", data, 200).decodeToString().trim() == "2000")
                        }
                    }
                }
            }
            requests.forEach { it.get(60, java.util.concurrent.TimeUnit.SECONDS) }
        } finally {
            pool.shutdownNow()
        }
        command("stop-linux")
        await("running")
        check(!WorkloadService.current.linuxEnabled && !File(context.cacheDir, "linux-jobs").exists())
        request('L', "", expected = 404)
        check(request('R', "", expected = 200).contentEquals(request('G', "item", expected = 200)))
        command("linux")
        await("running")
        request('M', "stop-caddy", expected = 200)
        request('M', "stop-valkey", expected = 200)
        request('S', "", "b\na\n".toByteArray(), 200)
        command("stop")
        await("stopped")
        check(!File(context.cacheDir, "linux-jobs").exists())
        command("remove-valkey")
        command("remove-caddy")
    }

    @Test fun alpineFirstWithLocalAndRemoteApps() {
        if (ProotApp.bundled(context).isEmpty()) return
        command("linux")
        await("running")
        command("deploy-caddy")
        await("running")
        command("deploy-valkey")
        await("running")
        request('M', "status", expected = 404)
        request('W', "", byteArrayOf(9))
        request('P', "key", byteArrayOf(8))
        request('Z', "", byteArrayOf(7), 200)
        command("stop-caddy")
        await("running")
        command("stop-valkey")
        await("running")
        check(WorkloadService.current.name == "linux")
        command("remote")
        await("running")
        request('M', "start-valkey", expected = 200)
        check(request('G', "key", expected = 200).single() == 8.toByte())
        request('L', "", expected = 200)
        command("stop")
        await("stopped")
        command("remove-caddy")
        command("remove-valkey")
    }

    @Test fun concurrentAlpineJobs() {
        if (!LinuxJobs.available(context)) return
        command("linux")
        await("running")
        val work = File(context.cacheDir, "linux-jobs")
        val pool = java.util.concurrent.Executors.newFixedThreadPool(REQUEST_LIMIT)
        val start = java.util.concurrent.CyclicBarrier(REQUEST_LIMIT)
        var peak = 0
        try {
            repeat(5) { round ->
                val jobs = List(REQUEST_LIMIT) { index ->
                    pool.submit {
                        val tag = "$round-$index"
                        val lines = 2000 + index * 100 + round
                        val text = "z$tag\na$tag\n".repeat(lines).toByteArray()
                        start.await(5, java.util.concurrent.TimeUnit.SECONDS)
                        when {
                            round == 0 && index == 0 ->
                                request('Z', "", kotlin.random.Random(31).nextBytes(MAX_BYTES), 413)
                            index % 3 == 0 -> {
                                val gzip = request('Z', "", text, 200)
                                java.util.zip.GZIPInputStream(gzip.inputStream()).use {
                                    check(it.readBytes().contentEquals(text))
                                }
                            }
                            index % 3 == 1 -> check(request('L', "", text, 200).decodeToString().trim() == (2 * lines).toString())
                            else -> {
                                val expected = "a$tag\n".repeat(lines) + "z$tag\n".repeat(lines)
                                check(request('S', "", text, 200).decodeToString() == expected)
                            }
                        }
                    }
                }
                while (jobs.any { !it.isDone }) {
                    peak = maxOf(peak, work.list()!!.count { it.startsWith("job-") })
                    Thread.sleep(2)
                }
                jobs.forEach { it.get() }
                check(work.list()?.toList() == listOf("root"))
            }
            check(peak in 2..REQUEST_LIMIT) { "Expected overlapping Alpine jobs, saw $peak" }
        } finally {
            pool.shutdownNow()
        }
        command("stop")
        await("stopped")
        check(!work.exists())
    }

    @Test fun alpineJobs() {
        val mode = InstrumentationRegistry.getArguments().getString("linux")
        if (mode == "disabled" || (mode != "required" && !LinuxJobs.available(context))) {
            check(LinuxJobs.version(context) == null)
            check(runCatching { command("linux") }.exceptionOrNull() is IllegalStateException)
            check(!path.exists())
            return
        }
        check(LinuxJobs.version(context) == "5.1.107.95") { "Missing PRoot or loader" }
        command("linux")
        await("running")
        val text = "z\na\nb\n".toByteArray()
        check(request('L', "", text, 200).decodeToString().trim() == "3")
        check(request('S', "", text, 200).decodeToString() == "a\nb\nz\n")
        val blob = ByteArray(65536) { it.toByte() }
        val gzip = request('Z', "", blob, 200)
        java.util.zip.GZIPInputStream(gzip.inputStream()).use {
            check(it.readBytes().contentEquals(blob))
        }
        request('Z', "", kotlin.random.Random(22).nextBytes(65536), 413)
        request('S', "args", text, 404)
        request('H', "", text, 404)
        request('X', "", text, 404)
        check(File(context.cacheDir, "linux-jobs").list()?.toList() == listOf("root"))
        command("stop")
        await("stopped")
        check(!File(context.cacheDir, "linux-jobs").exists())
        command("linux")
        await("running")
        check(request('L', "", byteArrayOf(), 200).decodeToString().trim() == "0")
    }

    @Test fun backgroundStore() {
        val seconds = InstrumentationRegistry.getArguments().getString("duration")?.toInt() ?: 5
        require(seconds in 1..120)
        command("store")
        await("running")
        repeat(seconds) { index ->
            val payload = "sample-$index".toByteArray()
            request('P', "live", payload)
            Thread.sleep(1000)
            check(request('G', "live", expected = 200).contentEquals(payload))
        }
    }

    @Test fun checksumAndExpiry() {
        command("sha256", 2500)
        await("running")
        val result = request('H', "", "abc".toByteArray(), 200)
        check(result.decodeToString() == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        request('G', "blob", expected = 404)
        await("stopped")
    }
}
