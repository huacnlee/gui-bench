// Renders the comparison page from `window.BENCH`: the NSH rank tiles, one bar
// chart per metric, and the full table. State lives in the URL query.
(() => {
  const B = window.BENCH;
  const params = new URLSearchParams(location.search);
  const state = {
    size: B.sizes[params.get("size")] ? params.get("size") : "3000",
    scale: params.get("scale") === "log" ? "log" : "linear",
  };
  const NS = "http://www.w3.org/2000/svg";

  const fmt = (v, unit) => {
    if (v == null) return "—";
    const n = Math.abs(v) >= 100 ? Math.round(v).toLocaleString("en") :
      Math.abs(v) >= 10 ? v.toFixed(1).replace(/\.0$/, "") :
      Math.abs(v) >= 1 ? v.toFixed(2).replace(/\.?0+$/, "") :
      v === 0 ? "0" : v.toPrecision(2);
    return unit ? `${n} ${unit}` : n;
  };

  function sorted(metric) {
    const vals = B.sizes[state.size].values[metric.id];
    const rows = B.frameworks.map((fw, i) => ({ fw, v: vals[i] }));
    const dir = metric.better === "lower" ? 1 : -1;
    return rows.sort((a, b) => {
      if (a.v == null) return b.v == null ? 0 : 1;
      if (b.v == null) return -1;
      return dir * (a.v - b.v);
    });
  }

  // Competition ranking: ties share the better rank.
  function nshRank(metric) {
    const rows = sorted(metric).filter((r) => r.v != null);
    const nsh = rows.find((r) => r.fw === "nsh");
    if (!nsh) return null;
    const better = rows.filter((r) =>
      metric.better === "lower" ? r.v < nsh.v : r.v > nsh.v).length;
    return { rank: better + 1, of: rows.length, v: nsh.v };
  }

  function el(tag, attrs = {}, text) {
    const e = document.createElementNS(NS, tag);
    for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
    if (text != null) e.textContent = text;
    return e;
  }

  function barChart(metric, W) {
    const rows = sorted(metric);
    const labelW = 104, valueW = 76, rowH = 22, barH = 14;
    const plotW = W - labelW - valueW;
    const present = rows.filter((r) => r.v != null).map((r) => r.v);
    const max = Math.max(...present);
    const positive = present.filter((v) => v > 0);
    const log = state.scale === "log" && positive.length > 1;
    const lo = log ? Math.min(...positive) / 2 : 0;
    const x = (v) => {
      if (log) {
        const t = (Math.log10(Math.max(v, lo)) - Math.log10(lo)) / (Math.log10(max) - Math.log10(lo));
        return Math.max(2, t * plotW);
      }
      return max > 0 ? Math.max(v > 0 ? 2 : 0, (v / max) * plotW) : 0;
    };
    const H = rows.length * rowH + 4;
    const svg = el("svg", { viewBox: `0 0 ${W} ${H}`, role: "img",
      "aria-label": `${metric.label}, ${metric.unit}, ${metric.better} is better` });
    svg.append(el("line", { class: "gridline", x1: labelW, x2: labelW, y1: 0, y2: H }));
    rows.forEach((r, i) => {
      const y = i * rowH + 2;
      const g = el("g", { class: `fw${r.fw === "nsh" ? " nsh" : ""}` });
      g.append(el("title", {}, `${r.fw}: ${fmt(r.v, metric.unit)}`));
      g.append(el("rect", { class: "hit", x: 0, y, width: W, height: rowH }));
      g.append(el("text", { x: labelW - 8, y: y + rowH / 2 + 4, "text-anchor": "end" }, r.fw));
      if (r.v == null) {
        g.append(el("text", { class: "skipped", x: labelW + 6, y: y + rowH / 2 + 4 }, "skipped"));
      } else {
        const w = x(r.v);
        const by = y + (rowH - barH) / 2;
        // Square at the baseline, rounded at the data end.
        const rad = Math.min(4, w / 2);
        const d = `M${labelW},${by} h${w - rad} a${rad},${rad} 0 0 1 ${rad},${rad} v${barH - 2 * rad} a${rad},${rad} 0 0 1 -${rad},${rad} h-${w - rad} Z`;
        if (w > 0) g.append(el("path", { class: "bar", d }));
        g.append(el("text", { x: labelW + w + 6, y: y + rowH / 2 + 4 }, fmt(r.v)));
      }
      svg.append(g);
    });
    return svg;
  }

  function renderControls() {
    const size = document.getElementById("size");
    size.replaceChildren(...Object.entries(B.sizes).map(([k, s]) => {
      const b = document.createElement("button");
      b.textContent = s.label;
      b.setAttribute("aria-pressed", String(k === state.size));
      b.onclick = () => set({ size: k });
      return b;
    }));
    const scale = document.getElementById("scale");
    scale.replaceChildren(...["linear", "log"].map((k) => {
      const b = document.createElement("button");
      b.textContent = k === "linear" ? "Linear" : "Log";
      b.setAttribute("aria-pressed", String(k === state.scale));
      b.onclick = () => set({ scale: k });
      return b;
    }));
  }

  function renderRanks() {
    const box = document.getElementById("ranks");
    box.replaceChildren(...B.metrics.map((m) => {
      const r = nshRank(m);
      const d = document.createElement("div");
      d.className = "rank";
      d.dataset.tier = !r || m.note ? "" : r.rank <= 2 ? "top" : r.rank > r.of - 3 ? "low" : "";
      d.onclick = () => document.getElementById(`m-${m.id}`).scrollIntoView({ behavior: "smooth", block: "center" });
      d.innerHTML = `<div class="name"></div><div class="pos"></div><div class="val"></div>`;
      d.querySelector(".name").textContent = m.label;
      d.querySelector(".pos").innerHTML = r ? `#${r.rank} <small>of ${r.of}</small>` : "—";
      d.querySelector(".val").textContent =
        `${fmt(r && r.v, m.unit)} · ${m.better} is better${m.note ? " · see note" : ""}`;
      return d;
    }));
  }

  function renderCharts() {
    const groups = [...new Set(B.metrics.map((m) => m.group))];
    const root = document.getElementById("groups");
    root.replaceChildren(...groups.flatMap((g) => {
      const h = document.createElement("h2");
      h.textContent = g;
      const grid = document.createElement("div");
      grid.className = "grid";
      for (const m of B.metrics.filter((m) => m.group === g)) {
        const card = document.createElement("section");
        card.className = "card chart";
        card.id = `m-${m.id}`;
        card.innerHTML = `<h3></h3><div class="sub"></div>`;
        card.querySelector("h3").textContent = m.label;
        card.querySelector(".sub").textContent =
          `${m.unit} · ${m.better} is better${state.scale === "log" ? " · log scale" : ""}`;
        card.dataset.metric = m.id;
        if (m.note) {
          const n = document.createElement("p");
          n.className = "note";
          n.textContent = m.note;
          card.append(n);
        }
        grid.append(card);
      }
      return [h, grid];
    }));
    drawCharts();
  }

  // Draws each chart at the real width of its card, so text keeps its size.
  function drawCharts() {
    for (const card of document.querySelectorAll(".chart[data-metric]")) {
      const m = B.metrics.find((m) => m.id === card.dataset.metric);
      const W = Math.max(280, card.clientWidth - 36);
      const svg = barChart(m, W);
      const old = card.querySelector("svg");
      if (old) old.replaceWith(svg);
      else card.querySelector(".sub").after(svg);
    }
  }

  let resizeTimer;
  addEventListener("resize", () => {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(drawCharts, 100);
  });

  function renderTable() {
    const t = document.getElementById("table");
    const vals = B.sizes[state.size].values;
    const head = `<thead><tr><th>metric</th>${B.frameworks.map((f) =>
      `<th class="${f === "nsh" ? "nsh" : ""}">${f}</th>`).join("")}</tr></thead>`;
    let body = "", group = "";
    for (const m of B.metrics) {
      if (m.group !== group) {
        group = m.group;
        body += `<tr class="group"><td colspan="${B.frameworks.length + 1}">${group}</td></tr>`;
      }
      const row = vals[m.id];
      const present = row.filter((v) => v != null);
      const best = m.better === "lower" ? Math.min(...present) : Math.max(...present);
      body += `<tr><td>${m.label} <span style="color:var(--text-tertiary)">${m.unit}</span></td>${row.map((v, i) => {
        const cls = [B.frameworks[i] === "nsh" ? "nsh" : "", v === best ? "best" : ""].join(" ");
        return `<td class="${cls}">${v == null ? "—" : fmt(v)}</td>`;
      }).join("")}</tr>`;
    }
    t.innerHTML = head + `<tbody>${body}</tbody>`;
  }

  function render() {
    renderControls();
    renderRanks();
    renderCharts();
    renderTable();
  }

  function set(patch) {
    Object.assign(state, patch);
    const q = new URLSearchParams({ size: state.size, scale: state.scale });
    history.replaceState(null, "", `?${q}`);
    render();
  }

  render();
})();
