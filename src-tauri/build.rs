// Lista de comenzi IPC. Fiecare comanda primeste automat o permisiune `allow-<nume-cu-liniute>`,
// pe care o acordam pe fereastra in `capabilities/*.json` (rezolva auditul #6: allowlist pe fereastra).
const COMMANDS: &[&str] = &[
    "get_config", "set_league", "open_external", "open_item", "open_debug", "get_debug",
    "check_ocr", "check_update", "do_update", "scan_now", "toggle_overlay",
    "set_sound_alert", "set_alert_min", "set_hide_names", "set_min_value", "set_overlay_style",
    "reset_session", "set_font", "set_theme", "set_lang", "set_game_lang",
    "select_region", "test_region", "detect_region", "refresh_prices",
    "planner_data", "plan_recipes", "capture_runes", "rune_frame",
    "select_rune_region", "toggle_rune_overlay", "region_selected", "set_telemetry",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("tauri build failed");
}
