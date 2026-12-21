# Changelog

All notable changes to Path of Expedition. This project follows Semantic
Versioning; each release is tagged `vX.Y.Z` and matches the version in
`package.json`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`.

## [2.0.3] - 2026-12-21

### Changed
- **Smaller header logo.** The wordmark logo in the app header is now 36 px high (was 52 px), so the
  header is more compact and leaves more room for the tabs. The rest of the layout, the tabs, the
  options drawer and the elastic window scaling (35%-140%) are unchanged.
- **Signed updates (Minisign).** The updater now also downloads the `.sig` file published next to the
  installer in the GitHub release and verifies its **Minisign** signature with a public key embedded
  in the app, on top of the existing size + SHA-256 check. It does this twice: on the downloaded bytes
  and again on the file written to disk, immediately before launching it. A release without a valid
  `.sig` is refused, so a compromised GitHub account/release can no longer push an arbitrary
  executable. (Clients older than 2.0.3 do not check the signature; all releases from 2.0.3 on are
  signed.)
- **Single `reqwest` version (0.13).** The app now uses the same `reqwest` 0.13.5 as the telemetry
  plugin instead of also bundling 0.12.28. Our HTTP client (poe.ninja, GitHub API/update downloads)
  calls `.no_proxy()`, so it still connects directly and ignores `HTTP_PROXY`/`HTTPS_PROXY`/system
  proxy settings; TLS trust uses the Windows certificate store via `rustls-platform-verifier`.
- **WebView2 SmartScreen left enabled.** All windows now pass explicit WebView2 arguments without
  `msSmartScreenProtection` (keeping the `msWebOOUI`/`msPdfOOUI` disables and audio autoplay for
  alerts), instead of inheriting wry's default that turned WebView2 SmartScreen off.

### Notes
- Patch release: same features as 2.0.2. Installs as an automatic update and keeps your settings.
- The update signing key is offline and not part of the repository; each release uploads the
  `.exe` + matching `.exe.sig` files.

## [2.0.2] - 2026-12-20

### Fixed
- **Overlay item names reappearing even when Names was OFF.** Tauri's `emit` delivers an event to every
  window and the JS listeners are registered with target `Any`, so the raw main-window `scan` payload
  (which lacked `hideNames`) also reached the overlay whenever the overlay's deduplicated update was
  skipped (same rows on the next 3 s scan) or the scan failed - and the overlay rendered names again
  (a failed scan could also clear the bars). `broadcast` now enriches every payload with `hideNames` and
  `minDivine`, and the overlay ignores payloads without `hideNames` or with OCR errors.
  **Item names now default to OFF** (`hide_names: true`); existing configs are migrated once
  (`namesDefaultOff`) so the app starts with names hidden, and re-enabling Names still persists.
- **Overlay prices drifting lower than the in-game rows after Windows display scaling changes or moving
  across monitors.** Tauri's cached window scale factor can stay stale (e.g. 1.0 while WebView2 renders at
  1.25), and changing display scaling (100% ↔ 125% ↔ 150%) or moving windows across monitors could slide
  the bars progressively downward. Overlay window sizing/positions now use the live Win32
  `GetDpiForMonitor` value for the overlay's monitor and the captured region, and the renderer converts
  physical rows to CSS with its real `window.devicePixelRatio`. Bars stay aligned at any scaling
  (verified: 125 px physical rows → 125 px physical bars at 125% scaling, even with a stale payload scale).
- **Legend covering the last price bars.** The overlay window now reserves 150 CSS px below the last row
  (was 110), so the 4-line legend sits under the last bar instead of hiding the bottom reward rows.
- **Price bars jittering / moving down slightly when hovering or clicking in-game.** Row Y positions are
  stabilized between scans (same item within 20 physical px keeps its previous Y), rows are sorted top
  to bottom, and the UI is no longer re-rendered when a scan returns identical rows/prices/session
  (previously animated game frames caused a fresh OCR + re-render every 3 s even when nothing changed).
- **Auto-detect producing a huge region and missing the panel.** Full-screen auto-detect now chains
  explicit-quantity rows to the panel title (within 160 DIP) and always accepts known rewards from
  `recipes.json`; far-away HUD/chat text like `3x ...` no longer stretches the region over the whole
  screen (which led to "panel anchor missing" and no prices until the region was re-selected).

### Changed
- **"Update available" banner restyled** in all themes: black bar (`#050505`) with a gold border, animated
  golden title text (moving shine), a light sweep across the bar and a softly pulsing/moving arrow icon
  (disabled automatically with `prefers-reduced-motion`). CTA button is dark with gold text.
- **New logo in the header.** The old diamond + `Path of Expedition` text mark is replaced by the
  transparent wordmark logo (`src/img/logo.png`, 720x108, empty top/bottom margins trimmed to the
  lettering) rendered 52 px high, with only the league name centered underneath (no `· poe.ninja`
  suffix). The logo sits cleanly on the parchment, dark and light themes (works at every elastic zoom level).
- **Elastic main-window scaling (35%-140%)**: the whole interface (buttons, tabs, menus, options drawer,
  panels, text) scales uniformly with the window size against a fixed base layout (~1320×760 CSS px).
  Resizing the window smaller shrinks everything proportionally (like a scaled picture) and resizing it
  larger grows it back — the layout never reflows/wraps and the menus stay exactly in place (also verified
  with longer locales such as German). The window can now be shrunk down to **35%** of the base layout
  (minimum window inner size 462×266 DIP; previously it stopped at 85% / 1122×646), so it fits in a corner
  of the screen. The old narrow-width (`<700 px`) one-column fallback was removed, so the layout no longer
  reflows at small sizes, and the Options drawer and Region test modal fill the window height at every
  zoom level. At very small sizes text and buttons become tiny but stay laid out identically. In-game
  overlays are unchanged.
- **Telemetry is on by default (opt-out).** Fresh installs start with `telemetry:true` (`telemetryConsent:1`),
  so **Options → Privacy → Send anonymous usage statistics** is checked and the project can see how many
  users it has. Unticking stops collection (`telemetry:false`); configs from 2.0.0/2.0.1 without
  `telemetryConsent` keep their stored choice (explicit opt-outs stay off) and get `telemetryConsent:1`.
  Localized descriptions updated in all 10 languages.
- **CSP without `'unsafe-inline'`.** `style-src 'self'` only; Tauri injects per-load random nonces into
  every `<style>` block. Overlay/rune bars are positioned through the CSSOM (`element.style.top`) and
  sparkline colors moved to CSS classes.
- **Hardened release build** (`tools/tauri-build.js`, used by `npm run build`): `--remap-path-prefix` for
  Rust paths and `/d1trimfile` for C dependencies remove local usernames/cargo registry paths from the
  binary; `-C control-flow-guard` enables CFG (Control Flow Guard).
- **poe.ninja resilience:** failed or partial refreshes back off 15 → 30 → 60 minutes for automatic
  retries (stale retries respect the backoff); the manual Refresh button is debounced to 5 seconds.
- Local debug log no longer includes the config path/username; it remains local-only (no OCR text).
### Tests
- New core tests: auto-detect with far-away explicit noise vs known rewards; telemetry default-on (new
  installs on, old explicit opt-out preserved); overlay names default-off with one-time migration -
  71 unit + 3 integration tests.
- Fixes: overlay names reappearing when Names was OFF, overlay bars drifting after display-scaling
  changes, and the auto-detect false-positive where rows were detected far from the panel title.

## [2.0.0] - 2026-12-19

**Major rewrite: the app is now built with Rust + Tauri 2 instead of Electron.**
Same features, same overlay, same planner, same UI — in a much smaller and faster package.

### Highlights

- **Rust + Tauri 2 backend.** Electron/Node is gone; the whole backend (windows, IPC, scan pipeline,
  OCR, capture, updater, config/session/prices persistence) is Rust, with Tauri 2 (WebView2 on Windows).
  The existing HTML/CSS/vanilla-JS renderer is kept, so the interface looks and works like before.
- **Tiny installer.** `Path of Expedition_2.0.0_x64-setup.exe` is about **3.1 MB** (vs ~94 MB for the
  1.6.4 Electron installer — roughly 30× smaller). No Chromium and no Node runtime are bundled; the app
  uses the WebView2 runtime already present on Windows 10/11. The bare `path-of-expedition.exe` is ~8.5 MB.
- **Native OCR in-process.** `Windows.Media.Ocr` is called directly from Rust through the `windows`
  crate. No PowerShell, no helper processes, no `.ps1`/PNG files written to `%TEMP%` while scanning.
- **Native screen capture.** Win32 GDI (`BitBlt` on the desktop DC) captures only the selected region
  in physical pixels. Multi-monitor, mixed DPI (125% / 150%), secondary monitors and monitors with
  negative coordinates are supported.
- **Same feature set as 1.6.4**, including the 1.6.3/1.6.4 fixes below.

### Added / ported to Rust + Tauri

- **Pricing**: poe.ninja live prices for Currency, Runes, Expedition, Verisium, Uncut Gems and
  Omens/Sagas (6 categories fetched in parallel), exchange rates, offline price snapshot with rates,
  display rounding identical to poe.ninja, 7-day trend and sparkline, market-mover highlight, item
  icons and poe.ninja item links, min-value filter, refresh prices (including instant re-pricing of
  the rows on screen without a new OCR pass), league switch (resets the current run and re-prices).
- **Scan pipeline**: 3 s polling with overlay on / 30 s in background, unchanged-frame skip
  (no redundant OCR), panel anchor gate with 300 ms confirm after a miss, rapid follow-up scan after
  scrolling (~700 ms), row-gap warning, panel-missing hysteresis, chat/noise filtering.
- **Session stats**: drops, units, unpriced count, best drop, Divine/hour, 10-run history, reset,
  automatic new run after the panel has been missing for 2 minutes, atomic `session.json`.
- **Overlays**: transparent, always-on-top, click-through, placed in the strip to the right of the
  region (`x = region.x + region.width`, 420 CSS px wide, DPI-aware), auto-height following the rows,
  live overlay style (opacity, text size, bar scale, text and accent colors), hide names, min filter,
  legend and row-warning hint. The overlay sits outside the OCR region, so it can be captured/screen-recorded.
- **Rune overlay + rune reader**: second click-through overlay beside the rune region; `rune_frame`
  captures the rune region only while the game window is in the foreground; `capture_runes` for the
  **Read runes** button in the Rune Planner; bundled rune art in `src/data/runes`.
- **Rune Planner**: 33 runes, 324 recipes, exact/contains matches with value sorting, cost/net
  calculation (when rune prices are available), danger scores, propagate advice, chase list
  (Mirror of Kalandra, 10× Divine Orb, Boons), All Combos tab.
- **Languages**: 10 UI languages (EN, NL, DE, FR, ES, PT-BR, RU, JA, KO, TH), game language detection
  from `poe2_production_Config.ini` and from OCR text, localized item names matched to English through
  bundled trade-database maps (`de/fr/es/pt/ru/ja/ko/th`), language-aware OCR engine selection with
  fallback to `en-US`.
- **Options / UI**: language, game language, font, theme (parchment/dark/light), alert threshold and
  sound alert, hide names, overlay style, overlay style reset, min filter, refresh prices, check OCR,
  update, debug window, settings drawer.
- **Region tools**: **Select region** (frameless, resizable, draggable selector; Enter saves, Esc /
  Alt+F4 / close cancels and restores overlays), **Test region** (capture preview + raw OCR lines +
  parsed rows + prices + panel/title detection + gap warning), **Auto-detect** (full-screen OCR on
  the game's monitor first, DIP-independent region math, then falls back to cursor/primary monitors).
- **Debug window**: live application log with delta updates and the raw OCR lines of the last scan;
  only the debug window has permission to read logs.
- **Main window**: created in Rust, hidden until the page finishes loading (no white flash, with a
  safety fallback), background color, window position/size saved on close and restored on next start,
  navigation guard, new windows denied.
- **Single instance**: launching again focuses the existing window. Closing the main window exits
  the app and closes the overlays.
- **Auto-update**: checks GitHub Releases at startup and every 30 minutes; shows the redesigned
  update banner from 1.6.2; downloads the installer chosen in Rust, verifies host allowlist
  (`github.com` / `objects.githubusercontent.com`), size and SHA-256, writes it into a private temp
  directory with `create_new`, re-verifies SHA-256 from disk and only then launches it. No `.sig`
  files are required.
- **Offline & periodic tasks**: prices refresh every 30 min, stale/empty cache retried every 5 min,
  league list refreshed every 6 h; offline snapshot used when poe.ninja is unreachable.

### Security & hardening (all applied)

- **Per-window least-privilege capabilities (Tauri ACL)**:
  - `main`: only the app commands + `core:event:allow-listen` / `allow-unlisten` (no `core:default`,
    no `allow-rune-frame`);
  - `overlay`: `get_config` + event listen/unlisten;
  - `rune-overlay`: `get_config`, `planner_data`, `rune_frame` + event listen/unlisten;
  - `debug`: `get_config`, `get_debug` + event listen/unlisten;
  - `select`: `get_config`, `region_selected`, `core:window:allow-start-dragging`, `allow-close`.
  - No renderer permission for Aptabase; analytics events can only be sent from Rust.
- **`withGlobalTauri: false`**: `window.__TAURI__` no longer exists in any page. A 17 KB local API
  bundle (`src/tauri-api.bundle.js`, built with esbuild from `@tauri-apps/api`) exposes only
  `invoke`, `listen` and `getCurrentWindow` as `window.__TAURI_API__`, used by `src/tauri-shim.js`.
- **Navigation locked down**: every window (main, overlay, debug, select) has an `on_navigation`
  guard that only allows local app origins (`tauri://localhost` / `http://tauri.localhost`, or
  `http://127.0.0.1:1430` in dev) and denies all new-window requests (`on_new_window → Deny`).
  External links still go only through `open_external` with origin check + strict allowlist.
- **CSP**: single policy in `tauri.conf.json` (no `<meta>` CSP in pages) with `default-src 'self'`,
  `script-src 'self'`, `object-src 'none'`, `base-uri 'self'`, `form-action 'self'`, `connect-src`
  only IPC and images only from `self`, `data:`, `web.poecdn.com` and `assets.poe.ninja`.
  `dangerousDisableAssetCspModification: ["style-src"]` keeps the declared `style-src 'self'
  'unsafe-inline'` effective in release (Tauri otherwise adds a style nonce and ignores
  `'unsafe-inline'`, which blocked the overlay's inline `top:` positions).
- **Region selection validated in Rust**: `region_selected` checks the sender is the `select` window
  and reads the real window geometry (outer position + inner size, physical pixels) — coordinates
  sent by JavaScript are ignored. Region changes reset scan caches and polling.
- **Updater**: asset chosen in Rust (not by the renderer), host allowlist, size + SHA-256 required,
  private temp dir with `create_new`, re-verification from disk immediately before launch.
- **Content security in renderer**: existing `esc()` escaping preserved; `open_item` builds the
  poe.ninja URL in Rust from validated league/category/slug components.
- **Atomic persistence**: `poe_core::atomic::write_atomic` (unique temp file + fsync + rename) for
  config, session, price cache and analytics state. Corrupt config is kept as `config.json.bad`.
- **No PowerShell, no temp scripts or temp PNGs** during OCR/scan (removes the `%TEMP%` script and
  AV-heuristic findings from the 1.6.2 audit by construction).
- **Electron audit findings** (13 findings on 1.6.2): the hardening added in Electron 1.6.4 is either
  carried over in Rust (updater staging, atomic writes, CSP directives, allowlisted links) or
  eliminated by design (Electron fuses, Node runtime, IPC sender/frame validation → Tauri capabilities
  + per-window ACL; PowerShell in `%TEMP%` → native in-process OCR/capture).

### Security tests & verification performed

- **External audit verification**: all 13 findings of the static audit on 1.6.2 were verified against
  the code and binaries (fuse values, Authenticode `NotSigned` on all builds, PS scripts in `%TEMP%`,
  predictable update path, non-atomic writes, IPC without sender validation, CSP directives,
  permission handlers, `file://`, sync I/O, dev-only npm audit). The audit was ~90% accurate;
  corrections and accepted-risk items were documented. The 1.6.4 fixes were verified (fuses
  `0 1 0 0 1 1 0 1 1`, IPC per-window preload, deny permissions, CSP, atomic writes, `-EncodedCommand`,
  private update staging) and the Tauri port was checked against the same list.
- **Automated tests** (`cargo test -p poe-core`): **68 unit tests + 3 integration tests**:
  - config defaults, corrupt-file handling (`*.bad`), bad-value normalization, window bounds
    validation, overlay style normalization/patching;
  - atomic write behaviour, URL allowlist (lookalike/evil URLs blocked), external link rules;
  - updater: host allowlist (userinfo/host suffix/http rejected), missing digest/size rejected,
    size mismatch rejected, tampered bytes rejected, Setup asset preferred, version comparison;
  - prices: level and word guards (`Thaumaturgic Flux (Level 10)` not matched to Level 13,
    `Greater Vision Rune` not matched to Greater Iron Rune, OCR `2O` → 20), fuzzy matching,
    league normalization/filters, overview parsing, snapshot roundtrip and rate derivation,
    poe.ninja display rounding;
  - session: only new rows counted, duplicate stacks, best drop, units/unknown counting, active
    timer, per-hour floor, reset/history limit, panel-missing auto run, corrupt data sanitize;
  - planner: rune normalization, exact/contains matching, price sorting, cost/net, danger, advice,
    chase list, recipe list mapping;
  - OCR parser/region: row multipliers (`3x`, `IOX`/`l0x` = 10x, `IX`/`lx` = 1x, chat lines not
    explicit items), localized panel titles rejected as items, panel detection by title or known
    rewards (with translation), row-gap detection at 1080p and 4K, auto-detect region identical at
    1080p and 4K, integration fixtures in `crates/core/tests/ocr_fixtures.rs`;
  - localized names: NFKD normalization, diacritics/apostrophes, non-Latin scripts kept, client
    language parsing, prefix/fuzzy localized-to-English resolution, language detection counts.
- **Runtime security checks on dev and packaged release builds** (WebView2 with remote debugging):
  - navigation guard: `location.href = "https://example.com"` stays on the local page;
    `window.open("https://example.com")` returns `null` and opens nothing;
  - `typeof window.__TAURI__ === "undefined"` in main, overlay, debug and select pages; API bundle
    present with only `invoke`, `listen`, `getCurrentWindow`;
  - restricted capability sets work: overlay renders bars and receives live style/font/language
    events; debug window reads config + logs; select window drags, saves (Enter) and cancels
    (close/Esc) with overlays restored; zero console errors in main/overlay/debug;
  - release CSP: overlay bars get their inline `top:` styles applied (`69px … 372px`), zero CSP
    or console errors;
  - region selection on a secondary monitor and on a portrait monitor with negative coordinates
    (`-900,100`) captures and OCRs correctly; overlay positions at `region.x + region.width` with
    420 CSS px width at 100% and 125% DPI;
  - live OCR on a real Expedition panel: 7 rows priced correctly (alloys + Orb of Alchemy,
    `2x Runic Alloy` with unit and stack total, trends), session 7 drops / 8 units, overlay aligned
    row by row;
  - updater check returns clean data and does not offer the older 1.6.4 release;
  - telemetry opt-out: with `telemetry:false` no event is queued and `analytics-state.json` is not
    created; toggling in **Options → Privacy** persists and shows the localized status;
  - single-instance, graceful close (window bounds saved, process exits cleanly).
- **Not done yet**: code signing (Authenticode certificate pending) — SmartScreen may warn on first run.

### Privacy

- **Anonymous usage stats via Aptabase** (`tauri-plugin-aptabase`, project "Path of expedition",
  EU servers, key `A-EU-4396984393`). Events are sent **only from Rust**:
  `app_started` (each launch; Aptabase adds OS + version + locale + WebView2 version + random
  in-memory session id), `first_run` (first launch after install = confirmed new install),
  `app_updated` (`from` → `to`, first launch after a new version = update actually launched),
  `update_started` (Update clicked), `overlay_toggled`, `rune_overlay_toggled`.
  No personal data, no game data, no OCR content, no item names, no league, no screen region.
- **Opt-out** in **Options → Privacy → “Send anonymous usage statistics”** (default on; `telemetry`
  in `config.json`). When off, no event is sent and `analytics-state.json` is not written; events
  already queued while it was on are flushed before disabling. The renderer has no `aptabase`
  permission, so pages cannot send arbitrary events.
- Text shown to users (release notes / README / tooltip):

  > To help us improve the app, we send a few anonymous stats: app version, operating system and
  > language. No personal data and nothing about your game. You can turn it off anytime in
  > Options → Privacy.
- Download counts are tracked separately from GitHub Releases (`npm run stats:downloads`,
  `tools/release-stats.js`), with no data collected from users.

### UI / branding

- Footer credit is now **`made by nr5x.dev`** (was `made by iulian.icb`).
- The Ko-fi button now says **“Support this project”** (was “Buy me a coffee”) and was moved to the
  **top-right of the header**, next to the settings button; localized in all 10 UI languages
  (EN “Support this project”, NL “Steun dit project”, DE “Projekt unterstützen”, FR “Soutenir ce
  projet”, ES “Apoya este proyecto”, PT “Apoie este projeto”, RU “Поддержать проект”, JA
  “このプロジェクトを支援”, KO “이 프로젝트 후원하기”, TH “สนับสนุนโปรเจกต์นี้”).
- New README (Rust/Tauri), CHANGELOG, LICENSE (MIT) and `docs/screenshots`.

### Fixed (inherited from 1.6.3 / 1.6.4, reimplemented in Rust)

- Price matching guards: level-specific items never match a different level; known rewards missing
  from poe.ninja (e.g. `Greater Vision Rune`) never match a similar item; OCR `Level 2O` → 20 works.
- Sparse-league fallback threshold 20 → 100 (Standard/Hardcore and sparse HC leagues use current-league
  prices correctly); offline snapshot saves/restores/derives exchange rates.
- Select region cancel (Esc / Alt+F4 / close) no longer blocks scanning and restores overlays.
- Chat-like lines starting with `I`, `O`, `l` are no longer treated as explicit `1x` items.
- OCR-misread 10× stacks (`IOX`, `1OX`, `l0x`) parse as 10×, while `IX`/`lx` stay 1×.
- Price refresh race guard (older fetch can't overwrite newer/other league; rates committed with map).
- Update banner (icon, title, version subtitle, “View release” button) and all 10 locale sets complete.

### Migration from 1.x (Electron)

- 2.0.0 is a new application: settings from 1.x (region, league, overlay style) are **not migrated**.
  Select the region once in the new app (`Select region` or `Auto-detect`); everything else works
  the same. You can uninstall the old 1.x version afterwards (or delete the portable folder).
- Users on 1.6.x will see 2.0.0 as the latest release and can update straight to the Tauri installer.

### Known limitations

- **Code signing pending** — no Authenticode certificate yet; SmartScreen may warn on first run.
- **Exclusive fullscreen** — GDI capture cannot read exclusive-fullscreen games; use borderless
  windowed / windowed mode (same limitation as the Electron capture).
- **Rune overlay** needs a selected rune region and only draws while the Path of Exile window is in
  the foreground.
- Windows 10/11 x64 only.

### Feedback

Found a bug or something looks wrong? Please open an issue at
[github.com/iulicafarafrica/PathOfExpedition2/issues](https://github.com/iulicafarafrica/PathOfExpedition2/issues)
with the app version (footer), Windows version, steps to reproduce, and — if relevant — the OCR lines
from **⚙ → Debug**.

## Previous releases (1.x, Electron)

Versions 1.0.0 – 1.6.4 were built with Electron. Their full history is kept in the legacy changelog
(see the 1.x tags/branches of this repository).
