# macOS run, 2026-12-29, Apple M3: NSH 0.11.1

- Host: MacBook Pro (Mac15,3), Apple M3, 8 cores, 24 GB, macOS 27.2 (`host.json`), session unlocked, nobody at the
  machine for over 100 minutes. It is not the host of `2026-12-09-macos-arm64`: do not compare the two.
- Method and columns: [macos/README.md](../../macos/README.md), with the same `macbench`. What differs from `macos/run.py`:
  the programs take turns launch by launch in random order, there are 13 launches per size and program (3 with the 3 s idle sample, 10
  for the window time alone), and memory and idle are the median of those 3 instead of the last launch. `idle_launches`
  counts them. `appkit-empty` has 60 launches, all for the window time alone.
- Load average (1 min, 8 cores) was 2 to 11 during the NSH group and up to 14 during the others: the desktop was idle but not
  quiet, and other agents' work was paused while measuring.
- Frameworks were measured in groups, one after the other. The empty window had its own launches in six of the eight
  groups. The eight frameworks measured before zgui, Tauri, Freya and Dioxus were launched again with NSH and the empty window in one
  mixed round (6 launches, app 30 and list 1M): each window time came within 9% of its group's median.
- There are no response, scrolling, resize or page switch numbers on macOS. `window_ms` is the time to the first on-screen
  window, not the Linux `startup`.
- This file is `macos.csv`, not `summary.csv`, so the page keeps showing the Linux run (NSH 0.11.0).

## NSH 0.11.0 and 0.11.1

Both built from the same app sources and compiler (`nsh@0.11.0` and `nsh-rs@0.11.0` in `macos.csv`).

| | 0.11.0 | 0.11.1 | change |
|---|---:|---:|---:|
| TSX app 3,000, window | 180.5 ms | 180.9 ms | +0.3% |
| Rust app 3,000, window | 177.4 ms | 179.2 ms | +1.0% |
| TSX list 1M, window | 168.1 ms | 182.4 ms | +8.5%, not confirmed (below) |
| Rust list 1M, window | 165.3 ms | 167.4 ms | +1.3% |
| TSX app 3,000, footprint | 34.97 MB | 34.86 MB | -0.3% |
| Rust app 3,000, footprint | 31.41 MB | 31.25 MB | -0.5% |
| **TSX executable** | 20.58 MB | 20.89 MB | **+1.5%** |
| **Rust executable, as built** | 19.63 MB | 19.95 MB | **+1.7%** |

- **The executables grew**: TSX by 0.31 MB, most of it code; Rust by 0.20 MB once stripped (14.28 to 14.48 MB, +1.4%).
- **TSX list 1M** was the one window time that looked slower. Measured again with a copy of the 0.11.0 app beside it, 30
  launches each: 171.5 ms (0.11.0), 175.3 ms (the copy), 177.7 ms (0.11.1), p 0.13. 0.11.1 also runs 0.3% fewer
  instructions in the first 2 s, with cycles level. No slowdown is shown; the difference is within the spread of the method.
- TSX app 1,000 (+4.0%) and TSX list 10,000 (+3.4%) are within the spread too (p 0.17 and 0.48). The first came out level
  when repeated, 20 launches each: 176.0 and 175.2 ms. The second was not repeated.
- The other sizes are level. Idle CPU is about 0.3 ms/s in both.

## Frameworks

| Framework | Version | Compiler |
|---|---|---|
| `nsh` | NSH 0.11.1 (9b9260cd8), TSX, its own trimmed runner | rustc 1.100.0 |
| `nsh-rs` | NSH 0.11.1 (9b9260cd8), Rust | nightly-2026-04-16 |
| `gpui-kit` | GPUI Kit 1.2.0 | rustc 1.100.0 |
| `gpui-kit-fast` | GPUI Fast 0.1.25, GPUI Kit 1.2.0 | rustc 1.100.0 |
| `mygo` | MyGo 1.0.0-beta.17 | Go 1.27.5 |
| `zgui` | `main` at 6fabe3b | nightly-2026-04-16 |
| `egui` | 0.38.1 | nightly-2026-04-16 |
| `iced` | 0.14.0 | nightly-2026-04-16 |
| `slint` | 1.19.1 | nightly-2026-04-16 |
| `floem` | 0.3.0 | nightly-2026-04-16 |
| `dioxus` | 0.8.0-alpha.4 | nightly-2026-04-16 |
| `freya` | 0.6.0-alpha.5 | nightly-2026-04-16 |
| `vizia` | 0.5.0 | nightly-2026-04-16 |
| `tauri` | 2.13.1 | nightly-2026-04-16 |

The Tauri row counts the app process only: its WebContent, GPU and Networking processes are started by launchd, so memory
and idle CPU are understated. Flutter, Qt and Rune were not measured.
