package dev.twinui.runtime

/**
 * A screen's change as one binary frame (twinui::frame, the batched-crossings spike): the
 * generated store reads the values in the order Rust wrote them, after each its id. Little-endian.
 */
class TwinFrame(private val bytes: ByteArray) {
    private var at = 0

    val seq: Long = long()
    val full: Boolean = bool()

    fun more(): Boolean = at < bytes.size

    fun id(): Int {
        val v = (bytes[at].toInt() and 0xff) or ((bytes[at + 1].toInt() and 0xff) shl 8)
        at += 2
        return v
    }

    fun bool(): Boolean = bytes[at++].toInt() != 0

    fun int(): Int {
        val b = bytes
        val i = at
        at += 4
        return (b[i].toInt() and 0xff) or ((b[i + 1].toInt() and 0xff) shl 8) or
            ((b[i + 2].toInt() and 0xff) shl 16) or ((b[i + 3].toInt() and 0xff) shl 24)
    }

    fun uint(): UInt = int().toUInt()

    fun long(): Long = (int().toLong() and 0xffffffffL) or (int().toLong() shl 32)

    fun double(): Double = Double.fromBits(long())

    fun string(): String {
        val n = int()
        val s = String(bytes, at, n, Charsets.UTF_8)
        at += n
        return s
    }

    fun optString(): String? = if (bool()) string() else null

    /** A list's change applied to [current]: unchanged rows stay the same objects. */
    fun <T> patch(current: List<T>, item: (TwinFrame) -> T): List<T> {
        val reset = bool()
        val splices = int()
        if (reset) {
            val n = int() // a reset has no splices
            check(splices == 0)
            return ArrayList<T>(n).apply { repeat(n) { add(item(this@TwinFrame)) } }
        }
        if (splices == 0) {
            int() // and no items
            return current
        }
        val s = IntArray(splices * 3) { int() }
        val n = int()
        val items = ArrayList<T>(n).apply { repeat(n) { add(item(this@TwinFrame)) } }
        val list = ArrayList(current)
        var next = 0
        for (k in 0 until splices) {
            val at = s[k * 3]
            val remove = s[k * 3 + 1]
            val insert = s[k * 3 + 2]
            val add = items.subList(next, next + insert)
            next += insert
            if (remove == insert) {
                add.forEachIndexed { i, x -> list[at + i] = x }
            } else {
                list.subList(at, at + remove).clear()
                list.addAll(at, add)
            }
        }
        return list
    }
}

/** The batched-crossings spike's trace (builds generated with TWINUI_TRACE_CROSSINGS): a store's construction time. */
object TwinTrace {
    fun store(screen: String, t0: Long) {
        val us = (System.nanoTime() - t0) / 1000.0
        android.util.Log.i("twinui", "crossings ev=store screen=$screen us=${"%.1f".format(java.util.Locale.ROOT, us)}")
    }
}
