//! Overlay-urile: transparente, click-through, mereu deasupra, pozitionate in banda
//! din dreapta regiunii (echivalentul overlayWin/runeOverlayWin din main.js).
use crate::scan;
use poe_core::config::Config;
use serde_json::Value;
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const OVERLAY_STRIP: f64 = 420.0; // px DIP de banda libera in dreapta regiunii de preturi
pub const RUNE_OVERLAY_STRIP: f64 = 430.0; // px DIP in dreapta regiunii de rune
/// Limita minima a ferestrei principale (DIP / pixeli logici): 35% din layout-ul de baza 1320x760,
/// aceeasi limita ca MIN_Z din JS (index.js). Sub ea interfata s-ar opri din scalare si ar aparea scroll.
pub const MIN_INNER_W: f64 = 462.0; // 1320 * 0.35
pub const MIN_INNER_H: f64 = 266.0; // 760 * 0.35

/// Argumente WebView2 explicite pentru toate ferestrele: aceleasi default-uri wry 0.58
/// (`msWebOOUI`, `msPdfOOUI` + autoplay pentru alerte audio), dar FARA `msSmartScreenProtection`
/// (SmartScreen-ul WebView2 ramane activ). `additional_browser_args` INLOCUIESTE complet sirul
/// implicit al wry, deci trebuie sa includem explicit si autoplay. Toate webview-urile folosesc
/// acelasi sir (wry cere argumente identice cand impart acelasi data directory).
pub const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI --autoplay-policy=no-user-gesture-required";

/// Best practice Tauri: fereastra poate naviga doar catre paginile noastre locale
/// (aceeasi origine: `tauri://localhost` / `http://tauri.localhost` in release,
/// `http://127.0.0.1:1430` in dev). Orice link extern trece prin `open_external`.
pub fn allowed_navigation(url: &Url) -> bool {
    match url.scheme() {
        "tauri" => url.host_str() == Some("localhost"),
        "about" => true,
        "http" | "https" => match (url.host_str(), url.port()) {
            (Some("tauri.localhost"), None) => true,
            (Some("127.0.0.1" | "localhost"), Some(1430)) => true,
            _ => false,
        },
        _ => false,
    }
}

/// Geometria salvata a ferestrei principale (pixeli fizici), daca e valida.
pub fn saved_main_bounds(cfg: &Config) -> Option<(i32, i32, u32, u32)> {
    let o = cfg.window.as_ref()?.as_object()?;
    let x = o.get("x")?.as_f64()?;
    let y = o.get("y")?.as_f64()?;
    let w = o.get("width")?.as_f64()?;
    let h = o.get("height")?.as_f64()?;
    if !(x.is_finite() && y.is_finite() && w.is_finite() && h.is_finite()) {
        return None;
    }
    Some((x.round() as i32, y.round() as i32, w.round().max(MIN_INNER_W) as u32, h.round().max(MIN_INNER_H) as u32))
}

/// Fereastra principala: creata in Rust ca sa putem pune gramada de bune practici:
/// - `visible(false)` + `show()` doar dupa terminarea incarcarii paginii (fara flash alb);
/// - `background_color` cat mai aproape de tema, pentru orice cadru intermediar;
/// - `on_navigation` / `on_new_window` blocheaza navigarea catre continut strain
///   (altfel o pagina remote ar mosteni API-urile Tauri ale ferestrei);
/// - geometria salvata din ultima sesiune (ca in Electron).
pub fn build_main(app: &AppHandle, bounds: Option<(i32, i32, u32, u32)>) -> Result<WebviewWindow, String> {
    let win = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Path of Expedition")
        .inner_size(1000.0, 760.0)
        // fereastra poate fi micsorata pana la ~35% din layout-ul de baza (1320x760 * 0.35),
        // la fel ca MIN_Z din JS: interfata (butoane, tab-uri, meniuri) se scaleaza uniform ca o poza,
        // fara rearanjare, deci fereastra poate sta si intr-un colt de ecran
        .min_inner_size(MIN_INNER_W, MIN_INNER_H)
        .background_color(tauri::window::Color(17, 24, 39, 255))
        .additional_browser_args(BROWSER_ARGS)
        .visible(false)
        .on_navigation(|url| allowed_navigation(url))
        .on_new_window(|_url, _features| NewWindowResponse::Deny)
        .on_page_load(|w, payload| {
            if let PageLoadEvent::Finished = payload.event() {
                // zoom nativ 1.0; scalarea elastica se face in JS (index.js) raportat la marimea ferestrei,
                // ca layout-ul sa ramana fix (meniurile nu se rearanjeaza) si totul sa se mareasca/micsoreze uniform
                let _ = w.set_zoom(1.0);
                let _ = w.show();
            }
        })
        .build()
        .map_err(|e| e.to_string())?;
    if let Some((x, y, w, h)) = bounds {
        let _ = win.set_position(PhysicalPosition::new(x, y));
        let _ = win.set_size(PhysicalSize::new(w, h));
    }
    // plasa de siguranta: daca evenimentul de load nu vine (ex. eroare de randare), fereastra
    // tot apare dupa 4s in loc sa ramana invizibila
    let app2 = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(4));
        if let Some(w) = app2.get_webview_window("main") {
            if !w.is_visible().unwrap_or(true) {
                let _ = w.show();
            }
        }
    });
    Ok(win)
}

/// Banda overlay-ului de preturi: x = region.x + region.width, y = region.y (pixeli fizici).
pub fn overlay_bounds(app: &AppHandle, cfg: &Config) -> Option<(i32, i32, u32, u32)> {
    let (x, y, w, h) = scan::parse_region(cfg.region.as_ref()?)?;
    let sf = scan::monitor_scale_at(app, x + w / 2, y + h / 2);
    let strip = (OVERLAY_STRIP * sf).round().max(1.0) as u32;
    Some((x.saturating_add(w), y, strip, (h.max(1)) as u32))
}

pub fn rune_overlay_bounds(app: &AppHandle, cfg: &Config) -> Option<(i32, i32, u32, u32)> {
    let (x, y, w, h) = scan::parse_region(cfg.rune_region.as_ref()?)?;
    let sf = scan::monitor_scale_at(app, x + w / 2, y + h / 2);
    let strip = (RUNE_OVERLAY_STRIP * sf).round().max(1.0) as u32;
    let height = ((140.0 * sf).round() as u32).max(h.max(1) as u32);
    Some((x.saturating_add(w), y, strip, height))
}

pub fn create_overlay(app: &AppHandle, label: &str, page: &str, b: (i32, i32, u32, u32)) -> Result<WebviewWindow, String> {
    let (x, y, w, h) = b;
    let win = WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
        .title("Path of Expedition overlay")
        .additional_browser_args(BROWSER_ARGS)
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .focused(false)
        .focusable(false)
        .visible(false)
        .on_navigation(|url| allowed_navigation(url))
        .on_new_window(|_url, _features| NewWindowResponse::Deny)
        .build()
        .map_err(|e| e.to_string())?;
    let _ = win.set_ignore_cursor_events(true); // click-through: jocul ramane jucabil
    let _ = win.set_position(PhysicalPosition::new(x, y));
    let _ = win.set_size(PhysicalSize::new(w.max(1), h.max(1)));
    let _ = win.show();
    Ok(win)
}

pub fn place_overlay(app: &AppHandle, label: &str, b: (i32, i32, u32, u32)) {
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.set_position(PhysicalPosition::new(b.0, b.1));
        let _ = w.set_size(PhysicalSize::new(b.2.max(1), b.3.max(1)));
    }
}

pub fn hide_overlay(app: &AppHandle, label: &str) {
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.hide();
    }
}

pub fn show_overlay(app: &AppHandle, label: &str) {
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.show();
    }
}

pub fn close_overlay(app: &AppHandle, label: &str) {
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.close();
    }
}

/// Helper: regiunea JSON pentru config (pixeli fizici).
pub fn region_json(x: i32, y: i32, width: i32, height: i32) -> Value {
    serde_json::json!({ "x": x, "y": y, "width": width, "height": height })
}
