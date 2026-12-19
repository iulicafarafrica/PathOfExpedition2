//! Nume de iteme localizate (portat din names.js): normalizare, potrivirea
//! textului OCR cu harta localizata, detectarea limbii jocului din configul PoE2.
use crate::text::key_similarity;
use regex::Regex;
use std::collections::HashMap;
use std::sync::OnceLock;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

pub const GAME_LANGS: [&str; 9] = ["en", "de", "fr", "es", "pt", "ru", "ja", "ko", "th"];
pub const RESOLVE_FUZZY_MIN: f64 = 0.88;

pub fn is_game_lang(code: &str) -> bool {
    GAME_LANGS.contains(&code)
}

fn client_lang_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^[ \t]*language[ \t]*=[ \t]*([A-Za-z-]+)[ \t]*\r?$").unwrap())
}

/// Citeste limba clientului din configul jocului ("language=fr" / "language=German").
pub fn parse_client_lang(text: &str) -> Option<String> {
    let caps = client_lang_re().captures(text)?;
    let v = caps.get(1)?.as_str().to_lowercase();
    if v.starts_with("pt") {
        return Some("pt".into());
    }
    if is_game_lang(&v) {
        return Some(v);
    }
    let code = match v.as_str() {
        "english" => "en",
        "german" => "de",
        "french" => "fr",
        "spanish" => "es",
        "portuguese" => "pt",
        "russian" => "ru",
        "japanese" => "ja",
        "korean" => "ko",
        "thai" => "th",
        _ => return None,
    };
    Some(code.to_string())
}

/// Numele afisat de Windows OCR difera de cel din API prin spatii/diacritice:
/// NFKD + eliminarea semnelor => "Chaossphère" == "chaossphare", iar literele
/// non-latine (chirilice, CJK, thai) ramin intacte. Apostroful dispare lipit.
pub fn norm_u(s: &str) -> String {
    let decomposed: String = s.nfkd().filter(|c| !is_combining_mark(*c)).collect();
    let lower = decomposed.to_lowercase();
    let mut out = String::with_capacity(lower.len());
    let mut pending_space = false;
    for ch in lower.chars() {
        if matches!(ch, '\'' | '\u{2018}' | '\u{2019}' | '\u{02bc}' | '`' | '\u{00b4}') {
            continue;
        }
        if ch.is_alphanumeric() {
            if pending_space && !out.is_empty() {
                out.push(' ');
            }
            pending_space = false;
            out.push(ch);
        } else {
            pending_space = true;
        }
    }
    out
}

/// Potrivirea textului OCR cu harta localizata: exact, apoi prefix (randul poate avea
/// sufix precum "(Stufe 19)"), apoi aproximativ (OCR pierde diacritice/litere).
pub fn resolve_localized<'a>(dict: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    let n = norm_u(name);
    if n.is_empty() {
        return None;
    }
    if let Some(hit) = dict.get(&n) {
        return Some(hit.as_str());
    }
    let mut best_prefix: Option<&str> = None;
    for k in dict.keys() {
        let klen = k.chars().count();
        if klen >= 6 && n.starts_with(k.as_str()) && n[k.len()..].starts_with(' ') {
            if best_prefix.map(|b| klen > b.chars().count()).unwrap_or(true) {
                best_prefix = Some(k.as_str());
            }
        }
    }
    if let Some(k) = best_prefix {
        return dict.get(k).map(String::as_str);
    }
    let nlen = n.chars().count();
    let mut best_key: Option<&str> = None;
    let mut best_score = RESOLVE_FUZZY_MIN;
    for k in dict.keys() {
        let klen = k.chars().count();
        if (klen as i64 - nlen as i64).abs() > 2 {
            continue;
        }
        let s = key_similarity(&n, k);
        if s > best_score {
            best_score = s;
            best_key = Some(k.as_str());
        }
    }
    best_key.and_then(|k| dict.get(k).map(String::as_str))
}

/// Cate linii OCR exista exact in harta unei limbi (pentru detectarea limbii jocului).
pub fn count_localized(dict: &HashMap<String, String>, lines: &[String]) -> usize {
    lines
        .iter()
        .filter(|l| {
            let n = norm_u(l);
            !n.is_empty() && dict.contains_key(&n)
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_u_strips_diacritics_and_apostrophes() {
        assert_eq!(norm_u("Chaossph\u{e4}re"), "chaossphare");
        assert_eq!(norm_u("Alchemist's Boon"), "alchemists boon");
        assert_eq!(norm_u("  Uncut  Skill Gem (Level 15) "), "uncut skill gem level 15");
    }

    #[test]
    fn norm_u_keeps_non_latin_scripts() {
        assert_eq!(norm_u("Сфера хаоса"), "сфера хаоса");
        assert_eq!(norm_u("変成のオーフ 上級"), "変成のオーフ 上級");
    }

    #[test]
    fn parse_client_lang_reads_game_config() {
        assert_eq!(parse_client_lang("[LANGUAGE]\nchat_language=en\nlanguage=fr\n").as_deref(), Some("fr"));
        assert_eq!(parse_client_lang("[LANGUAGE]\r\nlanguage = de \r\n").as_deref(), Some("de"));
        assert_eq!(parse_client_lang("language=English").as_deref(), Some("en"));
        assert_eq!(parse_client_lang("language=German").as_deref(), Some("de"));
        assert_eq!(parse_client_lang("language=Portuguese").as_deref(), Some("pt"));
        assert_eq!(parse_client_lang("language=pt-br").as_deref(), Some("pt"));
        assert_eq!(parse_client_lang("language=Klingon"), None);
        assert_eq!(parse_client_lang("chat_language=en"), None);
        assert_eq!(parse_client_lang(""), None);
    }

    fn de_dict() -> HashMap<String, String> {
        let mut d = HashMap::new();
        d.insert(norm_u("Chaossphäre"), "Chaos Orb".to_string());
        d.insert(norm_u("Größere Umwandlungssphäre"), "Greater Orb of Transmutation".to_string());
        d.insert(norm_u("Gletscherrune"), "Glacial Rune".to_string());
        d.insert(norm_u("Schutzrune"), "Warding Rune".to_string());
        d.insert(norm_u("Geistrune"), "Spirit Rune".to_string());
        d.insert(norm_u("Identifikationsrolle"), "Scroll of Wisdom".to_string());
        d
    }

    #[test]
    fn resolves_localized_text_with_ocr_errors() {
        let d = de_dict();
        let r = |s: &str| resolve_localized(&d, s).map(str::to_string);
        assert_eq!(r("Chaossphäre").as_deref(), Some("Chaos Orb"));
        assert_eq!(r("Chaossphare").as_deref(), Some("Chaos Orb"));
        assert_eq!(r("Umwandlungssphare"), None); // prea diferit de "größere ..."
        assert_eq!(r("Größere Umwandlungssphäre (Stufe 19)").as_deref(), Some("Greater Orb of Transmutation"));
        assert_eq!(r("Gletscherrune").as_deref(), Some("Glacial Rune"));
        assert_eq!(r("Gletscherrun").as_deref(), Some("Glacial Rune"));
        assert_eq!(r("Gletschrune"), None);
        assert_eq!(resolve_localized(&HashMap::new(), "Chaos Orb"), None);
    }

    #[test]
    fn counts_localized_lines_for_language_detection() {
        let d = de_dict();
        let de_lines: Vec<String> = ["Größere Umwandlungssphäre", "Schutzrune", "Geistrune", "Runenform-Kombinationen"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(count_localized(&d, &de_lines), 3);
        let en_lines: Vec<String> = ["Chaos Orb", "Divine Orb"].iter().map(|s| s.to_string()).collect();
        assert_eq!(count_localized(&d, &en_lines), 0);
        let ja = HashMap::new();
        assert_eq!(count_localized(&ja, &de_lines), 0);
    }
}
