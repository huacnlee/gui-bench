# macOS run, 2026-12-09, Apple M6 (in progress)

- Host: Mac mini (Mac18,5), Apple M6, 12 cores, 32 GB, macOS 27.2.1, display asleep and session
  locked (no screen recording or input injection). Other build jobs ran on the host at the same
  time; read the numbers as indicative.
- Method and columns: [macos/README.md](../../macos/README.md). `window_ms` is time to the first
  on-screen window, not the Linux `startup` (first content frame); there are no response,
  scrolling, resize or animation numbers on macOS.
- NSH Rust is NSH 0.9 (longbridge/nsh@e9432a5) on the macOS (AppKit) backend.
- This file is `macos.csv`, not `summary.csv`, so the page keeps showing the Linux run.
- Not yet measured: NSH TSX and the other frameworks.
