# Full run, 2026-12-24, Linux x64

- Run after the NSH v0.11.0 release: 10 frameworks, 82 cells (app and list, 60/144 Hz), 5 iterations and
  5 launches per cell (`--full --allow-noisy-host`), as on 2026-12-16.
- Same host as 2026-12-16 (`host.json` copied from it), CPU governor `powersave`. Read absolute numbers as orders
  of magnitude. Other work on the host was paused while each framework was measured.
- Measured, all with a new version since 2026-12-16 or missing from that run: NSH 0.11.0 (TSX and Rust, tag commit
  `02c8f4f`), gpui-kit 1.1.0, gpui-fast 0.1.24, MyGo 1.0.0-beta.15, zgui main `6fabe3b`, Tauri 2.13.1,
  Flutter 3.50.4, Qt 6.12.1.
- Not measured, no new release: egui, iced, slint, vizia, freya, dioxus, floem and rune. The page keeps their
  2026-12-16 numbers (`run.carried` in `site/data.json`), so those were taken on another day.
- One failed step: `app/flutter/60hz/3000`, `live` (the click timed out). The page shows the 144 Hz cells.
- `gpui-kit-fast`: most menu clicks in the app scenario time out, so its later steps are skipped, as on 2026-12-16.
  The page shows a menu time from the few clicks that did respond.
- NSH 0.10.0 was measured again beside 0.11.0, to compare the two releases under the same conditions:
  [2026-12-24-linux-x64-nsh](../2026-12-24-linux-x64-nsh/README.md).
