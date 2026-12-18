// Ligile afisate in dropdown. Sursa principala este index-state-ul poe.ninja
// (aceleasi date pe care le foloseste site-ul), cu o lista de rezerva pentru
// pornirea offline sau pentru perioada de dupa lansarea unei ligi, pana cand
// poe.ninja o indexeaza.
"use strict";

const DEFAULT_LEAGUE = "Conquerors of Wraeclast";
const DEFAULT_HC_LEAGUE = "HC Conquerors of Wraeclast";
// Ordinea de rezerva: liga curenta, varianta HC, permanentele, apoi ligile vechi.
const FALLBACK_LEAGUES = [
  DEFAULT_LEAGUE,
  DEFAULT_HC_LEAGUE,
  "Standard",
  "Hardcore",
  "Forbidden Rites",
  "HC Forbidden Rites",
  "Runes of Aldur",
  "HC Runes of Aldur",
];

function leagueName(entry) {
  return String((entry && (entry.name || entry.displayName)) || "").trim();
}

function isTradeLeague(entry) {
  if (!entry || entry.isPrivate === true) return false;
  const name = leagueName(entry);
  if (!name) return false;
  // SSF nu are economie de trade, deci poe.ninja nu are date pentru ea.
  if (/^SSF\b/i.test(name) || /\bSSF\b/i.test(name)) return false;
  return true;
}

function fromIndexState(state) {
  const out = [];
  const add = (list) => {
    for (const entry of (Array.isArray(list) ? list : [])) {
      if (!isTradeLeague(entry)) continue;
      const name = leagueName(entry);
      if (name && !out.includes(name)) out.push(name);
    }
  };
  if (state && typeof state === "object") {
    add(state.economyLeagues);
    add(state.oldEconomyLeagues);
  }
  return out;
}

function normalize(state) {
  const out = [];
  const add = (name) => {
    const n = String(name || "").trim();
    if (n && !out.includes(n)) out.push(n);
  };
  // Liga noua trebuie sa fie selectabila imediat, chiar daca poe.ninja nu a
  // publicat inca preturi pentru ea (utilizatorul vede mesajul "unavailable").
  add(DEFAULT_LEAGUE);
  add(DEFAULT_HC_LEAGUE);
  for (const name of fromIndexState(state)) add(name);
  for (const name of FALLBACK_LEAGUES) add(name);
  return out;
}

// Sub acest numar de iteme, poe.ninja nu are o economie reala pentru liga
// (ex. Standard are ~9 iteme: 5 Currency + 4 UncutGems, zero rune/saga).
// Pentru ligile astea folosim preturile din liga curenta (DEFAULT_LEAGUE).
const SPARSE_PRICE_MAX = 20;
function priceFallbackLeague(league, itemCount) {
  const n = Number(itemCount) || 0;
  if (n < SPARSE_PRICE_MAX && league !== DEFAULT_LEAGUE) return DEFAULT_LEAGUE;
  return league;
}

module.exports = {
  DEFAULT_LEAGUE, DEFAULT_HC_LEAGUE, FALLBACK_LEAGUES, SPARSE_PRICE_MAX,
  fromIndexState, normalize, priceFallbackLeague,
};
