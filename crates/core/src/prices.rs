//! poe.ninja: tipuri, URL-uri, ligi, parsare overview, potrivire nume (fuzzy/prefix),
//! cache de preturi cu rate si snapshot atomic. Portat din lib/prices.js + lib/leagues.js
//! + lib/text.js din Electron 1.6.4. Fara retea si fara Tauri.
use crate::text::{digit_fold, is_uncut_gem, key_similarity, match_key};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

pub const NINJA_BASE: &str = "https://poe.ninja/poe2/api/economy";
pub const NINJA_INDEX: &str = "https://poe.ninja/poe2/api/data/index-state";
/// "Ritual" e obligatoriu pentru saga-uri (poe.ninja le pune sub type=Ritual).
pub const NINJA_TYPES: [&str; 6] = ["Currency", "Runes", "Expedition", "Verisium", "UncutGems", "Ritual"];

pub const DEFAULT_LEAGUE: &str = "Conquerors of Wraeclast";
pub const DEFAULT_HC_LEAGUE: &str = "HC Conquerors of Wraeclast";
pub const FALLBACK_LEAGUES: [&str; 8] = [
    DEFAULT_LEAGUE,
    DEFAULT_HC_LEAGUE,
    "Standard",
    "Hardcore",
    "Forbidden Rites",
    "HC Forbidden Rites",
    "Runes of Aldur",
    "HC Runes of Aldur",
];

/// Sub acest numar de iteme poe.ninja nu are economie reala pentru liga
/// (Standard are ~25, zero Expedition/Ritual; ligile complete au 146-313).
pub const SPARSE_PRICE_MAX: usize = 100;

// prag-uri pentru matching (aceleasi ca in Electron 1.6.4)
pub const PREFIX_MIN_LENGTH: usize = 10;
pub const FUZZY_MIN_LENGTH: usize = 6;
pub const FUZZY_THRESHOLD: f64 = 0.84;
pub const HIGH_CONFIDENCE_THRESHOLD: f64 = 0.92;

fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn overview_url(league: &str, kind: &str) -> String {
    format!("{NINJA_BASE}/exchange/current/overview?league={}&type={}", encode(league), encode(kind))
}

fn is_trade_league(entry: &Value) -> Option<String> {
    if entry.get("isPrivate").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let name = entry
        .get("name")
        .or_else(|| entry.get("displayName"))
        .and_then(Value::as_str)?
        .trim()
        .to_string();
    if name.is_empty() {
        return None;
    }
    // SSF nu are economie de trade
    let ssf = Regex::new(r"(?i)\bSSF\b").unwrap();
    if ssf.is_match(&name) {
        return None;
    }
    Some(name)
}

/// Ligile din index-state, cu liga curenta + HC mereu primele (selectabile imediat),
/// fara duplicate. Fara date (offline) -> lista de rezerva.
pub fn normalize_leagues(state: Option<&Value>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |n: String| {
        if !n.is_empty() && !out.contains(&n) {
            out.push(n);
        }
    };
    add(DEFAULT_LEAGUE.into());
    add(DEFAULT_HC_LEAGUE.into());
    let mut from_state = 0;
    if let Some(s) = state {
        for key in ["economyLeagues", "oldEconomyLeagues"] {
            if let Some(list) = s.get(key).and_then(Value::as_array) {
                for e in list {
                    if let Some(n) = is_trade_league(e) {
                        from_state += 1;
                        add(n);
                    }
                }
            }
        }
    }
    if from_state == 0 {
        for n in FALLBACK_LEAGUES {
            add(n.into());
        }
    }
    out
}

/// Pentru ligile sarace (sub SPARSE_PRICE_MAX iteme), folosim preturile din liga curenta.
pub fn price_fallback_league(league: &str, item_count: usize) -> String {
    if item_count < SPARSE_PRICE_MAX && league != DEFAULT_LEAGUE {
        DEFAULT_LEAGUE.to_string()
    } else {
        league.to_string()
    }
}

// ---------- structuri de date ----------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ExchangeRates {
    pub chaos: Option<f64>,
    pub exalted: Option<f64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct PriceEntry {
    pub id: String,
    pub name: String,
    pub price: f64,
    pub category: String,
    pub trend: Option<String>,
    pub trend_pct: Option<f64>,
    pub trend_data: Option<Vec<f64>>,
    pub icon: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct PriceCacheFile {
    pub league: String,
    pub fetched_at: u64,
    pub map: HashMap<String, PriceEntry>,
    pub rates: ExchangeRates,
}

#[derive(Clone, Debug, Default)]
pub struct PriceCache {
    pub map: HashMap<String, PriceEntry>,
    pub keys: Vec<String>,
    pub keys_by_length: HashMap<usize, Vec<String>>,
    pub rates: ExchangeRates,
    pub fetched_at: u64,
    pub stale: bool,
    pub source_league: String,
}

impl PriceCache {
    pub fn from_entries(entries: Vec<PriceEntry>, rates: ExchangeRates, source_league: &str, fetched_at: u64) -> Self {
        let mut map: HashMap<String, PriceEntry> = HashMap::new();
        let mut keys: Vec<String> = Vec::new();
        for e in entries {
            let key = match_key(&e.name);
            if key.is_empty() || map.contains_key(&key) {
                continue;
            }
            map.insert(key.clone(), e);
            keys.push(key);
        }
        let mut keys_by_length: HashMap<usize, Vec<String>> = HashMap::new();
        for k in &keys {
            keys_by_length.entry(k.len()).or_default().push(k.clone());
        }
        Self {
            map,
            keys,
            keys_by_length,
            rates,
            fetched_at,
            stale: false,
            source_league: source_league.to_string(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Potrivire dupa nume (exact -> digit-fold -> prefix -> fuzzy), ca lookupPrice din Electron.
    pub fn lookup(&self, name: &str, exact_only: bool) -> Option<PriceMatch> {
        self.lookup_with(name, exact_only, None)
    }

    pub fn lookup_with(
        &self,
        name: &str,
        exact_only: bool,
        to_english: Option<&dyn Fn(&str) -> String>,
    ) -> Option<PriceMatch> {
        // nume englezesc deja cunoscut: nu-l trecem prin harta localizata
        let en_key = match_key(name);
        if !en_key.is_empty() {
            if let Some(e) = self.map.get(&en_key) {
                return Some(PriceMatch { entry: e.clone(), matched_key: en_key, exact: true });
            }
        }
        let translated = match to_english {
            Some(f) => f(name),
            None => name.to_string(),
        };
        let key = match_key(&translated);
        if key.is_empty() {
            return None;
        }
        let hit = |k: &str, exact: bool| -> Option<PriceMatch> {
            self.map.get(k).map(|e| PriceMatch { entry: e.clone(), matched_key: k.to_string(), exact })
        };
        // 1. exact
        if self.map.contains_key(&key) {
            return hit(&key, true);
        }
        if exact_only {
            return None;
        }
        // 2. gem fara nivel citit / fara potrivire exacta -> necunoscut
        if is_uncut_gem(&key) {
            return None;
        }
        // 3. digit-folded exact
        if key.chars().any(|c| c.is_ascii_digit()) {
            let folded = digit_fold(&key);
            if folded != key && self.map.contains_key(&folded) && match_allowed(&key, &folded) {
                return hit(&folded, true);
            }
        }
        // 4. prefix (doar nume lungi; cheia cea mai scurta care incepe cu numele)
        if key.len() >= PREFIX_MIN_LENGTH {
            let mut best_key: Option<&str> = None;
            for k in &self.keys {
                if k.starts_with(&key) && match_allowed(&key, k) && best_key.map(|b| k.len() < b.len()).unwrap_or(true) {
                    best_key = Some(k.as_str());
                }
            }
            if let Some(k) = best_key {
                return hit(k, true);
            }
        }
        // 5. fuzzy (edit-distance, bucket de lungime; nivelul si cuvintele trebuie sa coincida)
        if key.len() >= FUZZY_MIN_LENGTH {
            let allow = |k: &str| match_allowed(&key, k);
            if let Some(f) = best_fuzzy_match(&key, &self.keys_by_length, Some(&allow)) {
                return hit(&f.key, f.score >= HIGH_CONFIDENCE_THRESHOLD);
            }
        }
        None
    }

    pub fn to_file(&self, league: &str) -> PriceCacheFile {
        PriceCacheFile {
            league: league.to_string(),
            fetched_at: self.fetched_at,
            map: self.map.clone(),
            rates: self.rates.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct PriceMatch {
    pub entry: PriceEntry,
    pub matched_key: String,
    pub exact: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FuzzyMatch {
    pub key: String,
    pub score: f64,
}

// ---------- potrivire ----------

/// cel mai bun candidat fuzzy: doar chei cu lungime in [len-3, len+3], scor edit-distance
pub fn best_fuzzy_match(
    name: &str,
    keys_by_length: &HashMap<usize, Vec<String>>,
    allow: Option<&dyn Fn(&str) -> bool>,
) -> Option<FuzzyMatch> {
    let len = name.len();
    let mut best_key: Option<String> = None;
    let mut best_score = FUZZY_THRESHOLD; // trebuie sa depaseasca strict pragul
    let start = len.saturating_sub(3);
    for l in start..=(len + 3) {
        let Some(bucket) = keys_by_length.get(&l) else { continue };
        for k in bucket {
            if let Some(a) = allow {
                if !a(k) {
                    continue;
                }
            }
            let s = key_similarity(name, k);
            if s > best_score {
                best_score = s;
                best_key = Some(k.clone());
            }
        }
    }
    best_key.map(|key| FuzzyMatch { key, score: best_score })
}

fn level_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\blevel\s+([0-9oilsb]+)\b").unwrap())
}

/// Nivelul din numele unui item ("Thaumaturgic Flux (Level 20)" -> 20), cu
/// confuziile OCR uzuale in cifre (O/o->0, I/l/i->1, S/s->5, B/b->8).
pub fn level_of(key: &str) -> Option<u32> {
    let caps = level_re().captures(key)?;
    let raw = caps.get(1)?.as_str();
    let digits: String = raw
        .chars()
        .map(|c| match c {
            'o' => '0',
            'i' | 'l' => '1',
            's' => '5',
            'b' => '8',
            other => other,
        })
        .collect();
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u32>().ok()
}

/// Semnatura numerica a cheii: nivelul (daca exista) + restul cifrelor.
pub fn numeric_signature(key: &str) -> String {
    if let Some(lvl) = level_of(key) {
        return format!("L{lvl}");
    }
    let mut runs: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in key.chars() {
        if ch.is_ascii_digit() {
            cur.push(ch);
        } else if !cur.is_empty() {
            runs.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        runs.push(cur);
    }
    if runs.is_empty() {
        String::new()
    } else {
        format!("N{}", runs.join("."))
    }
}

fn decode_digits(t: &str) -> String {
    if !t.chars().any(|c| c.is_ascii_digit()) {
        return t.to_string();
    }
    t.chars()
        .map(|c| match c {
            'o' => '0',
            'i' | 'l' => '1',
            's' => '5',
            'b' => '8',
            other => other,
        })
        .collect()
}

/// Fiecare cuvant din query trebuie sa aiba un corespondent suficient de apropiat
/// in cheia candidat (doar cand numarul de cuvinte coincide).
pub fn words_compatible(a: &str, b: &str) -> bool {
    let ta: Vec<&str> = a.split_whitespace().collect();
    let tb: Vec<&str> = b.split_whitespace().collect();
    if ta.is_empty() || tb.is_empty() {
        return false;
    }
    if ta.len() != tb.len() {
        return true;
    }
    let mut used = vec![false; tb.len()];
    for x in &ta {
        let mut best_i: Option<usize> = None;
        let mut best_s = 0.0_f64;
        for (i, y) in tb.iter().enumerate() {
            if used[i] {
                continue;
            }
            let s = if x.chars().any(|c| c.is_ascii_digit()) || y.chars().any(|c| c.is_ascii_digit()) {
                if decode_digits(x) == decode_digits(y) { 1.0 } else { 0.0 }
            } else {
                key_similarity(x, y)
            };
            if s > best_s {
                best_s = s;
                best_i = Some(i);
            }
        }
        match best_i {
            Some(i) if best_s >= 0.6 => used[i] = true,
            _ => return false,
        }
    }
    true
}

fn match_allowed(a: &str, b: &str) -> bool {
    numeric_signature(a) == numeric_signature(b) && words_compatible(a, b)
}

/// poe.ninja poate intoarce fie o cale relativa (pe web.poecdn.com), fie un URL
/// absolut pe assets.poe.ninja. Acceptam doar aceste doua CDN-uri.
pub fn icon_url(image: Option<&str>) -> Option<String> {
    let s = image.unwrap_or("").trim();
    if s.is_empty() {
        return None;
    }
    let safe = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '_' | '.' | '-'));
    let lower = s.to_ascii_lowercase();
    const ASSETS: &str = "https://assets.poe.ninja/";
    const CDN: &str = "https://web.poecdn.com/";
    if lower.starts_with(ASSETS) {
        let rest = &s[ASSETS.len()..];
        return safe(rest).then(|| s.to_string());
    }
    if lower.starts_with(CDN) {
        let rest = &s[CDN.len()..];
        return safe(rest).then(|| s.to_string());
    }
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return None;
    }
    let path = if s.starts_with('/') { s.to_string() } else { format!("/{s}") };
    if safe(&path[1..]) {
        Some(format!("https://web.poecdn.com{path}"))
    } else {
        None
    }
}

// ---------- parsare overview poe.ninja ----------

fn num(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

pub fn spark_trend(sp: &Value) -> Option<String> {
    let t = num(sp.get("totalChange"))?;
    if !t.is_finite() {
        return None;
    }
    Some(if t > 0.5 {
        "up"
    } else if t < -0.5 {
        "down"
    } else {
        "flat"
    }
    .to_string())
}

pub fn spark_pct(sp: &Value) -> Option<f64> {
    let t = num(sp.get("totalChange"))?;
    t.is_finite().then_some(t)
}

pub fn spark_data(sp: &Value) -> Option<Vec<f64>> {
    let arr = sp.get("data")?.as_array()?;
    let nums: Vec<f64> = arr
        .iter()
        .filter_map(|v| num(Some(v)))
        .filter(|v| v.is_finite())
        .map(|v| js_round(v * 10.0) / 10.0)
        .collect();
    if nums.len() >= 2 {
        Some(nums)
    } else {
        None
    }
}

#[derive(Clone, Debug, Default)]
pub struct ParsedOverview {
    pub entries: Vec<PriceEntry>,
    pub rates: Option<ExchangeRates>,
}

/// Parseaza un raspuns exchange/current/overview (o singura categorie/liga).
pub fn parse_overview(v: &Value) -> ParsedOverview {
    let core = v.get("core").cloned().unwrap_or(Value::Null);
    let primary = core.get("primary").and_then(Value::as_str).unwrap_or("divine");
    let rates_obj = core.get("rates").cloned().unwrap_or(Value::Null);
    let div_per_primary = if primary == "divine" { 1.0 } else { num(rates_obj.get("divine")).unwrap_or(0.0) };
    let ex_per_primary = if primary == "exalted" { 1.0 } else { num(rates_obj.get("exalted")).unwrap_or(0.0) };
    let chaos_per_primary = num(rates_obj.get("chaos")).unwrap_or(0.0);
    let rates = if div_per_primary > 0.0 {
        Some(ExchangeRates {
            exalted: (ex_per_primary > 0.0).then(|| ex_per_primary / div_per_primary),
            chaos: (chaos_per_primary > 0.0).then(|| chaos_per_primary / div_per_primary),
        })
    } else {
        None
    };

    let mut by_id: HashMap<&str, &Value> = HashMap::new();
    if let Some(items) = v.get("items").and_then(Value::as_array) {
        for it in items {
            if let Some(id) = it.get("id").and_then(Value::as_str) {
                by_id.insert(id, it);
            }
        }
    }
    let mut entries: Vec<PriceEntry> = Vec::new();
    if let Some(lines) = v.get("lines").and_then(Value::as_array) {
        for line in lines {
            let Some(id) = line.get("id").and_then(Value::as_str) else { continue };
            let Some(it) = by_id.get(id) else { continue };
            let Some(name) = it.get("name").and_then(Value::as_str) else { continue };
            if div_per_primary <= 0.0 {
                continue;
            }
            let price = num(line.get("primaryValue")).unwrap_or(0.0) * div_per_primary;
            let sp = line.get("sparkline").cloned().unwrap_or(Value::Null);
            entries.push(PriceEntry {
                id: id.to_string(),
                name: name.to_string(),
                price,
                category: it.get("category").and_then(Value::as_str).unwrap_or("").to_string(),
                trend: spark_trend(&sp),
                trend_pct: spark_pct(&sp),
                trend_data: spark_data(&sp),
                icon: icon_url(it.get("image").and_then(Value::as_str)),
            });
        }
    }
    ParsedOverview { entries, rates }
}

// ---------- snapshot / cache offline ----------

pub fn rates_from_snapshot(saved: &ExchangeRates, map: &HashMap<String, PriceEntry>) -> ExchangeRates {
    let valid = |v: Option<f64>| v.filter(|x| x.is_finite() && *x > 0.0);
    let mut out = ExchangeRates {
        exalted: valid(saved.exalted),
        chaos: valid(saved.chaos),
    };
    if out.exalted.is_none() {
        if let Some(eo) = map.get("exalted orb") {
            if eo.price > 0.0 {
                out.exalted = Some(1.0 / eo.price);
            }
        }
    }
    if out.chaos.is_none() {
        if let Some(co) = map.get("chaos orb") {
            if co.price > 0.0 {
                out.chaos = Some(1.0 / co.price);
            }
        }
    }
    out
}

pub fn save_snapshot(path: &Path, league: &str, cache: &PriceCache) -> std::io::Result<()> {
    if cache.map.is_empty() {
        return Ok(());
    }
    let data = serde_json::to_vec(&cache.to_file(league)).map_err(std::io::Error::other)?;
    crate::atomic::write_atomic(path, &data)
}

pub fn load_snapshot(path: &Path, league: &str) -> Option<PriceCache> {
    let raw = std::fs::read_to_string(path).ok()?;
    let file: PriceCacheFile = serde_json::from_str(&raw).ok()?;
    if file.league != league || file.map.is_empty() {
        return None;
    }
    let mut keys: Vec<String> = file.map.keys().cloned().collect();
    keys.sort();
    let mut keys_by_length: HashMap<usize, Vec<String>> = HashMap::new();
    for k in &keys {
        keys_by_length.entry(k.len()).or_default().push(k.clone());
    }
    let rates = rates_from_snapshot(&file.rates, &file.map);
    Some(PriceCache {
        map: file.map,
        keys,
        keys_by_length,
        rates,
        fetched_at: file.fetched_at,
        stale: true,
        source_league: league.to_string(),
    })
}

// ---------- afisare pret (portat din formatValue/displayPrice din main.js) ----------

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DisplayPrice {
    pub value: f64,
    pub currency: String,
    pub text: String,
}

fn fixed1(v: f64) -> String {
    let s = format!("{:.1}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" {
        "0".to_string()
    } else {
        s
    }
}

/// Aceeasi rotunjire de afisare ca poe.ninja: sub 10 -> o zecimala, peste 2250 -> k/m/b/t,
/// restul -> intreg.
pub fn format_value(v: f64, truncate_large_numbers: bool) -> String {
    let a = v.abs();
    if a < 10.0 {
        return fixed1(v);
    }
    if truncate_large_numbers && a > 2250.0 {
        if a < 1_050_000.0 {
            return format!("{}k", fixed1(v / 1000.0));
        }
        if a < 1_050_000_000.0 {
            return format!("{}m", fixed1(v / 1_000_000.0));
        }
        if a < 1_050_000_000_000.0 {
            return format!("{}b", fixed1(v / 1_000_000_000.0));
        }
        return format!("{}t", fixed1(v / 1_000_000_000_000.0));
    }
    format!("{}", js_round(v) as i64)
}

/// autoCurrency: ieftin -> moneda core (Exalted, fallback Chaos), scump (~>=1 div) -> Divine.
pub fn display_price(divine_value: f64, disp: &str, rates: &ExchangeRates) -> DisplayPrice {
    let div_text = || DisplayPrice {
        value: divine_value,
        currency: "div".into(),
        text: format!("{} div", format_value(divine_value, true)),
    };
    if disp == "div" {
        return div_text();
    }
    if disp == "exalted" {
        return match rates.exalted {
            Some(r) if r > 0.0 => {
                let v = divine_value * r;
                DisplayPrice { value: v, currency: "exalted".into(), text: format!("{} ex", format_value(v, true)) }
            }
            _ => div_text(),
        };
    }
    if disp == "chaos" {
        return match rates.chaos {
            Some(r) if r > 0.0 => {
                let v = divine_value * r;
                DisplayPrice { value: v, currency: "chaos".into(), text: format!("{} c", format_value(v, true)) }
            }
            _ => div_text(),
        };
    }
    let core = match (rates.exalted.filter(|r| *r > 0.0), rates.chaos.filter(|r| *r > 0.0)) {
        (Some(r), _) => Some(("exalted", "ex", r)),
        (None, Some(r)) => Some(("chaos", "c", r)),
        _ => None,
    };
    let Some((id, abbrev, per_div)) = core else { return div_text() };
    let core_value = divine_value * per_div;
    if core_value > per_div * 0.94 {
        if core_value < per_div * 1.06 {
            return DisplayPrice { value: 1.0, currency: "div".into(), text: "1 div".into() };
        }
        return div_text();
    }
    DisplayPrice { value: core_value, currency: id.into(), text: format!("{} {}", format_value(core_value, true), abbrev) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn cache_from(entries: Vec<PriceEntry>) -> PriceCache {
        PriceCache::from_entries(entries, ExchangeRates::default(), "test", 1)
    }

    fn entry(name: &str, price: f64) -> PriceEntry {
        PriceEntry {
            id: name.to_lowercase().replace(' ', "-"),
            name: name.into(),
            price,
            category: "Test".into(),
            ..Default::default()
        }
    }

    #[test]
    fn builds_encoded_url() {
        assert_eq!(
            overview_url("Conquerors of Wraeclast", "Currency"),
            "https://poe.ninja/poe2/api/economy/exchange/current/overview?league=Conquerors%20of%20Wraeclast&type=Currency"
        );
        assert!(overview_url("a&b=c", "x").contains("a%26b%3Dc"));
    }

    #[test]
    fn leagues_filter_ssf_private_and_dupes() {
        let s = json!({
            "economyLeagues": [{"name":"Standard"},{"name":"SSF Standard"},{"name":"Priv","isPrivate":true}],
            "oldEconomyLeagues": [{"displayName":"Hardcore"},{"name":"Standard"}]
        });
        assert_eq!(
            normalize_leagues(Some(&s)),
            vec!["Conquerors of Wraeclast", "HC Conquerors of Wraeclast", "Standard", "Hardcore"]
        );
    }

    #[test]
    fn offline_uses_fallback() {
        let v = normalize_leagues(None);
        assert_eq!(v.len(), FALLBACK_LEAGUES.len());
        assert_eq!(v[0], DEFAULT_LEAGUE);
    }

    #[test]
    fn sparse_leagues_fallback() {
        assert_eq!(price_fallback_league("Standard", 9), DEFAULT_LEAGUE);
        assert_eq!(price_fallback_league("Standard", 25), DEFAULT_LEAGUE);
        assert_eq!(price_fallback_league("Hardcore", 0), DEFAULT_LEAGUE);
        assert_eq!(price_fallback_league(DEFAULT_LEAGUE, 313), DEFAULT_LEAGUE);
        assert_eq!(price_fallback_league("Early Access", 146), "Early Access");
        assert_eq!(price_fallback_league("HC Forbidden Rites", 44), DEFAULT_LEAGUE);
    }

    #[test]
    fn lookup_exact_prefix_fuzzy() {
        let mut cache = cache_from(vec![entry("Chaos Orb", 0.05), entry("Greater Chaos Orb", 1.2), entry("Regal Orb", 0.3)]);
        cache.rates = ExchangeRates::default();
        let r = cache.lookup("Chaos Orb", false).unwrap();
        assert_eq!(r.matched_key, "chaos orb");
        assert!(r.exact);
        let r = cache.lookup("Greater Chaos", false).unwrap();
        assert_eq!(r.matched_key, "greater chaos orb");
        let r = cache.lookup("Regal Orbt", false).unwrap();
        assert_eq!(r.matched_key, "regal orb");
        assert!(cache.lookup("Divine Orb", false).is_none());
    }

    #[test]
    fn lookup_exact_only_skips_prefix_and_fuzzy() {
        let cache = cache_from(vec![entry("Chaos Orb", 0.05), entry("Greater Chaos Orb", 1.2), entry("Regal Orb", 0.3)]);
        assert!(cache.lookup("Chaos Orb", true).is_some());
        assert!(cache.lookup("Greater Chaos", true).is_none());
        assert!(cache.lookup("Regal Orbt", true).is_none());
    }

    #[test]
    fn uncut_gems_need_exact_level() {
        let cache = cache_from(vec![entry("Uncut Skill Gem", 5.0), entry("Uncut Skill Gem (Level 20)", 2.95)]);
        assert!(cache.lookup("Uncut Skill Gem 20", false).is_none());
        let r = cache.lookup("Uncut Skill Gem (Level 20)", false).unwrap();
        assert_eq!(r.entry.price, 2.95);
    }

    #[test]
    fn level_and_word_guards_prevent_wrong_prices() {
        let cache = cache_from(vec![
            entry("Thaumaturgic Flux (Level 13)", 0.02),
            entry("Thaumaturgic Flux (Level 20)", 0.15),
            entry("Greater Iron Rune", 0.03),
        ]);
        assert!(cache.lookup("Thaumaturgic Flux (Level 10)", false).is_none());
        assert!(cache.lookup("Thaumaturgic Flux (Level 21)", false).is_none());
        assert!(cache.lookup("Thaumaturgic Flux", false).is_none());
        assert!(cache.lookup("Greater Vision Rune", false).is_none());
        let r = cache.lookup("Thaumaturgic Flux (Level 20)", false).unwrap();
        assert_eq!(r.matched_key, "thaumaturgic flux level 20");
        let r = cache.lookup("Thaumaturgic Flux (Level 2O)", false).unwrap();
        assert_eq!(r.matched_key, "thaumaturgic flux level 20");
    }

    #[test]
    fn localized_name_translation_is_used() {
        let cache = cache_from(vec![entry("Chaos Orb", 0.05)]);
        let tr = |s: &str| if s == "Chaoskugel" { "chaos orb".to_string() } else { s.to_string() };
        let r = cache.lookup_with("Chaoskugel", false, Some(&tr)).unwrap();
        assert_eq!(r.matched_key, "chaos orb");
    }

    #[test]
    fn fuzzy_helper_only_searches_buckets() {
        let cache = cache_from(vec![entry("Regal Orb", 0.3)]);
        let f = best_fuzzy_match("regal orbt", &cache.keys_by_length, None).unwrap();
        assert_eq!(f.key, "regal orb");
        assert!(f.score > FUZZY_THRESHOLD);
    }

    #[test]
    fn icon_urls_are_restricted_to_poe_cdns() {
        assert_eq!(icon_url(Some("https://assets.poe.ninja/poe2/items/x.webp")).as_deref(), Some("https://assets.poe.ninja/poe2/items/x.webp"));
        assert_eq!(icon_url(Some("/gen/image/x.png")).as_deref(), Some("https://web.poecdn.com/gen/image/x.png"));
        assert_eq!(icon_url(Some("https://web.poecdn.com/x.png")).as_deref(), Some("https://web.poecdn.com/x.png"));
        assert_eq!(icon_url(Some("http://assets.poe.ninja/x.webp")), None);
        assert_eq!(icon_url(Some("https://evil.example/x.png")), None);
        assert_eq!(icon_url(Some("x.png\" onload=\"alert(1)")), None);
        assert_eq!(icon_url(None), None);
    }

    #[test]
    fn parses_overview_prices_rates_and_sparkline() {
        let v = json!({
            "core": {"primary": "divine", "rates": {"exalted": 274.7, "chaos": 19.71}},
            "items": [
                {"id": "swift-alloy", "name": "Swift Alloy", "category": "Verisium", "image": "/gen/image/x.png"},
                {"id": "exalted", "name": "Exalted Orb", "category": "Currency", "image": "https://assets.poe.ninja/ex.webp"}
            ],
            "lines": [
                {"id": "swift-alloy", "primaryValue": 0.009519, "sparkline": {"totalChange": 74.34, "data": [1.23, -2.35, 74.34]}},
                {"id": "exalted", "primaryValue": 0.003641, "sparkline": {"totalChange": 0.1, "data": [1]}},
                {"id": "missing", "primaryValue": 1.0}
            ]
        });
        let p = parse_overview(&v);
        assert_eq!(p.entries.len(), 2);
        assert!((p.entries[0].price - 0.009519).abs() < 1e-9);
        assert_eq!(p.entries[0].category, "Verisium");
        assert_eq!(p.entries[0].trend.as_deref(), Some("up"));
        assert_eq!(p.entries[0].trend_pct, Some(74.34));
        assert_eq!(p.entries[0].trend_data, Some(vec![1.2, -2.3, 74.3]));
        assert_eq!(p.entries[0].icon.as_deref(), Some("https://web.poecdn.com/gen/image/x.png"));
        assert_eq!(p.entries[1].trend.as_deref(), Some("flat"));
        assert_eq!(p.entries[1].trend_data, None);
        let rates = p.rates.unwrap();
        assert!((rates.exalted.unwrap() - 274.7).abs() < 1e-9);
        assert!((rates.chaos.unwrap() - 19.71).abs() < 1e-9);
    }

    #[test]
    fn parses_exalted_primary_league_rates() {
        let v = json!({
            "core": {"primary": "exalted", "rates": {"divine": 0.01, "chaos": 0.2}},
            "items": [{"id": "a", "name": "A", "category": "Currency"}],
            "lines": [{"id": "a", "primaryValue": 2.0}]
        });
        let p = parse_overview(&v);
        assert_eq!(p.entries.len(), 1);
        assert!((p.entries[0].price - 0.02).abs() < 1e-9);
        let rates = p.rates.unwrap();
        assert!((rates.exalted.unwrap() - 100.0).abs() < 1e-9);
        assert!((rates.chaos.unwrap() - 20.0).abs() < 1e-9);
    }

    #[test]
    fn formats_and_displays_prices_like_poe_ninja() {
        assert_eq!(format_value(2.653, true), "2.7");
        assert_eq!(format_value(3.0, true), "3");
        assert_eq!(format_value(12.6, true), "13");
        assert_eq!(format_value(12_600.0, true), "12.6k");
        let rates = ExchangeRates { exalted: Some(274.0), chaos: Some(19.74) };
        let p = display_price(0.009684, "auto", &rates);
        assert_eq!(p.text, "2.7 ex");
        let p = display_price(1.5, "auto", &rates);
        assert_eq!(p.text, "1.5 div");
        let p = display_price(0.01, "auto", &rates);
        assert_eq!(p.text, "2.7 ex");
        let p = display_price(0.00366, "auto", &rates);
        assert_eq!(p.text, "1 ex");
        let p = display_price(1.02, "auto", &rates);
        assert_eq!(p.text, "1 div");
        let p = display_price(0.01, "auto", &ExchangeRates::default());
        assert_eq!(p.text, "0 div");
    }

    #[test]
    fn snapshot_roundtrip_and_missing_rates_are_derived() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("prices-cache.json");
        let entries = vec![entry("Chaos Orb", 0.05), entry("Exalted Orb", 0.004), entry("Swift Alloy", 0.01)];
        let mut cache = PriceCache::from_entries(entries, ExchangeRates { exalted: Some(250.0), chaos: Some(20.0) }, "Conquerors of Wraeclast", 12345);
        cache.stale = false;
        save_snapshot(&path, "Conquerors of Wraeclast", &cache).unwrap();
        let loaded = load_snapshot(&path, "Conquerors of Wraeclast").unwrap();
        assert_eq!(loaded.len(), 3);
        assert_eq!(loaded.fetched_at, 12345);
        assert!(loaded.stale);
        assert_eq!(loaded.rates.exalted, Some(250.0));
        assert_eq!(loaded.rates.chaos, Some(20.0));
        assert!(load_snapshot(&path, "Standard").is_none());

        // snapshot vechi fara rate -> derivam din Exalted Orb / Chaos Orb
        let old = json!({
            "league": "Conquerors of Wraeclast",
            "fetchedAt": 1,
            "map": {
                "chaos orb": {"id":"c","name":"Chaos Orb","price":0.05,"category":"Currency"},
                "exalted orb": {"id":"e","name":"Exalted Orb","price":0.004,"category":"Currency"}
            }
        });
        std::fs::write(&path, old.to_string()).unwrap();
        let loaded = load_snapshot(&path, "Conquerors of Wraeclast").unwrap();
        assert_eq!(loaded.rates.exalted, Some(250.0));
        assert_eq!(loaded.rates.chaos, Some(20.0));
    }
}
