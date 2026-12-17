package dev.ferrotwin.photos

import android.app.Activity
import android.app.Application
import android.content.Context
import android.content.SharedPreferences
import android.graphics.Bitmap
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import androidx.core.graphics.ColorUtils
import androidx.core.view.WindowCompat
import com.canhub.cropper.CropImage
import com.canhub.cropper.CropImageContract
import com.canhub.cropper.CropImageContractOptions
import com.canhub.cropper.CropImageOptions
import com.canhub.cropper.CropImageView
import dev.ferrotwin.runtime.TwinResult
import java.io.File
import uniffi.ferrotwin_photos.Photo
import uniffi.ferrotwin_photos.PhotosPlatform
import uniffi.ferrotwin_photos.PickOptions
import uniffi.ferrotwin_photos.Source
import uniffi.ferrotwin_photos.installPhotosPlatform
import uniffi.ferrotwin_photos.photosPicked

/**
 * ferrotwin-photos on Android: the photo picker (or the cropper's camera), then a square crop. Each
 * step is a [TwinResult], so an answer that comes back after the activity was recreated (the
 * camera app rotated) still arrives.
 */
object TwinPhotos {
    private lateinit var crop: TwinResult<CropImageContractOptions, CropImageView.CropResult>
    private lateinit var library: TwinResult<PickVisualMediaRequest, Uri?>

    private lateinit var kept: SharedPreferences

    /**
     * The pick that's showing's options, for the cropper the library's answer starts: on disk, as
     * that answer may come to a new process (the OS ended the app while the picker was up).
     */
    private var pending: PickOptions
        get() = kept.getLong(MAX_SIDE, -1).let { PickOptions(if (it < 0) null else it.toUInt()) }
        set(options) = kept.edit().putLong(MAX_SIDE, options.maxSide?.toLong() ?: -1).apply()

    private const val MAX_SIDE = "max-side"

    fun install(application: Application) {
        kept = application.getSharedPreferences("ferrotwin-photos", Context.MODE_PRIVATE)
        crop = TwinResult(application, "ferrotwin-photos-crop", CropImageContract()) { activity, result ->
            val cropped = result.uriContent
            when {
                // The copy is disk work: off the main thread (the answer reaches Rust from any thread).
                cropped != null -> {
                    val context = activity.applicationContext
                    Thread({ photosPicked(copy(context, cropped)?.let { Photo.Picked(it) } ?: Photo.Failed) }, "ferrotwin-photos").start()
                }
                result.error != null -> photosPicked(Photo.Failed)
                else -> photosPicked(Photo.Cancelled)
            }
        }
        library = TwinResult(application, "ferrotwin-photos-library", ActivityResultContracts.PickVisualMedia()) { activity, uri ->
            if (uri == null) {
                photosPicked(Photo.Cancelled)
            } else if (!crop.launch(CropImageContractOptions(uri, cropOptions(pending)), activity)) {
                photosPicked(Photo.Failed)
            }
        }
        application.registerActivityLifecycleCallbacks(CropStyle)
        installPhotosPlatform(Adapter)
    }

    /**
     * The cropper in the app's colors rather than its own (a white page, a grey bar): its
     * background, bar and the bar's icons and text, from the app's theme (twin_window, twin_text),
     * read from the crop screen's own resources as it's created, so they're the mode it shows in,
     * whatever mode it was started in. Its theme (res/values) colors the window and the bars.
     */
    private object CropStyle : Application.ActivityLifecycleCallbacks {
        // By name: the cropper's class extends AppCompat's, which apps only have at run time.
        private fun isCropper(activity: Activity) = activity.javaClass.name == "com.canhub.cropper.CropImageActivity"

        override fun onActivityCreated(activity: Activity, state: Bundle?) {
            if (!isCropper(activity)) return
            // Dispatched from the cropper's super.onCreate, before it reads its options.
            val extras = activity.intent?.getBundleExtra(CropImage.CROP_IMAGE_EXTRA_BUNDLE) ?: return
            @Suppress("DEPRECATION")
            val options = extras.getParcelable<CropImageOptions>(CropImage.CROP_IMAGE_EXTRA_OPTIONS) ?: return
            val background = ContextCompat.getColor(activity, R.color.twin_window)
            val text = ContextCompat.getColor(activity, R.color.twin_text)
            options.activityBackgroundColor = background
            options.toolbarColor = background
            options.toolbarTitleColor = text
            options.toolbarBackButtonColor = text
            options.toolbarTintColor = text
            options.activityMenuIconColor = text
            options.activityMenuTextColor = text
            options.progressBarColor = text
            extras.putParcelable(CropImage.CROP_IMAGE_EXTRA_OPTIONS, options)
        }

        override fun onActivityStarted(activity: Activity) {
            if (!isCropper(activity)) return
            // Dark icons on a light background and light ones on a dark one, in either mode (the
            // theme starts them by the mode). The navigation bar is the background's only from
            // Android 8.1 (values-v27); below, it's the platform's dark one, for its light icons.
            val light = ColorUtils.calculateLuminance(ContextCompat.getColor(activity, R.color.twin_window)) > 0.5
            WindowCompat.getInsetsController(activity.window, activity.window.decorView).run {
                isAppearanceLightStatusBars = light
                if (Build.VERSION.SDK_INT >= 27) isAppearanceLightNavigationBars = light
            }
        }

        override fun onActivityResumed(activity: Activity) {}
        override fun onActivityPaused(activity: Activity) {}
        override fun onActivityStopped(activity: Activity) {}
        override fun onActivitySaveInstanceState(activity: Activity, state: Bundle) {}
        override fun onActivityDestroyed(activity: Activity) {}
    }

    /**
     * expo-image-picker's allowsEditing, aspect 1:1, quality 0.8; scaled down to fit max_side
     * (the cropper decodes, scales and writes off the main thread).
     */
    private fun cropOptions(pick: PickOptions) = CropImageOptions().apply {
        aspectRatioX = 1
        aspectRatioY = 1
        fixAspectRatio = true
        initialCropWindowPaddingRatio = 0f
        outputCompressFormat = Bitmap.CompressFormat.JPEG
        outputCompressQuality = 80
        pick.maxSide?.let { side ->
            outputRequestWidth = side.toInt()
            outputRequestHeight = side.toInt()
            outputRequestSizeOptions = CropImageView.RequestSizeOptions.RESIZE_INSIDE
        }
    }

    private object Adapter : PhotosPlatform {
        private val main = Handler(Looper.getMainLooper())

        override fun pick(source: Source, options: PickOptions) {
            pending = options
            main.post {
                val started = when (source) {
                    Source.LIBRARY -> library.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                    // The cropper takes the picture itself (through its own file provider).
                    Source.CAMERA -> crop.launch(
                        CropImageContractOptions(
                            null,
                            cropOptions(options).apply {
                                imageSourceIncludeCamera = true
                                imageSourceIncludeGallery = false
                            },
                        ),
                    )
                }
                if (!started) photosPicked(Photo.Failed)
            }
        }
    }

    /** The cropped image, copied into a temporary file the app then keeps. */
    private fun copy(context: Context, source: Uri): String? = runCatching {
        val dest = File(context.cacheDir, "ferrotwin_photo_${System.currentTimeMillis()}.jpg")
        context.contentResolver.openInputStream(source)!!.use { input -> dest.outputStream().use { input.copyTo(it) } }
        dest.absolutePath
    }.getOrNull()
}
