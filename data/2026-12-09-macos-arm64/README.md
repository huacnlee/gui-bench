# macOS run, 2026-12-09, Apple M6

- Host: Mac mini (Mac18,5), Apple M6, 12 cores, 32 GB, macOS 27.2.1 (`host.json`). The display was
  asleep and the session locked, so there is no screen recording or input injection.
- Measured with `macos/run.py` started through a launchd Interactive job (foreground scheduling
  priority). Every framework and size was launched 3 times; the last launch also sampled 3 s of
  idle. Other agents were compiling on the host at the same time: the load average was 10.8 when
  the run started and 6.7 when it ended (12 cores). Read the numbers as indicative, and compare
  every row with `appkit-empty`, which was measured in the same run.
- Method and columns: [macos/README.md](../../macos/README.md). `window_ms` is the time to the
  first on-screen window, not the Linux `startup` (first content frame), so the two runs are not
  ranked side by side. There are no response, scrolling, resize or animation numbers on macOS.
- `binary_mb` is the executable as built, `stripped_mb` the same after `strip`: the Rust apps
  build with `debug = 1` and keep their symbol table, the packaged NSH TSX runner has none, so
  compare `stripped_mb`.
- This file is `macos.csv`, not `summary.csv`, so the page keeps showing the Linux run.

## Frameworks

| Framework | Build | Notes |
|---|---|---|
| `appkit-empty` | `macos/build.sh` | an empty borderless `NSWindow`: the floor of the method |
| NSH TSX (`nsh`) | `nsh package --target macos` with the CLI built from longbridge/nsh@e9432a5 (NSH 0.9) | its own trimmed release runner (`js`, `net`, `svg`, `webp`), built from the same commit; see below |
| NSH Rust (`nsh-rs`) | `cargo build --release` | NSH 0.9 (e9432a5) on the macOS (AppKit) backend |
| egui | `cargo build --release` | |
| Slint | `cargo build --release` | |
| iced | `cargo build --release` | the Wayland app id is set on Linux only; nothing else changed |
| Vizia | `cargo build --release` | built; measured in the next full run |
| Floem | `cargo build --release` | built; measured in the next full run |
| Freya | `cargo build --release` | built; measured in the next full run |
| Dioxus | `cargo build --release` | the Wayland app id is set on Linux only; built, measured in the next full run |
| zgui | `cargo build --release` | builds on macOS (zgui's portable winit backend), but on this locked host the app printed its scenario and never put a window on screen within 40 s; not investigated further, no port |
| GPUI Kit | `cargo +stable build --release` (rustc 1.100.0) | the repository's pinned `nightly-2026-04-16` fails: `gpui-pre-macos` 0.3.14 (the macOS platform crate, which Linux never builds) calls `Option::map_or_default`, unstable on that nightly; stable has it. Built and opens its window |
| GPUI Kit (Fast), Tauri | not built yet | follow on the same branch (GPUI Kit (Fast) with `cargo +stable`, Tauri after `npm ci && npm run build` in `ui/`) |
| Flutter, Qt, MyGo, Rune, lorelei, zgui-compositor | not measured | not in this macOS set |

The NSH TSX runner: `nsh package` builds the app's own runner with the `runner` profile
(`strip = true`, fat LTO). On this host (Xcode 27.2) the stripped proc-macro dylibs of that
build (`serde_derive`, `displaydoc`, ...) have a misaligned string table and fail to load
(`mis-aligned LINKEDIT string pool`), so the runner did not build and `nsh package` fell back to
the prebuilt runner with every native feature. The run built it with
`CARGO_PROFILE_RUNNER_BUILD_OVERRIDE_STRIP=false`, which leaves build scripts and proc-macros
unstripped and does not change the runner itself (stripped, 18.9 MB). The fix belongs in NSH.
