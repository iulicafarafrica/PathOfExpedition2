//! Comenzile IPC (echivalentul handlerelor `ipcMain.handle` din main.js).
use crate::data;
use crate::logbuf::{self, log};
use crate::ocr;
use crate::scan;
use crate::screen;
use crate::state::{lock, AppState};
use crate::windows;
use poe_core::config::{self, Config};
use poe_core::names;
use poe_core::planner::{self, Recipe};
use poe_core::prices::{ExchangeRates, PriceCache, PriceEntry};
use poe_core::rows::{self, DisplayBox, LineInput};
use poe_core::update::{self, Asset};
use poe_core::{guard, net, overlaystyle, prices, session, text};
use serde_json::{json, Value};
use std::io::Write;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State, Webview, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_aptabase::EventTracker;
use tauri_plugin_opener::OpenerExt;

const GITHUB_REPO: &str = "iulicafarafrica/PathOfExpedition2";

// ---------- helpers ----------

/// Defense in depth: capabilities limiteaza deja ce pagini pot apela IPC; verificam si URL-ul.
fn trusted(webview: &Webview) -> bool {
    webview.url().map(|u| guard::is_trusted_url(u.as_str())).unwrap_or(false)
}

fn mutate(state: &AppState, f: impl FnOnce(&mut Config)) -> Value {
    let snapshot = {
        let mut c = lock(&state.config);
        f(&mut c);
        c.normalize();
        c.clone()
    };
    match config::save(&state.config_path(), &snapshot) {
        Ok(()) => json!({ "ok": true }),
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    }
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn telemetry_on(state: &AppState) -> bool {
    lock(&state.config).telemetry
}

/// Opt-out pentru statisticile anonime (Aptabase). Implicit PORNIT: se trimit doar evenimente
/// anonime din backend (fara date personale, fara continut de joc). Cand utilizatorul scoate
/// bifa, flush-uim ce era deja in coada, apoi nu mai trimitem nimic.
#[tauri::command]
pub fn set_telemetry(on: bool, app: AppHandle, state: State<'_, AppState>) -> Value {
    if !on && telemetry_on(&state) {
        app.flush_events_blocking();
    }
    let r = mutate(&state, |c| {
        c.telemetry = on;
        c.telemetry_consent = 1;
    });
    if r.get("ok").and_then(Value::as_bool) == Some(true) {
        json!({ "ok": true, "telemetry": on })
    } else {
        r
    }
}

fn session_summary(state: &AppState) -> Value {
    let s = lock(&state.session);
    serde_json::to_value(session::summary(&s)).unwrap_or(Value::Null)
}

fn save_session_state(state: &AppState) {
    let s = lock(&state.session).clone();
    let _ = session::save_session(&state.session_path(), &s);
}

pub async fn refresh_leagues(state: &AppState) -> Vec<String> {
    let fetched: Option<Value> = async {
        let r = state.http.get(prices::NINJA_INDEX).send().await.ok()?;
        if !r.status().is_success() {
            return None;
        }
        r.json::<Value>().await.ok()
    }
    .await;
    let list = prices::normalize_leagues(fetched.as_ref());
    *lock(&state.leagues) = list.clone();
    list
}

struct Release {
    latest: String,
    url: String,
    assets: Vec<Asset>,
}

async fn fetch_release(state: &AppState) -> Result<Option<Release>, String> {
    let r = state
        .http
        .get(format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest"))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if r.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !r.status().is_success() {
        return Err(format!("HTTP {}", r.status()));
    }
    let j: Value = r.json().await.map_err(|e| e.to_string())?;
    let latest = j["tag_name"].as_str().or_else(|| j["name"].as_str()).unwrap_or("").to_string();
    let assets: Vec<Asset> = j["assets"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| {
                    let name = x["name"].as_str()?.to_string();
                    let lower = name.to_ascii_lowercase();
                    // `.sig` e pastrat in lista ca sa putem gasi semnatura asset-ului ales
                    // (pick_asset alege oricum doar `.exe`).
                    if !lower.ends_with(".exe") && !lower.ends_with(".sig") {
                        return None;
                    }
                    Some(Asset {
                        name,
                        url: x["browser_download_url"].as_str()?.to_string(),
                        size: x["size"].as_u64().unwrap_or(0),
                        sha256: x["digest"]
                            .as_str()
                            .map(|d| d.trim_start_matches("sha256:").to_ascii_lowercase()),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(Some(Release { latest, url: j["html_url"].as_str().unwrap_or("").to_string(), assets }))
}

fn safe_file_name(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ' ') { c } else { '_' })
        .collect()
}

// ---------- config / ligi ----------

#[tauri::command]
pub fn get_config(app: AppHandle, state: State<'_, AppState>) -> Value {
    let cfg = lock(&state.config).clone();
    let mut v = serde_json::to_value(&cfg).unwrap_or_else(|_| json!({}));
    if let Some(o) = v.as_object_mut() {
        o.insert("version".into(), json!(app.package_info().version.to_string()));
        o.insert("availableLeagues".into(), json!(lock(&state.leagues).clone()));
        o.insert("portable".into(), json!(false));
        // (Guide dezactivat ca in Electron 1.6.3/1.6.4 - GUIDE_ENABLED=false)
        o.insert("guideEnabled".into(), json!(false));
        let pc = lock(&state.prices);
        o.insert("pricesAt".into(), if pc.fetched_at == 0 { Value::Null } else { json!(pc.fetched_at) });
        o.insert("pricesStale".into(), json!(pc.stale));
        o.insert("pricesEmpty".into(), json!(pc.is_empty()));
        drop(pc);
        o.insert("session".into(), session_summary(&state));
    }
    v
}

#[tauri::command]
pub async fn set_league(league: String, app: AppHandle, state: State<'_, AppState>) -> Result<Value, String> {
    if !lock(&state.leagues).contains(&league) {
        return Ok(json!({ "ok": false, "error": "unknown league" }));
    }
    let prev = lock(&state.config).league.clone();
    let saved = mutate(&state, |c| c.league = league.clone());
    if saved.get("ok").and_then(Value::as_bool) != Some(true) {
        return Ok(saved);
    }
    if prev != league {
        let has_run = {
            let s = lock(&state.session);
            s.count > 0 || s.total_divine > 0.0
        };
        if has_run {
            let sum = {
                let mut s = lock(&state.session);
                let res = session::reset(&s, now_ms());
                *s = res.state;
                serde_json::to_value(session::summary(&s)).unwrap_or(Value::Null)
            };
            save_session_state(&state);
            let _ = app.emit("session", sum);
        }
    }
    log(&format!("set-league: {league}"));
    let _ = refresh_prices_inner(&app, &state).await;
    if lock(&state.config).region.is_some() {
        let app2 = app.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || {
            let st = app2.state::<AppState>();
            scan::run_scan_sync(&app2, &st, false);
        })
        .await;
    }
    Ok(json!({ "ok": true, "league": league }))
}

#[tauri::command]
pub fn set_sound_alert(on: bool, state: State<'_, AppState>) -> Value {
    let r = mutate(&state, |c| c.sound_alert = on);
    let min = lock(&state.config).alert_min;
    if r.get("ok").and_then(Value::as_bool) == Some(true) {
        lock(&state.rt).last_alert_keys.clear(); // re-armam: la urmatorul scan evaluam ce e pe ecran
        json!({ "ok": true, "on": on, "min": min })
    } else {
        r
    }
}
#[tauri::command]
pub fn set_alert_min(value: f64, state: State<'_, AppState>) -> Value {
    let v = if config::ALERT_MIN_CHOICES.contains(&value) { value } else { 1.0 };
    let r = mutate(&state, |c| c.alert_min = v);
    if r.get("ok").and_then(Value::as_bool) == Some(true) {
        lock(&state.rt).last_alert_keys.clear(); // prag nou -> reevaluam itemele de pe ecran
        json!({ "ok": true, "min": lock(&state.config).alert_min })
    } else {
        r
    }
}
#[tauri::command]
pub fn set_hide_names(on: bool, app: AppHandle, state: State<'_, AppState>) -> Value {
    let r = mutate(&state, |c| c.hide_names = on);
    if r.get("ok").and_then(Value::as_bool) == Some(true) {
        scan::resend_overlay(&app, &state);
        json!({ "ok": true, "hideNames": on })
    } else {
        r
    }
}
#[tauri::command]
pub fn set_min_value(value: f64, app: AppHandle, state: State<'_, AppState>) -> Value {
    let v = if value.is_finite() && value > 0.0 { value } else { 0.0 };
    let r = mutate(&state, |c| c.min_divine = v);
    if r.get("ok").and_then(Value::as_bool) == Some(true) {
        scan::resend_overlay(&app, &state);
        json!({ "ok": true, "minDivine": v })
    } else {
        r
    }
}
#[tauri::command]
pub fn set_font(font: String, app: AppHandle, state: State<'_, AppState>) -> Value {
    const FONTS: [&str; 11] = ["georgia", "segoe", "cambria", "consolas", "verdana", "tahoma", "trebuchet", "times", "courier", "arial", "norse"];
    let id = if FONTS.contains(&font.as_str()) { font } else { "segoe".into() };
    let r = mutate(&state, |c| c.font = id.clone());
    let saved = lock(&state.config).font.clone();
    if r.get("ok").and_then(Value::as_bool) == Some(true) {
        let _ = app.emit("app-font", saved.clone());
        json!({ "ok": true, "font": saved })
    } else {
        r
    }
}
#[tauri::command]
pub fn set_theme(theme: String, state: State<'_, AppState>) -> Value {
    let id = match theme.as_str() { "dark" | "light" | "parchment" => theme.clone(), _ => "parchment".into() };
    let r = mutate(&state, |c| c.theme = id.clone());
    if r.get("ok").and_then(Value::as_bool) == Some(true) {
        let saved = lock(&state.config).theme.clone();
        json!({ "ok": true, "theme": saved })
    } else {
        r
    }
}
fn valid_lang_code(s: &str) -> bool {
    let mut parts = s.split('-');
    let base = parts.next().unwrap_or("");
    if base.len() != 2 || !base.chars().all(|c| c.is_ascii_lowercase()) {
        return false;
    }
    for p in parts {
        if p.is_empty() || p.len() > 4 || !p.chars().all(|c| c.is_ascii_alphanumeric()) {
            return false;
        }
    }
    true
}
fn push_lang_to_windows(app: &AppHandle, lang: &str) {
    for label in ["overlay", "rune-overlay", "debug"] {
        if let Some(w) = app.get_webview_window(label) {
            let _ = w.emit("app-lang", lang.to_string());
        }
    }
}

#[tauri::command]
pub fn set_lang(lang: String, app: AppHandle, state: State<'_, AppState>) -> Value {
    let code = lang.to_lowercase();
    let r = mutate(&state, |c| {
        if code == "auto" {
            // UI urmeaza limba clientului PoE2; fara config de joc ramane limba curenta
            c.lang_auto = true;
            c.lang = data::detect_client_lang()
                .unwrap_or_else(|| if names::GAME_LANGS.contains(&c.lang.as_str()) { c.lang.clone() } else { "en".into() });
        } else {
            c.lang_auto = false;
            c.lang = if valid_lang_code(&code) { code.clone() } else { "en".into() };
        }
    });
    if r.get("ok").and_then(Value::as_bool) != Some(true) {
        return r;
    }
    // "auto" pentru limba jocului urmeaza limba UI: recalculam si resetam cache-ul OCR
    scan::resolve_and_set_game_lang(&state);
    lock(&state.rt).last_scan_hash = None;
    let (saved_lang, auto) = { let c = lock(&state.config); (c.lang.clone(), c.lang_auto) };
    push_lang_to_windows(&app, &saved_lang);
    // numele deja scanate se traduc imediat (nu asteptam urmatorul scan)
    scan::relocalize_and_broadcast(&app, &state);
    json!({ "ok": true, "lang": saved_lang, "auto": auto })
}
#[tauri::command]
pub fn set_game_lang(lang: String, state: State<'_, AppState>) -> Value {
    let code = lang.to_lowercase();
    let val = if code == "auto" || names::GAME_LANGS.contains(&code.as_str()) { code } else { "auto".into() };
    let r = mutate(&state, |c| c.game_lang = val.clone());
    if r.get("ok").and_then(Value::as_bool) != Some(true) {
        return r;
    }
    let active = scan::resolve_and_set_game_lang(&state);
    {
        let mut rt = lock(&state.rt);
        rt.last_scan_hash = None; // altfel scanul cached nu reface OCR-ul in noua limba
        rt.ocr_langs = Some(ocr::available_languages());
    }
    let ocr_ok = if active == "en" { true } else { ocr::is_installed(&active) };
    json!({ "ok": true, "gameLang": val, "active": active, "ocr": ocr_ok })
}
#[tauri::command]
pub fn set_overlay_style(patch: Value, persist: Option<bool>, app: AppHandle, state: State<'_, AppState>) -> Value {
    let style = if patch.is_null() {
        overlaystyle::normalize(&json!({}))
    } else {
        let base = lock(&state.config).overlay_style.clone();
        overlaystyle::patch(&base, &patch)
    };
    let style_val = serde_json::to_value(&style).unwrap_or_else(|_| json!({}));
    let saved = {
        let mut c = lock(&state.config);
        c.overlay_style = style_val.clone();
        if persist == Some(true) { Some(c.clone()) } else { None }
    };
    if let Some(snapshot) = saved {
        let _ = config::save(&state.config_path(), &snapshot);
    }
    let _ = app.emit("app-overlay-style", style_val.clone());
    json!({ "ok": true, "style": style_val })
}

// ---------- linkuri externe ----------

#[tauri::command]
pub fn open_external(url: String, webview: Webview, app: AppHandle) -> Value {
    if !trusted(&webview) || !net::is_external_allowed(&url) {
        return json!({ "ok": false, "error": "refused" });
    }
    match app.opener().open_url(url, None::<&str>) {
        Ok(()) => json!({ "ok": true }),
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    }
}

// ---------- update (verificat) ----------

#[tauri::command]
pub async fn check_update(app: AppHandle, state: State<'_, AppState>) -> Result<Value, String> {
    let current = app.package_info().version.to_string();
    match fetch_release(&state).await {
        Err(e) => Ok(json!({ "ok": false, "error": e })),
        Ok(None) => Ok(json!({ "ok": true, "updateAvailable": false, "reason": "no-releases" })),
        Ok(Some(r)) => Ok(json!({
            "ok": true,
            "current": current,
            "latest": r.latest,
            "updateAvailable": update::is_newer(&r.latest, &current),
            "releaseUrl": r.url,
            "assetName": update::pick_asset(&r.assets).map(|a| a.name.clone()),
        })),
    }
}

/// Descarcare -> verificare (host/size/SHA-256 + semnatura Minisign) ->
/// scriere intr-un director temporar NOU (nu o cale predictibila) -> re-verificare -> lansare.
#[tauri::command]
pub async fn do_update(webview: Webview, app: AppHandle, state: State<'_, AppState>) -> Result<Value, String> {
    if !trusted(&webview) {
        return Ok(json!({ "ok": false, "error": "refused" }));
    }
    let run = async {
        let release = fetch_release(&state).await?.ok_or("No releases")?;
        let current = app.package_info().version.to_string();
        if !update::is_newer(&release.latest, &current) {
            return Err("No update available".to_string());
        }
        let asset = update::pick_asset(&release.assets).ok_or("No downloadable asset")?.clone();
        update::check_asset_meta(&asset).map_err(|e| e.to_string())?;
        let sig_asset = update::find_signature_asset(&release.assets, &asset)
            .ok_or_else(|| update::UpdateError::NoSignature.to_string())?
            .clone();
        update::check_signature_meta(&sig_asset).map_err(|e| e.to_string())?;

        let resp = state.http.get(&asset.url).send().await.map_err(|e| e.to_string())?;
        if !resp.status().is_success() {
            return Err(format!("Download failed (HTTP {})", resp.status()));
        }
        let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
        let sha = update::verify_asset(&asset, &bytes).map_err(|e| e.to_string())?;

        // Semnatura Minisign (`.sig` din acelasi release, verificata cu cheia publica din binar).
        let sig_resp = state.http.get(&sig_asset.url).send().await.map_err(|e| e.to_string())?;
        if !sig_resp.status().is_success() {
            return Err(format!("Signature download failed (HTTP {})", sig_resp.status()));
        }
        let sig_bytes = sig_resp.bytes().await.map_err(|e| e.to_string())?;
        if sig_bytes.len() as u64 != sig_asset.size || sig_bytes.len() as u64 > update::MAX_SIGNATURE_BYTES {
            return Err(update::UpdateError::BadSignature.to_string());
        }
        let sig_text = std::str::from_utf8(&sig_bytes).map_err(|_| update::UpdateError::BadSignature.to_string())?;
        update::verify_update_signature(sig_text, &bytes).map_err(|e| e.to_string())?;

        let dir = tempfile::Builder::new().prefix("poe-update-").tempdir().map_err(|e| e.to_string())?.keep();
        let dest = dir.join(safe_file_name(&asset.name));
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&dest).map_err(|e| e.to_string())?;
        f.write_all(&bytes).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
        drop(f);

        // re-verificare imediat inainte de lansare (reduce fereastra TOCTOU): SHA-256 + semnatura
        let on_disk = std::fs::read(&dest).map_err(|e| e.to_string())?;
        update::verify_asset(&asset, &on_disk).map_err(|e| e.to_string())?;
        update::verify_update_signature(sig_text, &on_disk).map_err(|e| e.to_string())?;
        if telemetry_on(&state) {
            let _ = app.track_event(
                "update_started",
                Some(json!({ "version": release.latest, "from": current })),
            );
        }
        app.opener().open_path(dest.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true, "name": asset.name, "sha256": sha, "signed": true, "mode": "installer" }))
    };
    Ok(match run.await {
        Ok(v) => v,
        Err(e) => json!({ "ok": false, "error": e }),
    })
}

// ---------- preturi (poe.ninja: descarcare + potrivire + cache cu rate) ----------

async fn fetch_overview(http: &reqwest::Client, url: &str) -> Option<Value> {
    let r = http
        .get(url)
        .header("Accept", "application/json")
        .header("Referer", "https://poe.ninja/poe2/")
        .send()
        .await
        .ok()?;
    if !r.status().is_success() {
        return None;
    }
    r.json::<Value>().await.ok()
}

/// O runda de 6 requesturi (o categorie fiecare), in paralel, pentru o liga.
async fn fetch_league_entries(state: &AppState, league: &str) -> (Vec<PriceEntry>, usize, ExchangeRates) {
    let http = state.http.clone();
    let lg = league.to_string();
    let handles: Vec<_> = prices::NINJA_TYPES
        .iter()
        .map(|kind| {
            let http = http.clone();
            let url = prices::overview_url(&lg, kind);
            tauri::async_runtime::spawn(async move { fetch_overview(&http, &url).await })
        })
        .collect();
    let mut entries: Vec<PriceEntry> = Vec::new();
    let mut ok_count = 0usize;
    let mut rates = ExchangeRates::default();
    for h in handles {
        if let Ok(Some(v)) = h.await {
            ok_count += 1;
            let parsed = prices::parse_overview(&v);
            if let Some(r) = parsed.rates {
                if r.exalted.is_some() {
                    rates.exalted = r.exalted;
                }
                if r.chaos.is_some() {
                    rates.chaos = r.chaos;
                }
            }
            entries.extend(parsed.entries);
        }
    }
    (entries, ok_count, rates)
}

fn price_summary(cache: &PriceCache) -> Value {
    json!({
        "ok": true,
        "count": cache.len(),
        "at": if cache.fetched_at == 0 { Value::Null } else { json!(cache.fetched_at) },
        "stale": cache.stale,
        "empty": cache.is_empty(),
    })
}

fn current_price_summary(state: &AppState) -> Value {
    let c = lock(&state.prices);
    price_summary(&c)
}

/// Backoff pentru poe.ninja cand refresh-ul esueaza (total sau partial): 15 min, 30 min, apoi 60 min.
fn price_backoff_delay(streak: u32) -> Duration {
    let mins: u64 = match streak {
        0 | 1 => 15,
        2 => 30,
        _ => 60,
    };
    Duration::from_secs(mins * 60)
}

/// Retine rezultatul ultimei incercari: succes complet -> reset; esec -> programeaza urmatorul retry automat.
fn note_price_result(state: &AppState, all_ok: bool) {
    let mut rt = lock(&state.rt);
    if all_ok {
        rt.price_fail_streak = 0;
        rt.price_next_retry = None;
    } else {
        rt.price_fail_streak = rt.price_fail_streak.saturating_add(1);
        rt.price_next_retry = Some(Instant::now() + price_backoff_delay(rt.price_fail_streak));
    }
}

/// Fetch + potrivire + fallback ligi sparse + snapshot atomic. Emite evenimentul "prices".
/// La esec (sau raspuns partial de la poe.ninja) programeaza un backoff: 15/30/60 min.
pub async fn refresh_prices_inner(app: &AppHandle, state: &AppState) -> Value {
    let seq = state.price_fetch_seq.fetch_add(1, Ordering::SeqCst) + 1;
    let league = lock(&state.config).league.clone();
    // folosit si pentru debounce-ul butonului manual (refresh_prices)
    lock(&state.rt).last_price_attempt = Some(Instant::now());
    let superseded = |state: &AppState| {
        seq != state.price_fetch_seq.load(Ordering::SeqCst) || lock(&state.config).league != league
    };

    let (entries, ok_count, rates) = fetch_league_entries(state, &league).await;
    if superseded(state) {
        return current_price_summary(state);
    }
    let mut cache = PriceCache::from_entries(entries, rates.clone(), &league, 0);
    let mut all_ok = ok_count == prices::NINJA_TYPES.len();

    let fb_league = prices::price_fallback_league(&league, cache.len());
    if fb_league != league && ok_count == prices::NINJA_TYPES.len() {
        let (fb_entries, fb_ok, fb_rates) = fetch_league_entries(state, &fb_league).await;
        if superseded(state) {
            return current_price_summary(state);
        }
        all_ok = all_ok && fb_ok == prices::NINJA_TYPES.len();
        let fb_cache = PriceCache::from_entries(fb_entries, fb_rates.clone(), &fb_league, 0);
        if fb_cache.len() > cache.len() {
            cache = fb_cache;
        }
    }
    if superseded(state) {
        return current_price_summary(state);
    }

    if cache.is_empty() {
        note_price_result(state, false);
        if let Some(snap) = prices::load_snapshot(&state.prices_path(), &league) {
            let at = snap.fetched_at;
            *lock(&state.prices) = snap;
            let sum = current_price_summary(state);
            let _ = app.emit("prices", json!({ "at": if at == 0 { Value::Null } else { json!(at) }, "stale": true, "empty": false }));
            return sum;
        }
        *lock(&state.prices) = PriceCache::default();
        let _ = app.emit("prices", json!({ "at": Value::Null, "stale": false, "empty": true }));
        return current_price_summary(state);
    }

    let at = now_ms();
    cache.fetched_at = at;
    cache.stale = false;
    cache.rates = ExchangeRates {
        exalted: cache.rates.exalted.filter(|v| v.is_finite() && *v > 0.0),
        chaos: cache.rates.chaos.filter(|v| v.is_finite() && *v > 0.0),
    };
    let count = cache.len();
    *lock(&state.prices) = cache.clone();
    let _ = prices::save_snapshot(&state.prices_path(), &league, &cache);
    note_price_result(state, all_ok);
    let _ = app.emit("prices", json!({ "at": at, "stale": false, "empty": false }));
    json!({ "ok": true, "count": count, "at": at, "stale": false, "empty": false })
}

#[tauri::command]
pub async fn refresh_prices(app: AppHandle, state: State<'_, AppState>) -> Result<Value, String> {
    // debounce: click-urile repetate in mai putin de 5s nu mai trimit alte cereri catre poe.ninja
    let too_soon = {
        let rt = lock(&state.rt);
        rt.last_price_attempt.map(|t| t.elapsed() < Duration::from_secs(5)).unwrap_or(false)
    };
    let r = if too_soon {
        current_price_summary(&state)
    } else {
        refresh_prices_inner(&app, &state).await
    };
    // re-pretuieste randurile deja afisate, fara o noua captura OCR
    let app2 = app.clone();
    let _ = tauri::async_runtime::spawn_blocking(move || {
        let st = app2.state::<AppState>();
        scan::reprice_and_broadcast(&app2, &st);
    })
    .await;
    Ok(r)
}

// ---------- overlay-uri ----------

#[tauri::command]
pub async fn toggle_overlay(on: bool, app: AppHandle, state: State<'_, AppState>) -> Result<Value, String> {
    if !on {
        let saved = mutate(&state, |c| c.overlay = false);
        if saved.get("ok").and_then(Value::as_bool) != Some(true) {
            return Ok(saved);
        }
        if telemetry_on(&state) {
            let _ = app.track_event("overlay_toggled", Some(json!({ "on": "false" })));
        }
        windows::close_overlay(&app, "overlay");
        {
            let mut rt = lock(&state.rt);
            rt.last_overlay_sig.clear();
            rt.overlay_y.clear();
            rt.last_broadcast_sig.clear();
        }
        scan::reset_poll(&state);
        return Ok(json!({ "ok": true, "on": false }));
    }
    let cfg = lock(&state.config).clone();
    let Some(b) = windows::overlay_bounds(&app, &cfg) else {
        return Ok(json!({ "ok": false, "on": false, "error": "Set a region first (Select region)." }));
    };
    {
        let mut rt = lock(&state.rt);
        rt.last_overlay_sig.clear();
        rt.overlay_y.clear();
    }
    if app.get_webview_window("overlay").is_some() {
        windows::place_overlay(&app, "overlay", b);
        windows::show_overlay(&app, "overlay");
    } else if let Err(e) = windows::create_overlay(&app, "overlay", "overlay.html", b) {
        return Ok(json!({ "ok": false, "on": false, "error": e }));
    } else {
        // pagina are nevoie de putin timp sa se incarce: dupa ~900ms re-trimitem
        // ultimul payload (fortat), ca overlay-ul sa apara chiar daca primul scan l-a ratat
        let app2 = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(900));
            let st = app2.state::<AppState>();
            lock(&st.rt).last_overlay_sig.clear();
            scan::resend_overlay(&app2, &st);
        });
    }
    let saved = mutate(&state, |c| c.overlay = true);
    if saved.get("ok").and_then(Value::as_bool) != Some(true) {
        return Ok(saved);
    }
    if telemetry_on(&state) {
        let _ = app.track_event("overlay_toggled", Some(json!({ "on": "true" })));
    }
    scan::reset_poll(&state);
    lock(&state.rt).next_due = Some(Instant::now());
    Ok(json!({ "ok": true, "on": true }))
}

#[tauri::command]
pub async fn toggle_rune_overlay(on: bool, app: AppHandle, state: State<'_, AppState>) -> Result<Value, String> {
    if !on {
        let saved = mutate(&state, |c| c.rune_overlay = false);
        if saved.get("ok").and_then(Value::as_bool) != Some(true) {
            return Ok(saved);
        }
        if telemetry_on(&state) {
            let _ = app.track_event("rune_overlay_toggled", Some(json!({ "on": "false" })));
        }
        windows::close_overlay(&app, "rune-overlay");
        let _ = app.emit("rune-overlay-state", false);
        return Ok(json!({ "ok": true, "on": false }));
    }
    let cfg = lock(&state.config).clone();
    let Some(b) = windows::rune_overlay_bounds(&app, &cfg) else {
        return Ok(json!({ "ok": false, "on": false, "error": "Set the rune region first." }));
    };
    if app.get_webview_window("rune-overlay").is_some() {
        windows::place_overlay(&app, "rune-overlay", b);
        windows::show_overlay(&app, "rune-overlay");
    } else if let Err(e) = windows::create_overlay(&app, "rune-overlay", "runeoverlay.html", b) {
        return Ok(json!({ "ok": false, "on": false, "error": e }));
    }
    let saved = mutate(&state, |c| c.rune_overlay = true);
    if saved.get("ok").and_then(Value::as_bool) != Some(true) {
        return Ok(saved);
    }
    if telemetry_on(&state) {
        let _ = app.track_event("rune_overlay_toggled", Some(json!({ "on": "true" })));
    }
    let _ = app.emit("rune-overlay-state", true);
    Ok(json!({ "ok": true, "on": true }))
}

// ---------- sesiune / planner ----------

#[tauri::command]
pub fn reset_session(app: AppHandle, state: State<'_, AppState>) -> Value {
    let at = now_ms();
    let (sum, run) = {
        let mut s = lock(&state.session);
        let res = session::reset(&s, at);
        let run = serde_json::to_value(&res.run).unwrap_or(Value::Null);
        *s = res.state;
        let sum = serde_json::to_value(session::summary(&s)).unwrap_or(Value::Null);
        (sum, run)
    };
    save_session_state(&state);
    let _ = app.emit("session", sum.clone());
    json!({ "ok": true, "session": sum, "run": run })
}

#[tauri::command]
pub fn planner_data() -> Value {
    let db = data::planner_db();
    let runes = serde_json::to_value(&db.runes).unwrap_or_else(|_| json!([]));
    let chase = serde_json::to_value(planner::list_chase(&db.recipes)).unwrap_or_else(|_| json!([]));
    let recipes = serde_json::to_value(planner::list_recipes(&db.recipes, &db.rune_map)).unwrap_or_else(|_| json!([]));
    json!({ "ok": true, "runes": runes, "chase": chase, "recipes": recipes })
}

/// Imbogateste o reteta cu textele afisate in UI (aceeasi logica din main.js "plan-recipes"):
/// disp/dispUnit/dispCost/dispNet/netPos.
fn enrich_recipe(rec: planner::RecipeDecorated, rates: &ExchangeRates) -> Value {
    let disp = if rec.priced {
        Some(prices::display_price(rec.value, "auto", rates).text)
    } else if let Some(src) = &rec.src {
        let per_div = match src.cur.as_deref() {
            Some("divine") => Some(1.0),
            Some("exalted") => rates.exalted.filter(|r| *r > 0.0),
            Some("chaos") => rates.chaos.filter(|r| *r > 0.0),
            _ => None,
        };
        match per_div {
            Some(per) => Some(format!("~{}", prices::display_price(src.value / per, "auto", rates).text)),
            None => Some(format!("{} {}", src.value, src.cur.as_deref().unwrap_or(""))),
        }
    } else {
        None
    };
    let disp_unit = rec.unit_value.filter(|_| rec.priced).map(|u| prices::display_price(u, "auto", rates).text);
    let disp_cost = rec.cost.map(|c| prices::display_price(c, "auto", rates).text);
    let disp_net = rec.net.map(|n| prices::display_price(n.abs(), "auto", rates).text);
    let net_pos = rec.net.map(|n| n >= 0.0);
    let mut v = serde_json::to_value(&rec).unwrap_or_else(|_| json!({}));
    if let Some(o) = v.as_object_mut() {
        o.insert("disp".into(), json!(disp));
        o.insert("dispUnit".into(), json!(disp_unit));
        o.insert("dispCost".into(), json!(disp_cost));
        o.insert("dispNet".into(), json!(disp_net));
        o.insert("netPos".into(), json!(net_pos));
    }
    v
}

#[tauri::command]
pub fn plan_recipes(runes: Value, state: State<'_, AppState>) -> Value {
    let list: Vec<String> = runes
        .as_array()
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).take(64).collect())
        .unwrap_or_default();
    let db = data::planner_db();
    let (exact, contains, advice, rates) = {
        let pc = lock(&state.prices);
        let rates = pc.rates.clone();
        let price_of = |name: &str, _rec: &Recipe| pc.lookup(name, true).map(|m| m.entry.price);
        let res = planner::match_recipes(&list, &db.recipes, &db.rune_map, Some(&price_of));
        let advice = planner::propagate_advice(&list, &db.rune_map);
        (res.exact, res.contains, advice, rates)
    };
    let exact: Vec<Value> = exact.into_iter().map(|r| enrich_recipe(r, &rates)).collect();
    let contains: Vec<Value> = contains.into_iter().take(30).map(|r| enrich_recipe(r, &rates)).collect();
    let advice = serde_json::to_value(&advice).unwrap_or_else(|_| json!({ "good": [], "bad": [] }));
    json!({ "ok": true, "exact": exact, "contains": contains, "advice": advice })
}

// ---------- scanare / OCR / regiuni ----------

struct Busy<'a>(&'a AppState);
impl Drop for Busy<'_> {
    fn drop(&mut self) {
        lock(&self.0.rt).scanning = false;
    }
}

fn begin_busy(state: &AppState) -> bool {
    let mut rt = lock(&state.rt);
    if rt.scanning || rt.select_open {
        false
    } else {
        rt.scanning = true;
        true
    }
}

#[tauri::command]
pub async fn scan_now(app: AppHandle) -> Result<Value, String> {
    let app2 = app.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        let st = app2.state::<AppState>();
        scan::run_scan_sync(&app2, &st, true)
    })
    .await;
    Ok(match res {
        Ok(v) => v,
        Err(e) => json!({ "rows": [], "error": format!("scan failed: {e}") }),
    })
}

#[tauri::command]
pub fn check_ocr() -> Value {
    let (engine, langs) = ocr::health();
    json!({ "ok": true, "engine": engine, "langs": langs })
}

#[tauri::command]
pub async fn open_debug(app: AppHandle) -> Value {
    if let Some(w) = app.get_webview_window("debug") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return json!({ "ok": true });
    }
    match WebviewWindowBuilder::new(&app, "debug", WebviewUrl::App("debug.html".into()))
        .title("Debug - Path of Expedition")
        .inner_size(720.0, 520.0)
        .additional_browser_args(windows::BROWSER_ARGS)
        .on_navigation(|url| windows::allowed_navigation(url))
        .on_new_window(|_url, _features| tauri::webview::NewWindowResponse::Deny)
        .build()
    {
        Ok(_) => json!({ "ok": true }),
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    }
}

#[tauri::command]
pub fn get_debug(since: Option<f64>, state: State<'_, AppState>) -> Value {
    let since = since.unwrap_or(0.0).max(0.0) as u64;
    let rt = lock(&state.rt);
    let ocr_lines = rt.last_ocr_lines.clone();
    drop(rt);
    let (league, region, prices_at) = {
        let c = lock(&state.config);
        let pc = lock(&state.prices);
        (c.league.clone(), c.region.clone().unwrap_or(Value::Null), pc.fetched_at)
    };
    logbuf::debug_payload(since, &ocr_lines, &league, &region, prices_at)
}

const LEAGUE_SLUGS: [(&str, &str); 8] = [
    ("Conquerors of Wraeclast", "conquerorsofwraeclast"),
    ("HC Conquerors of Wraeclast", "conquerorsofwraeclasthc"),
    ("Forbidden Rites", "forbiddenrites"),
    ("HC Forbidden Rites", "forbiddenriteshc"),
    ("Runes of Aldur", "runesofaldur"),
    ("HC Runes of Aldur", "runesofaldurhc"),
    ("Hardcore", "hardcore"),
    ("Standard", "standard"),
];

fn category_slug(cat: &str) -> Option<&'static str> {
    match cat {
        "Currency" => Some("currency"),
        "Runes" => Some("runes"),
        "UncutGems" => Some("uncut-gems"),
        "Verisium" => Some("verisium"),
        "Expedition" => Some("expedition"),
        "Ritual" => Some("omens"),
        _ => None,
    }
}

/// Pagina itemului pe poe.ninja (URL construit aici din componente validate).
#[tauri::command]
pub fn open_item(row: Value, app: AppHandle, state: State<'_, AppState>) -> Value {
    let leagues = lock(&state.leagues).clone();
    let cfg_league = lock(&state.config).league.clone();
    let league = row
        .get("league")
        .and_then(Value::as_str)
        .filter(|l| leagues.iter().any(|x| x == l))
        .map(str::to_string)
        .unwrap_or(cfg_league);
    let cat = row.get("category").and_then(Value::as_str).and_then(category_slug);
    let raw = row
        .get("matchedName")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .or_else(|| row.get("name").and_then(Value::as_str))
        .unwrap_or("");
    let slug = text::name_slug(raw);
    let ls = LEAGUE_SLUGS.iter().find(|(name, _)| *name == league).map(|(_, s)| *s);
    let url = match (ls, cat) {
        (Some(ls), Some(cs)) if !slug.is_empty() => Some(format!("https://poe.ninja/poe2/economy/{ls}/{cs}/{slug}")),
        _ => None,
    };
    if let Some(u) = &url {
        if net::is_external_allowed(u) {
            let _ = app.opener().open_url(u.clone(), None::<&str>);
        }
    }
    json!({ "url": url })
}

fn test_region_sync(app: &AppHandle) -> Value {
    let state = app.state::<AppState>();
    let cfg = lock(&state.config).clone();
    let Some(region_v) = cfg.region.as_ref() else {
        return json!({ "ok": false, "errorKey": "err.noRegion" });
    };
    let Some((rx, ry, rw, rh)) = scan::parse_region(region_v) else {
        return json!({ "ok": false, "errorKey": "err.noRegion" });
    };
    if !begin_busy(&state) {
        return json!({ "ok": false, "error": "busy" });
    }
    let _g = Busy(&state);
    let shot = match screen::capture_rect(rx, ry, rw, rh) {
        Ok(s) => s,
        Err(e) => return json!({ "ok": false, "error": e }),
    };
    if shot.width == 0 || shot.height == 0 {
        return json!({ "ok": false, "error": "empty capture" });
    }
    let k = scan::monitor_scale_at(app, rx + rw / 2, ry + rh / 2);
    let game_lang = scan::current_game_lang(&state);
    let res = ocr::recognize_bgra(&shot.bgra, shot.width, shot.height, &game_lang);
    if !res.ok {
        return json!({ "ok": false, "error": res.error.unwrap_or_else(|| "OCR error".into()) });
    }
    let lines: Vec<LineInput> = res
        .lines
        .iter()
        .filter(|l| !l.text.trim().is_empty())
        .map(|l| LineInput { text: l.text.trim().to_string(), x: l.x, y: l.y, x2: l.x2, y2: l.y2 })
        .collect();
    let png = screen::png_data_url(&shot);
    let (rows_json, gap_warning) = {
        let pc = lock(&state.prices);
        let all = rows::parse_lines(&lines);
        let mut out = Vec::new();
        let mut ys = Vec::new();
        for r in &all {
            let mut v = json!({ "qty": r.qty, "name": r.name, "raw": r.raw, "explicit": r.explicit, "y": r.y });
            scan::price_row(&mut v, &pc, &cfg.lang, &game_lang);
            ys.push(r.y);
            let name = v
                .get("matchedName")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| r.name.clone());
            let disp = v.get("display").and_then(|d| d.get("text")).and_then(Value::as_str).map(str::to_string);
            out.push(json!({
                "qty": r.qty,
                "name": name,
                "rawName": r.name,
                "y": r.y.round() as i64,
                "explicit": r.explicit,
                "disp": disp,
            }));
        }
        let gap = rows::find_row_gaps(&ys, k);
        (out, gap.warning)
    };
    let known = data::known_rewards();
    let translate = |s: &str| data::localized_to_english(s, &game_lang);
    let panel_ok = rows::panel_detected(&lines, Some(known), Some(&translate));
    let title_found = lines.iter().any(|l| rows::panel_anchor_matches(&l.text));
    json!({
        "ok": true,
        "dataUrl": png,
        "width": shot.width,
        "height": shot.height,
        "scale": k,
        "lines": lines.iter().map(|l| json!({ "text": l.text, "y": l.y.round() as i64, "x": l.x.round() as i64 })).collect::<Vec<_>>(),
        "rows": rows_json,
        "panelDetected": panel_ok,
        "titleFound": title_found,
        "gapWarning": gap_warning,
    })
}

#[tauri::command]
pub async fn test_region(app: AppHandle) -> Result<Value, String> {
    let res = tauri::async_runtime::spawn_blocking(move || test_region_sync(&app)).await;
    Ok(res.unwrap_or_else(|e| json!({ "ok": false, "error": format!("{e}") })))
}

fn detect_region_sync(app: &AppHandle) -> Value {
    let state = app.state::<AppState>();
    let cfg = lock(&state.config).clone();
    if !begin_busy(&state) {
        return json!({ "ok": false, "error": "busy" });
    }
    let _g = Busy(&state);
    let all = app.available_monitors().unwrap_or_default();
    if all.is_empty() {
        return json!({ "ok": false, "errorKey": "prices.autoRegionFailed" });
    }
    // Ordine: monitorul regiunii salvate -> monitorul ferestrei jocului (daca e deschis)
    // -> monitorul cursorului -> primary -> restul. Incercam fiecare pana gasim panoul.
    fn mkey(m: &tauri::Monitor) -> (i32, i32, u32, u32) {
        let p = m.position();
        let s = m.size();
        (p.x, p.y, s.width, s.height)
    }
    fn push_monitor(order: &mut Vec<tauri::Monitor>, m: Option<tauri::Monitor>) {
        if let Some(m) = m {
            let k = mkey(&m);
            if !order.iter().any(|x| mkey(x) == k) {
                order.push(m);
            }
        }
    }
    let mut order: Vec<tauri::Monitor> = Vec::new();
    if let Some(rv) = &cfg.region {
        if let Some((x, y, w, h)) = scan::parse_region(rv) {
            push_monitor(&mut order, app.monitor_from_point((x + w / 2) as f64, (y + h / 2) as f64).ok().flatten());
        }
    }
    if let Some((gx, gy, gw, gh)) = screen::game_window_rect() {
        push_monitor(&mut order, app.monitor_from_point((gx + gw / 2) as f64, (gy + gh / 2) as f64).ok().flatten());
    }
    if let Ok(p) = app.cursor_position() {
        push_monitor(&mut order, app.monitor_from_point(p.x, p.y).ok().flatten());
    }
    push_monitor(&mut order, app.primary_monitor().ok().flatten());
    for m in all {
        push_monitor(&mut order, Some(m));
    }

    let game_lang = scan::current_game_lang(&state);
    let known = data::known_rewards();
    let translate = |s: &str| data::localized_to_english(s, &game_lang);
    let mut last_err = "noAnchor".to_string();
    for mon in order {
        let mp = *mon.position();
        let ms = *mon.size();
        let sf = if mon.scale_factor() > 0.0 { mon.scale_factor() } else { 1.0 };
        let shot = match screen::capture_rect(mp.x, mp.y, ms.width as i32, ms.height as i32) {
            Ok(s) => s,
            Err(e) => {
                last_err = e;
                continue;
            }
        };
        let res = ocr::recognize_bgra(&shot.bgra, shot.width, shot.height, &game_lang);
        if !res.ok {
            last_err = res.error.unwrap_or_else(|| "OCR error".into());
            continue;
        }
        let lines: Vec<LineInput> = res
            .lines
            .iter()
            .filter(|l| !l.text.trim().is_empty())
            .map(|l| LineInput { text: l.text.trim().to_string(), x: l.x, y: l.y, x2: l.x2, y2: l.y2 })
            .collect();
        let disp = DisplayBox { x: 0.0, y: 0.0, width: ms.width as f64 / sf, height: ms.height as f64 / sf };
        let det = rows::detect_region_from_lines(&lines, &disp, sf, Some(known), Some(&translate));
        if !det.ok {
            last_err = det.error.unwrap_or_default();
            log(&format!("detect-region: monitor {}x{}@({},{}) failed: {}", ms.width, ms.height, mp.x, mp.y, last_err));
            continue;
        }
        let r = det.region.unwrap();
        let px = mp.x + (r.x * sf).round() as i32;
        let py = mp.y + (r.y * sf).round() as i32;
        let pw = (r.width * sf).round().max(1.0) as i32;
        let ph = (r.height * sf).round().max(1.0) as i32;
        let region = windows::region_json(px, py, pw, ph);
        let saved = mutate(&state, |c| c.region = Some(region.clone()));
        if saved.get("ok").and_then(Value::as_bool) != Some(true) {
            return json!({ "ok": false, "errorKey": "prices.autoRegionFailed", "error": saved });
        }
        {
            let mut rt = lock(&state.rt);
            rt.last_scan_hash = None;
            rt.last_overlay_sig.clear();
            rt.overlay_y.clear();
            rt.last_broadcast_sig.clear();
            rt.last_rows_sig.clear();
            rt.panel_miss_count = 0;
        }
        log(&format!("detect-region: region {region} rows={} title={}", det.rows, det.title));
        let cfg2 = lock(&state.config).clone();
        if app.get_webview_window("overlay").is_some() {
            if let Some(b) = windows::overlay_bounds(app, &cfg2) {
                windows::place_overlay(app, "overlay", b);
                windows::show_overlay(app, "overlay");
            }
        }
        scan::reset_poll(&state);
        return json!({ "ok": true, "region": region, "rows": det.rows, "title": det.title });
    }
    log(&format!("detect-region: failed {last_err}"));
    let key = if last_err == "noAnchor" { "prices.autoRegionNoPanel" } else { "prices.autoRegionFailed" };
    json!({ "ok": false, "errorKey": key })
}

#[tauri::command]
pub async fn detect_region(app: AppHandle) -> Result<Value, String> {
    let res = tauri::async_runtime::spawn_blocking(move || detect_region_sync(&app)).await;
    Ok(res.unwrap_or_else(|e| json!({ "ok": false, "errorKey": "prices.autoRegionFailed", "error": format!("{e}") })))
}

// ---------- selectarea regiunii (fereastra "select") ----------

pub fn finish_select(app: &AppHandle, region: Option<Value>) {
    let state = app.state::<AppState>();
    let tx = {
        let mut rt = lock(&state.rt);
        rt.select_open = false;
        rt.select_tx.take()
    };
    if let Some(w) = app.get_webview_window("select") {
        let _ = w.destroy();
    }
    let cfg = lock(&state.config).clone();
    if cfg.overlay {
        windows::show_overlay(app, "overlay");
    }
    if cfg.rune_overlay {
        windows::show_overlay(app, "rune-overlay");
    }
    if let Some(tx) = tx {
        let _ = tx.send(region);
    }
}

/// Esc / Alt+F4 / X pe fereastra de selectie: nu lasam selectOpen=true si overlay-urile ascunse.
pub fn on_select_window_closed(app: &AppHandle) {
    let state = app.state::<AppState>();
    let pending = lock(&state.rt).select_tx.is_some();
    if pending {
        log("region selection cancelled");
        finish_select(app, None);
    } else {
        lock(&state.rt).select_open = false;
        let cfg = lock(&state.config).clone();
        if cfg.overlay {
            windows::show_overlay(app, "overlay");
        }
        if cfg.rune_overlay {
            windows::show_overlay(app, "rune-overlay");
        }
    }
}

async fn select_region_flow(app: AppHandle, kind: &'static str) -> Value {
    let state = app.state::<AppState>();
    let (tx, rx) = tokio::sync::oneshot::channel();
    {
        let mut rt = lock(&state.rt);
        if rt.select_open {
            return Value::Null;
        }
        rt.select_open = true;
        rt.select_kind = kind.to_string();
        rt.select_tx = Some(tx);
    }
    windows::hide_overlay(&app, "overlay");
    windows::hide_overlay(&app, "rune-overlay");
    if let Some(old) = app.get_webview_window("select") {
        let _ = old.destroy();
    }
    let built = WebviewWindowBuilder::new(&app, "select", WebviewUrl::App("select.html".into()))
        .title("Select region")
        .inner_size(500.0, 350.0)
        .position(100.0, 100.0)
        .decorations(false)
        .resizable(true)
        .always_on_top(true)
        .additional_browser_args(windows::BROWSER_ARGS)
        .on_navigation(|url| windows::allowed_navigation(url))
        .on_new_window(|_url, _features| tauri::webview::NewWindowResponse::Deny)
        .build();
    if let Err(e) = built {
        log(&format!("select window error: {e}"));
        finish_select(&app, None);
        return Value::Null;
    }
    log(&format!("{kind} region selection started"));
    match rx.await {
        Ok(Some(region)) => region,
        _ => Value::Null,
    }
}

#[tauri::command]
pub async fn select_region(app: AppHandle) -> Value {
    select_region_flow(app, "scan").await
}

#[tauri::command]
pub async fn select_rune_region(app: AppHandle) -> Value {
    select_region_flow(app, "rune").await
}

/// Apelata din fereastra "select" (Enter): geometria reala a ferestrei, in pixeli fizici.
#[tauri::command]
pub fn region_selected(webview: Webview, _region: Option<Value>, app: AppHandle) -> Value {
    if webview.label() != "select" {
        log("region-selected refused: untrusted sender");
        return Value::Null;
    }
    let Some(sel) = app.get_webview_window("select") else { return Value::Null };
    let (Ok(pos), Ok(size)) = (sel.outer_position(), sel.inner_size()) else { return Value::Null };
    if size.width < 40 || size.height < 30 {
        log("region rejected: invalid geometry");
        finish_select(&app, None);
        return Value::Null;
    }
    let state = app.state::<AppState>();
    let kind = lock(&state.rt).select_kind.clone();
    let region = windows::region_json(pos.x, pos.y, size.width as i32, size.height as i32);
    log(&format!("{kind} region-selected: {region}"));
    let saved = if kind == "rune" {
        mutate(&state, |c| c.rune_region = Some(region.clone()))
    } else {
        mutate(&state, |c| c.region = Some(region.clone()))
    };
    if saved.get("ok").and_then(Value::as_bool) != Some(true) {
        finish_select(&app, None);
        return Value::Null;
    }
    let cfg = lock(&state.config).clone();
    if kind == "rune" {
        if app.get_webview_window("rune-overlay").is_some() {
            if let Some(b) = windows::rune_overlay_bounds(&app, &cfg) {
                windows::place_overlay(&app, "rune-overlay", b);
            }
        }
    } else {
        if app.get_webview_window("overlay").is_some() {
            if let Some(b) = windows::overlay_bounds(&app, &cfg) {
                windows::place_overlay(&app, "overlay", b);
            }
        }
        {
            let mut rt = lock(&state.rt);
            rt.last_scan_hash = None;
            rt.last_overlay_sig.clear();
            rt.overlay_y.clear();
            rt.last_broadcast_sig.clear();
            rt.panel_miss_count = 0;
        }
        scan::reset_poll(&state);
    }
    finish_select(&app, Some(region));
    Value::Null
}

// ---------- rune reader (captura pentru template-matching in renderer) ----------

fn capture_runes_sync(app: &AppHandle) -> Value {
    let state = app.state::<AppState>();
    let cfg = lock(&state.config).clone();
    let Some(rv) = cfg.rune_region.as_ref() else {
        return json!({ "ok": false, "error": "Set the rune region first." });
    };
    let Some((rx, ry, rw, rh)) = scan::parse_region(rv) else {
        return json!({ "ok": false, "error": "Set the rune region first." });
    };
    match screen::capture_rect(rx, ry, rw, rh) {
        Ok(shot) => json!({
            "ok": true,
            "dataUrl": screen::png_data_url(&shot),
            "width": shot.width,
            "height": shot.height,
            "scale": scan::monitor_scale_at(app, rx + rw / 2, ry + rh / 2),
        }),
        Err(e) => json!({ "ok": false, "error": e }),
    }
}

fn rune_frame_sync(app: &AppHandle) -> Value {
    let state = app.state::<AppState>();
    let cfg = lock(&state.config).clone();
    let Some(rv) = cfg.rune_region.as_ref() else {
        return json!({ "ok": false, "error": "Set the rune region first." });
    };
    let Some((rx, ry, rw, rh)) = scan::parse_region(rv) else {
        return json!({ "ok": false, "error": "Set the rune region first." });
    };
    let is_game = screen::foreground_info().map(|f| screen::is_game_window(&f)).unwrap_or(false);
    if !is_game {
        return json!({ "ok": true, "isGame": false });
    }
    match screen::capture_rect(rx, ry, rw, rh) {
        Ok(shot) => json!({
            "ok": true,
            "isGame": true,
            "dataUrl": screen::png_data_url(&shot),
            "width": shot.width,
            "height": shot.height,
            "scale": scan::monitor_scale_at(app, rx + rw / 2, ry + rh / 2),
        }),
        Err(e) => json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
pub async fn capture_runes(app: AppHandle) -> Result<Value, String> {
    let res = tauri::async_runtime::spawn_blocking(move || capture_runes_sync(&app)).await;
    Ok(res.unwrap_or_else(|e| json!({ "ok": false, "error": format!("{e}") })))
}

#[tauri::command]
pub async fn rune_frame(app: AppHandle) -> Result<Value, String> {
    let res = tauri::async_runtime::spawn_blocking(move || rune_frame_sync(&app)).await;
    Ok(res.unwrap_or_else(|e| json!({ "ok": false, "error": format!("{e}") })))
}
