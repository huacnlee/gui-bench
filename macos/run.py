#!/usr/bin/env python3
"""Usage: macos/run.py <out.csv> <framework,...>. Runs the macOS cells: for each framework and size, LAUNCHES launches measure the time to
the first on-screen window; the last also samples 3 s of idle. Writes results.csv."""
import glob, json, os, shutil, statistics, subprocess, sys, tempfile, time, csv
G = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MB = os.path.join(G, "macos/target/macbench")
OUT = sys.argv[1]
fws = sys.argv[2].split(",")
LAUNCHES = 3
CELLS = [("app", n) for n in (30, 300, 1000, 3000)] + [("list", n) for n in (10000, 1000000)]
def binary(fw):
    if fw == "nsh":
        return os.path.join(G, "apps/nsh/run-macos.sh")
    if fw == "appkit-empty":
        return os.path.join(G, "macos/target/empty-window")
    # The NSGo apps' macOS build.sh writes a launcher here that execs the .app bundle.
    return os.path.join(G, f"apps/{fw}/target/release/{fw}-bench")
def executable(fw):
    """The app's own executable: for NSH TSX and the NSGo apps the one in the .app bundle."""
    if fw == "nsh":
        found = glob.glob(os.path.join(G, "apps/nsh/.nsh/out/*.app/Contents/MacOS/*"))
        return found[0] if found else None
    if fw in ("nsgo", "nsgo-tsx"):
        found = glob.glob(os.path.join(G, f"apps/{fw}/target/gui-bench-*-macos_*/gui-bench.app/Contents/MacOS/*"))
        return found[0] if found else None
    return binary(fw)
def sizes_mb(path):
    """The executable as built, and a copy without its symbol table (`strip`): the Rust apps keep
    their symbols (`debug = 1`), the packaged NSH runner has none."""
    with tempfile.TemporaryDirectory() as d:
        copy = os.path.join(d, "bin")
        shutil.copy(path, copy)
        subprocess.run(["strip", copy], capture_output=True)
        return round(os.path.getsize(path) / 1e6, 2), round(os.path.getsize(copy) / 1e6, 2)
rows = []
for fw in fws:
    b, exe = binary(fw), executable(fw)
    if not exe or not os.path.exists(exe):
        print("skip", fw, "no binary", flush=True); continue
    binary_mb, stripped_mb = sizes_mb(exe)
    for scen, n in CELLS:
        launches = []
        for i in range(LAUNCHES):
            idle = 3 if i == LAUNCHES - 1 else 0
            r = subprocess.run([MB, str(idle), b, "--scenario", scen, "--rows", str(n)], capture_output=True, text=True, timeout=90)
            try: launches.append(json.loads(r.stdout.strip().splitlines()[-1]))
            except Exception: launches.append({"error": r.stdout + r.stderr})
            time.sleep(0.5)
        w = [l["window_ms"] for l in launches if l.get("window_ms") is not None]
        last = launches[-1]
        row = {"scenario": scen, "framework": fw, "rows": n,
               "launches": len(launches), "windows": len(w),
               "window_ms_median": round(statistics.median(w), 1) if w else "",
               "window_ms_min": round(min(w), 1) if w else "",
               "window_ms_max": round(max(w), 1) if w else ""}
        for k in ("footprint_mb", "peak_footprint_mb", "idle_cpu_ms_per_s", "idle_wakeups_per_s", "processes"):
            v = last.get(k); row[k] = round(v, 2) if isinstance(v, float) else (v if v is not None else "")
        row["exited"] = ";".join(str(l.get("exited")) for l in launches if "exited" in l)
        row["binary_mb"], row["stripped_mb"] = binary_mb, stripped_mb
        rows.append(row); print(json.dumps(row), flush=True)
        with open(OUT, "w", newline="") as f:
            wr = csv.DictWriter(f, fieldnames=list(rows[0].keys())); wr.writeheader(); wr.writerows(rows)
