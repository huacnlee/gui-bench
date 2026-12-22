# gui-bench in NSGo TSX

The dashboard of `apps/shared/dashboard.rs` in TSX, built by NSGo TSX into an NSGo app.

- `App.tsx` mounts the app; `src/Dashboard.tsx` is the `app` scenario, `src/OrderList.tsx` the
  `list` scenario in NSGo's `List`, and `src/data.ts` the spec's data.
- `main.go` embeds the TSX, reads `--scenario` and `--rows` (a TSX app has no arguments), and
  hands them to the TSX as `guibench/native` (`native.go`).
- `build.sh` runs `go tool nsgo build` for the host, which compiles the TSX ahead. On Linux it
  copies the binary to `target/release/gui-bench.nsgotsx` and links `target/release/nsgo-tsx-bench`
  to it. On macOS it writes a `gui-bench.app` bundle and a launcher at
  `target/release/nsgo-tsx-bench`.

The app pins NSGo at `60d286eea` and NSGo TSX at `e93ac992d`, both on their main branch.
