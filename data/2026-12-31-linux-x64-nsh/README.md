# NSH 0.11.1 beside 0.12.0, 2026-12-31, Linux x64

Both releases measured from 2026-12-30 22:36 to 2026-12-31 02:19 (UTC+8) on the host of [the full run](../2026-12-31-linux-x64/README.md), with the
same runner, settings (144 Hz main rate, 5 iterations and 5 launches per cell, `powersave`, `--allow-noisy-host`) and app sources.

Each folder has the `run.json` and `summary.csv` of one round. No step failed. `0.12.0-round-1` is the full run itself.

| Folder | What it is |
|---|---|
| `0.11.1-round-1`, `-2` | TSX and Rust, tag `v0.11.1`; the TSX package compiled its runner on this host |
| `0.12.0-round-2` (and the full run) | TSX as `nsh package` makes it by default, and Rust, tag `v0.12.0` |
| `0.12.0-compiled-round-1`, `-2` | TSX 0.12.0 with its runner compiled on this host, as 0.11.1 was |

**There are two TSX builds of 0.12.0 on purpose.** Since [longbridge/nsh#8638](https://github.com/longbridge/nsh/pull/8638) `nsh package` links a
prebuilt runner instead of compiling one, so the default packages of the two releases are not the same kind of build. The published numbers are the default
package, which is what users get. The compiled one shows what the release itself changed. An unused local Rust crate in `nsh.json` makes 0.12.0 compile.

Order of the rounds: TSX 0.12.0 default, compiled, 0.11.1, 0.11.1, compiled, default; Rust 0.12.0, 0.11.1, 0.11.1, 0.12.0.

## What changed

Worse:

- **App with 1,000 rows, filter, page switch and search: 2 to 4% more instructions**, TSX and Rust (table below). In time only the TSX page switch
  can be told apart, 7.84 -> 8.09 ms from input to commit.
- **Idle memory (RSS): +0.8 to +2.2 MB for TSX compiled alike, +1.3 to +2.6 MB for the default package, +1.2 to +1.9 MB for Rust**, at every size. In the Rust app
  the extra pages are the program file, whose stripped size grew from 43.95 to 45.64 MB. The TSX app with 3,000 rows also keeps 1.3 MB more anonymous memory.
- **Sort of 1,000,000 rows, TSX default package: +3.6%** against 0.12.0 compiled here (458.9 -> 475.5 ms, sort and back; +10.1% instructions). It comes from
  the prebuilt runner, not from the release: compiled alike, 0.12.0 is as fast as 0.11.1. The prebuilt runner's C code, the JS engine included, was built by GCC 13.3 and this host has GCC 16.2, which is
  the likely reason but was not tested.

Better:

- **Resize with 3,000 rows**: TSX 48.7 -> 55.7 fps (default package 53.2), Rust 43.7 -> 56.8 fps, both rounds. Not repeated alone, cause not searched for.

Looked worse in the rounds and did not come back when measured alone: TSX scrolling CPU (+13 to +29% for the wheel and flings in the app scenario) and the TSX sort of
10,000 rows.

## Where the extra instructions come from

Functions first (`perf record`, Rust app, filter): nearly all of it is in layout. Then single NSH commits, each beside its parent: the Rust app with 1,000 rows, built without LTO, 12 sessions a build.

| NSH commit | filter | page switch |
|---|---:|---:|
| 0.11.1 → 0.12.0 | +3.6% | +2.8% |
| [#7519](https://github.com/longbridge/nsh/pull/7519), `aspectRatio` boxes sized by the size they are flexed to | +1.3% | +0.8% |
| [#7565](https://github.com/longbridge/nsh/pull/7565), boxes fit to their content's percentages | +1.7% | +1.8% |
| everything between #7565 and [#7784](https://github.com/longbridge/nsh/pull/7784), both ends included | +0.0% | +0.0% |
| [#8525](https://github.com/longbridge/nsh/pull/8525), `aspectRatio` height from a maximum width | +0.1% | +0.1% |

The two layout fixes explain most of it. Both correct wrong layouts. They cost a little in layouts that need neither.

## Measured alone

Sessions alternate the two versions on the 8 performance cores of the host and read the user-mode instructions of the app (`perf stat`). TSX is compiled alike on both sides.
6 runs a side; 15 for the scrolls, 9 for the 10,000-row sort. Times are p50.

| step | instructions | time, 0.11.1 → 0.12.0 |
|---|---:|---:|
| TSX 1,000 rows, filter | +3.3% | input to commit 3.61 → 3.88 ms (within the spread) |
| TSX 1,000 rows, page switch | +3.4% | input to commit 7.84 → 8.09 ms (+3.2%) |
| TSX 1,000 rows, search | +3.7% | input to commit 4.78 → 4.88 ms (within the spread) |
| TSX 1,000 rows, chart toggle | +1.0% | input to commit 2.34 → 2.43 ms (within the spread) |
| Rust 1,000 rows, filter | +2.9% | input to commit 3.71 → 3.71 ms |
| Rust 1,000 rows, page switch | +2.0% | input to commit 7.65 → 7.60 ms |
| Rust 1,000 rows, search | +2.4% | input to commit 4.59 → 4.64 ms |
| Rust 1,000 rows, chart toggle | -0.1% | input to commit 2.39 → 2.35 ms |
| TSX 1,000 rows, wheel | -0.2% | CPU 8.74 → 8.92% of a core (within the spread) |
| TSX 1,000 rows, touchpad glide | -0.3% | CPU 8.04 → 8.05% of a core |
| TSX list of 10,000 rows, sort | +0.4% | total 13.90 → 13.84 ms (sort and back) |

## Tables

Mean of the rounds' medians at 144 Hz, 0.11.1 → 0.12.0. `~`: both rounds of one version are on one side of both rounds of the other, which happens by chance in about one of
three cells, so it means little alone. CPU is in percent of one core. NSH culls off-screen rows in the app scenario by default, in both versions.

## TSX, both compiled alike
### app

| metric | 30 | 300 | 1,000 | 3,000 |
|---|---|---|---|---|
| first frame ms | 119.5 → 122.8 (+3%) | 119.7 → 119.8 (+0%) | 123.2 → 123.2 (+0%) | 136.9 → 140.4 (+3%~) |
| hover p50 ms | 5.6 → 5.6 (+1%) | 5.7 → 5.7 (+0%) | 5.6 → 5.7 (+2%) | 5.7 → 5.5 (-3%~) |
| sort click p50 ms | 7.2 → 7.2 (+0%) | 10.3 → 9.3 (-10%~) | 12.0 → 10.6 (-12%~) | 19.3 → 19.9 (+3%) |
| filter p50 ms | 7.2 → 7.1 (-2%) | 7.2 → 7.7 (+8%~) | 8.9 → 9.3 (+5%) | 11.0 → 11.6 (+5%) |
| search p50 ms | 10.3 → 10.3 (+0%) | 10.3 → 10.9 (+6%~) | 10.7 → 11.1 (+4%) | 14.9 → 15.0 (+1%) |
| typing p50 ms | 5.4 → 5.4 (+0%) | 5.4 → 5.4 (+1%) | 5.3 → 5.4 (+1%) | 5.4 → 5.4 (-1%) |
| page switch p50 ms | 12.2 → 12.6 (+4%~) | 12.6 → 13.0 (+3%) | 15.0 → 15.4 (+3%) | 20.5 → 20.2 (-1%) |
| scroll fps | - → - | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) |
| touchpad scroll CPU % | - → - | 8.3 → 7.9 (-4%) | 8.0 → 8.6 (+7%) | 6.5 → 8.4 (+28%~) |
| wheel scroll CPU % | 8.3 → 10.7 (+29%~) | 9.1 → 11.2 (+23%~) | 8.3 → 10.1 (+21%~) | 8.3 → 9.5 (+13%) |
| fling CPU % | - → - | 12.3 → 14.4 (+17%~) | 11.0 → 14.2 (+29%~) | 11.8 → 14.4 (+22%) |
| resize fps | 41.2 → 40.6 (-2%) | 40.6 → 41.0 (+1%) | 41.2 → 41.6 (+1%) | 48.7 → 55.7 (+15%~) |
| live update CPU % | 6.1 → 5.6 (-8%~) | 5.8 → 5.7 (-3%) | 5.5 → 5.9 (+7%) | 5.8 → 5.9 (+2%) |
| idle RSS MB | 90.5 → 91.3 (+1%) | 91.2 → 92.3 (+1%~) | 93.0 → 94.6 (+2%~) | 101.1 → 103.3 (+2%~) |
| idle PSS MB | 68.2 → 68.9 (+1%) | 68.9 → 69.6 (+1%~) | 70.1 → 71.7 (+2%~) | 78.2 → 80.5 (+3%~) |

### list

| metric | 10,000 | 1,000,000 |
|---|---|---|
| first frame ms | 88.5 → 91.9 (+4%~) | 119.7 → 119.6 (-0%) |
| hover p50 ms | 5.7 → 5.7 (+0%) | 5.7 → 5.7 (-0%) |
| sort click p50 ms | 19.3 → 20.5 (+7%~) | 891 → 886 (-1%) |
| scroll fps | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) |
| touchpad scroll CPU % | 6.8 → 7.4 (+8%) | 6.6 → 7.2 (+9%~) |
| wheel scroll CPU % | 7.6 → 7.9 (+4%) | 8.0 → 7.4 (-8%) |
| fling CPU % | 10.9 → 11.7 (+7%) | 10.8 → 11.0 (+1%) |
| idle RSS MB | 85.8 → 87.1 (+1%~) | 102.0 → 103.3 (+1%~) |
| idle PSS MB | 65.6 → 66.8 (+2%) | 81.7 → 83.0 (+2%~) |

## TSX, the default package of 0.12.0
### app

| metric | 30 | 300 | 1,000 | 3,000 |
|---|---|---|---|---|
| first frame ms | 119.5 → 119.7 (+0%) | 119.7 → 126.4 (+6%~) | 123.2 → 126.5 (+3%) | 136.9 → 140.3 (+2%~) |
| hover p50 ms | 5.6 → 5.7 (+3%~) | 5.7 → 5.5 (-3%~) | 5.6 → 5.7 (+2%) | 5.7 → 5.7 (-1%) |
| sort click p50 ms | 7.2 → 7.8 (+8%) | 10.3 → 10.3 (+0%) | 12.0 → 11.5 (-5%) | 19.3 → 19.3 (-0%) |
| filter p50 ms | 7.2 → 7.4 (+3%) | 7.2 → 7.8 (+8%~) | 8.9 → 9.3 (+4%) | 11.0 → 11.1 (+1%) |
| search p50 ms | 10.3 → 10.3 (+0%) | 10.3 → 10.5 (+2%~) | 10.7 → 11.1 (+4%~) | 14.9 → 15.6 (+4%~) |
| typing p50 ms | 5.4 → 5.4 (+1%) | 5.4 → 5.4 (+0%) | 5.3 → 5.4 (+1%) | 5.4 → 5.4 (-1%) |
| page switch p50 ms | 12.2 → 12.8 (+5%~) | 12.6 → 12.8 (+2%) | 15.0 → 14.5 (-4%) | 20.5 → 19.9 (-3%~) |
| scroll fps | - → - | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) |
| touchpad scroll CPU % | - → - | 8.3 → 9.2 (+11%) | 8.0 → 6.8 (-15%~) | 6.5 → 7.6 (+17%~) |
| wheel scroll CPU % | 8.3 → 10.6 (+28%~) | 9.1 → 9.8 (+7%) | 8.3 → 8.4 (+1%) | 8.3 → 9.4 (+13%) |
| fling CPU % | - → - | 12.3 → 13.5 (+9%) | 11.0 → 13.0 (+18%~) | 11.8 → 13.6 (+15%~) |
| resize fps | 41.2 → 41.2 (+0%) | 40.6 → 40.7 (+0%) | 41.2 → 42.8 (+4%) | 48.7 → 53.2 (+9%~) |
| live update CPU % | 6.1 → 6.1 (-0%) | 5.8 → 6.3 (+9%~) | 5.5 → 6.0 (+9%) | 5.8 → 5.6 (-4%) |
| idle RSS MB | 90.5 → 92.2 (+2%~) | 91.2 → 92.5 (+1%~) | 93.0 → 94.8 (+2%~) | 101.1 → 103.7 (+2%~) |
| idle PSS MB | 68.2 → 70.9 (+4%~) | 68.9 → 71.1 (+3%~) | 70.1 → 73.3 (+4%~) | 78.2 → 81.9 (+5%~) |

### list

| metric | 10,000 | 1,000,000 |
|---|---|---|
| first frame ms | 88.5 → 91.7 (+4%) | 119.7 → 122.8 (+3%) |
| hover p50 ms | 5.7 → 5.7 (+0%) | 5.7 → 5.7 (-0%) |
| sort click p50 ms | 19.3 → 21.7 (+13%~) | 891 → 913 (+3%~) |
| scroll fps | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) |
| touchpad scroll CPU % | 6.8 → 6.6 (-3%) | 6.6 → 7.2 (+8%~) |
| wheel scroll CPU % | 7.6 → 7.5 (-1%) | 8.0 → 7.5 (-7%) |
| fling CPU % | 10.9 → 10.1 (-7%~) | 10.8 → 10.1 (-7%~) |
| idle RSS MB | 85.8 → 87.6 (+2%~) | 102.0 → 103.9 (+2%~) |
| idle PSS MB | 65.6 → 67.5 (+3%~) | 81.7 → 83.5 (+2%~) |

## Rust
### app

| metric | 30 | 300 | 1,000 | 3,000 |
|---|---|---|---|---|
| first frame ms | 112.7 → 115.9 (+3%) | 112.7 → 112.6 (-0%) | 115.9 → 112.8 (-3%) | 122.9 → 126.4 (+3%~) |
| hover p50 ms | 5.7 → 6.1 (+6%) | 5.7 → 5.7 (-1%) | 5.7 → 5.7 (+1%) | 5.7 → 5.7 (-0%) |
| sort click p50 ms | 6.0 → 6.6 (+9%) | 9.3 → 10.3 (+10%) | 10.4 → 10.3 (-1%) | 13.5 → 14.1 (+4%) |
| filter p50 ms | 7.0 → 6.8 (-3%) | 8.3 → 7.7 (-7%~) | 9.7 → 8.3 (-15%~) | 12.2 → 12.2 (-0%) |
| search p50 ms | 10.3 → 10.3 (-0%) | 10.3 → 10.2 (-0%) | 11.1 → 11.1 (+0%) | 15.8 → 14.4 (-9%~) |
| typing p50 ms | 5.4 → 5.4 (-1%) | 5.4 → 5.4 (-0%) | 5.4 → 5.4 (+1%) | 5.4 → 5.4 (-0%) |
| page switch p50 ms | 11.9 → 11.6 (-2%) | 12.2 → 12.2 (+0%) | 13.7 → 13.7 (+0%) | 19.9 → 20.9 (+5%) |
| scroll fps | - → - | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) |
| touchpad scroll CPU % | - → - | 7.3 → 7.4 (+2%) | 7.9 → 7.3 (-8%) | 7.2 → 7.1 (-1%) |
| wheel scroll CPU % | 8.3 → 11.2 (+36%) | 7.8 → 8.2 (+5%) | 8.6 → 10.1 (+17%~) | 8.1 → 8.3 (+3%) |
| fling CPU % | - → - | 11.9 → 12.2 (+3%) | 11.6 → 12.7 (+9%~) | 12.1 → 12.2 (+0%) |
| resize fps | 40.7 → 40.8 (+0%) | 40.7 → 40.7 (+0%) | 40.7 → 41.3 (+2%~) | 43.7 → 56.8 (+30%~) |
| live update CPU % | 5.9 → 5.9 (-0%) | 5.7 → 6.2 (+9%) | 6.1 → 6.2 (+1%) | 5.8 → 5.7 (-2%) |
| idle RSS MB | 88.1 → 89.6 (+2%~) | 88.7 → 90.1 (+2%~) | 90.6 → 92.0 (+2%~) | 96.8 → 98.0 (+1%~) |
| idle PSS MB | 64.7 → 66.7 (+3%~) | 65.4 → 67.6 (+3%~) | 67.3 → 69.6 (+3%~) | 73.4 → 75.6 (+3%~) |

### list

| metric | 10,000 | 1,000,000 |
|---|---|---|
| first frame ms | 84.7 → 85.0 (+0%) | 84.8 → 88.4 (+4%~) |
| hover p50 ms | 5.7 → 5.7 (+0%) | 5.7 → 5.6 (-3%) |
| sort click p50 ms | 10.4 → 10.5 (+0%) | 40.2 → 40.2 (-0%) |
| scroll fps | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) |
| touchpad scroll CPU % | 7.0 → 7.1 (+2%) | 7.6 → 7.2 (-6%~) |
| wheel scroll CPU % | 7.6 → 7.9 (+3%) | 8.1 → 8.4 (+3%) |
| fling CPU % | 9.2 → 10.3 (+11%~) | 10.2 → 10.9 (+6%) |
| idle RSS MB | 82.9 → 84.8 (+2%~) | 95.4 → 97.0 (+2%~) |
| idle PSS MB | 62.1 → 64.8 (+4%~) | 74.6 → 77.0 (+3%~) |
