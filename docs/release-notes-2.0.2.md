# Path of Expedition 2.0.2 — overlay alignment, auto-detect fixes, new header wordmark logo, new update banner, elastic UI down to 35% & telemetry on by default (opt-out)

Small patch for the **2.0.0** Rust + Tauri release (~3.2 MB installer). Recommended for everyone on 2.0.0 — it installs as an automatic update and keeps your settings.

## Download

- **`Path of Expedition_2.0.2_x64-setup.exe`** — Windows 10/11 x64, per-user install (no admin prompt).
  SHA-256: `762579011D6CDC517103302104AB0F294CA28781CA4EC50E558AD9905C046BF2`
- **`Path of Expedition 2.0.2.exe`** — Windows 10/11 x64 standalone executable (same app, no installer).
  SHA-256: `82226876F7BC3AA6F5BD40DF869F7AC55D828E1DC6BF25989D37A5A6063699A7`

## Changelog

### Changed

- **New header logo**: the small diamond + "Path of Expedition" text mark is replaced by the transparent wordmark logo (trimmed to the lettering), shown 52 px high, with only the league name centered underneath (no "poe.ninja" suffix). It blends into all three themes (parchment, dark, light).
- **Elastic UI scaling (35%–140%)**: the main window scales the whole interface (buttons, tabs, menus, options drawer, panels, text) proportionally with the window size against a fixed base layout — when the window is made smaller everything shrinks uniformly like a scaled picture instead of the menus re-flowing/wrapping; when made larger it grows back. The window can now be shrunk down to **35%** of the base layout (minimum window inner size **462×266**; previously it stopped at 85% / 1122×646), so it fits in a corner of the screen. The old narrow-width one-column fallback was removed, so the layout no longer reflows at small sizes, and the Options drawer and Region test modal fill the window height at every zoom level. At very small sizes text and buttons become tiny, but the layout stays identical at every size. In-game overlays are unchanged.
- **New "Update available" banner style**: a black bar with gold border, animated golden title text (moving shine), a light sweep across the bar and a softly pulsing arrow icon (turns off with reduced-motion). Works in all three themes.
- **Telemetry is on by default (opt-out)**: anonymous usage statistics ("Send anonymous usage statistics" in **Options → Privacy**) are checked on a fresh install so the project can count active users. You can untick it at any time; when off, nothing is sent or queued. Existing 2.0.0 configs keep their stored choice (if you already unticked it, it stays off). The description was updated in all 10 languages.
- **Stricter CSP without `'unsafe-inline'`**: `style-src 'self'` only, with Tauri per-load nonces for every `<style>` block. Overlay/rune rows are positioned through the CSSOM and sparkline colors come from CSS classes.
- **Hardened release build**: `npm run build` now remaps local build/cargo paths (`--remap-path-prefix` + `/d1trimfile` for C dependencies, so no local username appears in the binary) and enables Control Flow Guard (`-C control-flow-guard`).
- **poe.ninja resilience**: failed or partial price refreshes back off 15 → 30 → 60 minutes for automatic retries; the manual Refresh button is debounced to 5 seconds.
- The local debug log no longer includes the config path/username (still local-only, no OCR text).

### Fixed

- **Overlay item names reappearing even with "Names: OFF".** Tauri delivers every `scan` event to all windows, so the raw main-window payload could reach the overlay without `hideNames` whenever the overlay's deduplicated update was skipped (same rows on the next 3 s scan) — and the overlay then rendered the names again. Every broadcast payload now carries `hideNames` and `minDivine`, and the overlay ignores payloads without them or with OCR errors (so a failed scan no longer clears the bars). Item names now default to **OFF** for new installs, and existing configs are migrated once (`namesDefaultOff`) so the app starts with names hidden; re-enabling Names in Options still works and persists.
- **Overlay prices drifting lower than the in-game rows after Windows display scaling changes or moving across monitors.** Tauri's cached window scale factor can stay stale (e.g. 1.0 while WebView2 renders at 1.25), and changing display scaling (100% ↔ 125% ↔ 150%) or moving windows across monitors could slide the price bars progressively downward, sometimes letting the legend cover the last row. Overlay positions now use the overlay window's real DPI and a fresh Win32 `GetDpiForMonitor` reading for the captured region, and the renderer converts physical rows to CSS with its real `window.devicePixelRatio` — verified at 125% scaling (125 px physical rows → 125 px physical bars even with a stale payload scale).
- **Legend covering the bottom price bars.** The overlay window reserves more room below the last row (150 CSS px instead of 110), so the 4-line legend sits under the last bar instead of hiding the last rewards.
- **Prices moving slightly when moving the mouse / clicking in-game.** Row Y positions are now stabilized between scans (same item within 20 px keeps its previous Y), rows are sorted top to bottom, and the UI is not re-rendered when a scan returns identical rows/prices/session. Small hover/click shifts in the game no longer make the overlay bars (or the list) jump.
- **Auto-detect creating a huge region and then showing no prices.** Full-screen auto-detect no longer lets far-away `3x …` text from the HUD/chat stretch the region over the whole screen; explicit rows are chained to the panel title (within 160 DIP) while known rewards from `recipes.json` are always accepted. If an earlier Auto-detect left you with a too-tall region and no prices, just run **Auto-detect** again (or **Select region**) after updating.

## Notes

- Upgrade path: 2.0.0 → 2.0.2 is offered automatically (2.0.2 is newer). Download counts are tracked on GitHub Releases; anonymous usage stats are **on by default (opt-out)** in **Options → Privacy** and can be unticked at any time.
- Requires Windows 10/11 x64 and WebView2. Use borderless windowed / windowed mode (exclusive fullscreen can't be captured by GDI). Builds are not code-signed yet.
- New here? 2.0.0 is the major rewrite: Rust + Tauri 2 backend, native in-process Windows OCR (no PowerShell/temp files), ~3 MB installer instead of ~94 MB, same features/planner/overlays.

## Privacy

> **On by default. We send a few anonymous stats: app version, operating system and language. No personal data and nothing about your game. You can turn it off anytime in Options → Privacy.**

## Found a problem?

Please **open an issue** at https://github.com/iulicafarafrica/PathOfExpedition2/issues with the app version (footer), Windows version, steps to reproduce and — if relevant — the OCR lines from **⚙ → Debug**.
