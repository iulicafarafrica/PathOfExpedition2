use poe_core::config::Config;
use poe_core::prices::PriceCache;
use poe_core::session::SessionState;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;
use tokio::sync::oneshot;

/// Starea runtime a scanarii / overlay-urilor (in memoria procesului, nu se persista).
#[derive(Default)]
pub struct Runtime {
    pub last_rows: Vec<Value>,
    pub last_ocr_lines: Vec<String>,
    pub last_scan_payload: Option<Value>,
    pub last_scan_hash: Option<Vec<u8>>,
    pub last_scan_lang: String,
    pub last_scan_prices_at: u64,
    pub panel_miss_count: u32,
    pub last_alert_keys: HashSet<String>,
    pub last_rows_sig: String,
    pub last_overlay_sig: String,
    pub last_capture_k: f64,
    /// ultima pozitie Y stabila pe fiecare rand (nume#ocurenta) - suprimam jitter-ul OCR la hover/click
    pub overlay_y: HashMap<String, f64>,
    /// semnatura ultimului broadcast (ca sa nu re-randam lista la fiecare scan identic)
    pub last_broadcast_sig: String,
    pub scanning: bool,
    pub select_open: bool,
    pub game_lang: String,
    pub next_due: Option<Instant>,
    pub last_poll_at: Option<Instant>,
    pub select_tx: Option<oneshot::Sender<Option<Value>>>,
    pub select_kind: String,
    pub ocr_langs: Option<Vec<String>>,
    /// backoff poe.ninja: numarul de esecuri consecutive si momentul urmatorului retry automat
    pub price_fail_streak: u32,
    pub price_next_retry: Option<Instant>,
    /// ultima incercare de refresh (pentru debounce pe refresh-ul manual)
    pub last_price_attempt: Option<Instant>,
}

pub struct AppState {
    pub dir: PathBuf,
    pub config: Mutex<Config>,
    pub leagues: Mutex<Vec<String>>,
    pub prices: Mutex<PriceCache>,
    pub session: Mutex<SessionState>,
    pub rt: Mutex<Runtime>,
    pub price_fetch_seq: AtomicU64,
    pub http: reqwest::Client,
}

impl AppState {
    pub fn config_path(&self) -> PathBuf {
        self.dir.join("config.json")
    }
    pub fn prices_path(&self) -> PathBuf {
        self.dir.join("prices-cache.json")
    }
    pub fn session_path(&self) -> PathBuf {
        self.dir.join("session.json")
    }
}

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    match m.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    }
}
