<div align="center">

<img src="docs/logov2.png" alt="Path of Expedition" width="440">

### Live Expedition loot pricing + Runeshape planner for **Path of Exile 2**

*Price your Expedition drops while you run. Plan your Runeshape combos. Never alt-tab again.*

[![Latest release](https://img.shields.io/github/v/release/iulicafarafrica/PathOfExpedition2?style=for-the-badge&color=c9a227&label=Download)](https://github.com/iulicafarafrica/PathOfExpedition2/releases)
[![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4?style=for-the-badge&logo=windows&logoColor=white)](#quick-start)
[![License](https://img.shields.io/badge/License-MIT-2ea043?style=for-the-badge)](LICENSE)
[![Rust + Tauri](https://img.shields.io/badge/Built%20with-Rust%20%2B%20Tauri%202-dea584?style=for-the-badge&logo=rust&logoColor=white)](#for-developers)
[![Prices](https://img.shields.io/badge/Prices-poe.ninja-8b5cf6?style=for-the-badge)](https://poe.ninja)

**[Quick start](#quick-start)** · **[Features](#features)** · **[In-game tools](#in-game-tools)** · **[Troubleshooting](#troubleshooting)** · **[Privacy & security](#privacy--security)** · **[Build](#for-developers)**

</div>

> [!NOTE]
> **2.0.0 is a major rewrite in Rust + Tauri 2.** Same features, same overlay, same planner in a 8 MB installer instead of ~94 MB, with the OCR running natively inside the app.

---

## Table of contents

- [What is this?](#what-is-this)
- [Screenshots](#screenshots)
- [Quick start](#quick-start)
- [Features](#features)
- [In-game tools](#in-game-tools)
- [Troubleshooting](#troubleshooting)
- [Privacy & security](#privacy--security)
- [How the OCR works](#how-the-ocr-works)
- [For developers](#for-developers)
- [Changelog & license](#changelog--license)

---

## What is this?

A small Windows app that **reads the Expedition reward panel from your screen** and tells you what those drops are worth, using live prices from poe.ninja. It shows them right over the game in a click-through overlay, or in a compact window.

Works with **non-English game clients** and is translated into **10 UI languages**. The app detects the language your game runs in and opens in it automatically.

It also ships with the full Runeshape rune database (**33 runes, 324 combinations**): a **Rune Planner** that does the combo math for you, and a second overlay that reads your runes and tells you what to keep and what to chase.

| Local & private | Zero input lag | Free & open source |
| :---: | :---: | :---: |
| OCR runs on your PC, nothing is uploaded | Click-through overlay, the game keeps your mouse | MIT licensed, read it or build it yourself |

> [!NOTE]
> This project is **not affiliated with, endorsed by, or sponsored by Grinding Gear Games** or poe.ninja. "Path of Exile" and "Path of Exile 2" belong to Grinding Gear Games. It is a fan-made tool, and GGG's ToS apply to everything you do in-game. Prices come from poe.ninja's public exchange API, the same one their website uses.

---

## Screenshots

<table>
<tr>
<td width="50%"><img src="docs/screenshots/overlay.jpeg" alt="In-game price overlay"><br><em>Live poe.ninja prices drawn straight over your Runeshape panel.</em></td>
<td width="50%"><img src="docs/screenshots/window.png" alt="The app window"><br><em>Prefer a normal window? Same price list, with icons, value tiers and a running total.</em></td>
</tr>
<tr>
<td width="50%"><img src="docs/screenshots/rune-planner.png" alt="Rune Planner tab"><br><em>Pick your runes and see the exact recipe, what it can extend to and the jackpots to chase.</em></td>
<td width="50%"><img src="docs/screenshots/all-combos.png" alt="All Combos tab"><br><em>All 324 combinations with category, danger level and price snapshot.</em></td>
</tr>
<tr>
<td width="50%"><img src="docs/screenshots/rune-overlay.jpeg" alt="Rune overlay in game"><br><em>The rune overlay next to the Runeshape panel: danger, reward, spread advice and chase progress for every row.</em></td>
<td width="50%"></td>
</tr>
</table>

---

## Quick start

1. **Download** the latest installer from [Releases](https://github.com/iulicafarafrica/PathOfExpedition2/releases): `Path of Expedition_<version>_x64-setup.exe` (about **3 MB**). No admin rights needed — it installs for the current user.
2. **Launch it** and pick your **league** from the dropdown.
3. The app already knows your game's language (**Language → Auto**) and opens in it. Change it under **⚙ → Language** if you prefer a different UI language.
4. In-game, open the **Runeshape Combinations** panel.
5. Click **Select region**, drag the green box over the reward list, press **Enter**.
6. Done. It scans every 3 seconds and shows the running total as items land. Hit **Overlay** to draw prices over the game.

Your region and league are saved. If you move the game window, re-select the region (or use **Auto-detect** in the Prices tab).

> [!IMPORTANT]
> Use **borderless windowed** (or windowed) mode in-game. The screen capture uses Windows GDI, which — like the old Electron capture — cannot read exclusive fullscreen games.

> [!TIP]
> **Coming from 1.x (Electron)?** 2.0.0 is a new app with the same look and features. Your old settings (region, league, overlay style) are **not migrated** — select the region once in the new app. You can uninstall the old 1.x version afterwards (or just delete the portable folder if you used that).

---

## Features

**Available in 10 languages** (English, Dutch, German, French, Spanish, Portuguese BR, Russian, Japanese, Korean, Thai) and **works with non-English game clients** — the app detects the language your game runs in and prices localized item names automatically.

### Pricing

| | |
| --- | --- |
| **Live poe.ninja prices** | Currency, Runes, Expedition, Verisium, Uncut Gems and Omens/Sagas, normalized per 1 Divine and shown in your league's currency (exalted on HC, divine on softcore). |
| **Stack totals** | `5x` shows the whole stack, with the unit price in parentheses. |
| **Value tiers** | **gold** = 10+ Divine, **green** = 1+ Divine. Everything else stays readable. |
| **Price trend** | green / red arrow for the last 7 days, so you know if it's a good time to sell. |
| **Market movers** | Items up 15%+ over 7 days get highlighted. |
| **Auto currency** | Cheap items in exalted, expensive in divine, same rounding as the poe.ninja site. |
| **Item icons & links** | Real item icons on every row. Click a row to open its poe.ninja page (volume, history). |
| **Min filter** | Tick the box and pick a threshold (0.01 / 0.1 / 1 / 10 Divine), or use the **All / 1+ / 10+** quick chips. |
| **Session summary** | Running total in Divine, drop count, best drop and **Divine/hour** for the current run. **Reset run** saves it to a 10-run history. |
| **Sound alert** | A chime when a new item at or above your threshold drops (**1 / 5 / 10 / 20 Divine**). Toggle with **Alert**; once per new item. |

### In-game experience

| | |
| --- | --- |
| **Price overlay** | Prices aligned with each reward row, in a transparent click-through window. Toggle with **Overlay**. |
| **Overlay style** | Tune the overlay from **⚙ → Overlay**: background opacity, text size, bar scale, text color and highlight color. Changes apply live. |
| **UI themes** | **Parchment**, **Dark** or **Light** from **⚙ → Theme**. Only the app window changes — the overlay and OCR stay untouched. |
| **Rune overlay** | A second overlay beside the rune panel that auto-detects runes per row. |
| **League switch** | Change league in-app and the current panel is re-priced instantly. |
| **Region test & auto-detect** | **Test region** shows a preview with raw OCR lines, parsed items and prices. **Auto-detect** finds the Runeshape panel on your screen and sets the region for you (multi-monitor and mixed DPI aware). |

### Languages

| | |
| --- | --- |
| **10 UI languages** | English, Dutch, German, French, Spanish, Portuguese (BR), Russian, Japanese, Korean and Thai. Switch live from **⚙ → Language**. |
| **Auto (game language)** | Reads `poe2_production_Config.ini` and opens in the language your game client runs in. Pick a language manually to pin it; **Auto** follows the game again. |
| **Any game client** | Item names are read in the game language and matched to poe.ninja's English names through the official trade database (same IDs in every language), so pricing works in **DE / FR / ES / PT / RU / JA / KO / TH**. |
| **Language-aware OCR** | The OCR engine follows the game language. If that Windows language pack is missing, it falls back to English and shows a warning instead of silently reading nothing. |

> [!NOTE]
> Russian, Japanese, Korean and Thai need their own **Windows OCR language pack** (Windows Settings → Time & language → Language & region → add the language → Optional features → OCR). German, French, Spanish and Portuguese work well with the English pack too, but their own pack gives the best accuracy.

### Smart reading

| | |
| --- | --- |
| **Windows OCR** | Uses the OCR built into Windows, called directly from Rust. No cloud, no model downloads, no PowerShell. |
| **Language-aware matching** | Localized panel titles are recognised, and OCR quirks (lost diacritics, plurals, `(Stufe 19)` suffixes) are matched to the correct item. |
| **Smart name matching** | Layered: exact → digit fixes (`0→o`, `1→l`) → prefix → fuzzy, with level and word guards so a Level 10 item never gets a Level 13 price and a missing reward never matches a different item. |
| **Noise filter** | Chat lines and panel noise without an `Nx` quantity get dropped. |
| **Multi-monitor & DPI** | Capture uses physical screen pixels; works on 125% / 150% scaling, secondary monitors and monitors with negative coordinates. |

### Reliability

| | |
| --- | --- |
| **Offline-friendly** | The last price snapshot (including exchange rates) is saved locally and used when poe.ninja is unreachable. |
| **Session & settings safety** | Config, session, price cache and analytics state are written atomically (temp file + fsync + rename); a corrupt config is kept as `config.json.bad` instead of crashing the app. |
| **Single instance** | Launching the app again focuses the existing window. |
| **Auto-update** | Checked at startup and every 30 minutes; downloads the installer only from the official GitHub release, verifies host, size and SHA-256, stores it in a private temp folder and re-verifies it from disk before launching. |
| **No admin prompt** | The installer runs per-user (`currentUser`), without UAC. |

---

## In-game tools

### Price overlay

- Transparent, always on top, **click-through** — the game keeps mouse and keyboard focus.
- Placed in the free strip to the right of your selected region; nothing is drawn over the reward list itself.
- Each bar shows the item icon, name, 7-day trend (and percentage, with a "pump" highlight for 15%+), a small sparkline, and the price — unit price with stack total in parentheses for `2x+`.
- A small legend appears at the bottom of the overlay whenever rows are shown; a subtle warning appears when OCR seems to have skipped a row (gap in vertical spacing).
- Because it sits outside the OCR region, it can be captured normally with Snipping Tool, Print Screen or OBS.

### Rune Planner

- **Rune Planner** tab: click the runes shown in the Runeshape panel to see the exact recipe, recipes your runes can extend to, and whether a rune is worth spreading (`good`) or avoiding (`bad`).
- **All Combos** tab: browse all 324 recipes by category, danger level, reward value and static value snapshot.
- **Chase list**: Mirror of Kalandra, 10x Divine Orb and permanent Boons, with progress hints.
- **Read runes from screen**: select the rune icon region once (`Set rune region`), then **Read runes** detects the runes in that region using bundled rune art (template matching, done locally in the WebView).

### Rune overlay

- Open with **Rune overlay** in the Rune Planner tab; it sits in the strip to the right of your rune region, click-through like the price overlay.
- Shows **DANGER**, the reward, what to spread, and chase progress for every detected row.
- Only draws while the game window is in the foreground (so desktop/wallpaper is never matched as runes).

---

## Troubleshooting

| Problem | Fix |
| --- | --- |
| **Overlay doesn't appear / prices stay empty** | Make sure the Runeshape panel is open and the region covers the reward list. Use **Test region** to see what OCR reads and **Auto-detect** to reset the region. |
| **Wrong language / no prices in RU, JA, KO or TH** | Install that language's Windows OCR pack and set **Game language** to match (or leave it on Auto). |
| **Exclusive fullscreen** | Switch the game to borderless windowed; GDI capture cannot read exclusive fullscreen. |
| **Overlay is misplaced after moving the game** | Select the region again or re-run **Auto-detect**. |
| **SmartScreen warning** | Builds are not code-signed yet; choose *More info → Run anyway*, or build from source. |

**Found a bug or something looks wrong?** Please [open an issue](https://github.com/iulicafarafrica/PathOfExpedition2/issues) and include: app version (footer), Windows version, what you did to trigger it, and — if relevant — the OCR lines from **⚙ → Debug**. Screenshots of the panel help a lot.

---

## Privacy & security

### Privacy

> **On by default. We send a few anonymous stats: app version, operating system and language. No personal data and nothing about your game. You can turn it off anytime in Options → Privacy.**

- Anonymous usage stats go through [Aptabase](https://aptabase.com) (open-source, EU servers), sent only from the Rust backend: `app_started`, `first_run`, `app_updated`, `update_started`, `overlay_toggled`, `rune_overlay_toggled`, plus app version, OS, locale, WebView2 version and a random in-memory session id. Aptabase adds its own SDK version.
- No personal data, no game data, no OCR content, no item names, no league or screen region are sent. The renderer has no `aptabase` permission, so pages cannot send arbitrary events.
- **Opt-out:** **Options → Privacy → “Send anonymous usage statistics”** (on by default, so the project can see how many users it has). Unticking writes `telemetry:false`; from then on nothing is sent or queued and no `analytics-state.json` is written. Events already queued while it was on are flushed before disabling.
- **Migration:** configs from 2.0.0/2.0.1 (which had no `telemetryConsent` field) keep their stored `telemetry` value and get `telemetryConsent:1` — an explicit opt-out stays off, everyone else stays on.
- GitHub release download counts remain the only "downloads" metric; Aptabase reports active users, versions and the events above (see [CHANGELOG.md](CHANGELOG.md)).

> [!WARNING]
> The binaries are **not code-signed** yet (a certificate is pending), so Windows SmartScreen may show a warning on first run. You can always build from source.

### How the app is hardened

<details>
<summary><b>Show the hardening details</b></summary>

- **Least-privilege capabilities per window** (Tauri ACL): the main window only gets the app commands plus event listening; the price overlay can only read config and listen for overlay events; the rune overlay only reads config, planner data and rune frames; the debug window only reads config and debug logs; the region selector only has config, `region_selected`, drag and close. No `core:default` and no event `emit` in secondary windows.
- **Renderer API surface removed**: `withGlobalTauri` is **off** — there is no `window.__TAURI__` object in any page. A tiny local bundle (`src/tauri-api.bundle.js`, built from `@tauri-apps/api`) exposes only `invoke`, `listen` and `getCurrentWindow`.
- **Navigation locked down**: every window has a navigation guard (only local app pages: `tauri://localhost` / `http://tauri.localhost`, or the dev server in development) and denies all new-window requests. External links only open through `open_external`, which checks the origin and a strict URL allowlist. "Open item on poe.ninja" builds the URL in Rust from validated components.
- **CSP** in one place (`tauri.conf.json`): `default-src 'self'`, `script-src 'self'`, `object-src 'none'`, `base-uri 'self'`, `form-action 'self'`, `connect-src` only IPC, images only from `self`, `data:` and the two poe.ninja/poecdn asset hosts. `style-src` is `'self'` only — no `'unsafe-inline'`: Tauri injects a per-load random nonce into every `<style>` block and into the `style-src` policy; dynamic positions (overlay bars, rune rows) are set through the CSSOM (`element.style.top = ...`) and sparkline colors come from CSS classes (verified in release: unique nonces on main, debug and both overlays, zero CSP violations).
- **Region selection is verified in Rust**: the saved region is read from the selector window's real geometry (physical pixels), not from coordinates supplied by JavaScript, and only the `select` window can call `region_selected`.
- **Updater**: fixed GitHub repository, asset picked in Rust (not by renderer), host allowlist, size + SHA-256 check, private temp directory with `create_new`, re-verification from disk right before launch. No code-signing requirement.
- **No PowerShell, no temp scripts**: OCR (`Windows.Media.Ocr`) and screen capture (Win32 GDI) run in-process in Rust. Screenshots are memory-only (never written to disk); the only temp file is a small rotating text debug log (`%TEMP%\xpc-debug.log`) with counts/coordinates only - no OCR text and no local paths/usernames.
- **Atomic persistence** for config, session, price cache and analytics state; single-instance lock; debug window gated to its own capability.

</details>

### Security tests & verification

<details>
<summary><b>Show the tests and verification results</b></summary>

Security was checked both statically and at runtime (dev builds and the packaged release):

- **External audit follow-up (13 findings on 1.6.2)** was verified line by line. The hardening from Electron 1.6.4 (fuses, IPC sender validation + per-window preload, deny permission handlers, CSP directives, atomic writes, `-EncodedCommand` PowerShell, private update staging) is either carried over in Rust or eliminated by design: Tauri has no Electron fuses or Node runtime, no IPC exposed beyond per-window capabilities, and no PowerShell/temp scripts at all.
- **Automated core tests**: `71` unit tests + `3` integration tests (`cargo test -p poe-core`) cover config validation/atomic writes (including telemetry default-on/migration and the overlay names default-off migration), URL allowlists, updater metadata checks (bad hosts, missing digest/size, tampered bytes, wrong size), price matching guards, session logic, planner logic, OCR row/region parser fixtures (scrolled list, closed panel, missing row, 4K scaling, far-away noise rejected by auto-detect) and localized name maps.
- **Runtime release checks** (packaged installer build, WebView2 with remote debugging):
  - navigation guard: `location.href = "https://example.com"` is blocked (page stays local) and `window.open("https://example.com")` returns `null` / opens nothing;
  - `window.__TAURI__` is `undefined` in main, overlay, debug and select pages; only the minimal API bundle is present;
  - capabilities: overlay, debug, rune overlay and region selector work with their restricted permission sets; no console errors in main, overlay or debug;
  - release CSP: `style-src 'self'` without `'unsafe-inline'`; Tauri nonces are present in main, debug, price overlay and rune overlay; overlay bars and rune rows are positioned through the CSSOM (`top: 100px ...`) and sparklines are colored via CSS classes, with zero console/CSP errors;
  - updater check returns clean data and does not offer older releases; signature files (`.sig`) are not used;
  - selecting a region on a secondary monitor and on a portrait monitor with negative coordinates (physical `-900,100`) works; overlay is placed at `region.x + region.width` with 420 CSS px width at 100% and 125% DPI;
  - live OCR on a real Expedition panel: 7 rows priced correctly (alloys + Orb of Alchemy, stack `2x Runic Alloy` with unit and total), session counted 7 drops / 8 units; overlay aligned row by row;
  - telemetry default-on (opt-out): fresh installs start with `telemetry:true` (`telemetryConsent:1`), the checkbox is checked and `analytics-state.json` is created; old configs without `telemetryConsent` keep their stored choice (explicit opt-outs stay off); unticking in **Options → Privacy** writes `telemetry:false` and stops collection, with the localized status message;
  - overlay item names: fresh installs and migrated old configs start with `hideNames:true` / `namesDefaultOff:true` ("Names: OFF"); every broadcast `scan` payload carries `hideNames`, the overlay ignores payloads without it or with OCR errors, and rendering with `hideNames:true` produces zero `.name` spans (verified live with remote debugging);
  - header logo: the old diamond + text mark is replaced by the transparent wordmark `src/img/logo.png` (720x108, top/bottom empty margins trimmed to the lettering), rendered 52 px high with only the league name centered beneath (no `poe.ninja` suffix); loaded without console errors and stays inside the header on parchment, dark and light themes at 1217x741 (no horizontal overflow);
  - build hardening: the release binary contains no `C:\Users\<user>` paths and no local usernames (build paths are remapped). The only leftover is a relative `.cargo\registry\...` path from a C dependency (`aws-lc-sys`), which carries no username or personal data. Control Flow Guard is enabled (`GUARD_CF`, function table populated).

</details>

---

## How the OCR works

Path of Expedition does **not** ship an OCR model and does not send screenshots anywhere:

| Step | What happens |
| --- | --- |
| **1. Capture** | `Win32 GDI` (`BitBlt` from the desktop DC) grabs only the selected region, in physical pixels, directly in Rust (`src-tauri/src/screen.rs`). Auto-detect temporarily captures the monitor in memory to find the panel anchor. Screenshots are never written to disk or sent anywhere; the only local log is a small rotating text file (`%TEMP%\xpc-debug.log`) with counts/coordinates, no OCR text. |
| **2. OCR** | The image is passed to **`Windows.Media.Ocr`** (the OCR engine included in Windows 10/11) through the `windows` crate, in-process (`src-tauri/src/ocr.rs`). The engine is created for the game language (`en-US`, `de-DE`, …), falls back to `en-US` and then to the user profile languages, and returns text lines with word bounding boxes. |
| **3. Parse & match** | Lines are trimmed, stack multipliers are extracted (`3x`, OCR-misread `IOX`/`l0x`, trailing `xN`), panel noise and chat lines are filtered, localized names are translated to English using the bundled trade-database maps, and prices are looked up with level/word-safe matching (`crates/core`). |

For Russian, Japanese, Korean and Thai, install the matching Windows OCR language pack; otherwise the app falls back to English and tells you.

---

## For developers

### Tech stack

| Area | Details |
| --- | --- |
| **Backend** | **Rust** (`src-tauri/`, `crates/core/`) with **Tauri 2** (WebView2 on Windows). |
| **Frontend** | The same HTML/CSS/vanilla JS renderer as 1.x, unchanged visually; `src/tauri-shim.js` maps `window.api` onto Tauri commands using a small local API bundle. |
| **OCR** | `Windows.Media.Ocr` via the `windows` crate (no PowerShell, no external process). |
| **Screen capture** | Win32 GDI in-process (no `desktopCapturer`, no helper process). |
| **Prices** | poe.ninja public API (6 categories in parallel), cached with rates, offline snapshot. |
| **Analytics** | `tauri-plugin-aptabase` (Rust-only events) with opt-out (on by default). |
| **Bundle** | Single NSIS installer, `currentUser`, no admin prompt. Release profile uses LTO, `codegen-units = 1`, `strip`, `opt-level = "s"`, `panic = "abort"`; `npm run build` (`tools/tauri-build.js`) adds `--remap-path-prefix` (no local usernames or user paths in the binary), `-C control-flow-guard` (CFG) and `/d1trimfile` for C dependencies. |

### Project layout

```
crates/core/      pure Rust logic: config, text/prices, session, planner, rows/region, names, update, atomic, guard, net
src-tauri/        Tauri app: commands, scan pipeline, OCR, GDI capture, windows/overlays, log/debug
src/              frontend (HTML/CSS/JS), locales, API bundle + tauri-shim.js
tools/            release-stats.js (GitHub download counts), tauri-build.js (hardened release build)
docs/             logo, screenshots, release notes
```

### Build from source (Windows)

**Requirements:** Rust (stable MSVC), Visual Studio Build Tools 2022 (C++ workload), Node.js 22+, WebView2 runtime.

```powershell
npm install
npm run test:core       # 71 unit + 3 integration tests (cargo test -p poe-core)
npm run build:shim      # rebuild src/tauri-api.bundle.js after editing src/tauri-api-entry.js
npm run dev             # dev build (frontend served on http://127.0.0.1:1430)
npm run build           # release build + NSIS installer in src-tauri/target/release/bundle/nsis
npm run stats:downloads # GitHub release download counts
```

The installer is written to `src-tauri/target/release/bundle/nsis/Path of Expedition_<version>_x64-setup.exe` (and the bare executable to `src-tauri/target/release/path-of-expedition.exe`).

---

## Changelog & license

- **Changelog:** see [CHANGELOG.md](CHANGELOG.md) for the full 2.0.0 release notes. History up to 1.6.4 (Electron) is kept in the legacy changelog/branches.
- **License:** [MIT](LICENSE) © iulian.icb / nr5x.dev. Not affiliated with Grinding Gear Games or poe.ninja.
