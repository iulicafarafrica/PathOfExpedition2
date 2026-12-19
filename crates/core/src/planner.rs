//! Rune Planner (portat din planner.js): normRune, reverse-lookup, danger, chase.
//! Datele (recipes.json / runes.json) sunt incarcate de stratul Tauri si trimise aici.
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Rune {
    pub name: String,
    pub slug: String,
    pub sprite: Option<String>,
    pub rare: bool,
    pub combos: u32,
    pub effects: Vec<String>,
    pub datamined: Vec<String>,
    pub danger: i64,
    pub propagate: String,
    pub tier: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Recipe {
    pub reward: String,
    pub qty: u32,
    pub category: String,
    pub slots: u32,
    pub runes: Vec<String>,
    pub icon: Option<Value>,
    pub unlock: Option<Value>,
    pub random: bool,
    pub value: Option<f64>,
    pub value_cur: Option<String>,
    pub value_div: Option<f64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Danger {
    pub sum: i64,
    pub max: i64,
    pub avg: f64,
    pub extra: usize,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecipeListItem {
    pub reward: String,
    pub qty: u32,
    pub category: String,
    pub slots: u32,
    pub runes: Vec<String>,
    pub random: bool,
    pub value: Option<f64>,
    pub value_cur: Option<String>,
    pub value_div: Option<f64>,
    pub unlock: Option<Value>,
    pub danger: Danger,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SrcValue {
    pub value: f64,
    pub cur: Option<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecipeDecorated {
    pub reward: String,
    pub qty: u32,
    pub category: String,
    pub slots: u32,
    pub runes: Vec<String>,
    pub icon: Option<Value>,
    pub unlock: Option<Value>,
    pub random: bool,
    pub value: f64,
    pub unit_value: Option<f64>,
    pub priced: bool,
    pub cost: Option<f64>,
    pub cost_known: bool,
    pub net: Option<f64>,
    pub src: Option<SrcValue>,
    pub danger: Danger,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChaseItem {
    pub reward: String,
    pub qty: u32,
    pub runes: Vec<String>,
    pub kind: String,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PropagateAdvice {
    pub good: Vec<String>,
    pub bad: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct MatchResult {
    pub exact: Vec<RecipeDecorated>,
    pub contains: Vec<RecipeDecorated>,
}

fn trailing_rune_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\brunes?\b\s*$").unwrap())
}

/// normalizare nume de runa: lowercase, fara apostroafe/punct, spatiu unic,
/// si fara sufixul optional "rune" ("Moon" == "Moon Rune").
pub fn norm_rune(name: &str) -> String {
    let mut s = String::with_capacity(name.len());
    for ch in name.to_lowercase().chars() {
        if ch == '\'' || ch == '\u{2019}' {
            continue;
        }
        let keep = ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == ' ';
        s.push(if keep { ch } else { ' ' });
    }
    let collapsed = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = trailing_rune_re().replace(&collapsed, "").to_string();
    trimmed.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn rune_map(runes: &[Rune]) -> HashMap<String, Rune> {
    let mut m = HashMap::new();
    for r in runes {
        m.insert(norm_rune(&r.name), r.clone());
    }
    m
}

fn multiset(arr: &[String]) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for x in arr {
        let k = norm_rune(x);
        if !k.is_empty() {
            *m.entry(k).or_insert(0) += 1;
        }
    }
    m
}

fn ms_has_all(hay: &BTreeMap<String, usize>, need: &BTreeMap<String, usize>) -> bool {
    need.iter().all(|(k, v)| hay.get(k).copied().unwrap_or(0) >= *v)
}

fn ms_equal(a: &BTreeMap<String, usize>, b: &BTreeMap<String, usize>) -> bool {
    a.len() == b.len() && a.iter().all(|(k, v)| b.get(k) == Some(v))
}

pub fn recipe_danger(recipe: &Recipe, runes: &HashMap<String, Rune>) -> Danger {
    let mut sum: i64 = 0;
    let mut max: i64 = 0;
    for rn in &recipe.runes {
        let d = runes.get(&norm_rune(rn)).map(|r| r.danger).unwrap_or(3);
        sum += d;
        if d > max {
            max = d;
        }
    }
    let avg = if recipe.runes.is_empty() { 0.0 } else { sum as f64 / recipe.runes.len() as f64 };
    Danger { sum, max, avg, extra: 0 }
}

pub fn propagate_advice(runes_present: &[String], runes: &HashMap<String, Rune>) -> PropagateAdvice {
    let mut seen = HashSet::new();
    let mut good = Vec::new();
    let mut bad = Vec::new();
    for rn in runes_present {
        let k = norm_rune(rn);
        if k.is_empty() || !seen.insert(k.clone()) {
            continue;
        }
        let Some(info) = runes.get(&k) else { continue };
        if info.propagate == "good" {
            good.push(info.name.clone());
        } else if info.propagate == "bad" {
            bad.push(info.name.clone());
        }
    }
    PropagateAdvice { good, bad }
}

pub fn list_recipes(recipes: &[Recipe], runes: &HashMap<String, Rune>) -> Vec<RecipeListItem> {
    recipes
        .iter()
        .map(|r| RecipeListItem {
            reward: r.reward.clone(),
            qty: if r.qty == 0 { 1 } else { r.qty },
            category: r.category.clone(),
            slots: r.slots,
            runes: r.runes.clone(),
            random: r.random,
            value: r.value,
            value_cur: r.value_cur.clone().filter(|s| !s.is_empty()),
            value_div: r.value_div,
            unlock: r.unlock.clone().filter(|v| !v.is_null()),
            danger: recipe_danger(r, runes),
        })
        .collect()
}

pub fn list_chase(recipes: &[Recipe]) -> Vec<ChaseItem> {
    recipes
        .iter()
        .filter(|r| {
            let name = r.reward.to_lowercase();
            name == "mirror of kalandra"
                || (name == "divine orb" && r.qty >= 10)
                || name.ends_with("boon")
        })
        .map(|r| ChaseItem {
            reward: r.reward.clone(),
            qty: if r.qty == 0 { 1 } else { r.qty },
            runes: r.runes.clone(),
            kind: if r.reward.to_lowercase().ends_with("boon") { "boon".into() } else { "jackpot".into() },
        })
        .collect()
}

fn decorate(rec: &Recipe, runes: &HashMap<String, Rune>, price_of: Option<&dyn Fn(&str, &Recipe) -> Option<f64>>, extra: usize) -> RecipeDecorated {
    let mut danger = recipe_danger(rec, runes);
    danger.avg = ((danger.avg * 10.0 + 0.5).floor()) / 10.0;
    danger.extra = extra;
    let unit = price_of.and_then(|f| f(&rec.reward, rec));
    let qty = if rec.qty == 0 { 1 } else { rec.qty };
    let value = unit.map(|u| u * qty as f64).unwrap_or(0.0);
    let mut cost: Option<f64> = None;
    if let Some(f) = price_of {
        let parts: Vec<Option<f64>> = rec.runes.iter().map(|rn| f(rn, rec)).collect();
        if parts.iter().all(|p| p.is_some()) {
            cost = Some(parts.into_iter().flatten().sum());
        }
    }
    let net = match (unit, cost) {
        (Some(_), Some(c)) => Some(value - c),
        _ => None,
    };
    let src = rec.value.map(|v| SrcValue { value: v, cur: rec.value_cur.clone().filter(|s| !s.is_empty()) });
    RecipeDecorated {
        reward: rec.reward.clone(),
        qty,
        category: rec.category.clone(),
        slots: rec.slots,
        runes: rec.runes.clone(),
        icon: rec.icon.clone().filter(|v| !v.is_null()),
        unlock: rec.unlock.clone().filter(|v| !v.is_null()),
        random: rec.random,
        value,
        unit_value: unit,
        priced: unit.is_some(),
        cost,
        cost_known: cost.is_some(),
        net,
        src,
        danger,
    }
}

/// Reverse lookup: runele vazute in panou -> retete exacte / care contin runele.
pub fn match_recipes(
    runes_present: &[String],
    recipes: &[Recipe],
    runes: &HashMap<String, Rune>,
    price_of: Option<&dyn Fn(&str, &Recipe) -> Option<f64>>,
) -> MatchResult {
    let need = multiset(runes_present);
    let has_need = !need.is_empty();
    let mut exact = Vec::new();
    let mut contains = Vec::new();
    for rec in recipes {
        let rec_ms = multiset(&rec.runes);
        if ms_equal(&rec_ms, &need) {
            exact.push(decorate(rec, runes, price_of, 0));
        } else if has_need && ms_has_all(&rec_ms, &need) {
            let extra = rec_ms.len().saturating_sub(need.len());
            contains.push(decorate(rec, runes, price_of, extra));
        }
    }
    exact.sort_by(|a, b| {
        b.value.partial_cmp(&a.value).unwrap_or(Ordering::Equal).then(a.danger.sum.cmp(&b.danger.sum))
    });
    contains.sort_by(|a, b| {
        b.value
            .partial_cmp(&a.value)
            .unwrap_or(Ordering::Equal)
            .then(a.danger.extra.cmp(&b.danger.extra))
            .then(a.danger.sum.cmp(&b.danger.sum))
    });
    MatchResult { exact, contains }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rune(name: &str, danger: i64, propagate: &str) -> Rune {
        Rune { name: name.into(), slug: name.to_lowercase().replace(' ', "-"), danger, propagate: propagate.into(), ..Default::default() }
    }
    fn recipe(reward: &str, qty: u32, runes: &[&str], value: Option<f64>) -> Recipe {
        Recipe {
            reward: reward.into(),
            qty,
            category: "Test".into(),
            slots: runes.len() as u32,
            runes: runes.iter().map(|s| s.to_string()).collect(),
            value,
            value_cur: value.map(|_| "exalted".into()),
            ..Default::default()
        }
    }

    #[test]
    fn norm_rune_strips_rune_suffix() {
        assert_eq!(norm_rune("Moon"), "moon");
        assert_eq!(norm_rune("Moon Rune"), "moon");
        assert_eq!(norm_rune("Oisin's Rune"), "oisins");
    }

    #[test]
    fn exact_and_contains_matches() {
        let runes = vec![rune("Fire Rune", 2, "good"), rune("Moon Rune", 1, "neutral"), rune("Soul Rune", 3, "bad")];
        let map = rune_map(&runes);
        let recipes = vec![
            recipe("A", 1, &["Fire Rune", "Moon Rune", "Soul Rune"], Some(10.0)),
            recipe("B", 1, &["Fire Rune", "Moon Rune"], Some(5.0)),
        ];
        let r = match_recipes(&["Fire Rune".into(), "Moon Rune".into()], &recipes, &map, None);
        assert!(r.exact.iter().any(|x| x.reward == "B"));
        assert!(r.contains.iter().any(|x| x.reward == "A"));
        assert_eq!(r.contains[0].danger.extra, 1);
        let r = match_recipes(&["Fire Rune".into(), "Moon Rune".into(), "Soul Rune".into()], &recipes, &map, None);
        assert_eq!(r.exact.len(), 1);
        assert_eq!(r.exact[0].reward, "A");
    }

    #[test]
    fn prices_cost_net_and_sorting() {
        let runes = vec![rune("Fire Rune", 2, "good"), rune("Moon Rune", 1, "neutral")];
        let map = rune_map(&runes);
        let recipes = vec![
            recipe("Cheap", 1, &["Fire Rune", "Moon Rune"], Some(1.0)),
            recipe("Expensive", 2, &["Fire Rune", "Moon Rune"], Some(10.0)),
        ];
        let price = |name: &str, _: &Recipe| match name {
            "Cheap" => Some(1.0),
            "Expensive" => Some(10.0),
            "Fire Rune" => Some(0.5),
            "Moon Rune" => Some(0.25),
            _ => None,
        };
        let r = match_recipes(&["Fire Rune".into(), "Moon Rune".into()], &recipes, &map, Some(&price));
        assert_eq!(r.exact[0].reward, "Expensive");
        assert_eq!(r.exact[0].value, 20.0);
        assert_eq!(r.exact[0].unit_value, Some(10.0));
        assert_eq!(r.exact[0].cost, Some(0.75));
        assert_eq!(r.exact[0].net, Some(19.25));
        assert_eq!(r.exact[1].value, 1.0);
    }

    #[test]
    fn danger_and_propagate_advice() {
        let runes = vec![rune("Fire Rune", 2, "good"), rune("Moon Rune", 1, "neutral"), rune("Soul Rune", 3, "bad")];
        let map = rune_map(&runes);
        let rec = recipe("X", 1, &["Fire Rune", "Moon Rune", "Soul Rune"], None);
        let d = recipe_danger(&rec, &map);
        assert_eq!((d.sum, d.max), (6, 3));
        let adv = propagate_advice(&["Fire Rune".into(), "Soul Rune".into(), "Moon Rune".into(), "Fire Rune".into(), "Unknown".into()], &map);
        assert_eq!(adv.good, vec!["Fire Rune"]);
        assert_eq!(adv.bad, vec!["Soul Rune"]);
    }

    #[test]
    fn chase_list_filters_jackpots_and_boons() {
        let recipes = vec![
            recipe("Divine Orb", 10, &["Fire Rune"], None),
            recipe("Divine Orb", 2, &["Fire Rune"], None),
            recipe("Mirror of Kalandra", 1, &["Fire Rune"], None),
            recipe("Medved's Boon", 1, &["Fire Rune"], None),
        ];
        let chase = list_chase(&recipes);
        assert_eq!(chase.len(), 3);
        assert_eq!(chase.iter().filter(|c| c.kind == "boon").count(), 1);
    }

    #[test]
    fn list_recipes_maps_fields_and_danger() {
        let runes = vec![rune("Fire Rune", 2, "good")];
        let map = rune_map(&runes);
        let mut rec = recipe("X", 2, &["Fire Rune"], Some(2.52));
        rec.value_div = Some(0.0101);
        rec.unlock = Some(json!(null));
        let list = list_recipes(&[rec], &map);
        assert_eq!(list[0].reward, "X");
        assert_eq!(list[0].qty, 2);
        assert_eq!(list[0].value_cur.as_deref(), Some("exalted"));
        assert_eq!(list[0].value_div, Some(0.0101));
        assert_eq!(list[0].unlock, None);
        assert_eq!(list[0].danger.sum, 2);
    }
}
