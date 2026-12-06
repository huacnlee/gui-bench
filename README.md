# GUI Bench

Benchmarks of [NSH](https://nsh.dev) beside the Rust GUI frameworks, Slint, Qt, Flutter, MyGo and
Tauri, under [fakeland](https://github.com/zortax/fakeland), a headless Wayland compositor that
sends real input and times every frame. It is a fork of
[zortax/gui-bench](https://github.com/zortax/gui-bench) with NSH and more frameworks added.

The newest run is on the page at <https://huacnlee.github.io/gui-bench/>, and every number of it
in [data.json](https://huacnlee.github.io/gui-bench/data.json).

Small apps are fast everywhere. This suite measures what happens as an app
grows: how long a hover, a key, a sort or a page switch takes, and whether
scrolling, resizing and animation stay smooth.

## Scenarios

Every framework has one app in `apps/<framework>`
(`<framework>-bench --scenario app|list --rows N`). All apps draw the same
pixels from one spec, `apps/shared/dashboard.rs`.

**`app`** is an analytics workbench: sidebar, top bar with search, live switch
and export menu, metric cards, a bar chart, filters, an orders table, and a
messages page with wrapping text. `--rows` sets the number of orders and
messages. They are real elements, not virtualized, so the element tree grows
with it:

| `--rows` | 30 | 300 | 1,000 | 3,000 |
|---|---|---|---|---|
| elements | 558 | 3,528 | 11,228 | 33,228 |

**`list`** is the same order rows in the framework's virtual list, with 10,000
and 1,000,000 rows.

Each cell runs at 144 Hz and takes these steps:

| Step | Input | Result |
|---|---|---|
| `startup` | three launches | time to the first frame with the content |
| `idle` | none for 3 s | memory, VRAM, CPU time, wakeups |
| `hover-nav`, `hover-row` | pointer onto a nav item, an order row | response time |
| `click-compare`, `click-filter`, `click-sort`, `click-menu` | chart toggle, status filter, sort, export menu | response time |
| `key-search`, `key-type` | a key that hides every order; a key beside the messages | response time |
| `page-messages`, `page-overview` | nav click that replaces the page | response time |
| `scroll`, `scroll-wheel`, `scroll-fling` | touchpad glide, mouse wheel, fling | frame pacing, missed refreshes |
| `resize`, `resize-messages` | 640x480 to 1200x800 in 1 s | time from new size to its frame |
| `live` | four values at 10 Hz and a spinner | frame pacing |

`list` takes `startup`, `idle`, `hover-row`, `click-sort` and the scrolls.

**Response time** runs from the input to the finished frame (commit plus GPU),
without the wait for the next refresh. It is continuous, so it shows growth
long before a frame is missed.

To keep a run short:

- Sizes run smallest first. A framework whose hover takes over 250 ms, or any
  response over a second, skips the rest; results mark those sizes as over
  budget.
- A cell that misses more than 1 % of the refreshes while scrolling or
  animating repeats those steps at 60 Hz.

## Frameworks

| Name | Stack | Renderer |
|---|---|---|
| zgui | zgui, branch `main` | wgpu |
| gpui-kit | GPUI with gpui-kit 0.11.0 components (gpui-component) | wgpu |
| freya | freya 0.6.0-alpha.2 | Skia, Vulkan |
| vizia | vizia 0.4.0 | Skia, OpenGL |
| floem | floem at `1351ffb` | vger, wgpu |
| iced | iced 0.14.0 | wgpu |
| egui | eframe 0.37.0 | wgpu |
| dioxus | dioxus-native 0.8.0-alpha.4 (Blitz) | vello-gpu, wgpu |
| lorelei | lorelei at `17635c1` (its crates are still named `bough`) | CPU, `wl_shm` buffers |
| tauri | Tauri 2.13.0 with SolidJS 1.9.20, as the web-stack reference | WebKitGTK 2.52 |

These run only by name (`--frameworks`) and build with `just build-extra`:

| Name | Stack | Renderer |
|---|---|---|
| rune | Rune at `6dbd757` (`dev` branch, pre-release), `rune-kit` | wgpu |
| slint | Slint 1.19.1, UI in `.slint`, winit backend | FemtoVG, OpenGL |
| mygo | MyGo v0.11.1, native `ui` package (Go, no cgo) | OpenGL in a GTK 3 `GtkGLArea` |
| flutter | Flutter 3.50.1, Material (`material_ui` 1.12.0), GTK embedder | Impeller, OpenGL ES |
| qt | Qt 6 Quick (QML, Basic style) from the host, 6.5 or later; built against 6.11.2 | Qt RHI, OpenGL, `wayland` QPA |

Editions are other builds of an app:

| Edition | Difference |
|---|---|
| gpui-kit-tuned | views embedded with `cached` |
| iced-tuned | rows and cards wrapped in `lazy` |
| gpui-kit-fast | GPUI Fast 0.1.19 |
| dioxus-skia | Skia renderer |

NSH has two columns, built from one NSH commit:

| Framework | Version | Renderer |
|---|---|---|
| nsh | NSH TSX (`apps/nsh`, packaged with `nsh package`) | NSH Linux backend |
| nsh-rs | NSH Rust API (`apps/nsh-rs`) | NSH Linux backend |

Both implement both scenarios (`app`, and `list` in NSH's virtual list) and run in the
default and full matrices, so an NSH result always has every other framework, size and
measurement beside it. `just build-nsh` builds them and needs the `nsh` CLI on `PATH`.

### NSH content culling

Method, background, per-framework workload and timeline: [NSH-CULLING.md](NSH-CULLING.md).

NSH culls scroll content: a scroll view makes the native views of its content only near the
viewport and makes the rest as it is scrolled to
([longbridge/nsh#1304](https://github.com/longbridge/nsh/pull/1304)), and inside a culling scroll
view an `Each` renders its first rows and leaves far rows as sized placeholders until they come
near ([longbridge/nsh#1312](https://github.com/longbridge/nsh/pull/1312)). Both landed in
November 2026 and ship in every release since v0.5.0; the platform apps turn culling on, so on
Linux it is the default, and v0.8.1 has no switch for it. It is a framework performance
mechanism, not something written for this benchmark: the NSH dashboards use a plain `Scroll`
with `Each` over every order, and neither opts into a virtual list. At 3,000 rows about 32 rows
are made and 2,968 are placeholders.

**What the published NSH numbers mean.** The `app` results of both NSH columns are measured with
the NSH release in its default configuration, and they stay that way: they show how NSH's
default behaves in this dashboard. The `app` scenario's rule, however, asks for every order as an
element (IDIOMS.md, rule 4), and every other framework here builds every row. NSH therefore does
less building work than the others in the same cell, so a rank across the columns compares
different amounts of work. Both NSH columns carry the `culling` flag (hollow markers in the
plots), the page states this beside the results, and it no longer ranks NSH in the `app`
scenario.

**Correction.** Earlier posts and an earlier version of the page called NSH first in page
switching and sorting in the `app` scenario. That ranking put NSH's culled build next to full
builds and is withdrawn. The underlying measurements are unchanged.

**Diagnostic run, culling off.** To see what culling contributes and what a full build costs in
NSH, both apps were rebuilt from NSH main with longbridge/nsh#4585 and `content_culling: false`
(the TSX app through an `nsh` CLI built from the same source) and every NSH cell was rerun. This turns
off a capability the release ships with, so these numbers are a controlled experiment and not
NSH's published result; the page keeps showing the release numbers. Conditions: all sizes,
60 and 144 Hz, 3 iterations, `powersave` host, `--allow-noisy-host`, one run per column; the patched
builds log `content_culling=false` in `app.log`. Data and the patch are in
[diagnostics/2026-12-06-nsh-culling-off](diagnostics/2026-12-06-nsh-culling-off/README.md).

| 144 Hz, 3,000 rows unless noted | nsh (TSX), release default | nsh (TSX), culling off | nsh-rs, release default | nsh-rs, culling off |
|---|---|---|---|---|
| startup content | 210 ms | 959 ms | 314 ms | 877 ms |
| key-search total p50 | 12.2 ms | 429 ms | 71.2 ms | 345 ms |
| click-filter total p50 | 13.3 ms | 171 ms | 43.1 ms | 172 ms |
| click-sort total p50 | 22.3 ms | 197 ms | 33.0 ms | 211 ms |
| page-overview total p50 | 20.2 ms | 883 ms | 128 ms | 694 ms |
| hover-row total p50 | 5.7 ms | 21.3 ms | 5.7 ms | 26.3 ms |
| scroll fps | 142 | 43 | 142 | 39 |
| idle RSS max | 102 MB | 528 MB | 224 MB | 502 MB |
| 300 rows: key-search total p50 | 12.1 ms | 52.0 ms | 17.3 ms | 50.5 ms |
| 1,000 rows: key-search total p50 | 12.2 ms | 137 ms | 37.8 ms | 113 ms |

Page switching has two directions; do not mix them. `page-messages` switches from the overview to
the messages page (NSH TSX, release default: 21.1 ms p50 at 3,000 rows and 144 Hz, the number
quoted in the original post). `page-overview` switches back to the overview, which rebuilds the
order table (883 ms above is that direction, with culling off). The two are different
operations, and the 883 ms is not a remeasurement of the 21.1 ms.

### Comparing frameworks for real apps

The `app` scenario answers one question: what a full retained UI tree of a given size costs
each framework when every row is built. Keep it for that. It cannot say which framework makes
a real app faster, because real apps do not build rows nobody sees.

For that second question, compare frameworks this way:

- Fix the same data, the same viewport size, the same user interaction and the same functional
  result (the rows a user sees after the step, in the right order and content).
- Measure the end-to-end latency of the same user operation, from input to the frame that shows
  the result, plus smoothness, memory and CPU while doing it.
- Let each framework use what production apps use: default content culling, virtual lists,
  caching, lazy views. Disclose which mechanisms each entry uses next to its numbers.
- Sorting, filtering and search must still cover the whole data set, not only the visible rows.

The `list` scenario (10,000 and 1,000,000 rows in each framework's virtual list) is closest to
this today. NSH's `app` numbers with culling on are a data point of this kind, not of a
full-tree comparison. What each supports:

| Test | Supports | Does not support |
|---|---|---|
| `app` scenario (full tree, rule 4) | the cost of building and updating every row of a large retained tree | which framework a real app should pick; any rank that includes NSH's culled numbers |
| real-app method above (`list` today) | end-to-end latency of the same user operation with production techniques, disclosed | the raw cost of a full UI tree |

The other apps were checked against the same rule: each builds every order row and message
card in the `app` scenario, and the only app-side reuse is the two `tuned` editions listed
below. NSH is the only framework here whose engine skips building off-screen rows.

The comparison page also shows the `list` scenario (10,000 and 1,000,000 rows) for every
framework. Cells over the response budget keep their measured steps; for example NSH TSX sorts
1,000,000 rows in about 1.1 s, the slowest of all frameworks.

The tuned editions run by default; the last two run by name or with
`just full`. Lorelei is not yet a complete framework and runs only by name
(`--frameworks lorelei`). `run.json` records the exact version and git revision of every
framework.

The page shows `gpui-kit`, `gpui-kit-tuned` and `gpui-kit-fast` as gpui, gpui-tuned and
gpui-fast: they measure GPUI, and gpui-kit is the component library the dashboard is built with.
The run data keeps the ids.

Apps use built-in widgets and the patterns their docs teach, with framework
defaults for rendering and scrolling. Where a framework lacks a part, the app
builds it by hand and the results mark it. [IDIOMS.md](IDIOMS.md) has the rule
and the list.

## Run

```sh
just build        # apps, editions, runner
just build-min    # optional: every app again, built for the smallest binary
just quick        # small matrix
just run          # default matrix, about 2 hours
just full         # all editions, 5 iterations, every size
just plots        # figures for results/latest
just image        # explorer image with the runs inside
just image-push   # build it and push it to ghcr.io/zortax/gui-bench
```

`just run` takes runner options, such as
`--scenarios app --frameworks zgui,egui --rows 300,3000`. `--resume --out
results/<run>` continues or extends a run.

`just build-min` builds each app with `opt-level = "z"`, fat LTO, one codegen
unit, `panic = "abort"`, no symbols and a size-optimized standard library
(nightly, `rust-src`). The benchmarks never run these builds; a run records
their sizes for the binary size chart.

For valid numbers, set the CPU governor to `performance` and leave the machine
idle; run one matrix at a time. The runner refuses `powersave` unless given
`--allow-noisy-host`. A disturbed measurement is repeated up to twice and
flagged invalid if it stays disturbed.

## Results

`results/<run>/run.json` indexes the run: cells, binary sizes, hand-built
parts, framework versions. Each cell directory
`<scenario>/<framework>/<hz>hz/<rows>/` holds `cell.json`, screenshots,
`startup.json`, the app log and one report per step.

`python3 plots/all.py <run>` writes `summary.csv` and seven figures:

| Figure | Shows |
|---|---|
| `capacity.png` | how many elements each interaction tolerates within a 144 Hz and a 60 Hz frame |
| `response.png` | response time against elements, per interaction |
| `slope.png` | milliseconds added per 1,000 elements |
| `smoothness.png` | slowest frames and missed refreshes against elements |
| `timelines.png` | a fling, frame by frame |
| `baseline.png` | startup, memory, idle CPU, hover and binary size (of the size build, if built) of the small app |
| `list.png` | the virtual list at both sizes |

The [explorer](explorer/README.md) is a web app over the same data.

### Published runs

A run to publish goes into `data/<run>/`: its `README.md` (host, how noisy it was, what it
covers), `run.json` and `summary.csv`. An optional `host.json` describes the test machine in free
text, which the page states in one sentence:

```json
{"cpu": "24-core Intel Core Ultra 7 270K Plus", "gpu": "Intel integrated graphics",
 "memory": "32 GB RAM", "os": "Omarchy 4.6 (Arch Linux)", "kernel": "Linux 7.3.6",
 "governor": "powersave"}
```

### The page

[`site/`](site) compares NSH with every framework in the numbers of the `app` scenario of the
newest run in `data/`. `.github/workflows/pages.yml` publishes it at
<https://huacnlee.github.io/gui-bench/> on every push to `main` that changes `data/`, `site/`
or the scripts below:

- `plots/site.py` writes `site/data.json`: every number of the page, the metric definitions,
  the run and its test machine, and the display names (`labels`). Agents read it, and
  `site/llms.txt` explains it.
- `plots/og.py` draws the share image from `data.json` (NSH's ranks and the leaders of six
  metrics at the largest size); the workflow renders it to `site/og.png` with `rsvg-convert`.

To preview it:

```sh
python3 plots/site.py && python3 plots/og.py && rsvg-convert site/og.svg -o site/og.png
python3 -m http.server -d site 8000
```

## Method

- Output: 1280x800, scale 1, 144 Hz. Times are compositor timestamps;
  presentation is the modeled refresh of the fake display.
- A probe sends its input at a planned phase of the refresh and detects the
  response in the pixels of a region. A second input restores the state
  between repeats. Hover takes 3 × 10 samples, other probes 3 × 6.
- Idle apps draw on input without waiting for a frame callback, so input to
  commit does not depend on the input's phase.
- Scrolling uses each framework's own scroll container, scale, smoothing and
  momentum. The analyzer measures the app's content gain first and judges
  steps against it. Glide and fling send four events per refresh. The wheel
  moves in notches and has no missed-refresh count.
- Missed refreshes are those without a new frame while one was due.
- Startup ends at the frame that shows the spec's layout, since some
  frameworks present an empty frame first.
- No accessibility bus by default; `--a11y` runs one, which costs some
  frameworks much more than others.
- fakeland samples CPU time, wakeups, memory and GPU use of the app's process
  tree every 50 ms, and derives CPU and GPU time per frame. Power is
  device-wide and only context.
