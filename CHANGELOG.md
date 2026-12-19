# Changelog

All notable changes to Path of Expedition. This project follows Semantic
Versioning; each release is tagged `vX.Y.Z` and matches the version in
`package.json`.

## [1.6.2] - 2026-12-19

### Changed
- **Redesigned the "Update available" banner.** It now has an icon, a clear title, a subtitle with the new and current versions, and a "View release" button instead of a single line of centered text. Works in all three themes (parchment, dark, light) and is keyboard accessible (Enter / Space).
- Banner strings were shortened and translated in all 10 UI languages (separate title, subtitle and button label).

## [1.6.1] - 2026-12-19

### Fixed
- **10x stacks misread by OCR.** When OCR read the stack marker as letters (`IOX`, `1OX`, `l0x`, `1Ox` instead of `10x`), the row was parsed as `1x` and showed the unit price instead of the stack total. Leading stack tokens are now decoded with `O/o -> 0` and `I/l/i -> 1` when followed by an `x` marker, while `IX` / `lx` still parse as `1x`.

### Tests
- Regression test for OCR-confused 10x stacks (100 tests total).

### Credits
- Thanks to [@JaySchenk](https://github.com/JaySchenk) ([PR #3](https://github.com/iulicafarafrica/PathOfExpedition2/pull/3)) for reporting and fixing this.

## [1.6.0] - 2026-12-18

### Added
- **Test region** button in Prices: captures the selected region and shows a preview with the image, raw OCR lines, parsed items and their prices, whether the Runeshape panel was recognised, and a warning when a gap between rows suggests OCR skipped one.
- **Auto-detect** button in Prices: reads the screen with OCR, finds the Runeshape panel title and reward rows, and sets the capture region automatically. The maths is done in display-independent coordinates, so 1080p and 4K (any scaling) yield the same region.
- OCR fixture tests (`test/fixtures/ocr-cases.json`) for scrolled lists, closed panel, missing row and 4K scaling (99 tests total).

### Changed
- The in-game overlay shows a small warning when a gap between detected rows suggests OCR skipped a row.
- Faster price updates while scrolling with the overlay on: when the detected rows change, an extra scan runs after ~700 ms instead of waiting for the 3-second poll.
- New region-test, auto-detect and row-warning texts are localised in all 10 UI languages.

## [1.5.7] - 2026-12-18

### Fixed
- When the Runeshape panel is closed, the in-game price overlay now clears within a second. After a scan that no longer finds the panel, the app immediately re-checks (~300ms) instead of waiting for the next 3-second poll and the second scan, while still keeping the overlay through a single failed OCR capture during scrolling.

## [1.5.6] - 2026-12-18

### Fixed
- In-game price overlay no longer disappears when the Runeshape reward list is scrolled. The panel gate now also accepts known Runeshape rewards from `data/recipes.json` (translated from the game language) when the "Runeshape Combinations" title has scrolled out of the captured region, and the last known rows are kept for one scan before clearing, so a failed OCR capture during scrolling no longer wipes the overlay.
- Overlay window height is no longer capped at 1200 DIP: it is limited by the display space available below the selected region, so lower rows are not cut off on 4K displays or tall regions.

## [1.5.5] - 2026-12-18

### Fixed
- **Expedition sagas now have live prices.** `Medved's`, `Olroth's`, `Uhtred's` and `Vorana's Saga` were showing no price because poe.ninja serves them under the `Ritual` category, not under `Expedition` (which only holds the Fluxes and the Expedition Logbook). `Ritual` is now fetched as well (6 requests per refresh instead of 5); the static price snapshot and All Combos were refreshed with `npm run update-prices`, which now includes `Ritual` too.
- **Correct poe.ninja links for the current league and category.** Clicking an item row now opens the right page for `Conquerors of Wraeclast`, `HC Conquerors of Wraeclast` and `Hardcore` (the league slugs were missing), and `Ritual` maps to the website's `/omens/` section where the sagas live.
- **Standard and other leagues without a poe.ninja economy.** Standard only has 5 Currency + 4 UncutGems and no Runes or Sagas on poe.ninja, so prices appeared blank. When all category requests succeed but return fewer than 20 items (e.g. Standard, Hardcore), the app now uses the prices from `Conquerors of Wraeclast` instead of showing blank prices. Real network errors still show "prices unavailable".

### Changed
- `NINJA_TYPES` lives in `lib/prices.js` and is shared by `main.js` and `tools/update-prices.js`, so the app and the static price snapshot always fetch the same poe.ninja categories.

### Credits
- Thanks to [@JaySchenk](https://github.com/JaySchenk) ([PR #1](https://github.com/iulicafarafrica/PathOfExpedition2/pull/1)) for identifying that poe.ninja files the Expedition sagas under `Ritual` and that the `Conquerors of Wraeclast` / `HC Conquerors of Wraeclast` / `Hardcore` league slugs and the `/omens/` page path were missing.

## [1.5.4] - 2026-12-18

### Fixed
- All Combos now sorts rows by normalized Divine value (`valueDiv`) instead of comparing raw numbers across divine, exalted and chaos; unpriced rows stay at the end of each category. Previously e.g. Divine Orb x10 was sorted below cheap currency and Aldur's Saga below 74 exalted items.
- Rune names in Rune Planner recipe rows are now clickable and open All Combos filtered by that rune, matching the existing hint.

### Changed
- `npm run update-prices` also writes `valueDiv` and refreshed the static price snapshot from live poe.ninja.

## [1.5.3] - 2026-12-18

### Changed
- Static fallback prices in `data/recipes.json` are now a snapshot from live poe.ninja (default league Conquerors of Wraeclast) instead of stale PoE2DB values; they are shown in All Combos and used offline by the Rune Planner.
- Rune Planner price lookups now use exact name matching for rewards and input runes, so a reward missing from poe.ninja (for example Greater Vision Rune) no longer picks a similar item's price (Greater Iron Rune).

### Added
- `tools/update-prices.js` and `npm run update-prices` refresh the static price snapshot from poe.ninja.

## [1.5.2] - 2026-12-18

### Changed
- Rune Planner database updated to Path of Exile 2 1.0.0 from PoE2DB: 324 Runeshape combinations. Added Ancient Rune of Blades, Ancient Rune of Extraction and Ancient Rune of Mechanism, renamed Rune of Acrobatics to Rune of Liberation, added Unique Sword and updated Swift Alloy; removed Refutation and Refutation (Level 20). Static fallback prices and rune combo counts refreshed.
- Added `tools/build-runeshape.js` to regenerate recipes and rune data from the PoE2DB Runeshape page.

## [1.5.1] - 2026-12-18

### Changed
- Faster startup: Rune Planner and All Combos data/rendering are now lazy-loaded on first tab open, and rune template images load only when the planner is used. Temporary-file cleanup and the startup config save run after the window is created.

## [1.5.0] - 2026-12-18

### Added
- Run session timer now starts at the first counted drop and measures only active time while the Expedition panel is detected; it pauses when the panel disappears. Old empty sessions are migrated to an unstarted timer.
- Automatic run handling: if the panel is missing for at least 2 minutes, the next drop archives the previous run and starts a new one; changing league archives the current run as well.
- Session metadata now separates drops (rows), items (sum of stack quantities) and unpriced drops; the panel-total tile is labelled Current panel to avoid confusion with the run total.

### Changed
- Session history stores active duration, units and unpriced drops; Divine/hour is calculated from active time instead of wall-clock time.

## [1.4.1] - 2026-12-18

### Fixed
- Item icons load again: poe.ninja now returns absolute assets.poe.ninja URLs; the app accepts both assets.poe.ninja and web.poecdn.com, and the content security policy allows the new host in the main window and both overlays.
- CSS variables for the switch track, filter chips, input and status colours are now defined in all three themes; removed a dead session reference left after the redesign.

## [1.4.0] - 2026-12-11

### Added
- Redesigned main window layout: grouped toolbar (League, Filter, Capture, Actions), a price card with column headers, a session rail with stat tiles, and a settings drawer grouped by Appearance, Alerts, Overlay style and Data.
- Session tiles for drops, best drop, run time and panel total, with Reset run and History actions and a visible previous-runs list.

### Changed
- Flat visual language across the main window: larger corner radii on controls and cards, lighter surfaces with thin borders, a darker parchment background, and larger base type sizes.
- The minimum-value filter now uses a switch control, matching the quick filter chips.
- Main window zoom adjusted to 1.0 to match the new type sizes. The in-game overlay, OCR and themes behaviour are unchanged.

### Fixed
- Undefined CSS variables for the switch track, chip state and input surfaces, which could leave those controls unpainted.
- Tabs are now real buttons with selected state, the settings drawer closes with Escape, and keyboard focus is visible on interactive controls.

## [1.3.2] - 2026-12-08

### Added
- Support for the Conquerors of Wraeclast league, including its Hardcore variant, and the new league as the default for new installations.
- League list refreshed from poe.ninja's index state, with a local fallback. Legacy leagues remain available for existing characters.

### Changed
- When poe.ninja has not published prices for a league yet, the app now says so explicitly instead of showing an old or empty price snapshot.

## [1.3.1] - 2026-11-21

### Added
- Refresh prices button in the Prices toolbar, also available under Options > Refresh prices.

### Changed
- Manual price refresh now re-prices the items already displayed without starting a new OCR scan.

### Fixed
- The Prices updated timestamp now updates after every fetch: on launch, on the automatic 30-minute refresh, and on manual refresh.

## [1.3.0] - 2026-11-21

### Added
- UI themes: Parchment, Dark and Light. The selected theme is saved between sessions.
- Larger interface scale for improved readability.

### Changed
- Larger cards on the Other tools tab.
- The Buy me a coffee link now points to ko-fi.com/nr5xdev.
- Theme changes apply only to the application window; the in-game overlay and OCR behaviour are unaffected.

### Security
- External URL allowlist reduced to the links actually used by the application.

## [1.2.2] - 2026-11-21

### Changed
- Other tools entries renamed to PoE 1 and 2 Chat Alert and PoE 1 & 2 Trade Watcher.
- Both action buttons renamed to Get tool.

## [1.2.1] - 2026-11-21

### Changed
- Both Other tools buttons now link to nr5x.dev/path-of-exile.
- Updated descriptions for Chat Alert and Trade Watcher.

### Security
- External URL allowlist updated; the previous GitHub and Chrome Web Store entries were removed.

## [1.2.0] - 2026-11-21

### Added
- Configurable sound alert threshold: 1, 5, 10 or 20 Divine.
- Quick filter chips for the price list: All, 1+ and 10+.
- Session summary with total Divine per run, drop count, best drop, Divine per hour, Reset run, and the last 10 runs.
- Overlay style settings: opacity, text size, bar scale, text colour and highlight colour.

### Fixed
- A startup issue that could reset the saved configuration due to the initialisation order of the alert threshold value.
