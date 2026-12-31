// Renders the comparison page from `data.json`, which `plots/site.py` writes from the newest run in
// `data/`: the theme switch, the one-line verdict, one bar chart per metric,
// the full table, the virtual list charts and the run notes. Sizes and scale live in the URL.
(async () => {
  const B = await (await fetch("data.json", { cache: "no-cache" })).json();
  const NS = "http://www.w3.org/2000/svg";
  const params = new URLSearchParams(location.search);
  const sizesOf = (scenario) => Object.keys(B.sizes).filter((k) => B.sizes[k].scenario === scenario);
  const pick = (scenario, ...wanted) => wanted.find((k) => sizesOf(scenario).includes(k));
  // The app and list sizes are different windows, so each has its own control and charts.
  // Older links hold a list size in `size`.
  const state = {
    size: pick("app", params.get("size")) || sizesOf("app").at(-1),
    list: pick("list", params.get("list"), params.get("size"), "list-10000") || sizesOf("list")[0],
    scale: params.get("scale") === "log" ? "log" : "linear",
  };
  const name = (fw) => (B.labels && B.labels[fw]) || fw;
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

  // Whether the framework ships no virtual list, so a list size has no number of its own for it.
  const noList = (fw, size) => (B.sizes[size].no_virtual_list || []).includes(fw);

  function sorted(metric, size) {
    const vals = B.sizes[size].values[metric.id];
    const dir = metric.better === "lower" ? 1 : -1;
    return B.frameworks.map((fw, i) => ({ fw, v: noList(fw, size) ? null : vals[i] })).sort((a, b) => {
      if (a.v == null) return b.v == null ? 0 : 1;
      if (b.v == null) return -1;
      return dir * (a.v - b.v);
    });
  }

  // Competition ranking among the frameworks that ran the step: ties share the better rank.
  function rankOf(metric, fw, size) {
    const rows = sorted(metric, size).filter((r) => r.v != null);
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

  function barChart(metric, size, W) {
    const rows = sorted(metric, size);
    const missing = (fw) => noList(fw, size) ? "no virtual list" : "skipped";
    const labelW = 104, valueW = 56, rowH = 19, barH = 12;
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
        rows.map((r) => `${name(r.fw)} ${r.v == null ? missing(r.fw) : fmt(r.v, metric.unit)}`).join(", "),
    });
    rows.forEach((r, i) => {
      const y = i * rowH;
      const kind = r.fw === "nsh" ? " nsh tsx" : r.fw === "nsh-rs" ? " nsh rs" : "";
      const g = el("g", { class: `fw${kind}` });
      g.append(el("title", {}, `${name(r.fw)}: ${r.v == null ? missing(r.fw) : fmt(r.v, metric.unit)}`));
      g.append(el("text", { x: labelW - 10, y: y + rowH / 2 + 4, "text-anchor": "end" }, name(r.fw)));
      if (r.v == null) {
        g.append(el("text", { class: "skipped", x: labelW + 6, y: y + rowH / 2 + 4 }, missing(r.fw)));
      } else {
        const w = x(r.v);
        const by = y + (rowH - barH) / 2;
        if (w > 0) g.append(el("rect", { class: "bar", x: labelW, y: by, width: w, height: barH, rx: Math.min(3, w / 2) }));
        g.append(el("text", { x: labelW + w + 7, y: y + rowH / 2 + 4 }, fmt(r.v)));
      }
      svg.append(g);
    });
    svg.append(el("line", { class: "axis", x1: labelW, x2: labelW, y1: 2, y2: H - 2 }));
    return svg;
  }

  // The buttons stay in place between renders, so the thumb can slide to the new choice.
  function seg(id, options, current, key) {
    const box = document.getElementById(id);
    if (!box.children.length) {
      box.append(...options.map(([value, label, title]) => {
        const b = html("button", "", label);
        if (title) b.title = title;
        b.type = "button";
        b.dataset.value = value;
        b.setAttribute("role", "radio");
        b.onclick = () => set({ [key]: value });
        return b;
      }));
    }
    for (const b of box.children) b.setAttribute("aria-checked", String(b.dataset.value === current));
  }

  function renderControls() {
    for (const [scenario, key] of [["app", "size"], ["list", "list"]]) {
      const sizes = sizesOf(scenario).map((k) => [k, B.sizes[k].tab, B.sizes[k].label]);
      seg(`size-${scenario}`, sizes, state[key], key);
    }
    seg("scale", [["linear", "Linear"], ["log", "Log"]], state.scale, "scale");
  }

  const sizeShort = () => B.sizes[state.size].short;

  // One sentence from the data: where nsh comes first at the selected size.
  function renderVerdict() {
    const ranked = B.metrics.map((m) => rankOf(m, "nsh", state.size)).filter(Boolean);
    const first = ranked.filter((r) => r.rank === 1).length;
    const top3 = ranked.filter((r) => r.rank <= 3).length;
    const size = B.sizes[state.size];
    // In the app scenario NSH culls off-screen rows while the others build all of them, so a
    // rank there mixes different amounts of work: no ranking sentence for those sizes.
    document.getElementById("verdict").textContent = size.culling && size.culling.length
      ? `At ${sizeShort()}, nsh builds only the visible rows (default content culling), so it is not ranked here.`
      : ranked.length
      ? `At ${sizeShort()}, nsh ranks first in ${first} of the ${ranked.length} metrics it was measured on, ` +
        `and in the top three in ${top3}.`
      : "";
  }

  // Says which metrics have no nsh value at the selected size, and why.
  function renderMissing() {
    const size = B.sizes[state.size];
    const missing = B.metrics.filter((m) => !rankOf(m, "nsh", state.size));
    const note = document.getElementById("missing");
    const text = size.note ||
      (missing.length ? `No nsh value for ${missing.length} of the ${B.metrics.length} metrics at this size: ` +
        `the step did not measure or the runner's budget rule skipped it.` : "");
    note.hidden = !text;
    note.textContent = text;
    if (text && size.diagnostic) {
      note.append(" ");
      const a = html("a", "", "How it works ↓");
      a.href = size.diagnostic;
      note.append(a);
    }
  }

  function chartGrid(metrics, size, prefix) {
    const grid = html("div", "grid");
    // Up to four in a row; larger groups go three to a row, and a short last row stretches.
    grid.style.setProperty("--cols", metrics.length <= 4 ? metrics.length : 3);
    for (const m of metrics) {
      const card = html("article", "card chart");
      card.id = `${prefix}-${m.id}`;
      card.dataset.metric = m.id;
      card.dataset.size = size;
      card.append(
        html("h3", "", m.label),
        html("div", "chart__sub", `${m.unit} · ${m.better} is better${state.scale === "log" ? " · log scale" : ""}`),
      );
      if (m.note && B.sizes[size].scenario === "app") card.append(html("p", "chart__note", m.note));
      grid.append(card);
    }
    return grid;
  }

  function renderCharts() {
    const groups = [...new Set(B.metrics.map((m) => m.group))];
    document.getElementById("groups").replaceChildren(...groups.map((g) => {
      const section = html("section");
      section.append(html("h2", "", g));
      section.append(chartGrid(B.metrics.filter((m) => m.group === g), state.size, "m"));
      return section;
    }));
    const over = B.sizes[state.list].over_budget || [];
    const overNote = document.getElementById("list-over");
    overNote.hidden = !over.length;
    overNote.textContent = `Over the response budget (a response over 1 s), measured and shown: ${over.map(name).join(", ")}.`;
    // The list has no menu, search, page or live step: only the metrics it measured.
    const listed = B.metrics.filter((m) => B.sizes[state.list].values[m.id].some((v) => v != null));
    document.getElementById("list-charts").replaceChildren(chartGrid(listed, state.list, "list"));
    drawCharts();
  }

  // Draws each chart at the real width of its card, so text keeps its size.
  function drawCharts() {
    for (const card of document.querySelectorAll(".chart[data-metric]")) {
      const m = B.metrics.find((m) => m.id === card.dataset.metric);
      const svg = barChart(m, card.dataset.size, Math.max(220, card.clientWidth - 32));
      const old = card.querySelector("svg");
      if (old) old.replaceWith(svg);
      else card.querySelector(".chart__sub").after(svg);
    }
  }

  // One row per framework, one column per metric, grouped like the charts.
  function renderTable() {
    const vals = B.sizes[state.size].values;
    const groups = [...new Set(B.metrics.map((m) => m.group))];
    const gr = html("tr", "groups");
    gr.append(html("th"));
    for (const g of groups) {
      const th = html("th", "", g);
      th.colSpan = B.metrics.filter((m) => m.group === g).length;
      gr.append(th);
    }
    const hr = html("tr");
    hr.append(html("th", "", "framework"));
    B.metrics.forEach((m, k) => {
      const first = k === 0 || B.metrics[k - 1].group !== m.group;
      const th = html("th", first ? "start" : "", m.short || m.label);
      th.append(html("span", "unit", `${m.unit} ${m.better === "lower" ? "↓" : "↑"}`));
      th.title = `${m.label}: ${m.unit}, ${m.better} is better`;
      hr.append(th);
    });
    const thead = html("thead");
    thead.append(gr, hr);

    const ends = Object.fromEntries(B.metrics.map((m) => {
      const present = vals[m.id].filter((v) => v != null);
      const lo = Math.min(...present), hi = Math.max(...present);
      return [m.id, m.better === "lower" ? [lo, hi] : [hi, lo]];
    }));
    const tbody = html("tbody");
    B.frameworks.forEach((fw, i) => {
      const tr = html("tr", fw === "nsh" ? "nsh tsx" : fw === "nsh-rs" ? "nsh rs" : "");
      tr.append(html("td", "", name(fw)));
      B.metrics.forEach((m, k) => {
        const v = vals[m.id][i];
        const first = k === 0 || B.metrics[k - 1].group !== m.group;
        const [best, worst] = ends[m.id];
        const mark = v == null || best === worst ? "" : v === best ? "best" : v === worst ? "worst" : "";
        const cls = [first ? "start" : "", mark].join(" ").trim();
        tr.append(html("td", cls, v == null ? "—" : fmt(v)));
      });
      tbody.append(tr);
    });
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
    const h = r.host || {};
    const machine = [h.cpu, h.gpu, h.memory, h.os, h.kernel,
      h.governor && `${h.governor} CPU governor`].filter(Boolean).join(", ");
    const setup = html("li", "",
      `Measured on one machine${machine ? ` (${machine})` : ""}, in a headless Wayland compositor at ` +
      `${r.output.width}×${r.output.height} and ${r.hz} Hz, ${r.effort.iterations} iterations and ` +
      `${r.effort.launches} launches per cell.`);
    document.getElementById("run").replaceChildren(setup, source, html("li", "", `Frameworks: ${versions.join(", ")}.`));
    document.getElementById("hero-frameworks").textContent =
      B.frameworks.filter((fw) => !isNsh(fw)).length;
  }

  function render() {
    renderControls();
    renderVerdict();
    renderMissing();
    renderCharts();
    renderTable();
  }

  function set(patch) {
    Object.assign(state, patch);
    const q = new URLSearchParams({ size: state.size, list: state.list, scale: state.scale });
    history.replaceState(null, "", `?${q}`);
    render();
  }

  // The bars turn to frosted glass once content runs under them. On <body>: the theme owns <html>'s class.
  const onScroll = () => document.body.classList.toggle("scrolled", scrollY > 8);
  addEventListener("scroll", onScroll, { passive: true });
  onScroll();

  let resizeTimer;
  addEventListener("resize", () => {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(drawCharts, 100);
  });

  initTheme();
  renderRun();
  render();
})();
