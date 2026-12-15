# Plico GUI Bench

The adapter pins the [Plico v0.9.1 release](https://github.com/SunDoge/plico/releases/tag/v0.9.1). Cargo
fetches the framework from Git. Both scenarios use the shared dashboard data,
input coordinates and fakeland measurements. The app uses Plico's default
renderer and queue configuration.

From the gui-bench root, after installing the host prerequisites in the
[runner guide](../../README.md):

```sh
(cd runner && cargo build --release --locked)
(cd apps/plico && cargo test --release --locked && cargo build --release --locked)

runner/target/release/gui-bench --frameworks plico --quick \
    --scenarios list --rows 10000 --out results/list-smoke
runner/target/release/gui-bench --frameworks plico --quick \
    --scenarios app --rows 1000 --out results/app-smoke
```

Use a fresh output directory for each run. Omit `--quick` for the normal
sample counts. Omit `--rows` as well to use the upstream size matrix.
Use `--allow-noisy-host` only for diagnostics when the host check fails.
Inspect each cell's errors, skipped steps and over_budget, and each report's
validity checks and timeouts. A successful runner exit alone does not
certify the results. Check explicit synchronization before comparing
input-to-GPU latency across renderers.

* **app** uses Plico's built-in `each` for both orders and messages. Sorting,
  filtering and search process the full data set. Only visible rows plus
  overscan are mounted, so compare this as a culled app, not a full tree.
  Orders use fixed heights and order numbers as keys. Messages are measured
  on demand. The export control uses Plico's anchored popover and buttons.
  The rounded square uses SVG rotation driven by the host clock. KPI updates
  use the shared 100 ms tick.
* **list** uses Plico's built-in `each` with 52 px rows and the shared
  sorted index vector. It does not materialize a million customer strings.
* Both launch via TreeSource with SystemClock, native scroll handling and
  the default renderer. No modifications to the benchmark probes are needed.
