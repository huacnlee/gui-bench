# macOS run, 2026-12-09, Apple M6

- Host: Mac mini (Mac18,5), Apple M6, 12 cores, 32 GB, macOS 27.2.1 (`host.json`). The display was
  asleep and the session locked, so there is no screen recording or input injection.
- Measured with `macos/run.py` started through a launchd Interactive job (foreground scheduling
  priority), all 14 frameworks in one run on 2026-12-09 from 13:17 to 13:28 (UTC+8), after every
  build had finished. Every framework and size was launched 3 times (every launch opened its
  window); the last launch also sampled 3 s of idle. Load average (1/5/15 min) was
  1.86/4.84/8.52 at the start and 1.79/2.42/5.03 at the end (12 cores): the host was quiet, the 5
  and 15 min averages were still falling from the builds before it. Compare every row with
  `appkit-empty`, which was measured in the same run.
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
| Vizia | `cargo build --release` | |
| Floem | `cargo build --release` | |
| Freya | `cargo build --release` | |
| Dioxus | `cargo build --release` | the Wayland app id is set on Linux only; nothing else changed |
| zgui | `cargo build --release` | zgui's portable winit backend on macOS |
| GPUI Kit | `cargo +stable build --release` (rustc 1.100.0) | the repository's pinned `nightly-2026-04-16` fails: `gpui-pre-macos` 0.3.14 (the macOS platform crate, which Linux never builds) calls `Option::map_or_default`, unstable on that nightly; stable has it |
| GPUI Kit (Fast) | `cargo +stable build --release` (rustc 1.100.0) | same reason as GPUI Kit |
| Tauri | `npm ci && npm run build` in `ui/`, then `cargo build --release` | the system WKWebView: its WebContent, GPU and Networking processes are XPC services started by launchd, not children of the app, so `footprint_mb`, idle CPU and wakeups count only the app process and understate Tauri |
| Flutter, Qt, MyGo, Rune, lorelei, zgui-compositor | not measured | not in this macOS set |

The NSH TSX runner: `nsh package` builds the app's own runner with the `runner` profile
(`strip = true`, fat LTO). The `rust-objcopy` of the repository's pinned nightly-2026-04-16
strips its proc-macro dylibs (`serde_derive`, `displaydoc`, ...) with a misaligned string table
(newer toolchains' and Xcode's `strip` do not), and they fail to load
(`mis-aligned LINKEDIT string pool`), so the runner did not build and `nsh package` fell back to
the prebuilt runner with every native feature. The run built it with
`CARGO_PROFILE_RUNNER_BUILD_OVERRIDE_STRIP=false`, which leaves build scripts and proc-macros
unstripped and does not change the runner itself (stripped, 18.9 MB). Fixed in NSH by
[longbridge/nsh#5156](https://github.com/longbridge/nsh/pull/5156).
