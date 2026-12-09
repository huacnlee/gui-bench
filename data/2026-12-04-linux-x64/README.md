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
- 2026-12-09: NSH TSX, NSH Rust and MyGo were re-measured on the same host and settings
  (`--full --allow-noisy-host`, powersave), 60 and 144 Hz, and replace all their earlier cells.
  NSH is labelled NSH 0.9: main at longbridge/nsh@e9432a5, which is what 0.9 releases on
  2026-12-09; the TSX app is packaged with the CLI built from that commit. The runner probes NSH
  popup menus (`popup_menus: true`, longbridge/nsh#3985 is on main). MyGo is v1.0.0-beta.7, the
  latest 1.0 build (no 1.0.0 stable yet); its app was ported to the 1.0 signal API with the same
  elements, keys and interactions.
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
- Flutter was added after the full run: its 11 cells (app and list, 60/144 Hz) were measured on
  the same host on 2026-12-06 with `--frameworks flutter`, under the same `powersave` governor and
  `--allow-noisy-host` (0 failed measurements). Flutter 3.50.1 stable, GTK embedder, release
  build from `apps/flutter/build.sh`. The app at 1,000 and 3,000 rows went over the response
  budget, so the budget rule skipped its later steps there, as for every framework. On the
  144 Hz output Flutter presented at about 60 fps (list scroll 58-60 fps), which is why its
  scroll smoothness score is 0: the GTK embedder paced frames at 60 Hz in this compositor. This
  was not investigated further and is recorded as measured.
- NSH startup, `first_present_ms` and `content_ms`: in every NSH cell (0.8.1 and 0.9, TSX and
  Rust) `content_ms`, the last presented frame before the window settles, sits at about
  320-345 ms while `first_present_ms` is 90-190 ms. A check on 2026-12-09 (app 3000 and list
  10,000, both apps, NSH 0.9, 144 Hz, `--allow-noisy-host`) took a screenshot after every
  startup frame: the first presented frame already passes the layout check, and the second one,
  about 220 ms later, is identical to it pixel for pixel. That second frame is NSH redrawing
  after the desktop's settings portal answers its color scheme request
  (`org.freedesktop.appearance color-scheme`, read asynchronously at start). The bench session's
  portal answers dark (1) while NSH drew its first frame with GTK's light default; NSH then
  switches GTK's dark theme setting, which redraws the window. The gui-bench apps fix their own
  colors, so nothing on screen changes. With no session bus the redraw does not happen and
  `content_ms` equals `first_present_ms` (98 ms for list 10,000). The site's
  Startup uses `first_present_ms`, which is the first complete NSH frame.
