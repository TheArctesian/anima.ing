package ing.anima.runner

import android.os.SystemClock
import android.util.Base64
import java.io.Closeable
import java.util.UUID
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import org.json.JSONArray
import org.json.JSONObject

// In-memory receipts belong to one worker session. Never evict a running job.
internal class AlpineQueue(private val linux: LinuxJobs) : Closeable {
    private class Job(val id: String, val steps: List<String>) {
        @Volatile var cancel = false
        var state = "running"
        var completed = 0
        var output = ""
        fun receipt() = JSONObject().put("id", id).put("steps", JSONArray(steps))
            .put("state", state).put("completed", completed).put("output", output)
    }

    private val history = mutableListOf<Job>()
    private val workers = Executors.newFixedThreadPool(2)

    @Synchronized fun snapshot() = JSONArray(history.map { it.receipt() })

    @Synchronized fun change(action: String, payload: ByteArray, paused: () -> Boolean): Int {
        if (action == "jobs") return if (payload.isEmpty()) 200 else 400
        val spec = runCatching { JSONObject(payload.toString(Charsets.UTF_8)) }.getOrNull() ?: return 400
        val id = spec.optString("id")
        if (runCatching { UUID.fromString(id).toString() }.getOrNull() != id) return 400
        val existing = history.find { it.id == id }
        if (action == "cancel-job") {
            if (existing == null || existing.state != "running") return 409
            existing.cancel = true
            return 200
        }
        if (action != "submit-job" || existing != null) return 409
        val array = spec.optJSONArray("steps") ?: return 400
        if (array.length() !in 1..16) return 400
        val steps = List(array.length()) { array.optString(it) }
        if (!steps.all { it in LinuxJobs.commands }) return 400
        val input = (spec.opt("input") as? String)?.toByteArray() ?: return 400
        if (input.size > 4096) return 413
        if (paused() || history.count { it.state == "running" } >= 2) return 503
        if (history.size == 8) history.removeAt(history.indexOfLast { it.state != "running" })
        val job = Job(id, steps)
        history.add(0, job)
        workers.execute {
            val result = try { execute(job, input, paused) } catch (_: Exception) { "failed" }
            synchronized(this) { job.state = if (job.cancel) "cancelled" else result }
        }
        return 200
    }

    private fun execute(job: Job, input: ByteArray, paused: () -> Boolean): String {
        val end = SystemClock.elapsedRealtime() + 15000
        var bytes = input
        for (step in job.steps) {
            val (code, output) = linux.runStep(step, bytes) {
                job.cancel || paused() || SystemClock.elapsedRealtime() >= end
            }
            if (SystemClock.elapsedRealtime() >= end || code == 504) return "timed out"
            if (code == 503) return "unavailable"
            if (code == 413 || (output?.size ?: 0) > 4096) return "output limit"
            if (code != 200 || output == null) return "failed"
            bytes = output
            synchronized(this) {
                if (job.cancel) return "cancelled"
                job.completed++
                job.output = Base64.encodeToString(bytes, Base64.NO_WRAP)
            }
        }
        return "succeeded"
    }

    override fun close() {
        synchronized(this) { history.forEach { it.cancel = true } }
        workers.shutdown()
        while (!workers.awaitTermination(1, TimeUnit.SECONDS)) continue
    }
}
