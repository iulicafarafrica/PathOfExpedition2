//! Buffer circular de loguri pentru fereastra Debug + fisier rotativ in %TEMP%.
//! (portat din pushLog/log/get-debug din main.js)
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const LOG_BUF_MAX: usize = 300;
const LOG_MAX_BYTES: u64 = 1_000_000;

struct LogState {
    lines: VecDeque<String>,
    seqs: VecDeque<u64>,
    seq: u64,
}

fn state() -> &'static Mutex<LogState> {
    static S: OnceLock<Mutex<LogState>> = OnceLock::new();
    S.get_or_init(|| {
        Mutex::new(LogState { lines: VecDeque::new(), seqs: VecDeque::new(), seq: 0 })
    })
}

fn log_file() -> std::path::PathBuf {
    std::env::temp_dir().join("xpc-debug.log")
}

fn timestamp() -> String {
    // ISO-8601 UTC simplu din epoch (suficient pentru debug)
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let days = now / 86_400;
    let secs = now % 86_400;
    // civil from days (algoritm Howard Hinnant)
    let z = days as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let yi = if m <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", yi, m, d, secs / 3600, (secs % 3600) / 60, secs % 60)
}

pub fn log(msg: &str) {
    let line = format!("[{}] {}", timestamp(), msg);
    {
        let mut s = match state().lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        s.seq += 1;
        let seq = s.seq;
        s.lines.push_back(line.clone());
        s.seqs.push_back(seq);
        if s.lines.len() > LOG_BUF_MAX {
            s.lines.pop_front();
            s.seqs.pop_front();
        }
    }
    // fisier rotativ (1 generatie) - nu blocam nimic critic daca esueaza
    let path = log_file();
    let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    if size > LOG_MAX_BYTES {
        let _ = std::fs::rename(&path, path.with_extension("log.1"));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{line}");
    }
}

/// Delta de loguri pentru fereastra Debug: `since` = ultima secventa cunoscuta.
pub fn get_debug(since: u64) -> (Vec<String>, bool, u64) {
    let s = match state().lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    let oldest = s.seqs.front().map(|x| x.saturating_sub(1)).unwrap_or(s.seq);
    if since > 0 && since <= s.seq && since >= oldest {
        let mut logs = Vec::new();
        for (i, seq) in s.seqs.iter().enumerate() {
            if *seq > since {
                if let Some(l) = s.lines.get(i) {
                    logs.push(l.clone());
                }
            }
        }
        (logs, false, s.seq)
    } else {
        (s.lines.iter().cloned().collect(), true, s.seq)
    }
}

pub fn debug_payload(since: u64, ocr_lines: &[String], league: &str, region: &Value, prices_at: u64) -> Value {
    let (logs, full, seq) = get_debug(since);
    json!({
        "logs": logs,
        "full": full,
        "seq": seq,
        "ocrLines": ocr_lines,
        "league": league,
        "region": region,
        "pricesAt": prices_at,
    })
}
