//! The food search the Foods page and, later, the diary's add-food dialog use; rules only, no I/O.
//!
//! One ranked, typo-tolerant list over the bundled foods, My Foods and cached Open Food Facts
//! products. My Foods and online products are passed in, never read from a global (the recipe
//! estimator's `set_my_foods` is for the estimator only).

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::ingredients;
use crate::model::{MyFood, Nutrients};
use crate::nutrition::{self, DbFood};

/// Most rows one search returns.
pub const MAX_RESULTS: usize = 50;

/// An Open Food Facts product, from a search or the local cache.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct OnlineFood {
    pub code: String,
    pub name: String,
    pub brands: String,
    pub per100: Nutrients,
    pub serving: String,
    pub serving_g: f32,
    pub suspect: bool,
    pub fetched: u64,
    pub last_used: u64,
}

/// One line of the result list. Values are already rounded by [`display`]; `None` is "not reported" (shown as "–").
#[derive(Serialize, Clone, Debug)]
pub struct FoodRow {
    /// `db:<id>`, `my:<id>` or `off:<code>`
    pub key: String,
    pub name: String,
    pub brand: String,
    /// `My Food`, `USDA`, `Canada` or `Open Food Facts`
    pub tag: &'static str,
    pub kcal: Option<f32>,
    pub protein: Option<f32>,
    pub carbs: Option<f32>,
    pub fat: Option<f32>,
    /// What the numbers are for: "per 100 g", or "per 1 scoop (31 g)" for a My Food.
    pub basis: String,
}

/// The one rounding for the window: calories and sodium to whole numbers, everything else to 1 decimal; unknown stays unknown.
pub fn display(n: &Nutrients) -> Nutrients {
    let r = |v: Option<f32>, k: f32| v.map(|x| (x * k).round() / k);
    Nutrients {
        calories: r(n.calories, 1.0),
        protein_g: r(n.protein_g, 10.0),
        fat_g: r(n.fat_g, 10.0),
        carbs_g: r(n.carbs_g, 10.0),
        fiber_g: r(n.fiber_g, 10.0),
        sugar_g: r(n.sugar_g, 10.0),
        sodium_mg: r(n.sodium_mg, 1.0),
    }
}

/// A number with one decimal and no trailing ".0" ("31", "28.4").
pub(crate) fn num1(x: f32) -> String {
    let s = format!("{:.1}", x);
    s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
}

// ---------------------------------------------------------------------------------------------
// Scoring

// Ranking weights, tuned against the golden-query test (see 02-04-SUMMARY).
const ALL_MATCHED: f32 = 1.0;
const HEAD_HIT: f32 = 0.3;
const FIRST_TOKEN: f32 = 0.4;
const PRECISION: f32 = 1.0;
const PROCESSED_PENALTY: f32 = 0.5;
const MY_FOOD_BONUS: f32 = 0.05;
/// The food the recipe estimator picks for the query words (its hand-checked matches) is what people usually mean.
const ESTIMATOR_PICK: f32 = 1.5;
/// Words that mark a prepared or processed food; each one the query did not ask for costs `PROCESSED_PENALTY`.
const PROCESSED: &[&str] = &["breaded", "tender", "roll", "nugget", "patty", "fried", "sandwich", "deli"];

fn words(s: &str) -> Vec<String> {
    ingredients::match_key(s).split(' ').filter(|w| !w.is_empty()).map(String::from).collect()
}

/// How well food word `v` stands for query word `q`: exact 1.0, prefix (last query word only) 0.85,
/// a small typo 0.75 - 0.2 per edit; words of 3 letters or fewer are never fuzzy.
fn weight(q: &str, last: bool, v: &str) -> Option<f32> {
    if v == q {
        return Some(1.0);
    }
    let n = q.chars().count();
    if last && n >= 2 && v.starts_with(q) {
        return Some(0.85);
    }
    let max_d = if n <= 3 { 0 } else if n <= 7 { 1 } else { 2 };
    if max_d == 0 || v.chars().count().abs_diff(n) > max_d {
        return None;
    }
    let d = strsim::damerau_levenshtein(v, q);
    (d <= max_d).then(|| 0.75 - 0.2 * d as f32)
}

/// Score of one food (its words, and the words before its first comma) for the query, or `None` when no query word matches.
/// `w(i, word)` is the weight of a food word for query word `i`.
fn score(q: &[String], toks: &[String], head: &[String], w: &dyn Fn(usize, &str) -> Option<f32>) -> Option<f32> {
    let (mut sum, mut matched, mut head_hits) = (0.0, 0, 0);
    for i in 0..q.len() {
        let best = toks.iter().filter_map(|t| w(i, t).map(|x| (x, t))).max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((x, t)) = best {
            sum += x;
            matched += 1;
            if head.iter().any(|h| h == t) {
                head_hits += 1;
            }
        }
    }
    if matched == 0 {
        return None;
    }
    let mut s = sum + PRECISION * matched as f32 / toks.len().max(1) as f32 + HEAD_HIT * head_hits as f32;
    if matched == q.len() {
        s += ALL_MATCHED;
    }
    if toks.first().is_some_and(|t| (0..q.len()).any(|i| w(i, t).is_some())) {
        s += FIRST_TOKEN;
    }
    let extra = toks.iter().filter(|t| PROCESSED.contains(&t.as_str()) && !q.contains(t)).count();
    Some(s - PROCESSED_PENALTY * extra as f32)
}

/// Vocabulary of the bundled foods' words with the foods that hold each, built once.
struct Index {
    vocab: Vec<(String, Vec<u32>)>,
}

fn index() -> &'static Index {
    static INDEX: OnceLock<Index> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut m: HashMap<&str, Vec<u32>> = HashMap::new();
        for (i, f) in nutrition::db_foods().iter().enumerate() {
            let mut seen: HashSet<&str> = HashSet::new();
            for t in &f.tokens {
                if seen.insert(t) {
                    m.entry(t).or_default().push(i as u32);
                }
            }
        }
        Index { vocab: m.into_iter().map(|(k, v)| (k.to_string(), v)).collect() }
    })
}

/// Build the index now (the shell calls this on a background thread at start, so the first keystroke does not pay).
pub fn warm() {
    index();
}

#[derive(Clone, Copy)]
enum Item {
    Db(usize),
    Mine(usize),
    Online(usize),
}

fn mine_score(q: &[String], f: &MyFood, pick: bool) -> Option<f32> {
    let w = |i: usize, t: &str| weight(&q[i], i + 1 == q.len(), t);
    let name = words(&f.name);
    let head = words(f.name.split(',').next().unwrap_or(""));
    let aliases = f.aliases.split(',').map(words).filter(|a| !a.is_empty());
    let best = std::iter::once(score(q, &name, &head, &w)).chain(aliases.map(|a| score(q, &a, &a, &w))).flatten().max_by(f32::total_cmp);
    // the estimator tries My Foods before its own picks, so a My Food keeps its place above the pick
    best.map(|s| s + MY_FOOD_BONUS + if pick { ESTIMATOR_PICK } else { 0.0 })
}

fn online_score(q: &[String], f: &OnlineFood) -> Option<f32> {
    let w = |i: usize, t: &str| weight(&q[i], i + 1 == q.len(), t);
    let mut toks = words(&f.name);
    let head = words(f.name.split(',').next().unwrap_or(""));
    toks.extend(words(&f.brands));
    score(q, &toks, &head, &w)
}

/// Find foods for `q` across the bundled foods, `mine` and the cached `online` products: one list, best first,
/// at most [`MAX_RESULTS`] rows. A blank query lists the My Foods by name and nothing else.
pub fn search(q: &str, mine: &[MyFood], online: &[OnlineFood]) -> Vec<FoodRow> {
    let qt = words(q);
    if qt.is_empty() {
        let mut m: Vec<&MyFood> = mine.iter().collect();
        m.sort_by_key(|f| f.name.to_lowercase());
        return m.into_iter().take(MAX_RESULTS).map(my_row).collect();
    }
    let foods = nutrition::db_foods();
    let idx = index();
    // vocabulary words each query word could mean, with their weights
    let maps: Vec<HashMap<&str, f32>> = qt
        .iter()
        .enumerate()
        .map(|(i, t)| idx.vocab.iter().filter_map(|(v, _)| weight(t, i + 1 == qt.len(), v).map(|w| (v.as_str(), w))).collect())
        .collect();
    let mut cands: HashSet<u32> = HashSet::new();
    for (v, post) in &idx.vocab {
        if maps.iter().any(|m| m.contains_key(v.as_str())) {
            cands.extend(post);
        }
    }
    let w = |i: usize, t: &str| maps[i].get(t).copied();
    let pick = nutrition::lookup(q);
    // (score, comma segments, source rank, position, item); sorted best first
    let mut hits: Vec<(f32, usize, u8, usize, Item)> = vec![];
    for &i in &cands {
        let f = &foods[i as usize];
        if let Some(s) = score(&qt, &f.tokens, &f.head, &w) {
            let s = if pick == Some(f.name) { s + ESTIMATOR_PICK } else { s };
            let rank = match f.source {
                'F' => 1,
                'S' => 2,
                'C' => 3,
                _ => 4,
            };
            hits.push((s, f.name.split(',').count(), rank, i as usize, Item::Db(i as usize)));
        }
    }
    for (i, f) in mine.iter().enumerate() {
        if let Some(s) = mine_score(&qt, f, pick.is_some()) {
            hits.push((s, f.name.split(',').count(), 0, i, Item::Mine(i)));
        }
    }
    for (i, f) in online.iter().enumerate() {
        if let Some(s) = online_score(&qt, f) {
            hits.push((s, f.name.split(',').count(), 5, i, Item::Online(i)));
        }
    }
    hits.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)).then(a.3.cmp(&b.3)));
    hits.truncate(MAX_RESULTS);
    hits.into_iter()
        .map(|h| match h.4 {
            Item::Db(i) => db_row(&foods[i]),
            Item::Mine(i) => my_row(&mine[i]),
            Item::Online(i) => online_row(&online[i]),
        })
        .collect()
}

fn row(key: String, name: &str, brand: &str, tag: &'static str, n: &Nutrients, basis: String) -> FoodRow {
    let n = display(n);
    FoodRow { key, name: name.to_string(), brand: brand.to_string(), tag, kcal: n.calories, protein: n.protein_g, carbs: n.carbs_g, fat: n.fat_g, basis }
}

fn db_row(f: &DbFood) -> FoodRow {
    let tag = if f.source == 'C' { "Canada" } else { "USDA" };
    row(format!("db:{}", f.id), f.name, "", tag, &f.nutrients(), "per 100 g".into())
}

fn my_row(f: &MyFood) -> FoodRow {
    let serving = if f.serving.trim().is_empty() { "serving" } else { f.serving.trim() };
    let basis = if f.serving_g > 0.0 { format!("per {} ({} g)", serving, num1(f.serving_g)) } else { format!("per {}", serving) };
    row(format!("my:{}", f.id), &f.name, "", "My Food", &f.per_serving, basis)
}

fn online_row(f: &OnlineFood) -> FoodRow {
    row(format!("off:{}", f.code), &f.name, &f.brands, "Open Food Facts", &f.per100, "per 100 g".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn plain_chicken_breast(n: &str) -> bool {
        let n = n.to_lowercase();
        n.contains("chicken") && n.contains("breast") && !["breaded", "tenders", "roll", "nugget", "patty", "fried", "sandwich"].iter().any(|w| n.contains(w))
    }

    /// (query, does this food name satisfy the query?). Names are matched by rule so the test survives table updates.
    fn golden() -> Vec<(&'static str, fn(&str) -> bool)> {
        let oats: fn(&str) -> bool = |n| n.starts_with("Oats") || n.starts_with("Cereals, oats") || n.starts_with("Oatmeal");
        let yogurt: fn(&str) -> bool = |n| n.contains("Yogurt, Greek");
        vec![
            ("egg", |n| n.starts_with("Egg, whole")),
            ("banana", |n| n.starts_with("Bananas, raw")),
            ("chicken breast", plain_chicken_breast),
            ("chiken brest", plain_chicken_breast),
            ("rice", |n| n.starts_with("Rice, white")),
            ("oats", oats),
            ("oatmeel", oats),
            ("whole milk", |n| n.contains("Milk, whole")),
            ("peanut buter", |n| n.starts_with("Peanut butter")),
            ("tofu", |n| n.starts_with("Tofu")),
            ("greek yogurt", yogurt),
            ("grek yoghurt", yogurt),
            ("olive oil", |n| n.to_lowercase().contains("olive") && n.starts_with("Oil")),
            ("lentils", |n| n.starts_with("Lentils")),
            ("cheddar", |n| n.to_lowercase().contains("cheddar")),
            ("brocoli", |n| n.starts_with("Broccoli")),
        ]
    }

    fn my(id: u64, name: &str) -> MyFood {
        MyFood { id, name: name.into(), serving: "1 scoop".into(), serving_g: 31.0, per_serving: Nutrients { calories: Some(120.0), ..Default::default() }, ..Default::default() }
    }

    #[test]
    fn search_golden_queries() {
        for (q, ok) in golden() {
            let rows = search(q, &[], &[]);
            assert!(rows.iter().take(5).any(|r| ok(&r.name)), "{q:?}: no expected food in the top 5: {:?}", rows.iter().take(8).map(|r| &r.name).collect::<Vec<_>>());
        }
    }

    #[test]
    fn typo_reaches_clean_query_food() {
        let g = golden();
        let pred = |q: &str| g.iter().find(|x| x.0 == q).unwrap().1;
        for (typo, clean) in [("chiken brest", "chicken breast"), ("grek yoghurt", "greek yogurt"), ("peanut buter", "peanut butter"), ("brocoli", "broccoli"), ("oatmeel", "oatmeal")] {
            let ok = pred(typo);
            let hit = search(typo, &[], &[]).into_iter().take(5).find(|r| ok(&r.name)).unwrap_or_else(|| panic!("{typo:?}: nothing expected in the top 5"));
            let clean_keys: Vec<String> = search(clean, &[], &[]).into_iter().take(10).map(|r| r.key).collect();
            assert!(clean_keys.contains(&hit.key), "{typo:?} found {:?}, which {clean:?} does not list in its top 10", hit.name);
        }
    }

    #[test]
    fn my_foods_win_ties_and_empty_query_lists_them() {
        let mine = vec![my(2, "chicken breast"), my(1, "Apple pie")];
        let rows = search("chicken breast", &mine, &[]);
        assert_eq!(rows[0].key, "my:2");
        assert_eq!(rows[0].tag, "My Food");
        let all = search("  ", &mine, &[]);
        assert_eq!(all.iter().map(|r| r.key.as_str()).collect::<Vec<_>>(), ["my:1", "my:2"]);
        assert!(search("", &[], &[]).is_empty());
    }

    #[test]
    fn results_are_capped_at_50() {
        assert_eq!(search("chicken", &[], &[]).len(), MAX_RESULTS);
    }

    #[test]
    fn cached_online_foods_are_found() {
        let o = OnlineFood { code: "0123".into(), name: "Greek Yogurt".into(), brands: "Fage".into(), per100: Nutrients { calories: Some(59.0), ..Default::default() }, ..Default::default() };
        let rows = search("greek yogurt", &[], &[o]);
        let r = rows.iter().find(|r| r.key == "off:0123").expect("cached product not found");
        assert_eq!((r.tag, r.brand.as_str(), r.kcal), ("Open Food Facts", "Fage", Some(59.0)));
    }

    #[test]
    fn rows_carry_tags_basis_and_unknowns() {
        let foods = nutrition::db_foods();
        let first = |c: char| db_row(foods.iter().find(|f| f.source == c).unwrap());
        assert_eq!((first('F').tag, first('S').tag, first('N').tag, first('C').tag), ("USDA", "USDA", "USDA", "Canada"));
        assert_eq!(first('S').basis, "per 100 g");
        // a food that does not report one of the four row values shows None there, not 0
        let gap = foods.iter().find(|f| f.known & 0b1111 != 0b1111).expect("a food missing a macro");
        let r = db_row(gap);
        let shown = [r.kcal, r.protein, r.fat, r.carbs];
        let missing = (0..4).find(|i| gap.known >> i & 1 == 0).unwrap();
        assert_eq!(shown[missing], None);
        assert_eq!(my_row(&my(1, "Whey")).basis, "per 1 scoop (31 g)");
        let mut m = my(1, "Whey");
        m.serving_g = 0.0;
        assert_eq!(my_row(&m).basis, "per 1 scoop");
        assert_eq!(search("whey", &[my(1, "Whey")], &[])[0].protein, None);
    }

    #[test]
    fn display_rounds_for_the_window() {
        let n = Nutrients { calories: Some(164.6), protein_g: Some(31.04), fat_g: Some(3.57), sodium_mg: Some(437.6), ..Default::default() };
        let d = display(&n);
        assert_eq!((d.calories, d.protein_g, d.fat_g, d.sodium_mg, d.sugar_g), (Some(165.0), Some(31.0), Some(3.6), Some(438.0), None));
    }

    #[test]
    fn search_is_fast() {
        warm();
        let mut times: Vec<u128> = vec![];
        for (q, _) in golden() {
            let t = Instant::now();
            let n = search(q, &[], &[]).len();
            times.push(t.elapsed().as_micros());
            println!("{q:>16}: {:>6} us, {n} rows", times.last().unwrap());
        }
        times.sort();
        let median_ms = times[times.len() / 2] as f64 / 1000.0;
        println!("median {median_ms:.2} ms");
        let limit = if cfg!(debug_assertions) { 150.0 } else { 50.0 };
        assert!(median_ms < limit, "median {median_ms} ms is over {limit} ms");
    }
}
