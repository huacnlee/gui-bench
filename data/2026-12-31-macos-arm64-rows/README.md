# Memory of the same rows, all built and in a virtual list, 2026-12-31, macOS arm64

On the page, idle memory falls from 3,000 app rows to 10,000 list rows. This run checks why: both scenarios at the same row
counts. Without a virtual list, memory grows with the rows in every framework. The list sizes are low because the
virtual list builds only the rows in and near the window: the framework's own, or in iced and Dioxus, which have none, one
written by hand in the app.

Idle memory in MB, median of 3 launches. "All" is the `app` scenario, "list" the `list` scenario:

| Framework | 3,000 rows, all | 10,000 rows, all | 3,000 rows, list | 10,000 rows, list | 1,000,000 rows, list |
|---|---:|---:|---:|---:|---:|
| nsh ¹ | 38 | 63 | 25 | 25 | 41 |
| nsh-rs ¹ | 33 | 58 | 21 | 21 | 36 |
| dioxus | 175 | 520 | 29 | 29 | 33 |
| egui | 116 | 217 | 52 | 52 | 56 |
| floem | 955 | 2,716 | 80 | 80 | 89 |
| freya | 347 | 1,000 | 76 | 76 | 79 |
| gpui | 268 | 714 | 65 | 65 | 69 |
| gpui-fast | 217 | 605 | 66 | 66 | 70 |
| iced | 127 | 294 | 68 | 68 | 72 |
| mygo | 76 | 139 | 65 | 65 | 69 |
| slint | 2,638 | not run | 134 | 134 | 138 |
| vizia | 581 | 1,304 | 172 | 172 | 179 |
| zgui | 304 | 836 | 77 | 79 | 82 |

¹ NSH culls by default and builds about the visible rows in the `app` scenario too ([README](../../README.md#nsh-content-culling)).

- Host: Mac mini, Apple M6, 32 GB, macOS 27.2.1 (`host.json`), session locked. The same binaries as
  [2026-12-30-macos-arm64](../2026-12-30-macos-arm64/README.md), where the versions are.
- Memory is the physical footprint of the process tree 5 s after the window appeared (`macos/macbench`), not the RSS of the
  Linux runs: do not compare the two. The programs of a group took turns in random order, with other agents' work paused.
- The `app` window also holds the sidebar, cards, chart and messages, so the two columns of 3,000 rows differ by more than the
  rows. The growth from 3,000 to 10,000 is the rows and messages alone: gpui adds 447 MB with all rows built, and nothing in the list.
- Slint was not run with 10,000 real rows: at 3,000 it takes 2.6 GB. Tauri is only in `memory.csv`: its web processes are not children
  of the app and are not counted, and its 10,000 real rows were not run.
- Not made with `macos/run.py`, which has no 10,000 `app` rows and keeps the memory of one launch: `macos/macbench 3 <app> --scenario <s> --rows <n>`
  was run three times per cell.
- Launches of one cell differ by up to 20 MB in a few cells (`footprint_mb_min` and `footprint_mb_max`).
