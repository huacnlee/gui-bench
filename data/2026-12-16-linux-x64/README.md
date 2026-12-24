# Full run, 2026-12-16, Linux x64

- `just full` after the NSH v0.10.0 release: 17 frameworks, 168 cells (app and list, 60/144 Hz), 5 iterations per cell.
- Same host and settings as 2026-12-04: CPU governor `powersave`, `--allow-noisy-host`. Read absolute numbers as orders of magnitude.
- Versions: NSH 0.10.0 (TSX and Rust), gpui-kit 1.0.0 (gpui 0.3), gpui-fast 0.1.23, egui 0.38.1, vizia 0.5.0,
  freya 0.6.0-alpha.5, iced 0.14.0, slint 1.19.1, dioxus-native 0.8.0-alpha.4; full list in `run.json` `framework_versions`.
- Flutter and Qt failed to build on this host and Tauri was not run, so they have no cells in this run.
- `host.json` is copied from the 2026-12-04 run (same machine).

- Flutter, Qt and Tauri have no cells in this run. The page shows their 2026-12-04 numbers instead (`run.carried` in `site/data.json`).
