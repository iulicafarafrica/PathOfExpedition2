//! Starea "sesiunii" de farming (portata din lib/session.js): numaram doar itemele
//! noi aparute intre doua scanuri, cronometram doar timpul activ cat panoul e vizibil.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

pub const HISTORY_MAX: usize = 10;
pub const ACTIVE_GAP_MAX: u64 = 120_000;
pub const RUN_GAP_MS: u64 = 120_000;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BestDrop {
    pub name: String,
    pub value: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct HistoryRun {
    pub started_at: u64,
    pub ended_at: u64,
    pub duration_ms: u64,
    pub total_divine: f64,
    pub count: u32,
    pub units: u32,
    pub unknown_count: u32,
    pub best: Option<BestDrop>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionState {
    pub started_at: u64,
    pub active_ms: u64,
    pub last_seen_at: u64,
    pub panel_missing_since: u64,
    pub total_divine: f64,
    pub count: u32,
    pub units: u32,
    pub unknown_count: u32,
    pub best: Option<BestDrop>,
    pub seen: HashMap<String, u32>,
    pub history: Vec<HistoryRun>,
}

impl Default for SessionState {
    fn default() -> Self {
        fresh(0)
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    pub started_at: u64,
    pub total_divine: f64,
    pub count: u32,
    pub units: u32,
    pub unknown_count: u32,
    pub best: Option<BestDrop>,
    pub duration_ms: u64,
    pub per_hour: f64,
    pub history: Vec<HistoryRun>,
}

#[derive(Clone, Debug, Default)]
pub struct SessionRow {
    pub name: String,
    pub matched_name: Option<String>,
    pub display_name: Option<String>,
    pub qty: u32,
    pub total_divine: Option<f64>,
}

impl SessionRow {
    pub fn from_value(v: &Value) -> Self {
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        Self {
            name: s("name").unwrap_or_default(),
            matched_name: s("matchedName"),
            display_name: s("displayName"),
            qty: v.get("qty").and_then(Value::as_f64).unwrap_or(0.0).max(0.0).floor() as u32,
            total_divine: v.get("totalDivine").and_then(Value::as_f64),
        }
    }
}

pub fn fresh(_now: u64) -> SessionState {
    SessionState {
        started_at: 0,
        active_ms: 0,
        last_seen_at: 0,
        panel_missing_since: 0,
        total_divine: 0.0,
        count: 0,
        units: 0,
        unknown_count: 0,
        best: None,
        seen: HashMap::new(),
        history: Vec::new(),
    }
}

fn num_value(v: Option<&Value>) -> f64 {
    let n = match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.trim().parse::<f64>().unwrap_or(0.0),
        Some(Value::Bool(b)) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        _ => 0.0,
    };
    if n.is_finite() && n >= 0.0 {
        n
    } else {
        0.0
    }
}

pub fn key_of(row: &SessionRow) -> String {
    let raw = row
        .matched_name
        .as_deref()
        .filter(|s| !s.is_empty())
        .or_else(|| Some(row.name.as_str()))
        .unwrap_or("");
    raw.trim().to_lowercase()
}

fn normalize_history(v: Option<&Value>) -> Vec<HistoryRun> {
    let Some(arr) = v.and_then(Value::as_array) else { return Vec::new() };
    arr.iter()
        .filter(|h| num_value(h.get("count")) > 0.0)
        .take(HISTORY_MAX)
        .map(|h| {
            let count = num_value(h.get("count")).floor() as u32;
            let units_raw = num_value(h.get("units")).floor() as u32;
            let best = h.get("best").and_then(|b| {
                if b.is_object() && num_value(b.get("value")) > 0.0 {
                    Some(BestDrop {
                        name: b.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
                        value: num_value(b.get("value")),
                    })
                } else {
                    None
                }
            });
            HistoryRun {
                started_at: num_value(h.get("startedAt")) as u64,
                ended_at: num_value(h.get("endedAt")) as u64,
                duration_ms: num_value(h.get("durationMs")) as u64,
                total_divine: num_value(h.get("totalDivine")),
                count,
                units: if units_raw == 0 { count } else { units_raw },
                unknown_count: num_value(h.get("unknownCount")).floor() as u32,
                best,
            }
        })
        .collect()
}

/// Normalizeaza starea citita de pe disc; date corupte/vechi nu blocheaza UI-ul.
pub fn sanitize(raw: &Value) -> SessionState {
    let s = raw.as_object();
    let count = num_value(s.and_then(|o| o.get("count"))).floor() as u32;
    let total = num_value(s.and_then(|o| o.get("totalDivine")));
    let mut out = SessionState {
        started_at: if count == 0 && total == 0.0 { 0 } else { num_value(s.and_then(|o| o.get("startedAt"))) as u64 },
        active_ms: num_value(s.and_then(|o| o.get("activeMs"))) as u64,
        last_seen_at: 0,
        panel_missing_since: num_value(s.and_then(|o| o.get("panelMissingSince"))) as u64,
        total_divine: total,
        count,
        units: {
            let u = num_value(s.and_then(|o| o.get("units"))).floor() as u32;
            if u == 0 { count } else { u }
        },
        unknown_count: num_value(s.and_then(|o| o.get("unknownCount"))).floor() as u32,
        best: None,
        seen: HashMap::new(),
        history: normalize_history(s.and_then(|o| o.get("history"))),
    };
    if let Some(b) = s.and_then(|o| o.get("best")).filter(|b| b.is_object()) {
        if num_value(b.get("value")) > 0.0 {
            out.best = Some(BestDrop {
                name: b.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
                value: num_value(b.get("value")),
            });
        }
    }
    if let Some(seen) = s.and_then(|o| o.get("seen")).and_then(Value::as_object) {
        for (k, v) in seen {
            let c = num_value(Some(v)).floor().min(999.0) as u32;
            if !k.is_empty() && c > 0 {
                out.seen.insert(k.clone(), c);
            }
        }
    }
    out
}

pub fn panel_missing(state: &SessionState, now: u64) -> SessionState {
    let mut s = state.clone();
    let has_run = s.count > 0 || s.total_divine > 0.0;
    s.last_seen_at = 0;
    if has_run && s.panel_missing_since == 0 {
        s.panel_missing_since = now;
    }
    s
}

pub fn summary(state: &SessionState) -> SessionSummary {
    let duration_ms = state.active_ms;
    // sub un minut, "pe ora" ar da cifre absurde
    let hours = duration_ms.max(60_000) as f64 / 3_600_000.0;
    SessionSummary {
        started_at: state.started_at,
        total_divine: state.total_divine,
        count: state.count,
        units: state.units,
        unknown_count: state.unknown_count,
        best: state.best.clone(),
        duration_ms,
        per_hour: state.total_divine / hours,
        history: state.history.iter().take(HISTORY_MAX).cloned().collect(),
    }
}

pub struct AddRowsResult {
    pub state: SessionState,
    pub added: u32,
    pub auto_reset: bool,
}

pub fn add_rows(state: &SessionState, rows: &[SessionRow], now: u64) -> AddRowsResult {
    let at = now;
    let mut s = state.clone();
    let mut auto_reset = false;

    // Panoul a lipsit suficient -> runul vechi se arhiveaza si incepe unul nou.
    if s.panel_missing_since != 0
        && s.started_at != 0
        && at.saturating_sub(s.panel_missing_since) >= RUN_GAP_MS
        && (s.count > 0 || s.total_divine > 0.0)
    {
        let r = reset(&s, at);
        s = r.state;
        auto_reset = true;
    }

    // Timp activ doar intre scanuri consecutive in care panoul a fost detectat.
    let mut active_ms = s.active_ms;
    if s.started_at != 0 && s.last_seen_at != 0 && at > s.last_seen_at && at - s.last_seen_at <= ACTIVE_GAP_MAX {
        active_ms += at - s.last_seen_at;
    }
    let mut last_seen_at = if s.started_at != 0 { at } else { 0 };
    let panel_missing_since = 0;

    let prev = s.seen.clone();
    let mut seen: HashMap<String, u32> = HashMap::new();
    let mut used: HashMap<String, u32> = HashMap::new();
    let mut added: u32 = 0;
    let mut total = s.total_divine;
    let mut count = s.count;
    let mut units = s.units;
    let mut unknown_count = s.unknown_count;
    let mut best = s.best.clone();
    let mut started_at = s.started_at;

    for r in rows {
        let k = key_of(r);
        if k.is_empty() {
            continue;
        }
        let u = used.entry(k.clone()).or_insert(0);
        *u += 1;
        let used_k = *u;
        seen.insert(k.clone(), used_k);
        if used_k <= *prev.get(&k).unwrap_or(&0) {
            continue;
        }
        added += 1;
        count += 1;
        units += r.qty.max(1);
        let val = r.total_divine.unwrap_or(0.0);
        let val = if val.is_finite() && val >= 0.0 { val } else { 0.0 };
        if val > 0.0 {
            total += val;
            if best.as_ref().map(|b| val > b.value).unwrap_or(true) {
                let name = r
                    .display_name
                    .as_deref()
                    .filter(|x| !x.is_empty())
                    .or(r.matched_name.as_deref().filter(|x| !x.is_empty()))
                    .unwrap_or(r.name.as_str())
                    .to_string();
                best = Some(BestDrop { name, value: val });
            }
        } else if r.matched_name.as_deref().map(|x| x.is_empty()).unwrap_or(true) {
            unknown_count += 1;
        }
    }

    if added > 0 && started_at == 0 {
        started_at = at;
        active_ms = 0;
        last_seen_at = at;
    }

    s.started_at = started_at;
    s.active_ms = active_ms;
    s.last_seen_at = last_seen_at;
    s.panel_missing_since = panel_missing_since;
    s.total_divine = total;
    s.count = count;
    s.units = units;
    s.unknown_count = unknown_count;
    s.best = best;
    s.seen = seen;
    AddRowsResult { state: s, added, auto_reset }
}

pub struct ResetResult {
    pub state: SessionState,
    pub run: SessionSummary,
}

pub fn reset(state: &SessionState, now: u64) -> ResetResult {
    let run = summary(state);
    let has_run = state.count > 0 || state.total_divine > 0.0;
    let mut history: Vec<HistoryRun> = Vec::new();
    if has_run {
        history.push(HistoryRun {
            started_at: if run.started_at != 0 { run.started_at } else { now },
            ended_at: now,
            duration_ms: run.duration_ms,
            total_divine: run.total_divine,
            count: run.count,
            units: run.units,
            unknown_count: run.unknown_count,
            best: run.best.clone(),
        });
    }
    history.extend(state.history.iter().take(HISTORY_MAX.saturating_sub(history.len())).cloned());
    let mut fresh_state = fresh(now);
    fresh_state.history = history;
    ResetResult { state: fresh_state, run }
}

pub fn load_session(path: &Path) -> SessionState {
    match std::fs::read_to_string(path) {
        Ok(raw) => match serde_json::from_str::<Value>(&raw) {
            Ok(v) => sanitize(&v),
            Err(_) => fresh(0),
        },
        Err(_) => fresh(0),
    }
}

pub fn save_session(path: &Path, state: &SessionState) -> std::io::Result<()> {
    let data = serde_json::to_vec(state).map_err(std::io::Error::other)?;
    crate::atomic::write_atomic(path, &data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn row(name: &str, total: f64) -> SessionRow {
        SessionRow { name: name.into(), matched_name: Some(name.into()), total_divine: Some(total), qty: 1, ..Default::default() }
    }

    #[test]
    fn counts_only_new_rows() {
        let s = fresh(1000);
        let r = add_rows(&s, &[SessionRow { name: "Divine Orb".into(), total_divine: Some(1.0), ..Default::default() }, SessionRow { name: "Exalted Orb".into(), total_divine: Some(0.2), ..Default::default() }], 2000);
        assert_eq!(r.added, 2);
        assert!((r.state.total_divine - 1.2).abs() < 1e-9);
        assert_eq!(r.state.count, 2);
        let r2 = add_rows(&r.state, &[SessionRow { name: "Divine Orb".into(), total_divine: Some(1.0), ..Default::default() }, SessionRow { name: "Exalted Orb".into(), total_divine: Some(0.2), ..Default::default() }], 3000);
        assert_eq!(r2.added, 0);
        assert!((r2.state.total_divine - 1.2).abs() < 1e-9);
    }

    #[test]
    fn new_row_and_best_drop() {
        let s = add_rows(&fresh(1000), &[row("Exalted Orb", 0.2)], 2000).state;
        let r = add_rows(&s, &[row("Exalted Orb", 0.2), SessionRow { name: "Perfect Exalted Orb".into(), display_name: Some("Perfect Exalted Orb".into()), total_divine: Some(30.0), ..Default::default() }], 3000);
        assert_eq!(r.added, 1);
        assert_eq!(r.state.count, 2);
        assert_eq!(r.state.best.unwrap().name, "Perfect Exalted Orb");
    }

    #[test]
    fn duplicate_stack_counts_only_extra() {
        let s = add_rows(&fresh(1000), &[row("Regal Orb", 0.1)], 2000).state;
        let r = add_rows(&s, &[row("Regal Orb", 0.1), row("Regal Orb", 0.1)], 3000);
        assert_eq!(r.added, 1);
        assert_eq!(r.state.count, 2);
    }

    #[test]
    fn per_hour_uses_one_minute_floor() {
        let mut s = fresh(0);
        s.active_ms = 30000;
        s.total_divine = 2.0;
        s.count = 2;
        let sum = summary(&s);
        assert!((sum.per_hour - 120.0).abs() < 1e-9);
    }

    #[test]
    fn reset_archives_run_and_limits_history() {
        let mut s = add_rows(&fresh(1000), &[row("Divine Orb", 2.0)], 2000).state;
        let r = reset(&s, 5000);
        assert_eq!(r.run.count, 1);
        assert_eq!(r.state.count, 0);
        assert_eq!(r.state.history.len(), 1);
        s = fresh(0);
        for i in 0..15u64 {
            s.count = 1;
            s.total_divine = 1.0;
            s = reset(&s, 1000 + i).state;
        }
        assert_eq!(s.history.len(), HISTORY_MAX);
        assert_eq!(s.history[0].ended_at, 1014);
    }

    #[test]
    fn sanitize_corrupt_keeps_valid_history_and_seen() {
        let v = json!({"totalDivine": "x", "count": -3, "seen": {"a": "2", "b": 0}, "history": [{"count": 1, "totalDivine": 3}]});
        let s = sanitize(&v);
        assert_eq!(s.total_divine, 0.0);
        assert_eq!(s.count, 0);
        assert_eq!(s.seen.get("a"), Some(&2));
        assert_eq!(s.seen.get("b"), None);
        assert_eq!(s.history.len(), 1);
    }

    #[test]
    fn timer_counts_only_active_time() {
        let mut s = add_rows(&fresh(1000), &[row("Divine Orb", 1.0)], 2000).state;
        assert_eq!(s.started_at, 2000);
        assert_eq!(s.active_ms, 0);
        s = add_rows(&s, &[row("Divine Orb", 1.0)], 5000).state;
        assert_eq!(s.active_ms, 3000);
        s = panel_missing(&s, 8000);
        s = add_rows(&s, &[row("Divine Orb", 1.0)], 12000).state;
        assert_eq!(s.active_ms, 3000);
        s = add_rows(&s, &[row("Divine Orb", 1.0)], 15000).state;
        assert_eq!(s.active_ms, 6000);
    }

    #[test]
    fn long_panel_missing_archives_and_starts_new_run() {
        let mut s = add_rows(&fresh(0), &[SessionRow { name: "Divine Orb".into(), total_divine: Some(1.0), qty: 2, ..Default::default() }], 1000).state;
        s = panel_missing(&s, 2000);
        let r = add_rows(&s, &[row("Exalted Orb", 0.2)], 2000 + RUN_GAP_MS + 1);
        assert!(r.auto_reset);
        assert_eq!(r.state.history.len(), 1);
        assert_eq!(r.state.history[0].count, 1);
        assert_eq!(r.state.count, 1);
    }

    #[test]
    fn counts_drops_units_and_unpriced_separately() {
        let r = add_rows(
            &fresh(0),
            &[
                SessionRow { name: "Regal Orb".into(), matched_name: Some("Regal Orb".into()), total_divine: Some(0.5), qty: 5, ..Default::default() },
                SessionRow { name: "Mystery Rune".into(), qty: 1, ..Default::default() },
            ],
            1000,
        );
        assert_eq!(r.state.count, 2);
        assert_eq!(r.state.units, 6);
        assert_eq!(r.state.unknown_count, 1);
    }
}
