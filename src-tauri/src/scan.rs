//! Pipeline-ul de scanare (portat din doScan/runScan/sendOverlay/startPoll din main.js):
//! captura regiunii -> OCR in proces -> gate de panou -> parsare randuri -> preturi ->
//! sesiune + alerta -> broadcast catre fereastra principala si overlay.
use crate::data;
use crate::logbuf::log;
use crate::ocr;
use crate::screen;
use crate::state::{lock, AppState};
use crate::windows as win;
use poe_core::names::GAME_LANGS;
use poe_core::prices::{self, PriceCache};
use poe_core::rows::{self, LineInput};
use poe_core::session::{self, SessionRow};
use serde_json::{json, Value};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// regiunea salvata: x, y, width, height in pixeli fizici (spatiul virtual al desktopului)
pub fn parse_region(v: &Value) -> Option<(i32, i32, i32, i32)> {
    let o = v.as_object()?;
    let x = o.get("x")?.as_f64()?;
    let y = o.get("y")?.as_f64()?;
    let w = o.get("width")?.as_f64()?;
    let h = o.get("height")?.as_f64()?;
    if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite() || w < 1.0 || h < 1.0 {
        return None;
    }
    Some((x.round() as i32, y.round() as i32, w.round() as i32, h.round() as i32))
}

pub fn monitor_scale_at(app: &AppHandle, x: i32, y: i32) -> f64 {
    // Win32 intai: GetDpiForMonitor intoarce DPI-ul curent chiar si dupa ce utilizatorul
    // schimba scaling-ul Windows in timp ce aplicatia ruleaza (cache-ul Tauri poate fi vechi).
    if let Some(sf) = screen::dpi_scale_at(x, y) {
        if sf > 0.0 {
            return sf;
        }
    }
    if let Ok(Some(m)) = app.monitor_from_point(x as f64, y as f64) {
        let sf = m.scale_factor();
        if sf > 0.0 {
            return sf;
        }
    }
    1.0
}

pub fn value_tier(div: Option<f64>) -> Option<&'static str> {
    let d = div?;
    if d >= 10.0 {
        Some("top")
    } else if d >= 1.0 {
        Some("high")
    } else {
        None
    }
}

/// Rezolva limba jocului din config si o salveaza in runtime.
pub fn resolve_and_set_game_lang(state: &AppState) -> String {
    let (cfg_gl, cfg_lang, cfg_auto) = {
        let c = lock(&state.config);
        (c.game_lang.clone(), c.lang.clone(), c.lang_auto)
    };
    let langs: Vec<String> = if cfg_gl == "auto" {
        let mut rt = lock(&state.rt);
        if rt.ocr_langs.is_none() {
            rt.ocr_langs = Some(ocr::available_languages());
        }
        rt.ocr_langs.clone().unwrap_or_default()
    } else {
        Vec::new()
    };
    let resolved = data::resolve_game_lang(&cfg_gl, &cfg_lang, cfg_auto, &langs);
    lock(&state.rt).game_lang = resolved.clone();
    resolved
}

pub fn current_game_lang(state: &AppState) -> String {
    let cur = lock(&state.rt).game_lang.clone();
    if cur.is_empty() {
        resolve_and_set_game_lang(state)
    } else {
        cur
    }
}

fn detect_game_lang(lines: &[String]) -> Option<(String, usize)> {
    let names: Vec<String> = lines
        .iter()
        .map(|t| rows::parse_row(t).map(|r| r.name).unwrap_or_else(|| t.clone()))
        .collect();
    let mut best: Option<(String, usize)> = None;
    for lang in GAME_LANGS {
        if lang == "en" {
            continue;
        }
        let Some(dict) = data::name_map(lang) else { continue };
        let score = poe_core::names::count_localized(dict, &names);
        if score >= 2 && best.as_ref().map(|b| score > b.1).unwrap_or(true) {
            best = Some((lang.to_string(), score));
        }
    }
    best
}

/// Pretuieste un rand (portat din priceRow). Returneaza true daca a gasit pret.
pub fn price_row(row: &mut Value, pc: &PriceCache, ui_lang: &str, game_lang: &str) -> bool {
    let name = row.get("name").and_then(Value::as_str).unwrap_or("").to_string();
    let qty = row.get("qty").and_then(Value::as_f64).unwrap_or(1.0).max(1.0).floor();
    let rates = &pc.rates;
    let hit = {
        let to_en = |s: &str| data::localized_to_english(s, game_lang);
        pc.lookup_with(&name, false, Some(&to_en))
    };
    let Some(p) = hit else {
        if let Some(o) = row.as_object_mut() {
            for k in ["price", "matchedName", "category", "trend", "trendPct", "trendData", "icon", "totalDivine", "display", "dispUnit", "dispTotal", "tier", "displayName"] {
                o.insert(k.into(), Value::Null);
            }
        }
        return false;
    };
    let e = &p.entry;
    let total_div = e.price * qty;
    let total_disp = prices::display_price(total_div, "auto", rates);
    let unit_disp = if qty > 1.0 { Some(prices::display_price(e.price, "auto", rates)) } else { None };
    let display_text = match &unit_disp {
        Some(u) => format!("{} ({})", u.text, total_disp.text),
        None => total_disp.text.clone(),
    };
    let unit_text = prices::display_price(e.price, "auto", rates).text;
    let total_text = if qty > 1.0 { Some(prices::display_price(total_div, "auto", rates).text) } else { None };
    if let Some(o) = row.as_object_mut() {
        o.insert("price".into(), json!(e.price));
        o.insert("matchedName".into(), json!(e.name));
        o.insert("category".into(), json!(e.category));
        o.insert("trend".into(), json!(e.trend));
        o.insert("trendPct".into(), json!(e.trend_pct));
        o.insert("trendData".into(), json!(e.trend_data));
        o.insert("icon".into(), json!(e.icon));
        o.insert("totalDivine".into(), json!(total_div));
        o.insert(
            "display".into(),
            json!({ "value": total_disp.value, "currency": total_disp.currency, "text": display_text }),
        );
        o.insert("dispUnit".into(), json!(unit_text));
        o.insert("dispTotal".into(), json!(total_text));
        o.insert("tier".into(), json!(value_tier(Some(total_div))));
    }
    let ui_name = data::ui_name_of(row, ui_lang, game_lang);
    if let Some(o) = row.as_object_mut() {
        o.insert("displayName".into(), json!(ui_name));
    }
    true
}

struct ScanGuard<'a>(&'a AppState);
impl Drop for ScanGuard<'_> {
    fn drop(&mut self) {
        lock(&self.0.rt).scanning = false;
    }
}

fn price_summary_fields(state: &AppState) -> (Option<u64>, bool, bool) {
    let pc = lock(&state.prices);
    let at = if pc.fetched_at == 0 { None } else { Some(pc.fetched_at) };
    (at, pc.stale, pc.is_empty())
}

pub fn broadcast(app: &AppHandle, state: &AppState, r: &Value) {
    let has_err = r.get("error").and_then(Value::as_str).map(|s| !s.is_empty()).unwrap_or(false);
    if !has_err && r.get("rows").is_some() {
        lock(&state.rt).last_scan_payload = Some(r.clone());
    }
    // Emitter::emit trimite catre TOATE ferestrele, iar ascultatorii din JS sunt inregistrati
    // cu target "Any": evenimentul brut ajunge deci si in overlay, nu doar in fereastra principala.
    // Fara hideNames/minDivine in el, overlay-ul redesena barele cu numele afisate ori de cate ori
    // send_overlay nu mai trimitea si evenimentul complet (semnatura neschimbata / eroare de scan).
    let mut ev = r.clone();
    if let Some(o) = ev.as_object_mut() {
        let cfg = lock(&state.config);
        o.insert("hideNames".into(), json!(cfg.hide_names));
        o.insert("minDivine".into(), json!(cfg.min_divine));
    }
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.emit("scan", ev.clone());
    }
    // fereastra overlay primeste "scan" complet (cu scale/hideNames/minDivine) via send_overlay
    send_overlay(app, state, Some(ev));
}

/// Trimite frame-ul curent catre overlay-ul de preturi si redimensioneaza fereastra.
/// `r = None` -> re-trimite ultimul payload (ex. dupa pornirea overlay-ului sau schimbarea pragului).
pub fn send_overlay(app: &AppHandle, state: &AppState, r: Option<Value>) {
    let Some(ow) = app.get_webview_window("overlay") else { return };
    if let Some(v) = &r {
        let has_err = v.get("error").and_then(Value::as_str).map(|s| !s.is_empty()).unwrap_or(false);
        if has_err {
            return; // pe o eroare de scan nu stergem ce e afisat
        }
    }
    let payload = match &r {
        Some(v) if v.get("rows").is_some() => v.clone(),
        _ => lock(&state.rt).last_scan_payload.clone().unwrap_or_else(|| json!({ "rows": [] })),
    };
    let cfg = lock(&state.config).clone();
    let region = cfg.region.as_ref().and_then(parse_region);
    // Factorul de conversie fizic->CSS trebuie sa fie DPI-ul REAL al monitorului pe care sta
    // overlay-ul (CSS top = y_fizic / k). NU folosim ow.scale_factor() ca sursa principala:
    // Tauri/tao poate pastra o valoare veche (ex. 1.0 dupa schimbarea scaling-ului Windows in
    // timpul rularii sau la ferestrele create ascunse), in timp ce WebView2 redeseneaza deja la
    // 1.25 -> barele aluneca in jos proportional cu y (si legenda acopera ultimul rand).
    // Win32 GetDpiForMonitor intoarce DPI-ul curent, la fel ca window.devicePixelRatio din overlay.
    let overlay_center = ow.outer_position().ok().and_then(|p| {
        ow.outer_size().ok().map(|s| (p.x + s.width as i32 / 2, p.y + s.height as i32 / 2))
    });
    let anchor = overlay_center
        .or_else(|| region.map(|(x, y, w, h)| (x + w, y + h / 2)))
        .unwrap_or((0, 0));
    let mut k = monitor_scale_at(app, anchor.0, anchor.1);
    if !(k > 0.0) {
        k = ow.scale_factor().unwrap_or(0.0);
    }
    if !(k > 0.0) {
        k = lock(&state.rt).last_capture_k;
    }
    if !(k > 0.0) {
        k = 1.0;
    }
    let rows = payload.get("rows").and_then(Value::as_array).cloned().unwrap_or_default();
    let sig = json!([
        k,
        payload.get("pricesStale").and_then(Value::as_bool).unwrap_or(false),
        cfg.min_divine,
        cfg.hide_names,
        payload.get("rowWarning").and_then(Value::as_bool).unwrap_or(false),
        rows.iter()
            .map(|x| json!([
                x.get("displayName").cloned().unwrap_or(Value::Null),
                x.get("name").cloned().unwrap_or(Value::Null),
                x.get("y").cloned().unwrap_or(Value::Null),
                x.get("dispUnit").cloned().unwrap_or(Value::Null),
                x.get("dispTotal").cloned().unwrap_or(Value::Null),
                x.get("trend").cloned().unwrap_or(Value::Null),
                x.get("trendPct").cloned().unwrap_or(Value::Null),
                x.get("tier").cloned().unwrap_or(Value::Null),
                x.get("icon").cloned().unwrap_or(Value::Null),
            ]))
            .collect::<Vec<_>>()
    ])
    .to_string();
    {
        let mut rt = lock(&state.rt);
        if rt.last_overlay_sig == sig {
            return;
        }
        rt.last_overlay_sig = sig;
    }
    if let Some((bx, by, bw, _bh)) = region {
        let kk = if k > 0.0 { k } else { 1.0 };
        let max_y = rows.iter().map(|x| x.get("y").and_then(Value::as_f64).unwrap_or(0.0)).fold(0.0_f64, f64::max);
        let max_h_phys = screen::work_area_at(bx + 10, by + 10)
            .map(|(_x, wy, _w, wh)| ((wy + wh - by) as f64).max(300.0 * kk))
            .unwrap_or(1200.0 * kk);
        // +150 CSS px sub ultimul rand: loc pentru legenda (4 linii) fara sa acopere ultima bara
        let h_css = (max_y / kk + 150.0).max(140.0).min(max_h_phys / kk);
        let h_phys = (h_css * kk).round().max(1.0) as u32;
        let target_w = (win::OVERLAY_STRIP * kk).round().max(1.0) as u32;
        if let Ok(sz) = ow.inner_size() {
            if sz.width != target_w || (sz.height as f64 - h_phys as f64).abs() > 12.0 * kk {
                let _ = ow.set_size(tauri::PhysicalSize::new(target_w, h_phys));
            }
        }
        let _ = ow.set_position(tauri::PhysicalPosition::new(bx + bw, by));
    }
    let mut ev = payload;
    if let Some(o) = ev.as_object_mut() {
        o.insert("scale".into(), json!(k));
        o.insert("minDivine".into(), json!(cfg.min_divine));
        o.insert("hideNames".into(), json!(cfg.hide_names));
    }
    let _ = ow.emit("scan", ev);
}

/// Re-trimite overlay-ului ultimul payload (dupa creare fereastra / schimbare prag).
pub fn resend_overlay(app: &AppHandle, state: &AppState) {
    send_overlay(app, state, None);
}

/// Re-pretuieste randurile deja afisate dupa refresh-ul preturilor (fara captura/OCR).
pub fn reprice_and_broadcast(app: &AppHandle, state: &AppState) {
    let (rows, fetched_at, stale, empty) = {
        let pc = lock(&state.prices);
        let mut rt = lock(&state.rt);
        let (ui_lang, game_lang) = {
            let c = lock(&state.config);
            (c.lang.clone(), rt.game_lang.clone())
        };
        let mut rows = rt.last_rows.clone();
        for r in rows.iter_mut() {
            price_row(r, &pc, &ui_lang, &game_lang);
        }
        rt.last_scan_prices_at = pc.fetched_at;
        if rows.is_empty() {
            return;
        }
        rt.last_rows = rows.clone();
        (rows, pc.fetched_at, pc.stale, pc.is_empty())
    };
    let payload = json!({
        "rows": rows,
        "at": now_ms(),
        "pricesAt": if fetched_at == 0 { Value::Null } else { json!(fetched_at) },
        "pricesStale": stale,
        "pricesEmpty": empty,
    });
    broadcast(app, state, &payload);
}

/// Numele afisate in UI se traduc imediat dupa schimbarea limbii UI.
pub fn relocalize_and_broadcast(app: &AppHandle, state: &AppState) {
    let (rows, fetched_at, stale, empty) = {
        let pc = lock(&state.prices);
        let mut rt = lock(&state.rt);
        let (ui_lang, game_lang) = {
            let c = lock(&state.config);
            (c.lang.clone(), rt.game_lang.clone())
        };
        let mut rows = rt.last_rows.clone();
        for r in rows.iter_mut() {
            let dn = data::ui_name_of(r, &ui_lang, &game_lang);
            if let Some(o) = r.as_object_mut() {
                o.insert("displayName".into(), json!(dn));
            }
        }
        if rows.is_empty() {
            return;
        }
        rt.last_rows = rows.clone();
        (rows, pc.fetched_at, pc.stale, pc.is_empty())
    };
    let payload = json!({
        "rows": rows,
        "at": now_ms(),
        "pricesAt": if fetched_at == 0 { Value::Null } else { json!(fetched_at) },
        "pricesStale": stale,
        "pricesEmpty": empty,
    });
    broadcast(app, state, &payload);
}

pub fn reset_poll(state: &AppState) {
    let mut rt = lock(&state.rt);
    rt.last_poll_at = Some(Instant::now());
}

/// O tura de scanare (doScan + runScan). `force=true` reface OCR-ul chiar daca imaginea e identica.
pub fn run_scan_sync(app: &AppHandle, state: &AppState, force: bool) -> Value {
    let (ui_lang, game_lang) = {
        let cfg = lock(&state.config).clone();
        (cfg.lang.clone(), current_game_lang(state))
    };
    {
        let mut rt = lock(&state.rt);
        if rt.scanning {
            let rows = rt.last_rows.clone();
            return json!({ "rows": rows, "at": now_ms(), "busy": true });
        }
        rt.scanning = true;
        rt.last_poll_at = Some(Instant::now());
    }
    let _guard = ScanGuard(state);

    let mut r = do_scan(app, state, force, &ui_lang, &game_lang);
    let sum = {
        let s = lock(&state.session);
        serde_json::to_value(session::summary(&s)).unwrap_or(Value::Null)
    };
    if let Some(o) = r.as_object_mut() {
        o.insert("session".into(), sum);
    }
    let unchanged = r.get("unchanged").and_then(Value::as_bool).unwrap_or(false);
    if !unchanged {
        // nu re-trimitem catre UI daca tot ce se afiseaza e identic (aceleasi randuri, preturi, sesiune)
        let sig = json!([
            r.get("rows"),
            r.get("pricesAt"),
            r.get("pricesStale"),
            r.get("pricesEmpty"),
            r.get("rowWarning"),
            r.get("panelMissing"),
            r.get("error"),
            r.get("errorKey"),
            r.get("session"),
        ])
        .to_string();
        let changed = {
            let mut rt = lock(&state.rt);
            if rt.last_broadcast_sig == sig {
                false
            } else {
                rt.last_broadcast_sig = sig;
                true
            }
        };
        if changed {
            broadcast(app, state, &r);
        }
    }
    // Scroll rapid: cand randurile se schimba, mai facem un scan dupa ~700ms.
    let sig = {
        let rows = r.get("rows").and_then(Value::as_array).cloned().unwrap_or_default();
        serde_json::to_string(
            &rows
                .iter()
                .map(|x| json!([x.get("name").cloned().unwrap_or(Value::Null), x.get("y").cloned().unwrap_or(Value::Null), x.get("qty").cloned().unwrap_or(Value::Null)]))
                .collect::<Vec<_>>(),
        )
        .unwrap_or_default()
    };
    let overlay_on = lock(&state.config).overlay;
    let has_rows = r.get("rows").and_then(Value::as_array).map(|a| !a.is_empty()).unwrap_or(false);
    let has_err = r.get("error").and_then(Value::as_str).map(|s| !s.is_empty()).unwrap_or(false);
    {
        let mut rt = lock(&state.rt);
        if sig != rt.last_rows_sig {
            rt.last_rows_sig = sig;
            if overlay_on && has_rows && !has_err {
                rt.next_due = Some(Instant::now() + Duration::from_millis(700));
            }
        }
    }
    r
}

fn do_scan(app: &AppHandle, state: &AppState, force: bool, ui_lang: &str, game_lang_in: &str) -> Value {
    let cfg = lock(&state.config).clone();
    if lock(&state.rt).select_open {
        log("doScan: selectOpen, skipped");
        return json!({ "rows": [], "error": Value::Null });
    }
    let Some(region_v) = cfg.region.clone() else {
        log("doScan: no region");
        return json!({ "rows": [], "error": Value::Null, "errorKey": "err.noRegion" });
    };
    let Some((rx, ry, rw, rh)) = parse_region(&region_v) else {
        return json!({ "rows": [], "error": Value::Null, "errorKey": "err.noRegion" });
    };

    // captura regiunii (pixeli fizici)
    let shot = match screen::capture_rect(rx, ry, rw, rh) {
        Ok(s) => s,
        Err(e) => return json!({ "rows": [], "error": e }),
    };
    let sf = monitor_scale_at(app, rx + rw / 2, ry + rh / 2);
    lock(&state.rt).last_capture_k = sf;

    // limba jocului se poate schimba din joc (configul PoE2) - o recitim la fiecare scan in modul auto
    let mut game_lang = game_lang_in.to_string();
    let mut lang_changed = false;
    if cfg.game_lang == "auto" {
        if let Some(c) = data::detect_client_lang() {
            if c != game_lang {
                log(&format!("names: limba jocului (config joc) = {c}"));
                game_lang = c;
                lang_changed = true;
                let mut rt = lock(&state.rt);
                rt.game_lang = game_lang.clone();
                rt.last_scan_hash = None;
            }
        }
    }

    let (prices_at, stale, empty) = price_summary_fields(state);
    let skip_ocr = {
        let rt = lock(&state.rt);
        !force
            && rt.last_scan_hash.as_deref() == Some(shot.bgra.as_slice())
            && rt.last_scan_lang == game_lang
            && rt.last_scan_prices_at == prices_at.unwrap_or(0)
    };
    if skip_ocr {
        let rows = lock(&state.rt).last_rows.clone();
        return json!({
            "rows": rows,
            "at": now_ms(),
            "pricesAt": if prices_at.is_none() { Value::Null } else { json!(prices_at) },
            "pricesStale": stale,
            "pricesEmpty": empty,
            "unchanged": true,
        });
    }

    log("doScan: START");
    let ocr_res = ocr::recognize_bgra(&shot.bgra, shot.width, shot.height, &game_lang);
    log(&format!(
        "doScan: OCR result ok={} engine={} lines={}",
        ocr_res.ok,
        ocr_res.engine,
        ocr_res.lines.len()
    ));
    if !ocr_res.ok {
        let err = ocr_res.error.unwrap_or_else(|| "OCR error".to_string());
        log(&format!("doScan: OCR error {err}"));
        return json!({ "rows": [], "error": err });
    }
    let lines: Vec<LineInput> = ocr_res
        .lines
        .iter()
        .filter(|l| !l.text.trim().is_empty())
        .map(|l| LineInput { text: l.text.trim().to_string(), x: l.x, y: l.y, x2: l.x2, y2: l.y2 })
        .collect();
    let line_texts: Vec<String> = lines.iter().map(|l| l.text.clone()).collect();
    lock(&state.rt).last_ocr_lines = line_texts.clone();

    // "auto": daca UI-ul nu e limba jocului, recunoastem limba dupa numele citite
    if cfg.game_lang == "auto" {
        if let Some((guess, score)) = detect_game_lang(&line_texts) {
            if guess != game_lang {
                log(&format!("names: limba jocului detectata din OCR = {guess} ({score} nume)"));
                game_lang = guess.clone();
                lang_changed = true;
                let mut rt = lock(&state.rt);
                rt.game_lang = guess;
            }
        }
    }

    // GATE de panou: titlul "Runeshape Combinations" SAU minim 2 randuri cunoscute
    let known = data::known_rewards();
    let translate = |s: &str| data::localized_to_english(s, &game_lang);
    let on_panel = rows::panel_detected(&lines, Some(known), Some(&translate));
    if !on_panel {
        let (has_rows, miss_count) = {
            let rt = lock(&state.rt);
            (!rt.last_rows.is_empty(), rt.panel_miss_count)
        };
        let prices_at_num = prices_at.unwrap_or(0);
        if has_rows && miss_count < 1 {
            {
                let mut rt = lock(&state.rt);
                rt.panel_miss_count += 1;
                rt.last_scan_hash = None;
                rt.last_scan_lang = game_lang.clone();
                rt.last_scan_prices_at = prices_at_num;
                rt.next_due = Some(Instant::now() + Duration::from_millis(300));
            }
            log("doScan: panel anchor missing (retrying before clearing)");
            let rows = lock(&state.rt).last_rows.clone();
            return json!({
                "rows": rows,
                "at": now_ms(),
                "pricesAt": if prices_at.is_none() { Value::Null } else { json!(prices_at) },
                "pricesStale": stale,
                "pricesEmpty": empty,
                "unchanged": true,
            });
        }
        {
            let mut s = lock(&state.session);
            *s = session::panel_missing(&s, now_ms());
        }
        {
            let mut rt = lock(&state.rt);
            rt.panel_miss_count = 0;
            rt.last_rows = Vec::new();
            rt.overlay_y.clear();
            rt.last_broadcast_sig.clear();
            rt.last_scan_hash = if lang_changed { None } else { Some(shot.bgra.clone()) };
            rt.last_scan_lang = game_lang.clone();
            rt.last_scan_prices_at = prices_at_num;
        }
        log("doScan: panel anchor MISSING (not on Runeshaping) -> clearing");
        return json!({
            "rows": [],
            "at": now_ms(),
            "pricesAt": if prices_at.is_none() { Value::Null } else { json!(prices_at) },
            "pricesStale": stale,
            "pricesEmpty": empty,
            "panelMissing": true,
        });
    }
    lock(&state.rt).panel_miss_count = 0;

    let parsed = rows::parse_lines(&lines);
    let mut kept: Vec<Value> = {
        let pc = lock(&state.prices);
        let mut kept = Vec::new();
        let mut filtered = 0usize;
        for r in parsed {
            let mut v = json!({
                "qty": r.qty,
                "name": r.name,
                "raw": r.raw,
                "explicit": r.explicit,
                "y": r.y,
            });
            let priced = price_row(&mut v, &pc, ui_lang, &game_lang);
            if !priced && !r.explicit {
                filtered += 1;
                continue;
            }
            kept.push(v);
        }
        log(&format!(
            "doScan: rows={} (filtered {})",
            kept.len(),
            filtered
        ));
        kept
    };
    // Ordine stabila sus->jos (dupa Y), apoi suprimam jitter-ul mic de Y (hover/click in joc sau
    // fluctuatii OCR): daca acelasi rand are in scanul anterior o pozitie la <= 20 px fizici,
    // pastram pozitia veche. Asa barele overlay-ului nu mai aluneca la fiecare miscare a mouse-ului.
    kept.sort_by(|a, b| {
        let ya = a.get("y").and_then(Value::as_f64).unwrap_or(0.0);
        let yb = b.get("y").and_then(Value::as_f64).unwrap_or(0.0);
        ya.partial_cmp(&yb).unwrap_or(std::cmp::Ordering::Equal)
    });
    {
        let mut rt = lock(&state.rt);
        let prev = std::mem::take(&mut rt.overlay_y);
        let mut next: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
        let mut occ: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for r in kept.iter_mut() {
            let base = r
                .get("matchedName")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .or_else(|| r.get("name").and_then(Value::as_str))
                .unwrap_or("")
                .to_string();
            let n = occ.entry(base.clone()).or_insert(0);
            *n += 1;
            let key = format!("{base}#{n}");
            let y = r.get("y").and_then(Value::as_f64).unwrap_or(0.0);
            let stable = match prev.get(&key) {
                Some(py) if (y - *py).abs() <= 20.0 => *py,
                _ => y,
            };
            next.insert(key, stable);
            if let Some(o) = r.as_object_mut() {
                o.insert("y".into(), json!(stable));
            }
        }
        rt.overlay_y = next;
    }

    let ys: Vec<f64> = kept.iter().map(|r| r.get("y").and_then(Value::as_f64).unwrap_or(0.0)).collect();
    let gap = rows::find_row_gaps(&ys, sf);
    if gap.warning {
        log(&format!("doScan: row gap warning (posibil rand sarit de OCR): {}", gap.gaps));
    }
    let prices_at_num = prices_at.unwrap_or(0);
    {
        let mut rt = lock(&state.rt);
        rt.last_rows = kept.clone();
        rt.last_scan_hash = if lang_changed { None } else { Some(shot.bgra.clone()) };
        rt.last_scan_lang = game_lang.clone();
        rt.last_scan_prices_at = prices_at_num;
    }

    // SESIUNE: doar itemele noi fata de scanul anterior intra in total
    let session_rows: Vec<SessionRow> = kept.iter().map(SessionRow::from_value).collect();
    let (added, auto_reset) = {
        let mut s = lock(&state.session);
        let res = session::add_rows(&s, &session_rows, now_ms());
        *s = res.state;
        (res.added, res.auto_reset)
    };
    if added > 0 || auto_reset {
        let snap = lock(&state.session).clone();
        let _ = session::save_session(&state.session_path(), &snap);
    }

    // ALERTA SONORA: item nou cu valoare >= pragul ales
    let alert_min = if cfg.alert_min > 0.0 { cfg.alert_min } else { 1.0 };
    let mut high_now: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut new_high = 0usize;
    {
        let prev = lock(&state.rt).last_alert_keys.clone();
        for r in &kept {
            let total = r.get("totalDivine").and_then(Value::as_f64).unwrap_or(0.0);
            if total >= alert_min {
                let key = r
                    .get("matchedName")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .or_else(|| r.get("name").and_then(Value::as_str))
                    .unwrap_or("")
                    .to_lowercase();
                high_now.insert(key.clone());
                if !prev.contains(&key) {
                    new_high += 1;
                }
            }
        }
    }
    lock(&state.rt).last_alert_keys = high_now;
    if cfg.sound_alert && new_high > 0 {
        log(&format!("alert: new items >= {alert_min} div: {new_high}"));
        let _ = app.emit("alert", json!({ "count": new_high, "min": alert_min }));
    }

    json!({
        "rows": kept,
        "at": now_ms(),
        "pricesAt": if prices_at.is_none() { Value::Null } else { json!(prices_at) },
        "pricesStale": stale,
        "pricesEmpty": empty,
        "rowWarning": gap.warning,
    })
}

/// Bucla de polling (inlocuieste setInterval-ul din Electron): 3s cu overlay pornit,
/// 30s in fundal; plus re-scan rapid dupa scroll / confirmare miss de panou.
pub fn spawn_poll(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(120));
        let state = app.state::<AppState>();
        let due = {
            let mut rt = lock(&state.rt);
            if rt.select_open || rt.scanning {
                false
            } else {
                let now = Instant::now();
                let mut due = false;
                if let Some(t) = rt.next_due {
                    if now >= t {
                        rt.next_due = None;
                        due = true;
                    }
                }
                let (has_region, overlay) = {
                    let c = lock(&state.config);
                    (c.region.is_some(), c.overlay)
                };
                if has_region {
                    let interval = if overlay { Duration::from_secs(3) } else { Duration::from_secs(30) };
                    match rt.last_poll_at {
                        None => rt.last_poll_at = Some(now),
                        Some(t) if now.duration_since(t) >= interval => {
                            rt.last_poll_at = Some(now);
                            due = true;
                        }
                        _ => {}
                    }
                }
                due
            }
        };
        if due {
            let _ = run_scan_sync(&app, &state, false);
        }
    });
}


