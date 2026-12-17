# NSH scroll content culling: method, background and timeline

This note explains how the NSH columns were measured and why their `app` results need context.
It keeps the published data honest without changing how NSH works.

## Background

- NSH culls scroll content by default since v0.5.0 (longbridge/nsh#1304, #1312). Views far from
  the viewport are not created; in TSX the far rows of an `Each` are placeholders that JS has not
  rendered. This is NSH's design for any scrollable content, not a benchmark mode.
- The published NSH columns use NSH v0.8.1 with its defaults. The benchmark apps were not changed
  to win: they hand the full row set (3,000 rows at the largest size) to `Each` / the Rust list,
  as do the NSGo apps (`nsgo`, `nsgo-tsx`, which follow NSH's design); the other apps build every
  row (IDIOMS.md, rule 4).
- NSH v0.8.1 has no switch to turn culling off on Linux.

## What each framework does in the `app` scenario

| | Rows given to the UI | Rows the engine builds | Work per filter / sort / search |
|---|---|---|---|
| NSH (TSX, Rust), default | all 3,000 | about 32 near the viewport, 2,968 placeholders | update the visible rows and placeholder sizes |
| NSGo (`nsgo`, `nsgo-tsx`), default | all 3,000 | about 32 near the viewport, 2,968 placeholders | update the visible rows and placeholder sizes |
| Every other framework without culling | all 3,000 | all 3,000 (see the survey below) | create and lay out every row; most skip drawing off-screen rows |
| `tuned` editions | all 3,000 | as the framework, with the app-side reuse listed in IDIOMS.md | as listed |

So NSH's and NSGo's default `app` numbers, `key-search` above all, measure less work than the
other frameworks do. They are real results for apps written the normal way, but they are not a
like-for-like ranking. The `list` scenario (10,000 and 1,000,000 rows) asks every framework for
its virtual list and is comparable across frameworks.

## Do other engines skip off-screen content?

We read each engine's source at the version this run uses, for one question: when an app puts
every row in a plain scroll container (as every `app` scenario here does), does the engine skip
work for rows outside the viewport, and at which stage?

Short answer: none of them skips **creating or laying out** off-screen rows, which is what NSH's
and NSGo's culling skips. Most skip **drawing** what is outside the scroll clip (GPUI and Flutter only in
part, after running paint code; Qt Quick only clips on the GPU). Most offer the same saving as an
opt-in virtual list or lazy builder, which the apps use in the `list` scenario and, per IDIOMS.md
rule 4, not in `app`; iced and Dioxus Native have none, and their `list` apps window the rows
themselves.

| Framework | Container in `app` | Creates every row | Lays out every row | Skips drawing off-screen | Opt-in alternative | Source |
|---|---|---|---|---|---|---|
| NSH | `Scroll` + `Each` | no, ~32 + placeholders | no, far rows are sized placeholders | yes | `List` (TSX), `virtual_list` (Rust) | [#1304](https://github.com/longbridge/nsh/pull/1304), [#1312](https://github.com/longbridge/nsh/pull/1312) |
| NSGo `60d286e` | `Scroll` + `Each` | no, first 32 rows + placeholders | no, far rows are sized placeholders | yes | `List` (both apps) | [core/flow.go](https://github.com/nsgo-dev/nsgo/blob/60d286eeaa48eeefa76f92b65a819b6c5b83a643/core/flow.go) |
| egui 0.37 | `ScrollArea::show` | yes, every frame | yes | yes: widgets check `is_rect_visible`, the tessellator drops clipped shapes | `ScrollArea::show_rows` | [ui.rs#L693](https://github.com/emilk/egui/blob/0.37.0/crates/egui/src/ui.rs#L693), [tessellator.rs#L1991](https://github.com/emilk/egui/blob/0.37.0/crates/epaint/src/tessellator.rs#L1991) |
| iced 0.14 | `scrollable(column!)` | yes | yes | yes: `Column::draw` skips children outside the viewport | none built in; `lazy` (iced-tuned) only skips rebuilding the view | [column.rs#L316-L328](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/column.rs#L316-L328), [lazy.rs](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/lazy.rs#L28) |
| floem `1351ffb` | `.scroll()` + `dyn_stack` | yes | yes | yes: clipped rows leave the paint order, the tree is still walked | `VirtualStack` | [paint/mod.rs#L158-L196](https://github.com/lapce/floem/blob/1351ffb162faeb8be983f1301d718a0d5fb59c27/src/paint/mod.rs#L158-L196) |
| vizia 0.4.0 | `ScrollView` + `List` | yes | yes | yes: a view is drawn only if its clipped bounds meet the dirty rect | `VirtualList` | [draw.rs#L271-L292](https://github.com/vizia/vizia/blob/0.4.0/crates/vizia_core/src/systems/draw.rs#L271-L292) |
| freya 0.6.0-alpha.2 | `ScrollView` | yes | yes | yes: nodes outside an ancestor clip are skipped | `VirtualScrollView` | [render_pipeline.rs#L180](https://github.com/marc2332/freya/blob/v0.6.0-alpha.2/crates/freya-core/src/render_pipeline.rs#L180) |
| GPUI (gpui-kit 0.11, gpui-pre 0.3.14) | `div().overflow_y_scroll()` | yes | yes | partly: every child paints, fully clipped primitives are dropped from the scene | `uniform_list`, `list` | [scene.rs](https://docs.rs/crate/gpui-pre/0.3.14/source/src/scene.rs#225) |
| GPUI Fast 0.1.19 | same app | yes | yes | as GPUI, and frames that only scroll reuse cached tiles of painted content | as GPUI | [fast/layers/paint.rs](https://docs.rs/crate/gpui-fast/0.1.19/source/src/fast/layers/paint.rs) |
| Slint 1.19.1 | `ScrollView` + `for` | yes | yes | yes: items outside the clip are not drawn, children are still visited | `ListView` creates only visible rows | [item_rendering.rs#L246-L285](https://github.com/slint-ui/slint/blob/v1.19.1/internal/core/item_rendering.rs#L246-L285), [repeater.rs](https://github.com/slint-ui/slint/blob/v1.19.1/internal/core/model/repeater.rs#L983) |
| Dioxus Native (Blitz, both renderers) | `div` with `overflow-y: auto` | yes | yes | yes: elements outside the viewport or scroll clip are skipped with their subtree | none in the engine | [blitz-paint render.rs#L533-L590](https://github.com/DioxusLabs/blitz/blob/1c447cb07a60249eeed942f080e6985224ed61ac/packages/blitz-paint/src/render.rs#L533-L590) |
| Tauri (WebKitGTK 2.52) | `div` with `overflow-y: auto` | yes | yes | yes: blocks outside the paint rect are skipped; only tiles near the viewport are rasterized | CSS `content-visibility: auto` (not used) | [RenderBlock.cpp#L935-L949](https://github.com/WebKit/WebKit/blob/webkitgtk-2.52.0/Source/WebCore/rendering/RenderBlock.cpp#L935-L949), [CoordinatedBackingStoreProxy.cpp#L211-L278](https://github.com/WebKit/WebKit/blob/webkitgtk-2.52.0/Source/WebCore/platform/graphics/texmap/coordinated/CoordinatedBackingStoreProxy.cpp#L211-L278) |
| Flutter 3.50.1 | `SingleChildScrollView` + `Column` | yes | yes | partly: every row's paint code runs, but draw calls outside the clip are not recorded or rasterized | `ListView` / `ListView.builder` build lazily | [dl_builder.cc#L1972-L2003](https://github.com/flutter/flutter/blob/3.50.1/engine/src/flutter/display_list/dl_builder.cc#L1972-L2003), [scroll_view.dart#L983-L992](https://github.com/flutter/flutter/blob/3.50.1/packages/flutter/lib/src/widgets/scroll_view.dart#L983-L992) |
| Qt 6 Quick | `ScrollView` + `Column` + `Repeater` | yes | yes | no CPU-side culling; only GPU scissoring | `ListView` | [scene graph renderer docs](https://doc.qt.io/qt-6/qtquick-visualcanvas-scenegraph-renderer.html) |
| zgui `b985e19` | `scroll` + keyed `for` | yes | yes | yes: off-screen subtrees are skipped in one step | `VirtualList` | [walk/mod.rs#L1160-L1170](https://github.com/zortax/zgui/blob/b985e19296b625f6f9ee1b66d6a5ff09d9de7ff6/crates/zgui-paint/src/walk/mod.rs#L1160-L1170) |
| lorelei `17635c1` | `div().scroll()` + `each` | yes | yes | yes: the CPU renderer draws only damaged tiles | `list(..)` mounts only rows in view | [layout.rs#L12-L16](https://github.com/philocalyst/lorelei/blob/17635c1c98df61a512064e9a2f44a4396234a0a6/crates/bough/src/layout.rs#L12-L16), [listview.rs](https://github.com/philocalyst/lorelei/blob/17635c1c98df61a512064e9a2f44a4396234a0a6/crates/bough/src/listview.rs#L1-L2) |
| Rune `6dbd757` | `col().scroll()` | yes | yes | yes: nodes outside the clip draw nothing, every node is still visited | `El::virtual_rows` | [paint/build.rs#L626-L635](https://github.com/anomalyco/rune/blob/6dbd757f29b2d12aed672bd6ec08ee1716df4e52/crates/rune/src/runtime/paint/build.rs#L626-L635) |
| MyGo v0.11.1 | `ui.Scroll` | yes, every frame | yes (cached by change, not by position) | yes: children outside the clip are skipped with their subtree | `ui.List` | [paint.go#L276-L314](https://github.com/egoist/mygo/blob/v0.11.1/ui/paint.go#L276-L314) |

Notes:

- "Skips drawing" covers paint and raster; every engine also clips on the GPU at the end.
- Flutter's `ListView(children:)` and Slint's `ListView` would build rows lazily, much like NSH;
  the apps do not use them in `app` because the scenario asks for real elements.
- Not verified: zgui-compositor (built against a local checkout we did not have), and
  whether torin (freya) or GPUI Fast cache layout in ways unrelated to the viewport.

## Method

- Host: Linux x64, `powersave` governor, run with `--allow-noisy-host`.
- 3 iterations per cell, one run, at 60 Hz and 144 Hz; all sizes (300, 1,000, 3,000 rows).
- Published data: `data/2026-12-04-linux-x64`, NSH v0.8.1 defaults, both NSH columns flagged
  `culling`.

## Stance

- The public tables show NSH as shipped. NSH's default is not changed to fit the benchmark, and
  the benchmark is not changed to favour NSH.
- Culling is part of NSH's and NSGo's architecture (avoid rendering large node trees), not a user
  switch, so no culling-off numbers are published as NSH or NSGo data.
- Slow paths found while investigating (for example GTK state propagation and layout over 3,000 live rows) are
  worked on in NSH as normal optimizations.

## Timeline

| Date (UTC) | Change |
|---|---|
| 2026-12-04 | #7, #9, #13: both NSH apps join the full matrix with NSH v0.8.1. |
| 2026-12-06 | A public comment asks why NSH's `key-search` is far ahead; the culling default is confirmed. |
| 2026-12-06 | #18: NSH columns flagged `culling`, README corrected. |
| 2026-12-06 | #19: culling notes corrected, `app`-scenario ranking for NSH withdrawn. |
| 2026-12-06 | #19: this note. |
| 2026-12-06 | #21: page note shortened; culling-off diagnostics removed (not an NSH configuration); engine survey added, page explanation moved to the end. |
