// Parser robust pentru rânduri OCR din panoul Runeshape: multiplicatori,
// zgomot de OCR ("1x" citit ca "IX"/"lx"/"ix", junk tokens) si name gates.

// Normalizeaza un nume pentru matching: lowercase, doar litere+cifre, spații single.
function normalizeName(s) {
  return (s || "")
    .toLowerCase()
    // \p{L} = orice literă (inclusiv chirilic/accentuat), \p{N} = cifre
    .replace(/[^\p{L}\p{N}]+/gu, " ")
    .replace(/\s+/g, " ")
    .trim();
}

// Extracteaza multiplicatorul (stack size). Returneaza {qty, explicit}.
// Cazuri: "3x Name", "3xName", "Name x3", si "1x" misread ca "IX"/"lx".
function extractMultiplier(s) {
  const raw = (s || "").trim();
  // leading "Nx" cu cifre reale (2x, 3x, 14x), nu urmat de alta cifra
  // (X/x/х/×: OCR da des "X" mare pentru marcajul de stack)
  let m = raw.match(/(?<![\p{L}\p{N}])(\d{1,3})\s*[xXх×](?!\d)/u);
  if (m) return { qty: Math.min(parseInt(m[1], 10), 999), explicit: true, rest: raw.slice(m.index + m[0].length) };
  // trailing "xN" / "XN" / "хN" / "×N"
  m = raw.match(/\s+[xXх×]\s*([0-9]{1,3})$/u);
  if (m) return { qty: Math.min(parseInt(m[1], 10), 999), explicit: true, rest: raw.slice(0, m.index) };
  // "10x" cu OCR-confusie in token (O/o->0, I/l/i->1): "IOX"/"1OX"/"l0x" = 10x.
  // Trebuie dupa x/X/× ca sa nu inghitim nume care incep cu o litera ("IX" ramane 1x).
  m = raw.match(/^\s*([0-9OoIli]{1,3})\s*[xXх×](?!\d)\s+(\S.*)$/u);
  if (m) {
    const qty = parseInt(m[1].replace(/[Oo]/g, "0").replace(/[Ili]/g, "1"), 10);
    if (qty >= 1) return { qty: Math.min(qty, 999), explicit: true, rest: m[2] };
  }
  // cazul "1" misread ca litera (I, l, i, O, 0): un token scurt la inceput, optional urmat de x/X
  m = raw.match(/^\s*[1IiLlOo0]{1,2}\s*[xXх×]?\s+(\S.*)$/u);
  if (m) return { qty: 1, explicit: true, rest: m[1] };
  return { qty: 1, explicit: false, rest: raw };
}

// Strimuta zgomotul de la inceput: tokeni scurti (1-2 chari) si junk cu cifre.
function stripLeadingNoise(norm) {
  let s = norm;
  // tokeni de 1-2 chari la inceput (ex: "e", "l8")
  s = s.replace(/^(?:[^\s]{1,2}\s+)+/, "");
  s = s.replace(/^\s+/g, "");
  return s;
}

// Titlul panoului de runeshaping, in toate limbile jocului. OCR-ul il citeste
// aproximativ ("Ruweshape", "Runenform-Kombinationen"), deci cautam radacini.
// Folosit si ca GATE de panou in main.js: fara titlu nu suntem pe panou.
const PANEL_ANCHOR = /runeshape|ruweshape|runeshupe|runenform|kombination|kombinaci|combin|комбинац|組み合わせ|조합|ผสม/i;

// Gate: un rand valid trebuie sa aiba minim 4 chari si un cuvant de minim 4 chari.
function nameGateReject(name) {
  if (name.length < 4) return "short";
  const words = name.split(" ");
  const hasWord4 = words.some((w) => w.length >= 4);
  if (!hasWord4) return "noword";
  // respinge titlul panoului ("Runeshape Combinations" si traducerile lui)
  if (PANEL_ANCHOR.test(name)) return "title";
  return null;
}

// Parseaza un rand OCR -> {qty, name, raw, explicit} sau null (dacă nu e un rand de item).
function parseRow(rawLine) {
  if (!rawLine || !rawLine.trim()) return null;
  let s = rawLine.trim();
  // Strimuta trailing stack count: "(3)" sau "x1" (forma bare de pe panoul de rune)
  s = s.replace(/\s*[(\[{]\s*[\p{L}\p{N}]{1,3}\s*[)\]}]\s*$/u, "").trim();
  s = s.replace(/\s+[xх×]\s*[\dlioOSB]{1,3}\s*$/iu, "").trim();

  const mult = extractMultiplier(s);
  const nameNorm = normalizeName(stripLeadingNoise(normalizeName(mult.rest)));

  const reject = nameGateReject(nameNorm);
  if (reject) return null;
  return { qty: mult.qty, name: nameNorm, raw: rawLine.trim(), explicit: mult.explicit };
}

// Gate de panou: titlul panoului (in orice limba) SAU minim 2 randuri cu cantitate
// explicita ("3x ...") SAU minim 2 randuri care sunt recompense cunoscute din
// recipes.json (dupa traducere). Al doilea/treilea criteriu acopera cazul in care
// titlul e ilizibil sau a iesit din regiune la scroll (lista derulata in jos).
// known = Set de nume normalizate (englezesti); translate = optional, localizat -> englez.
function panelDetected(lines, known, translate) {
  const arr = (lines || [])
    .map((l) => (typeof l === "string" ? { text: l, y: 0 } : l))
    .filter((l) => l.text && l.text.trim());
  if (arr.some((l) => PANEL_ANCHOR.test(l.text))) return true;
  let evidence = 0;
  for (const l of arr) {
    const r = parseRow(l.text);
    if (!r) continue;
    if (r.explicit) { evidence++; continue; }
    if (known && typeof known.has === "function" && known.size) {
      const en = typeof translate === "function" ? translate(r.name) : r.name;
      if (known.has(normalizeName(en))) evidence++;
    }
  }
  return evidence >= 2;
}

function parseLines(lines) {
  // accepta strings sau obiecte {text, y}
  const withY = lines
    .map((l) => (typeof l === "string" ? { text: l, y: 0 } : l))
    .filter((l) => l.text && l.text.trim());

  const out = [];
  for (const l of withY) {
    const r = parseRow(l.text);
    if (!r) continue;
    // NU taiem dupa Y: titlul e deja respins de PANEL_ANCHOR, iar cand titlul nu e
    // citit deloc (pachet OCR lipsa) primul rand de item e chiar in banda de sus.
    out.push({ ...r, y: l.y || 0 });
  }
  return out;
}

// ---- TEST ----
if (require.main === module) {
  const lines = [
    { text: "Ruweshape", y: 31 },
    { text: "IX Greater Chaos Orb", y: 94 },
    { text: "IX Greater Exalted Orb", y: 157 },
    { text: "3x Regal Orb", y: 220 },
    { text: "2x Exalted Orb", y: 283 },
    { text: "lx Uncut Spirit Gem (Level 19)", y: 346 },
  ];
  console.log("=== TEST parseLines (cu Y) ===");
  const rows = parseLines(lines);
  rows.forEach((r) => console.log(`  ${r.qty}x ${r.name} (explicit=${r.explicit}, raw="${r.raw}")`));
  console.log("Total randuri:", rows.length);
}

module.exports = { parseLines, parseRow, normalizeName, extractMultiplier, panelDetected, PANEL_ANCHOR };
// (normalizeName e exportat pentru main.js: cheile recompenselor cunoscute din recipes.json)
