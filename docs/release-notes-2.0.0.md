# Path of Expedition 2.0.0 — now built with Rust + Tauri

**Major release: the whole app is rewritten in Rust + Tauri 2.** Same features, same overlay, same planner, same UI — in an installer of about **3.1 MB** instead of ~94 MB.

## Download

- **`Path of Expedition_2.0.0_x64-setup.exe`** — Windows 10/11 x64, per-user install (**no admin prompt**).
  SHA-256: `64805DEBF2AB0CEF4AE13AD824A147A90E621DEE9708DAC4D2143B5732E169B0`

## Why the "big" update?

- **~30× smaller installer** — no Chromium and no Node runtime are bundled; the app uses the WebView2 runtime already on Windows.
- **Native OCR in-process** — Windows OCR (`Windows.Media.Ocr`) runs directly from Rust. No PowerShell, no helper processes, no temporary scripts or PNGs in `%TEMP%` while scanning.
- **Faster and lighter** — Rust backend, native Win32 screen capture (GDI) and polling only when needed (unchanged frames are skipped).
- **Same features as 1.6.4** — live poe.ninja prices, click-through overlay, session stats and sound alerts, Rune Planner (33 runes / 324 combos), rune overlay, 10 UI languages, non-English game clients, auto currency, trends/sparklines/icons, item links, min filter, themes, fonts, test region and auto-detect, offline price cache.
- **Fixes carried over from 1.6.3 / 1.6.4** — level/word-safe price matching, sparse-league fallback, offline exchange rates, Select region cancel, chat-line filter, OCR-misread 10× stacks.

## Security & quality

- Per-window least-privilege permissions (Tauri capabilities), `withGlobalTauri` disabled (no `window.__TAURI__`; only a tiny local API bundle), navigation/new windows blocked on every window, strict CSP, external links only through the URL allowlist.
- Region selection is validated in Rust (geometry read from the real selector window; only the selector window can submit it).
- Updater: official GitHub repository only, asset chosen in Rust, host + size + SHA-256 verified, private temp dir, re-verified from disk before launch.
- Atomic writes for config, session, price cache and analytics state; no admin rights; single instance.
- **Tests**: 68 unit + 3 integration tests for the core (`cargo test -p poe-core`), covering price guards, updater checks, atomic writes, URL allowlist, OCR parser/region fixtures, session, planner, name maps. Release smoke tests: navigation blocked, no global Tauri API, restricted windows working, release CSP styles applied, zero console errors, multi-monitor / 125% DPI / negative-coordinate monitors, live OCR on a real Expedition panel.
- Full list of changes and security tests: [CHANGELOG.md](CHANGELOG.md); setup and features: [README.md](README.md).

## Privacy

> **To help us improve the app, we send a few anonymous stats: app version, operating system and language. No personal data and nothing about your game. You can turn it off anytime in Options → Privacy.**

Stats are anonymous, sent only from the Rust backend via Aptabase (EU servers): app version, OS, language and app events (start, install/update, overlay toggles). No game data, no OCR content, no personal data. Turn it off in **Options → Privacy**. (Details in [README.md](README.md#privacy).)

## Good to know

- **Coming from 1.x (Electron)?** Settings are not migrated — select your region once in the new app (`Select region` or `Auto-detect`). You can uninstall the old 1.x version afterwards. Users on 1.6.x will see 2.0.0 as an update and can move straight to the Rust/Tauri build.
- Use **borderless windowed / windowed** mode in-game; GDI capture cannot read exclusive fullscreen (same as before).
- Builds are **not code-signed yet** — Windows SmartScreen may show a warning on first run; choose *More info → Run anyway* or build from source.
- Rune overlay needs a rune region selected and draws only while the Path of Exile window is in the foreground.
- Requires Windows 10/11 x64 and WebView2 (already present on Windows 11 and most Windows 10 installs). RU/JA/KO/TH need the matching Windows OCR language pack.

## Found a problem?

Please **open an issue** at https://github.com/iulicafarafrica/PathOfExpedition2/issues with:
- app version (shown in the footer),
- Windows version,
- what you did to trigger it (steps / screenshot of the panel),
- if relevant, the OCR lines from **⚙ → Debug**.

Feedback and bug reports are welcome — this is an open-source fan project, not affiliated with Grinding Gear Games or poe.ninja.
