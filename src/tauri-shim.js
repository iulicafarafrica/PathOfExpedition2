// Pastreaza UI-ul existent neschimbat: reimplementeaza `window.api` (fostul preload.js)
// peste Tauri. Numele comenzilor sunt snake_case; argumentele sunt obiecte numite.
(() => {
  // bundle local minimal (src/tauri-api.bundle.js), nu window.__TAURI__ global
  const T = window.__TAURI_API__;
  const inv = (cmd, args) => T.invoke(cmd, args);
  const on = (event) => (cb) => { T.listen(event, (e) => cb(e.payload)); };

  window.api = {
    getConfig: () => inv("get_config"),
    setLeague: (league) => inv("set_league", { league }),
    openExternal: (url) => inv("open_external", { url }),
    openItem: (row) => inv("open_item", { row }),
    openDebug: () => inv("open_debug"),
    getDebug: (since) => inv("get_debug", { since }),
    checkOcr: () => inv("check_ocr"),
    checkUpdate: () => inv("check_update"),
    doUpdate: () => inv("do_update"),
    scanNow: () => inv("scan_now"),
    toggleOverlay: (on) => inv("toggle_overlay", { on }),
    setSoundAlert: (on) => inv("set_sound_alert", { on }),
    setAlertMin: (value) => inv("set_alert_min", { value }),
    setHideNames: (on) => inv("set_hide_names", { on }),
    setMinValue: (value) => inv("set_min_value", { value }),
    setOverlayStyle: (patch, persist) => inv("set_overlay_style", { patch, persist }),
    resetSession: () => inv("reset_session"),
    setFont: (font) => inv("set_font", { font }),
    setTheme: (theme) => inv("set_theme", { theme }),
    setLang: (lang) => inv("set_lang", { lang }),
    setGameLang: (lang) => inv("set_game_lang", { lang }),
    setTelemetry: (on) => inv("set_telemetry", { on }),
    selectRegion: () => inv("select_region"),
    testRegion: () => inv("test_region"),
    detectRegion: () => inv("detect_region"),
    refreshPrices: () => inv("refresh_prices"),
    plannerData: () => inv("planner_data"),
    planRecipes: (runes) => inv("plan_recipes", { runes }),
    captureRunes: () => inv("capture_runes"),
    runeFrame: () => inv("rune_frame"),
    selectRuneRegion: () => inv("select_rune_region"),
    toggleRuneOverlay: (on) => inv("toggle_rune_overlay", { on }),
    sendRegion: (region) => { inv("region_selected", { region }); },

    onScan: on("scan"),
    onAlert: on("alert"),
    onPrices: on("prices"),
    onLeagues: on("leagues"),
    onSession: on("session"),
    onOverlayStyle: on("app-overlay-style"),
    onNotice: on("app-notice"),
    onOverlayState: on("overlay-state"),
    onRuneOverlayState: on("rune-overlay-state"),
    onFont: on("app-font"),
    onLang: on("app-lang"),
  };

  // Fereastra "select" (alegerea regiunii): WebView2 nu ofera drag pe -webkit-app-region
  // si window.close() poate inchide fereastra inainte ca mesajul region_selected sa ajunga
  // in Rust. Tratam aici, doar pentru fereastra select (restul ferestrelor nu sunt afectate).
  try {
    const cur = T && T.getCurrentWindow ? T.getCurrentWindow() : null;
    if (cur && cur.label === "select") {
      document.addEventListener("mousedown", (e) => {
        const bar = e.target && e.target.closest && e.target.closest(".dragbar");
        if (bar && e.button === 0) {
          e.preventDefault();
          cur.startDragging().catch(() => {});
        }
      });
      // lăsăm IPC-ul (sendRegion) să ajungă în Rust înainte de a închide fereastra
      window.close = () => { setTimeout(() => { cur.close().catch(() => {}); }, 80); };
    }
  } catch (_) {}
})();
