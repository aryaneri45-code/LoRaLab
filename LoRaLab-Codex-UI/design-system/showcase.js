// Galeri lokal. Tidak ada sambungan ke server, gateway, atau akun pengguna.
"use strict";
const $ = (id) => document.getElementById(id),
  all = (q) => [...document.querySelectorAll(q)];
$("sprite").innerHTML =
  '<svg xmlns="http://www.w3.org/2000/svg"><symbol id="ll-grid" viewBox="0 0 24 24"><path d="M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z"/></symbol><symbol id="ll-radio" viewBox="0 0 24 24"><path d="M9 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0M7 7a7 7 0 0 0 0 10m10 0a7 7 0 0 0 0-10M4 4a11 11 0 0 0 0 16M20 4a11 11 0 0 1 0 16"/></symbol><symbol id="ll-flask" viewBox="0 0 24 24"><path d="M9 3h6M10 3v7l-6 9q-1 2 2 2h12q3 0 2-2l-6-9V3M8 14h8"/></symbol><symbol id="ll-palette" viewBox="0 0 24 24"><path d="M21.5 11a9.5 9.5 0 1 0-11 10.5q4 0 3-3c-1-3 0-4 3-4q5 0 5-3.5ZM7 12h.4M10 8h.4M15 8h.4M17 11h.4"/></symbol><symbol id="ll-box" viewBox="0 0 24 24"><path d="M12 2 2 7l10 5 10-5-10-5ZM2 7v10l10 5 10-5V7M12 12v10M7 4.5 17 9.5"/></symbol><symbol id="ll-layers" viewBox="0 0 24 24"><path d="M2 7 12 2l10 5-10 5L2 7Zm0 5 10 5 10-5M2 17l10 5 10-5"/></symbol><symbol id="ll-table" viewBox="0 0 24 24"><path d="M3 4h18v16H3zM3 9h18M3 14h18M10 9v11"/></symbol><symbol id="ll-chart" viewBox="0 0 24 24"><path d="M4 4v16h17M8 15l4-5 3 2 6-8"/></symbol><symbol id="ll-book" viewBox="0 0 24 24"><path d="M4 4a2 2 0 0 1 2-2h14v20H6a2 2 0 0 1-2-2ZM4 20a3 3 0 0 1 3-3h13M9 6h6M9 10h4"/></symbol><symbol id="ll-sun" viewBox="0 0 24 24"><path d="M7 12a5 5 0 1 1 10 0 5 5 0 1 1-10 0M12 2v2M12 20v2M2 12h2M20 12h2M5 5l1 1M18 18l1 1M5 19l1-1M18 6l1-1"/></symbol><symbol id="ll-moon" viewBox="0 0 24 24"><path d="M21 14a9.5 9.5 0 0 1-11-11A9.5 9.5 0 1 0 21 14Z"/></symbol><symbol id="ll-download" viewBox="0 0 24 24"><path d="M4 16v4h16v-4M12 3v12m-5-5 5 5 5-5"/></symbol><symbol id="ll-signal" viewBox="0 0 24 24"><path d="M4 20v-3m5 3v-8m5 8V8m5 12V4"/></symbol><symbol id="ll-pulse" viewBox="0 0 24 24"><path d="M2 12h5l3-9 4 18 3-9h5"/></symbol><symbol id="ll-check" viewBox="0 0 24 24"><path d="M5 12l5 5L20 6"/></symbol><symbol id="ll-shield" viewBox="0 0 24 24"><path d="M12 2 4 5v6q0 7 8 11 8-4 8-11V5ZM8.5 11.5l2.5 2.5 4.5-5"/></symbol><symbol id="ll-alert" viewBox="0 0 24 24"><path d="M3 20h18L12 3 3 20ZM12 10v4m0 3v.1"/></symbol><symbol id="ll-next" viewBox="0 0 24 24"><path d="M9 5l7 7-7 7"/></symbol><symbol id="ll-menu" viewBox="0 0 24 24"><path d="M4 6h16M4 12h16M4 18h16"/></symbol><symbol id="ll-close" viewBox="0 0 24 24"><path d="M6 6l12 12M6 18 18 6"/></symbol><symbol id="ll-copy" viewBox="0 0 24 24"><path d="M8 8h13v13H8ZM4 16H3V3h13v1"/></symbol><symbol id="ll-info" viewBox="0 0 24 24"><path d="M2 12a10 10 0 1 0 20 0 10 10 0 1 0-20 0M12 11v5m0-9v.1"/></symbol><symbol id="ll-pause" viewBox="0 0 24 24"><path d="M8 5v14M16 5v14"/></symbol><symbol id="ll-play" viewBox="0 0 24 24"><path d="M6 3v18l14-9Z"/></symbol><symbol id="ll-sort" viewBox="0 0 24 24"><path d="M7 20V4l-4 4m4-4 4 4M17 4v16l-4-4m4 4 4-4"/></symbol><symbol id="ll-link" viewBox="0 0 24 24"><path d="M10 13a4 4 0 0 0 6 0l4-4a4 4 0 0 0-6-6l-2 2M14 11a4 4 0 0 0-6 0l-4 4a4 4 0 0 0 6 6l2-2"/></symbol><symbol id="ll-offline" viewBox="0 0 24 24"><path d="M3 3l18 18M2 9l3-2M8 5a16 16 0 0 1 14 4M5 13q3-3 6-3m5 1 3 2M8 17q4-4 8 0M12 20v.1"/></symbol><symbol id="ll-filter" viewBox="0 0 24 24"><path d="M3 6h6M13 6h8M3 18h10M17 18h4M9 4h4v4H9zM13 16h4v4h-4z"/></symbol></svg>';
const icon = (k) =>
  '<svg class="ll-ico" aria-hidden="true"><use href="#ll-' + k + '"/></svg>';
const fmt = (n, d = 0) =>
  n
    .toLocaleString("id-ID", {
      minimumFractionDigits: d,
      maximumFractionDigits: d,
    })
    .replace("-", "−");
const pill = (c, t, i = "") =>
  '<span class="ll-pill ' + c + '">' + (i ? icon(i) : "") + t + "</span>";
const btn = (id, t, i = "", c = "") =>
  '<button class="ll-btn ' +
  c +
  '" id="' +
  id +
  '">' +
  (i ? icon(i) : "") +
  t +
  "</button>";
const lead = (h, p, actions = "") =>
  '<div class="ll-between lead"><div><h1>' +
  h +
  "</h1><p>" +
  p +
  '</p></div><div class="ll-row">' +
  actions +
  "</div></div>";
const seg = (name, options, active) =>
  '<div class="ll-seg" role="group" aria-label="' +
  name +
  '">' +
  options
    .map(
      (x) => '<button aria-pressed="' + (x === active) + '">' + x + "</button>",
    )
    .join("") +
  "</div>";
const kv = (list) =>
  '<dl class="ll-kv">' +
  list
    .map(([k, v]) => "<div><dt>" + k + "</dt><dd>" + v + "</dd></div>")
    .join("") +
  "</dl>";
const select = (id, label, arr) =>
  '<select aria-label="' +
  label +
  '" id="' +
  id +
  '" class="ll-field">' +
  arr.map((x) => "<option>" + x + "</option>").join("") +
  "</select>";
const routes = [
  ["monitor", "grid", "Monitor radio", monitor],
  ["riset", "flask", "Eksperimen", research],
  ["dasar", "palette", "Warna & tipografi", foundations],
  ["komponen", "box", "Komponen", components],
  ["status", "layers", "Status & kondisi", states],
  ["data", "table", "Tabel & grafik", dataRules],
  ["versi", "book", "Panduan versi", versions],
];
let active = "",
  timer,
  chartResize,
  sf = "Semua SF",
  mode = "RSSI",
  page = 0;
$("nav").innerHTML = routes
  .map(
    ([key, i, label], n) =>
      (n === 0
        ? "<h2>Contoh layar</h2>"
        : n === 2
          ? "<h2>Pustaka UI</h2>"
          : "") +
      '<a href="#' +
      key +
      '">' +
      icon(i) +
      label +
      "</a>",
  )
  .join("");
$("waves").innerHTML = Array.from(
  { length: 9 },
  (_, i) =>
    '<path d="M0 ' +
    (23 + i * 2) +
    " C 38 " +
    (23 - i * 3) +
    ", 58 " +
    (69 - i * 4) +
    ", 99 " +
    (20 + i * 3) +
    " S 151 " +
    (16 + i * 5) +
    " 180 " +
    (17 + i * 3) +
    '" fill="none" stroke="var(--ll-mint)" stroke-width=".9" opacity="' +
    (0.18 + i * 0.057) +
    '"/>',
).join("");
$("open").innerHTML = icon("menu");
$("shut").innerHTML = icon("close");
$("demo").innerHTML = icon("flask") + "Data simulasi";
function menu(on) {
  $("rail").classList.toggle("shown", on);
  $("open").setAttribute("aria-expanded", on);
  $("shell").inert = on;
  if (on) $("shut").focus();
  else if ($("open").offsetWidth) $("open").focus();
}
$("open").onclick = () => menu(true);
$("shut").onclick = $("veil").onclick = () => menu(false);
$("nav").onclick = (e) => {
  if (e.target.closest("a") && $("rail").classList.contains("shown"))
    menu(false);
};
document.addEventListener("keydown", (e) => {
  if (!$("rail").classList.contains("shown")) return;
  if (e.key === "Escape") menu(false);
  if (e.key === "Tab") {
    let end = all("#nav a").at(-1);
    if (e.shiftKey && document.activeElement === $("shut")) {
      e.preventDefault();
      end.focus();
    } else if (!e.shiftKey && document.activeElement === end) {
      e.preventDefault();
      $("shut").focus();
    }
  }
});
window.addEventListener("resize", () => {
  if (innerWidth > 1050 && $("shell").inert) menu(false);
});
function setTheme(t) {
  document.documentElement.dataset.theme = t;
  let dark = t === "dark";
  $("theme").innerHTML = icon(dark ? "sun" : "moon");
  $("theme").title = "Gunakan tema " + (dark ? "terang" : "gelap");
  $("theme").setAttribute("aria-label", $("theme").title);
  if (active === "dasar") foundations();
}
setTheme("light");
$("theme").onclick = () =>
  setTheme(
    document.documentElement.dataset.theme === "light" ? "dark" : "light",
  );
function notify(t) {
  clearTimeout(timer);
  $("notice").textContent = t;
  timer = setTimeout(() => ($("notice").textContent = ""), 2600);
}
function dialog(title, body) {
  $("modal").innerHTML =
    '<div class="ll-stack"><div class="ll-between"><h2 id="dialog-title">' +
    title +
    '</h2><button aria-label="Tutup dialog" class="ll-btn icon" id="quit">' +
    icon("close") +
    "</button></div>" +
    body +
    "</div>";
  $("quit").onclick = () => $("modal").close();
  $("modal").showModal();
}
function go() {
  clearTimeout(timer);
  $("notice").textContent = "";
  const [key, i, t, show] =
    routes.find((r) => r[0] === location.hash.slice(1)) || routes[0];
  if (chartResize) chartResize.disconnect();
  if ($("modal").open) $("modal").close();
  all("#nav a").forEach((a) =>
    a.hash === "#" + key
      ? a.setAttribute("aria-current", "page")
      : a.removeAttribute("aria-current"),
  );
  $("heading").innerHTML =
    '<span class="crumb ll-muted">Sistem desain</span>' + icon("next") + t;
  document.title = t + " · LoRaLab UI";
  active = key;
  show();
  window.scrollTo(0, 0);
  $("content").focus({ preventScroll: true });
}
function listenSeg(root, fn) {
  root.querySelectorAll(".ll-seg button").forEach(
    (b) =>
      (b.onclick = () => {
        b.parentNode
          .querySelectorAll("button")
          .forEach((x) => x.setAttribute("aria-pressed", x === b));
        fn(b.textContent);
      }),
  );
}
// Satu sumber data deterministik untuk kartu, grafik, tabel, rincian dan CSV.
const times = [3, 5, 4, 7, 5, 4, 6, 4, 5, 7, 6, 4].flatMap((count, k) =>
  Array.from(
    { length: count },
    (_, j) => k * 10 + Math.round((j * (k === 11 ? 8 : 9)) / count),
  ),
);
times[59] = 118;
const samples = Array.from({ length: 60 }, (_, n) => {
  const key = (n * 17 + 7) % 60,
    minutes = 15 * 60 + times[n];
  const sf = [7, 8, 9, 10, 11, 12].find(
    (x, j) => key < [24, 38, 48, 54, 58, 60][j],
  );
  const r =
    -78 +
    Math.round(
      5 * Math.sin(n * 0.49) +
        3 * Math.cos(0.9 * n) +
        3 * Math.sin(n * 0.17) +
        ((n * 31) % 7) -
        3,
    ) -
    (n === 24 || n === 43 ? 6 : 0);
  return {
    n: n + 1,
    t: Math.floor(minutes / 60) + "." + String(minutes % 60).padStart(2, "0"),
    sf,
    r,
    s: Math.round((9 + (r + 78) * 0.28 + 2 * Math.cos(n * 0.4)) * 10) / 10,
    crc: ![10, 24, 43].includes(n),
    freq: [922.2, 922.4, 922.6, 922.8][n % 4],
    size: [20, 16, 36][n % 3],
  };
});
const filtered = () =>
  samples.filter((row) => sf === "Semua SF" || sf === "SF" + row.sf);
const mean = (arr) => arr.reduce((a, b) => a + b, 0) / arr.length;
function spark(nums, tone, bar) {
  let min = bar ? 0 : Math.min(...nums),
    max = tone === "info" ? 100 : Math.max(...nums),
    s = nums.map((n, i) => [
      2 + (76 * i) / Math.max(1, nums.length - 1),
      26 - (21 * (n - min)) / (max - min || 1),
    ]);
  let content = bar
    ? s
        .map(
          ([x, y], j) =>
            `<rect x="${x - 1.5}" y="${y - 2}" width="4" height="${nums[j] === 0 ? 0 : 30 - y}" rx="1.5" fill="currentColor"/>`,
        )
        .join("")
    : `<polyline points="${s.map((p) => p.join(",")).join(" ")}" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/><circle cx="${s.at(-1)[0]}" cy="${s.at(-1)[1]}" r="2" fill="currentColor"/>`;
  return `<svg aria-hidden="true" viewBox="-2 0 85 32" class="spark" style="color:var(--ll-${tone})">${content}</svg>`;
}
function monitor() {
  $("content").innerHTML =
    lead(
      "Monitor radio",
      "Dragino LG308　·　AS923　·　28 Des 2026",
      select("sf", "Filter spreading factor", [
        "Semua SF",
        "SF7",
        "SF8",
        "SF9",
        "SF10",
        "SF11",
        "SF12",
      ]) + btn("csv", "Ekspor CSV", "download", "primary"),
    ) +
    `<div id="summary"></div>
 <section class="figs">
 <article class="ll-card" id="trend">
 <div class="headline"><h2>Kualitas sinyal</h2>${seg("Metrik sinyal", ["RSSI", "SNR"], mode)}</div>
 <p id="unit"></p>
 <div id="trace"></div></article>
 <article class="ll-card">
 <div class="headline"><h2>Distribusi SF</h2><small>Jumlah paket</small></div>
 <div id="piezone" class="piezone"></div></article>
 </section>
 <section class="ll-card packets">
 <div class="headline"><h2>Penerimaan terbaru</h2><small id="total"></small></div>
 <div id="table"></div></section>
 <p id="footer">Data simulasi · Waktu dalam WIB · Satu baris mewakili satu penerimaan radio. CRC valid tidak menjamin MIC LoRaWAN sudah diperiksa.</p>`;
  $("sf").value = sf;
  $("sf").onchange = (e) => {
    sf = e.target.value;
    page = 0;
    overview();
    notify(filtered().length + " penerimaan sesuai filter");
  };
  $("csv").onclick = () => csv(filtered());
  listenSeg($("trend"), (m) => {
    mode = m;
    draw();
  });
  overview();
  chartResize = new ResizeObserver(draw);
  chartResize.observe($("trace"));
}
function overview() {
  let a = filtered(),
    pass = a.filter((x) => x.crc).length;
  let batches = Array.from({ length: 12 }, (_, i) =>
    a.filter((x) => Math.floor(times[x.n - 1] / 10) === i),
  );
  $("summary").innerHTML = [
    [
      "Penerimaan",
      "layers",
      "good",
      a.length,
      "paket",
      batches.map((b) => b.length),
      true,
    ],
    [
      "CRC valid",
      "shield",
      "info",
      fmt((100 * pass) / a.length, 1),
      "%",
      batches.map((b) =>
        b.length ? (100 * b.filter((x) => x.crc).length) / b.length : 0,
      ),
      true,
    ],
    [
      "Rerata RSSI",
      "signal",
      "violet",
      fmt(mean(a.map((x) => x.r)), 1),
      "dBm",
      a.slice(-16).map((x) => x.r),
    ],
    [
      "Rerata SNR",
      "pulse",
      "warn",
      fmt(mean(a.map((x) => x.s)), 1),
      "dB",
      a.slice(-16).map((x) => x.s),
    ],
  ]
    .map(
      ([title, i, t, n, u, vals, b]) =>
        `<article class="ll-card"><div class="metric"><span class="mark ${t}">${icon(i)}</span>${title}</div><div class="reading"><b>${n} <small>${u}</small></b>${spark(vals, t, b)}</div></article>`,
    )
    .join("");
  let prev = 0,
    parts = "",
    keys = "";
  for (let k = 7; k <= 12; k++) {
    let n = a.filter((x) => x.sf === k).length,
      pct = (100 * n) / a.length;
    if (n)
      parts += `<circle cx="60" cy="60" r="50" pathLength="100" stroke="var(--ll-sf${k})" stroke-width="16" fill="none" stroke-dasharray="${pct === 100 ? 100 : pct - 0.6} 100" stroke-dashoffset="${-prev}"/>`;
    keys += `<div><b><i class="dot" style="background:var(--ll-sf${k})"></i>SF${k}</b><span class="ll-num">${n}</span><span style="min-width:49px;text-align:right">${fmt(pct, 1)}%</span></div>`;
    prev += pct;
  }
  $("piezone").innerHTML =
    `<div class="pie"><svg viewBox="0 0 120 120" aria-hidden="true">${parts}</svg><div><b>${a.length}</b><small>paket</small></div></div><div class="key">${keys}</div>`;
  draw();
  table();
}
function draw() {
  const plot = $("trace");
  if (!plot || active !== "monitor") return;
  const w = plot.clientWidth,
    h = plot.clientHeight;
  if (w < 145 || h < 110) return;
  const a = filtered(),
    rssi = mode === "RSSI",
    u = rssi ? "dBm" : "dB",
    min = rssi ? -100 : 0,
    max = rssi ? -60 : 20;
  const left = 38,
    right = w - 17,
    bottom = h - 25,
    top = 9,
    x = (t) => left + ((right - left) * t) / 118,
    y = (v) => top + ((bottom - top) * (max - v)) / (max - min);
  const points = a.map((s) => [x(times[s.n - 1]), y(rssi ? s.r : s.s)]),
    path = "M" + points.map((p) => p.join(" ")).join(" L");
  let axes = "",
    tone = rssi ? "var(--ll-sf7)" : "var(--ll-sf8)";
  for (let i = 0; i <= 4; i++) {
    let v = min + (i * (max - min)) / 4;
    axes += `<path d="M${left} ${y(v)}H${right}" stroke="var(--ll-border)" stroke-dasharray="3 4"/><text x="${left - 9}" y="${y(v) + 4}" text-anchor="end">${fmt(v)}</text>`;
  }
  for (const n of w > 480
    ? [0, 20, 40, 60, 80, 100, 118]
    : [0, 30, 60, 90, 118])
    axes += `<text x="${x(n)}" y="${h - 3}" text-anchor="middle">${15 + Math.floor(n / 60) + "." + String(n % 60).padStart(2, "0")}</text>`;
  $("unit").textContent =
    mode + " (" + u + ")  ·  15.00–16.58 WIB  ·  N = " + a.length;
  plot.innerHTML = `<svg viewBox="0 0 ${w} ${h}" role="img" aria-label="Grafik ${mode} dalam ${u}, nilai lengkap tersedia di tabel" style="font:11px var(--ll-mono);fill:var(--ll-muted)"><defs><linearGradient id="fade" x1="0" y1="0" x2="0" y2="1"><stop stop-color="${tone}" stop-opacity=".23"/><stop offset="1" stop-color="${tone}" stop-opacity="0"/></linearGradient></defs>${axes}
 <path d="${path} V${bottom} H${points[0][0]}Z" fill="url(#fade)"/>
 <path d="${path}" stroke="${tone}" stroke-width="2.4" fill="none" stroke-linejoin="round"/>
 ${points.map(([cx, cy], j) => (j === points.length - 1 || points.length < 20 ? `<circle cx="${cx}" cy="${cy}" r="4" fill="${tone}" stroke="var(--ll-surface)" stroke-width="1.6"/>` : "")).join("")}
 <g id="pin" visibility="hidden"><path d="M0 ${top} V${bottom}" stroke="var(--ll-muted)" stroke-dasharray="4 4"/><circle r="5" cy="0" fill="${tone}" stroke="var(--ll-surface)" stroke-width="2"/></g></svg><div id="tip"></div>`;
  plot.onpointermove = (e) => {
    let off = e.clientX - plot.getBoundingClientRect().left,
      j = points.reduce(
        (best, p, i) =>
          Math.abs(p[0] - off) < Math.abs(points[best][0] - off) ? i : best,
        0,
      );
    let [cx, cy] = points[j],
      d = a[j],
      pin = $("pin"),
      tip = $("tip");
    pin.setAttribute("visibility", "visible");
    pin.setAttribute("transform", "translate(" + cx + " 0)");
    pin.lastChild.setAttribute("cy", cy);
    tip.textContent = d.t + "  ·  " + (rssi ? fmt(d.r) : fmt(d.s, 1)) + " " + u;
    tip.style.left = Math.max(0, Math.min(w - tip.offsetWidth, cx - 55)) + "px";
    tip.style.top = (cy < 42 ? cy + 10 : cy - 40) + "px";
  };
  plot.onpointerleave = () => {
    $("pin").setAttribute("visibility", "hidden");
    $("tip").textContent = "";
  };
}
function table() {
  const a = filtered().reverse(),
    sub = a.slice(page * 6, page * 6 + 6);
  $("total").textContent = fmt(a.length) + " paket  ·  Terbaru dahulu";
  $("table").innerHTML =
    `<div class="ll-scroll" tabindex="0" role="region" aria-label="Penerimaan radio, geser untuk melihat semua kolom"><table class="ll-table"><caption class="ll-sr">Penerimaan radio simulasi</caption><thead><tr><th>Waktu (WIB)</th><th>Gateway</th><th class="end">MHz</th><th>Data rate</th><th class="end">RSSI (dBm)</th><th class="end">SNR (dB)</th><th>CRC</th><th>Rincian</th></tr></thead>
 <tbody>${sub.map((s) => `<tr><td class="ll-num">${s.t}.00</td><td>LG308-01</td><td class="end">${fmt(s.freq, 1)}</td><td><span class="ll-num"><i class="dot" style="background:var(--ll-sf${s.sf})"></i>SF${s.sf}BW125</span></td><td class="end">${fmt(s.r)}</td><td class="end">${fmt(s.s, 1)}</td><td>${s.crc ? pill("good", "OK", "check") : pill("bad", "Gagal", "close")}</td><td><button class="ll-link" aria-label="Detail paket ${s.n}" data-row="${s.n}">Detail ${icon("next")}</button></td></tr>`).join("")}</tbody></table></div>
 <div class="ll-between pager"><small>${page * 6 + 1}–${page * 6 + sub.length} dari ${a.length} paket</small><div class="ll-row">${btn("prev", "Sebelumnya")}${btn("next", "Berikutnya")}</div></div>`;
  $("prev").disabled = !page;
  $("next").disabled = page * 6 + 6 >= a.length;
  for (const id of ["prev", "next"])
    $(id).onclick = () => {
      page += id === "next" ? 1 : -1;
      table();
      $(id).disabled
        ? $(id === "next" ? "prev" : "next").focus()
        : $(id).focus();
    };
  all("[data-row]").forEach(
    (b) =>
      (b.onclick = () => {
        const s = samples[+b.dataset.row - 1];
        dialog(
          "Detail paket #" + s.n,
          pill("warn", "Data simulasi", "flask") +
            kv([
              ["Gateway EUI", "0000000000000001"],
              ["Waktu", s.t + ".00 WIB"],
              ["Frekuensi", fmt(s.freq, 1) + " MHz"],
              ["Data rate", "SF" + s.sf + "BW125"],
              ["RSSI", fmt(s.r) + " dBm"],
              ["SNR", fmt(s.s, 1) + " dB"],
              ["Ukuran", s.size + " byte"],
              ["CRC radio", s.crc ? "OK" : "Gagal"],
              ["MIC LoRaWAN", "Belum diperiksa"],
            ]),
        );
      }),
  );
}
function csv(rows) {
  const lines = [
    "source,id,received_at_utc,gateway_eui,frequency_hz,sf,bw_khz,rssi_dbm,snr_db,crc,size_bytes",
    ...rows
      .slice()
      .reverse()
      .map((s) =>
        [
          "simulator",
          s.n,
          new Date(Date.UTC(2026, 11, 28, 8, times[s.n - 1])).toISOString(),
          "0000000000000001",
          Math.round(s.freq * 1e6),
          s.sf,
          125,
          s.r,
          s.s,
          s.crc ? 1 : -1,
          s.size,
        ].join(","),
      ),
  ];
  let link = document.createElement("a");
  link.href = URL.createObjectURL(
    new Blob([lines.join("\r\n")], { type: "text/csv;charset=utf-8" }),
  );
  link.download = "LoRaLab-simulasi-" + rows.length + ".csv";
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 2000);
  notify(rows.length + " baris simulasi diekspor");
}
function research() {
  $("content").innerHTML =
    lead(
      "Eksperimen",
      "Contoh interaksi v0.7. Perubahan hanya berlaku di halaman ini.",
      pill("warn", "Mode latihan", "flask"),
    ) +
    `<div class="grid2"><article class="ll-card ll-stack"><h2>Rancangan uji</h2>
 <form class="ll-stack" id="run"><label class="ll-label">Profil algoritma${select("alg", "Profil algoritma", ["ASCON-128", "AES-128-GCM", "SPECK-128/128"])}</label>
 <div class="fields">
 <label class="ll-label">SF target${select("target", "SF target", ["SF7", "SF8", "SF9", "SF10", "SF11", "SF12"])}</label>
 <label class="ll-label">Jarak${select("dist", "Jarak", ["10 m", "20 m", "30 m", "40 m", "50 m"])}</label>
 <label class="ll-label">Kondisi${select("cond", "Kondisi", ["LOS", "NLOS"])}</label>
 <label class="ll-label">Target paket<input class="ll-field" type="number" min="1" max="10000" required value="30" id="amount"></label></div>
 <div class="ll-alert info">${icon("info")}<span>Konfigurasi ini tidak mengubah radio ESP32. SF aktual hanya bisa dilihat dari paket yang diterima.</span></div></form></article>
 <article class="ll-card ll-stack"><div class="ll-between"><h2>Sesi simulasi</h2><div id="stage" role="status"></div></div>
 <div id="snapshot"></div><div class="ll-row" id="actions"></div>
 <p class="ll-caption">Contoh transisi status tanpa pengiriman radio atau pengukuran waktu nyata.</p></article></div>
 <div class="ll-card ll-stack"><h2>Validasi sampel</h2><p class="ll-muted">Setiap penolakan harus punya alasan. SF yang tidak tersedia tetap ditampilkan sebagai tanda pisah.</p>
 <div class="ll-scroll" tabindex="0"><table class="ll-table"><thead><tr><th>Sampel</th><th>SF target</th><th>SF aktual</th><th>Keputusan</th></tr></thead><tbody id="candidates"></tbody></table></div></div>`;
  function snapshot() {
    const sf = $("target").value,
      other = sf === "SF8" ? "SF9" : "SF8";
    $("snapshot").innerHTML = kv([
      ["Profil", $("alg").value],
      ["Kondisi", sf + " · " + $("dist").value + " · " + $("cond").value],
      [
        "Target",
        $("amount").validity.valid
          ? $("amount").value + " paket"
          : "Tidak valid",
      ],
      ["Pemanasan", "100 putaran"],
      ["Iterasi", "100 / paket"],
      ["Interval target", "120 detik"],
    ]);
    $("candidates").innerHTML = [
      [sf, pill("good", "Diterima", "check")],
      [other, pill("bad", "SF berbeda", "close")],
      ["—", pill("warn", "SF tidak tersedia", "alert")],
    ]
      .map(
        ([x, y], i) =>
          `<tr><td>Contoh ${i + 1}</td><td>${sf}</td><td>${x}</td><td>${y}</td></tr>`,
      )
      .join("");
  }
  function transition(state) {
    $("stage").innerHTML = pill(
      ["", "good", "warn", "info"][state],
      ["Draf", "Berjalan", "Dijeda", "Dihentikan"][state],
    );
    all("#run input,#run select").forEach((el) => (el.disabled = !!state));
    $("actions").innerHTML =
      btn(
        "action",
        ["Mulai simulasi", "Jeda", "Lanjutkan", "Draf baru"][state],
        state === 1 ? "pause" : "play",
        "primary",
      ) +
      (state === 1 || state === 2 ? btn("stop", "Hentikan", "", "danger") : "");
    $("action").onclick = () => {
      if ($("run").reportValidity()) {
        transition([1, 2, 1, 0][state]);
        $("action").focus();
      }
    };
    if ($("stop"))
      $("stop").onclick = () => {
        dialog(
          "Hentikan simulasi?",
          '<p>Sesi latihan akan berakhir. Nilai konfigurasi tetap terlihat.</p><div class="ll-row">' +
            btn("cancel", "Batal") +
            btn("confirm", "Hentikan sesi", "", "danger") +
            "</div>",
        );
        $("cancel").onclick = () => $("modal").close();
        $("confirm").onclick = () => {
          $("modal").close();
          transition(3);
          $("action").focus();
        };
      };
  }
  $("run").oninput = snapshot;
  $("run").onsubmit = (e) => {
    e.preventDefault();
    $("action").click();
  };
  snapshot();
  transition(0);
}
function foundations() {
  const names = [
    "accent",
    "ink",
    "muted",
    "bg",
    "surface",
    "border",
    "good",
    "info",
    "warn",
    "bad",
    "violet",
    "focus",
    "sf7",
    "sf8",
    "sf9",
    "sf10",
    "sf11",
    "sf12",
  ];
  $("content").innerHTML =
    lead(
      "Warna & tipografi",
      "Pilih warna untuk menyalin nama variabel CSS. Gunakan tombol tema untuk membandingkan kedua mode.",
    ) +
    `<article class="ll-card ll-stack"><h2>Warna semantik</h2><div class="swatches">${names
      .map((name) => {
        let k = "--ll-" + name,
          c = getComputedStyle(document.documentElement)
            .getPropertyValue(k)
            .trim();
        return `<button data-token="${k}"><i style="background:var(${k})"></i><code>${k}</code><small>${c.toUpperCase()}</small></button>`;
      })
      .join("")}</div></article>
 <div class="grid2"><article class="ll-card ll-stack"><h2>Tipografi</h2><div>${[
   ["Judul layar · 30/800", "Monitor radio", "display"],
   ["Judul panel · 17/800", "Penerimaan terbaru", "title"],
   ["Isi · 14/550", "Sinyal dari gateway terakhir.", "body"],
   ["Data · 13/500", "SF7BW125  −71 dBm  9,5 dB", "sm"],
 ]
   .map(
     ([x, y, z], j) =>
       `<div class="specimen"><small>${x}</small><span class="${j === 3 ? "ll-num" : ""}" style="font-size:var(--ll-${z});font-weight:${[800, 800, 550, 500][j]}">${y}</span></div>`,
   )
   .join(
     "",
   )}</div><small>Manrope untuk antarmuka, JetBrains Mono untuk data yang perlu dibandingkan.</small></article>
 <article class="ll-card ll-stack"><h2>Skala jarak</h2>${[1, 2, 3, 4, 5, 6, 8, 10].map((n) => `<div class="ll-row"><code>--ll-${n}</code><div style="height:12px;background:var(--ll-accent);width:var(--ll-${n});border-radius:2px"></div><small>${n * 4} px</small></div>`).join("")}<p class="ll-muted">Jarak kecil untuk elemen terkait. Gunakan 16–24 px untuk memisahkan kelompok.</p></article></div>
 <article class="ll-card ll-stack"><h2>Ikon garis</h2><div class="design-icons">${all(
   "#sprite symbol",
 )
   .map((x) => `<span>${icon(x.id.slice(3))}${x.id.slice(3)}</span>`)
   .join("")}</div></article>`;
  all("[data-token]").forEach(
    (b) =>
      (b.onclick = async () => {
        const val = "var(" + b.dataset.token + ")";
        try {
          await navigator.clipboard.writeText(val);
          notify(val + " disalin");
        } catch {
          dialog(
            "Salin variabel warna",
            '<input aria-label="Variabel warna" class="ll-field" id="token" readonly value="' +
              val +
              '">',
          );
          $("token").select();
        }
      }),
  );
}
function components() {
  $("content").innerHTML =
    lead(
      "Komponen",
      "Coba setiap kontrol dengan mouse, sentuhan, atau tombol Tab.",
    ) +
    `<div class="grid2"><div class="ll-stack">
 <article class="ll-card ll-stack"><h2>Tindakan</h2><div class="ll-row">${btn("ex", "Ekspor CSV", "download", "primary")}${btn("view", "Lihat detail")}${btn("reset", "Atur ulang", "", "ghost")}</div><div class="ll-row">${btn("archive", "Arsipkan", "", "danger")}<button class="ll-btn" disabled>Belum tersedia</button></div><small>Gunakan satu tindakan utama untuk tiap keputusan. Tombol arsip meminta konfirmasi.</small></article>
 <article class="ll-card ll-stack"><h2>Pilihan metrik</h2><div class="ll-between" id="choice">${seg("Contoh metrik", ["RSSI", "SNR"])}<span id="example" class="ll-num">−71 dBm</span></div><div class="ll-row">${pill("good", "Online", "check")}${pill("warn", "Tertunda", "pause")}${pill("bad", "Gagal", "close")}${pill("warn", "Simulasi", "flask")}</div></article>
 <article class="ll-card ll-stack"><h2>Notifikasi</h2><div class="ll-alert warn">${icon("alert")}<span>Data belum tersimpan. Periksa ruang disk sebelum melanjutkan pengujian.</span></div>${btn("toast", "Coba notifikasi")}</article></div>
 <article class="ll-card ll-stack"><div class="ll-between"><h2>Formulir gateway</h2><span id="form-state"></span></div>
 <form id="form" class="ll-stack" novalidate><label class="ll-label">Nama gateway<input value="LG308-01" class="ll-field" aria-describedby="err" id="name" required maxlength="48"></label>
 <label class="ll-label">Gateway EUI<input id="eui" autocomplete="off" aria-describedby="eui-help err" spellcheck="false" class="ll-field ll-num" required value="0000000000000001"><small id="eui-help">Gunakan 16 digit heksadesimal. Pertahankan nol awal.</small></label>
 <div class="ll-error" id="err" role="alert" hidden></div>
 <label class="ll-row"><input type="checkbox" id="listed" checked>Tampilkan dalam daftar</label>
 <div class="ll-row"><button class="ll-btn primary">Simpan contoh</button><button class="ll-btn" type="reset">Pulihkan</button></div></form>
 <div id="form-feedback" role="status" class="ll-alert info">Hanya untuk demonstrasi. Tidak ada perubahan pada gateway fisik.</div></article></div>`;
  let form = $("form");
  function clear() {
    $("err").hidden = true;
    for (let k of ["eui", "name"]) $(k).removeAttribute("aria-invalid");
    $("form-state").innerHTML = "";
    $("form-feedback").textContent = "Perubahan hanya berlaku di halaman ini.";
  }
  form.onreset = clear;
  form.oninput = clear;
  form.onsubmit = (e) => {
    e.preventDefault();
    clear();
    let invalid = !$("name").value.trim()
      ? "name"
      : !/^[0-9a-f]{16}$/i.test($("eui").value)
        ? "eui"
        : "";
    if (invalid) {
      $(invalid).setAttribute("aria-invalid", true);
      $(invalid).focus();
      $("err").textContent =
        invalid === "name"
          ? "Isi nama gateway."
          : "EUI harus berisi 16 karakter dari 0–9 atau A–F.";
      $("err").hidden = false;
      return;
    }
    $("eui").value = $("eui").value.toLowerCase();
    $("form-state").innerHTML = pill("good", "Tersimpan", "check");
    $("form-feedback").textContent =
      $("name").value +
      ($("listed").checked ? " ditampilkan" : " disembunyikan") +
      " dalam contoh.";
  };
  $("ex").onclick = () => csv(samples);
  $("view").onclick = () =>
    dialog(
      "Contoh gateway",
      kv([
        ["Model", "Dragino LG308"],
        ["Region", "AS923"],
        ["Sumber", "Simulasi"],
      ]),
    );
  $("reset").onclick = () => form.reset();
  $("toast").onclick = () => notify("Contoh perubahan berhasil disimpan.");
  $("archive").onclick = () => {
    dialog(
      "Arsipkan contoh ini?",
      '<p>Riwayat tetap tersedia setelah gateway disembunyikan.</p><div class="ll-row">' +
        btn("cancel", "Batal") +
        btn("ok", "Arsipkan", "", "danger") +
        "</div>",
    );
    $("cancel").onclick = () => $("modal").close();
    $("ok").onclick = () => {
      $("modal").close();
      clear();
      $("listed").checked = false;
      $("form-state").innerHTML = pill("", "Diarsipkan");
      notify("Contoh diarsipkan. Pilih Pulihkan untuk membatalkan.");
    };
  };
  listenSeg(
    $("choice"),
    (v) => ($("example").textContent = v === "RSSI" ? "−71 dBm" : "9,5 dB"),
  );
}
function states() {
  const scenarios = [
    [
      "Belum ada data",
      "radio",
      "Belum ada penerimaan",
      "Tunggu kiriman pertama atau jalankan simulator lokal.",
      "Lihat simulasi",
      "info",
    ],
    [
      "Memuat",
      "pulse",
      "Membaca riwayat…",
      "Nilai sebelumnya tetap terlihat sampai respons baru diterima.",
      "Tampilkan hasil",
      "info",
    ],
    [
      "Koneksi putus",
      "offline",
      "Dashboard terputus",
      "Data terakhir pukul 16.58 WIB masih tersimpan di layar. Periksa proses server sebelum mencoba lagi.",
      "Coba lagi",
      "bad",
    ],
    [
      "Gateway offline",
      "alert",
      "LG308-01 tidak aktif",
      "Server terhubung. Gateway terakhir terdeteksi 2 menit lalu. Periksa daya dan jaringan gateway.",
      "Simulasikan kontak",
      "warn",
    ],
    [
      "Penyimpanan gagal",
      "alert",
      "Sebagian data belum tersimpan",
      "Tiga penerimaan masih mengantre. Periksa ruang disk sebelum mengekspor laporan.",
      "Ulangi penyimpanan",
      "bad",
    ],
    [
      "Hasil kosong",
      "filter",
      "Tidak ada paket yang cocok",
      "Penerimaan tersedia untuk SF lain di rentang waktu ini.",
      "Hapus filter",
      "warn",
    ],
    [
      "Normal",
      "check",
      "Server dan gateway terhubung",
      "Simulasi menampilkan 60 penerimaan. Seluruh data contoh tersedia.",
      "Buka monitor",
      "good",
    ],
  ];
  $("content").innerHTML =
    lead(
      "Status & kondisi",
      "Bedakan koneksi dashboard, kontak gateway, dan kesehatan penyimpanan.",
    ) +
    `<article class="ll-card"><div class="ll-between"><h2>Uji kondisi layar</h2>${select(
      "scenario",
      "Pilih kondisi",
      scenarios.map((x) => x[0]),
    )}</div><div class="state-demo" id="state" aria-live="polite"></div></article>
 <div class="grid2"><article class="ll-card ll-stack"><h2>Lapisan radio</h2>${kv(
   [
     ["CRC radio", "OK"],
     ["Parser MAC", "Terbaca"],
     ["MIC LoRaWAN", "Belum diperiksa"],
     ["Autentikasi aplikasi", "Belum diperiksa"],
   ],
 )}</article><article class="ll-card ll-stack"><h2>Status keputusan</h2>${["Sampel diterima", "SF tidak tersedia", "Profil tidak sesuai", "Belum dinilai"].map((x, i) => `<div class="ll-between">${x}${pill(["good", "warn", "bad", ""][i], ["Diterima", "Tertunda", "Ditolak", "Belum dinilai"][i], ["check", "pause", "close", "info"][i])}</div>`).join("")}</article></div>`;
  function render() {
    let n = $("scenario").selectedIndex,
      [, i, h, p, action, c] = scenarios[n];
    $("state").innerHTML =
      `<span class="mark ${c}">${icon(i)}</span><h2>${h}</h2><p>${p}</p>${btn("again", action, "", "primary")}`;
    $("again").onclick = () => {
      if (n === 6 || n === 0) location.hash = "monitor";
      else {
        $("scenario").selectedIndex = 6;
        render();
        $("again").focus();
      }
    };
  }
  $("scenario").selectedIndex = 2;
  $("scenario").onchange = render;
  render();
}
function dataRules() {
  $("content").innerHTML =
    lead(
      "Tabel & grafik",
      "Gunakan presisi yang sama pada seluruh tampilan. Simpan nilai mentah untuk perhitungan.",
      btn("showplot", "Buka grafik", "chart", "primary"),
    ) +
    `<article class="ll-card packets"><div class="headline"><h2>Format pengukuran</h2></div><div class="ll-scroll" tabindex="0"><table class="ll-table"><thead><tr><th>Besaran</th><th class="end">Tampilan</th><th>Aturan</th></tr></thead><tbody>${[
      ["RSSI", "−71 dBm", "Bilangan bertanda, sejajar kanan"],
      ["SNR", "9,5 dB", "Satu angka desimal untuk contoh ini"],
      ["Frekuensi", "922,8 MHz", "Simpan sebagai Hz"],
      ["Waktu dekripsi", "25,00 µs", "Rerata per paket, sertakan metode"],
      ["Heap minimum", "48.120 byte", "Nilai dari ESP32"],
      ["PDR", "—", "Kosong tanpa penyebut terverifikasi"],
      ["Gateway EUI", "0000000000000001", "Teks heksadesimal, 16 digit"],
    ]
      .map(
        ([x, y, z]) =>
          `<tr><td>${x}</td><td class="end">${y}</td><td>${z}</td></tr>`,
      )
      .join("")}</tbody></table></div></article>
 <div class="grid2"><article class="ll-card ll-stack"><h2>Indikator SF</h2>${[7, 8, 9, 10, 11, 12].map((k) => `<div class="ll-row"><span class="dot" style="background:var(--ll-sf${k})"></span>SF${k}<code>--ll-sf${k}</code></div>`).join("")}</article><article class="ll-card ll-stack"><h2>Aturan grafik</h2><p>Pasangkan warna dengan label. Bedakan seri dengan pola garis dan simbol cetak. Sediakan tabel angka yang dapat diakses tanpa penunjuk.</p><p>Jangan sambungkan garis melalui data yang hilang. Pisahkan sumbu RSSI dan SNR, gunakan unit yang sesuai dan tampilkan jumlah sampel.</p><div class="ll-alert info">${icon("info")}<span>100 iterasi pada satu paket tetap dihitung sebagai satu sampel paket.</span></div></article></div>`;
  $("showplot").onclick = () => (location.hash = "monitor");
}
function versions() {
  const list = [
    [
      "v0.1",
      "Monitor radio",
      "Tampilkan hitungan sesi, kontak terakhir dan 100 baris terbaru. Pisahkan terputusnya dashboard dari status gateway.",
      "V01-03 V01-04",
    ],
    [
      "v0.2",
      "Gateway dan riwayat",
      "Ringkasan memakai filter dan waktu yang sama untuk grafik, tabel dan CSV. Bedakan asal simulasi, arsip dan trafik eksternal. EUI tetap 16 karakter.",
      "V02-03 V02-04 V02-05 V02-06",
    ],
    [
      "v0.3",
      "Inspeksi frame",
      "Bagi detail menjadi Radio dan LoRaWAN. Tampilkan status parser, CRC dan MIC secara terpisah. Gunakan tanda pisah untuk nilai yang tidak tersedia.",
      "V03-04",
    ],
    [
      "v0.4",
      "Jaringan dan OTAA",
      "Tampilkan urutan join, tahap terakhir, waktu, status transmisi dan alasan kegagalan. Mode radio aktif memerlukan penanda permanen. Jangan tampilkan kunci.",
      "V04-03 V04-06",
    ],
    [
      "v0.5",
      "Perangkat dan sensor",
      "Gunakan grafik suhu dan RH dengan unit terpisah. Panel detail menghubungkan satu pembacaan ke versi decoder dan event asal.",
      "V05-04",
    ],
    [
      "v0.6",
      "Profil enkripsi",
      "Tampilkan versi algoritma, status autentikasi dan bagian payload. Tandai profil khusus lab. Jangan memberi label terautentikasi hanya dari CRC atau MIC jaringan.",
      "V06-01 V06-05",
    ],
    [
      "v0.7",
      "Eksperimen",
      "Kunci konfigurasi saat berjalan. Bedakan SF target dan aktual, alasan penolakan, jumlah paket serta jumlah iterasi. Dialog konfirmasi hanya untuk penghentian.",
      "V07-01 V07-02 V07-03 V07-06",
    ],
    [
      "v0.8",
      "Laporan",
      "Gunakan snapshot yang sama untuk semua format. Tampilkan N dan satuan per metrik. Sediakan tabel angka dan grafik cetak dengan simbol berbeda.",
      "V08-04 V08-05",
    ],
    [
      "v0.9",
      "Ketahanan",
      "Tunjukkan durasi aktual, sumber beban, tren sumber daya dan temuan pemblokir. Pisahkan hasil yang belum diuji dari hasil gagal.",
      "V09-04 V09-06",
    ],
    [
      "v1.0",
      "Operasi mandiri",
      "Berikan versi terpasang, status layanan, lokasi penyimpanan dan langkah pemulihan yang dapat diverifikasi. Jangan mengklaim siap sebelum bukti lengkap.",
      "V10-02 V10-04 V10-05",
    ],
  ];
  $("content").innerHTML =
    lead(
      "Panduan versi",
      "Pola visual untuk sepuluh tahap pengembangan. Setiap versi tetap mengikuti PRD dan bukti pengujiannya.",
    ) +
    list
      .map(
        ([v, t, txt, ids], n) =>
          `<details ${n === 1 ? "open" : ""}><summary><span>${v}</span>${t}</summary><p>${txt}</p><div class="ll-row">${ids
            .split(" ")
            .map((id) => pill("", id))
            .join("")}</div></details>`,
      )
      .join("");
}
window.addEventListener("hashchange", go);
go();
