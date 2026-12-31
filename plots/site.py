"""Writes `site/data.json`, the numbers of the comparison page, from the newest run in `data/`.

The page and AI agents read the same file. Each value is the median of the run's `summary.csv`
for the `app` scenario at the main refresh rate; `null` marks a step with no value (skipped by
the budget rule, or not measured). The test machine comes from the run's optional `host.json`
(free-text os, cpu, gpu, memory, kernel and governor). Usage: python3 plots/site.py [run dir] [out file]
"""

import csv
import datetime
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPO = "https://github.com/huacnlee/gui-bench"

# NSH first, then the order of the run.
FIRST = ["nsh", "nsh-rs"]
NOTES = {
    "nsh": "The dashboard written in TSX (apps/nsh), packaged with `nsh package`.",
    "nsh-rs": "The same dashboard written in Rust against NSH's Rust API (apps/nsh-rs), with no "
              "TSX layer. Same NSH release as nsh.",
}

# Shown beside the app-scenario results: NSH's numbers are its default configuration, which
# builds fewer rows than the scenario's rule asks of the others.
# The full explanation is the "NSH's default scroll culling" section at the end of the page.
DIAG = "#nsh-culling"
CULLING_NOTE = (
    "NSH runs with its defaults: it builds only the rows near the viewport, "
    "while the other frameworks build every row."
)

# The list scenario is a separate section of the page: only the orders table, in a virtual list.
LIST_NOTE = (
    "Only the orders table, in the framework's own virtual list, which builds just the rows in and "
    "near the window (about 15 fit). Low memory here is the memory of those rows, not of all of them. "
    "Do not compare with the app sizes."
)
# These frameworks ship no virtual list. Their list apps build the visible rows by hand (iced, Dioxus)
# or with TanStack Virtual (Tauri), see IDIOMS.md, so the page shows no number for them there: it
# would read as if the framework itself held 10,000 rows in that little memory.
NO_VIRTUAL_LIST = {"iced", "iced-tuned", "dioxus", "dioxus-skia", "tauri"}
METRIC_NOTES = {
    "idle_rss": "Grows with the rows, because every row is built. NSH grows least: it builds only "
                "the rows near the viewport by default.",
}

def compact(n):
    """10000 -> "10K", 1000000 -> "1M": short enough to keep the size tabs on one line."""
    for div, unit in ((1_000_000, "M"), (1_000, "K")):
        if n >= div and n % div == 0:
            return f"{n // div:,}{unit}"
    return f"{n:,}"


# Page names where the run's id would mislead: the gpui-kit apps measure GPUI, not gpui-kit.
LABELS = {"gpui-kit": "gpui", "gpui-kit-tuned": "gpui-tuned", "gpui-kit-fast": "gpui-fast"}

# One-line column heads for the numbers table.
SHORT = {"startup": "Startup", "idle_cpu": "CPU", "idle_rss": "RSS", "idle_commits": "Commits",
         "hover_row": "hover", "click_sort": "sort", "click_menu": "menu", "key_search": "search",
         "key_type": "type", "page_messages": "page", "scroll_fps": "scroll",
         "scroll_p99": "scroll p99", "wheel_fps": "wheel", "resize_fps": "resize", "live_fps": "live"}

# (id, label, unit, better, group, measurement, section, metric, scale)
METRICS = [
    ("startup", "Startup, first frame", "ms", "lower", "Baseline",
     "startup", "startup", "first_present_ms", 1),
    ("idle_cpu", "Idle CPU", "ms/s", "lower", "Baseline",
     "idle", "resources", "cpu_ms_per_s", 1),
    ("idle_rss", "Idle memory (RSS)", "MB", "lower", "Baseline",
     "idle", "resources", "rss_max", 1e-6),
    ("idle_commits", "Idle commits", "/s", "lower", "Baseline",
     "idle", "idle_efficiency", "commits_per_s", 1),
    # A sort counts the sort click alone: the click back to the unsorted order is measured
    # too, and pooling both reports the midpoint of a slow and a fast click.
    *[(step.replace("-", "_"), step, "ms", "lower", "Response time (p50)",
       step, "latency_forward" if step == "click-sort" else "latency", "total_p50", 1)
      for step in ["hover-row", "click-sort", "click-menu", "key-search", "key-type",
                   "page-messages"]],
    ("scroll_fps", "scroll (touchpad)", "fps", "higher", "Smoothness",
     "scroll", "frame_pacing", "fps", 1),
    ("scroll_p99", "scroll interval p99", "ms", "lower", "Smoothness",
     "scroll", "frame_pacing", "interval_p99", 1),
    # No scroll-wheel fps: the wheel turns about 13 notches a second, so an app that moves the
    # content once per notch without smoothing draws about 27 frames a second at any speed.
    # That rate counts the input events, not what the app can hold (see runner scrolls()).
    ("resize_fps", "resize", "fps", "higher", "Smoothness",
     "resize", "frame_pacing", "fps", 1),
    ("live_fps", "live updates", "fps", "higher", "Smoothness",
     "live", "frame_pacing", "fps", 1),
]


def full_runs():
    """Runs that cover the comparison, oldest first. A partial rerun (e.g. NSH only) has fewer
    than three frameworks in run.json and never becomes the page's run."""
    runs = []
    for p in sorted((ROOT / "data").glob("*/summary.csv")):
        meta = p.parent / "run.json"
        if meta.exists() and len(json.loads(meta.read_text()).get("frameworks", [])) >= 3:
            runs.append(p.parent)
    return runs


def newest_run():
    runs = full_runs()
    if not runs:
        sys.exit("no full run with a summary.csv and run.json in data/")
    return runs[-1]


def read_rows(run, hz):
    rows = {}
    with (run / "summary.csv").open() as f:
        for r in csv.DictReader(f):
            if r["scenario"] not in ("app", "list") or float(r["hz"]) != hz:
                continue
            size = int(r["rows"]) if r["scenario"] == "app" else f"list-{r['rows']}"
            key = (r["framework"], size, r["measurement"], r["section"], r["metric"])
            rows[key] = (float(r["median"]), r["valid"] != "False")
    # A summary.csv written before the toggle clicks were split by direction has only the pooled
    # latency; use it rather than drop the cell.
    for (fw, size, meas, sec, name), value in list(rows.items()):
        if meas.startswith("click-") and sec == "latency":
            rows.setdefault((fw, size, meas, "latency_forward", name), value)
    return rows


def round_sig(v):
    return float(f"{v:.3g}") if v else v


def build(run):
    meta = json.loads((run / "run.json").read_text())
    hz = meta["hz"]["main"]
    rows = read_rows(run, hz)

    # A framework that failed to build or was skipped in this run keeps its numbers from the
    # newest earlier full run that measured it, so a new run never drops a framework from the page.
    present = {fw for fw, *_ in rows}
    carried = {}
    for old in reversed([r for r in full_runs() if r.name < run.name]):
        old_meta = json.loads((old / "run.json").read_text())
        if old_meta["hz"]["main"] != hz:
            continue
        old_rows = read_rows(old, hz)
        for fw in sorted({fw for fw, *_ in old_rows} - present):
            carried[fw] = {"run": old.name,
                           "version": old_meta.get("framework_versions", {}).get(fw)}
            rows.update({k: v for k, v in old_rows.items() if k[0] == fw})
            meta["frameworks"].append(fw)
        present = {fw for fw, *_ in rows}
    frameworks = [fw for fw in FIRST if fw in present]
    frameworks += [fw for fw in meta["frameworks"] if fw in present and fw not in frameworks]
    over = {(c["cell"]["framework"], c["cell"]["rows"]) for c in meta["cells"]
            if c["cell"]["scenario"] == "list" and c["cell"]["hz"] == hz and c.get("over_budget")}
    # The app sizes last: og.py draws the last one.
    sizes = sorted({n for _, n, *_ in rows if isinstance(n, str)}, key=lambda k: int(k[5:]))
    sizes += sorted({n for _, n, *_ in rows if isinstance(n, int)})
    elements = meta["elements"]

    out_sizes = {}
    for n in sizes:
        values, noisy = {}, {}
        for mid, *_, meas, sec, name, scale in METRICS:
            cells = [rows.get((fw, n, meas, sec, name)) for fw in frameworks]
            values[mid] = [None if c is None else round_sig(c[0] * scale) for c in cells]
            noisy[mid] = [fw for fw, c in zip(frameworks, cells) if c is not None and not c[1]]
        if isinstance(n, str):
            count = int(n[5:])
            over_fw = [fw for fw in frameworks if (fw, count) in over]
            out_sizes[n] = {
                "rows": count,
                "scenario": "list",
                "label": f"list {count:,} rows",
                "short": f"list {count:,}",
                "tab": compact(count),
                "note": LIST_NOTE,
                "over_budget": over_fw,
                "no_virtual_list": [fw for fw in frameworks if fw in NO_VIRTUAL_LIST],
                "values": values,
                "noisy": {k: v for k, v in noisy.items() if v},
            }
            continue
        count = elements["chrome"] + elements["per_row"] * n
        out_sizes[str(n)] = {
            "rows": n,
            "scenario": "app",
            "elements": count,
            "label": f"{n:,} rows · {count:,} elements",
            "note": CULLING_NOTE,
            "culling": [fw for fw in FIRST if fw in frameworks],
            "diagnostic": DIAG,
            "short": f"{n:,} rows",
            "tab": f"{n:,}",
            "values": values,
            "noisy": {k: v for k, v in noisy.items() if v},
        }

    host_file = run / "host.json"
    host = json.loads(host_file.read_text()) if host_file.exists() else {}
    started = datetime.datetime.fromtimestamp(meta["started_unix"], datetime.UTC)
    return {
        "about": (
            "gui-bench: the same analytics dashboard built in every framework and driven by "
            "real Wayland input in a headless compositor. sizes.<rows>.values.<metric id> holds "
            "one value per entry of frameworks, in that order; labels gives the name the page shows "
            "for an id where it differs; null means no value (the step was "
            "skipped by the budget rule or not measured). noisy lists frameworks whose sample "
            "the runner flagged as noisy. no_virtual_list, on the list sizes, names the frameworks "
            "that ship no virtual list: their values come from one made by hand in the app or from a "
            "third-party library, and the page does not show them. Each value is the median from summary.csv."
        ),
        "run": {
            "id": run.name,
            "started": started.isoformat(timespec="seconds"),
            "scenario": "app, list",
            "hz": hz,
            "output": meta["output"],
            "host": host,
            "effort": meta["effort"],
            "readme": f"{REPO}/blob/main/data/{run.name}/README.md",
            "summary_csv": f"{REPO}/blob/main/data/{run.name}/summary.csv",
            "framework_versions": {
                **{fw: meta["framework_versions"][fw]
                   for fw in frameworks if fw in meta["framework_versions"]},
                **{fw: c["version"] for fw, c in carried.items() if c["version"]},
            },
            "carried": {fw: c["run"] for fw, c in carried.items()},
        },
        "frameworks": frameworks,
        "labels": {fw: LABELS[fw] for fw in frameworks if fw in LABELS},
        "notes": {fw: " ".join(x for x in (
            NOTES.get(fw),
            f"Not measured in this run; numbers from the {carried[fw]['run']} run."
            if fw in carried else None) if x)
            for fw in frameworks if fw in NOTES or fw in carried},
        "nsh": [fw for fw in FIRST if fw in frameworks],
        "metrics": [
            {"id": mid, "label": label, "short": SHORT.get(mid, label), "unit": unit,
             "better": better, "group": group, "source": f"{meas} / {sec} / {name}",
             **({"note": METRIC_NOTES[mid]} if mid in METRIC_NOTES else {})}
            for mid, label, unit, better, group, meas, sec, name, _ in METRICS
        ],
        "sizes": out_sizes,
    }


if __name__ == "__main__":
    run = Path(sys.argv[1]) if len(sys.argv) > 1 else newest_run()
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "site" / "data.json"
    out.write_text(json.dumps(build(run), indent=1) + "\n")
    print(out)
