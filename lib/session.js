"use strict";
// Starea "sesiunii" de farming: numaram doar itemele NOI aparute intre doua
// scanuri, ca totalul sa nu se dubleze cat timp itemele stau pe ecran.
// Cronometrul porneste la primul drop si numara DOAR timpul activ in care
// panoul Expedition este detectat (nu timpul cat aplicatia e deschisa).
// Functii pure -> testate in test/run.js.

const HISTORY_MAX = 10;
const ACTIVE_GAP_MAX = 120000;   // peste 2 min intre scanuri active nu mai punem la timp
const RUN_GAP_MS = 120000;       // panoul lipseste >= 2 min -> urmatorul drop porneste run nou

function keyOf(row) {
  return String((row && (row.matchedName || row.name)) || "").trim().toLowerCase();
}

// Cate aparitii are fiecare nume in scanul curent (pentru stack-uri duplicate).
function countsOf(rows) {
  const m = new Map();
  for (const r of rows || []) {
    const k = keyOf(r);
    if (k) m.set(k, (m.get(k) || 0) + 1);
  }
  return m;
}

function fresh(now) {
  return {
    startedAt: 0,          // 0 = runul nu a inceput inca (nu s-a numarat niciun drop)
    activeMs: 0,           // timp activ cat panoul a fost vizibil
    lastSeenAt: 0,         // ultimul scan activ (nu se persista)
    panelMissingSince: 0,  // de cand panoul nu mai e detectat (pt auto-run nou)
    totalDivine: 0,
    count: 0,              // drops = randuri noi aparute
    units: 0,              // unitati (suma qty) pentru drops noi
    unknownCount: 0,       // drops fara pret cunoscut
    best: null,
    seen: {},
    history: [],
  };
}

function num(v) {
  const n = Number(v);
  return Number.isFinite(n) && n >= 0 ? n : 0;
}

function normalizeHistory(list) {
  const hist = Array.isArray(list) ? list : [];
  return hist
    .filter((h) => h && num(h.count) > 0)
    .slice(0, HISTORY_MAX)
    .map((h) => ({
      startedAt: num(h.startedAt),
      endedAt: num(h.endedAt),
      durationMs: num(h.durationMs),
      totalDivine: num(h.totalDivine),
      count: Math.floor(num(h.count)),
      units: Math.floor(num(h.units) || num(h.count)),
      unknownCount: Math.floor(num(h.unknownCount)),
      best: h.best && typeof h.best === "object" && num(h.best.value) > 0
        ? { name: String(h.best.name || ""), value: num(h.best.value) }
        : null,
    }));
}

// Normalizeaza starea citita de pe disc: date corupte/vechi nu trebuie sa
// blocheze UI-ul sau sa produca rate absurde.
function sanitize(raw, now) {
  const s = raw && typeof raw === "object" ? raw : {};
  const count = Math.floor(num(s.count));
  const total = num(s.totalDivine);
  const out = {
    // migrare: o sesiune veche goala pornea cronometrul la lansare -> o repornim neinceputa
    startedAt: (count === 0 && total === 0) ? 0 : num(s.startedAt),
    activeMs: num(s.activeMs),
    lastSeenAt: 0,
    panelMissingSince: num(s.panelMissingSince),
    totalDivine: total,
    count,
    units: Math.floor(num(s.units) || count),
    unknownCount: Math.floor(num(s.unknownCount)),
    best: null,
    seen: {},
    history: normalizeHistory(s.history),
  };
  if (s.best && typeof s.best === "object" && num(s.best.value) > 0) {
    out.best = { name: String(s.best.name || ""), value: num(s.best.value) };
  }
  if (s.seen && typeof s.seen === "object") {
    for (const [k, v] of Object.entries(s.seen)) {
      const c = Math.min(999, Math.floor(num(v)));
      if (k && c > 0) out.seen[k] = c;
    }
  }
  return out;
}

// Adauga randurile scanului curent. O aparitie e "noua" doar daca numarul ei
// depaseste numarul din scanul anterior -> itemele care raman pe ecran nu se
// numara de doua ori.
function addRows(state, rows, now) {
  let s = state || fresh(now);
  const at = now || Date.now();
  let autoReset = false;

  // Panoul a lipsit suficient -> runul vechi se arhiveaza si incepe unul nou.
  if (s.panelMissingSince && s.startedAt && (at - s.panelMissingSince) >= RUN_GAP_MS
      && ((s.count || 0) > 0 || (s.totalDivine || 0) > 0)) {
    s = reset(s, at).state;
    autoReset = true;
  }

  // Timp activ doar intre scanuri consecutive in care panoul a fost detectat.
  let activeMs = num(s.activeMs);
  if (s.startedAt && s.lastSeenAt && at > s.lastSeenAt && (at - s.lastSeenAt) <= ACTIVE_GAP_MAX) {
    activeMs += at - s.lastSeenAt;
  }
  let lastSeenAt = s.startedAt ? at : 0;
  let panelMissingSince = 0;

  const prev = s.seen || {};
  const seen = {};
  const used = {};
  let added = 0;
  let total = s.totalDivine || 0;
  let count = s.count || 0;
  let units = s.units || 0;
  let unknownCount = s.unknownCount || 0;
  let best = s.best || null;
  let startedAt = s.startedAt || 0;

  for (const r of rows || []) {
    const k = keyOf(r);
    if (!k) continue;
    used[k] = (used[k] || 0) + 1;
    seen[k] = used[k];
    if (used[k] <= (prev[k] || 0)) continue;   // deja numarat in scanul anterior
    added++;
    count++;
    units += Math.max(1, Math.floor(Number(r.qty) || 1));
    const val = num(r.totalDivine);
    if (val > 0) {
      total += val;
      if (!best || val > best.value) {
        best = { name: r.displayName || r.matchedName || r.name || "", value: val };
      }
    } else if (!r.matchedName) {
      unknownCount++;
    }
  }

  // Cronometrul porneste la primul drop numarat, nu la lansarea aplicatiei.
  if (added > 0 && !startedAt) {
    startedAt = at;
    activeMs = 0;
    lastSeenAt = at;
  }

  return {
    state: {
      ...s,
      startedAt,
      activeMs,
      lastSeenAt,
      panelMissingSince,
      totalDivine: total,
      count,
      units,
      unknownCount,
      best,
      seen,
    },
    added,
    autoReset,
  };
}

// Panoul nu a fost detectat la scanul curent: oprim cronometrul activ si
// pornim numaratoarea pentru un eventual run nou.
function panelMissing(state, now) {
  const s = state || fresh(now);
  const at = now || Date.now();
  const hasRun = (s.count || 0) > 0 || (s.totalDivine || 0) > 0;
  return {
    state: {
      ...s,
      lastSeenAt: 0,
      panelMissingSince: (hasRun && !s.panelMissingSince) ? at : (s.panelMissingSince || 0),
    },
  };
}

function summary(state, now) {
  const s = state || fresh(now);
  const durationMs = num(s.activeMs);
  // sub un minut, "pe ora" ar da cifre absurde (ex. 5 div in 10s = 1800/h)
  const hours = Math.max(durationMs, 60000) / 3600000;
  return {
    startedAt: s.startedAt || 0,
    totalDivine: s.totalDivine || 0,
    count: s.count || 0,
    units: s.units || 0,
    unknownCount: s.unknownCount || 0,
    best: s.best || null,
    durationMs,
    perHour: (s.totalDivine || 0) / hours,
    history: (s.history || []).slice(0, HISTORY_MAX),
  };
}

// Incheie runul curent: il salveaza in istoric (daca are continut) si porneste
// unul nou. Returneaza si sumarul runului incheiat, pentru mesajul din UI.
function reset(state, now) {
  const at = now || Date.now();
  const s = state || fresh(at);
  const run = summary(s, at);
  const hasRun = (s.count || 0) > 0 || (s.totalDivine || 0) > 0;
  const history = hasRun
    ? [{
        startedAt: run.startedAt || at,
        endedAt: at,
        durationMs: run.durationMs,
        totalDivine: run.totalDivine,
        count: run.count,
        units: run.units,
        unknownCount: run.unknownCount,
        best: run.best,
      }, ...(s.history || [])].slice(0, HISTORY_MAX)
    : (s.history || []).slice(0, HISTORY_MAX);
  return { state: { ...fresh(at), history }, run };
}

module.exports = {
  HISTORY_MAX,
  ACTIVE_GAP_MAX,
  RUN_GAP_MS,
  keyOf,
  countsOf,
  addRows,
  panelMissing,
  summary,
  reset,
  sanitize,
  fresh,
};
