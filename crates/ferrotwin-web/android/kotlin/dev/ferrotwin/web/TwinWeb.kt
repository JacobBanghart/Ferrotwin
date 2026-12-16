package dev.ferrotwin.web

import android.app.Application
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.browser.customtabs.CustomTabsClient
import androidx.browser.customtabs.CustomTabsIntent
import dev.ferrotwin.runtime.TwinRuntime
import uniffi.ferrotwin_web.WebClosed
import uniffi.ferrotwin_web.WebError
import uniffi.ferrotwin_web.WebPlatform
import uniffi.ferrotwin_web.browseFailed
import uniffi.ferrotwin_web.browseFinished
import uniffi.ferrotwin_web.installWebPlatform

/**
 * ferrotwin-web on Android: a Custom Tab over the activity in front, in the browser the user
 * chose that has them (Chrome, Firefox, Samsung Internet, Edge). Where none has them, the browser
 * itself (ACTION_VIEW). Either way it answers HandedOff as it opens: Custom Tabs report no
 * closing. Everything here runs on the main thread.
 */
object TwinWeb {
    private lateinit var application: Application
    private val main = Handler(Looper.getMainLooper())

    fun install(application: Application) {
        this.application = application
        installWebPlatform(Adapter)
    }

    private object Adapter : WebPlatform {
        override fun browse(id: ULong, url: String) {
            main.post {
                val error = try {
                    show(Uri.parse(url))
                } catch (e: ActivityNotFoundException) {
                    Log.w("ferrotwin", "Nothing shows $url", e)
                    WebError.Unavailable
                } catch (e: RuntimeException) {
                    WebError.Failed(e.toString())
                }
                if (error == null) browseFinished(id, WebClosed.HANDED_OFF) else browseFailed(id, error)
            }
        }

        /** Shows the page; the error that stopped it, if one did. */
        private fun show(uri: Uri): WebError? {
            // A Custom Tab belongs to the task it's started from: without an activity it would open
            // in a task of its own, outside the app, which is what links' open is for.
            val activity = TwinRuntime.activity ?: return WebError.Unavailable
            // The user's default browser if it has Custom Tabs, else any that has them.
            val browser = CustomTabsClient.getPackageName(activity, null)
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
    }
}
