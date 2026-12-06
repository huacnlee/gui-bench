#!/bin/bash
# Launches the packaged NSH gui-bench app: run.sh --scenario app|list --rows N
# An NSH TSX app has no argv, so the flags become GUI_BENCH_SCENARIO / GUI_BENCH_ROWS, which
# nsh.json grants through capabilities.process.env. Window: 1280x800, no frame, title
# "gui-bench app" (nsh.json "window"). Build first: nsh package --target linux (in this dir).
set -euo pipefail
here=$(cd "$(dirname "$(readlink -f "$0")")" && pwd)
scenario=app rows=100
while [ $# -gt 0 ]; do
  case "$1" in
    --scenario) scenario=$2; shift 2 ;;
    --rows) rows=$2; shift 2 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done
bin=${NSH_BENCH_BIN:-}
if [ -z "$bin" ]; then
  bin=$here/.nsh/out/gui-bench-nsh/guibenchnsh
fi
[ -x "$bin" ] || { echo "no packaged binary; run: nsh package --target linux" >&2; exit 1; }
# Build every row (IDIOMS.md, rule 4): NSH culls scroll content by default.
export NSH_CONTENT_CULLING=0
export GUI_BENCH_SCENARIO=$scenario GUI_BENCH_ROWS=$rows
exec "$bin"
