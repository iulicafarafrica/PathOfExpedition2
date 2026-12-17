// Actualizeaza preturile statice (value/valueCur) din data/recipes.json cu un
// snapshot live de pe poe.ninja (aceeasi sursa si aceleasi categorii ca overlay-ul).
// Folosite ca fallback offline in Planner si afisate direct in tabul All Combos.
// Scrie si valueDiv (valoarea totala in Divine), folosit pentru sortarea din All Combos.
// Rulare manuala: node tools/update-prices.js [--league "Conquerors of Wraeclast"]
"use strict";
const fs = require("fs");
const path = require("path");
const libPrices = require("../lib/prices");
const libText = require("../lib/text");
const libLeagues = require("../lib/leagues");

const OUT_FILE = path.join(__dirname, "..", "data", "recipes.json");
const NINJA_BASE = "https://poe.ninja/poe2/api/economy";
const NINJA_TYPES = ["Currency", "Runes", "Expedition", "Verisium", "UncutGems"];
const UA = "PathOfExpedition/update-prices (desktop app; contact: local)";
const HEADERS = {
  "User-Agent": UA,
  "Accept": "application/json",
  "Referer": "https://poe.ninja/poe2/",
};

function argValue(flag) {
  const i = process.argv.indexOf(flag);
  return i >= 0 && process.argv[i + 1] ? process.argv[i + 1] : null;
}
function roundValue(v) {
  if (v >= 100) return Math.round(v);
  if (v >= 10) return Math.round(v * 10) / 10;
  if (v >= 1) return Math.round(v * 100) / 100;
  return Math.round(v * 1000) / 1000;
}
async function fetchJson(url) {
  const r = await fetch(url, { headers: HEADERS });
  if (!r.ok) throw new Error(url + ": HTTP " + r.status);
  return r.json();
}

(async () => {
  const league = argValue("--league") || libLeagues.DEFAULT_LEAGUE;
  console.log("poe.ninja league:", league);

  const rates = { exalted: null, chaos: null };
  const map = {};
  for (const type of NINJA_TYPES) {
    const url = `${NINJA_BASE}/exchange/current/overview?league=${encodeURIComponent(league)}&type=${encodeURIComponent(type)}`;
    const j = await fetchJson(url);
    const primary = (j && j.core && j.core.primary) || "divine";
    const r = (j && j.core && j.core.rates) || {};
    const divPerPrimary = primary === "divine" ? 1 : (r.divine || 0);
    const exPerPrimary = primary === "exalted" ? 1 : (r.exalted || 0);
    const chaosPerPrimary = r.chaos || 0;
    if (divPerPrimary > 0) {
      if (exPerPrimary && rates.exalted == null) rates.exalted = exPerPrimary / divPerPrimary;
      if (chaosPerPrimary && rates.chaos == null) rates.chaos = chaosPerPrimary / divPerPrimary;
    }
    const byId = {};
    (j.items || []).forEach((it) => { if (it.id) byId[it.id] = it; });
    let n = 0;
    for (const line of j.lines || []) {
      const it = byId[line.id];
      if (!it || !it.name) continue;
      const key = libText.matchKey(it.name);
      if (!key || map[key]) continue;
      // pret UNITAR in Divine (aceeasi normalizare ca fetchPrices din main.js)
      map[key] = { name: it.name, price: (line.primaryValue || 0) * (divPerPrimary || 1), category: it.category };
      n++;
    }
    console.log("  " + type + ":", n, "items (primary=" + primary + ")");
  }
  const itemCount = Object.keys(map).length;
  if (!itemCount) throw new Error("poe.ninja nu a returnat preturi pentru liga " + league);
  if (!rates.exalted) throw new Error("poe.ninja nu a returnat cursul exalted");

  const ctx = { map, keys: Object.keys(map), keysByLength: {}, exactOnly: true };
  for (const k of ctx.keys) (ctx.keysByLength[k.length] = ctx.keysByLength[k.length] || []).push(k);

  const recipes = JSON.parse(fs.readFileSync(OUT_FILE, "utf8"));
  let updated = 0, keptStatic = 0, noPrice = 0;
  for (const rec of recipes) {
    // doar potrivire exacta: numele recompenselor sunt cunoscute si nu trebuie
    // sa ajunga prin prefix/fuzzy la alt item (ex. Greater Vision Rune != Greater Iron Rune)
    const hit = libPrices.lookupPrice(rec.reward, ctx);
    const totalDiv = hit ? hit.price * (rec.qty || 1) : null;
    let valueDiv = null;
    if (totalDiv != null && totalDiv > 0) {
      if (totalDiv >= 1) {
        rec.value = roundValue(totalDiv);
        rec.valueCur = "divine";
      } else {
        rec.value = roundValue(totalDiv * rates.exalted);
        rec.valueCur = "exalted";
      }
      valueDiv = totalDiv;
      updated++;
    } else if (rec.value != null) {
      // fallback PoE2DB pastrat: il convertim in Divine doar pentru sortare
      if (rec.valueCur === "divine") valueDiv = rec.value;
      else if (rec.valueCur === "exalted" && rates.exalted) valueDiv = rec.value / rates.exalted;
      else if (rec.valueCur === "chaos" && rates.chaos) valueDiv = rec.value / rates.chaos;
      keptStatic++;
    } else {
      noPrice++;
    }
    rec.valueDiv = valueDiv != null ? Math.round(valueDiv * 1e6) / 1e6 : null;
  }

  fs.writeFileSync(OUT_FILE, JSON.stringify(recipes, null, 1) + "\n", "utf8");
  console.log("rates: 1 divine =", rates.exalted.toFixed(2), "exalted =", (rates.chaos || 0).toFixed(2), "chaos");
  console.log("recipes:", recipes.length, "| live snapshot:", updated, "| pastrate din PoE2DB:", keptStatic, "| fara pret:", noPrice);
  for (const name of ["Greater Charging Rune", "Greater Vision Rune", "Rune of Liberation", "Swift Alloy", "Divine Orb", "Mirror of Kalandra"]) {
    const rec = recipes.find((r) => r.reward === name);
    if (rec) console.log("  " + rec.reward + (rec.qty > 1 ? " x" + rec.qty : "") + ":", rec.value != null ? rec.value + " " + rec.valueCur : "—");
  }
})().catch((e) => { console.error(e.message || e); process.exit(1); });
