# Run with NSH 0.12.0, 2026-12-31, Linux x64

- Run after the NSH v0.12.0 release: 8 frameworks, app and list, 5 iterations and 5 launches per cell
  (`--full --allow-noisy-host`), as on 2026-12-24. Measured from 2026-12-30 22:36 to 2026-12-31 (UTC+8).
- Same host as the earlier Linux runs (`host.json` copied from them), CPU governor `powersave`. Read absolute numbers as orders of
  magnitude. The agent work on the host was paused while each framework was measured; other programs were not.
- Measured, all with a new version since their last run: NSH 0.12.0 (TSX and Rust, tag commit `7b4d3a7`), gpui-kit 1.2.0 (also
  `tuned`), gpui-fast 0.1.25, MyGo 1.0.0-beta.19, Freya 0.6.0-alpha.6, Floem 0.3.0.
- Not measured, no new release: egui, iced, slint, vizia, dioxus, rune (numbers of 2026-12-16), zgui, Tauri, Flutter and Qt
  (numbers of 2026-12-24). The page keeps those (`run.carried` in `site/data.json`), so they were taken on another day.
- 144 Hz. The 60 Hz cells are only the runner's repeats of scrolls that missed refreshes, not a full 60 Hz matrix.
- **NSH builds less in the app scenario than the others.** It culls off-screen rows by default, while every other framework builds every row, so the
  app scenario does not rank NSH against them ([README](../../README.md#nsh-content-culling)). The list scenario uses each framework's virtual list.
- The NSH TSX app is the default package of `nsh package`, which links a prebuilt runner since 0.12.0. A comparison with 0.11.1 under the same
  conditions, and with 0.12.0 compiled on this host: [2026-12-31-linux-x64-nsh](../2026-12-31-linux-x64-nsh/README.md).
- `gpui-kit-fast`: menu clicks in the app scenario time out, so its later steps are skipped, as in the earlier runs.
- No failed measurement.
- The CPU has two kinds of cores, and the runner does not choose one. A frame that lands on a small core takes about 1.4 to 1.6 times as long, so one
  round can differ by that much from the next. gpui-kit 1.2.0 and gpui-fast 0.1.25 look slower here than in the 2026-12-24 run for that reason:
  measured beside 1.1.0 and 0.1.24 on the same day, first frame, hover and sort take the same time on the same kind of core, and the instruction
  counts are equal within 0.1%.

## Cells measured twice

Something else used the host from about 04:20 to 04:50, while Freya and Floem were being measured. It showed in the Floem list of 1,000,000 rows, whose launches
took between 0.2 and 3.1 s in the same cell and whose scrolling fell to 21 fps. The cells of that time that could be affected were measured again later, all of them by the same rule and not only the
ones that looked bad: Floem `list` and `app` at 30 and 300 rows, Freya `app` at 1,000 and 3,000 rows. `summary.csv` and `run.json` hold the second attempt. The first is in `first-attempts.csv`.

What the second attempt changed (medians, first → second):

| Cell | First → second |
|---|---|
| Floem list 1,000,000, first frame | 2140 → 195 ms |
| Floem list 1,000,000, scroll | 21 → 144 fps |
| Floem app 30, page switch | 21.0 → 17.3 ms |
| Freya app 1,000, sort / search | 21.7 → 17.3 / 51.4 → 43.5 ms |
| Freya app 3,000, sort / filter | 57.7 → 40.2 / 78.2 → 65.9 ms |
| Freya app 3,000, scroll / resize | 44 → 55 / 22 → 27 fps |

Freya `list` and `app` at 30 and 300 rows, and Floem `app` at 1,000 and 3,000 rows, were measured once, just before and after that time.
