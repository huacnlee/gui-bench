# NSH 0.10.0 beside 0.11.0, 2026-12-24, Linux x64

Both releases measured on 2026-12-24 (04:37-06:50 UTC+8, the rechecks 09:30-10:22) on the host of [the full run](../2026-12-24-linux-x64/README.md), with the same
runner, settings (5 iterations and 5 launches per cell, `powersave`, `--allow-noisy-host`) and app sources.

- Two rounds of every cell, in the order 0.11, 0.10, 0.10, 0.11. Round 1 of 0.11.0 is the full run itself.
- Two more rounds (`recheck`) of the app scenario at 1,000 and 3,000 rows, in the same order, because some numbers
  there looked worse in the first two.
- No failed step in any round. Each folder has the `run.json` and `summary.csv` of one round.

The tables show the mean of the rounds' medians at 144 Hz (four rounds for app 1,000 and 3,000, two elsewhere).
`*`: all four 0.11 rounds are on one side of all four 0.10 rounds. `~`: the same with two rounds each, which happens
by chance in about one of three cells, so it means little alone. CPU is in percent of one core.

## What changed

- Better: the TSX sort of 1,000,000 rows, 1068 -> 885 ms (-17%) for the click that sorts (the table pools it with the
  click back), every iteration below every 0.10 iteration.
- Worse: idle memory (RSS) of the Rust app, about +1.2 MB (+1.3%) at all six sizes. The stripped executable grew by
  as much, 42.7 -> 44.0 MB.
- Not reproduced: wheel scroll CPU (+13% for TSX at 1,000 rows and Rust at 3,000), TSX filter at 1,000 rows
  (8.4 -> 9.8 ms) and Rust page switch at 3,000 rows (20.3 -> 21.3 ms). They stand apart in the rounds below, but not
  when measured alone; see the next section.
- The rest is within the spread between rounds. PSS follows the libraries other processes share, so compare RSS.
- The +13% of the Rust sort of 1,000,000 rows comes from one low 0.10 round (31 ms for the click that sorts); the other 0.10 rounds, 2026-12-16
  and 2026-12-17 included, measured 40-42 ms, the same as 0.11.

## The four rows that looked worse, measured alone

Each step was repeated in sessions that alternate the two versions, reading the CPU time of the app's threads and its
user-mode instructions (`perf stat`). "Free" leaves the scheduler alone, as the benchmark does (15 runs a side); "pinned"
keeps the session on the 8 performance cores of the host, which also has 16 efficiency cores (12 runs a side, 26 for the wheel).

| step | free: 0.10.0 → 0.11.0 | pinned: 0.10.0 → 0.11.0 | instructions, pinned |
|---|---:|---:|---:|
| TSX 1,000 rows, wheel CPU | 9.27 → 9.12% (-2%) | 10.00 → 10.25% (+2%) | -0.2% |
| Rust 3,000 rows, wheel CPU | 8.37 → 8.54% (+2%) | 8.73 → 8.98% (+3%) | -0.1% |
| TSX 1,000 rows, filter p50 | 9.83 → 9.55 ms (-3%) | 8.68 → 8.28 ms (-5%) | +0.1% |
| Rust 3,000 rows, page switch p50 | 20.51 → 20.87 ms (+2%) | 19.20 → 19.27 ms (+0.3%) | +1.3% |

- Wheel and filter: 0.11.0 runs the same instructions, and the times differ within their spread. A rise of 2-3% in wheel
  CPU, 0.25% of a core, can be neither shown nor excluded.
- Page switch: 0.11.0 runs about 1% more instructions. That is real, and about 0.1 ms.
- The scheduler moves the app between the two kinds of core. On efficiency cores a page switch takes 21.3 ms against
  19.0 ms on performance cores, and a filter 10.2 ms against 8.9 ms, for either version. The rounds below did not record
  the cores, so this shows what can move them, not what did.

## TSX, app

| metric | 30 | 300 | 1,000 | 3,000 |
|---|---|---|---|---|
| first frame ms | 119.5 → 119.6 (+0%) | 119.6 → 119.6 (+0%) | 123.1 → 124.9 (+2%) | 138.5 → 135.3 (-2%) |
| hover p50 ms | 5.7 → 5.5 (-4%) | 5.7 → 5.7 (-0%) | 5.7 → 5.6 (-3%) | 5.7 → 5.6 (-2%) |
| sort p50 ms (sort and back) | 6.3 → 6.2 (-1%) | 10.0 → 9.7 (-3%) | 10.9 → 11.6 (+6%) | 17.5 → 16.8 (-4%) |
| filter p50 ms (both clicks) | 7.5 → 6.5 (-13%~) | 8.1 → 7.5 (-8%~) | 8.4 → 9.8 (+18%*) | 10.7 → 11.0 (+2%) |
| search p50 ms | 10.3 → 10.0 (-3%) | 9.6 → 10.3 (+7%~) | 10.8 → 10.7 (-1%) | 14.3 → 13.0 (-9%) |
| typing p50 ms | 5.4 → 5.4 (-0%) | 5.4 → 5.4 (-1%) | 5.4 → 5.5 (+2%) | 5.4 → 5.4 (-0%) |
| page switch p50 ms | 12.6 → 12.4 (-2%) | 12.8 → 12.9 (+1%) | 14.6 → 14.8 (+1%) | 19.4 → 20.0 (+3%) |
| scroll fps | - | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) |
| touchpad scroll CPU % | - | 7.7 → 6.4 (-17%~) | 7.4 → 7.3 (-1%) | 7.8 → 7.6 (-4%) |
| wheel scroll CPU % | 8.6 → 9.7 (+12%~) | 9.6 → 8.5 (-11%) | 8.4 → 9.5 (+13%*) | 8.8 → 9.2 (+5%) |
| fling CPU % | - | 13.6 → 11.6 (-15%~) | 12.1 → 12.7 (+5%) | 12.8 → 12.0 (-6%) |
| resize fps | 40.6 → 41.3 (+2%~) | 40.7 → 40.7 (+0%) | 41.4 → 41.9 (+1%) | 47.7 → 46.6 (-2%) |
| live update CPU % | 6.4 → 6.1 (-4%) | 5.4 → 5.7 (+5%) | 5.9 → 5.7 (-4%) | 5.7 → 5.9 (+2%) |
| idle RSS MB | 89.7 → 90.8 (+1%~) | 90.6 → 90.8 (+0%) | 93.3 → 93.1 (-0%) | 100.4 → 101.0 (+1%) |
| idle PSS MB | 67.9 → 68.7 (+1%) | 68.8 → 68.7 (-0%) | 71.7 → 71.3 (-0%) | 78.6 → 78.0 (-1%) |

## TSX, list

| metric | 10,000 | 1,000,000 |
|---|---|---|
| first frame ms | 91.7 → 91.7 (+0%) | 119.5 → 123.0 (+3%~) |
| hover p50 ms | 5.7 → 5.7 (+0%) | 5.7 → 5.7 (-0%) |
| sort p50 ms (sort and back) | 15.7 → 15.8 (+1%) | 549.6 → 456.9 (-17%~) |
| scroll fps | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) |
| touchpad scroll CPU % | 7.6 → 7.0 (-7%~) | 8.6 → 7.7 (-11%~) |
| wheel scroll CPU % | 9.8 → 9.2 (-6%~) | 9.2 → 9.2 (-0%) |
| fling CPU % | 12.0 → 11.5 (-4%~) | 11.1 → 12.4 (+11%~) |
| idle RSS MB | 84.8 → 85.7 (+1%) | 101.8 → 102.2 (+0%~) |
| idle PSS MB | 65.4 → 66.2 (+1%) | 82.4 → 82.7 (+0%) |

## Rust, app

| metric | 30 | 300 | 1,000 | 3,000 |
|---|---|---|---|---|
| first frame ms | 115.9 → 112.7 (-3%) | 116.4 → 116.1 (-0%) | 116.0 → 116.1 (+0%) | 119.5 → 121.4 (+2%) |
| hover p50 ms | 5.6 → 5.7 (+2%~) | 5.7 → 5.7 (+0%~) | 5.6 → 5.6 (-0%) | 5.6 → 5.7 (+1%) |
| sort p50 ms (sort and back) | 6.3 → 6.2 (-1%~) | 9.7 → 9.7 (+0%) | 11.6 → 10.9 (-6%) | 12.8 → 12.8 (+0%) |
| filter p50 ms (both clicks) | 6.6 → 7.0 (+6%) | 7.0 → 7.5 (+7%) | 8.7 → 9.0 (+4%) | 11.9 → 12.2 (+3%) |
| search p50 ms | 8.9 → 9.6 (+8%) | 10.3 → 10.3 (-0%) | 10.7 → 11.1 (+4%) | 15.5 → 15.4 (-0%) |
| typing p50 ms | 5.4 → 5.3 (-2%~) | 5.4 → 5.4 (-1%) | 5.4 → 5.4 (-0%) | 5.4 → 5.4 (+0%) |
| page switch p50 ms | 11.7 → 12.1 (+4%) | 12.4 → 12.3 (-1%) | 13.8 → 14.8 (+7%) | 20.3 → 21.3 (+5%*) |
| scroll fps | - | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) |
| touchpad scroll CPU % | - | 7.4 → 6.9 (-8%~) | 7.3 → 7.9 (+7%) | 6.8 → 7.6 (+11%) |
| wheel scroll CPU % | 8.0 → 8.4 (+4%) | 8.6 → 9.2 (+7%~) | 9.4 → 9.0 (-5%) | 8.3 → 9.4 (+13%*) |
| fling CPU % | - | 11.9 → 12.0 (+0%) | 12.8 → 11.4 (-11%) | 11.6 → 12.3 (+6%) |
| resize fps | 40.7 → 40.7 (+0%) | 40.7 → 40.7 (+0%) | 41.6 → 41.6 (+0%) | 45.7 → 47.4 (+4%) |
| live update CPU % | 6.2 → 5.5 (-10%~) | 6.2 → 5.9 (-4%) | 5.8 → 5.3 (-8%) | 5.8 → 5.7 (-2%) |
| idle RSS MB | 86.7 → 88.0 (+2%~) | 87.5 → 88.8 (+2%~) | 89.6 → 90.7 (+1%*) | 95.7 → 96.9 (+1%*) |
| idle PSS MB | 61.7 → 65.7 (+7%~) | 62.5 → 66.5 (+6%~) | 58.5 → 62.2 (+6%) | 64.4 → 68.2 (+6%) |

## Rust, list

| metric | 10,000 | 1,000,000 |
|---|---|---|
| first frame ms | 91.7 → 84.9 (-7%~) | 91.7 → 88.3 (-4%~) |
| hover p50 ms | 5.7 → 5.7 (-0%) | 5.7 → 5.7 (-1%~) |
| sort p50 ms (sort and back) | 11.1 → 11.2 (+0%~) | 26.1 → 29.5 (+13%) |
| scroll fps | 144.0 → 144.0 (+0%) | 144.0 → 144.0 (+0%) |
| touchpad scroll CPU % | 7.0 → 6.7 (-5%) | 7.0 → 6.2 (-11%~) |
| wheel scroll CPU % | 8.8 → 8.6 (-2%) | 9.0 → 8.2 (-9%~) |
| fling CPU % | 10.2 → 11.1 (+9%~) | 11.6 → 10.8 (-6%~) |
| idle RSS MB | 82.2 → 83.0 (+1%~) | 94.2 → 95.4 (+1%~) |
| idle PSS MB | 59.7 → 63.0 (+6%~) | 71.9 → 75.4 (+5%~) |
