#!/usr/bin/env bash
# The web view (ferrotwin-web's TwinWebView) on an Android emulator or phone: web-view.yaml, then
# a configuration change Maestro can't make (night mode on, which recreates the activity: the
# example has no configChanges), then web-view-kept.yaml, which checks the page wasn't loaded
# again. Night mode goes back off however it ends.
#
#   examples/capabilities/flows/web-view.sh [OUT]   (OUT: screenshot prefix, default target/capabilities/web-view)
#
# Needs adb and maestro on the PATH and the capabilities example installed.

set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${1:-target/capabilities/web-view}
device=${ANDROID_SERIAL:-$(adb devices | awk 'NR > 1 && $2 == "device" {print $1; exit}')}
export ANDROID_SERIAL=$device

flow() {
  maestro --device "$device" test -e OUT="$out" "$@"
}

trap 'adb shell cmd uimode night no </dev/null >/dev/null' EXIT
adb shell cmd uimode night no </dev/null >/dev/null

flow "$here/web-view.yaml"
adb shell cmd uimode night yes </dev/null
sleep 3
flow "$here/web-view-kept.yaml"
echo "web-view.sh: passed"
