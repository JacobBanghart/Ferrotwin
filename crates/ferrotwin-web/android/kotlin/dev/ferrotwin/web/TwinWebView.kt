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
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebSettings as AndroidWebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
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
    AndroidView(
        factory = { context -> TwinWebViews.view(web, context) },
        modifier = modifier.fillMaxWidth().height(height.dp),
    )
}

/**
 * The views, one per name, kept until Rust releases them: a recreated activity (rotation, dark
 * mode) gets the same WebView back, its page and history as they were, through a context wrapper
 * whose base is swapped to the new activity. Everything here runs on the main thread.
 */
internal object TwinWebViews {
    private val main = Handler(Looper.getMainLooper())
    private val views = HashMap<String, Held>()

    /** Name of the listener's object in the page, which the shim wraps as window.ferrotwin. */
    private const val BRIDGE = "ferrotwinBridge"
    /** The shim's first message, which gives the adapter the page's reply proxy. */
    private const val READY = "\u0000ferrotwin:ready"

    private class Held(val view: WebView, val wrapper: MutableContextWrapper) {
        var settings: WebSettings = WebSettings(javascript = true, bridgeOrigins = emptyList(), allowedHosts = emptyList())
        var reply: JavaScriptReplyProxy? = null
        /** Messages for the page before its shim said it's ready. */
        val pending = ArrayList<String>()
        var shim: ScriptHandler? = null
        var bridged: Set<String> = emptySet()
    }

    fun view(web: String, context: Context): WebView {
        views[web]?.let { held ->
            held.wrapper.baseContext = context
            (held.view.parent as? ViewGroup)?.removeView(held.view)
            return held.view
        }
        val wrapper = MutableContextWrapper(context)
        val view = WebView(wrapper)
        val held = Held(view, wrapper)
        views[web] = held
        view.settings.apply {
            allowFileAccess = false
            allowContentAccess = false
            mixedContentMode = AndroidWebSettings.MIXED_CONTENT_NEVER_ALLOW
            domStorageEnabled = true
        }
        view.webViewClient = Client(web, held)
        // Off screen (the activity gone), the view holds the application, not the old activity.
        view.addOnAttachStateChangeListener(object : android.view.View.OnAttachStateChangeListener {
            override fun onViewAttachedToWindow(v: android.view.View) {}
            override fun onViewDetachedFromWindow(v: android.view.View) {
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
        // The bridge for the listed origins alone: the listener's object and the shim exist only in
        // their frames (never addJavascriptInterface, which every frame and origin sees).
        val origins = settings.bridgeOrigins.toSet()
        if (origins == held.bridged) return@post
        if (held.bridged.isNotEmpty()) {
            WebViewCompat.removeWebMessageListener(held.view, BRIDGE)
            held.shim?.remove()
            held.shim = null
            held.bridged = emptySet()
        }
        held.reply = null
        if (origins.isEmpty()) return@post
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER) ||
            !WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)
        ) {
            Log.w("ferrotwin", "This WebView has no web message listener: $web has no bridge")
            return@post
        }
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
    }

    fun load(web: String, content: WebContent) = post {
        val held = views[web] ?: return@post
        when (content) {
            is WebContent.Url -> held.view.loadUrl(content.url)
            // The base URL as the history URL too, so the page's events name it, not about:blank.
            is WebContent.Html -> held.view.loadDataWithBaseURL(content.baseUrl, content.html, "text/html", "utf-8", content.baseUrl)
        }
    }

    fun reload(web: String) = post { views[web]?.view?.reload() }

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
        // Rust sends once the page has finished; the shim's hello may come a moment later.
        if (reply == null) held.pending.add(message) else reply.postMessage(message)
    }

    fun release(web: String) = post {
        val held = views.remove(web) ?: return@post
        (held.view.parent as? ViewGroup)?.removeView(held.view)
        held.view.destroy()
    }

    private class Client(val web: String, val held: Held) : WebViewClient() {
        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
            if (!request.isForMainFrame) return false
            val url = request.url
            val scheme = url.scheme?.lowercase()
            val host = url.host?.lowercase()
            if ((scheme == "https" || scheme == "http") && host != null && host in held.settings.allowedHosts) return false
            // Elsewhere: the system's app for it (the browser for a web page), outside this view.
            try {
                val context = TwinRuntime.activity ?: view.context
                context.startActivity(Intent(Intent.ACTION_VIEW, url).addCategory(Intent.CATEGORY_BROWSABLE).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            } catch (e: ActivityNotFoundException) {
                Log.w("ferrotwin", "Nothing opens $url", e)
            }
            webEvent(web, WebEvent.LeftForBrowser(url.toString()))
            return true
        }

        override fun onPageStarted(view: WebView, url: String, favicon: Bitmap?) {
            held.reply = null
            held.pending.clear()
            webEvent(web, WebEvent.Started(url))
        }

        override fun onPageFinished(view: WebView, url: String) {
            webEvent(web, WebEvent.Finished(url, view.title?.takeIf { it.isNotEmpty() }))
        }

        override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
            if (request.isForMainFrame) webEvent(web, WebEvent.Failed(request.url.toString(), error.description.toString()))
        }
    }

    /**
     * window.ferrotwin over the listener's object, the same in the page on both platforms:
     * postMessage(string), and onmessage(string) for what the app sends. Its first message hands the
     * adapter the reply proxy.
     */
    private val SHIM = """
        (function () {
          var bridge = window.$BRIDGE;
          if (!bridge || window.ferrotwin) return;
          var api = { onmessage: null, postMessage: function (m) { bridge.postMessage(String(m)); } };
          bridge.onmessage = function (event) { if (typeof api.onmessage === 'function') api.onmessage(event.data); };
          Object.defineProperty(window, 'ferrotwin', { value: api });
          bridge.postMessage(${JSONObject.quote(READY)});
        })();
    """.trimIndent()
}
