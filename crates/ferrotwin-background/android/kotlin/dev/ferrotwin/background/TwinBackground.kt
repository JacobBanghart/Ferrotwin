package dev.ferrotwin.background

import android.app.Application
import android.content.Context
import android.content.pm.PackageManager
import android.util.Log
import androidx.concurrent.futures.CallbackToFutureAdapter
import androidx.work.Constraints
import androidx.work.Data
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.ExistingWorkPolicy
import androidx.work.ListenableWorker
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import com.google.common.util.concurrent.ListenableFuture
import uniffi.ferrotwin_background.BackgroundError
import uniffi.ferrotwin_background.BackgroundJob
import uniffi.ferrotwin_background.BackgroundOutcome
import uniffi.ferrotwin_background.BackgroundPlatform
import uniffi.ferrotwin_background.backgroundExpired
import uniffi.ferrotwin_background.backgroundStarted
import uniffi.ferrotwin_background.installBackgroundPlatform
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicLong

/**
 * ferrotwin-background on Android: each job is WorkManager unique work named after it, run by
 * [TwinWorker], which hands the run to Rust and finishes when Rust says. A process the system
 * starts for a run has run the application class first: Rust is loaded and the app's `start` has
 * set the handlers (or Rust holds the run until it does).
 */
object TwinBackground {
    private lateinit var application: Application
    /** ferrotwin.toml's [background] jobs. */
    private var declared: Set<String> = emptySet()

    /** The runs Rust hasn't finished: their futures' completers. */
    internal val runs = ConcurrentHashMap<Long, CallbackToFutureAdapter.Completer<ListenableWorker.Result>>()
    internal val nextRun = AtomicLong(1)

    fun install(application: Application) {
        this.application = application
        val meta = application.packageManager.getApplicationInfo(application.packageName, PackageManager.GET_META_DATA).metaData
        declared = meta?.getString("dev.ferrotwin.background.JOBS").orEmpty().split(Regex("\\s+")).filter { it.isNotEmpty() }.toSet()
        installBackgroundPlatform(Adapter)
    }

    private object Adapter : BackgroundPlatform {
        override fun submit(job: BackgroundJob): BackgroundError? {
            if (job.name !in declared) return BackgroundError.NotDeclared(job.name)
            return try {
                val constraints = Constraints.Builder()
                    .setRequiredNetworkType(if (job.needsNetwork) NetworkType.CONNECTED else NetworkType.NOT_REQUIRED)
                    .setRequiresCharging(job.needsCharging)
                    .build()
                val input = Data.Builder().putString(TwinWorker.NAME, job.name).putBoolean(TwinWorker.LONG, job.long).build()
                val work = WorkManager.getInstance(application)
                val repeat = job.repeatEveryMs
                // One-off and periodic work under names of their own: WorkManager can't turn one
                // into the other under one name (it throws, on its own thread, after this returns),
                // even once the old one is cancelled or done. The other kind goes.
                val operation = if (repeat == null) {
                    work.cancelUniqueWork(periodic(job.name))
                    val request = OneTimeWorkRequestBuilder<TwinWorker>()
                        .setConstraints(constraints)
                        .setInitialDelay(job.earliestInMs.toLong(), TimeUnit.MILLISECONDS)
                        .setInputData(input)
                        .addTag(TAG)
                        .build()
                    work.enqueueUniqueWork(job.name, ExistingWorkPolicy.REPLACE, request)
                } else {
                    work.cancelUniqueWork(job.name)
                    // WorkManager's shortest period is 15 minutes; a shorter one is that.
                    val period = maxOf(repeat.toLong(), TimeUnit.MINUTES.toMillis(15))
                    val request = PeriodicWorkRequestBuilder<TwinWorker>(period, TimeUnit.MILLISECONDS)
                        .setConstraints(constraints)
                        .setInitialDelay(job.earliestInMs.toLong(), TimeUnit.MILLISECONDS)
                        .setInputData(input)
                        .addTag(TAG)
                        .build()
                    work.enqueueUniquePeriodicWork(periodic(job.name), ExistingPeriodicWorkPolicy.UPDATE, request)
                }
                // What WorkManager couldn't do, it says later: in the log, at least.
                operation.result.addListener({
                    try {
                        operation.result.get()
                    } catch (e: Exception) {
                        Log.w("ferrotwin", "Scheduling ${job.name} failed", e)
                    }
                }, java.util.concurrent.Executor { it.run() })
                null
            } catch (e: RuntimeException) {
                Log.w("ferrotwin", "Scheduling ${job.name} failed", e)
                BackgroundError.Failed(e.toString())
            }
        }

        override fun cancel(name: String) {
            val work = WorkManager.getInstance(application)
            work.cancelUniqueWork(name)
            work.cancelUniqueWork(periodic(name))
        }

        override fun finished(runId: ULong, outcome: BackgroundOutcome) {
            val completer = runs.remove(runId.toLong()) ?: return
            completer.set(
                when (outcome) {
                    BackgroundOutcome.DONE -> ListenableWorker.Result.success()
                    BackgroundOutcome.RETRY -> ListenableWorker.Result.retry()
                    BackgroundOutcome.FAILED -> ListenableWorker.Result.failure()
                }
            )
        }
    }

    internal const val TAG = "ferrotwin-background"

    /** A repeating job's unique work name. */
    internal fun periodic(name: String) = "$name#every"

    internal fun isDeclared(name: String) = name in declared

    /** Work for a name ferrotwin.toml no longer declares: gone, so it doesn't come back. */
    internal fun drop(name: String) {
        Log.w("ferrotwin", "Background job $name isn't in ferrotwin.toml's [background] jobs: cancelled")
        Adapter.cancel(name)
    }
}

/** One run of a job: handed to Rust, finished when Rust calls back (or when WorkManager stops it). */
class TwinWorker(context: Context, params: WorkerParameters) : ListenableWorker(context, params) {
    /** Set in startWork (the main thread), read in onStopped (perhaps another). */
    @Volatile private var run: Long? = null

    override fun startWork(): ListenableFuture<Result> = CallbackToFutureAdapter.getFuture { completer ->
        val name = inputData.getString(NAME)
        if (name == null) {
            completer.set(Result.failure())
            return@getFuture "no job"
        }
        if (!TwinBackground.isDeclared(name)) {
            TwinBackground.drop(name)
            completer.set(Result.failure())
            return@getFuture "undeclared $name"
        }
        val id = TwinBackground.nextRun.getAndIncrement()
        run = id
        TwinBackground.runs[id] = completer
        // startWork is called on the main thread; Rust's handler gets a thread of its own anyway.
        backgroundExecutor.execute { backgroundStarted(name, id.toULong(), inputData.getBoolean(LONG, false)) }
        "ferrotwin-background $name"
    }

    /** WorkManager stopped it (its conditions no longer hold, the 10 minutes are up, a cancel). */
    override fun onStopped() {
        val id = run ?: return
        // The future is cancelled already: Rust's finish for it finds nothing to complete. One
        // Rust has finished already needs no word.
        if (TwinBackground.runs.remove(id) != null) backgroundExpired(id.toULong())
    }

    internal companion object {
        const val NAME = "dev.ferrotwin.background.NAME"
        const val LONG = "dev.ferrotwin.background.LONG"
    }
}
