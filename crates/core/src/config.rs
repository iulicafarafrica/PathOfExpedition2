//! Config persistat (portat din loadConfig/saveConfig din main.js).
//! Campurile cu structura inca neportata (regiuni, stil overlay) raman serde_json::Value.
use crate::atomic::write_atomic;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

pub const DEFAULT_LEAGUE: &str = "Conquerors of Wraeclast";
pub const ALERT_MIN_CHOICES: [f64; 4] = [1.0, 5.0, 10.0, 20.0];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub league: String,
    pub region: Option<Value>,
    pub rune_region: Option<Value>,
    pub overlay: bool,
    pub rune_overlay: bool,
    pub sound_alert: bool,
    pub alert_min: f64,
    pub min_divine: f64,
    /// numele itemului in barele overlay-ului; implicit ASCUNS (jocul arata deja numele)
    pub hide_names: bool,
    /// migrare: config-urile vechi (unde numele porneau afisate) primesc o singura data
    /// `hide_names = true`; dupa aceea alegerea explicita a utilizatorului e respectata
    #[serde(default)]
    pub names_default_off: bool,
    pub font: String,
    pub lang: String,
    pub lang_auto: bool,
    pub game_lang: String,
    pub overlay_style: Value,
    pub theme: String,
    /// statistici anonime de utilizare (Aptabase); implicit PORNIT (opt-out din Options)
    pub telemetry: bool,
    /// versiunea consimtamantului pentru telemetrie: 0/lipsa = config 2.0.0/2.0.1 (opt-out implicit)
    /// -> se reseteaza la false; 1 = model opt-in afisat utilizatorului
    #[serde(default)]
    pub telemetry_consent: u32,
    /// geometria ferestrei principale (x, y, width, height in pixeli fizici), ca `window` in Electron
    pub window: Option<Value>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            league: DEFAULT_LEAGUE.into(),
            region: None,
            rune_region: None,
            overlay: false,
            rune_overlay: false,
            sound_alert: false,
            alert_min: 1.0,
            min_divine: 0.0,
            hide_names: true,
            names_default_off: true,
            font: "segoe".into(),
            lang: "en".into(),
            lang_auto: true,
            game_lang: "auto".into(),
            overlay_style: serde_json::to_value(crate::overlaystyle::OverlayStyle::default()).unwrap_or_else(|_| json!({})),
            theme: "parchment".into(),
            telemetry: true,
            telemetry_consent: 1,
            window: None,
        }
    }
}

impl Config {
    /// Valori venite din config-uri vechi sau editate manual nu trebuie sa strice UI-ul.
    pub fn normalize(&mut self) {
        // migrare config-uri vechi (fara `telemetryConsent`): pastram alegerea existenta.
        // 2.0.0/2.0.1 aveau telemetria pornita implicit; cine a oprit-o explicit ramane oprit.
        // Instalarile noi pornesc cu telemetria PORNITA (opt-out), ca proprietarul sa vada utilizatorii.
        if self.telemetry_consent == 0 {
            self.telemetry_consent = 1;
        }
        // migrare nume overlay: config-urile vechi (fara `namesDefaultOff`) porneau cu numele
        // afisate. Le trecem o singura data pe "nume ascunse"; apoi alegerea utilizatorului conteaza.
        if !self.names_default_off {
            self.hide_names = true;
            self.names_default_off = true;
        }
        if !ALERT_MIN_CHOICES.contains(&self.alert_min) {
            self.alert_min = 1.0;
        }
        if !self.min_divine.is_finite() || self.min_divine < 0.0 {
            self.min_divine = 0.0;
        }
        if self.league.trim().is_empty() || self.league.len() > 80 {
            self.league = DEFAULT_LEAGUE.into();
        }
        self.overlay_style = crate::overlaystyle::normalize_to_value(&self.overlay_style);
        if !["parchment", "dark", "light"].contains(&self.theme.as_str()) {
            self.theme = "parchment".into();
        }
        const FONTS: [&str; 11] = ["georgia", "segoe", "cambria", "consolas", "verdana", "tahoma", "trebuchet", "times", "courier", "arial", "norse"];
        if !FONTS.contains(&self.font.as_str()) {
            self.font = "segoe".into();
        }
        if self.game_lang != "auto" && !crate::names::GAME_LANGS.contains(&self.game_lang.as_str()) {
            self.game_lang = "auto".into();
        }
        let lang_ok = self.lang.len() >= 2
            && self.lang.len() <= 8
            && self.lang.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !lang_ok {
            self.lang = "en".into();
        }
        if let Some(w) = &self.window {
            let valid = w.as_object().map(|o| {
                ["x", "y", "width", "height"].iter().all(|k| o.get(*k).and_then(Value::as_f64).map(|n| n.is_finite()).unwrap_or(false))
            }).unwrap_or(false);
            if !valid {
                self.window = None;
            }
        }
    }
}

/// Incarca configul. La fisier lipsa -> default. La fisier corupt -> default, iar fisierul
/// stricat e pastrat ca `*.bad` (nu pierdem silentios datele utilizatorului).
pub fn load(path: &Path) -> Config {
    let raw = match fs::read_to_string(path) {
        Ok(r) => r,
        Err(_) => return Config::default(),
    };
    match serde_json::from_str::<Config>(&raw) {
        Ok(mut c) => {
            c.normalize();
            c
        }
        Err(_) => {
            let _ = fs::rename(path, path.with_extension("json.bad"));
            Config::default()
        }
    }
}

pub fn save(path: &Path, cfg: &Config) -> std::io::Result<()> {
    let data = serde_json::to_vec_pretty(cfg).map_err(std::io::Error::other)?;
    write_atomic(path, &data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("config.json");
        let mut c = Config::default();
        c.league = "Standard".into();
        c.alert_min = 10.0;
        save(&p, &c).unwrap();
        assert_eq!(load(&p), c);
    }

    #[test]
    fn missing_fields_get_defaults() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("config.json");
        fs::write(&p, r#"{"league":"Hardcore"}"#).unwrap();
        let c = load(&p);
        assert_eq!(c.league, "Hardcore");
        assert_eq!(c.theme, "parchment");
        assert!(c.lang_auto);
        assert!(c.telemetry, "telemetry default on (opt-out)");
        assert!(c.hide_names, "overlay names default hidden");
        assert!(c.names_default_off);
    }

    #[test]
    fn corrupt_file_is_kept_as_bad() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("config.json");
        fs::write(&p, "{ not json").unwrap();
        assert_eq!(load(&p), Config::default());
        assert!(d.path().join("config.json.bad").exists());
    }

    #[test]
    fn telemetry_is_on_by_default_and_explicit_opt_out_is_kept() {
        // instalare noua: implicit PORNIT (opt-out)
        let d = Config::default();
        assert!(d.telemetry);
        assert_eq!(d.telemetry_consent, 1);
        // config vechi fara telemetryConsent, cu telemetria pornita (implicit 2.0.0/2.0.1): ramane pornita
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("config.json");
        fs::write(&p, r#"{"league":"Hardcore","telemetry":true}"#).unwrap();
        let c = load(&p);
        assert!(c.telemetry);
        assert_eq!(c.telemetry_consent, 1);
        assert_eq!(c.league, "Hardcore");
        // config vechi in care utilizatorul a oprit explicit telemetria: respectat (nu se re-activeaza)
        fs::write(&p, r#"{"league":"Hardcore","telemetry":false}"#).unwrap();
        let c = load(&p);
        assert!(!c.telemetry);
        assert_eq!(c.telemetry_consent, 1);
        // opt-out explicit ulterior (telemetryConsent = 1) ramane respectat
        fs::write(&p, r#"{"league":"Hardcore","telemetry":false,"telemetryConsent":1}"#).unwrap();
        let c = load(&p);
        assert!(!c.telemetry);
    }

    #[test]
    fn names_default_off_and_old_configs_are_hidden_once() {
        // instalare noua: numele in overlay sunt ascunse implicit
        let d = Config::default();
        assert!(d.hide_names);
        assert!(d.names_default_off);
        // config vechi (fara namesDefaultOff): numele afisate se ascund o singura data
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("config.json");
        fs::write(&p, r#"{"league":"Hardcore","hideNames":false}"#).unwrap();
        let mut c = load(&p);
        assert!(c.hide_names);
        assert!(c.names_default_off);
        // utilizatorul re-activeaza explicit numele si salveaza: la urmatorul load ramane asa
        c.hide_names = false;
        save(&p, &c).unwrap();
        let c = load(&p);
        assert!(!c.hide_names);
        assert!(c.names_default_off);
        // config vechi cu numele deja ascunse: raman ascunse
        fs::write(&p, r#"{"league":"Hardcore","hideNames":true}"#).unwrap();
        let c = load(&p);
        assert!(c.hide_names);
        assert!(c.names_default_off);
    }

    #[test]
    fn normalizes_bad_values() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("config.json");
        fs::write(&p, r#"{"alertMin":7,"minDivine":-3,"league":"  ","overlayStyle":5}"#).unwrap();
        let c = load(&p);
        assert_eq!(c.alert_min, 1.0);
        assert_eq!(c.min_divine, 0.0);
        assert_eq!(c.league, DEFAULT_LEAGUE);
        assert!(c.overlay_style.is_object());
    }
}
