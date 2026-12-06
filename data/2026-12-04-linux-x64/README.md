# Full run, 2026-12-04, Linux x64

- `just full`: 19 frameworks, 114 cells (app and list scenarios, 60/144 Hz), 1 iteration per cell.
- NSH TSX and NSH Rust were re-run on NSH v0.8.1 (startup measured 6 times) and replace the
  NSH cells of the first pass. The NSH TSX startup of 2550 ms in the first pass was an outlier;
  v0.8.1 measures 196 ms.
- Host CPU governor was `powersave`; the run used `--allow-noisy-host`. Read absolute numbers
  as orders of magnitude, not exact values. `valid` in `summary.csv` marks noisy samples.
- The NSH app cells (both apps, 60 and 144 Hz) were re-run after the runner probed NSH v0.8.1
  menus in the window (`popup_menus: false`): xdg_popup menus came with longbridge/nsh#3985,
  after 0.8.1, so the popup probe saw no popup and skipped every later step. They now have
  menu, key-search, key-type, scroll, resize and live data.
- `run.json` indexes the run; `summary.csv` is `plots/export.py` output. Raw per-cell JSON and
  figures are not committed (about 300 MB); regenerate figures with `plots/all.py`.
- Slint was measured again after the full run: its 7 cells (app and list at 144 Hz, app 3000
  rows pacing at 60 Hz) were run on the same host the same evening with `--frameworks slint`,
  under the same `powersave` governor and `--allow-noisy-host`. The Slint windows now open with
  `no-frame: true` like the other apps: the bench compositor offers no xdg-decoration, so the
  app drew a grey title bar above the content and every Slint cell failed the layout check.
- Rune (#10) was added after the full run: its 11 cells (app and list, 60/144 Hz) were measured
  on the same host the same evening with `--frameworks rune`, under the same `powersave` governor
  and `--allow-noisy-host`. The Rune app now opens borderless like the other apps: the bench
  compositor offers no xdg-decoration, so winit drew a grey bar above the content and every
  Rune cell failed the layout check.
- All 23 NSH cells (both apps, app and list, 60/144 Hz, every size) were measured again on
  2026-12-06 with content culling off (`AppOptions::content_culling: false`,
  `NSH_CONTENT_CULLING=0`), built from longbridge/nsh#4585 (NSH main after v0.8.1) instead of
  v0.8.1, under the same `powersave` governor and `--allow-noisy-host`, 3 iterations. They
  replace the NSH cells above, which ran with culling on and built only the rows near the
  viewport. Every `app.log` of the rerun logs `content_culling=false`.
