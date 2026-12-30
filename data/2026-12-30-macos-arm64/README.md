# macOS run, 2026-12-30, Apple M6: NSH 0.12.0

- Host: Mac mini (Mac18,5), Apple M6, 12 cores, 32 GB, macOS 27.2.1 (`host.json`), session locked, nobody at the machine. It is not
  the host of `2026-12-29-macos-arm64` (Apple M3): do not compare the two. NSH 0.11.1, MyGo beta.17 and Freya alpha.5 were
  measured again here for that reason.
- Method and columns: [macos/README.md](../../macos/README.md), with the same `macbench`. What differs from `macos/run.py`:
  the programs of a group take turns launch by launch in random order, there are 13 launches per size and program (3 with the
  3 s idle sample, 10 for the window time alone), and memory and idle are the median of those 3 instead of the last launch.
  Every program was launched twice before measuring, because the first start of a new binary is cold.
- Load average (1 min, 12 cores) was 1 to 11; other agents' work was paused while measuring. No launch failed.
- **Window times of different groups in `macos.csv` do not compare**: the empty window took 102 to 129 ms depending on the
  group. `mixed.csv` has all frameworks and the empty window in one round, 10 launches each in random order, and is what the
  framework table below uses. Programs measured as old and new versions were always in the same group.
- There are no response, scrolling, resize or page switch numbers on macOS. `window_ms` is the time to the first on-screen
  window, not the Linux `startup`, and does not say when the content is there.
- These files are `macos.csv` and `mixed.csv`, not `summary.csv`, so the page keeps showing the Linux run.

## NSH 0.11.1 and 0.12.0

Same app sources (`nsh@0.11.1` and `nsh-rs@0.11.1` are the old versions in `macos.csv`). TSX is what `nsh package` makes by default.

- **TSX got bigger: 20.89 to 24.04 MB, +15.1%.** Up to 0.11.1, `nsh package` compiled a runner for the app when Rust was
  installed; 0.12.0 links the prebuilt one, which takes seconds and leaves more unused code in. That is 1.93 of the 3.14 MB,
  the other 1.21 MB is the version itself. Without Rust installed, 0.11.1 packaged this app at 29.63 MB, so there it shrank by 19%.
- **TSX uses more memory: +0.8 to +2.3 MB (+2.3% to +6.2%)**, in all six sizes, with no overlap between the launches. A copy
  of 0.11.1 beside it stayed within 0.25 MB. About 0.6 to 1.0 MB is the prebuilt runner; about 0.4 MB is a cache of ASCII glyphs and
  advances that draws text faster; at 3,000 rows about 1 MB more is the buffer of the first mount, whose entries grew from
  128 to 200 bytes.
- **Rust uses 0.1 to 0.6 MB more** (+0.4% to +2.5%), the same glyph cache. Its executable is level: +0.7% stripped.
- **The window appears sooner**: the median is lower in all 12 cells, by 1% to 9%. The five with p below 0.02 are TSX app 30 and
  1,000 and Rust app 30, 300 and 3,000 (3% to 7%); the rest is within the spread or close to it.
- Idle CPU is 0.2 to 0.3 ms/s in both.

### NSH TSX, 0.11.1 (before) and 0.12.0 (after)

| | before | after | change |
|---|---:|---:|---:|
| app 30, window | 118.5 ms | 110.6 ms | -6.7% |
| app 300, window | 115.9 ms | 111.2 ms | -4.1% |
| app 1,000, window | 114.7 ms | 110.7 ms | -3.5% |
| app 3,000, window | 115.8 ms | 113.3 ms | -2.2% |
| list 10,000, window | 127.5 ms | 116.6 ms | -8.5% |
| list 1,000,000, window | 136.6 ms | 135.1 ms | -1.1% |
| app 30, footprint | 25.94 MB | 27.28 MB | +5.2% |
| app 300, footprint | 26.92 MB | 28.22 MB | +4.8% |
| app 1,000, footprint | 29.47 MB | 30.78 MB | +4.4% |
| app 3,000, footprint | 36.03 MB | 38.28 MB | +6.2% |
| list 10,000, footprint | 24.45 MB | 25.22 MB | +3.1% |
| list 1,000,000, footprint | 39.78 MB | 40.69 MB | +2.3% |
| app 30, peak footprint | 26.06 MB | 27.33 MB | +4.9% |
| app 300, peak footprint | 26.97 MB | 28.27 MB | +4.8% |
| app 1,000, peak footprint | 29.52 MB | 30.83 MB | +4.4% |
| app 3,000, peak footprint | 36.08 MB | 38.47 MB | +6.6% |
| list 10,000, peak footprint | 24.8 MB | 25.5 MB | +2.8% |
| list 1,000,000, peak footprint | 40.17 MB | 41.03 MB | +2.1% |
| idle CPU, range of the six sizes | 0.22 - 0.33 ms/s | 0.17 - 0.3 ms/s | - |
| executable | 20.89 MB | 24.04 MB | +15.1% |
| stripped | 20.89 MB | 24.02 MB | +15.0% |

### NSH Rust, 0.11.1 (before) and 0.12.0 (after)

| | before | after | change |
|---|---:|---:|---:|
| app 30, window | 128.2 ms | 122.2 ms | -4.7% |
| app 300, window | 132.0 ms | 125.4 ms | -5.0% |
| app 1,000, window | 128.2 ms | 124.3 ms | -3.0% |
| app 3,000, window | 132.6 ms | 126.5 ms | -4.6% |
| list 10,000, window | 144.8 ms | 138.2 ms | -4.6% |
| list 1,000,000, window | 139.0 ms | 137.8 ms | -0.9% |
| app 30, footprint | 22.95 MB | 23.45 MB | +2.2% |
| app 300, footprint | 23.66 MB | 24.25 MB | +2.5% |
| app 1,000, footprint | 26.25 MB | 26.56 MB | +1.2% |
| app 3,000, footprint | 32.44 MB | 32.8 MB | +1.1% |
| list 10,000, footprint | 20.92 MB | 21.05 MB | +0.6% |
| list 1,000,000, footprint | 36.16 MB | 36.31 MB | +0.4% |
| app 30, peak footprint | 23.08 MB | 23.49 MB | +1.8% |
| app 300, peak footprint | 23.7 MB | 24.42 MB | +3.0% |
| app 1,000, peak footprint | 26.34 MB | 26.59 MB | +0.9% |
| app 3,000, peak footprint | 32.53 MB | 32.84 MB | +1.0% |
| list 10,000, peak footprint | 21.28 MB | 21.33 MB | +0.2% |
| list 1,000,000, peak footprint | 36.53 MB | 36.61 MB | +0.2% |
| idle CPU, range of the six sizes | 0.2 - 0.32 ms/s | 0.18 - 0.26 ms/s | - |
| executable | 19.95 MB | 19.58 MB | -1.9% |
| stripped | 14.48 MB | 14.58 MB | +0.7% |

## MyGo and Freya, old and new

Window times are level. MyGo at app 3,000 and list 10,000 only looks smaller: single launches of both versions end 14 MB higher or lower
(beta.17 list 10,000: 65.8, 51.7, 65.7 MB; beta.19: 51.2, 65.4, 51.5 MB). Freya alpha.6 is idle at 0.25 to 0.40 ms/s, alpha.5 at 0.42 to 0.72.

### MyGo, beta.17 (before) and beta.19 (after)

| | before | after | change |
|---|---:|---:|---:|
| app 30, window | 160.2 ms | 163.5 ms | +2.1% |
| app 300, window | 170.4 ms | 168.1 ms | -1.3% |
| app 1,000, window | 181.6 ms | 186.4 ms | +2.6% |
| app 3,000, window | 191.2 ms | 190.6 ms | -0.3% |
| list 10,000, window | 163.9 ms | 169.6 ms | +3.5% |
| list 1,000,000, window | 168.8 ms | 165.1 ms | -2.2% |
| app 30, footprint | 67.34 MB | 67.16 MB | -0.3% |
| app 300, footprint | 68.81 MB | 68.36 MB | -0.7% |
| app 1,000, footprint | 71.94 MB | 71.63 MB | -0.4% |
| app 3,000, footprint | 87.75 MB | 72.53 MB | -17.3% |
| list 10,000, footprint | 65.67 MB | 51.55 MB | -21.5% |
| list 1,000,000, footprint | 69.91 MB | 69.02 MB | -1.3% |
| app 30, peak footprint | 90.38 MB | 90.22 MB | -0.2% |
| app 300, peak footprint | 91.86 MB | 91.33 MB | -0.6% |
| app 1,000, peak footprint | 94.95 MB | 94.67 MB | -0.3% |
| app 3,000, peak footprint | 110.81 MB | 109.44 MB | -1.2% |
| list 10,000, peak footprint | 88.38 MB | 88.09 MB | -0.3% |
| list 1,000,000, peak footprint | 92.8 MB | 91.81 MB | -1.1% |
| idle CPU, range of the six sizes | 0.77 - 1.11 ms/s | 0.78 - 1.1 ms/s | - |
| executable | 14.59 MB | 14.87 MB | +1.9% |
| stripped | 13.78 MB | 14.05 MB | +2.0% |

### Freya, alpha.5 (before) and alpha.6 (after)

| | before | after | change |
|---|---:|---:|---:|
| app 30, window | 119.5 ms | 114.5 ms | -4.2% |
| app 300, window | 128.8 ms | 131.0 ms | +1.7% |
| app 1,000, window | 174.2 ms | 177.1 ms | +1.7% |
| app 3,000, window | 242.5 ms | 240.5 ms | -0.8% |
| list 10,000, window | 113.8 ms | 117.7 ms | +3.4% |
| list 1,000,000, window | 119.5 ms | 118.8 ms | -0.6% |
| app 30, footprint | 86.99 MB | 87.14 MB | +0.2% |
| app 300, footprint | 115.27 MB | 111.3 MB | -3.4% |
| app 1,000, footprint | 178.41 MB | 178.89 MB | +0.3% |
| app 3,000, footprint | 350.88 MB | 346.66 MB | -1.2% |
| list 10,000, footprint | 75.55 MB | 75.49 MB | -0.1% |
| list 1,000,000, footprint | 79.24 MB | 79.27 MB | +0.0% |
| app 30, peak footprint | 115.36 MB | 115.41 MB | +0.0% |
| app 300, peak footprint | 143.52 MB | 143.55 MB | +0.0% |
| app 1,000, peak footprint | 206.66 MB | 211.2 MB | +2.2% |
| app 3,000, peak footprint | 379.14 MB | 378.91 MB | -0.1% |
| list 10,000, peak footprint | 103.66 MB | 103.59 MB | -0.1% |
| list 1,000,000, peak footprint | 107.34 MB | 107.38 MB | +0.0% |
| idle CPU, range of the six sizes | 0.42 - 0.72 ms/s | 0.25 - 0.4 ms/s | - |
| executable | 19.58 MB | 19.58 MB | +0.0% |
| stripped | 14.94 MB | 14.94 MB | +0.0% |

## Frameworks

Medians. Window times from `mixed.csv`, the rest from `macos.csv`. `stripped` is the executable without its symbol table.

| Framework | app 3,000 window | footprint | list 1M window | footprint | idle CPU (list 1M) | stripped |
|---|---:|---:|---:|---:|---:|---:|
| empty AppKit window (floor) | 126 ms | - | 128 ms | - | - | 0.05 MB |
| NSH TSX 0.12.0 | 127 ms | 38.28 MB | 145 ms | 40.69 MB | 0.22 ms/s | 24.02 MB |
| NSH Rust 0.12.0 | 149 ms | 32.8 MB | 147 ms | 36.31 MB | 0.22 ms/s | 14.58 MB |
| Tauri 2.13.1 (app process only) | 183 ms | 31.24 MB | 177 ms | 21.08 MB | 1.7 ms/s | 6.53 MB |
| MyGo 1.0.0-beta.19 | 191 ms | 72.53 MB | 174 ms | 69.02 MB | 0.78 ms/s | 14.05 MB |
| iced 0.14.0 | 210 ms | 136.33 MB | 152 ms | 72.22 MB | 0.22 ms/s | 9.26 MB |
| egui 0.38.1 | 221 ms | 116.27 MB | 189 ms | 52.11 MB | 0.25 ms/s | 11.97 MB |
| Dioxus 0.8.0-alpha.4 | 233 ms | 174.67 MB | 160 ms | 32.45 MB | 0.31 ms/s | 26.95 MB |
| Freya 0.6.0-alpha.6 | 242 ms | 346.66 MB | 132 ms | 79.27 MB | 0.25 ms/s | 14.94 MB |
| GPUI Fast 0.1.25, Kit 1.2.0 | 278 ms | 216.03 MB | 165 ms | 70.38 MB | 0.23 ms/s | 20.84 MB |
| GPUI Kit 1.2.0 | 290 ms | 268.17 MB | 165 ms | 73.36 MB | 0.25 ms/s | 18.53 MB |
| Vizia 0.5.0 | 304 ms | 582.53 MB | 154 ms | 179.47 MB | 0.37 ms/s | 22.38 MB |
| zgui main 6fabe3b | 324 ms | 303.56 MB | 165 ms | 82.58 MB | 0.33 ms/s | 26.76 MB |
| Slint 1.19.1 | 395 ms | 2637.78 MB | 239 ms | 137.89 MB | 0.33 ms/s | 14.09 MB |
| Floem 0.3.0 | 528 ms | 953.83 MB | 171 ms | 89.19 MB | 0.31 ms/s | 18.38 MB |

The Tauri row counts the app process only: its WebContent, GPU and Networking processes are started by launchd, so memory
and idle CPU are understated.

Where NSH is not first: Freya shows the window of the 1,000,000 row list earlier (132 ms, NSH 145 and 147 ms); Dioxus uses less
memory there than both NSH apps (32.45 MB), and so does the part of Tauri that is counted; Tauri, iced, egui, MyGo and Slint have a smaller executable than NSH Rust, and only zgui and
Dioxus have a bigger one than NSH TSX.

## Versions and compilers

| Framework | Version | Compiler |
|---|---|---|
| `nsh` | NSH 0.12.0 (7b4d3a743), TSX, default package | the release's prebuilt runner (rustc 1.101.0) |
| `nsh@0.11.1` | NSH 0.11.1 (9b9260cd8), TSX, its own trimmed runner | rustc 1.100.0 |
| `nsh-rs`, `nsh-rs@0.11.1` | NSH 0.12.0 and 0.11.1, Rust | nightly-2026-04-16 |
| `gpui-kit` | GPUI Kit 1.2.0 | rustc 1.100.0 |
| `gpui-kit-fast` | GPUI Fast 0.1.25, GPUI Kit 1.2.0 | rustc 1.100.0 |
| `mygo`, `mygo@beta.17` | MyGo 1.0.0-beta.19 and beta.17 | Go 1.27.5 |
| `freya`, `freya@alpha.5` | Freya 0.6.0-alpha.6 and alpha.5 | nightly-2026-04-16 |
| `zgui` | `main` at 6fabe3b | nightly-2026-04-16 |
| `egui`, `iced`, `slint` | 0.38.1, 0.14.0, 1.19.1 | nightly-2026-04-16 |
| `floem`, `vizia` | 0.3.0, 0.5.0 | nightly-2026-04-16 |
| `dioxus`, `tauri` | 0.8.0-alpha.4, 2.13.1 | nightly-2026-04-16 |

Flutter, Qt and Rune were not measured.
