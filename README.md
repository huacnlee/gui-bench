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

**`list`** is the same order rows in the framework's virtual list, with 3,000,
10,000 and 1,000,000 rows. iced and Dioxus have no virtual list, so their apps
build only the visible rows by hand ([IDIOMS.md](IDIOMS.md#parts-built-by-hand)).

The two are different windows, so their sizes are not one series: most frameworks use less memory at
10,000 list rows than at 3,000 app rows, because a virtual list builds only the rows in and near the
window. At the same row count, idle memory in MB on macOS
([data](data/2026-12-31-macos-arm64-rows/README.md)):

| Framework | 3,000 rows, all | 10,000 rows, all | 3,000 rows, list | 10,000 rows, list | 1,000,000 rows, list |
|---|---:|---:|---:|---:|---:|
| nsh ¹ | 38 | 63 | 25 | 25 | 41 |
| nsh-rs ¹ | 33 | 58 | 21 | 21 | 36 |
| dioxus | 175 | 520 | no virtual list ² | no virtual list ² | no virtual list ² |
| egui | 116 | 217 | 52 | 52 | 56 |
| floem | 955 | 2,716 | 80 | 80 | 89 |
| freya | 347 | 1,000 | 76 | 76 | 79 |
| gpui | 268 | 714 | 65 | 65 | 69 |
| gpui-fast | 217 | 605 | 66 | 66 | 70 |
| iced | 127 | 294 | no virtual list ² | no virtual list ² | no virtual list ² |
| mygo | 76 | 139 | 65 | 65 | 69 |
| slint | 2,638 | not run | 134 | 134 | 138 |
| vizia | 581 | 1,304 | 172 | 172 | 179 |
| zgui | 304 | 836 | 77 | 79 | 82 |

¹ NSH [culls](#nsh-content-culling) off-screen rows in the `app` scenario by default.

² Their list apps build the visible rows by hand; those numbers are in the data.

Each cell runs at 144 Hz and takes these steps:

| Step | Input | Result |
|---|---|---|
| `startup` | three launches (five with `--full`, two with `--quick`) | time to the first frame with the content |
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
| gpui-kit | GPUI 0.3 with gpui-kit 1.2.0 components (gpui-component) | wgpu |
| freya | freya 0.6.0-alpha.6 | Skia, Vulkan |
| vizia | vizia 0.5.0 | Skia, OpenGL |
| floem | floem 0.3.0 | vger, wgpu |
| iced | iced 0.14.0 | wgpu |
| egui | eframe 0.38.1 | wgpu |
| dioxus | dioxus-native 0.8.0-alpha.4 (Blitz) | vello-gpu, wgpu |
| lorelei | lorelei at `17635c1` (its crates are still named `bough`) | CPU, `wl_shm` buffers |
| tauri | Tauri 2.13.1 with SolidJS 1.9.20, as the web-stack reference | WebKitGTK 2.52 |

These run only by name (`--frameworks`) and build with `just build-extra`:

| Name | Stack | Renderer |
|---|---|---|
| rune | Rune at `6dbd757` (`dev` branch, pre-release), `rune-kit` | wgpu |
| slint | Slint 1.19.1, UI in `.slint`, winit backend | FemtoVG, OpenGL |
| mygo | MyGo v1.0.0-beta.19 (latest 1.0 release; no 1.0.0 stable yet), native `ui` package (Go, no cgo) | OpenGL in a GTK 3 `GtkGLArea` |
| flutter | Flutter 3.50.4, Material (`material_ui` 1.12.0), GTK embedder | Impeller, OpenGL ES |
| qt | Qt 6 Quick (QML, Basic style) from the host, 6.5 or later; built against 6.12.1 | Qt RHI, OpenGL, `wayland` QPA |

Editions are other builds of an app:

| Edition | Difference |
|---|---|
| gpui-kit-tuned | views embedded with `cached` |
| iced-tuned | rows and cards wrapped in `lazy` |
| gpui-kit-fast | GPUI Fast 0.1.25, with gpui-kit 1.2.0 |
| dioxus-skia | Skia renderer |

NSH has two columns, built from one NSH commit. The published data uses the NSH 0.12.0 release (tag `v0.12.0`, 2026-12-30):

| Framework | Version | Renderer |
|---|---|---|
| nsh | NSH TSX (`apps/nsh`, packaged with `nsh package`) | NSH Linux backend |
| nsh-rs | NSH Rust API (`apps/nsh-rs`) | NSH Linux backend |

Both implement both scenarios (`app`, and `list` in NSH's virtual list) and run in the
default and full matrices, so an NSH result always has every other framework, size and
measurement beside it. `just build-nsh` builds them and needs the `nsh` CLI on `PATH`.

### NSH content culling

Method, background, per-framework workload, a survey of whether other engines skip off-screen content (they skip drawing it, not creating or laying it out) and timeline: [NSH-CULLING.md](NSH-CULLING.md).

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

The `list` scenario (3,000, 10,000 and 1,000,000 rows in a virtual list, made by hand in the iced
and Dioxus apps and by TanStack Virtual in the Tauri app) is closest to this today. NSH's `app` numbers with culling on are a data point of this kind, not of a
full-tree comparison. What each supports:

| Test | Supports | Does not support |
|---|---|---|
| `app` scenario (full tree, rule 4) | the cost of building and updating every row of a large retained tree | which framework a real app should pick; any rank that includes NSH's culled numbers |
| real-app method above (`list` today) | end-to-end latency of the same user operation with production techniques, disclosed | the raw cost of a full UI tree |

The other apps were checked against the same rule: each builds every order row and message
card in the `app` scenario, and the only app-side reuse is the two `tuned` editions listed
below. NSH is the only framework here whose engine skips building off-screen rows.

The comparison page shows the `list` sizes in a section of their own (3,000 rows from the next full
Linux run on), without the numbers of iced, Dioxus and Tauri, which ship no virtual list. Cells over the response budget keep their measured steps; for example NSH TSX sorts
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

On a host with two kinds of cores, such as Intel's P and E cores, `--cpus 0-7` keeps the
compositor and the apps on the CPUs it names. Without it the scheduler picks the kind of core for
every launch, and the same app answers faster or slower from run to run. A framework that spreads
its work over many threads then has only these cores for them. `run.json` records the CPUs of a
run as `cpus`, and `--resume` refuses to mix two sets. Mesa's shader and disk cache threads set
their own CPUs, so they still run on every core.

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

A click probe that toggles (`click-sort`, `click-compare`, `click-filter`, `page-*`) measures both
clicks: the click itself on the even repeats and the click that brings the state back on the odd
ones. Their `latency` section pools both, so for a sort of a long list its `total_p50` is the
midpoint of a slow sort and a fast click back to the unsorted order. `summary.csv` adds the
sections `latency_forward` (the click itself) and `latency_back`. The page's sort column and the
response figures use the forward click.

| Figure | Shows |
|---|---|
| `capacity.png` | how many elements each interaction tolerates within a 144 Hz and a 60 Hz frame |
| `response.png` | response time against elements, per interaction |
| `slope.png` | milliseconds added per 1,000 elements |
| `smoothness.png` | slowest frames and missed refreshes against elements |
| `timelines.png` | a fling, frame by frame |
| `baseline.png` | startup, memory, idle CPU, hover and binary size (of the size build, if built) of the small app |
| `list.png` | the virtual list at each size |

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

`data/2026-12-09-macos-arm64/` (Apple M6), `data/2026-12-29-macos-arm64/` (Apple M3, NSH 0.11.1 beside 0.11.0) and
`data/2026-12-30-macos-arm64/` (Apple M6, NSH 0.12.0 beside 0.11.1) are macOS runs, not runner runs, and not comparable with each other: [`macos/`](macos) measures the
time to the first on-screen window, memory, idle CPU and wakeups, and binary size, in
`macos.csv`. Its `window_ms` is not the Linux `startup` (first content frame), so the two are
not ranked side by side, and macOS has no response, scrolling, resize or animation numbers. The
file is not named `summary.csv`, so the page keeps showing the Linux run.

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
