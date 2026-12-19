//! Stilul overlay-ului in-game (portat din lib/overlaystyle.js).
//! Validam valorile venite din renderer inainte sa ajunga in config sau CSS.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OverlayStyle {
    pub opacity: f64,
    pub font_size: f64,
    pub scale: f64,
    pub text: String,
    pub accent: String,
}

impl Default for OverlayStyle {
    fn default() -> Self {
        Self {
            opacity: 0.96,
            font_size: 14.0,
            scale: 1.0,
            text: "#ead9a8".into(),
            accent: "#86e592".into(),
        }
    }
}

fn number(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        _ => None,
    }
}

fn clamp(v: Option<f64>, lo: f64, hi: f64, dflt: f64) -> f64 {
    match v {
        Some(n) if n.is_finite() => n.min(hi).max(lo),
        _ => dflt,
    }
}

fn hex(v: Option<&Value>, dflt: &str) -> String {
    let s = v.and_then(Value::as_str).unwrap_or("");
    if s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        s.to_ascii_lowercase()
    } else {
        dflt.to_string()
    }
}

pub fn normalize(raw: &Value) -> OverlayStyle {
    let d = OverlayStyle::default();
    let Some(obj) = raw.as_object() else { return d };
    let font = clamp(number(obj.get("fontSize")), 10.0, 24.0, d.font_size);
    OverlayStyle {
        opacity: clamp(number(obj.get("opacity")), 0.2, 1.0, d.opacity),
        font_size: (font + 0.5).floor(),
        scale: clamp(number(obj.get("scale")), 0.7, 1.6, d.scale),
        text: hex(obj.get("text"), &d.text),
        accent: hex(obj.get("accent"), &d.accent),
    }
}

/// Aplica un patch peste stilul curent; campurile invalide revin la valori sigure.
pub fn patch(base: &Value, update: &Value) -> OverlayStyle {
    let b = normalize(base);
    let mut merged = serde_json::Map::new();
    merged.insert("opacity".into(), json!(b.opacity));
    merged.insert("fontSize".into(), json!(b.font_size));
    merged.insert("scale".into(), json!(b.scale));
    merged.insert("text".into(), json!(b.text));
    merged.insert("accent".into(), json!(b.accent));
    if let Some(u) = update.as_object() {
        for (k, v) in u {
            merged.insert(k.clone(), v.clone());
        }
    }
    normalize(&Value::Object(merged))
}

pub fn normalize_to_value(raw: &Value) -> Value {
    serde_json::to_value(normalize(raw)).unwrap_or_else(|_| json!({}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_for_empty_and_null() {
        assert_eq!(normalize(&json!({})), OverlayStyle::default());
        assert_eq!(normalize(&Value::Null), OverlayStyle::default());
    }

    #[test]
    fn clamps_and_validates_colors() {
        let s = normalize(&json!({"opacity": 9, "fontSize": 99, "scale": 0.1, "text": "#AABBCC", "accent": "red"}));
        assert_eq!(s.opacity, 1.0);
        assert_eq!(s.font_size, 24.0);
        assert_eq!(s.scale, 0.7);
        assert_eq!(s.text, "#aabbcc");
        assert_eq!(s.accent, OverlayStyle::default().accent);
    }

    #[test]
    fn patch_keeps_untouched_fields() {
        let s = patch(&json!({"opacity": 0.5, "fontSize": 18}), &json!({"fontSize": 20}));
        assert_eq!(s.opacity, 0.5);
        assert_eq!(s.font_size, 20.0);
        assert_eq!(s.text, OverlayStyle::default().text);
        let s = patch(&json!({"opacity": 0.5}), &Value::Null);
        assert_eq!(s.opacity, 0.5);
    }
}
