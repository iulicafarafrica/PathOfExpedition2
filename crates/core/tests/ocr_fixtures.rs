use poe_core::rows::{
    detect_region_from_lines, find_row_gaps, normalize_name, panel_detected, parse_lines, DisplayBox, LineInput,
};
use serde_json::Value;
use std::collections::HashSet;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/ocr-cases.json")).unwrap()
}

fn lines_of(v: &Value) -> Vec<LineInput> {
    v["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| LineInput {
            text: l["text"].as_str().unwrap_or("").to_string(),
            x: l["x"].as_f64().unwrap_or(0.0),
            y: l["y"].as_f64().unwrap_or(0.0),
            x2: l["x2"].as_f64().unwrap_or(0.0),
            y2: l["y2"].as_f64().unwrap_or(0.0),
        })
        .collect()
}

fn known_rewards() -> HashSet<String> {
    let raw = include_str!("../../../src-tauri/resources/data/recipes.json");
    let recipes: Vec<Value> = serde_json::from_str(raw).unwrap();
    recipes
        .iter()
        .filter_map(|r| r["reward"].as_str().map(normalize_name))
        .collect()
}

#[test]
fn scroll_passes_gate_only_with_known_rewards_and_closed_panel_does_not() {
    let fx = fixture();
    let known = known_rewards();
    let scroll_lines = lines_of(&fx["scroll"]);
    let scroll = parse_lines(&scroll_lines);
    assert_eq!(scroll.len(), 9);
    assert!(!panel_detected(&scroll_lines, None, None));
    assert!(panel_detected(&scroll_lines, Some(&known), None));
    let closed = lines_of(&fx["closed"]);
    assert!(!panel_detected(&closed, Some(&known), None));
}

#[test]
fn row_gaps_detected_at_1080p_and_4k() {
    let fx = fixture();
    let rows1080 = parse_lines(&lines_of(&fx["missingRow"]));
    assert_eq!(rows1080.len(), 4);
    let ys: Vec<f64> = rows1080.iter().map(|r| r.y).collect();
    assert!(find_row_gaps(&ys, 1.0).warning);
    let ys4k: Vec<f64> = ys.iter().map(|y| y * 2.0).collect();
    assert!(find_row_gaps(&ys4k, 2.0).warning);
    let scroll = parse_lines(&lines_of(&fx["scroll"]));
    let sys: Vec<f64> = scroll.iter().map(|r| r.y).collect();
    assert!(!find_row_gaps(&sys, 1.0).warning);
    let sys4k: Vec<f64> = sys.iter().map(|y| y * 2.0).collect();
    assert!(!find_row_gaps(&sys4k, 2.0).warning);
}

#[test]
fn auto_detect_region_identical_1080p_and_4k() {
    let fx = fixture();
    let known = known_rewards();
    let run = |key: &str| {
        let v = &fx[key];
        let disp = &v["display"];
        let display = DisplayBox {
            x: disp["x"].as_f64().unwrap(),
            y: disp["y"].as_f64().unwrap(),
            width: disp["width"].as_f64().unwrap(),
            height: disp["height"].as_f64().unwrap(),
        };
        let scale = v["scale"].as_f64().unwrap();
        detect_region_from_lines(&lines_of(v), &display, scale, Some(&known), None)
    };
    let d1080 = run("autoDetect1080");
    let d4k = run("autoDetect4k");
    assert!(d1080.ok, "{:?}", d1080.error);
    assert!(d4k.ok, "{:?}", d4k.error);
    assert_eq!(d1080.region.unwrap(), d4k.region.unwrap());
    assert_eq!(d1080.rows, 3);
    let v = &fx["autoDetect1080"];
    let miss = detect_region_from_lines(
        &lines_of(&fx["closed"]),
        &DisplayBox { x: 0.0, y: 0.0, width: 1920.0, height: 1080.0 },
        v["scale"].as_f64().unwrap(),
        Some(&known),
        None,
    );
    assert!(!miss.ok);
    assert_eq!(miss.error.as_deref(), Some("noAnchor"));
}
