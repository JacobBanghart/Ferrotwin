package dev.twinui.runtime

import android.os.Handler
import android.os.Looper
import uniffi.twinui.MainLoop
import uniffi.twinui.taskRunMain

/**
 * The main thread, for twinui::task and the generated stores: what finished off it comes back
 * here, after whatever the main thread is doing (never inside an action).
 */
object TwinMain : MainLoop {
    private val handler = Handler(Looper.getMainLooper())

    fun isMain(): Boolean = Looper.myLooper() === Looper.getMainLooper()

    /** twinui::task::on_main: Rust has work queued for the main thread (after a background start). */
    override fun wake() {
        TwinStart.post { taskRunMain() }
    }

    /**
     * A store's change from another thread: adds [names] to [pending] and, if nothing is
     * posted yet, posts [refresh] with everything pending by the time it runs (a burst of
     * updates is one refresh).
     */
    /**
     * A store's change frame from another thread (the batched-crossings spike): queued in
     * [pending] and applied in order on the main thread, a burst in one post.
     */
    fun postFrame(pending: MutableList<ByteArray>, frame: ByteArray, apply: (List<ByteArray>) -> Unit) {
        val first = synchronized(pending) {
            val idle = pending.isEmpty()
            pending += frame
            idle
        }
        if (first) {
            handler.post {
                val all = synchronized(pending) { pending.toList().also { pending.clear() } }
                apply(all)
            }
        }
    }

    fun post(pending: MutableSet<String>, names: List<String>, refresh: (Collection<String>) -> Unit) {
        val first = synchronized(pending) {
            val idle = pending.isEmpty()
            pending += names
            idle
        }
        if (first) {
            handler.post {
                val all = synchronized(pending) { pending.toList().also { pending.clear() } }
                refresh(all)
            }
        }
    }
}
