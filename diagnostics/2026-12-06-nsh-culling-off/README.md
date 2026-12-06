# NSH with content culling off (diagnostic, 2026-12-06)

This is a diagnostic comparison, not part of the published results. The published NSH columns
in `data/2026-12-04-linux-x64` use NSH v0.8.1 with its default configuration, which culls
scroll content near the viewport (see "NSH content culling" in the top-level README).

Here both NSH apps were rebuilt to build every row, as rule 4 of IDIOMS.md asks:

- NSH from longbridge/nsh#4585 (main after v0.8.1), which adds the switch.
- nsh-rs sets `AppOptions::content_culling: false`; `apps/nsh/run.sh` exports
  `NSH_CONTENT_CULLING=0`. The exact app and runner changes are in `patch/culling-off.diff`.
- All 23 NSH cells (both apps, `app` and `list`, 60 and 144 Hz, every size), `powersave`
  governor, `--allow-noisy-host`, 3 iterations per cell, one run. Every `app.log` printed
  `content_culling=false` (a temporary log line, not part of #4585).

`summary.csv` holds the NSH rows of that run in the same format as the published data.

| 144 Hz, 3,000 rows unless noted | nsh (TSX) default | nsh (TSX) culling off | nsh-rs default | nsh-rs culling off |
|---|---|---|---|---|
| startup content | 210 ms | 959 ms | 314 ms | 877 ms |
| key-search total p50 | 12.2 ms | 429 ms | 71.2 ms | 345 ms |
| click-filter total p50 | 13.3 ms | 171 ms | 43.1 ms | 172 ms |
| click-sort total p50 | 22.3 ms | 197 ms | 33.0 ms | 211 ms |
| page-overview total p50 | 20.2 ms | 883 ms | 128 ms | 694 ms |
| hover-row total p50 | 5.7 ms | 21.3 ms | 5.7 ms | 26.3 ms |
| scroll fps | 142 | 43 | 142 | 39 |
| idle RSS max | 102 MB | 528 MB | 224 MB | 502 MB |
| 300 rows: key-search total p50 | 12.1 ms | 52.0 ms | 17.3 ms | 50.5 ms |
| 1,000 rows: key-search total p50 | 12.2 ms | 137 ms | 37.8 ms | 113 ms |

The `list` scenario uses NSH's virtual list, which the switch does not affect; differences there
come from the newer NSH commit, not from culling.
