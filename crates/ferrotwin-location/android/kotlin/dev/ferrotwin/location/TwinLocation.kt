package dev.ferrotwin.location

import android.Manifest
import android.app.Activity
import android.app.Application
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.location.Location
import android.location.LocationManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.location.LocationManagerCompat
import com.google.android.gms.common.ConnectionResult
import com.google.android.gms.common.GoogleApiAvailability
import com.google.android.gms.location.CurrentLocationRequest
import com.google.android.gms.location.FusedLocationProviderClient
import com.google.android.gms.location.LocationCallback
import com.google.android.gms.location.LocationRequest
import com.google.android.gms.location.LocationResult
import com.google.android.gms.location.LocationServices
import com.google.android.gms.location.Priority
import dev.ferrotwin.runtime.TwinResult
import uniffi.ferrotwin_location.LocationAccuracy
import uniffi.ferrotwin_location.LocationError
import uniffi.ferrotwin_location.LocationFix
import uniffi.ferrotwin_location.LocationPermission
import uniffi.ferrotwin_location.LocationPlatform
import uniffi.ferrotwin_location.LocationWatch
import uniffi.ferrotwin_location.installLocationPlatform
import uniffi.ferrotwin_location.locationFailed
import uniffi.ferrotwin_location.locationFixed
import uniffi.ferrotwin_location.locationPermissionAnswered

/**
 * ferrotwin-location on Android: the fused location provider (Google Play services). The prompt
 * is a [TwinResult] over RequestMultiplePermissions. Watches run only while one of the app's
 * activities is started (a counter of lifecycle callbacks), so they pause in the background and
 * resume in front. Everything that touches the client or the watches runs on the main thread.
 */
object TwinLocation {
    private lateinit var application: Application
    private lateinit var prompt: TwinResult<Array<String>, Map<String, Boolean>>
    private val main = Handler(Looper.getMainLooper())
    private val client: FusedLocationProviderClient by lazy { LocationServices.getFusedLocationProviderClient(application) }

    /** The watches, by id, and the callback each has with the client while the app is in front. */
    private class Watch(val request: LocationWatch, val callback: LocationCallback)
    private val watches = HashMap<Long, Watch>()
    private var started = 0

    fun install(application: Application) {
        this.application = application
        prompt = TwinResult(application, "ferrotwin-location-permission", ActivityResultContracts.RequestMultiplePermissions()) { _, _ ->
            locationPermissionAnswered(Adapter.permission())
        }
        application.registerActivityLifecycleCallbacks(object : Application.ActivityLifecycleCallbacks {
            override fun onActivityStarted(activity: Activity) {
                if (started++ == 0) watches.forEach { (id, watch) -> start(id, watch) }
            }

            override fun onActivityStopped(activity: Activity) {
                if (--started == 0) watches.values.forEach { client.removeLocationUpdates(it.callback) }
            }

            override fun onActivityCreated(activity: Activity, state: Bundle?) {}
            override fun onActivityResumed(activity: Activity) {}
            override fun onActivityPaused(activity: Activity) {}
            override fun onActivitySaveInstanceState(activity: Activity, state: Bundle) {}
            override fun onActivityDestroyed(activity: Activity) {}
        })
        installLocationPlatform(Adapter)
    }

    // Whether the adapter has asked, on the device: a new name would forget it.
    private val asked get() = application.getSharedPreferences("ferrotwin-location", Context.MODE_PRIVATE)

    private fun granted(permission: String) = application.checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED

    private fun priority(accuracy: LocationAccuracy) = when (accuracy) {
        LocationAccuracy.PRECISE -> Priority.PRIORITY_HIGH_ACCURACY
        LocationAccuracy.APPROXIMATE -> Priority.PRIORITY_BALANCED_POWER_ACCURACY
    }

    /** Why there can't be a fix now, if there can't. */
    private fun unavailable(): LocationError? = when {
        GoogleApiAvailability.getInstance().isGooglePlayServicesAvailable(application) != ConnectionResult.SUCCESS -> LocationError.Unavailable
        !servicesEnabled() -> LocationError.ServicesOff
        else -> null
    }

    private fun servicesEnabled() = LocationManagerCompat.isLocationEnabled(application.getSystemService(LocationManager::class.java))

    private fun fix(location: Location) = LocationFix(
        latitude = location.latitude,
        longitude = location.longitude,
        accuracyM = if (location.hasAccuracy()) location.accuracy.toDouble() else 0.0,
        altitudeM = if (location.hasAltitude()) location.altitude else null,
        speedMps = if (location.hasSpeed()) location.speed.toDouble() else null,
        headingDeg = if (location.hasBearing()) location.bearing.toDouble() else null,
        atMs = location.time,
    )

    /** Asks the client for [id]'s updates (the app is in front). */
    private fun start(id: Long, watch: Watch) {
        val request = LocationRequest.Builder(priority(watch.request.accuracy), watch.request.intervalMs.toLong().coerceAtLeast(0))
            .setMinUpdateDistanceMeters(watch.request.minDistanceM.toFloat().coerceAtLeast(0f))
            .build()
        try {
            client.requestLocationUpdates(request, watch.callback, Looper.getMainLooper())
        } catch (e: SecurityException) {
            locationFailed(id.toULong(), LocationError.Denied)
        }
    }

    private object Adapter : LocationPlatform {
        override fun permission(): LocationPermission {
            val precise = granted(Manifest.permission.ACCESS_FINE_LOCATION)
            val any = precise || granted(Manifest.permission.ACCESS_COARSE_LOCATION)
            val always = Build.VERSION.SDK_INT >= 29 && granted(Manifest.permission.ACCESS_BACKGROUND_LOCATION)
            return when {
                any && always -> LocationPermission.Always(precise)
                any -> LocationPermission.WhileUsing(precise)
                // Android has no "not asked" state: the adapter remembers asking. Refused once,
                // Android still prompts one more time; that's Denied here all the same.
                asked.getBoolean("asked", false) -> LocationPermission.Denied
                else -> LocationPermission.NotAsked
            }
        }

        override fun servicesEnabled(): Boolean = this@TwinLocation.servicesEnabled()

        override fun requestPermission(precise: Boolean) {
            main.post {
                val wanted = if (precise) {
                    arrayOf(Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION)
                } else {
                    arrayOf(Manifest.permission.ACCESS_COARSE_LOCATION)
                }
                // Asked only once a prompt shows: with no activity in front, nothing was.
                if (prompt.launch(wanted)) {
                    asked.edit().putBoolean("asked", true).apply()
                } else {
                    locationPermissionAnswered(permission())
                }
            }
        }

        override fun openSettings(): Boolean = runCatching {
            application.startActivity(
                Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", application.packageName, null))
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
            )
        }.isSuccess

        override fun current(id: ULong, request: uniffi.ferrotwin_location.LocationRequest) {
            main.post {
                unavailable()?.let { return@post locationFailed(id, it) }
                val wanted = CurrentLocationRequest.Builder()
                    .setPriority(priority(request.accuracy))
                    .setMaxUpdateAgeMillis(request.maxAgeMs.toLong())
                    .setDurationMillis(request.timeoutMs.toLong().coerceAtLeast(1))
                    .build()
                try {
                    client.getCurrentLocation(wanted, null)
                        .addOnSuccessListener { location -> if (location == null) locationFailed(id, LocationError.Timeout) else locationFixed(id, fix(location)) }
                        .addOnFailureListener { locationFailed(id, if (it is SecurityException) LocationError.Denied else LocationError.Failed(it.toString())) }
                } catch (e: SecurityException) {
                    locationFailed(id, LocationError.Denied)
                }
            }
        }

        override fun startUpdates(id: ULong, request: LocationWatch) {
            main.post {
                unavailable()?.let { return@post locationFailed(id, it) }
                val callback = object : LocationCallback() {
                    override fun onLocationResult(result: LocationResult) {
                        result.locations.forEach { locationFixed(id, fix(it)) }
                    }

                    override fun onLocationAvailability(availability: com.google.android.gms.location.LocationAvailability) {
                        if (!availability.isLocationAvailable) unavailable()?.let { locationFailed(id, it) }
                    }
                }
                val watch = Watch(request, callback)
                watches[id.toLong()] = watch
                if (started > 0) start(id.toLong(), watch)
            }
        }

        override fun stopUpdates(id: ULong) {
            main.post { watches.remove(id.toLong())?.let { client.removeLocationUpdates(it.callback) } }
        }
    }
}
