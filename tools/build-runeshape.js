// Actualizeaza data/recipes.json + data/runes.json din PoE2DB (page Runeshape_Combinations).
// Rulare manuala: node tools/build-runeshape.js
// Preturile statice (value/valueCur) se iau din pagina PoE2DB ca fallback initial;
// dupa rulare, ruleaza `npm run update-prices` pentru snapshot-ul live poe.ninja.
// Metadatele runelor existente se pastreaza.
"use strict";
const fs = require("fs");
const path = require("path");
const https = require("https");

const OUT_DATA = path.join(__dirname, "..", "data");
const OUT_RUNES_DIR = path.join(OUT_DATA, "runes");
const PAGE_URL = "https://poe2db.tw/us/Runeshape_Combinations";
const UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";

function fetchText(url, redirects = 3) {
  return new Promise((resolve, reject) => {
    https.get(url, { headers: { "User-Agent": UA, "Accept-Language": "en-US,en;q=0.9" } }, (res) => {
      if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location && redirects > 0) {
        res.resume();
        return resolve(fetchText(new URL(res.headers.location, url).href, redirects - 1));
      }
      let data = "";
      res.setEncoding("utf8");
      res.on("data", (c) => (data += c));
      res.on("end", () => (res.statusCode === 200 ? resolve(data) : reject(new Error(url + ": HTTP " + res.statusCode))));
    }).on("error", reject);
  });
}
function fetchBuffer(url, redirects = 3) {
  return new Promise((resolve, reject) => {
    https.get(url, { headers: { "User-Agent": UA } }, (res) => {
      if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location && redirects > 0) {
        res.resume();
        return resolve(fetchBuffer(new URL(res.headers.location, url).href, redirects - 1));
      }
      const chunks = [];
      res.on("data", (c) => chunks.push(c));
      res.on("end", () => (res.statusCode === 200 ? resolve(Buffer.concat(chunks)) : reject(new Error(url + ": HTTP " + res.statusCode))));
    }).on("error", reject);
  });
}
const stripTags = (s) => String(s || "")
  .replace(/<span class="default small">[\s\S]*?<\/span>/g, "")
  .replace(/<[^>]+>/g, "")
  .replace(/&amp;/g, "&").replace(/&#39;|&apos;/g, "'").replace(/&quot;/g, '"').replace(/&lt;/g, "<").replace(/&gt;/g, ">")
  .replace(/\s+/g, " ").trim();

function sectionHtml(html, id, nextIds) {
  const at = html.indexOf('id="' + id + '"');
  if (at < 0) return "";
  let end = html.length;
  for (const n of nextIds) {
    const p = html.indexOf('id="' + n + '"', at + 5);
    if (p > at && p < end) end = p;
  }
  return html.slice(at, end);
}
// intoarce HTML-ul unui div care incepe la `start` (cu tot cu copii)
function divBlock(part, start) {
  const re = /<\/?div\b[^>]*>/g;
  re.lastIndex = start;
  let depth = 0, m;
  while ((m = re.exec(part))) {
    depth += m[0].startsWith("</") ? -1 : 1;
    if (depth === 0) return { html: part.slice(start, m.index + m[0].length), end: m.index + m[0].length };
  }
  return null;
}
function topBlockOf(part) {
  const start = part.indexOf('<div class="d-flex justify-content-between">');
  return start < 0 ? "" : (divBlock(part, start)?.html || "");
}
function directDivs(block) {
  const inner = block.replace(/^<div[^>]*>/, "").replace(/<\/div>$/, "");
  const out = [];
  let i = 0;
  while (i < inner.length) {
    const s = inner.indexOf("<div", i);
    if (s < 0) break;
    const b = divBlock(inner, s);
    if (!b) break;
    out.push(b.html);
    i = b.end;
  }
  return out;
}
function runePartOf(part) {
  const start = part.indexOf('<div class="d-flex justify-content-between">');
  if (start < 0) return "";
  const b = divBlock(part, start);
  return b ? part.slice(b.end) : "";
}
function parseCards(sec) {
  const out = [];
  for (const part of sec.split('<div class="d-flex border-top rounded">').slice(1)) {
    const lm = part.match(/<div class="d-flex justify-content-between"><div>([\s\S]*?)<\/div>/);
    if (!lm) continue;
    let reward = stripTags(lm[1]);
    let qty = 1;
    const suffix = reward.match(/^(.*?)\s+x(\d+)$/);
    if (suffix) { reward = suffix[1]; qty = Number(suffix[2]); }
    reward = reward.replace(/\s+Lv\d+(?:-\d+)?\+?$/, "").trim();
    const runes = [];
    for (const m of runePartOf(part).matchAll(/href="([^"]+)"/g)) {
      const href = m[1].split("/").pop();
      if (!/_Rune$/.test(href)) continue;
      runes.push(href.replace(/_/g, " "));
    }
    // pretul static afisat in capul cardului: "<valoare> <a href=\"Economy_<cur>\">"
    const topKids = directDivs(topBlockOf(part));
    const priceHtml = topKids[1] || "";
    const num = stripTags(priceHtml).match(/^([\d.]+)/);
    const cur = (priceHtml.match(/href="Economy_([^"]+)"/) || [])[1] || null;
    const value = num ? Number(num[1]) : null;
    out.push({ reward, qty, runes, value, valueCur: value != null ? cur : null });
  }
  return out;
}
const sig = (r) => r.reward + "|" + (r.qty || 1) + "|" + r.runes.slice().sort().join(",");
const slugify = (name) => name.replace(/\s*Rune$/i, "").trim().toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "");

(async () => {
  fs.mkdirSync(OUT_RUNES_DIR, { recursive: true });
  const html = process.env.POE2DB_RUNESHAPE_HTML
    ? fs.readFileSync(process.env.POE2DB_RUNESHAPE_HTML, "utf8")
    : await fetchText(PAGE_URL);
  console.log("PoE2DB HTML:", html.length, "chars");

  const ids = ["Alloys", "Currency", "Gems", "Runes", "Uniques", "MonsterRunes"];
  const all = parseCards(sectionHtml(html, "RuneshapeCombinations", ids));
  const catOf = new Map();
  for (const cat of ["Alloys", "Currency", "Gems", "Runes", "Uniques"]) {
    for (const r of parseCards(sectionHtml(html, cat, ids))) catOf.set(sig(r), cat);
  }
  console.log("recipes parsed:", all.length, "categorised:", all.filter(r => catOf.has(sig(r))).length);

  const oldRecipes = JSON.parse(fs.readFileSync(path.join(OUT_DATA, "recipes.json"), "utf8"));
  const oldBySig = new Map(oldRecipes.map(r => [sig(r), r]));
  const oldByReward = new Map(oldRecipes.map(r => [r.reward, r]));

  const recipesNew = all.map(r => {
    const old = oldBySig.get(sig(r)) || null;
    const prev = old || oldByReward.get(r.reward) || null;
    const reward = r.reward;
    const value = r.value != null ? r.value : (prev && prev.value != null ? prev.value : null);
    const valueCur = r.value != null ? r.valueCur : (prev && prev.valueCur ? prev.valueCur : null);
    return {
      reward,
      qty: r.qty || 1,
      category: catOf.get(sig(r)) || (old && old.category) || "Runes",
      slots: r.runes.length,
      runes: r.runes,
      icon: null,
      unlock: null,
      random: prev ? !!prev.random : /random/i.test(reward),
      value,
      valueCur,
      valueDiv: null,   // completat de tools/update-prices.js (sortare in All Combos)
    };
  });
  // pastreaza ordinea din fisierul vechi pentru retetele existente; cele noi la final
  const newBySig = new Map(recipesNew.map(r => [sig(r), r]));
  const ordered = [];
  for (const o of oldRecipes) {
    const k = sig(o);
    if (newBySig.has(k)) { ordered.push(newBySig.get(k)); newBySig.delete(k); }
  }
  for (const r of recipesNew) {
    const k = sig(r);
    if (newBySig.has(k)) { ordered.push(r); newBySig.delete(k); }
  }
  const recipes = ordered;

  // icon URL per rune from the runeshape page
  const iconByRune = new Map();
  for (const m of html.matchAll(/<a[^>]+href="([^"]+_Rune)"[^>]*>\s*<img[^>]+src="([^"]+)"/g)) {
    const name = m[1].split("/").pop().replace(/_/g, " ");
    if (!iconByRune.has(name)) iconByRune.set(name, m[2]);
  }

  const oldRunes = JSON.parse(fs.readFileSync(path.join(OUT_DATA, "runes.json"), "utf8"));
  const runeByName = new Map(oldRunes.map(r => [r.name, { ...r }]));
  const inputNames = new Set();
  for (const r of recipes) for (const n of r.runes) inputNames.add(n);
  const combosCount = new Map();
  for (const r of recipes) for (const n of new Set(r.runes)) combosCount.set(n, (combosCount.get(n) || 0) + 1);

  const newNames = [...inputNames].filter(n => !runeByName.has(n) && n !== "Bait Rune").sort();
  console.log("new runes to fetch:", newNames.length);
  for (const name of newNames) {
    const slug = slugify(name);
    let effects = [];
    try {
      const page = await fetchText("https://poe2db.tw/us/" + name.replace(/\s+/g, "_"));
      const text = stripTags(page.replace(/<script[\s\S]*?<\/script>/gi, " "));
      const m = text.match(/All Equipment:\s*([^]*?)(?:\s+Bonded:|Place into|$)/i);
      if (m && m[1].trim()) effects = [m[1].trim().slice(0, 140)];
    } catch (e) {
      console.log("  rune page failed:", name, e.message);
    }
    if (!effects.length) effects = ["Augment rune"];
    const isGreater = /^Greater /.test(name) || name === "Masterwork Rune";
    runeByName.set(name, {
      name,
      slug,
      sprite: "data/runes/rune-" + slug + ".webp",
      rare: isGreater,
      combos: 0,
      effects,
      datamined: [],
      danger: 3,
      propagate: "neutral",
      tier: isGreater ? "B" : "C",
    });
    const iconUrl = iconByRune.get(name);
    if (iconUrl) {
      try {
        const buf = await fetchBuffer(iconUrl);
        fs.writeFileSync(path.join(OUT_RUNES_DIR, "rune-" + slug + ".webp"), buf);
      } catch (e) {
        console.log("  icon failed:", name, e.message);
      }
    } else {
      console.log("  no icon url for:", name);
    }
  }

  for (const r of runeByName.values()) r.combos = combosCount.get(r.name) || 0;
  const runes = [...oldRunes.map(r => runeByName.get(r.name)).filter(Boolean), ...newNames.map(n => runeByName.get(n))];

  fs.writeFileSync(path.join(OUT_DATA, "recipes.json"), JSON.stringify(recipes, null, 1) + "\n", "utf8");
  fs.writeFileSync(path.join(OUT_DATA, "runes.json"), JSON.stringify(runes, null, 2) + "\n", "utf8");
  const missingIcons = runes.filter(r => !fs.existsSync(path.join(OUT_DATA, "..", r.sprite))).map(r => r.name);
  console.log("wrote recipes:", recipes.length, "runes:", runes.length, "missing icons:", missingIcons.length, missingIcons.slice(0, 10));
})().catch((e) => { console.error(e); process.exit(1); });
