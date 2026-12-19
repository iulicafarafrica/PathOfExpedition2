//! Datele statice ale aplicatiei (incluse in binar): planner (runes/recipes),
//! harti de nume localizate, detectarea limbii clientului PoE2.
use poe_core::names::{self, GAME_LANGS};
use poe_core::planner::{self, Recipe, Rune};
use poe_core::rows::normalize_name;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::OnceLock;

pub struct PlannerDb {
    pub runes: Vec<Rune>,
    pub recipes: Vec<Recipe>,
    pub rune_map: HashMap<String, Rune>,
}

pub fn planner_db() -> &'static PlannerDb {
    static DB: OnceLock<PlannerDb> = OnceLock::new();
    DB.get_or_init(|| {
        let runes: Vec<Rune> = serde_json::from_str(include_str!("../resources/data/runes.json")).unwrap_or_default();
        let recipes: Vec<Recipe> = serde_json::from_str(include_str!("../resources/data/recipes.json")).unwrap_or_default();
        let rune_map = planner::rune_map(&runes);
        PlannerDb { runes, recipes, rune_map }
    })
}

/// Numele normalizate ale recompenselor Runeshape (al doilea gate de panou).
pub fn known_rewards() -> &'static HashSet<String> {
    static SET: OnceLock<HashSet<String>> = OnceLock::new();
    SET.get_or_init(|| planner_db().recipes.iter().map(|r| normalize_name(&r.reward)).collect())
}

macro_rules! lazy_json_map {
    ($fn_name:ident, $file:literal) => {
        fn $fn_name() -> Option<&'static HashMap<String, String>> {
            static CELL: OnceLock<Option<HashMap<String, String>>> = OnceLock::new();
            CELL.get_or_init(|| serde_json::from_str(include_str!($file)).ok()).as_ref()
        }
    };
}

lazy_json_map!(map_de, "../resources/data/names/de.json");
lazy_json_map!(map_fr, "../resources/data/names/fr.json");
lazy_json_map!(map_es, "../resources/data/names/es.json");
lazy_json_map!(map_pt, "../resources/data/names/pt.json");
lazy_json_map!(map_ru, "../resources/data/names/ru.json");
lazy_json_map!(map_ja, "../resources/data/names/ja.json");
lazy_json_map!(map_ko, "../resources/data/names/ko.json");
lazy_json_map!(map_th, "../resources/data/names/th.json");

lazy_json_map!(rev_de, "../resources/data/names/rev-de.json");
lazy_json_map!(rev_fr, "../resources/data/names/rev-fr.json");
lazy_json_map!(rev_es, "../resources/data/names/rev-es.json");
lazy_json_map!(rev_pt, "../resources/data/names/rev-pt.json");
lazy_json_map!(rev_ru, "../resources/data/names/rev-ru.json");
lazy_json_map!(rev_ja, "../resources/data/names/rev-ja.json");
lazy_json_map!(rev_ko, "../resources/data/names/rev-ko.json");
lazy_json_map!(rev_th, "../resources/data/names/rev-th.json");

/// Harta "<nume localizat normalizat>" -> "<nume englezesc>" (None pentru en / limba necunoscuta).
pub fn name_map(lang: &str) -> Option<&'static HashMap<String, String>> {
    match lang {
        "de" => map_de(),
        "fr" => map_fr(),
        "es" => map_es(),
        "pt" => map_pt(),
        "ru" => map_ru(),
        "ja" => map_ja(),
        "ko" => map_ko(),
        "th" => map_th(),
        _ => None,
    }
}

/// Inversul hartii (englez -> localizat), pentru numele afisate in limba UI.
pub fn rev_map(lang: &str) -> Option<&'static HashMap<String, String>> {
    match lang {
        "de" => rev_de(),
        "fr" => rev_fr(),
        "es" => rev_es(),
        "pt" => rev_pt(),
        "ru" => rev_ru(),
        "ja" => rev_ja(),
        "ko" => rev_ko(),
        "th" => rev_th(),
        _ => None,
    }
}

/// OCR-ul citeste numele in limba jocului; preturile sunt pe nume englezesti.
pub fn localized_to_english(name: &str, game_lang: &str) -> String {
    if game_lang.is_empty() || game_lang == "en" {
        return name.to_string();
    }
    let Some(dict) = name_map(game_lang) else {
        return name.to_string();
    };
    names::resolve_localized(dict, name).map(str::to_string).unwrap_or_else(|| name.to_string())
}

/// Numele afisat in UI: in limba aplicatiei cand avem traducerea, altfel englezesc.
pub fn ui_name_of(row: &serde_json::Value, ui_lang: &str, game_lang: &str) -> Option<String> {
    let matched = row.get("matchedName").and_then(|v| v.as_str())?;
    if ui_lang == "en" {
        return Some(matched.to_string());
    }
    if let Some(rev) = rev_map(ui_lang) {
        if let Some(loc) = rev.get(matched) {
            return Some(loc.clone());
        }
    }
    if ui_lang == game_lang {
        if let Some(n) = row.get("name").and_then(|v| v.as_str()) {
            return Some(n.to_string());
        }
    }
    Some(matched.to_string())
}

fn client_config_paths() -> Vec<PathBuf> {
    let home = std::env::var("USERPROFILE").ok();
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(h) = &home {
        dirs.push(PathBuf::from(h).join("Documents"));
        dirs.push(PathBuf::from(h).join("OneDrive").join("Documents"));
    }
    let mut out = Vec::new();
    for d in dirs {
        out.push(d.join("My Games").join("Path of Exile 2").join("poe2_production_Config.ini"));
        out.push(d.join("My Games").join("Path of Exile 2").join("production_Config.ini"));
    }
    out
}

/// Limba clientului PoE2 din configul jocului (sursa cea mai sigura).
pub fn detect_client_lang() -> Option<String> {
    for p in client_config_paths() {
        if let Ok(text) = std::fs::read_to_string(&p) {
            if let Some(code) = names::parse_client_lang(&text) {
                return Some(code);
            }
        }
    }
    None
}

/// Limba jocului rezolvata: "auto" -> configul jocului -> limba UI (daca e limba de joc
/// si UI-ul e auto) -> prima limba OCR instalata care are harta de nume -> "en".
pub fn resolve_game_lang(config_game_lang: &str, config_lang: &str, config_lang_auto: bool, ocr_langs: &[String]) -> String {
    if config_game_lang != "auto" {
        return if GAME_LANGS.contains(&config_game_lang) { config_game_lang.to_string() } else { "en".to_string() };
    }
    if let Some(c) = detect_client_lang() {
        return c;
    }
    if config_lang_auto && GAME_LANGS.contains(&config_lang) {
        return config_lang.to_string();
    }
    for tag in ocr_langs {
        let code: String = tag.chars().take(2).collect::<String>().to_lowercase();
        if code != "en" && GAME_LANGS.contains(&code.as_str()) && name_map(&code).is_some() {
            return code;
        }
    }
    "en".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_name_maps_load_and_have_keys() {
        for lang in ["de", "fr", "es", "pt", "ru", "ja", "ko", "th"] {
            let m = name_map(lang).unwrap_or_else(|| panic!("harta {lang} lipsa"));
            assert!(m.len() > 500, "{lang}: doar {} intrari", m.len());
            let rev = rev_map(lang).unwrap_or_else(|| panic!("rev {lang} lipsa"));
            assert!(rev.len() > 300, "rev {lang}: doar {} intrari", rev.len());
        }
        assert!(name_map("en").is_none());
        assert!(name_map("xx").is_none());
    }

    #[test]
    fn resolves_german_ocr_text() {
        assert_eq!(localized_to_english("Chaossphäre", "de"), "Chaos Orb");
        assert_eq!(localized_to_english("Chaos Orb", "en"), "Chaos Orb");
        assert_eq!(localized_to_english("Chaos Orb", "de"), "Chaos Orb");
    }

    #[test]
    fn known_rewards_contains_recipe_names() {
        let k = known_rewards();
        assert!(k.contains("runic alloy"));
        assert!(k.len() > 100);
    }
}
