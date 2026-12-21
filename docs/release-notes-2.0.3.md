# Path of Expedition 2.0.3 - smaller header logo, signed updates (Minisign), single reqwest 0.13, WebView2 SmartScreen left enabled

Small patch for **2.0.2** (~2.96 MB installer). Recommended for everyone on 2.0.x - it installs as an automatic update and keeps your settings.

## Download

- **`Path of Expedition_2.0.3_x64-setup.exe`** - Windows 10/11 x64, per-user install (no admin prompt).
  SHA-256: `BFE8D238E1C5A09422CD8EC6AEBA00D2A98B3D8E4F4477DD4170D854CE5AE021`
- **`Path of Expedition 2.0.3.exe`** - Windows 10/11 x64 standalone executable (same app, no installer).
  SHA-256: `768F8CAE21C9DC47FABAA048164181DF977DAC21F5F419C8E6B3134D050DFB51`
- **Signatures (Minisign):** `Path of Expedition_2.0.3_x64-setup.exe.sig` and `Path of Expedition 2.0.3.exe.sig`.
  Starting with 2.0.3 the updater downloads the `.sig` next to the installer and verifies it against the public key embedded in the app before launching anything. For manual verification the public key (key id `996B1E9B4F014E7D`) is:

  ```text
  untrusted comment: minisign public key: 996B1E9B4F014E7D
  RWR9TgFPmx5rmYfjI1Xg6mPY8/1ns74xHfxDmhT4WchxtmhN2FMjOkvh
  ```

## Changelog

### Changed

- **Smaller header logo.** The wordmark logo in the app header is now **36 px** high (was 52 px), so the header is more compact and leaves more room for the tabs. Everything else - tabs, options drawer, panels, elastic window scaling (35%-140%) - is unchanged.
- **Signed updates (Minisign).** The updater now also downloads the `.sig` file published next to the installer in the GitHub release and verifies its **Minisign** signature with a public key embedded in the binary, on top of the existing size + SHA-256 check. Verification runs twice: on the downloaded bytes and again on the file written to disk immediately before launching it. A release without a valid `.sig` is refused, so a compromised GitHub account/release can no longer push an arbitrary executable.
- **Single `reqwest` version (0.13).** The app now uses the same `reqwest` 0.13.5 as the telemetry plugin instead of bundling both 0.12.28 and 0.13.5 - the portable executable is ~680 KB smaller and the installer ~290 KB smaller. Our HTTP client (poe.ninja, GitHub API and update downloads) explicitly calls `.no_proxy()`, so it connects directly and ignores `HTTP_PROXY`/`HTTPS_PROXY`/system proxy settings; TLS trust uses the Windows certificate store via `rustls-platform-verifier`.
- **WebView2 SmartScreen left enabled.** All windows (main, overlays, Debug, Select region) now pass explicit WebView2 arguments without `msSmartScreenProtection`, keeping the `msWebOOUI`/`msPdfOOUI` disables and audio autoplay for alerts. Previously the app inherited wry's default that disabled WebView2 SmartScreen. Verified at runtime: the WebView2 browser process is started with `--disable-features=msWebOOUI,msPdfOOUI --autoplay-policy=no-user-gesture-required`.

## Notes

- Upgrade path: 2.0.x → 2.0.3 is offered automatically (2.0.3 is newer). 2.0.3 is the first release with signed updates; older clients (2.0.2 and below) do not check the signature when they install 2.0.3, but every release from 2.0.3 on is signed and future updaters will refuse unsigned ones.
- Keeps your settings. Requires Windows 10/11 x64 and WebView2. Use borderless windowed / windowed mode (exclusive fullscreen can't be captured by GDI). The executables are still not code-signed with Authenticode, so Windows SmartScreen may show "Unknown publisher".
- Download counts are tracked on GitHub Releases; anonymous usage stats remain **on by default (opt-out)** in **Options → Privacy** and can be unticked at any time.

## Privacy

> **On by default. We send a few anonymous stats: app version, operating system and language. No personal data and nothing about your game. You can turn it off anytime in Options → Privacy.**

## Found a problem?

Please **open an issue** at https://github.com/iulicafarafrica/PathOfExpedition2/issues with the app version (footer), Windows version, steps to reproduce and - if relevant - the OCR lines from **? → Debug**.
