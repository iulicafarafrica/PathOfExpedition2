// Intrarea pentru bundle-ul minimal de API Tauri folosit de tauri-shim.js.
// Inlocuieste `withGlobalTauri: true`: renderer-ul nu mai primeste window.__TAURI__ complet,
// ci doar functiile de care are nevoie (invoke, listen, getCurrentWindow), impachetate local
// de `npm run build:shim` in src/tauri-api.bundle.js (expus ca window.__TAURI_API__).
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
export { invoke, listen, getCurrentWindow };
