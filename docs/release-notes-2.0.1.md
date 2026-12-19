# Path of Expedition 2.0.1 — overlay alignment, auto-detect fixes, new update banner & elastic UI

Small patch for the **2.0.0** Rust + Tauri release (~3.2 MB installer). Recommended for everyone on 2.0.0 — it installs as an automatic update and keeps your settings.

## Download

- **`Path of Expedition_2.0.1_x64-setup.exe`** — Windows 10/11 x64, per-user install (no admin prompt).
  SHA-256: `54290BABA27C38BC251AF4DAB300F1FFD09BE6AD1F34C83209277FEF3E703915`

## Changed

- **Elastic UI scaling (85%–140%)**: the main window scales the whole interface (buttons, tabs, menus, options drawer, panels, text) proportionally with the window size against a fixed base layout — when the window is made smaller everything shrinks uniformly like a scaled picture instead of the menus re-flowing/wrapping; when made larger it grows back. Scaling stops at 85% (minimum window inner size 1122×646), so buttons and menus stay readable and never become tiny. Layout stays identical at every size. In-game overlays are unchanged.
- **New "Update available" banner style**: a black bar with gold border, animated golden title text (moving shine), a light sweep across the bar and a softly pulsing arrow icon (turns off with reduced-motion). Works in all three themes.

## Fixed

- **Overlay prices drifting lower than the in-game rows.** When Windows display scaling changed (e.g. 100% ↔ 125% ↔ 150%) or windows moved across monitors, the price bars could slide progressively downward and stop lining up with the reward rows. Overlay positions now use the overlay window's real DPI and a fresh Win32 `GetDpiForMonitor` reading, so bars stay aligned at any scaling.
- **Legend covering the bottom price bars.** The overlay window reserves more room below the last row (150 CSS px instead of 110), so the 4-line legend sits under the last bar instead of hiding the last rewards.
- **Prices moving slightly when moving the mouse / clicking in-game.** Row Y positions are now stabilized between scans (same item within 20 px keeps its previous Y), rows are sorted top to bottom, and the UI is not re-rendered when a scan returns identical rows/prices/session. Small hover/click shifts in the game no longer make the overlay bars (or the list) jump.
- **Auto-detect creating a huge region and then showing no prices.** Full-screen auto-detect no longer lets far-away `3x …` text from the HUD/chat stretch the region over the whole screen; explicit rows are chained to the panel title (within 160 DIP) while known rewards from `recipes.json` are always accepted. If an earlier Auto-detect left you with a too-tall region and no prices, just run **Auto-detect** again (or **Select region**) after updating.

## Notes

- Upgrade path: 2.0.0 → 2.0.1 is offered automatically (2.0.1 is newer). Download counts are tracked on GitHub Releases; anonymous usage stats are unchanged and can be turned off in **Options → Privacy**.
- Requires Windows 10/11 x64 and WebView2. Use borderless windowed / windowed mode (exclusive fullscreen can't be captured by GDI). Builds are not code-signed yet.
- New here? 2.0.0 is the major rewrite: Rust + Tauri 2 backend, native in-process Windows OCR (no PowerShell/temp files), ~3 MB installer instead of ~94 MB, same features/planner/overlays.

## Privacy

> **To help us improve the app, we send a few anonymous stats: app version, operating system and language. No personal data and nothing about your game. You can turn it off anytime in Options → Privacy.**

## Found a problem?

Please **open an issue** at https://github.com/iulicafarafrica/PathOfExpedition2/issues with the app version (footer), Windows version, steps to reproduce and — if relevant — the OCR lines from **⚙ → Debug**.
