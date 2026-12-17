"""Writes `site/og.svg`, the share image of the page, from `site/data.json`.

It shows where nsh ranks at the largest app size, with the leaders of six metrics. The Pages
workflow turns it into `site/og.png` with rsvg-convert. Usage: python3 plots/og.py [data] [out]
"""

import json
import sys
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
W, H = 1200, 630
FONT = "Inter, Figtree, Helvetica, Arial, sans-serif"
INK, INK2, INK3 = "#16181d", "#4b5059", "#868b94"
LINE = "#e3e5e9"
NSH, NSH_BG = "#55800c", "#eef6dc"
BEST = "#3f7a12"
SHOWN = ["startup", "idle_rss", "hover_row", "key_type", "scroll_fps", "live_fps"]


def fmt(v):
    if v == 0:
        return "0"
    if abs(v) >= 100:
        return f"{v:,.0f}"
    return f"{v:.3g}"


def ranked(metric, values, frameworks):
    """Frameworks with a value, best first, with competition ranks (ties share a rank)."""
    rows = [(fw, v) for fw, v in zip(frameworks, values) if v is not None]
    lower = metric["better"] == "lower"
    rows.sort(key=lambda r: r[1] if lower else -r[1])
    out = []
    for fw, v in rows:
        better = sum(1 for _, o in rows if (o < v if lower else o > v))
        out.append((better + 1, fw, v))
    return out


def text(x, y, s, size, fill=INK, weight=400, anchor="start"):
    return (f'<text x="{x}" y="{y}" font-family="{FONT}" font-size="{size}" '
            f'font-weight="{weight}" fill="{fill}" text-anchor="{anchor}">{escape(str(s))}</text>')


def build(data):
    size = list(data["sizes"])[-1]
    sz = data["sizes"][size]
    fws = data["frameworks"]
    metrics = {m["id"]: m for m in data["metrics"]}
    nsh_ranks = [r for m in data["metrics"]
                 for r in ranked(m, sz["values"][m["id"]], fws) if r[1] == "nsh"]
    firsts = sum(1 for r in nsh_ranks if r[0] == 1)
    top3 = sum(1 for r in nsh_ranks if r[0] <= 3)
    others = len([fw for fw in fws if fw not in data["nsh"]])

    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">',
           f'<rect width="{W}" height="{H}" fill="#ffffff"/>',
           f'<rect width="{W}" height="8" fill="{NSH}"/>',
           text(60, 76, "GUI Bench", 24, INK2, 600),
           text(60, 132, "NSH against the GUI frameworks", 46, INK, 700),
           text(60, 172, f"Beside {others} frameworks and editions · {sz['label']} · "
                         f"{data['run']['hz']:g} Hz", 21, INK3),
           ]
    if sz.get("culling"):
        # The flagged frameworks cull off-screen rows by default: no rank claim.
        labels = data.get("labels", {})
        names = [labels.get(fw, fw) for fw in sz["culling"]]
        joined = names[0] if len(names) == 1 else ", ".join(names[:-1]) + " and " + names[-1]
        out += [text(W - 60, 100, f"{joined} default config", 24, NSH, 700, "end"),
                text(W - 60, 132, "content culling on · not like-for-like", 21, INK2, 500, "end")]
    else:
        out += [text(W - 60, 100, f"1st in {firsts}", 46, NSH, 750, "end"),
                text(W - 60, 132, f"of {len(nsh_ranks)} metrics · top 3 in {top3}", 21, INK2, 500, "end")]

    cols, cw, ch, gx, gy, x0, y0 = 3, 344, 186, 24, 22, 60, 208
    for i, mid in enumerate(SHOWN):
        m = metrics[mid]
        x, y = x0 + (i % cols) * (cw + gx), y0 + (i // cols) * (ch + gy)
        rows = ranked(m, sz["values"][mid], fws)
        nsh = next((r for r in rows if r[1] == "nsh"), None)
        shown = rows[:4]
        if nsh and nsh not in shown:
            shown = rows[:2] + [None, nsh]
        out.append(f'<rect x="{x}" y="{y}" width="{cw}" height="{ch}" rx="10" fill="none" stroke="{LINE}" stroke-width="2"/>')
        arrow = "↓" if m["better"] == "lower" else "↑"
        out.append(text(x + 20, y + 34, m["label"], 21, INK, 650))
        out.append(text(x + cw - 20, y + 34, f"{m['unit']} {arrow}", 17, INK3, 400, "end"))
        ry = y + 68
        for r in shown:
            if r is None:
                out.append(text(x + 52, ry - 4, "…", 20, INK3))
                ry += 34
                continue
            rank, fw, v = r
            is_nsh = fw == "nsh"
            if is_nsh:
                out.append(f'<rect x="{x + 8}" y="{ry - 23}" width="{cw - 16}" height="32" rx="6" fill="{NSH_BG}"/>')
            color = NSH if is_nsh else (BEST if rank == 1 else INK)
            weight = 700 if is_nsh or rank == 1 else 450
            out.append(text(x + 20, ry, f"{rank}", 20, INK3 if not is_nsh else NSH, 600))
            out.append(text(x + 52, ry, data.get("labels", {}).get(fw, fw), 20, color, weight))
            out.append(text(x + cw - 20, ry, fmt(v), 20, color, weight, "end"))
            ry += 34
    out.append("</svg>")
    return "\n".join(out) + "\n"


if __name__ == "__main__":
    src = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "site" / "data.json"
    dst = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "site" / "og.svg"
    dst.write_text(build(json.loads(src.read_text())))
    print(dst)
