// ferrotwin-background on iOS: BGTaskScheduler. Each job's identifier is `<bundle id>.<name>`, in
// Info.plist's BGTaskSchedulerPermittedIdentifiers, and its name in TwinBackgroundJobs (this crate's
// Info.plist fragment, one of each per ferrotwin.toml [background] job). A short job is a
// BGAppRefreshTask, a long one a BGProcessingTask. iOS runs each request once: a repeating job's next
// run is submitted when a run starts, and every job is kept in UserDefaults, so a Retry keeps its
// conditions and the next launch submits a repeating job again if the process ended first.

import BackgroundTasks
import UIKit

final class TwinBackground: BackgroundPlatform, @unchecked Sendable {
    private static let shared = TwinBackground()
    private static let stored = "dev.ferrotwin.background.jobs"
    /// A Retry's next try, at the earliest.
    private static let retryMs: UInt64 = 15 * 60 * 1000

    private let lock = NSLock()
    /// The runs not yet completed: their tasks and jobs' names.
    private var runs: [UInt64: (task: BGTask, name: String)] = [:]
    private var nextRun: UInt64 = 1
    /// Background App Refresh's status, read on the main thread (at install, and when it changes):
    /// schedule, on any thread, reads this and never waits for the main thread.
    private var refreshDenied = false
    /// Held across each read-modify-write of the stored jobs (schedule on the UI thread, a run's
    /// start and end on others).
    private let storeLock = NSLock()
    private let prefix = (Bundle.main.bundleIdentifier ?? "") + "."
    private let declared: Set<String> = Set((Bundle.main.object(forInfoDictionaryKey: "TwinBackgroundJobs") as? [String]) ?? [])

    /// In TwinApp.init (the main thread), before the app finishes launching, as Apple requires of
    /// registration.
    @MainActor static func install() {
        installBackgroundPlatform(platform: shared)
        shared.readRefresh()
        // For the app's life: no need to remove it.
        _ = NotificationCenter.default.addObserver(forName: UIApplication.backgroundRefreshStatusDidChangeNotification, object: nil, queue: .main) { _ in
            MainActor.assumeIsolated { shared.readRefresh() }
        }
        shared.register()
    }

    @MainActor private func readRefresh() {
        let denied = UIApplication.shared.backgroundRefreshStatus != .available
        lock.lock()
        refreshDenied = denied
        lock.unlock()
    }

    private func register() {
        for name in declared {
            BGTaskScheduler.shared.register(forTaskWithIdentifier: prefix + name, using: nil) { [weak self] task in
                self?.started(task, name: name)
            }
        }
        // A repeating job whose next run the process didn't live to submit.
        BGTaskScheduler.shared.getPendingTaskRequests { [weak self] pending in
            guard let self else { return }
            let waiting = Set(pending.map(\.identifier))
            for job in self.jobs().values where job.repeatEveryMs != nil && !waiting.contains(self.prefix + job.name) {
                _ = self.submit(job, earliestInMs: job.repeatEveryMs ?? 0)
            }
        }
    }

    private func started(_ task: BGTask, name: String) {
        lock.lock()
        let id = nextRun
        nextRun += 1
        runs[id] = (task, name)
        lock.unlock()
        // The next run now, as Apple's samples do: whatever becomes of this one.
        if let job = jobs()[name], let every = job.repeatEveryMs {
            _ = submit(job, earliestInMs: every)
        }
        // iOS's time is up: the task completes now (a handler still working can't hold it, and iOS
        // ends an app whose task outlives it); Rust hears, and its finish later finds nothing.
        task.expirationHandler = { [weak self] in
            guard let self, let run = self.take(id) else { return }
            self.retry(run.name)
            run.task.setTaskCompleted(success: false)
            backgroundExpired(runId: id)
        }
        backgroundStarted(name: name, runId: id, longRun: task is BGProcessingTask)
    }

    private func take(_ id: UInt64) -> (task: BGTask, name: String)? {
        lock.lock()
        defer { lock.unlock() }
        return runs.removeValue(forKey: id)
    }

    func submit(job: BackgroundJob) -> BackgroundError? {
        guard declared.contains(job.name) else { return .notDeclared(name: job.name) }
        lock.lock()
        let denied = refreshDenied
        lock.unlock()
        if denied { return .unavailable }
        if let error = submit(job, earliestInMs: job.earliestInMs) { return error }
        storeLock.lock()
        var jobs = jobs()
        jobs[job.name] = job
        store(jobs)
        storeLock.unlock()
        return nil
    }

    /// The request for `job`, replacing a pending one of the same identifier.
    private func submit(_ job: BackgroundJob, earliestInMs: UInt64) -> BackgroundError? {
        let identifier = prefix + job.name
        let request: BGTaskRequest
        if job.long {
            let processing = BGProcessingTaskRequest(identifier: identifier)
            processing.requiresNetworkConnectivity = job.needsNetwork
            processing.requiresExternalPower = job.needsCharging
            request = processing
        } else {
            // A refresh task can't ask for a network or a charger: iOS decides.
            request = BGAppRefreshTaskRequest(identifier: identifier)
        }
        request.earliestBeginDate = Date(timeIntervalSinceNow: Double(earliestInMs) / 1000)
        do {
            try BGTaskScheduler.shared.submit(request)
            return nil
        } catch let error as BGTaskScheduler.Error {
            switch error.code {
            case .unavailable: return .unavailable
            case .tooManyPendingTaskRequests: return .tooMany
            case .notPermitted: return .notDeclared(name: job.name)
            default: return .failed(message: error.localizedDescription)
            }
        } catch {
            return .failed(message: error.localizedDescription)
        }
    }

    /// Again in 15 minutes at the earliest, with the job's conditions; a job cancelled since
    /// (no longer stored) isn't.
    private func retry(_ name: String) {
        guard let job = jobs()[name] else { return }
        _ = submit(job, earliestInMs: Self.retryMs)
    }

    func cancel(name: String) {
        BGTaskScheduler.shared.cancel(taskRequestWithIdentifier: prefix + name)
        storeLock.lock()
        var jobs = jobs()
        jobs[name] = nil
        store(jobs)
        storeLock.unlock()
    }

    func finished(runId: UInt64, outcome: BackgroundOutcome) {
        guard let (task, name) = take(runId) else { return }
        if outcome == .retry {
            retry(name)
        } else if jobs()[name]?.repeatEveryMs == nil {
            // A one-off that's done (or failed for good): nothing to keep.
            storeLock.lock()
            var jobs = jobs()
            if jobs[name]?.repeatEveryMs == nil { jobs[name] = nil }
            store(jobs)
            storeLock.unlock()
        }
        task.setTaskCompleted(success: outcome == .done)
    }

    // The jobs, as UserDefaults keeps them (property lists, not the UniFFI record).

    private func jobs() -> [String: BackgroundJob] {
        let saved = UserDefaults.standard.dictionary(forKey: Self.stored) as? [String: [String: Any]] ?? [:]
        var jobs: [String: BackgroundJob] = [:]
        for (name, job) in saved {
            jobs[name] = BackgroundJob(
                name: name,
                earliestInMs: (job["earliest"] as? NSNumber)?.uint64Value ?? 0,
                needsNetwork: job["network"] as? Bool ?? false,
                needsCharging: job["charging"] as? Bool ?? false,
                long: job["long"] as? Bool ?? false,
                repeatEveryMs: (job["every"] as? NSNumber)?.uint64Value
            )
        }
        return jobs
    }

    private func store(_ jobs: [String: BackgroundJob]) {
        var saved: [String: [String: Any]] = [:]
        for (name, job) in jobs {
            var entry: [String: Any] = ["earliest": NSNumber(value: job.earliestInMs), "network": job.needsNetwork, "charging": job.needsCharging, "long": job.long]
            if let every = job.repeatEveryMs { entry["every"] = NSNumber(value: every) }
            saved[name] = entry
        }
        UserDefaults.standard.set(saved, forKey: Self.stored)
    }
}
