//! Normalizare / potrivire de text (portat din lib/text.js).
//! Functii pure: fara retea, disc sau Tauri.

use regex::Regex;
use std::sync::OnceLock;

fn possessive_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b([a-z0-9_]+) s\b").unwrap())
}

/// lowercase, doar litere/cifre/spatii (ca normName din JS)
pub fn norm_name(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.to_lowercase().chars() {
        let ok = ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == ' ';
        out.push(if ok { ch } else { ' ' });
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// ca normName + posesivele (jeweller s -> jewellers)
pub fn match_key(s: &str) -> String {
    let n = norm_name(s);
    let replaced = possessive_re().replace_all(&n, "${1}s");
    replaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// fallback pentru cifre OCR confundate cu litere (0->o, 1->l, 5->s, 8->b)
pub fn digit_fold(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0' => 'o',
            '1' => 'l',
            '5' => 's',
            '8' => 'b',
            other => other,
        })
        .collect()
}

/// gemurile necizelate au preturi foarte diferite intre niveluri
pub fn is_uncut_gem(key: &str) -> bool {
    key.contains("uncut skill gem") || key.contains("uncut spirit gem") || key.contains("uncut support gem")
}

/// distanta Levenshtein (edit-distance)
pub fn levenshtein(a: &str, b: &str) -> usize {
    if a == b {
        return 0;
    }
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let m = a.len();
    let n = b.len();
    if m == 0 {
        return n;
    }
    if n == 0 {
        return m;
    }
    let mut prev: Vec<usize> = (0..=n).collect();
    let mut cur = vec![0usize; n + 1];
    for i in 1..=m {
        cur[0] = i;
        for j in 1..=n {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[n]
}

/// similaritate 0..1 intre doua chei normalizate (edit-distance, fara bonus substring)
pub fn key_similarity(a: &str, b: &str) -> f64 {
    if a == b {
        return 1.0;
    }
    let max_len = a.chars().count().max(b.chars().count());
    if max_len == 0 {
        return 1.0;
    }
    1.0 - (levenshtein(a, b) as f64) / (max_len as f64)
}

/// slug pentru URL-ul de item pe poe.ninja: "Jeweller's Orb" -> "jewellers-orb"
pub fn name_slug(s: &str) -> String {
    let lower = s.to_lowercase();
    let mut out = String::with_capacity(lower.len());
    let mut last_dash = true;
    for ch in lower.chars() {
        if ch == '\'' || ch == '\u{2019}' {
            continue;
        }
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
            out.push(ch);
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_names_and_possessives() {
        assert_eq!(norm_name("  Greater   Chaos Orb "), "greater chaos orb");
        assert_eq!(match_key("Jeweller's Orb"), "jewellers orb");
        assert_eq!(match_key("Olroth's Saga"), "olroths saga");
        assert_eq!(match_key("Uncut Skill Gem (Level 15)"), "uncut skill gem level 15");
    }

    #[test]
    fn digit_fold_and_uncut_gem() {
        assert_eq!(digit_fold("l0t5"), "lots");
        assert!(is_uncut_gem("uncut skill gem"));
        assert!(is_uncut_gem("uncut spirit gem"));
        assert!(is_uncut_gem("uncut support gem"));
        assert!(!is_uncut_gem("chaos orb"));
    }

    #[test]
    fn edit_distance_and_similarity() {
        assert_eq!(levenshtein("chaos", "chao"), 1);
        assert_eq!(key_similarity("chaos", "chaos"), 1.0);
        assert!(key_similarity("chaos", "chao") >= 0.8);
        assert!(key_similarity("chaos", "divine") < 0.5);
    }

    #[test]
    fn slugs_for_poe_ninja() {
        assert_eq!(name_slug("Jeweller's Orb"), "jewellers-orb");
        assert_eq!(name_slug("Greater Chaos Orb"), "greater-chaos-orb");
        assert_eq!(name_slug("  "), "");
    }
}
