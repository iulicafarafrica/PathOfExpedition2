#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod data;
mod logbuf;
mod ocr;
mod scan;
mod screen;
mod state;
mod windows;

use state::AppState;
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager};
use tauri_plugin_aptabase::EventTracker;

/// Cheia publica Aptabase (proiect "Path of expedition", regiune EU).
/// Evenimentele pleaca doar din Rust (renderer-ul nu are permisiunea aptabase),
/// anonim: fara date de joc/cont, fara IP stocat in clar.
const APTABASE_KEY: &str = "A-EU-4396984393";

fn save_main_bounds(app: &tauri::AppHandle) {
    let Some(w) = app.get_webview_window("main") else { return };
    if w.is_minimized().unwrap_or(false) {
        return; // nu suprascriem geometria buna cu pozitia de fereastra minimizata
    }
    let (Ok(pos), Ok(size)) = (w.outer_position(), w.inner_size()) else { return };
    if size.width < 200 || size.height < 150 || pos.x < -30_000 || pos.y < -30_000 {
        return;
    }
    let state = app.state::<AppState>();
    let snapshot = {
        let mut c = state::lock(&state.config);
        c.window = Some(serde_json::json!({
            "x": pos.x, "y": pos.y, "width": size.width, "height": size.height
        }));
        c.clone()
    };
    let _ = poe_core::config::save(&state.config_path(), &snapshot);
}

fn main() {
    tauri::Builder::default()
        // single-instance trebuie inregistrat primul
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        // analytics privacy-first (Aptabase): doar evenimente din backend-ul Rust
        .plugin(tauri_plugin_aptabase::Builder::new(APTABASE_KEY).build())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let mut cfg = poe_core::config::load(&dir.join("config.json"));
            // overlay-urile NU pornesc automat la lansare (ca in Electron): la fiecare
            // start incep OPRITE, ca sa nu apara peste joc fara sa fie cerute explicit.
            cfg.overlay = false;
            cfg.rune_overlay = false;
            // UI "auto": porneste direct in limba clientului de joc (configul PoE2)
            if cfg.lang_auto {
                if let Some(c) = data::detect_client_lang() {
                    cfg.lang = c;
                }
            }
            cfg.normalize();
            let _ = poe_core::config::save(&dir.join("config.json"), &cfg);
            logbuf::log("=== START ===");
            // fara calea completa in log (nu expunem username-ul local in fisierul de debug)
            logbuf::log("config loaded");

            let main_bounds = windows::saved_main_bounds(&cfg);
            let prices = poe_core::prices::load_snapshot(&dir.join("prices-cache.json"), &cfg.league)
                .unwrap_or_default();
            let session = poe_core::session::load_session(&dir.join("session.json"));
            let http = reqwest::Client::builder()
                .user_agent(format!("PathOfExpedition/{} (desktop app)", app.package_info().version))
                .timeout(Duration::from_secs(20))
                // Request-urile noastre (poe.ninja, GitHub) merg direct, fara proxy din mediu/registru.
                // Feature-ul `system-proxy` e activ in build prin unificarea de features cu
                // tauri-plugin-aptabase (acelasi reqwest 0.13), deci il oprim explicit aici.
                .no_proxy()
                .build()?;
            app.manage(AppState {
                dir,
                config: Mutex::new(cfg),
                leagues: Mutex::new(poe_core::prices::normalize_leagues(None)),
                prices: Mutex::new(prices),
                session: Mutex::new(session),
                rt: Mutex::new(Default::default()),
                price_fetch_seq: AtomicU64::new(0),
                http,
            });

            // fereastra principala (creata in Rust: visible la load, navigation guard, bounds salvate)
            // - dupa `manage`, ca renderer-ul sa gaseasca mereu AppState la primul get_config
            if let Err(e) = windows::build_main(app.handle(), main_bounds) {
                logbuf::log(&format!("main window error: {e}"));
                return Err(e.into());
            }

            // limba jocului (numele localizate + motorul OCR) rezolvata inainte de primul scan
            {
                let state = app.state::<AppState>();
                scan::resolve_and_set_game_lang(&state);
            }

            // Aptabase (doar daca utilizatorul nu a oprit statisticile din Options):
            //  - `app_started` la fiecare pornire (OS + versiunea + limba vin din plugin / props)
            //  - `first_run` = prima pornire vreodata (instalare noua confirmata)
            //  - `app_updated` = prima pornire dupa o versiune noua (update chiar lansat)
            {
                let st = app.state::<AppState>();
                let telemetry = state::lock(&st.config).telemetry;
                if telemetry {
                    let (lang, auto) = {
                        let c = state::lock(&st.config);
                        (c.lang.clone(), c.lang_auto)
                    };
                    let _ = app.track_event(
                        "app_started",
                        Some(serde_json::json!({ "lang": lang, "lang_auto": if auto { "true" } else { "false" } })),
                    );
                    let state_path = st.dir.join("analytics-state.json");
                    let current = app.package_info().version.to_string();
                    let prev_version = std::fs::read_to_string(&state_path)
                        .ok()
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                        .and_then(|v| v.get("lastVersion").and_then(|x| x.as_str()).map(str::to_string));
                    match prev_version.as_deref() {
                        None => {
                            let _ = app.track_event("first_run", Some(serde_json::json!({ "version": current })));
                        }
                        Some(v) if v != current => {
                            let _ = app.track_event(
                                "app_updated",
                                Some(serde_json::json!({ "from": v, "to": current })),
                            );
                        }
                        _ => {}
                    }
                    let data = serde_json::json!({ "lastVersion": current }).to_string();
                    let _ = poe_core::atomic::write_atomic(&state_path, data.as_bytes());
                }
            }

            // ligile din poe.ninja, in fundal (nu blocheaza deschiderea ferestrei)
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let state = handle.state::<AppState>();
                let list = commands::refresh_leagues(&state).await;
                let _ = handle.emit("leagues", list);
            });

            // preturile din poe.ninja, tot in fundal; daca esueaza, ramane snapshot-ul local
            let handle2 = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let state = handle2.state::<AppState>();
                let _ = commands::refresh_prices_inner(&handle2, &state).await;
            });

            // scanarea periodica (3s cu overlay / 30s in fundal)
            scan::spawn_poll(app.handle().clone());

            // sarcini periodice: preturi la 30 min, reincercare stale la 5 min (doar daca backoff-ul
            // poe.ninja o permite: 15/30/60 min dupa esecuri), ligi la 6h
            let ph = app.handle().clone();
            std::thread::spawn(move || {
                let mut mins: u64 = 0;
                loop {
                    std::thread::sleep(Duration::from_secs(60));
                    mins += 1;
                    let state = ph.state::<AppState>();
                    let price_due = |state: &AppState| {
                        let rt = state::lock(&state.rt);
                        rt.price_next_retry.map(|t| Instant::now() >= t).unwrap_or(true)
                    };
                    if mins % 30 == 0 && price_due(&state) {
                        let _ = tauri::async_runtime::block_on(commands::refresh_prices_inner(&ph, &state));
                        logbuf::log("auto-refresh: prices updated");
                    }
                    if mins % 5 == 0 {
                        let stale = {
                            let p = state::lock(&state.prices);
                            p.stale || p.is_empty()
                        };
                        if stale && price_due(&state) {
                            let _ = tauri::async_runtime::block_on(commands::refresh_prices_inner(&ph, &state));
                        }
                    }
                    if mins % 360 == 0 {
                        let list = tauri::async_runtime::block_on(commands::refresh_leagues(&state));
                        let _ = ph.emit("leagues", list);
                    }
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            match (window.label(), event) {
                // salvam geometria ferestrei principale inainte de inchidere (ca Electron)
                ("main", tauri::WindowEvent::CloseRequested { .. }) => {
                    save_main_bounds(window.app_handle());
                }
                // inchiderea ferestrei principale inchide si overlay-urile
                ("main", tauri::WindowEvent::Destroyed) => {
                    window.app_handle().exit(0);
                }
                // fereastra de selectie inchisa (Esc / Alt+F4 / X): deblocam scanarea si re-afisam overlay-urile
                ("select", tauri::WindowEvent::Destroyed) => {
                    commands::on_select_window_closed(window.app_handle());
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config, commands::set_league, commands::open_external,
            commands::open_item, commands::open_debug, commands::get_debug,
            commands::check_ocr, commands::check_update, commands::do_update,
            commands::scan_now, commands::toggle_overlay, commands::set_sound_alert,
            commands::set_alert_min, commands::set_hide_names, commands::set_min_value,
            commands::set_overlay_style, commands::reset_session, commands::set_font,
            commands::set_theme, commands::set_lang, commands::set_game_lang,
            commands::select_region, commands::test_region, commands::detect_region,
            commands::refresh_prices, commands::planner_data, commands::plan_recipes,
            commands::capture_runes, commands::rune_frame, commands::select_rune_region,
            commands::toggle_rune_overlay, commands::region_selected, commands::set_telemetry,
        ])
        .run(tauri::generate_context!())
        .expect("eroare la pornirea aplicatiei");
}
