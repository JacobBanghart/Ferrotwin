package dev.ferrotwin.web

import android.app.ActivityManager
import android.app.Application
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.browser.customtabs.CustomTabsClient
import androidx.browser.customtabs.CustomTabsIntent
import androidx.browser.customtabs.CustomTabsService
import dev.ferrotwin.runtime.TwinRuntime
import uniffi.ferrotwin_web.WebClosed
import uniffi.ferrotwin_web.WebContent
import uniffi.ferrotwin_web.WebError
import uniffi.ferrotwin_web.WebPlatform
import uniffi.ferrotwin_web.WebSettings
import uniffi.ferrotwin_web.browseFailed
import uniffi.ferrotwin_web.browseFinished
import uniffi.ferrotwin_web.installWebPlatform

/**
 * ferrotwin-web on Android: a Custom Tab over the activity in front, in the user's default browser
 * if it has Custom Tabs, else in one that has them (Chrome, Firefox, Samsung Internet, Edge).
 * Where none has them, the browser itself (ACTION_VIEW). Either way it answers HandedOff as it
 * opens: Custom Tabs report no closing. Everything here runs on the main thread.
 *
 * The embedded view (TwinWebView) is in TwinWebView.kt; its calls from Rust go there.
 */
object TwinWeb {
    private val main = Handler(Looper.getMainLooper())

    fun install(application: Application) {
        installWebPlatform(Adapter)
    }

    private object Adapter : WebPlatform {
        override fun configure(web: String, settings: WebSettings) = TwinWebViews.configure(web, settings)
        override fun load(web: String, content: WebContent) = TwinWebViews.load(web, content)
        override fun reload(web: String) = TwinWebViews.reload(web)
        override fun goBack(web: String): Boolean = TwinWebViews.goBack(web)
        override fun postMessage(web: String, message: String) = TwinWebViews.postMessage(web, message)
        override fun release(web: String) = TwinWebViews.release(web)

        override fun browse(id: ULong, url: String) {
            main.post {
                val error = try {
                    show(Uri.parse(url))
                } catch (e: ActivityNotFoundException) {
                    Log.w("ferrotwin", "Nothing shows $url", e)
                    WebError.Unavailable
                } catch (e: RuntimeException) {
                    Log.w("ferrotwin", "Showing $url failed", e)
                    WebError.Failed(e.toString())
                }
                if (error == null) browseFinished(id, WebClosed.HANDED_OFF) else browseFailed(id, error)
            }
        }

        /** Shows the page; the error that stopped it, if one did. */
        private fun show(uri: Uri): WebError? {
            // A Custom Tab belongs to the task it's started from: without an activity in front it
            // would open in a task of its own, outside the app (what links' open is for), and from
            // the background Android 10 and later start nothing, without saying so.
            val activity = TwinRuntime.activity ?: return WebError.Unavailable
            if (!inFront()) return WebError.Unavailable
            // The default browser if it has Custom Tabs, else the first that has them (the
            // <queries> in this crate's manifest make them visible from Android 11).
            val withTabs = activity.packageManager
                .queryIntentServices(Intent(CustomTabsService.ACTION_CUSTOM_TABS_CONNECTION), 0)
                .map { it.serviceInfo.packageName }
            val browser = CustomTabsClient.getPackageName(activity, withTabs)
            if (browser == null) {
                activity.startActivity(Intent(Intent.ACTION_VIEW, uri).addCategory(Intent.CATEGORY_BROWSABLE))
                return null
            }
            val tab = CustomTabsIntent.Builder()
                .setShowTitle(true)
                .setColorScheme(CustomTabsIntent.COLOR_SCHEME_SYSTEM)
                .setShareState(CustomTabsIntent.SHARE_STATE_ON)
                .build()
            tab.intent.setPackage(browser)
            tab.launchUrl(activity, uri)
            return null
        }

        /** Whether the app is on screen (in front, or visible beside another), which TwinRuntime's activity alone doesn't say. */
        private fun inFront(): Boolean {
            val state = ActivityManager.RunningAppProcessInfo()
            ActivityManager.getMyMemoryState(state)
            return state.importance <= ActivityManager.RunningAppProcessInfo.IMPORTANCE_VISIBLE
        }
    }
}
