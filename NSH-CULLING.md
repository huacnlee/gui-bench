# NSH scroll content culling: method, background and timeline

This note explains how the NSH columns were measured and why their `app` results need context.
It keeps the published data honest without changing how NSH works.

## Background

- NSH culls scroll content by default since v0.5.0 (longbridge/nsh#1304, #1312). Views far from
  the viewport are not created; in TSX the far rows of an `Each` are placeholders that JS has not
  rendered. This is NSH's design for any scrollable content, not a benchmark mode.
- The published NSH columns use NSH v0.8.1 with its defaults. The benchmark apps were not changed
  to win: they hand the full row set (3,000 rows at the largest size) to `Each` / the Rust list,
  exactly as the other apps build every row (IDIOMS.md, rule 4).
- NSH v0.8.1 has no switch to turn culling off on Linux.

## What each framework does in the `app` scenario

| | Rows given to the UI | Rows the engine builds | Work per filter / sort / search |
|---|---|---|---|
| NSH (TSX, Rust), default | all 3,000 | about 32 near the viewport, 2,968 placeholders | update the visible rows and placeholder sizes |
| NSH, culling off (diagnostics only) | all 3,000 | all 3,000 | create, update and lay out every row |
| Every other framework | all 3,000 | all 3,000 (no engine-side skipping found in the app code) | create, update and lay out every row |
| `tuned` editions | all 3,000 | as the framework, with the app-side reuse listed in IDIOMS.md | as listed |

So NSH's default `app` numbers, `key-search` above all, measure less work than the other
frameworks do. They are real results for an NSH app written the normal way, but they are not a
like-for-like ranking. The `list` scenario (10,000 and 1,000,000 rows) asks every framework for
its virtual list and is comparable across frameworks.

We checked the other apps' code, not every engine's internals; an engine that skips work
internally would also be marked here once found.

## Method

- Host: Linux x64, `powersave` governor, run with `--allow-noisy-host`.
- 3 iterations per cell, one run, at 60 Hz and 144 Hz; all sizes (300, 1,000, 3,000 rows).
- Published data: `data/2026-12-04-linux-x64`, NSH v0.8.1 defaults, both NSH columns flagged
  `culling`.
- Diagnostic data: [diagnostics/2026-12-06-nsh-culling-off](diagnostics/2026-12-06-nsh-culling-off/README.md),
  NSH main plus longbridge/nsh#4585 (a host option, `NSH_CONTENT_CULLING=0`, default unchanged).
  Every cell's `app.log` printed `content_culling=false`. The site does not read this folder.

## Stance

- The public tables show NSH as shipped. NSH's default is not changed to fit the benchmark, and
  the benchmark is not changed to favour NSH.
- The culling-off run is shown next to the defaults so readers can see the full-tree cost.
- Slow paths it found (for example GTK state propagation and layout over 3,000 live rows) are
  worked on in NSH as normal optimizations.

## Timeline

| Date (UTC) | Change |
|---|---|
| 2026-12-04 | #7, #9, #13: both NSH apps join the full matrix with NSH v0.8.1. |
| 2026-12-06 | A public comment asks why NSH's `key-search` is far ahead; the culling default is confirmed. |
| 2026-12-06 | #18: NSH columns flagged `culling`, README corrected. |
| 2026-12-06 | #19: culling notes corrected, `app`-scenario ranking for NSH withdrawn. |
| 2026-12-06 | #19: culling-off full-size rerun added as diagnostics; this note. |
