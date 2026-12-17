# macOS measurements

The benchmark runner (`runner/`) drives every app under fakeland, a Linux Wayland compositor: it
sends the input, timestamps every frame and reads the pixels. macOS has no such compositor, so
these tools measure what an unattended Mac allows without screen recording or input
injection:

| Column | Meaning |
|---|---|
| `window_ms_*` | time from `exec` to the app's first on-screen window at least 200 pt wide (`CGWindowListCopyWindowInfo`, polled every 0.5 ms); median, min and max over 3 launches |
| `footprint_mb` | physical footprint of the app's process tree (`proc_pid_rusage`, what Activity Monitor calls Memory) at the end of the idle sample, 5 s after the window appeared, last launch |
| `peak_footprint_mb` | lifetime peak footprint of the same processes |
| `idle_cpu_ms_per_s` | CPU time per second over 3 s of idle, starting 2 s after the window appeared |
| `idle_wakeups_per_s` | package idle plus interrupt wakeups per second over the same 3 s |
| `binary_mb` | size of the app's executable as built (for NSH TSX and the NSGo apps the one in the packaged `.app`), in MB |
| `stripped_mb` | the same executable after `strip` on a copy: the Rust apps build with `debug = 1` and keep their symbol table, the packaged NSH runner has none, so compare this column |

`window_ms` is **not** the Linux `startup` number: it ends when the window server lists the
window, not at the first frame that shows the content, so a framework that orders its window
front before it lays out looks faster here than one that waits for content. The `appkit-empty`
row (an empty borderless `NSWindow`, `empty-window.swift`) is the floor of this method on the
host. There are no response, scrolling, resize or animation numbers on macOS yet: they need a
frame clock and input on a real, unlocked session.

Run:

```sh
macos/build.sh                                   # the tool and the empty-window reference
# build each app with `cargo build --release`; the NSH TSX app with `nsh package --target macos`;
# the NSGo apps with `./build.sh` in `apps/nsgo` and `apps/nsgo-tsx` (Go 1.27.5 or later), which write `.app` bundles
macos/run.py results.csv appkit-empty,nsh,nsh-rs,nsgo,nsgo-tsx,gpui-kit,iced
```

Run it at the foreground (interactive) scheduling priority with nothing else busy: a process
started by a background job on macOS runs throttled, and the empty window then takes 700 ms
instead of 100 ms.
