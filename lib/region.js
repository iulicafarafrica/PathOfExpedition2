// Detectarea automata a regiunii panoului Runeshape din liniile OCR full-screen
// + verificarea lipsei de randuri (gap-uri) din coordonatele Y. Functii pure,
// testate fara Electron (vezi test/run.js + test/fixtures/ocr-cases.json).
"use strict";

const { PANEL_ANCHOR, parseRow, normalizeName } = require("../rows");

function lineBox(l) {
  const x = Number(l && l.x) || 0;
  const y = Number(l && l.y) || 0;
  const rawX2 = l && l.x2;
  const rawY2 = l && l.y2;
  const x2 = rawX2 != null && Number.isFinite(Number(rawX2)) ? Number(rawX2) : x;
  const y2 = rawY2 != null && Number.isFinite(Number(rawY2)) ? Number(rawY2) : y;
  return { x, y, x2: Math.max(x, x2), y2: Math.max(y, y2) };
}

// lines: [{ text, x, y, x2, y2 }] in pixeli fizici ai ecranului capturat
// opts: {
//   display: { x, y, width, height }   // bounds DIP (Electron screen)
//   scale:   numar (px fizici / DIP)   // de ex. 1, 1.25, 1.5, 2 (4K 100%)
//   known:   Set de nume normalizate ale recompenselor cunoscute (recipes.json)
//   translate: optional (name) => name  // localizat -> englezesc
//   maxPanelDip: optional (default 900)
// }
// Panoul Runeshape e ancorat in stanga ecranului; textele recompenselor sunt
// aliniate in dreapta. De aceea regiunea porneste de la marginea stanga a
// display-ului pana la dreapta ultimului text + padding, si de la titlu pana
// sub ultimul rand. Asa prinde tot panoul (inclusiv iconitele de rune).
function detectRegionFromLines(lines, opts) {
  const o = opts || {};
  const disp = o.display;
  if (!disp || !(Number(disp.width) > 0) || !(Number(disp.height) > 0)) return { ok: false, error: "noDisplay" };
  const k = Number(o.scale) > 0 ? Number(o.scale) : 1;
  const known = o.known;
  const translate = typeof o.translate === "function" ? o.translate : (s) => s;
  const maxPanelDip = Number(o.maxPanelDip) > 0 ? Number(o.maxPanelDip) : 900;
  const arr = (Array.isArray(lines) ? lines : []).filter((l) => l && l.text && String(l.text).trim());

  const title = arr
    .filter((l) => PANEL_ANCHOR.test(String(l.text)))
    .sort((a, b) => (Number(a.y) || 0) - (Number(b.y) || 0))[0];
  if (!title) return { ok: false, error: "noAnchor" };
  const tb = lineBox(title);
  const maxBelow = tb.y + maxPanelDip * k;

  const rows = [];
  for (const l of arr) {
    const b = lineBox(l);
    if (b.y <= tb.y) continue;
    if (b.y > maxBelow) continue;
    const r = parseRow(l.text);
    if (!r) continue;
    const en = normalizeName(translate(r.name));
    const isKnown = r.explicit || (known && typeof known.has === "function" && known.has(en));
    if (isKnown) rows.push({ ...b, name: r.name, raw: l.text });
  }
  if (!rows.length) return { ok: false, error: "noRows" };
  rows.sort((a, b) => a.y - b.y);

  let xRight = tb.x2;
  let yBottom = tb.y2;
  for (const r of rows) {
    if (r.x2 > xRight) xRight = r.x2;
    if (r.y2 > yBottom) yBottom = r.y2;
  }
  const pad = 12 * k;
  const dispWpx = Number(disp.width) * k;
  const dispHpx = Number(disp.height) * k;
  const yTopPx = Math.max(0, tb.y - pad * 1.5);
  const yBotPx = Math.min(dispHpx, yBottom + pad);
  const xRightPx = Math.min(dispWpx, xRight + pad);
  const ry = yTopPx / k;
  const rw = Math.max(120, Math.min(Number(disp.width), xRightPx / k));
  const rh = Math.max(80, Math.min(Number(disp.height) - ry, (yBotPx - yTopPx) / k));
  return {
    ok: true,
    title: String(title.text),
    rows: rows.length,
    region: {
      x: Math.round(Number(disp.x) + 0),
      y: Math.round(Number(disp.y) + ry),
      width: Math.round(rw),
      height: Math.round(rh),
    },
  };
}

// Detecteaza un "gol" intre randurile consecutive (ex. OCR a sarit un rand la
// scroll). y sunt in pixeli fizici; scale = px fizici / DIP (ca pragurile sa
// functioneze identic la 1080p si 4K).
function findRowGaps(rows, scale) {
  const k = Number(scale) > 0 ? Number(scale) : 1;
  const ys = (Array.isArray(rows) ? rows : [])
    .map((r) => Number(r && r.y))
    .filter((n) => Number.isFinite(n))
    .sort((a, b) => a - b);
  if (ys.length < 3) return { warning: false, gaps: 0, median: 0 };
  const diffs = [];
  for (let i = 1; i < ys.length; i++) diffs.push(ys[i] - ys[i - 1]);
  const sorted = diffs.slice().sort((a, b) => a - b);
  const n = sorted.length;
  const median = n % 2 ? sorted[(n - 1) >> 1] : (sorted[n / 2 - 1] + sorted[n / 2]) / 2;
  if (!(median > 4 * k)) return { warning: false, gaps: 0, median };
  let bad = 0;
  for (const d of diffs) if (d > median * 1.6 + 2 * k) bad++;
  return { warning: bad > 0, gaps: bad, median };
}

module.exports = { detectRegionFromLines, findRowGaps, lineBox };
