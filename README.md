<div align="center">

# Path of Expedition

### Live Expedition loot pricing + Runeshape planner for **Path of Exile 2**

Price your Expedition drops while you run. Plan your Runeshape combos. Never alt-tab again.

[![Latest release](https://img.shields.io/github/v/release/iulicafarafrica/PathOfExpedition2?style=for-the-badge&color=c9a227&label=Download)](https://github.com/iulicafarafrica/PathOfExpedition2/releases)
[![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4?style=for-the-badge&logo=windows&logoColor=white)](#quick-start)
[![License](https://img.shields.io/badge/License-MIT-2ea043?style=for-the-badge)](LICENSE)
[![Prices](https://img.shields.io/badge/Prices-poe.ninja-8b5cf6?style=for-the-badge)](https://poe.ninja)

</div>

## Screenshots

<table>
<tr>
<td width="50%"><img src="tycUOSf.jpeg" alt="In-game price overlay"><br><em>Live poe.ninja prices drawn straight over your Runeshape panel.</em></td>
<td width="50%"><img src="CKQshjl.png" alt="The app window"><br><em>Prefer a normal window? Same price list, with icons, value tiers and a running total.</em></td>
</tr>
<tr>
<td width="50%"><img src="screenshot-rune-planner.png" alt="Rune Planner tab"><br><em>Pick your runes and see the exact recipe, what it can extend to and the jackpots to chase.</em></td>
<td width="50%"><img src="screenshot-all-combos.png" alt="All Combos tab"><br><em>All 324 combinations with category, danger level and price snapshot.</em></td>
</tr>
<tr>
<td width="50%"><img src="screenshot-rune-overlay.jpeg" alt="Rune overlay in game"><br><em>The rune overlay next to the Runeshape panel: danger, reward, spread advice and chase progress for every row.</em></td>
<td width="50%"></td>
</tr>
</table>

---

## My other tools for Path of Exile

### [PoE 1 and 2 Chat Alert](https://github.com/iulicafarafrica/Poe2ChatAlert)

Real-time Path of Exile 1 & 2 chat alerts: guild leech requests, party invites and whispers - on-screen banner, Discord and ntfy push.

### [PoE 1 & 2 Trade Watcher](https://chromewebstore.google.com/detail/poe2-trade-watcher/cijhdepfikmgngilainmcokgblkbbdkp)

Chrome extension to save items, import builds and get Discord/phone alerts on the official PoE 1 & 2 trade sites. No accounts, no analytics.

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

## Quick start

1. **Download** the latest build from [Releases](https://github.com/iulicafarafrica/PathOfExpedition2/releases). Same app, two flavors:

 | File | Best for |
 | --- | --- |
 | `Path of Expedition <version>.exe` | **Portable.** No install, run from anywhere, delete whenever. |
 | `Path of Expedition Setup <version>.exe` | **Installer.** Start-menu entry, normal uninstall. |

2. **Launch it** and pick your **league** from the dropdown.
3. The app already knows your game's language (**Language → Auto**) and opens in it. Change it under **⚙ → Language** if you prefer a different UI language.
4. In-game, open the **Runeshape Combinations** panel.
5. Click **Select region**, drag the green box over the reward list, press **Enter**.
6. Done. It scans every 3 seconds and shows the running total as items land. Hit **Overlay** to draw prices over the game.

Your region and league are saved. If you move the game window, re-select the region.

> [!TIP]
> Want to check the file first? Scan it on [VirusTotal](https://www.virustotal.com/gui/file-analysis/ZDdjNmU3ZDU1YWIxYWQ0NDI1Mjc4NGFlMmU5MDJlNjY6MTc5MjI1ODY3NQ==) or build it yourself. See [Open source & security](#open-source--security).

---

## Features

**Available in 10 languages** (English, Dutch, German, French, Spanish, Portuguese BR, Russian, Japanese, Korean, Thai) and **works with non-English game clients** - the app detects the language your game runs in and prices localized item names automatically. See [Languages](#languages).

### Pricing

| | |
| --- | --- |
| **Live poe.ninja prices** | Currency, Runes, Expedition, Verisium, Uncut Gems and Omens/Sagas, normalized per 1 Divine and shown in your league's currency (exalted on HC, divine on softcore). |
| **Stack totals** | `5x` shows the whole stack, with the unit price in parentheses. |
| **Value tiers** | **gold** = 10+ Divine, **green** = 1+ Divine. Everything else stays readable. |
| **Price trend** | ▲ green / ▼ red arrow for the last 7 days, so you know if it's a good time to sell. |
| **Market movers** | Items up 15%+ over 7 days get highlighted. |
| **Auto currency** | Cheap items in exalted, expensive in divine, same rounding as the poe.ninja site. |
| **Item icons & links** | Real item icons on every row. Click a row to open its poe.ninja page (volume, history). |
| **Min filter** | Tick the box and pick a threshold (≥0.01 / ≥0.1 / ≥1 / ≥10 Divine), or use the **All / 1+ / 10+** quick chips. Untick it to see everything. |
| **Session summary** | Running total in Divine, drop count, best drop and **Divine/hour** for the current run. **Reset run** saves it to a 10-run history. |
| **Sound alert** | A chime when a new item at or above your threshold drops (**1 / 5 / 10 / 20 Divine**). Toggle with **Alert**; once per new item. |

### In-game experience

| | |
| --- | --- |
| **Price overlay** | Prices aligned with each reward row, in a transparent click-through window. Toggle with **Overlay**. |
| **Overlay style** | Tune the overlay from **⚙ → Overlay**: background opacity, text size, bar scale, text color and highlight color. Changes apply live. |
| **UI themes** | **Parchment**, **Dark** or **Light** from **⚙ → Theme**, with a larger, more readable interface. Only the app window changes - the overlay and OCR stay untouched. |
| **Rune overlay** | A second overlay beside the rune panel that auto-detects runes per row. See [Rune overlay](#rune-overlay). |
| **Screenshots & recording** | The overlay is capturable: Snipping Tool, Print Screen, OBS. |
| **League switch** | Change league in-app and the current panel is re-priced instantly. |

### Languages

| | |
| --- | --- |
| **10 UI languages** | English, Dutch, German, French, Spanish, Portuguese (BR), Russian, Japanese, Korean and Thai. Switch live from **⚙ → Language**. |
| **Auto (game language)** | Reads `poe2_production_Config.ini` and opens in the language your game client runs in. Pick a language manually to pin it; **Auto** follows the game again. |
| **Any game client** | Item names are read in the game language and matched to poe.ninja's English names through the official trade database (same IDs in every language), so pricing works in **DE / FR / ES / PT / RU / JA / KO / TH**. |
| **Names follow the app** | Item names in the window and the overlay are displayed in the app language and switch instantly - even with the overlay off. |
| **Language-aware OCR** | The OCR engine follows the game language. If that Windows language pack is missing, it falls back to English and shows a warning instead of silently reading nothing. |

> [!NOTE]
> Russian, Japanese, Korean and Thai need their own **Windows OCR language pack** (see [How the OCR works](#how-the-ocr-works)). German, French, Spanish and Portuguese work well with the English pack too, but their own pack gives the best accuracy.

### Smart reading

| | |
| --- | --- |
| **Windows OCR** | Uses the OCR built into Windows. No cloud, no model downloads. See [How the OCR works](#how-the-ocr-works). |
| **Language-aware matching** | Localized panel titles are recognised, and OCR quirks (lost diacritics, plurals like `Gemme` → `Gemmen`, `(Stufe 19)` suffixes) are matched to the correct item. |
| **Smart name matching** | Layered: exact → digit fixes (`0→o`, `1→l`) → prefix → fuzzy. Fixes possessives ("Jeweller s" → "Jewellers") and won't guess levels on uncut gems. |
| **Noise filter** | Chat lines and panel noise without an `Nx` quantity get dropped. |
| **Multi-monitor & DPI** | Binds capture to the right display. 125% / 150% scaling is fine. |

### Performance

| | |
| --- | --- |
| **Native region crop** | The screen region is cropped by the graphics stack instead of pixel-by-pixel in JavaScript - about **2.9x faster** per scan, with plenty of headroom on 4K. |
| **Memoised prices** | The Rune Planner resolves ~**50x fewer** prices per click (results are cached instead of recomputed for every recipe). |
| **Async logging** | The log is written in the background, so the window never waits on the disk. |
| **Change detection** | The region is only re-read and re-recognised when the pixels actually changed. |

### Reliability

| | |
| --- | --- |
| **Offline cache** | If poe.ninja or your network is down, it keeps running on the last snapshot (marked "cached, offline") and recovers on its own. |
| **Auto-refresh** | Prices reload every 30 min. The **Refresh prices** button in the toolbar (or **⚙ → Refresh prices**) forces an update and re-prices the items already on screen. |
| **Update check** | Checks GitHub Releases on launch and every 30 min. **Update now** downloads and launches it - and it picks the file that matches your install: a portable build updates with the portable build, an installed copy with the installer. The download is **SHA-256 + size verified** and is refused if it doesn't match. |
| **Self-healing** | An unexpected error offers **Restart / Quit** instead of failing silently, and a frozen window is reloaded automatically. |
| **Check OCR & Debug window** | Verify the OCR engine and see the raw OCR lines and app log when something reads wrong. |

---

## Price overlay

Turn **Overlay** on and prices are drawn over the game, lined up with each reward row. It's a transparent, **click-through** window: the game keeps all your mouse input and the overlay adds no lag. Each bar is only as wide as its text, with a near-opaque background so it's readable over any scene.

- Requires **borderless windowed** mode. True exclusive fullscreen hides any overlay.
- While the overlay is on, the app window's list is hidden. Turn it off and the list comes back.
- The overlay sits just to the **right** of your selected region, so leave some free space there.

---

## Rune Planner

The app bundles an offline database of **all 33 runes** (tier, monster danger, spread behavior) and **all 324 Runeshape combinations**.

**Rune Planner tab.** Pick the runes you're looking at (click the chips, or **Read from screen** to detect them automatically):

| Section | What you get |
| --- | --- |
| **Exact recipe** | What your current runes produce right now, with live prices, a **DANGER** badge and a **BOON** badge on permanent-boon combos. |
| **Can extend to** | Every bigger combination your runes can still grow into. |
| **Spread advice** | Only gold-bordered runes propagate to later Remnants. It tells you which to carry forward (*Spread: Power, Opulent*) and which to avoid (*Don't carry forward: Life*). |
| **Chase** | Jackpots and boons worth going for (**Mirror of Kalandra, 10× Divine Orb, the four Boons**), with a live check on whether you're already **on track**. |

**All Combos tab.** The full 324-combination database, searchable by rune or reward (or click any rune name in a Rune Planner recipe to jump straight to it), sorted by value, with filters:

`Alloys (14)` · `Currency (93)` · `Gems (59)` · `Runes (134)` · `Uniques (24)`

Click a rune name in the planner to jump straight to its combinations.

---

## Rune overlay

Box the rune panel once with **Set rune region**, then turn the overlay on. It's a separate click-through window (run it alongside the price overlay, on its own, or not at all) that sits right of the panel and **auto-detects the runes in each row** every couple of seconds, using image template matching. No OCR, no typing.

For every row it shows:

- **DANGER n/m**: the row's monster danger out of its maximum
- **Reward**: or an honest *"N possible results"* when ambiguous, with **★** on jackpots and permanent boons
- **Spread note**: *"Spread → Oath (S) · keep 1 copy for later Remnants"*, *"Don't spread Life · drop it from the next row"*
- **Chase progress**: a gold line like *"→ Mirror of Kalandra 3/9"*

Like the price overlay, it needs **borderless windowed** mode and free space to the right of the region. A short legend shows for the first 20 seconds, and your region and on/off state are remembered.

---

## Troubleshooting

| Problem | Fix |
| --- | --- |
| **Garbled text / nothing matches** | Wrong or missing OCR language, see [below](#how-the-ocr-works). The **Debug window** shows exactly what OCR read. |
| **Overlay empty with a non-English game** | Keep **Game language** on **Auto** (read from the game) or set it manually. For RU/JA/KO/TH, install that Windows OCR pack. |
| **Item names show in English** | Set **Language** to **Auto (game language)** or to your language - names in the window and overlay follow the app language. |
| **Some drops missing** | Make the region cover the whole list, keep chat and other windows off the panel, and keep in-game UI scale normal. |
| **Overlay doesn't show** | Use **borderless windowed** (exclusive fullscreen hides overlays) and leave free space right of the region. |
| **Wrong price** | poe.ninja has no data for that item, or it's a level-specific uncut gem (deliberately not guessed). Prices are always current exchange value. |
| **Rate-limited by poe.ninja** | The app respects their ~5 min cache and refreshes at most every 30 min. Spamming **Refresh** will hit their limits. |
| **Multi-monitor** | Select the region on the monitor where the panel actually is. |
| **Rune overlay empty / wrong runes** | Re-box with **Set rune region**, stay in borderless windowed, and keep tooltips and chat off the rune icons. |

---

## How the OCR works

<details>
<summary><b>Click to expand</b></summary>

<br>

No Tesseract, no Python, no downloaded model. The app uses **Windows' own OCR engine** (`Windows.Media.Ocr`), the same one behind "Copy text from image" in Windows Photos.

Per scan:

1. **Capture**: Electron's `desktopCapturer` grabs the screen at native resolution, crops your region (DPI-corrected, with a native GPU crop) and writes a temp PNG.
2. **Recognize**: a PowerShell script (embedded in the app and written to `%TEMP%` as `xpc-ocr-*.ps1`) loads the PNG and runs `OcrEngine.RecognizeAsync` with the **game's language** (detected from the PoE2 client config, or picked in **Game language**). If that engine isn't installed it falls back to **English**, then your Windows profile languages. It returns each line's text and position as JSON.
3. **Parse**: the main process groups lines into reward rows (name + `Nx`), filters noise and matches against the price cache.

Everything runs locally. No screenshot or text ever leaves your machine.

**Requirement:** an OCR language pack must be installed in Windows. The app picks the pack matching your game language; if it's missing (Russian, Japanese, Korean and Thai always need it) it falls back to English, which is less accurate:

> Settings → Time & Language → Language & region → (your language) → Language options → **Download** under "Optional features" (OCR)

If items don't match, hit **Check OCR** in the app. It reports whether the engine loads, which languages are available, and if the pack for your game language is missing.

</details>

---

## Open source & security

The whole app is in this repo, [MIT licensed](LICENSE), with no hidden part. The `.exe` in Releases is exactly this source built with electron-builder.

**Network access (full list, verifiable in `main.js`):**

| Endpoint | Why |
| --- | --- |
| `poe.ninja` exchange API | Prices (same endpoint their site uses) |
| `web.poecdn.com` | Item icons |
| `api.github.com` | Release feed for the update check |
| Release `.exe` URL | **Only** when you press "Update now" |
| `ko-fi.com` | **Only** when you click the footer link |

No telemetry, no analytics, no other endpoints. Settings live in one `config.json` under `%APPDATA%\path-of-expedition`. Locally it also reads `poe2_production_Config.ini` from your PoE2 documents folder, only to detect the game language.

**A note on release tags:** versions **1.1.14 - 1.1.17** were published from a working tree that was never committed, so the `v1.1.17` tag GitHub created automatically pointed at the 1.1.13 commit. That source is not recoverable, so the tag now points at the **1.1.18** commit, which contains every 1.1.17 feature plus the audit fixes - the published 1.1.17 binaries are unchanged. **1.1.18 is the first release whose tag matches its source exactly.**

**Build it yourself** (Windows, Node 18+):

```bash
git clone https://github.com/iulicafarafrica/PathOfExpedition2
cd PathOfExpedition2
npm install
npm run preflight   # tests + project invariants (the gate)
npm run dist        # runs the gate again, then builds
```

Executables land in `dist/`. `package-lock.json` pins dependencies, so a fresh clone builds the same thing.

`AGENTS.md` holds the rules for AI-assisted work on this repo.

**Development commands:**

| Command | What it does |
| --- | --- |
| `npm start` | Runs the app from source (no packaging). |
| `npm test` | Regression tests (`test/run.js`) - parser, planner, name matching, locales and the main-process helpers in `lib/`. Runs in CI on every push. |
| `npm run preflight` | The quality gate: tests plus every project invariant (strict CSP, URL allowlist, updater integrity, packaging, release discipline). Runs automatically before every build. |
| `npm run build-names` | Regenerates `data/names/*.json` and `data/names/rev-*.json` from the official PoE2 trade static data (needs network). |
| `npm run update-prices` | Refreshes the static fallback prices in `data/recipes.json` from live poe.ninja (needs network; used by All Combos and offline Planner). |
| `npm run dist` | Builds the portable `.exe` and the NSIS installer into `dist/`. |

**VirusTotal (scan of an earlier build):** [view scan](https://www.virustotal.com/gui/file-analysis/ZDdjNmU3ZDU1YWIxYWQ0NDI1Mjc4NGFlMmU5MDJlNjY6MTc5MjI1ODY3NQ==). Every release has a new hash, so feel free to re-scan the file you downloaded.

<details>
<summary><b>"My antivirus flagged it" — what's going on?</b></summary>

<br>

It happens. A single engine (so far McAfee) reports a name like `Ti!89ED4493BBF4`. That is **not a known virus**: it's the first 12 characters of the file's own SHA-256, which is how McAfee labels *generic heuristic* detections, as opposed to real malware signatures (which carry a family name like `W32.Sality` or `Trojan:Win32/...`).

What triggers the heuristic here:

- the exe is **unsigned** (no code-signing certificate yet)
- the portable build is a self-extracting archive with a bundled Electron runtime
- it spawns a local PowerShell process for OCR, captures a screen region and draws an always-on-top overlay

Signs of a false positive: 1-2 of ~70 engines flagging it, the full source is public, and it contacts no endpoint beyond the list above. If a new scan looks different from that pattern, please open an issue, and hold off running the file until it's checked.

Code signing for releases is in progress and will remove most of these flags.

</details>

---

## Tech

<details>
<summary><b>Click to expand</b></summary>

<br>

- **Electron**: Node.js main process (capture, OCR, prices, overlay, IPC), `contextIsolation` + sandboxed renderer, no remote code, navigation locked down
- **electron-builder**: portable `.exe` and NSIS installer (x64)
- **Vanilla HTML/CSS/JS** UI: five screens (main window, price overlay, rune overlay, region picker, debug), no framework
- **No runtime dependencies**: the shipped app is Electron + this repo's own code - no third-party packages at runtime
- **Strict CSP**: `script-src 'self'` in every renderer (no `unsafe-inline`), all external links behind a host allowlist
- **Performance**: native GPU crop for the screen region, memoised price lookups, cached name maps, buffered async logging
- **Quality**: the main-process logic lives in small pure modules (`lib/`) covered by **99 regression tests**, plus a pre-build gate that refuses to package if an invariant breaks - all running in CI on every push
- **Rune detection**: pure image template matching (33 bundled rune sprites), no OCR
- **Bundled database**: `data/runes.json` (33 runes) + `data/recipes.json` (324 combinations, patch 1.0.0, static fallback prices from a live poe.ninja snapshot), loaded once, fully offline
- **Localized names**: `data/names/<lang>.json` (official trade names, localized → English) and `data/names/rev-<lang>.json` (English → localized, for display), generated from the official trade static data; the game language is read from `poe2_production_Config.ini`, so no manual setup
- **WinRT OCR via PowerShell**: `Windows.Media.Ocr`, `Windows.Graphics.Imaging`, one warm process that restarts with the matching engine when the language changes
- **Web Audio API** for the alert chime, generated in code
- **poe.ninja** exchange API (`/poe2/api/economy/exchange/current/overview`) and image CDN
- **GitHub Releases API** for updates (SHA-256 + size verified, refused if they don't match)

Dev: `npm start` runs it unpackaged, `npm run preflight` runs the gate, `npm run dist` builds both executables into `dist/`.

</details>

---

## Changelog

### 1.6.2 - 2026-12-19

#### Changed
- **Redesigned the "Update available" banner.** It now has an icon, a clear title, a subtitle with the new and current versions, and a "View release" button instead of a single line of centered text. Works in all three themes (parchment, dark, light) and is keyboard accessible (Enter / Space).
- Banner strings were shortened and translated in all 10 UI languages (separate title, subtitle and button label).

### 1.6.1 - 2026-12-19

#### Fixed
- **10x stacks misread by OCR.** When OCR read the stack marker as letters (`IOX`, `1OX`, `l0x`, `1Ox` instead of `10x`), the row was parsed as `1x` and showed the unit price instead of the stack total. Leading stack tokens are now decoded with `O/o -> 0` and `I/l/i -> 1` when followed by an `x` marker, while `IX` / `lx` still parse as `1x`.
- Regression test for OCR-confused 10x stacks (100 tests total).
- Thanks to [@JaySchenk](https://github.com/JaySchenk) ([PR #3](https://github.com/iulicafarafrica/PathOfExpedition2/pull/3)) for reporting and fixing this.

### 1.6.0 - 2026-12-18

#### Added
- **Test region** button in Prices: captures the selected region and shows a preview with the image, raw OCR lines, parsed items and their prices, whether the Runeshape panel was recognised, and a warning when a gap between rows suggests OCR skipped one.
- **Auto-detect** button in Prices: reads the screen with OCR, finds the Runeshape panel title and reward rows, and sets the capture region automatically. The maths is done in display-independent coordinates, so 1080p and 4K (any scaling) yield the same region.
- OCR fixture tests (`test/fixtures/ocr-cases.json`) for scrolled lists, closed panel, missing row and 4K scaling (99 tests total).

#### Changed
- The in-game overlay shows a small warning when a gap between detected rows suggests OCR skipped a row.
- Faster price updates while scrolling with the overlay on: when the detected rows change, an extra scan runs after ~700 ms instead of waiting for the 3-second poll.
- New region-test, auto-detect and row-warning texts are localised in all 10 UI languages.

### 1.5.7 - 2026-12-18

#### Fixed
- When the Runeshape panel is closed, the in-game price overlay now clears within a second. After a scan that no longer finds the panel, the app immediately re-checks (~300ms) instead of waiting for the next 3-second poll and the second scan, while still keeping the overlay through a single failed OCR capture during scrolling.

### 1.5.6 - 2026-12-18

#### Fixed
- In-game price overlay no longer disappears when the Runeshape reward list is scrolled. The panel gate now also accepts known Runeshape rewards from `data/recipes.json` (translated from the game language) when the "Runeshape Combinations" title has scrolled out of the captured region, and the last known rows are kept for one scan before clearing, so a failed OCR capture during scrolling no longer wipes the overlay.
- Overlay window height is no longer capped at 1200 DIP: it is limited by the display space available below the selected region, so lower rows are not cut off on 4K displays or tall regions.

### 1.5.5 - 2026-12-18

#### Fixed
- **Expedition sagas now have live prices.** `Medved's`, `Olroth's`, `Uhtred's` and `Vorana's Saga` were showing no price because poe.ninja serves them under the `Ritual` category, not under `Expedition` (which only holds the Fluxes and the Expedition Logbook). `Ritual` is now fetched as well (6 requests per refresh instead of 5); the static price snapshot and All Combos were refreshed with `npm run update-prices`, which now includes `Ritual` too.
- **Correct poe.ninja links for the current league and category.** Clicking an item row now opens the right page for `Conquerors of Wraeclast`, `HC Conquerors of Wraeclast` and `Hardcore` (the league slugs were missing), and `Ritual` maps to the website's `/omens/` section where the sagas live.
- **Standard and other leagues without a poe.ninja economy.** Standard only has 5 Currency + 4 UncutGems and no Runes or Sagas on poe.ninja, so prices appeared blank. When all category requests succeed but return fewer than 20 items (e.g. Standard, Hardcore), the app now uses the prices from `Conquerors of Wraeclast` instead of showing blank prices. Real network errors still show "prices unavailable".

#### Changed
- `NINJA_TYPES` lives in `lib/prices.js` and is shared by `main.js` and `tools/update-prices.js`, so the app and the static price snapshot always fetch the same poe.ninja categories.

#### Credits
- Thanks to [@JaySchenk](https://github.com/JaySchenk) ([PR #1](https://github.com/iulicafarafrica/PathOfExpedition2/pull/1)) for identifying that poe.ninja files the Expedition sagas under `Ritual` and that the `Conquerors of Wraeclast` / `HC Conquerors of Wraeclast` / `Hardcore` league slugs and the `/omens/` page path were missing.

### 1.5.4 - 2026-12-18

#### Fixed
- All Combos now sorts rows by normalized Divine value (`valueDiv`) instead of comparing raw numbers across divine, exalted and chaos; unpriced rows stay at the end of each category. Previously e.g. Divine Orb x10 was sorted below cheap currency and Aldur's Saga below 74 exalted items.
- Rune names in Rune Planner recipe rows are now clickable and open All Combos filtered by that rune, matching the existing hint.

#### Changed
- `npm run update-prices` also writes `valueDiv` and refreshed the static price snapshot from live poe.ninja.

### 1.5.3 - 2026-12-18

#### Changed
- Static fallback prices in `data/recipes.json` are now a snapshot from live poe.ninja (default league Conquerors of Wraeclast) instead of stale PoE2DB values; they are shown in All Combos and used offline by the Rune Planner.
- Rune Planner price lookups now use exact name matching for rewards and input runes, so a reward missing from poe.ninja (for example Greater Vision Rune) no longer picks a similar item's price (Greater Iron Rune).

#### Added
- `tools/update-prices.js` and `npm run update-prices` refresh the static price snapshot from poe.ninja.

### 1.5.2 - 2026-12-18

#### Changed
- Rune Planner database updated to Path of Exile 2 1.0.0 from PoE2DB: 324 Runeshape combinations. Added Ancient Rune of Blades, Ancient Rune of Extraction and Ancient Rune of Mechanism, renamed Rune of Acrobatics to Rune of Liberation, added Unique Sword and updated Swift Alloy; removed Refutation and Refutation (Level 20). Static fallback prices and rune combo counts refreshed.
- Added `tools/build-runeshape.js` to regenerate recipes and rune data from the PoE2DB Runeshape page.

### 1.5.1 - 2026-12-18

#### Changed
- Faster startup: Rune Planner and All Combos data/rendering are now lazy-loaded on first tab open, and rune template images load only when the planner is used. Temporary-file cleanup and the startup config save run after the window is created.

### 1.5.0 - 2026-12-18

#### Added
- Run session timer now starts at the first counted drop and measures only active time while the Expedition panel is detected; it pauses when the panel disappears. Old empty sessions are migrated to an unstarted timer.
- Automatic run handling: if the panel is missing for at least 2 minutes, the next drop archives the previous run and starts a new one; changing league archives the current run as well.
- Session metadata now separates drops (rows), items (sum of stack quantities) and unpriced drops; the panel-total tile is labelled Current panel to avoid confusion with the run total.

#### Changed
- Session history stores active duration, units and unpriced drops; Divine/hour is calculated from active time instead of wall-clock time.

### 1.4.1 - 2026-12-18

#### Fixed
- Item icons load again: poe.ninja now returns absolute assets.poe.ninja URLs; the app accepts both assets.poe.ninja and web.poecdn.com, and the content security policy allows the new host in the main window and both overlays.
- CSS variables for the switch track, filter chips, input and status colours are now defined in all three themes; removed a dead session reference left after the redesign.

### 1.4.0 - 2026-12-11

#### Added
- Redesigned main window layout: grouped toolbar (League, Filter, Capture, Actions), a price card with column headers, a session rail with stat tiles, and a settings drawer grouped by Appearance, Alerts, Overlay style and Data.
- Session tiles for drops, best drop, run time and panel total, with Reset run and History actions and a visible previous-runs list.

#### Changed
- Flat visual language across the main window: larger corner radii on controls and cards, lighter surfaces with thin borders, a darker parchment background, and larger base type sizes.
- The minimum-value filter now uses a switch control, matching the quick filter chips.
- Main window zoom adjusted to 1.0 to match the new type sizes. The in-game overlay, OCR and themes behaviour are unchanged.

#### Fixed
- Undefined CSS variables for the switch track, chip state and input surfaces, which could leave those controls unpainted.
- Tabs are now real buttons with selected state, the settings drawer closes with Escape, and keyboard focus is visible on interactive controls.

### 1.3.2 - 2026-12-08

#### Added
- Support for the Conquerors of Wraeclast league, including its Hardcore variant, and the new league as the default for new installations.
- League list refreshed from poe.ninja's index state, with a local fallback. Legacy leagues remain available for existing characters.

#### Changed
- When poe.ninja has not published prices for a league yet, the app now says so explicitly instead of showing an old or empty price snapshot.

### 1.3.1 - 2026-11-21

#### Added
- Refresh prices button in the Prices toolbar, also available under Options > Refresh prices.

#### Changed
- Manual price refresh now re-prices the items already displayed without starting a new OCR scan.

#### Fixed
- The Prices updated timestamp now updates after every fetch: on launch, on the automatic 30-minute refresh, and on manual refresh.

### 1.3.0 - 2026-11-21

#### Added
- UI themes: Parchment, Dark and Light. The selected theme is saved between sessions.
- Larger interface scale for improved readability.

#### Changed
- Larger cards on the Other tools tab.
- The Buy me a coffee link now points to [ko-fi.com/nr5xdev](https://ko-fi.com/nr5xdev).
- Theme changes apply only to the application window; the in-game overlay and OCR behaviour are unaffected.

#### Security
- External URL allowlist reduced to the links actually used by the application.

<details>
<summary>Older releases (1.2.x)</summary>

<br>

### 1.2.2 - 2026-11-21

#### Changed
- Other tools entries renamed to PoE 1 and 2 Chat Alert and PoE 1 & 2 Trade Watcher.
- Both action buttons renamed to Get tool.

### 1.2.1 - 2026-11-21

#### Changed
- Both Other tools buttons now link to [nr5x.dev/path-of-exile](https://nr5x.dev/path-of-exile).
- Updated descriptions for Chat Alert and Trade Watcher.

#### Security
- External URL allowlist updated; the previous GitHub and Chrome Web Store entries were removed.

### 1.2.0 - 2026-11-21

#### Added
- Configurable sound alert threshold: 1, 5, 10 or 20 Divine.
- Quick filter chips for the price list: All, 1+ and 10+.
- Session summary with total Divine per run, drop count, best drop, Divine per hour, Reset run, and the last 10 runs.
- Overlay style settings: opacity, text size, bar scale, text colour and highlight colour.

#### Fixed
- A startup issue that could reset the saved configuration due to the initialisation order of the alert threshold value.

</details>

The complete history is maintained in [CHANGELOG.md](CHANGELOG.md).

---

## Feedback & support

Got an idea, a bug or a feature request? [Open an issue](https://github.com/iulicafarafrica/PathOfExpedition2/issues).

If it saves you a headache (or a few exalted), a coffee is appreciated:

[![Buy me a coffee](https://img.shields.io/badge/Support-Buy%20me%20a%20coffee-ffdd00?style=for-the-badge&logoColor=black)](https://ko-fi.com/nr5xdev)
