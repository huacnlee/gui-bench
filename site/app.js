// Renders the comparison page from `data.json`, which `plots/site.py` writes from the newest run in
// `data/`: the theme switch, the headline numbers, the NSH rank tiles, one bar chart per metric,
// the full table and the run notes. Size and scale live in the URL.
(async () => {
  const B = await (await fetch("data.json")).json();
  const NS = "http://www.w3.org/2000/svg";
  const params = new URLSearchParams(location.search);
  const largest = Object.keys(B.sizes).at(-1);
  const state = {
    size: B.sizes[params.get("size")] ? params.get("size") : largest,
    scale: params.get("scale") === "log" ? "log" : "linear",
  };
  const name = (fw) => B.names[fw] || fw;
  const isNsh = (fw) => B.nsh.includes(fw);

  const fmt = (v, unit) => {
    if (v == null) return "—";
    const n = Math.abs(v) >= 100 ? Math.round(v).toLocaleString("en") :
      Math.abs(v) >= 10 ? v.toFixed(1).replace(/\.0$/, "") :
      Math.abs(v) >= 1 ? v.toFixed(2).replace(/\.?0+$/, "") :
      v === 0 ? "0" : v.toPrecision(2);
    return unit ? `${n} ${unit}` : n;
  };

  // Theme: system, light or dark, saved in localStorage.
  function initTheme() {
    const media = matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const pref = localStorage.getItem("theme") || "system";
      const dark = pref === "dark" || (pref === "system" && media.matches);
      document.documentElement.className = dark ? "dark" : "light";
      for (const b of document.querySelectorAll(".theme button")) {
        b.setAttribute("aria-checked", String(b.dataset.theme === pref));
      }
    };
    for (const b of document.querySelectorAll(".theme button")) {
      b.onclick = () => {
        localStorage.setItem("theme", b.dataset.theme);
        apply();
      };
    }
    media.addEventListener("change", apply);
    apply();
  }

  function sorted(metric) {
    const vals = B.sizes[state.size].values[metric.id];
    const dir = metric.better === "lower" ? 1 : -1;
    return B.frameworks.map((fw, i) => ({ fw, v: vals[i] })).sort((a, b) => {
      if (a.v == null) return b.v == null ? 0 : 1;
      if (b.v == null) return -1;
      return dir * (a.v - b.v);
    });
  }

  // Competition ranking among the frameworks that ran the step: ties share the better rank.
  function rankOf(metric, fw) {
    const rows = sorted(metric).filter((r) => r.v != null);
    const me = rows.find((r) => r.fw === fw);
    if (!me) return null;
    const better = rows.filter((r) => (metric.better === "lower" ? r.v < me.v : r.v > me.v)).length;
    return { rank: better + 1, of: rows.length, v: me.v };
  }

  function el(tag, attrs = {}, text) {
    const e = document.createElementNS(NS, tag);
    for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
    if (text != null) e.textContent = text;
    return e;
  }

  function html(tag, cls, text) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  }

  function barChart(metric, W) {
    const rows = sorted(metric);
    const labelW = 96, valueW = 64, rowH = 25, barH = 15;
    const plotW = W - labelW - valueW;
    const present = rows.filter((r) => r.v != null).map((r) => r.v);
    const max = Math.max(...present);
    const positive = present.filter((v) => v > 0);
    const log = state.scale === "log" && positive.length > 1;
    const lo = log ? Math.min(...positive) / 2 : 0;
    const x = (v) => {
      if (log) {
        const t = (Math.log10(Math.max(v, lo)) - Math.log10(lo)) / (Math.log10(max) - Math.log10(lo));
        return Math.max(3, t * plotW);
      }
      return max > 0 ? Math.max(v > 0 ? 3 : 0, (v / max) * plotW) : 0;
    };
    const H = rows.length * rowH;
    const svg = el("svg", {
      viewBox: `0 0 ${W} ${H}`, height: H, role: "img",
      "aria-label": `${metric.label} in ${metric.unit}, ${metric.better} is better. ` +
        rows.map((r) => `${name(r.fw)} ${fmt(r.v, metric.unit)}`).join(", "),
    });
    rows.forEach((r, i) => {
      const y = i * rowH;
      const kind = r.fw === "nsh" ? " nsh tsx" : r.fw === "nsh-rs" ? " nsh rs" : "";
      const g = el("g", { class: `fw${kind}` });
      g.append(el("title", {}, `${name(r.fw)}: ${fmt(r.v, metric.unit)}`));
      g.append(el("rect", { class: "rowbg", x: 0, y, width: W, height: rowH, rx: 6 }));
      g.append(el("text", { x: labelW - 10, y: y + rowH / 2 + 4.5, "text-anchor": "end" }, name(r.fw)));
      if (r.v == null) {
        g.append(el("text", { class: "skipped", x: labelW + 6, y: y + rowH / 2 + 4.5 }, "skipped"));
      } else {
        const w = x(r.v);
        const by = y + (rowH - barH) / 2;
        // Square at the baseline, rounded at the data end.
        const rad = Math.min(4, w / 2);
        const d = `M${labelW},${by} h${w - rad} a${rad},${rad} 0 0 1 ${rad},${rad} v${barH - 2 * rad} ` +
          `a${rad},${rad} 0 0 1 -${rad},${rad} h-${w - rad} Z`;
        if (w > 0) g.append(el("path", { class: "bar", d }));
        g.append(el("text", { x: labelW + w + 7, y: y + rowH / 2 + 4.5 }, fmt(r.v)));
      }
      svg.append(g);
    });
    svg.append(el("line", { class: "axis", x1: labelW, x2: labelW, y1: 2, y2: H - 2 }));
    return svg;
  }

  function seg(id, options, current, key) {
    document.getElementById(id).replaceChildren(...options.map(([value, label, extra]) => {
      const b = html("button", "", label);
      if (extra) b.append(html("span", "seg__extra", extra));
      b.type = "button";
      b.setAttribute("role", "radio");
      b.setAttribute("aria-checked", String(value === current));
      b.onclick = () => set({ [key]: value });
      return b;
    }));
  }

  function renderControls() {
    seg("size", Object.entries(B.sizes).map(([k, s]) => [k, s.short, s.label.slice(s.short.length)]), state.size, "size");
    seg("scale", [["linear", "Linear"], ["log", "Log"]], state.scale, "scale");
  }

  // Headline numbers of NSH TSX at the largest size.
  function renderStats() {
    const size = B.sizes[largest];
    const v = size.values;
    const i = B.frameworks.indexOf("nsh");
    const k = `${Math.round(size.elements / 1000)}k elements`;
    const stats = [
      [fmt(v.hover_row[i]), "ms", `hover response, ${k}`],
      [fmt(v.click_sort[i]), "ms", `sort response, ${k}`],
      [fmt(v.idle_cpu[i]), "ms/s", "CPU at rest"],
      [fmt(v.idle_rss[i]), "MB", `memory, ${k}`],
    ];
    document.getElementById("stats").replaceChildren(...stats.map(([n, unit, label]) => {
      const d = html("div");
      const dd = html("dd", "", n);
      dd.append(html("small", "", unit));
      d.append(dd, html("dt", "", label));
      return d;
    }));
  }

  function renderRanks() {
    document.getElementById("ranks").replaceChildren(...B.metrics.map((m) => {
      const tsx = rankOf(m, "nsh");
      const rs = rankOf(m, "nsh-rs");
      const b = html("button", "rank");
      b.type = "button";
      b.dataset.tier = !tsx || m.note ? "" : tsx.rank <= 2 ? "top" : tsx.rank > tsx.of - 3 ? "low" : "";
      b.onclick = () => document.getElementById(`m-${m.id}`).scrollIntoView({ behavior: "smooth", block: "center" });
      const pos = html("div", "rank__pos", tsx ? `#${tsx.rank}` : "—");
      if (tsx) pos.append(html("small", "", `of ${tsx.of} · NSH TSX`));
      b.append(
        html("div", "rank__name", m.label),
        pos,
        html("div", "rank__rs", rs ? `NSH Rust #${rs.rank}` : "NSH Rust —"),
        html("div", "rank__val", `${fmt(tsx && tsx.v, m.unit)} · ${m.better} is better${m.note ? " · see note" : ""}`),
      );
      return b;
    }));
  }

  function renderCharts() {
    const groups = [...new Set(B.metrics.map((m) => m.group))];
    document.getElementById("groups").replaceChildren(...groups.map((g) => {
      const section = html("section");
      section.append(html("h2", "", g));
      const grid = html("div", "grid");
      for (const m of B.metrics.filter((m) => m.group === g)) {
        const card = html("article", "card chart");
        card.id = `m-${m.id}`;
        card.dataset.metric = m.id;
        card.append(
          html("h3", "", m.label),
          html("div", "chart__sub", `${m.unit} · ${m.better} is better${state.scale === "log" ? " · log scale" : ""}`),
        );
        if (m.note) card.append(html("p", "chart__note", m.note));
        grid.append(card);
      }
      section.append(grid);
      return section;
    }));
    drawCharts();
  }

  // Draws each chart at the real width of its card, so text keeps its size.
  function drawCharts() {
    for (const card of document.querySelectorAll(".chart[data-metric]")) {
      const m = B.metrics.find((m) => m.id === card.dataset.metric);
      const svg = barChart(m, Math.max(280, card.clientWidth - 42));
      const old = card.querySelector("svg");
      if (old) old.replaceWith(svg);
      else card.querySelector(".chart__sub").after(svg);
    }
  }

  function renderTable() {
    const vals = B.sizes[state.size].values;
    const thead = html("thead");
    const hr = html("tr");
    hr.append(html("th", "", "metric"));
    for (const fw of B.frameworks) hr.append(html("th", isNsh(fw) ? "nsh" : "", name(fw)));
    thead.append(hr);
    const tbody = html("tbody");
    let group = "";
    for (const m of B.metrics) {
      if (m.group !== group) {
        group = m.group;
        const gr = html("tr", "group");
        const td = html("td", "", group);
        td.colSpan = B.frameworks.length + 1;
        gr.append(td);
        tbody.append(gr);
      }
      const row = vals[m.id];
      const present = row.filter((v) => v != null);
      const best = m.better === "lower" ? Math.min(...present) : Math.max(...present);
      const tr = html("tr");
      const first = html("td", "", `${m.label} `);
      first.append(html("span", "unit", m.unit));
      tr.append(first);
      row.forEach((v, i) => {
        const cls = [isNsh(B.frameworks[i]) ? "nsh" : "", v === best ? "best" : ""].join(" ").trim();
        tr.append(html("td", cls, v == null ? "—" : fmt(v)));
      });
      tbody.append(tr);
    }
    document.getElementById("table").replaceChildren(thead, tbody);
  }

  // The run the numbers come from, and the framework versions.
  function renderRun() {
    const r = B.run;
    const versions = B.frameworks.filter((fw) => r.framework_versions[fw]).map((fw) => {
      const v = r.framework_versions[fw];
      return `${name(fw)} ${v.version}${v.source === "crates.io" ? "" : ` (${v.source})`}`;
    });
    const source = html("li");
    source.append(
      `Run `, html("code", "", r.id), ` (${r.started.slice(0, 10)}): the ${r.scenario} scenario at ${r.hz} Hz, ` +
        `values are medians. Details in its `,
    );
    const readme = html("a", "", "README");
    readme.href = r.readme;
    const csv = html("a", "", "summary.csv");
    csv.href = r.summary_csv;
    source.append(readme, " and ", csv, ".");
    document.getElementById("run").replaceChildren(source, html("li", "", `Frameworks: ${versions.join(", ")}.`));
    document.getElementById("hero-frameworks").textContent =
      B.frameworks.filter((fw) => !isNsh(fw)).length;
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

  let resizeTimer;
  addEventListener("resize", () => {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(drawCharts, 100);
  });

  initTheme();
  renderStats();
  renderRun();
  render();
})();
