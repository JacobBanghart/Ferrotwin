package dev.ferrotwin.web

import android.annotation.SuppressLint
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.content.MutableContextWrapper
import android.graphics.Bitmap
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.ViewGroup
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebSettings as AndroidWebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.webkit.JavaScriptReplyProxy
import androidx.webkit.ScriptHandler
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import dev.ferrotwin.runtime.TwinRuntime
import org.json.JSONObject
import uniffi.ferrotwin_web.WebContent
import uniffi.ferrotwin_web.WebEvent
import uniffi.ferrotwin_web.WebSettings
import uniffi.ferrotwin_web.webAttached
import uniffi.ferrotwin_web.webEvent

/**
 * An embedded web view, by name: `Native("TwinWebView", web: "article", height: 480)`. What it shows
 * and how it behaves come from Rust (ferrotwin_web::load, configure), keyed by `web`. No label of
 * its own: TalkBack reads the page, which its title names.
 */
@Composable
fun TwinWebView(web: String, height: Double = 320.0, modifier: Modifier = Modifier) {
    // A new generation (the page's process died) is a new view.
    key(web, TwinWebViews.generation(web)) {
        AndroidView(
            factory = { context -> TwinWebViews.view(web, context) },
            modifier = modifier.fillMaxWidth().height(height.dp),
        )
    }
}

/**
 * The views, one per name, kept until Rust releases them: a recreated activity (rotation, dark
 * mode) gets the same WebView back, its page and history as they were, through a context wrapper
 * whose base is swapped to the new activity. Everything here runs on the main thread.
 */
internal object TwinWebViews {
    private enum class Navigation { NONE, APP, TAP }

    private val main = Handler(Looper.getMainLooper())
    private val views = HashMap<String, Held>()
    private val generations = mutableStateMapOf<String, Int>()

    /** Name of the listener's object in the page, which the shim wraps as window.ferrotwin. */
    private const val BRIDGE = "ferrotwinBridge"
    /** The shim's first message, which gives the adapter the page's reply proxy. */
    private const val READY = "\u0000ferrotwin:ready"
    /** Messages kept for a page whose shim hasn't said it's ready (one that has no bridge never will). */
    private const val MAX_PENDING = 64

    private class Held(val web: String, val view: WebView, val wrapper: MutableContextWrapper) {
        var settings: WebSettings = WebSettings(javascript = true, bridgeOrigins = emptyList(), allowedHosts = emptyList())
        var reply: JavaScriptReplyProxy? = null
        /** Messages for the page before its shim said it's ready. */
        val pending = ArrayList<String>()
        var shim: ScriptHandler? = null
        var bridged: Set<String> = emptySet()
        /** The main frame failed since the page started: no Finished for it (iOS has none). */
        var failed = false
        /** Who started the navigation under way, until its page shows: a server's redirect to
         *  another host is followed for the app's own, handed to the browser for a tap's. */
        var navigation = Navigation.NONE
    }

    fun generation(web: String): Int = generations[web] ?: 0

    fun view(web: String, context: Context): WebView {
        views[web]?.let { held ->
            // Out of the old parent first: that detaches it, which points the wrapper at the application.
            (held.view.parent as? ViewGroup)?.removeView(held.view)
            held.wrapper.baseContext = context
            return held.view
        }
        val wrapper = MutableContextWrapper(context)
        val view = WebView(wrapper)
        val held = Held(web, view, wrapper)
        views[web] = held
        view.settings.apply {
            allowFileAccess = false
            allowContentAccess = false
            mixedContentMode = AndroidWebSettings.MIXED_CONTENT_NEVER_ALLOW
            domStorageEnabled = true
        }
        view.webViewClient = Client(held)
        view.addOnAttachStateChangeListener(object : android.view.View.OnAttachStateChangeListener {
            override fun onViewAttachedToWindow(v: android.view.View) {
                (v.parent as? android.view.View)?.let { wrapper.baseContext = it.context }
                view.onResume()
            }

            // Off screen: paused (onPause: what the WebView can, such as video and animations;
            // not the page's scripts), and holding the application, not an activity that may be gone.
            override fun onViewDetachedFromWindow(v: android.view.View) {
                view.onPause()
                wrapper.baseContext = wrapper.applicationContext
            }
        })
        // The settings and the page, now that there's a view for them.
        webAttached(web)
        return view
    }

    fun post(block: () -> Unit) {
        if (Looper.myLooper() == Looper.getMainLooper()) block() else main.post(block)
    }

    @SuppressLint("SetJavaScriptEnabled", "RequiresFeature")
    fun configure(web: String, settings: WebSettings) = post {
        val held = views[web] ?: return@post
        held.settings = settings
        held.view.settings.javaScriptEnabled = settings.javascript
        // The bridge for the listed origins alone (never addJavascriptInterface, which every frame
        // and origin sees). A change applies to pages loaded after it: the page showing keeps the
        // object it has, whose listener is gone.
        val origins = settings.bridgeOrigins.toSet()
        if (origins == held.bridged) return@post
        if (held.bridged.isNotEmpty()) {
            WebViewCompat.removeWebMessageListener(held.view, BRIDGE)
            held.shim?.remove()
            held.shim = null
            held.bridged = emptySet()
        }
        held.reply = null
        held.pending.clear()
        if (origins.isEmpty()) return@post
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER) ||
            !WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)
        ) {
            Log.w("ferrotwin", "This WebView has no web message listener: $web has no bridge")
            return@post
        }
        try {
            WebViewCompat.addWebMessageListener(held.view, BRIDGE, origins) { _, message, origin, isMainFrame, reply ->
                if (!isMainFrame) return@addWebMessageListener
                val text = message.data ?: return@addWebMessageListener
                if (text == READY) {
                    held.reply = reply
                    held.pending.forEach(reply::postMessage)
                    held.pending.clear()
                    return@addWebMessageListener
                }
                webEvent(web, WebEvent.Message(origin.toString().trimEnd('/'), text))
            }
            held.shim = WebViewCompat.addDocumentStartJavaScript(held.view, SHIM, origins)
            held.bridged = origins
        } catch (e: IllegalArgumentException) {
            // Rust checked each origin; a rule the WebView still refuses means no bridge, not a crash.
            Log.w("ferrotwin", "$web's bridge_origins refused: no bridge", e)
            WebViewCompat.removeWebMessageListener(held.view, BRIDGE)
        }
    }

    fun load(web: String, content: WebContent) = post {
        val held = views[web] ?: return@post
        held.navigation = Navigation.APP
        when (content) {
            is WebContent.Url -> held.view.loadUrl(content.url)
            // The base URL as the history URL too, so the page's events name it, not about:blank.
            is WebContent.Html -> held.view.loadDataWithBaseURL(content.baseUrl, content.html, "text/html", "utf-8", content.baseUrl)
        }
    }

    fun reload(web: String) = post {
        val held = views[web] ?: return@post
        held.navigation = Navigation.APP
        held.view.reload()
    }

    fun goBack(web: String): Boolean {
        if (Looper.myLooper() != Looper.getMainLooper()) {
            Log.w("ferrotwin", "go_back for $web off the UI thread: not going back")
            return false
        }
        val view = views[web]?.view ?: return false
        if (!view.canGoBack()) return false
        view.goBack()
        return true
    }

    fun postMessage(web: String, message: String) = post {
        val held = views[web] ?: return@post
        val reply = held.reply
        when {
            reply != null -> reply.postMessage(message)
            // Rust sends once the page has finished; the shim's hello may come a moment later.
            held.pending.size < MAX_PENDING -> held.pending.add(message)
            else -> Log.w("ferrotwin", "A message for $web dropped: its page hasn't a bridge")
        }
    }

    fun release(web: String) = post {
        val held = views.remove(web) ?: return@post
        (held.view.parent as? ViewGroup)?.removeView(held.view)
        held.view.destroy()
    }

    private class Client(val held: Held) : WebViewClient() {
        val web get() = held.web

        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
            if (!request.isForMainFrame) return false
            val url = request.url
            val scheme = url.scheme?.lowercase()
            val isWeb = scheme == "https" || scheme == "http"
            if (isWeb && url.host?.lowercase() in held.settings.allowedHosts) {
                if (!request.isRedirect) held.navigation = if (request.hasGesture()) Navigation.TAP else Navigation.NONE
                return false
            }
            // A server's redirect of the app's own load (example.com to www.example.com): here.
            if (isWeb && request.isRedirect && held.navigation == Navigation.APP) return false
            // Only a tap leaves the view, a redirect of a tapped link with it: a page doesn't send
            // the user elsewhere by itself.
            val tapped = request.hasGesture() || (request.isRedirect && held.navigation == Navigation.TAP)
            if (!tapped) {
                Log.w("ferrotwin", "$web: not following $url, which no tap asked for")
                return true
            }
            // Elsewhere: the system's app for it (the browser for a web page), outside this view.
            try {
                val context = TwinRuntime.activity ?: view.context
                context.startActivity(Intent(Intent.ACTION_VIEW, url).addCategory(Intent.CATEGORY_BROWSABLE).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            } catch (e: ActivityNotFoundException) {
                Log.w("ferrotwin", "Nothing opens $url", e)
            } catch (e: RuntimeException) {
                Log.w("ferrotwin", "Opening $url failed", e)
            }
            webEvent(web, WebEvent.LeftForBrowser(url.toString()))
            return true
        }

        override fun onPageStarted(view: WebView, url: String, favicon: Bitmap?) {
            held.navigation = Navigation.NONE
            held.reply = null
            held.pending.clear()
            held.failed = false
            webEvent(web, WebEvent.Started(url))
        }

        override fun onPageFinished(view: WebView, url: String) {
            if (held.failed) return
            webEvent(web, WebEvent.Finished(url, view.title?.takeIf { it.isNotEmpty() }))
        }

        override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
            if (!request.isForMainFrame) return
            held.failed = true
            held.navigation = Navigation.NONE
            webEvent(web, WebEvent.Failed(request.url.toString(), error.description.toString()))
        }

        /** The page's process died (memory, most often): a new view, which loads the page again. */
        override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
            val url = view.url.orEmpty()
            if (views[web] === held) {
                views.remove(web)
                generations[web] = generation(web) + 1
            }
            (view.parent as? ViewGroup)?.removeView(view)
            view.destroy()
            webEvent(web, WebEvent.Failed(url, "The page's process ended"))
            return true
        }
    }

    /**
     * window.ferrotwin over the listener's object, the same in the page on both platforms:
     * postMessage(string), and onmessage(string) for what the app sends. The main frame only (the
     * listener's object is in a listed origin's frames too, and the adapter drops what they send).
     * Its first message hands the adapter the reply proxy.
     */
    private val SHIM = """
        (function () {
          var bridge = window.$BRIDGE;
          if (window.top !== window || !bridge || window.ferrotwin) return;
          var api = { onmessage: null, postMessage: function (m) { bridge.postMessage(String(m)); } };
          bridge.onmessage = function (event) { if (typeof api.onmessage === 'function') api.onmessage(event.data); };
          Object.defineProperty(window, 'ferrotwin', { value: api });
          bridge.postMessage(${JSONObject.quote(READY)});
        })();
    """.trimIndent()
}
