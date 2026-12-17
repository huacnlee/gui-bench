# NSH-only rerun, 2026-12-17, Linux x64

- Second independent run of the NSH v0.10.0 cells (TSX `nsh` and Rust `nsh-rs`) with `just full --frameworks nsh,nsh-rs`,
  5 iterations and 5 launches per cell, to check the 2026-12-16 scroll CPU numbers. Other frameworks were not rerun.
- Same host, build and settings as 2026-12-16: CPU governor `powersave`, `--allow-noisy-host`.
- Result: app-scenario scroll CPU for `nsh-rs` stays above the 2026-12-04 (NSH 0.9.0) numbers in both 0.10 runs
  (1000 rows 7.3% -> 10.3% / 9.3%, 3000 rows 6.9% -> 10.7% / 8.7%); list-scenario scroll CPU is lower than 0.9.0.
