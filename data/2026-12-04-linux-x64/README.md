# Full run, 2026-12-04, Linux x64

- `just full`: 19 frameworks, 114 cells (app and list scenarios, 60/144 Hz), 1 iteration per cell.
- NSH TSX and NSH Rust were re-run on NSH v0.8.1 (startup measured 6 times) and replace the
  NSH cells of the first pass. The NSH TSX startup of 2550 ms in the first pass was an outlier;
  v0.8.1 measures 196 ms.
- Host CPU governor was `powersave`; the run used `--allow-noisy-host`. Read absolute numbers
  as orders of magnitude, not exact values. `valid` in `summary.csv` marks noisy samples.
- Known gaps: in the NSH app scenario the `click-menu` step reports no popup window, so the
  following scroll / key-type / resize steps were skipped. No framework produced resize data.
- `run.json` indexes the run; `summary.csv` is `plots/export.py` output. Raw per-cell JSON and
  figures are not committed (about 300 MB); regenerate figures with `plots/all.py`.
