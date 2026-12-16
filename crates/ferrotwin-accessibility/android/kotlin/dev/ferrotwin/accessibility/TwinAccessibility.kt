package dev.ferrotwin.accessibility

import android.accessibilityservice.AccessibilityButtonController
import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.GestureDescription
import android.app.Application
import android.animation.ObjectAnimator
import android.animation.ValueAnimator
import android.app.KeyguardManager
import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PixelFormat
import android.graphics.Rect
import android.graphics.RectF
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.provider.Settings
import android.util.Log
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.view.Choreographer
import android.view.Display
import android.view.View
import android.view.WindowManager
import android.view.accessibility.AccessibilityWindowInfo
import dev.ferrotwin.runtime.TwinRuntime
import java.io.ByteArrayOutputStream
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicLong
import uniffi.ferrotwin_accessibility.A11yAction
import uniffi.ferrotwin_accessibility.A11yBounds
import uniffi.ferrotwin_accessibility.A11yDeviceState
import uniffi.ferrotwin_accessibility.A11yError
import uniffi.ferrotwin_accessibility.A11yGesture
import uniffi.ferrotwin_accessibility.A11yGlobalAction
import uniffi.ferrotwin_accessibility.A11yImageFormat
import uniffi.ferrotwin_accessibility.A11yNode
import uniffi.ferrotwin_accessibility.A11yRead
import uniffi.ferrotwin_accessibility.A11yScreenshot
import uniffi.ferrotwin_accessibility.A11yShot
import uniffi.ferrotwin_accessibility.A11yTree
import uniffi.ferrotwin_accessibility.A11yWindow
import uniffi.ferrotwin_accessibility.A11yWindowKind
import uniffi.ferrotwin_accessibility.AccessibilityPlatform
import uniffi.ferrotwin_accessibility.accessibilityButtonPressed
import uniffi.ferrotwin_accessibility.accessibilityConnected
import uniffi.ferrotwin_accessibility.accessibilityGestureFinished
import uniffi.ferrotwin_accessibility.accessibilityScreenshotFinished
import uniffi.ferrotwin_accessibility.installAccessibilityPlatform

private const val TAG = "ferrotwin"

/** ferrotwin-accessibility on Android. The generated application class installs it at startup. */
object TwinAccessibility {
    internal lateinit var app: Application

    /** The bound service; null while the user has it off. */
    @Volatile internal var service: TwinAccessibilityService? = null

    /** Chosen by the app (set_readable: narrowed, or with `dynamic` any); null is every declared package. */
    @Volatile private var chosen: Set<String>? = null

    internal val changes = AtomicLong()

    private val mainHandler = Handler(Looper.getMainLooper())

    fun install(application: Application) {
        app = application
        installAccessibilityPlatform(Adapter)
    }

    internal fun declared(): List<String> =
        app.getString(R.string.ferrotwin_accessibility_packages).split(',').map { it.trim() }.filter { it.isNotEmpty() }

    /** ferrotwin.toml's `dynamic`: the app's choice may go past the declared packages. */
    internal fun dynamic(): Boolean = app.resources.getBoolean(R.bool.ferrotwin_accessibility_dynamic)

    private fun readable(): Set<String> = chosen ?: declared().toSet()

    /** Whether the service may copy this app's windows: a readable one, or this app's own. */
    internal fun reads(packageName: CharSequence?): Boolean {
        val name = packageName?.toString() ?: return false
        return name == app.packageName || name in readable()
    }

    /** Events only from what's readable. An empty list would mean every app, so it's never empty. */
    internal fun listenedPackages(): Array<String> = (readable() + app.packageName).toTypedArray()

    /**
     * The last few trees read: their nodes stay live for actions. A node of an older tree answers
     * Gone. Rust reads from any thread, so access is synchronized.
     */
    private class Kept(val packageName: String, val nodes: List<AccessibilityNodeInfo>, val copies: List<A11yNode>)

    private val kept = object : LinkedHashMap<Long, Kept>() {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<Long, Kept>?) = size > KEPT_TREES
    }
    private val nextTree = AtomicLong(1)

    private fun keep(tree: Kept): Long {
        val id = nextTree.getAndIncrement()
        synchronized(kept) { kept[id] = tree }
        return id
    }

    private fun kept(tree: Long): Kept? = synchronized(kept) { kept[tree] }

    internal fun forgetTrees() = synchronized(kept) { kept.clear() }

    private object Adapter : AccessibilityPlatform {
        override fun connected(): Boolean = service != null

        override fun openSettings(): Boolean {
            val component = ComponentName(app, TwinAccessibilityService::class.java).flattenToString()
            // The list of services, scrolled to this one where Settings honours the highlight key.
            val page = Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)
                .putExtra(":settings:fragment_args_key", component)
                .putExtra(":settings:show_fragment_args", Bundle().apply { putString(":settings:fragment_args_key", component) })
            return start(page)
        }

        override fun declaredPackages(): List<String> = declared()

        override fun dynamic(): Boolean = TwinAccessibility.dynamic()

        override fun setReadable(packages: List<String>) {
            chosen = packages.toSet()
            service?.applyInfo()
        }

        override fun windows(): List<A11yWindow> {
            val s = service ?: return emptyList()
            return runCatching { s.windows.map(::window) }.getOrElse {
                Log.w(TAG, "ferrotwin-accessibility: windows: $it")
                emptyList()
            }
        }

        override fun tree(windowId: Int): A11yRead {
            val s = service ?: return error(A11yError.NotEnabled)
            return runCatching {
                // Scrolling must not leave the system's node cache serving the previous tree.
                if (Build.VERSION.SDK_INT >= 34) s.clearCache()
                val windows = s.windows
                val window = windows.firstOrNull { it.id == windowId } ?: return error(A11yError.Gone)
                val root = window.root ?: return error(A11yError.Gone)
                val packageName = root.packageName?.toString().orEmpty()
                if (!reads(packageName)) return error(A11yError.NotReadable(packageName))
                val nodes = ArrayList<AccessibilityNodeInfo>()
                val copies = ArrayList<A11yNode>()
                val truncated = copy(root, null, 0, nodes, copies)
                // The app's own windows. Android leaves the edge glow out of getWindows() (it takes no
                // touches), but should a version list it, it covers everything and hides nothing.
                val own = windows
                    .filter { it.type != AccessibilityWindowInfo.TYPE_ACCESSIBILITY_OVERLAY }
                    .filter { it.root?.packageName?.toString() == app.packageName }
                    .map { bounds(it) }
                val id = keep(Kept(packageName, nodes, copies))
                A11yRead.Tree(A11yTree(id.toULong(), windowId, packageName, copies, own, truncated))
            }.getOrElse { failed(it) }
        }

        override fun refresh(tree: ULong, node: UInt): A11yRead {
            if (service == null) return error(A11yError.NotEnabled)
            val held = kept(tree.toLong()) ?: return error(A11yError.Gone)
            val i = node.toInt()
            val live = held.nodes.getOrNull(i) ?: return error(A11yError.Gone)
            return runCatching {
                if (Build.VERSION.SDK_INT >= 34) service?.clearCache()
                if (!live.refresh()) return error(A11yError.Gone)
                val old = held.copies[i]
                A11yRead.Node(nodeOf(live, old.index, old.parent, old.depth))
            }.getOrElse { failed(it) }
        }

        override fun perform(tree: ULong, node: UInt, action: A11yAction): A11yError? {
            if (service == null) return A11yError.NotEnabled
            val held = kept(tree.toLong()) ?: return A11yError.Gone
            if (!reads(held.packageName)) return A11yError.NotReadable(held.packageName)
            val live = held.nodes.getOrNull(node.toInt()) ?: return A11yError.Gone
            return runCatching {
                val done = when (action) {
                    A11yAction.Click -> live.performAction(AccessibilityNodeInfo.ACTION_CLICK)
                    A11yAction.LongClick -> live.performAction(AccessibilityNodeInfo.ACTION_LONG_CLICK)
                    is A11yAction.SetText -> live.performAction(
                        AccessibilityNodeInfo.ACTION_SET_TEXT,
                        Bundle().apply { putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, action.text) },
                    )
                    A11yAction.ScrollForward -> live.performAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
                    A11yAction.ScrollBackward -> live.performAction(AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD)
                    A11yAction.Focus -> live.performAction(AccessibilityNodeInfo.ACTION_FOCUS)
                    A11yAction.ImeEnter -> Build.VERSION.SDK_INT >= 30 &&
                        live.performAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_IME_ENTER.id)
                }
                if (done) null else A11yError.Refused
            }.getOrElse { A11yError.Failed(it.toString()) }
        }

        override fun gesture(id: ULong, gesture: A11yGesture) {
            val s = service ?: return accessibilityGestureFinished(id, false)
            runCatching { s.perform(id, gesture) }.onFailure {
                Log.w(TAG, "ferrotwin-accessibility: gesture: $it")
                accessibilityGestureFinished(id, false)
            }
        }

        override fun globalAction(action: A11yGlobalAction): Boolean {
            val s = service ?: return false
            return s.performGlobalAction(
                when (action) {
                    A11yGlobalAction.BACK -> AccessibilityService.GLOBAL_ACTION_BACK
                    A11yGlobalAction.HOME -> AccessibilityService.GLOBAL_ACTION_HOME
                    A11yGlobalAction.RECENTS -> AccessibilityService.GLOBAL_ACTION_RECENTS
                    A11yGlobalAction.NOTIFICATIONS -> AccessibilityService.GLOBAL_ACTION_NOTIFICATIONS
                    A11yGlobalAction.QUICK_SETTINGS -> AccessibilityService.GLOBAL_ACTION_QUICK_SETTINGS
                },
            )
        }

        override fun deviceState(): A11yDeviceState = A11yDeviceState(
            screenOn = app.getSystemService(PowerManager::class.java)?.isInteractive ?: true,
            locked = app.getSystemService(KeyguardManager::class.java)?.isKeyguardLocked ?: false,
        )

        override fun changeCount(): ULong = changes.get().toULong()

        override fun edgeGlow(color: UInt?) {
            mainHandler.post { service?.glow(color?.toInt()) }
        }

        override fun screenshot(id: ULong, windowId: Int, maxLongEdge: UInt, format: A11yImageFormat) {
            fun answer(shot: A11yShot) = accessibilityScreenshotFinished(id, shot)
            val s = service ?: return answer(A11yShot.Error(A11yError.NotEnabled))
            if (Build.VERSION.SDK_INT < 30) return answer(A11yShot.Error(A11yError.Unavailable))
            runCatching { Screenshots.take(s, windowId, maxLongEdge.toInt(), format, ::answer) }.onFailure {
                Log.w(TAG, "ferrotwin-accessibility: screenshot: $it")
                answer(A11yShot.Error(A11yError.Failed(it.toString())))
            }
        }
    }

    private fun error(error: A11yError) = A11yRead.Error(error)

    private fun failed(cause: Throwable): A11yRead {
        Log.w(TAG, "ferrotwin-accessibility: $cause")
        return A11yRead.Error(A11yError.Failed(cause.toString()))
    }

    private fun start(intent: Intent): Boolean {
        val activity = TwinRuntime.activity
        return try {
            if (activity != null) activity.startActivity(intent) else app.startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            true
        } catch (e: ActivityNotFoundException) {
            false
        }
    }

    private fun bounds(window: AccessibilityWindowInfo): A11yBounds {
        val r = Rect().also(window::getBoundsInScreen)
        return A11yBounds(r.left, r.top, r.right, r.bottom)
    }

    private fun window(w: AccessibilityWindowInfo): A11yWindow {
        val packageName = w.root?.packageName?.toString()
        val kind = when (w.type) {
            AccessibilityWindowInfo.TYPE_APPLICATION -> A11yWindowKind.APPLICATION
            AccessibilityWindowInfo.TYPE_INPUT_METHOD -> A11yWindowKind.INPUT_METHOD
            AccessibilityWindowInfo.TYPE_SYSTEM -> A11yWindowKind.SYSTEM
            AccessibilityWindowInfo.TYPE_ACCESSIBILITY_OVERLAY -> A11yWindowKind.ACCESSIBILITY_OVERLAY
            AccessibilityWindowInfo.TYPE_SPLIT_SCREEN_DIVIDER -> A11yWindowKind.SPLIT_SCREEN_DIVIDER
            AccessibilityWindowInfo.TYPE_MAGNIFICATION_OVERLAY -> A11yWindowKind.MAGNIFICATION
            else -> A11yWindowKind.OTHER
        }
        return A11yWindow(
            id = w.id,
            kind = kind,
            layer = w.layer,
            packageName = packageName,
            title = w.title?.toString(),
            bounds = bounds(w),
            focused = w.isFocused,
            active = w.isActive,
            own = packageName == app.packageName,
            readable = reads(packageName),
        )
    }

    /** Depth first, root at 0. True when it stopped at a limit. */
    private fun copy(
        root: AccessibilityNodeInfo,
        parent: UInt?,
        depth: Int,
        nodes: MutableList<AccessibilityNodeInfo>,
        copies: MutableList<A11yNode>,
    ): Boolean {
        if (copies.size >= MAX_NODES) return true
        val index = copies.size.toUInt()
        nodes += root
        copies += nodeOf(root, index, parent, depth.toUInt())
        var truncated = false
        if (depth >= MAX_DEPTH) return root.childCount > 0
        for (i in 0 until root.childCount) {
            val child = root.getChild(i) ?: continue
            truncated = copy(child, index, depth + 1, nodes, copies) || truncated
        }
        return truncated
    }

    private fun nodeOf(n: AccessibilityNodeInfo, index: UInt, parent: UInt?, depth: UInt): A11yNode {
        val r = Rect().also(n::getBoundsInScreen)
        val visible = n.isVisibleToUser
        return A11yNode(
            index = index,
            parent = parent,
            depth = depth,
            // equals() and hashCode() are the window id and source node id: stable across reads.
            source = ((n.windowId.toLong() shl 32) or (n.hashCode().toLong() and 0xffffffffL)).toULong(),
            // A password field's text is never copied.
            text = if (n.isPassword) null else n.text?.toString(),
            hint = if (Build.VERSION.SDK_INT >= 26) n.hintText?.toString() else null,
            description = n.contentDescription?.toString(),
            viewId = n.viewIdResourceName,
            className = n.className?.toString(),
            bounds = A11yBounds(r.left, r.top, r.right, r.bottom),
            clickable = n.isClickable || n.actionList.contains(AccessibilityNodeInfo.AccessibilityAction.ACTION_CLICK),
            longClickable = n.isLongClickable,
            editable = n.isEditable,
            password = n.isPassword,
            scrollable = n.isScrollable,
            enabled = n.isEnabled,
            focused = n.isFocused,
            selected = n.isSelected,
            checked = n.isChecked,
            showingHint = Build.VERSION.SDK_INT >= 26 && n.isShowingHintText,
            visible = visible,
            // Rust adds "covered only by this app's own window" (A11yTree.own_windows).
            shown = visible,
        )
    }

    internal fun windowBounds(window: AccessibilityWindowInfo): A11yBounds = bounds(window)

    private const val KEPT_TREES = 4
    private const val MAX_DEPTH = 40
    private const val MAX_NODES = 5000
}

/** The service the user turns on. It only holds the connection; TwinAccessibility does the work. */
class TwinAccessibilityService : AccessibilityService() {
    private val button = object : AccessibilityButtonController.AccessibilityButtonCallback() {
        override fun onClicked(controller: AccessibilityButtonController) = accessibilityButtonPressed()
    }

    override fun onServiceConnected() {
        TwinAccessibility.service = this
        applyInfo()
        if (Build.VERSION.SDK_INT >= 26) accessibilityButtonController.registerAccessibilityButtonCallback(button)
        accessibilityConnected(true)
    }

    /**
     * The packages it listens to. The button's flag stays as the XML has it: Android decides from
     * the running service's flag what a press of the shortcut does, and without it a press turns
     * the service off.
     */
    internal fun applyInfo() {
        val info = serviceInfo ?: return
        info.packageNames = TwinAccessibility.listenedPackages()
        serviceInfo = info
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent) {
        if (TwinAccessibility.reads(event.packageName)) TwinAccessibility.changes.incrementAndGet()
    }

    override fun onInterrupt() = Unit

    override fun onUnbind(intent: Intent?): Boolean {
        disconnect()
        return super.onUnbind(intent)
    }

    override fun onDestroy() {
        disconnect()
        super.onDestroy()
    }

    private val main = Handler(Looper.getMainLooper())
    private var glow: EdgeGlow? = null

    /** A glow is up: read off the main thread, so a screenshot without one needn't wait for it. */
    @Volatile private var glowing = false

    /** Screenshots under way that hid the glow; it shows again when the last is in. */
    private var hiding = 0

    /** The edge glow in `color` (ARGB), or none. On the main thread. */
    internal fun glow(color: Int?) {
        val wm = getSystemService(WindowManager::class.java) ?: return
        if (color == null) {
            glow?.let { it.stop(); runCatching { wm.removeView(it) } }
            glow = null
            glowing = false
            return
        }
        val view = glow ?: run {
            val lp = WindowManager.LayoutParams(
                WindowManager.LayoutParams.MATCH_PARENT,
                WindowManager.LayoutParams.MATCH_PARENT,
                WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
                WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE or
                    WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                    WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or
                    WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS,
                PixelFormat.TRANSLUCENT,
            )
            if (Build.VERSION.SDK_INT >= 30) {
                lp.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
            } else if (Build.VERSION.SDK_INT >= 28) {
                lp.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
            }
            val v = EdgeGlow(this)
            if (hiding > 0) v.visibility = View.INVISIBLE
            // Not shown (and nothing animating) unless the window was added.
            runCatching { wm.addView(v, lp) }.onFailure {
                Log.w(TAG, "ferrotwin-accessibility: edge glow: $it")
                return
            }
            glowing = true
            v.also { glow = it }
        }
        view.show(color)
    }

    /**
     * Runs `shoot` with the edge glow hidden, from the main thread; `shoot` calls its argument, on
     * any thread, once the screenshot is in. Without a glow `shoot` runs at once, on this thread.
     */
    internal fun withoutGlow(shoot: (shown: () -> Unit) -> Unit) {
        if (!glowing) return shoot {}
        main.post {
            val shown: () -> Unit = { main.post { if (--hiding == 0) glow?.visibility = View.VISIBLE } }
            if (glow == null) return@post shoot {}
            hiding++
            glow?.visibility = View.INVISIBLE
            // A few frames, so the display the shot copies no longer has it.
            val frames = Choreographer.getInstance()
            frames.postFrameCallback {
                frames.postFrameCallback { frames.postFrameCallback { shoot(shown) } }
            }
        }
    }

    private fun disconnect() {
        // This instance's own glow, whichever instance is current.
        glow(null)
        if (TwinAccessibility.service !== this) return
        TwinAccessibility.service = null
        TwinAccessibility.forgetTrees()
        if (Build.VERSION.SDK_INT >= 26) accessibilityButtonController.unregisterAccessibilityButtonCallback(button)
        accessibilityConnected(false)
    }

    /** A tap, or a drag whose finger then holds still (a second stroke continuing the first). */
    internal fun perform(id: ULong, gesture: A11yGesture) {
        fun done(completed: Boolean) = accessibilityGestureFinished(id, completed)
        fun dispatch(description: GestureDescription, then: () -> Unit) {
            val sent = dispatchGesture(description, object : GestureResultCallback() {
                override fun onCompleted(d: GestureDescription) = then()
                override fun onCancelled(d: GestureDescription) = done(false)
            }, null)
            if (!sent) done(false)
        }
        when (gesture) {
            is A11yGesture.Tap -> {
                val path = Path().apply { moveTo(gesture.x, gesture.y) }
                val stroke = GestureDescription.StrokeDescription(path, 0, gesture.durationMs.toLong().coerceAtLeast(1))
                dispatch(GestureDescription.Builder().addStroke(stroke).build()) { done(true) }
            }
            is A11yGesture.Drag -> {
                val path = Path().apply {
                    moveTo(gesture.fromX, gesture.fromY)
                    lineTo(gesture.toX, gesture.toY)
                }
                val holds = gesture.holdMs > 0u
                val move = GestureDescription.StrokeDescription(path, 0, gesture.durationMs.toLong().coerceAtLeast(1), holds)
                dispatch(GestureDescription.Builder().addStroke(move).build()) {
                    if (!holds) return@dispatch done(true)
                    val still = Path().apply { moveTo(gesture.toX, gesture.toY) }
                    val hold = move.continueStroke(still, 0, gesture.holdMs.toLong(), false)
                    dispatch(GestureDescription.Builder().addStroke(hold).build()) { done(true) }
                }
            }
        }
    }
}

/**
 * Screenshots of one readable window (Android 11+). On 14+ the window alone
 * (takeScreenshotOfWindow); on 11 to 13 the display (takeScreenshot), cut to the window, with every
 * window above it painted black, so no other app's pixels leave. Scaling and encoding run on
 * their own thread, never the UI thread.
 */
@android.annotation.TargetApi(30)
internal object Screenshots {
    private val worker = Executors.newSingleThreadExecutor { Thread(it, "ferrotwin-screenshot") }

    fun take(service: TwinAccessibilityService, windowId: Int, maxLongEdge: Int, format: A11yImageFormat, answer: (A11yShot) -> Unit) {
        val windows = service.windows
        val window = windows.firstOrNull { it.id == windowId } ?: return answer(A11yShot.Error(A11yError.Gone))
        val packageName = window.root?.packageName?.toString() ?: return answer(A11yShot.Error(A11yError.Gone))
        // Never another app's pixels: only a window the service may read.
        if (!TwinAccessibility.reads(packageName)) return answer(A11yShot.Error(A11yError.NotReadable(packageName)))
        val bounds = TwinAccessibility.windowBounds(window)
        val callback = object : AccessibilityService.TakeScreenshotCallback {
            override fun onSuccess(result: AccessibilityService.ScreenshotResult) {
                answer(
                    runCatching {
                        val hardware = result.hardwareBuffer
                        val wrapped = Bitmap.wrapHardwareBuffer(hardware, result.colorSpace)
                            ?: return@runCatching A11yShot.Error(A11yError.Failed("the screenshot had no pixels"))
                        val pixels = wrapped.copy(Bitmap.Config.ARGB_8888, true)
                        wrapped.recycle()
                        hardware.close()
                        val fromDisplay = Build.VERSION.SDK_INT < 34
                        val windowPixels = if (fromDisplay) cut(pixels, window, windows) else pixels
                        // On 11 to 13 a secure window comes back black rather than refused.
                        if (fromDisplay && allBlack(windowPixels)) return@runCatching A11yShot.Error(A11yError.SecureWindow)
                        encode(windowPixels, windowId, packageName, bounds, maxLongEdge, format, fromDisplay)
                    }.getOrElse {
                        Log.w(TAG, "ferrotwin-accessibility: screenshot: $it")
                        A11yShot.Error(A11yError.Failed(it.toString()))
                    },
                )
            }

            override fun onFailure(errorCode: Int) = answer(failure(errorCode))
        }
        if (Build.VERSION.SDK_INT >= 34) {
            service.takeScreenshotOfWindow(windowId, worker, callback)
        } else {
            // A display shot would have the edge glow in it (and a secure window's black framed by
            // it, so not all black): hidden while the shot is taken.
            service.withoutGlow { shown ->
                // On the main thread, or the caller's when no glow is up: a throw answers here.
                runCatching { service.takeScreenshot(Display.DEFAULT_DISPLAY, worker, object : AccessibilityService.TakeScreenshotCallback {
                    override fun onSuccess(result: AccessibilityService.ScreenshotResult) {
                        shown()
                        callback.onSuccess(result)
                    }

                    override fun onFailure(errorCode: Int) {
                        shown()
                        callback.onFailure(errorCode)
                    }
                }) }.onFailure {
                    shown()
                    Log.w(TAG, "ferrotwin-accessibility: screenshot: $it")
                    answer(A11yShot.Error(A11yError.Failed(it.toString())))
                }
            }
        }
    }

    private fun failure(code: Int): A11yShot = when (code) {
        AccessibilityService.ERROR_TAKE_SCREENSHOT_INTERVAL_TIME_SHORT -> A11yShot.TooSoon
        AccessibilityService.ERROR_TAKE_SCREENSHOT_SECURE_WINDOW -> A11yShot.Error(A11yError.SecureWindow)
        AccessibilityService.ERROR_TAKE_SCREENSHOT_INVALID_WINDOW -> A11yShot.Error(A11yError.Gone)
        // No canTakeScreenshot (ferrotwin.toml `screenshots = true` missing).
        AccessibilityService.ERROR_TAKE_SCREENSHOT_NO_ACCESSIBILITY_ACCESS -> A11yShot.Error(A11yError.Refused)
        else -> A11yShot.Error(A11yError.Failed("screenshot error $code"))
    }

    /** The window's part of a display shot, with every window above it that overlaps it painted black. */
    private fun cut(display: Bitmap, window: AccessibilityWindowInfo, windows: List<AccessibilityWindowInfo>): Bitmap {
        val r = Rect().also(window::getBoundsInScreen)
        r.intersect(0, 0, display.width, display.height)
        val canvas = Canvas(display)
        val black = Paint().apply { color = Color.BLACK }
        for (above in windows) {
            if (above.id == window.id || above.layer <= window.layer) continue
            // Android leaves the edge glow out of getWindows(), and take() hides it for the shot;
            // should a version list it anyway, it hides nothing: never black it out.
            if (above.type == AccessibilityWindowInfo.TYPE_ACCESSIBILITY_OVERLAY &&
                above.root?.packageName?.toString() == TwinAccessibility.app.packageName) continue
            val a = Rect().also(above::getBoundsInScreen)
            if (Rect.intersects(a, r)) canvas.drawRect(a, black)
        }
        val out = Bitmap.createBitmap(display, r.left, r.top, r.width().coerceAtLeast(1), r.height().coerceAtLeast(1))
        if (out !== display) display.recycle()
        return out
    }

    /** Every sampled pixel black: how a secure window shows in a display shot. */
    private fun allBlack(bitmap: Bitmap): Boolean {
        val stepX = (bitmap.width / 24).coerceAtLeast(1)
        val stepY = (bitmap.height / 48).coerceAtLeast(1)
        for (y in 0 until bitmap.height step stepY) for (x in 0 until bitmap.width step stepX) {
            if (bitmap.getPixel(x, y) and 0xffffff != 0) return false
        }
        return true
    }

    private fun encode(
        pixels: Bitmap,
        windowId: Int,
        packageName: String,
        bounds: A11yBounds,
        maxLongEdge: Int,
        format: A11yImageFormat,
        fromDisplay: Boolean,
    ): A11yShot {
        val long = maxOf(pixels.width, pixels.height)
        val scaled = if (long > maxLongEdge) {
            val k = maxLongEdge.toFloat() / long
            Bitmap.createScaledBitmap(pixels, (pixels.width * k).toInt().coerceAtLeast(1), (pixels.height * k).toInt().coerceAtLeast(1), true)
                .also { if (it !== pixels) pixels.recycle() }
        } else {
            pixels
        }
        val bytes = ByteArrayOutputStream()
        when (format) {
            is A11yImageFormat.Jpeg -> scaled.compress(Bitmap.CompressFormat.JPEG, format.quality.toInt().coerceIn(1, 100), bytes)
            A11yImageFormat.Png -> scaled.compress(Bitmap.CompressFormat.PNG, 100, bytes)
        }
        val shot = A11yScreenshot(
            windowId = windowId,
            packageName = packageName,
            bytes = bytes.toByteArray(),
            format = format,
            width = scaled.width.toUInt(),
            height = scaled.height.toUInt(),
            bounds = bounds,
            fromDisplay = fromDisplay,
        )
        scaled.recycle()
        return A11yShot.Image(shot)
    }
}

/**
 * A glow around the screen's edge that breathes slowly: rings fading inward from the edge, with
 * the screen's rounded corners. Drawn only; it takes no touches.
 */
internal class EdgeGlow(context: Context) : View(context) {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
    private val density = context.resources.displayMetrics.density
    private var color = Color.TRANSPARENT

    // The breath is the view's alpha, so the rings are drawn once, not every frame.
    private val breath = ObjectAnimator.ofFloat(this, View.ALPHA, 0.55f, 1f).apply {
        duration = 1400
        repeatMode = ValueAnimator.REVERSE
        repeatCount = ValueAnimator.INFINITE
    }

    init {
        // Nothing here for TalkBack or any service to read.
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
    }

    fun show(color: Int) {
        if (color != this.color) {
            this.color = color
            invalidate()
        }
        if (!breath.isStarted) breath.start()
    }

    fun stop() = breath.cancel()

    // The rings barely overlap: no offscreen layer for the alpha every frame.
    override fun hasOverlappingRendering() = false

    override fun onDraw(canvas: Canvas) {
        val rings = 10
        val ring = 2.2f * density
        val corner = 36f * density
        paint.strokeWidth = ring
        val box = RectF()
        for (i in 0 until rings) {
            val fade = 1f - i.toFloat() / rings
            val alpha = (Color.alpha(color) * fade * fade).toInt().coerceIn(0, 255)
            paint.color = Color.argb(alpha, Color.red(color), Color.green(color), Color.blue(color))
            val inset = ring * (i + 0.5f)
            box.set(inset, inset, width - inset, height - inset)
            val r = (corner - inset).coerceAtLeast(0f)
            canvas.drawRoundRect(box, r, r, paint)
        }
    }
}
