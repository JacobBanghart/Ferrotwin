// The device half of the crossings benchmark (docs/spikes/batched-crossings.md): times what the
// generated store costs on the main thread, where the app's stores live, in batches of ~20 ms
// posted one after another, and logs one line per probe (tag twinui, "bench crossings").
package dev.twinui.crossings

import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import kotlinx.coroutines.delay
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import java.util.Locale
import uniffi.crossings.CrossingsModel

@Composable
fun CrossingsBench(modifier: Modifier = Modifier) {
    var status by remember { mutableStateOf("Bench: not run") }
    // Starts itself once the first frames are out, so a script needs only to launch the app.
    LaunchedEffect(Unit) {
        delay(3_000)
        CrossingsBenchRun.start { status = it }
    }
    Row(modifier) {
        TextButton(onClick = { CrossingsBenchRun.start { status = it } }, modifier = Modifier.testTag("crossings-bench")) { Text("Bench") }
        Text(status, modifier = Modifier.testTag("crossings-status"))
    }
}

private const val BATCHES = 15
private const val BATCH_NS = 20_000_000L

object CrossingsBenchRun {
    private val handler = Handler(Looper.getMainLooper())
    private var running = false
    /** Keeps results alive so the JIT can't drop the calls. */
    @Volatile private var sink = 0L
    private val results = mutableListOf<String>()

    private class Probe(val name: String, val setup: () -> Unit = {}, val body: (Int) -> Unit)

    fun start(done: (String) -> Unit) {
        if (running) return
        running = true
        done("Bench: running")
        results.clear()
        val store = CrossingsStore(CrossingsModel())
        val probes = listOf(
            Probe("model") { sink += CrossingsModel().hashCode() },
            Probe("store") { sink += CrossingsStore(CrossingsModel()).title.length },
            Probe("nothing") { store.model.nothing() },
            Probe("one") { store.model.bumpOne() },
            Probe("eight") { store.model.bumpEight() },
            Probe("key") { store.model.setDraft("draft $it") },
            Probe("two") { store.model.bumpTwo() },
            Probe("setnote") { store.model.setNote("note $it") },
            Probe("key2") { store.model.setDraft("draft $it") },
            Probe("rows10") { store.model.rows10() },
            Probe("rows100") { store.model.rows100() },
            Probe("rows1k") { store.model.rows1k() },
            Probe("toggle1k", setup = { store.model.rows1k() }) { store.model.toggle((it % 1000).toUInt()) },
        )
        run(probes, 0) {
            running = false
            done("Bench: done")
            Log.i("twinui", "bench crossings done")
        }
    }

    private fun line(text: String) = Log.i("twinui", "bench crossings $text")

    private fun run(probes: List<Probe>, at: Int, finished: () -> Unit) {
        if (at == probes.size) return finished()
        val p = probes[at]
        p.setup()
        // Calibrate (and warm up): grow the batch until it takes ~10 ms, then size it for ~20.
        var count = 1
        var dt: Long
        while (true) {
            val t = System.nanoTime()
            for (i in 0 until count) p.body(i)
            dt = System.nanoTime() - t
            if (dt >= BATCH_NS / 2 || count >= 1 shl 20) break
            count *= 2
        }
        count = maxOf(1, (count.toLong() * BATCH_NS / maxOf(dt, 1L)).toInt())
        val perCall = DoubleArray(BATCHES)
        var base = count
        fun batch(k: Int) {
            handler.post {
                val t = System.nanoTime()
                for (i in 0 until count) p.body(base + i)
                perCall[k] = (System.nanoTime() - t).toDouble() / count
                base += count
                if (k + 1 < BATCHES) {
                    batch(k + 1)
                } else {
                    perCall.sort()
                    line("${p.name} median_ns=${fmt(perCall[BATCHES / 2])} min_ns=${fmt(perCall[0])} calls=$count")
                    run(probes, at + 1, finished)
                }
            }
        }
        batch(0)
    }

    private fun fmt(v: Double) = String.format(Locale.US, "%.0f", v)
}
