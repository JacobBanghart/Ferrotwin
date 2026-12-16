package dev.ferrotwin.share

import android.app.Application
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.ClipData
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.service.chooser.ChooserResult
import androidx.activity.result.ActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.FileProvider
import dev.ferrotwin.runtime.TwinResult
import uniffi.ferrotwin_share.ShareError
import uniffi.ferrotwin_share.ShareItem
import uniffi.ferrotwin_share.ShareOutcome
import uniffi.ferrotwin_share.SharePlatform
import uniffi.ferrotwin_share.installSharePlatform
import uniffi.ferrotwin_share.shareFailed
import uniffi.ferrotwin_share.shareFinished
import java.io.File

/**
 * ferrotwin-share on Android: the system's chooser over ACTION_SEND (ACTION_SEND_MULTIPLE for
 * several files), with files through this crate's FileProvider.
 *
 * Two things report back, in no fixed order: the chooser's activity result, which only says it
 * closed, and the broadcast [ChoiceReceiver] gets when the user picked an app (the chooser fills
 * in EXTRA_CHOSEN_COMPONENT, and from Android 15 EXTRA_CHOOSER_RESULT). A choice answers Shared
 * with the app's package at once; a close with no choice in [GRACE_MS] answers HandedOff (dismissed, or
 * before Android 15 the chooser's own Copy, which it didn't report). Everything here runs on
 * the main thread.
 */
object TwinShare {
    /** How long after the chooser closes a choice may still arrive. */
    private const val GRACE_MS = 500L

    private lateinit var chooser: TwinResult<Intent, ActivityResult>
    private lateinit var application: Application
    private val main = Handler(Looper.getMainLooper())

    /** The sheet that's up, and the app chosen in it if the broadcast came. */
    private var showing: Long? = null
    private var chosen: String? = null

    fun install(application: Application) {
        this.application = application
        chooser = TwinResult(application, "ferrotwin-share-chooser", ActivityResultContracts.StartActivityForResult()) { _, _ ->
            val id = showing ?: return@TwinResult
            if (chosen != null) return@TwinResult finish(id)
            main.postDelayed({ if (showing == id) finish(id) }, GRACE_MS)
        }
        installSharePlatform(Adapter)
    }

    /**
     * The receiver, with the app the user picked in sheet [id]: answered now, not when the chooser's
     * result comes, which Android forwards to the chosen app's screen when it opens in this task
     * (so it comes only once that screen closes). The result then finds nothing showing.
     */
    internal fun chose(id: Long, target: String?) {
        if (showing != id) return
        chosen = target ?: ""
        finish(id)
    }

    private fun finish(id: Long) {
        val target = chosen
        showing = null
        chosen = null
        shareFinished(id.toULong(), if (target != null) ShareOutcome.Shared(target.ifEmpty { null }) else ShareOutcome.HandedOff)
    }

    private object Adapter : SharePlatform {
        override fun cacheDir(): String = application.cacheDir.absolutePath

        override fun showShareSheet(id: ULong, item: ShareItem) {
            main.post {
                val error = runCatching { show(id.toLong(), item) }.getOrElse { ShareError.Failed(it.toString()) }
                if (error != null) shareFailed(id, error)
            }
        }

        /** Shows the chooser; the error that stopped it, if one did. */
        private fun show(id: Long, item: ShareItem): ShareError? {
            val uris = ArrayList<Uri>()
            for (file in item.files) {
                uris += try {
                    FileProvider.getUriForFile(application, "${application.packageName}.ferrotwin.share", File(file.path))
                } catch (e: IllegalArgumentException) {
                    return ShareError.NotShareable(file.path) // Not under the provider's paths.
                }
            }
            val text = listOfNotNull(item.text?.ifEmpty { null }, item.url?.ifEmpty { null }).joinToString("\n")
            val target = Intent(if (uris.size > 1) Intent.ACTION_SEND_MULTIPLE else Intent.ACTION_SEND).apply {
                type = mimeType(item.files.map { it.mimeType })
                if (text.isNotEmpty()) putExtra(Intent.EXTRA_TEXT, text)
                item.subject?.let { putExtra(Intent.EXTRA_SUBJECT, it) }
                when (uris.size) {
                    0 -> {}
                    1 -> putExtra(Intent.EXTRA_STREAM, uris[0])
                    else -> putParcelableArrayListExtra(Intent.EXTRA_STREAM, uris)
                }
                if (uris.isNotEmpty()) {
                    clipData = ClipData.newRawUri(null, uris[0]).also { clip -> uris.drop(1).forEach { clip.addItem(ClipData.Item(it)) } }
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
            }
            // The chooser fills the chosen app into this intent, so it must be mutable (Android 12+
            // makes PendingIntents immutable unless asked); it's explicit, to this app's receiver.
            val choice = Intent(application, ChoiceReceiver::class.java).setPackage(application.packageName).putExtra(ID, id)
            val mutable = if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0
            // One PendingIntent per sheet (its request code), so a late report for an earlier sheet
            // keeps that sheet's id and is ignored, rather than naming the sheet that's up.
            val pending = PendingIntent.getBroadcast(application, id.toInt(), choice, PendingIntent.FLAG_UPDATE_CURRENT or mutable)
            // createChooser carries the target's ClipData and read grant over to the chooser.
            if (!chooser.launch(Intent.createChooser(target, null, pending.intentSender))) return ShareError.Unavailable
            showing = id
            chosen = null
            return null
        }

        /** The files' type, the family they share ("image" gives image/any), or any type; text/plain without files. */
        private fun mimeType(types: List<String>): String = when {
            types.isEmpty() -> "text/plain"
            types.distinct().size == 1 -> types[0]
            types.map { it.substringBefore('/') }.distinct().size == 1 -> types[0].substringBefore('/') + "/*"
            else -> "*/*"
        }
    }

    internal const val ID = "dev.ferrotwin.share.ID"
}

/**
 * The FileProvider the share's files go through. A class of its own, so the manifest merger
 * doesn't meet another library's (or the app's) androidx FileProvider with a different authority.
 */
class ShareFileProvider : FileProvider()

/**
 * The chooser's report of what the user picked. Not exported: only our PendingIntent reaches it.
 * Android 15 reports its own actions too (ChooserResult): Copy as "copy", Edit as "edit".
 */
class ChoiceReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val result = if (Build.VERSION.SDK_INT >= 35) intent.getParcelableExtra(Intent.EXTRA_CHOOSER_RESULT, ChooserResult::class.java) else null
        val target = when (result?.type) {
            ChooserResult.CHOOSER_RESULT_COPY -> "copy"
            ChooserResult.CHOOSER_RESULT_EDIT -> "edit"
            else -> (result?.selectedComponent ?: chosenComponent(intent))?.packageName
        }
        TwinShare.chose(intent.getLongExtra(TwinShare.ID, -1), target)
    }

    private fun chosenComponent(intent: Intent): ComponentName? = if (Build.VERSION.SDK_INT >= 33) {
        intent.getParcelableExtra(Intent.EXTRA_CHOSEN_COMPONENT, ComponentName::class.java)
    } else {
        @Suppress("DEPRECATION")
        intent.getParcelableExtra(Intent.EXTRA_CHOSEN_COMPONENT)
    }
}
