#!/bin/bash
# Launches the packaged NSH gui-bench app on macOS: run-macos.sh --scenario app|list --rows N.
# Same flags as run.sh; build first with `nsh package --target macos` (in this dir).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
scenario=app rows=100
while [ $# -gt 0 ]; do
  case "$1" in
    --scenario) scenario=$2; shift 2 ;;
    --rows) rows=$2; shift 2 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done
bin=${NSH_BENCH_BIN:-$(ls "$here"/.nsh/out/*.app/Contents/MacOS/* 2>/dev/null | head -1)}
[ -x "$bin" ] || { echo "no packaged app; run: nsh package --target macos" >&2; exit 1; }
export GUI_BENCH_SCENARIO=$scenario GUI_BENCH_ROWS=$rows
exec "$bin"
