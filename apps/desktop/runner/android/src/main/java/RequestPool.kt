package ing.anima.runner

import android.net.LocalSocket
import java.io.Closeable
import java.io.IOException
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.RejectedExecutionException
import java.util.concurrent.SynchronousQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger

// No backlog of admitted writes. A refused socket becomes HTTP 503 in the link.
internal const val REQUEST_LIMIT = 6

internal class RequestPool(
    private val workload: Workloads,
    private val ended: () -> Boolean,
    private val constrained: () -> Boolean,
) : Closeable {
    private val workers = ThreadPoolExecutor(
        0, REQUEST_LIMIT, 30, TimeUnit.SECONDS, SynchronousQueue()
    )
    private val clients = ConcurrentHashMap.newKeySet<LocalSocket>()
    private val successes = AtomicInteger()
    val completed get() = successes.get()

    // Only the listener thread submits clients and initiates shutdown.
    fun submit(client: LocalSocket) {
        clients.add(client)
        try {
            workers.execute {
                try {
                    client.use {
                        val status = workload.handle(it, ended, constrained)
                        if (status in 200..299) successes.incrementAndGet()
                    }
                } catch (_: IOException) {
                    // Disconnected or timed out.
                } catch (_: IllegalArgumentException) {
                    // Invalid frame.
                } catch (failure: Exception) {
                    // Uncaught worker exceptions terminate the whole Android process.
                    android.util.Log.w("AnimaRunner", "Request failed: " + failure.javaClass.simpleName)
                } finally {
                    clients.remove(client)
                }
            }
        } catch (_: RejectedExecutionException) {
            clients.remove(client)
            client.close()
        }
    }

    override fun close() {
        workers.shutdown()
        for (client in clients) {
            runCatching { client.shutdownInput() }
            runCatching { client.shutdownOutput() }
        }
        // Workloads owns the processes and database until every handler is done.
        while (!workers.awaitTermination(1, TimeUnit.SECONDS)) continue
    }
}
