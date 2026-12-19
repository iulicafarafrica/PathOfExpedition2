//! Parser robust pentru randuri OCR din panoul Runeshape (portat din rows.js + lib/region.js):
//! multiplicatori, zgomot OCR ("1x" citit ca "IX"/"lx"/"ix"), name gates, anchor de panou,
//! detectarea regiunii din OCR full-screen si gap-urile dintre randuri.
use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

fn non_alnum_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[^\p{L}\p{N}]+").unwrap())
}

/// Normalizeaza un nume pentru matching: lowercase, doar litere+cifre, spatii single.
pub fn normalize_name(s: &str) -> String {
    let lower = s.to_lowercase();
    let replaced = non_alnum_re().replace_all(&lower, " ");
    replaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn trailing_bracket_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s*[(\[{]\s*[\p{L}\p{N}]{1,3}\s*[)\]}]\s*$").unwrap())
}

fn trailing_x_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\s+[x?]\s*[0-9lioosb]{1,3}\s*$").unwrap())
}

fn trailing_xnum_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s+[xX?×]\s*([0-9]{1,3})$").unwrap())
}

fn confusable_x_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\s*([0-9OoIli]{1,3})\s*[xX?×]\s+(\S.*)$").unwrap())
}

fn single_x_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\s*(?:[1IiLlOo0]{1,2}\s*[xX?×]|[0-9]{1,2})\s+(\S.*)$").unwrap())
}

fn leading_noise_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^(?:[^\s]{1,2}\s+)+").unwrap())
}

fn panel_anchor_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // titlul panoului de runeshaping in toate limbile jocului (OCR-ul il citeste aproximativ)
    RE.get_or_init(|| {
        Regex::new(r"(?i)runeshape|ruweshape|runeshupe|runenform|kombination|kombinaci|combin|комбинац|組み合わせ|조합|ผสม").unwrap()
    })
}

pub fn panel_anchor_matches(text: &str) -> bool {
    panel_anchor_re().is_match(text)
}

fn is_x_marker(c: char) -> bool {
    matches!(c, 'x' | 'X' | '?' | '×')
}

/// Extracteaza multiplicatorul (stack size). Returneaza (qty, explicit, rest).
/// Cazuri: "3x Name", "3xName", "Name x3", si "1x" misread ca "IX"/"lx".
pub fn extract_multiplier(s: &str) -> (u32, bool, String) {
    let raw = s.trim();
    let chars: Vec<(usize, char)> = raw.char_indices().collect();

    // 1. "Nx" undeva in linie: cifre reale (2x, 3x, 14x), precedate de non-alfanumeric,
    //    nu urmate de alta cifra (OCR da des "X" mare pentru marcajul de stack).
    let mut i = 0usize;
    while i < chars.len() {
        let (_, c) = chars[i];
        let prev_ok = i == 0 || !chars[i - 1].1.is_alphanumeric();
        if prev_ok && c.is_ascii_digit() {
            let mut j = i;
            let mut digits = String::new();
            while j < chars.len() && chars[j].1.is_ascii_digit() && digits.len() < 3 {
                digits.push(chars[j].1);
                j += 1;
            }
            let mut k = j;
            while k < chars.len() && chars[k].1.is_whitespace() {
                k += 1;
            }
            if k < chars.len() && is_x_marker(chars[k].1) {
                let after = k + 1;
                let followed_by_digit = after < chars.len() && chars[after].1.is_ascii_digit();
                if !followed_by_digit && !digits.is_empty() {
                    let qty = digits.parse::<u32>().unwrap_or(1).min(999);
                    let end_byte = if after < chars.len() { chars[after].0 } else { raw.len() };
                    return (qty, true, raw[end_byte..].to_string());
                }
            }
        }
        i += 1;
    }

    // 2. trailing "xN" / "XN" / "?N"
    if let Some(m) = trailing_xnum_re().captures(raw) {
        if let Some(q) = m.get(1).and_then(|x| x.as_str().parse::<u32>().ok()) {
            let rest = raw[..m.get(0).unwrap().start()].to_string();
            return (q.min(999), true, rest);
        }
    }

    // 3. "10x" cu OCR-confuzie in token (O/o->0, I/l/i->1): "IOX"/"1OX"/"l0x" = 10x.
    //    Trebuie dupa x/X ca sa nu inghitim nume care incep cu o litera ("IX" ramane 1x).
    if let Some(m) = confusable_x_re().captures(raw) {
        let token = &m[1];
        let fixed: String = token
            .chars()
            .map(|c| match c {
                'O' | 'o' => '0',
                'I' | 'l' | 'i' => '1',
                other => other,
            })
            .collect();
        if let Ok(qty) = fixed.parse::<u32>() {
            if qty >= 1 {
                return (qty.min(999), true, m[2].to_string());
            }
        }
    }

    // 4. cazul "1" misread ca litera (I, l, i, O, 0): token cu marcaj x/X obligatoriu
    if let Some(m) = single_x_re().captures(raw) {
        return (1, true, m[1].to_string());
    }
    (1, false, raw.to_string())
}

/// Strimuta zgomotul de la inceput: tokeni scurti (1-2 chari).
pub fn strip_leading_noise(norm: &str) -> String {
    let s = leading_noise_re().replace(norm, "");
    s.trim_start().to_string()
}

/// Gate: un rand valid trebuie sa aiba minim 4 chari si un cuvant de minim 4 chari.
pub fn name_gate_reject(name: &str) -> Option<&'static str> {
    if name.chars().count() < 4 {
        return Some("short");
    }
    let has_word4 = name.split(' ').any(|w| w.chars().count() >= 4);
    if !has_word4 {
        return Some("noword");
    }
    if panel_anchor_re().is_match(name) {
        return Some("title");
    }
    None
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedRow {
    pub qty: u32,
    pub name: String,
    pub raw: String,
    pub explicit: bool,
}

/// Parseaza un rand OCR -> {qty, name, raw, explicit} sau None (daca nu e un rand de item).
pub fn parse_row(raw_line: &str) -> Option<ParsedRow> {
    if raw_line.trim().is_empty() {
        return None;
    }
    let mut s = raw_line.trim().to_string();
    s = trailing_bracket_re().replace(&s, "").trim().to_string();
    s = trailing_x_re().replace(&s, "").trim().to_string();
    let (qty, explicit, rest) = extract_multiplier(&s);
    let n1 = normalize_name(&rest);
    let n2 = strip_leading_noise(&n1);
    let name = normalize_name(&n2);
    if name_gate_reject(&name).is_some() {
        return None;
    }
    Some(ParsedRow { qty, name, raw: raw_line.trim().to_string(), explicit })
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct LineInput {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub x2: f64,
    pub y2: f64,
}

impl LineInput {
    pub fn text_only(text: &str) -> Self {
        Self { text: text.to_string(), x: 0.0, y: 0.0, x2: 0.0, y2: 0.0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedLine {
    pub qty: u32,
    pub name: String,
    pub raw: String,
    pub explicit: bool,
    pub y: f64,
}

/// Parseaza liniile cu Y (pastreaza y-ul pentru overlay).
pub fn parse_lines(lines: &[LineInput]) -> Vec<ParsedLine> {
    let mut out = Vec::new();
    for l in lines {
        if l.text.trim().is_empty() {
            continue;
        }
        if let Some(r) = parse_row(&l.text) {
            out.push(ParsedLine { qty: r.qty, name: r.name, raw: r.raw, explicit: r.explicit, y: l.y });
        }
    }
    out
}

fn line_text(l: &LineInput) -> String {
    l.text.trim().to_string()
}

/// Gate de panou: titlul panoului (in orice limba) SAU minim 2 randuri cu cantitate
/// explicita SAU minim 2 randuri care sunt recompense cunoscute din recipes.json (dupa traducere).
pub fn panel_detected(
    lines: &[LineInput],
    known: Option<&HashSet<String>>,
    translate: Option<&dyn Fn(&str) -> String>,
) -> bool {
    let arr: Vec<&LineInput> = lines.iter().filter(|l| !l.text.trim().is_empty()).collect();
    if arr.iter().any(|l| panel_anchor_re().is_match(&l.text)) {
        return true;
    }
    let mut evidence = 0usize;
    for l in arr {
        let Some(r) = parse_row(&line_text(l)) else { continue };
        if r.explicit {
            evidence += 1;
            continue;
        }
        if let Some(set) = known {
            if !set.is_empty() {
                let en = match translate {
                    Some(f) => f(&r.name),
                    None => r.name.clone(),
                };
                if set.contains(&normalize_name(&en)) {
                    evidence += 1;
                }
            }
        }
    }
    evidence >= 2
}

// ---------- regiune (lib/region.js) ----------

fn js_round(v: f64) -> f64 {
    // Math.round: jumatatile spre +infinit
    (v + 0.5).floor()
}

#[derive(Clone, Debug, PartialEq)]
pub struct DisplayBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DetectOutcome {
    pub ok: bool,
    pub error: Option<String>,
    pub title: String,
    pub rows: usize,
    pub region: Option<DisplayBox>,
}

impl DetectOutcome {
    fn fail(err: &str) -> Self {
        Self { ok: false, error: Some(err.to_string()), title: String::new(), rows: 0, region: None }
    }
}

fn line_box(l: &LineInput) -> (f64, f64, f64, f64) {
    let x = l.x;
    let y = l.y;
    let x2 = l.x2.max(x);
    let y2 = l.y2.max(y);
    (x, y, x2, y2)
}

/// Detecteaza regiunea panoului Runeshape din liniile OCR full-screen.
/// `display` si `scale` ca in Electron: display = bounds DIP, scale = px fizici / DIP.
pub fn detect_region_from_lines(
    lines: &[LineInput],
    display: &DisplayBox,
    scale: f64,
    known: Option<&HashSet<String>>,
    translate: Option<&dyn Fn(&str) -> String>,
) -> DetectOutcome {
    if !(display.width > 0.0) || !(display.height > 0.0) {
        return DetectOutcome::fail("noDisplay");
    }
    let k = if scale > 0.0 { scale } else { 1.0 };
    let max_panel_dip = 900.0_f64;
    let arr: Vec<&LineInput> = lines.iter().filter(|l| !l.text.trim().is_empty()).collect();

    let mut titles: Vec<&LineInput> = arr.iter().copied().filter(|l| panel_anchor_re().is_match(&l.text)).collect();
    titles.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal));
    let Some(title) = titles.first().copied() else {
        return DetectOutcome::fail("noAnchor");
    };
    let (tx, ty, tx2, ty2) = line_box(title);
    let _ = tx;
    let max_below = ty + max_panel_dip * k;

    // Candidate sub titlu: recompense cunoscute (din recipes.json) sau randuri cu cantitate
    // explicita. Randurile doar "explicite" dar necunoscute sunt acceptate doar daca sunt in
    // lant langa titlu / randul anterior (<= 160 DIP): altfel text din HUD/chat de jos ar
    // intinde regiunea peste tot ecranul si auto-detect ar produce o regiune uriasa fara sens.
    let mut cands: Vec<((f64, f64, f64, f64), bool)> = Vec::new();
    for l in &arr {
        let b = line_box(l);
        if b.1 <= ty {
            continue;
        }
        if b.1 > max_below {
            continue;
        }
        let Some(r) = parse_row(&l.text) else { continue };
        let en = match translate {
            Some(f) => normalize_name(&f(&r.name)),
            None => r.name.clone(),
        };
        let is_known = known.map(|s| s.contains(&en)).unwrap_or(false);
        if r.explicit || is_known {
            cands.push((b, is_known));
        }
    }
    cands.sort_by(|a, b| a.0 .1.partial_cmp(&b.0 .1).unwrap_or(std::cmp::Ordering::Equal));
    let chain_max = 160.0 * k;
    let mut rows: Vec<(f64, f64, f64, f64)> = Vec::new();
    for (b, is_known) in cands {
        let near_title = b.1 - ty <= chain_max;
        let near_prev = rows.last().map(|p: &(f64, f64, f64, f64)| b.1 - p.1 <= chain_max).unwrap_or(false);
        if is_known || near_title || near_prev {
            rows.push(b);
        }
    }
    if rows.is_empty() {
        return DetectOutcome::fail("noRows");
    }
    rows.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut x_right = tx2;
    let mut y_bottom = ty2;
    for r in &rows {
        if r.2 > x_right {
            x_right = r.2;
        }
        if r.3 > y_bottom {
            y_bottom = r.3;
        }
    }
    let pad = 12.0 * k;
    let disp_w_px = display.width * k;
    let disp_h_px = display.height * k;
    let y_top_px = (ty - pad * 1.5).max(0.0);
    let y_bot_px = (y_bottom + pad).min(disp_h_px);
    let x_right_px = (x_right + pad).min(disp_w_px);
    let ry = y_top_px / k;
    let rw = 120.0_f64.max(display.width.min(x_right_px / k));
    let rh = 80.0_f64.max((display.height - ry).min((y_bot_px - y_top_px) / k));
    DetectOutcome {
        ok: true,
        error: None,
        title: title.text.clone(),
        rows: rows.len(),
        region: Some(DisplayBox {
            x: js_round(display.x),
            y: js_round(display.y + ry),
            width: js_round(rw),
            height: js_round(rh),
        }),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GapResult {
    pub warning: bool,
    pub gaps: usize,
    pub median: f64,
}

/// Detecteaza un "gol" intre randurile consecutive (ex. OCR a sarit un rand la scroll).
/// y sunt in pixeli fizici; scale = px fizici / DIP.
pub fn find_row_gaps(ys_in: &[f64], scale: f64) -> GapResult {
    let k = if scale > 0.0 { scale } else { 1.0 };
    let mut ys: Vec<f64> = ys_in.iter().copied().filter(|n| n.is_finite()).collect();
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    if ys.len() < 3 {
        return GapResult { warning: false, gaps: 0, median: 0.0 };
    }
    let diffs: Vec<f64> = ys.windows(2).map(|w| w[1] - w[0]).collect();
    let mut sorted = diffs.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = sorted.len();
    let median = if n % 2 == 1 { sorted[(n - 1) / 2] } else { (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0 };
    if !(median > 4.0 * k) {
        return GapResult { warning: false, gaps: 0, median };
    }
    let mut bad = 0usize;
    for d in &diffs {
        if *d > median * 1.6 + 2.0 * k {
            bad += 1;
        }
    }
    GapResult { warning: bad > 0, gaps: bad, median }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(items: &[&str]) -> HashSet<String> {
        items.iter().map(|s| normalize_name(s)).collect()
    }

    #[test]
    fn parses_item_row() {
        let r = parse_row("3x Regal Orb").unwrap();
        assert_eq!(r.qty, 3);
        assert_eq!(r.name, "regal orb");
        assert!(r.explicit);
    }

    #[test]
    fn rejects_title_short_and_empty() {
        assert_eq!(parse_row("Runeshape Combinations"), None);
        assert_eq!(parse_row("ab"), None);
        assert_eq!(parse_row(""), None);
        assert_eq!(parse_row("   "), None);
    }

    #[test]
    fn chat_lines_starting_with_letter_are_not_explicit() {
        for s in ["I am selling stuff", "O friend here", "l something"] {
            let r = parse_row(s);
            assert!(r.is_none() || !r.unwrap().explicit, "{s} nu trebuie tratat ca item cu qty");
        }
    }

    #[test]
    fn multiplier_variants() {
        let r = parse_row("IX Greater Chaos Orb").unwrap();
        assert_eq!((r.qty, r.explicit, r.name.as_str()), (1, true, "greater chaos orb"));
        let r = parse_row("IOX Regal Orb").unwrap();
        assert_eq!((r.qty, r.name.as_str()), (10, "regal orb"));
        let r = parse_row("l0x Regal Orb").unwrap();
        assert_eq!((r.qty, r.name.as_str()), (10, "regal orb"));
        // in parseRow forma trailing "xN" e stack count-ul de pe bara de rune, deci se taie inainte
        let r = parse_row("Regal Orb x7").unwrap();
        assert_eq!((r.qty, r.name.as_str(), r.explicit), (1, "regal orb", false));
        let (q, ex, rest) = extract_multiplier("Regal Orb x7");
        assert_eq!((q, ex, rest.as_str()), (7, true, "Regal Orb"));
        let r = parse_row("lx Uncut Spirit Gem (Level 19)").unwrap();
        assert_eq!((r.qty, r.name.as_str()), (1, "uncut spirit gem level 19"));
        let (q, ex, _) = extract_multiplier("3xName");
        assert_eq!((q, ex), (3, true));
    }

    #[test]
    fn parse_lines_keeps_y_and_items_without_title() {
        let out = parse_lines(&[
            LineInput::text_only("Runeshape"),
            LineInput { text: "3x Regal Orb".into(), y: 220.0, ..Default::default() },
        ]);
        assert!(out.iter().any(|r| r.name == "regal orb" && r.y == 220.0));

        let out = parse_lines(&[
            LineInput { text: "Größere Umwandlungssphäre".into(), y: 108.0, ..Default::default() },
            LineInput { text: "nx Ungeschnittene Fertigkeitengemme (Stufe 19)".into(), y: 171.0, ..Default::default() },
            LineInput { text: "IX Schutzrune".into(), y: 234.0, ..Default::default() },
        ]);
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].name, "größere umwandlungssphäre");
    }

    #[test]
    fn localized_titles_are_anchors_but_items_are_not() {
        for s in [
            "Runenform-Kombinationen", "Combinaisons de runes", "Combinaciones de runas",
            "Combinações de Runas", "Комбинации рун", "ルーンの組み合わせ", "룬 조합", "การผสมรูน",
        ] {
            assert!(panel_anchor_matches(s), "anchor: {s}");
            assert_eq!(parse_row(s), None);
        }
        for s in ["Schutzrune", "Geistrune", "Greater Chaos Orb", "Сфера хаоса"] {
            assert!(!panel_anchor_matches(s), "nu e titlu: {s}");
        }
    }

    #[test]
    fn panel_detected_by_title_or_two_rows() {
        let l = |v: &[&str]| v.iter().map(|s| LineInput::text_only(s)).collect::<Vec<_>>();
        assert!(panel_detected(&l(&["Runenform-Kombinationen", "3x Größere Umwandlungssphäre"]), None, None));
        assert!(panel_detected(&l(&["Runeshape Combinations"]), None, None));
        assert!(panel_detected(&l(&[
            "Rumenform-éhtbihationem",
            "3x Größere Umwandlungssphäre",
            "1x Schutzrune",
        ]), None, None));
        assert!(!panel_detected(&l(&["Chaos Orb", "Divine Orb", "Exalted Orb"]), None, None));
        assert!(!panel_detected(&l(&[]), None, None));
    }

    #[test]
    fn panel_detected_by_known_rewards_and_translation() {
        let k = known(&["skill level 20 skyfall", "support healing runes", "greater exalted orb", "warding rune"]);
        let l = |v: &[&str]| v.iter().map(|s| LineInput::text_only(s)).collect::<Vec<_>>();
        assert!(panel_detected(&l(&["Skill Level 20: Skyfall", "Support: Healing Runes"]), Some(&k), None));
        assert!(!panel_detected(&l(&["Skill Level 20: Skyfall", "some random text"]), Some(&k), None));
        assert!(!panel_detected(&l(&["Skill Level 20: Skyfall", "Support: Healing Runes"]), None, None));
        let tr = |s: &str| match s {
            "größere umwandlungssphäre" => "Greater Exalted Orb".to_string(),
            "schutzrune" => "Warding Rune".to_string(),
            other => other.to_string(),
        };
        assert!(panel_detected(&l(&["Größere Umwandlungssphäre", "Schutzrune"]), Some(&k), Some(&tr)));
    }

    #[test]
    fn row_gaps_detected_at_1080p_and_4k() {
        let ys = [100.0, 163.0, 289.0, 352.0];
        assert!(find_row_gaps(&ys, 1.0).warning);
        let ys4k: Vec<f64> = ys.iter().map(|y| y * 2.0).collect();
        assert!(find_row_gaps(&ys4k, 2.0).warning);
        let ok = [100.0, 163.0, 226.0, 289.0, 352.0];
        assert!(!find_row_gaps(&ok, 1.0).warning);
        let ok4k: Vec<f64> = ok.iter().map(|y| y * 2.0).collect();
        assert!(!find_row_gaps(&ok4k, 2.0).warning);
        assert!(!find_row_gaps(&[], 1.0).warning);
    }

    #[test]
    fn detects_region_from_lines() {
        let lines = vec![
            LineInput { text: "Runeshape Combinations".into(), x: 10.0, y: 100.0, x2: 250.0, y2: 120.0 },
            LineInput { text: "3x Regal Orb".into(), x: 10.0, y: 170.0, x2: 700.0, y2: 190.0 },
            LineInput { text: "2x Exalted Orb".into(), x: 10.0, y: 240.0, x2: 720.0, y2: 260.0 },
            LineInput { text: "1x Divine Orb".into(), x: 10.0, y: 310.0, x2: 600.0, y2: 330.0 },
        ];
        let disp = DisplayBox { x: 0.0, y: 0.0, width: 1920.0, height: 1080.0 };
        let d = detect_region_from_lines(&lines, &disp, 1.0, None, None);
        assert!(d.ok, "{:?}", d.error);
        let r = d.region.unwrap();
        assert_eq!(r.x, 0.0);
        assert_eq!(d.rows, 3);
        assert!(r.width >= 720.0 && r.height > 240.0);
        // 4K cu scale 2 => aceeasi regiune DIP
        let lines4k: Vec<LineInput> = lines
            .iter()
            .map(|l| LineInput { text: l.text.clone(), x: l.x * 2.0, y: l.y * 2.0, x2: l.x2 * 2.0, y2: l.y2 * 2.0 })
            .collect();
        let disp4k = DisplayBox { x: 0.0, y: 0.0, width: 1920.0, height: 1080.0 };
        let d4 = detect_region_from_lines(&lines4k, &disp4k, 2.0, None, None);
        assert!(d4.ok);
        assert_eq!(d4.region.unwrap(), r);
        // fara anchor
        let miss = detect_region_from_lines(
            &[LineInput::text_only("Chaos Orb"), LineInput::text_only("Divine Orb")],
            &disp,
            1.0,
            None,
            None,
        );
        assert!(!miss.ok);
        assert_eq!(miss.error.as_deref(), Some("noAnchor"));
    }

    #[test]
    fn detect_region_ignores_far_explicit_noise_but_keeps_known_rewards() {
        // titlu sus + un rand "explicit" razlet la 600 DIP sub el (HUD/chat) -> nu intinde regiunea
        let lines = vec![
            LineInput { text: "Runeshape Combinations".into(), x: 10.0, y: 100.0, x2: 250.0, y2: 120.0 },
            LineInput { text: "3x Random HUD Noise".into(), x: 10.0, y: 700.0, x2: 400.0, y2: 720.0 },
        ];
        let disp = DisplayBox { x: 0.0, y: 0.0, width: 1920.0, height: 1080.0 };
        let empty = HashSet::new();
        let d = detect_region_from_lines(&lines, &disp, 1.0, Some(&empty), None);
        assert!(!d.ok);
        assert_eq!(d.error.as_deref(), Some("noRows"));
        // o recompensa cunoscuta jos este pastrata (lista poate fi derulata)
        let k = known(&["chaos orb"]);
        let lines2 = vec![
            LineInput { text: "Runeshape Combinations".into(), x: 10.0, y: 100.0, x2: 250.0, y2: 120.0 },
            LineInput { text: "1x Chaos Orb".into(), x: 10.0, y: 400.0, x2: 400.0, y2: 420.0 },
        ];
        let d2 = detect_region_from_lines(&lines2, &disp, 1.0, Some(&k), None);
        assert!(d2.ok, "{:?}", d2.error);
        assert_eq!(d2.rows, 1);
        // randurile explicite apropiate de titlu raman acceptate
        let lines3 = vec![
            LineInput { text: "Runeshape Combinations".into(), x: 10.0, y: 100.0, x2: 250.0, y2: 120.0 },
            LineInput { text: "3x Regal Orb".into(), x: 10.0, y: 180.0, x2: 400.0, y2: 200.0 },
        ];
        let d3 = detect_region_from_lines(&lines3, &disp, 1.0, Some(&empty), None);
        assert!(d3.ok);
        assert_eq!(d3.rows, 1);
    }
}
