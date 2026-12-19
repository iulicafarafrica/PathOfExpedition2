# Path of Expedition 2.0.1 — overlay alignment, auto-detect fixes, new update banner & parchment background

Small patch for the **2.0.0** Rust + Tauri release (~3.4 MB installer). Recommended for everyone on 2.0.0 — it installs as an automatic update and keeps your settings.

## Download

- **`Path of Expedition_2.0.1_x64-setup.exe`** — Windows 10/11 x64, per-user install (no admin prompt).
  SHA-256: `7218938BE33CF615310E1FE0E622DADA23B2B9DB0F3837C422C5152C95792B86`

## Changed

- **New "Update available" banner style**: a black bar with gold border, animated golden title text (moving shine), a light sweep across the bar and a softly pulsing arrow icon (turns off with reduced-motion). Works in all three themes.
- **Parchment background**: the app window now uses a light parchment sheet as full-bleed background in all themes (parchment, dark, light). The black margins baked into the source image were cropped away, so the parchment reaches every edge — no black strips at the top, bottom or sides. Header and footer sit on light parchment strips with dark ink text; content panels keep their theme surfaces. The image is bundled locally (no network fetch).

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
