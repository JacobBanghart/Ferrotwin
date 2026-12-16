#!/usr/bin/env bash
# Background work (ferrotwin-background) on an Android emulator or phone, end to end: the jobs are
# scheduled from the screen (the repeating one runs at once, in the open app), the app's process is
# ended, and the system runs the long one (forced through JobScheduler, which WorkManager schedules
# it on), starting the app without a screen to run its Rust. Then: the repeating job stays
# scheduled and waits for a network, and Cancel takes both off. Maestro can't drive the scheduler, so this script does, between three flows.
#
#   examples/capabilities/flows/background.sh [OUT]   (OUT: screenshot prefix, default target/capabilities/background)
#
# Needs adb and maestro on the PATH and the capabilities example installed.

set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
app=dev.ferrotwin.capabilities
out=${1:-target/capabilities/background}
device=${ANDROID_SERIAL:-$(adb devices | awk 'NR > 1 && $2 == "device" {print $1; exit}')}
export ANDROID_SERIAL=$device

flow() {
  maestro --device "$device" test -e OUT="$out" "$@"
}

# The app's JobScheduler jobs, WorkManager's (its SystemJobService), one a line: "namespace id",
# the namespace "-" before Android 14, which has none.
jobs() {
  adb shell dumpsys jobscheduler \
    | sed -n "s|^ *JOB \(\([^ :#]*\):\)\{0,1\}#\{0,1\}u[0-9a-z]*/\([0-9]*\): [0-9a-f]* @\{0,1\}[^ ]*$app/androidx.work.impl.background.systemjob.SystemJobService\$|\2 \3|p" \
    | sed 's|^ |- |' | sort -u
}

# Runs a job: `run_job FLAGS NAMESPACE ID`.
run_job() {
  local ns=()
  [ "$2" = - ] || ns=(-n "$2")
  adb shell cmd jobscheduler run "$1" "${ns[@]}" "$app" "$3" </dev/null
}

# Ends the app's process the way the system does for a backgrounded app: a signal. Not force-stop,
# which cancels its jobs, nor `am kill`, which Android records as the user's doing, so WorkManager
# takes it for a force-stop and reschedules every job when the process next starts, dropping the
# run that started it. (Leaving with a Maestro flow's launchApp is fine: WorkManager reschedules
# then, while the app is open.)
leave() {
  adb shell input keyevent KEYCODE_HOME
  sleep 1
  local pid
  pid=$(adb shell pidof "$app" </dev/null || true)
  [ -z "$pid" ] || adb shell run-as "$app" kill -9 "$pid" </dev/null
  sleep 1
  if adb shell pidof "$app" >/dev/null; then echo "background.sh: $app still running" >&2; exit 1; fi
}

# Runs each of the app's jobs now (-f: whatever its constraints), then waits for the runs to end.
run_all() {
  local ns id
  [ -n "$(jobs)" ] || { echo "background.sh: $app has no jobs scheduled" >&2; exit 1; }
  while read -r ns id; do run_job -f "$ns" "$id"; done < <(jobs)
  sleep 8
}

flow "$here/background-schedule.yaml"
# Sync ran once (the flow checked), cleanup not yet: both wait in the scheduler.
[ "$(jobs | wc -l)" -eq 2 ] || { echo "background.sh: expected 2 jobs, have: $(jobs | xargs)" >&2; exit 1; }

# With the app's process gone, the system runs cleanup, which starts it without a screen. Sync is
# forced too, and doesn't run: WorkManager won't run a repeating job before its period is up.
leave
run_all
flow -e RUNS='cleanup ×1, sync ×1' "$here/background-ran.yaml"

# The long job ran once and is gone; sync repeats, so it's still there.
[ "$(jobs | wc -l)" -eq 1 ] || { echo "background.sh: expected sync alone, have: $(jobs | xargs)" >&2; exit 1; }

# Sync needs a network: without one, the scheduler holds it on that constraint.
constraint() {
  adb shell dumpsys jobscheduler </dev/null \
    | awk -v app="$app" '/^  JOB / {mine = index($0, app "/androidx.work") > 0} mine && /^    '"$1"' constraints:/ {print; exit}'
}
adb shell svc wifi disable
adb shell svc data disable
trap 'adb shell svc wifi enable; adb shell svc data enable' EXIT
sleep 5
constraint Unsatisfied | grep -q CONNECTIVITY || { echo "background.sh: offline, sync isn't waiting for a network: $(constraint Unsatisfied)" >&2; exit 1; }
adb shell svc wifi enable
adb shell svc data enable
trap - EXIT
sleep 5
constraint Satisfied | grep -q CONNECTIVITY || { echo "background.sh: online, the network isn't satisfied: $(constraint Satisfied)" >&2; exit 1; }

flow "$here/background-cancel.yaml"
sleep 2
[ -z "$(jobs)" ] || { echo "background.sh: jobs left after Cancel: $(jobs | xargs)" >&2; exit 1; }
echo "background.sh: ok"
