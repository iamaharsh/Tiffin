//! Grocery lists from recipes and the meal plan: amounts combined, grouped by store section,
//! and anything already in stock in the pantry left out.

use crate::ingredients::{self, convert, format_qty, measurement_kind, parse_ingredient, roll_up};
use crate::model::{GroceryItem, Library, Recipe};

#[derive(Clone, Debug, Default)]
pub struct BuildReport {
    pub items: Vec<GroceryItem>,
    pub in_pantry: Vec<String>,
    pub recipes: usize,
}

struct Acc {
    key: String,
    name: String,
    note: String,
    qty: Option<f64>,
    /// How far the upper end of a range ("2-3") is above `qty`; 0 for a single amount.
    spread: f64,
    unit: Option<String>,
    extra: Vec<String>,
    recipes: Vec<String>,
    /// The line that started this item, kept on show if it had no amount and a later one does.
    first: String,
}

fn pantry_has(lib: &Library, name: &str, today: i32) -> Option<String> {
    lib.pantry
        .iter()
        .filter(|p| p.in_stock && p.expires.map(|e| e >= today).unwrap_or(true))
        .find(|p| ingredients::pantry_covers(&p.name, name))
        .map(|p| p.name.clone())
}

pub fn build(lib: &Library, recipes: &[&Recipe], skip_pantry: bool, today: i32) -> BuildReport {
    // The same recipe listed more than once (e.g. planned on several days) counts as cooking it
    // that many times.
    let mut counted: Vec<(&Recipe, u32)> = vec![];
    for r in recipes {
        match counted.iter_mut().find(|(c, _)| std::ptr::eq(*c, *r) || (c.id != 0 && c.id == r.id)) {
            Some((_, n)) => *n += 1,
            None => counted.push((r, 1)),
        }
    }
    build_times(lib, &counted, skip_pantry, today)
}

/// Like [`build`], but each recipe comes with how many times it will be cooked; every amount in
/// it is multiplied by that count ("2 eggs" cooked 5 times → 10 eggs).
pub fn build_times(lib: &Library, recipes: &[(&Recipe, u32)], skip_pantry: bool, today: i32) -> BuildReport {
    let mut accs: Vec<Acc> = vec![];
    let mut rep = BuildReport { recipes: recipes.len(), ..Default::default() };
    for &(r, times) in recipes {
        let times = times.max(1) as f64;
        for line in r.ingredient_lines() {
            let mut p = parse_ingredient(line).by_the_pack();
            p.quantity = p.quantity.map(|q| q * times);
            p.quantity_max = p.quantity_max.map(|q| q * times);
            if p.is_heading || p.name.trim().is_empty() {
                continue;
            }
            let lc = line.to_lowercase();
            if lc.contains("to taste") && p.quantity.is_none() {
                // "salt and pepper to taste": assume a staple
                if skip_pantry {
                    continue;
                }
            }
            if skip_pantry {
                if let Some(pn) = pantry_has(lib, &p.name, today) {
                    if !rep.in_pantry.contains(&pn) {
                        rep.in_pantry.push(pn);
                    }
                    continue;
                }
            }
            // never below 0: the parser can read an "upper end" under the lower one ("13 -3")
            let spread = p.quantity_max.zip(p.quantity).map_or(0.0, |(max, min)| (max - min).max(0.0));
            let key = ingredients::match_key(&p.name);
            let kind = p.unit.as_deref().and_then(measurement_kind);
            let acc = accs.iter_mut().find(|a| {
                a.key == key
                    && match (&a.unit, &p.unit) {
                        (None, None) => true,
                        (Some(x), Some(y)) => x == y || (measurement_kind(x).is_some() && measurement_kind(x) == kind),
                        _ => false,
                    }
            });
            match acc {
                Some(a) => {
                    match (a.qty, p.quantity, &a.unit, &p.unit) {
                        (Some(q0), Some(q1), Some(u0), Some(u1)) => {
                            let add = if u0 == u1 { Some(q1) } else { convert(q1, u1, u0) };
                            match add {
                                Some(v) => {
                                    a.spread += if u0 == u1 { spread } else { convert(spread, u1, u0).unwrap_or(0.0) };
                                    a.qty = Some(q0 + v);
                                }
                                None => a.extra.push(p.qty_text() + " " + &p.unit_text()),
                            }
                        }
                        (Some(q0), Some(q1), None, None) => {
                            a.qty = Some(q0 + q1);
                            a.spread += spread;
                        }
                        // no amount so far ("eggs"): count from this line, and keep the first one on show
                        (None, Some(_), _, _) => {
                            a.qty = p.quantity;
                            a.spread = spread;
                            a.unit = p.unit.clone();
                            if !a.extra.contains(&a.first) {
                                a.extra.push(a.first.clone());
                            }
                        }
                        _ => {
                            let t = line.to_string();
                            if !a.extra.contains(&t) {
                                a.extra.push(t);
                            }
                        }
                    }
                    if !a.recipes.contains(&r.name) {
                        a.recipes.push(r.name.clone());
                    }
                }
                None => accs.push(Acc {
                    key,
                    name: p.name.clone(),
                    note: p.prep.clone(),
                    qty: p.quantity,
                    spread,
                    unit: p.unit.clone(),
                    extra: vec![],
                    recipes: vec![r.name.clone()],
                    first: line.to_string(),
                }),
            }
        }
    }
    for a in accs {
        let mut qty = amount_text(a.qty, a.spread, a.unit.as_ref());
        if !a.extra.is_empty() {
            if !qty.is_empty() {
                qty.push_str(" + ");
            }
            qty.push_str(&a.extra.join(" + "));
        }
        rep.items.push(GroceryItem {
            id: 0,
            aisle: ingredients::aisle_for(&a.name).to_string(),
            name: a.name,
            note: a.note,
            quantity: qty,
            recipe: a.recipes.join(", "),
            purchased: false,
            ..Default::default()
        });
    }
    rep.items.sort_by(|x, y| x.aisle.cmp(&y.aisle).then(x.name.cmp(&y.name)));
    rep
}

/// "1.5 cup" → "1 ½ cups"; measured amounts roll up to a bigger unit when they get large. A range ("2-3")
/// has `spread` above 0, and both ends are written in the unit the lower one rolls up to.
fn amount_text(qty: Option<f64>, spread: f64, unit: Option<&String>) -> String {
    match (qty, unit) {
        (Some(q), Some(u)) => {
            let (low, to) = if measurement_kind(u).is_some() { roll_up(q, u.clone()) } else { (q, u.clone()) };
            let number = |n: f64| crate::ingredients::format_amount(n, Some(&to));
            // ends that round to the same figure are written once
            let high = (spread > 0.0).then(|| number(convert(q + spread, u, &to).unwrap_or(q + spread))).filter(|high| *high != number(low));
            let unit = if low > 1.0 || high.is_some() { ingredients::plural_of(&to) } else { to.clone() };
            match high {
                Some(high) => format!("{}-{high} {unit}", number(low)),
                None => format!("{} {unit}", number(low)),
            }
        }
        (Some(q), None) if spread > 0.0 && format_qty(q + spread) != format_qty(q) => format!("{}-{}", format_qty(q), format_qty(q + spread)),
        (Some(q), None) => format_qty(q),
        _ => String::new(),
    }
}

/// A plain amount on a list ("2 cups", "3"), or None for anything fancier ("1-2", "a + b").
fn plain_amount(text: &str) -> Option<(f64, Option<String>)> {
    let t = text.trim();
    if t.is_empty() || t.contains('+') {
        return None;
    }
    let p = parse_ingredient(&format!("{t} x")).by_the_pack();
    match (p.quantity, p.quantity_max) {
        (Some(q), None) if p.name == "x" => Some((q, p.unit)),
        _ => None,
    }
}

/// Put an item on a list. If the same thing is already there and not bought yet, the amounts
/// are added together (or joined with "+" when they can't be) instead of listing it twice.
/// Returns true when it was combined with an existing item.
pub fn add_to_list(items: &mut Vec<GroceryItem>, new: GroceryItem) -> bool {
    let key = ingredients::match_key(&new.name);
    let Some(old) = items.iter_mut().find(|i| !i.purchased && ingredients::match_key(&i.name) == key) else {
        items.push(new);
        return false;
    };
    let summed = match (plain_amount(&old.quantity), plain_amount(&new.quantity)) {
        (Some((q0, u0)), Some((q1, u1))) => match (&u0, &u1) {
            (None, None) => Some(amount_text(Some(q0 + q1), 0.0, None)),
            (Some(a), Some(b)) => (if a == b { Some(q1) } else { convert(q1, b, a) }).map(|v| amount_text(Some(q0 + v), 0.0, Some(a))),
            _ => None,
        },
        _ => None,
    };
    old.quantity = match summed {
        Some(t) => t,
        None if new.quantity.trim().is_empty() => old.quantity.clone(),
        None if old.quantity.trim().is_empty() => new.quantity.clone(),
        None => format!("{} + {}", old.quantity.trim(), new.quantity.trim()),
    };
    for r in item_recipes(&new.recipe).map(str::to_string).collect::<Vec<_>>() {
        if !item_recipes(&old.recipe).any(|x| x == r) {
            old.recipe = if old.recipe.trim().is_empty() { r } else { format!("{}, {}", old.recipe, r) };
        }
    }
    if old.note.trim().is_empty() {
        old.note = new.note;
    }
    true
}

/// Step an amount like "2 cups" or "1-2 cloves" by ±1 (stepping down stops at 0;
/// both ends of a range move). No number → "1" when stepping up.
pub fn step_quantity(text: &str, delta: f64) -> String {
    // a joined amount ("1 × 15 oz + 1 × 28 oz") steps its first part and keeps the others
    if let Some((first, others)) = text.split_once(" + ") {
        return format!("{} + {}", step_quantity(first, delta), others);
    }
    let p = parse_ingredient(&format!("{} x", text.trim())).by_the_pack();
    match p.quantity {
        None => if delta > 0.0 { format!("1 {}", text.trim()).trim().to_string() } else { text.to_string() },
        Some(q) => {
            let q2 = (q + delta).max(0.0);
            let mut s = format_qty(q2);
            // a range stepped down to nothing is one zero, not "0-0"
            if let Some(m) = p.quantity_max.map(|m| (m + delta).max(0.0)).filter(|m| *m > 0.0) {
                s = format!("{s}-{}", format_qty(m));
            }
            let unit_part = match &p.unit {
                Some(u) => {
                    let plural = q2 != 1.0 || p.quantity_max.is_some();
                    if plural { ingredients::plural_of(u) } else { u.clone() }
                }
                None => {
                    // keep whatever followed the number, as written; the number can be several words ("1 1/2", "2 to 3")
                    let words: Vec<&str> = text.split_whitespace().collect();
                    // counted in lower case: "THREE" read on its own looks like a section heading, not a number
                    let lower = text.to_lowercase();
                    let number = ingredients::quantity_words(&lower.split_whitespace().collect::<Vec<_>>(), &p);
                    words[number..].join(" ")
                }
            };
            if unit_part.is_empty() { s } else { format!("{} {}", s, unit_part) }
        }
    }
}

/// Recipes planned between two days (inclusive).
pub fn planned_recipes(lib: &Library, from: i32, to: i32) -> Vec<&Recipe> {
    lib.meals
        .iter()
        .filter(|m| m.day >= from && m.day <= to)
        .filter_map(|m| m.recipe_id.and_then(|id| lib.recipe(id)))
        .collect()
}

// ---------------- list helpers shared by every interface ----------------

/// The recipes an item came from (combined items list several, comma-separated).
pub fn item_recipes(recipe: &str) -> impl Iterator<Item = &str> {
    recipe.split(", ").map(|s| s.trim()).filter(|s| !s.is_empty())
}

/// Distinct recipe names on a list, for the Filters menu, sorted.
pub fn list_recipe_names(items: &[GroceryItem]) -> Vec<String> {
    let mut v: Vec<String> = items.iter().flat_map(|i| item_recipes(&i.recipe).map(|s| s.to_string()).collect::<Vec<_>>()).collect();
    v.sort_by_key(|s| s.to_lowercase());
    v.dedup();
    v
}

/// Does a grocery item go, for the chosen "which"?
pub fn clear_matches(which: u8, purchased: bool) -> bool {
    match which {
        1 => purchased,
        2 => !purchased,
        _ => true,
    }
}

/// Store-walk order of sections on the grocery list (unknown sections go last, alphabetically).
pub const STORE_ORDER: &[&str] = &[
    "Breads and Cereals", "Beverages", "Canned and Jar Goods", "Dairy", "Bakery", "Baking Goods", "Produce", "Meat", "Seafood",
    "Deli", "Frozen Foods", "Pasta, Rice and Beans", "Oils and Dressings", "Sauces and Condiments", "Spices and Seasonings",
    "International Cuisine", "Snacks", "Beer, Wine and Spirits", "Baby Products", "Health and Beauty", "Pet Products",
    "Cleaning Supplies", "Home and Garden", "Miscellaneous",
];

pub fn aisle_rank(a: &str) -> (usize, String) {
    (STORE_ORDER.iter().position(|x| *x == a).unwrap_or(STORE_ORDER.len()), a.to_string())
}

pub fn all_aisles() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = ingredients::AISLES.iter().map(|a| a.0).collect();
    for s in STORE_ORDER {
        if !v.contains(s) {
            v.push(s);
        }
    }
    v.sort();
    v
}

/// What an item being typed could be, best first: "2 cups mi" -> "2 cups milk". Only the name being typed is completed;
/// the words before it stay exactly as typed. Names come from the library (grocery lists and the pantry count most, then
/// My Foods and recipe ingredients), then the store sections' everyday words. What is typed exactly is never offered.
pub fn suggest(lib: &Library, text: &str, limit: usize) -> Vec<String> {
    let text = text.trim_start();
    if text.trim().chars().count() < 2 || limit == 0 {
        return vec![];
    }
    // lowercase name -> (how often it is used, the spelling first seen)
    let mut names: std::collections::HashMap<String, (usize, String)> = std::collections::HashMap::new();
    let mut add = |name: &str, weight: usize| {
        let n = name.trim();
        if n.chars().count() >= 2 {
            names.entry(n.to_lowercase()).or_insert((0, n.to_string())).0 += weight;
        }
    };
    for i in lib.grocery_lists.iter().flat_map(|l| &l.items) {
        add(&i.name, 3);
    }
    for p in &lib.pantry {
        add(&p.name, 3);
    }
    for f in &lib.my_foods {
        add(&f.name, 2);
        f.aliases.split(',').for_each(|a| add(a, 2));
    }
    // shortcut: a rough name from each recipe line (parse_ingredient takes ~1 s over 10,000 lines, too slow per keystroke);
    // cache the parsed names with the library if suggestions from recipes ever need to be exact.
    for line in lib.recipes.iter().filter(|r| !r.in_trash).flat_map(|r| r.ingredients.lines()) {
        if !line.trim_end().ends_with(':') {
            add(&rough_name(line), 1);
        }
    }
    for (_, words) in ingredients::AISLES {
        words.iter().for_each(|w| add(w, 0));
    }
    // the name being typed is the longest tail that starts a word of the text and begins (a word of) some name
    let starts = text.char_indices().filter(|&(i, c)| !c.is_whitespace() && (i == 0 || text[..i].ends_with(char::is_whitespace))).map(|(i, _)| i);
    for s in starts {
        let frag = text[s..].trim_end().to_lowercase();
        if frag.chars().count() < 2 {
            continue;
        }
        let inner = format!(" {frag}");
        let mut hits: Vec<(bool, &(usize, String))> = names
            .iter()
            .filter(|(k, _)| **k != frag && (k.starts_with(&frag) || k.contains(&inner)))
            .map(|(k, v)| (k.starts_with(&frag), v))
            .collect();
        if hits.is_empty() {
            continue;
        }
        // a name that starts with it first, then the most used, then the shortest
        hits.sort_by(|a, b| b.0.cmp(&a.0).then(b.1 .0.cmp(&a.1 .0)).then(a.1 .1.len().cmp(&b.1 .1.len())).then(a.1 .1.cmp(&b.1 .1)));
        return hits.into_iter().take(limit).map(|(_, (_, n))| format!("{}{}", &text[..s], n)).collect();
    }
    vec![]
}

/// "1 (15 oz) can kidney beans, drained" -> "kidney beans": the words after the amount, its units and sizes, up to a comma.
fn rough_name(line: &str) -> String {
    let mut text = line.split(',').next().unwrap_or("").to_lowercase();
    while let (Some(a), Some(b)) = (text.find('('), text.find(')')) {
        if b < a {
            break;
        }
        text.replace_range(a..=b, " ");
    }
    let skip = |w: &str| {
        w.chars().any(|c| c.is_ascii_digit() || "½⅓⅔¼¾⅛/".contains(c))
            || ["of", "a", "an", "about", "to", "or"].contains(&w)
            || ingredients::MEASUREMENTS.iter().any(|m| m.3.contains(&w))
            || ingredients::UNITS.iter().any(|(one, many)| *one == w || *many == w)
            || ingredients::MODIFIERS.contains(&w)
    };
    text.split_whitespace().skip_while(|w| skip(w)).collect::<Vec<_>>().join(" ")
}

/// "2 cups milk" -> (name "milk", quantity "2 cups")
pub fn split_quick_add(text: &str) -> (String, String) {
    let p = parse_ingredient(text).by_the_pack();
    if p.quantity.is_some() && !p.name.is_empty() {
        let mut q = p.qty_text();
        let u = p.unit_text();
        if !u.is_empty() {
            q = format!("{} {}", q, u);
        }
        (p.name, q)
    } else {
        (text.trim().to_string(), String::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::PantryItem;

    #[test]
    fn a_typed_item_name_is_completed_and_its_amount_kept_as_typed() {
        let mut lib = Library::default();
        lib.pantry.push(PantryItem { name: "Kalamata olives".into(), ..Default::default() });
        lib.grocery_lists.push(crate::model::GroceryList { items: vec![GroceryItem { name: "milk".into(), ..Default::default() }, GroceryItem { name: "milk".into(), ..Default::default() }], ..Default::default() });
        assert_eq!(suggest(&lib, "2 cups mi", 2)[0], "2 cups milk", "used most, and the amount stays as typed");
        assert_eq!(suggest(&lib, "½ c MI", 1), ["½ c milk"]);
        assert_eq!(suggest(&lib, "kal", 2), ["Kalamata olives", "kale"], "the pantry's name first, then everyday words");
        assert!(suggest(&lib, "olives", 2).contains(&"Kalamata olives".to_string()), "a word inside a name matches too");
        assert!(suggest(&lib, "3 kalamata ol", 2).contains(&"3 Kalamata olives".to_string()), "a two-word name being typed");
        assert!(!suggest(&lib, "milk", 5).iter().any(|s| s.eq_ignore_ascii_case("milk")), "never what is already typed");
        assert_eq!(suggest(&lib, "milk", 5).len(), suggest(&lib, "milk", 5).len().min(5));
        assert!(suggest(&lib, "m", 2).is_empty() && suggest(&lib, "2 cups ", 2).is_empty() && suggest(&lib, "zzqx", 2).is_empty());
        assert!(suggest(&lib, "2 cups mi", 2).len() <= 2);
    }

    #[test]
    fn a_recipe_line_gives_its_rough_name() {
        assert_eq!(rough_name("1 (15 oz) can kidney beans, drained"), "kidney beans");
        assert_eq!(rough_name("2 tbsp extra virgin olive oil"), "extra virgin olive oil");
        assert_eq!(rough_name("½ cup of large fresh basil leaves"), "basil leaves");
        assert_eq!(rough_name("salt"), "salt");
    }

    #[test]
    fn suggestions_are_fast_on_a_big_library() {
        let mut lib = Library::default();
        let lines = "2 cups all-purpose flour, sifted\n1 (15 oz) can kidney beans, drained\n3 cloves garlic, minced\n1/2 tsp kosher salt\n2 tbsp extra virgin olive oil\n1 lb ground beef\n1 onion, diced\n2 carrots\n1 cup milk\n4 eggs";
        for i in 0..1000 {
            lib.recipes.push(Recipe { id: i, name: format!("Recipe {i}"), ingredients: lines.into(), ..Default::default() });
        }
        let t = std::time::Instant::now();
        let n = suggest(&lib, "2 cups mi", 2).len();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        println!("suggest on 1000 recipes: {ms:.1} ms ({n})");
        let limit = if cfg!(debug_assertions) { 400.0 } else { 100.0 };
        assert!(ms < limit, "{ms} ms is over {limit} ms");
    }

    #[test]
    fn adding_to_a_list_combines_what_is_already_there() {
        let it = |name: &str, q: &str, r: &str| GroceryItem { name: name.into(), quantity: q.into(), recipe: r.into(), ..Default::default() };
        let mut l = vec![it("milk", "1 cup", "Pancakes"), it("eggs", "2", "Pancakes")];
        assert!(add_to_list(&mut l, it("milk", "1 cup", "Soup")));
        assert!(add_to_list(&mut l, it("eggs", "3", "Soup")));
        assert!(add_to_list(&mut l, it("eggs", "1-2", "Cake")));
        assert!(!add_to_list(&mut l, it("flour", "2 cups", "Cake")));
        assert_eq!(l.len(), 3);
        assert_eq!(l[0].quantity, "2 cups");
        assert_eq!(l[0].recipe, "Pancakes, Soup");
        assert_eq!(l[1].quantity, "5 + 1-2");
        // a bought item isn't topped up; the new one goes on the list by itself
        l[2].purchased = true;
        assert!(!add_to_list(&mut l, it("flour", "1 cup", "Bread")));
        assert_eq!(l.len(), 4);
    }

    #[test]
    fn pack_lines_are_listed_adjusted_and_added_by_the_pack() {
        let r = |id: u64, name: &str, ingredients: &str| Recipe { id, name: name.into(), ingredients: ingredients.into(), ..Default::default() };
        let (a, b) = (r(1, "Chili", "2 - 15-ounce cans black beans"), r(2, "Soup", "1 x 15 oz can black beans"));
        let lib = Library::default();
        assert_eq!(build(&lib, &[&a, &b], false, 0).items[0].quantity, "3 × 15 oz");
        assert_eq!(build_times(&lib, &[(&a, 2)], false, 0).items[0].quantity, "4 × 15 oz");
        // another size isn't added in
        let c = r(3, "Stew", "1 x 28 oz can black beans");
        let mut two: Vec<String> = build(&lib, &[&a, &c], false, 0).items.into_iter().map(|i| i.quantity).collect();
        two.sort();
        assert_eq!(two, ["1 × 28 oz", "2 × 15 oz"]);
        assert_eq!(split_quick_add("2 x 400g tins tomatoes"), ("tins tomatoes".into(), "2 × 400 g".into()));
        assert_eq!(step_quantity("2 × 15 oz", 1.0), "3 × 15 oz");
        assert_eq!(step_quantity("1 × 8 fl oz", -1.0), "0 × 8 fl oz");
        assert_eq!(step_quantity("0 × 15 oz", 1.0), "1 × 15 oz");
        let it = |q: &str| GroceryItem { name: "beans".into(), quantity: q.into(), ..Default::default() };
        let mut l = vec![it("2 × 14 1/2 oz")];
        add_to_list(&mut l, it("1 × 14 1/2 oz"));
        assert_eq!(l[0].quantity, "3 × 14 1/2 oz");
        add_to_list(&mut l, it("1 × 28 oz"));
        assert_eq!(l[0].quantity, "3 × 14 1/2 oz + 1 × 28 oz");
        // stepping a joined amount keeps every part
        assert_eq!(step_quantity(&l[0].quantity, 1.0), "4 × 14 1/2 oz + 1 × 28 oz");
        assert_eq!(step_quantity("400 grams + 2 × 400 g + 1 cup", -1.0), "399 grams + 2 × 400 g + 1 cup");
        assert_eq!(step_quantity("2-3 × 400 g", 1.0), "3-4 × 400 g");
    }

    #[test]
    fn a_range_keeps_both_ends_on_the_list() {
        for (lines, times, want) in [
            ("2-3 cloves garlic", 1, "2-3 cloves"),
            ("2 to 3 eggs", 3, "6-9"),
            // single amounts count for both ends
            ("2-3 eggs\n2 eggs", 1, "4-5"),
            ("1 cup milk\n2-3 cups milk", 1, "3-4 cups"),
            ("1 cup milk\n4-8 tbsp milk", 1, "1 1/4-1 1/2 cups"),
            ("500-800 g flour\n500 g flour", 1, "1-1.3 kilograms"),
            ("2-3 x 400g tins tomatoes", 2, "4-6 × 400 g"),
            ("13 -3 eggs\n2-3 eggs", 1, "15-16"),
        ] {
            let r = Recipe { name: "R".into(), ingredients: lines.into(), ..Default::default() };
            assert_eq!(build_times(&Library::default(), &[(&r, times)], false, 0).items[0].quantity, want, "{lines}");
        }
        // ends that round to the same figure are written once
        let r = Recipe { name: "R".into(), ingredients: "1 l stock\n1/2-1 tsp stock".into(), ..Default::default() };
        assert_eq!(build_times(&Library::default(), &[(&r, 1)], false, 0).items[0].quantity, "1 liters");
        let r = Recipe { name: "R".into(), ingredients: "1-1.0005 eggs".into(), ..Default::default() };
        assert_eq!(build_times(&Library::default(), &[(&r, 1)], false, 0).items[0].quantity, "1");
        // stepping a range down to nothing leaves one zero, not "0-0"
        assert_eq!(step_quantity("1/2-1 cups", -1.0), "0 cups");
        assert_eq!(step_quantity("1/2-1", -1.0), "0");
        assert_eq!(step_quantity("1/2-2 cups", -1.0), "0-1 cups");
    }

    #[test]
    fn amounts_are_summed_whichever_line_comes_first() {
        let list = |lines: &str, times: u32| {
            let r = Recipe { name: "R".into(), ingredients: lines.into(), ..Default::default() };
            build_times(&Library::default(), &[(&r, times)], false, 0).items.into_iter().map(|i| i.quantity).collect::<Vec<_>>()
        };
        assert_eq!(list("eggs\n2 eggs\n2 eggs", 3), ["12 + eggs"]);
        assert_eq!(list("2 eggs\neggs\n2 eggs", 3), ["12 + eggs"]);
        assert_eq!(list("eggs\n2-3 eggs", 2), ["4-6 + eggs"]);
        assert_eq!(list("eggs\neggs\n2 eggs", 1), ["2 + eggs"]);
        // the unit comes from the first line that has an amount
        assert_eq!(list("cups flour\n2 tbsp flour", 1), ["2 tablespoons + cups flour"]);
        // across recipes, each with its own count
        let r = |id: u64, ingredients: &str| Recipe { id, name: format!("R{id}"), ingredients: ingredients.into(), ..Default::default() };
        let (a, b) = (r(1, "eggs"), r(2, "2 eggs"));
        assert_eq!(build_times(&Library::default(), &[(&a, 5), (&b, 4)], false, 0).items[0].quantity, "8 + eggs");
    }

    #[test]
    fn step_amounts_like_the_original() {
        assert_eq!(step_quantity("2 cups", 1.0), "3 cups");
        assert_eq!(step_quantity("1 cup", -1.0), "0 cups");
        assert_eq!(step_quantity("0 cans", -1.0), "0 cans");
        assert_eq!(step_quantity("1-2 cloves", 1.0), "2-3 cloves");
        assert_eq!(step_quantity("", 1.0), "1");
        // a number written as two words is replaced whole
        for (from, delta, to) in [
            ("1 1/2", 1.0, "2 1/2"),
            ("1 ½", -1.0, "1/2"),
            ("1 1/2 large", 1.0, "2 1/2 large"),
            ("1 1/2 + 2 cups", 1.0, "2 1/2 + 2 cups"),
            ("1 1/2-2", 1.0, "2 1/2-3"),
            ("2 – 3 big", 1.0, "3-4 big"),
            ("two to three", 1.0, "3-4"),
            ("two or three", 1.0, "3-4"),
            ("2 large", 1.0, "3 large"),
            // words after a range that start like one are not part of it
            ("2 - 3 to taste", 1.0, "3-4 to taste"),
            ("2-3 to taste", 1.0, "3-4 to taste"),
            ("2 to 3 - optional", 1.0, "3-4 - optional"),
            // kept words stay as written
            ("1 1/2 baker’s eggs (1,5 dz)", 1.0, "2 1/2 baker’s eggs (1,5 dz)"),
            // a number word in capitals
            ("THREE eggs", 1.0, "4 eggs"),
            ("FOUR LARGE EGGS", 1.0, "5 LARGE EGGS"),
        ] {
            assert_eq!(step_quantity(from, delta), to, "{from}");
        }
    }

    #[test]
    fn combines_and_skips_pantry() {
        let mut lib = Library::default();
        lib.pantry.push(PantryItem { name: "eggs".into(), in_stock: true, ..Default::default() });
        let a = Recipe { name: "A".into(), ingredients: "1 cup milk\n2 eggs\n2 tbsp butter".into(), ..Default::default() };
        let b = Recipe { name: "B".into(), ingredients: "1 cup milk\n3 tbsp butter\n1 onion".into(), ..Default::default() };
        let rep = build(&lib, &[&a, &b], true, 0);
        assert_eq!(rep.in_pantry, vec!["eggs".to_string()]);
        let milk = rep.items.iter().find(|i| i.name == "milk").unwrap();
        assert_eq!(milk.quantity, "2 cups");
        assert_eq!(milk.aisle, "Dairy");
        let butter = rep.items.iter().find(|i| i.name == "butter").unwrap();
        assert_eq!(butter.quantity, "5 tablespoons");
        assert_eq!(butter.recipe, "A, B");
        assert!(rep.items.iter().any(|i| i.name == "onion" && i.aisle == "Produce"));
    }

    #[test]
    fn cooking_a_recipe_several_times_multiplies_amounts() {
        let lib = Library::default();
        let a = Recipe { id: 7, name: "A".into(), ingredients: "1 cup milk
2 eggs
salt to taste".into(), ..Default::default() };
        let rep = build_times(&lib, &[(&a, 5)], false, 0);
        assert_eq!(rep.items.iter().find(|i| i.name == "milk").unwrap().quantity, "5 cups");
        assert_eq!(rep.items.iter().find(|i| i.name == "eggs").unwrap().quantity, "10");
        // the same recipe planned on three days counts three times
        let rep = build(&lib, &[&a, &a, &a], false, 0);
        assert_eq!(rep.items.iter().find(|i| i.name == "eggs").unwrap().quantity, "6");
        assert_eq!(rep.items.iter().find(|i| i.name == "milk").unwrap().recipe, "A");
    }

    #[test]
    fn recipe_names_for_filter() {
        let items = vec![
            GroceryItem { recipe: "Pad Thai, Pho".into(), ..Default::default() },
            GroceryItem { recipe: "pho".into(), ..Default::default() },
            GroceryItem { recipe: "Apple Pie".into(), ..Default::default() },
            GroceryItem { recipe: "".into(), ..Default::default() },
        ];
        assert_eq!(list_recipe_names(&items), vec!["Apple Pie", "Pad Thai", "Pho", "pho"]);
        assert!(item_recipes("Pad Thai, Pho").any(|r| r == "Pho"));
    }

    #[test]
    fn which_items_go() {
        assert!(clear_matches(0, true) && clear_matches(0, false));
        assert!(clear_matches(1, true) && !clear_matches(1, false));
        assert!(!clear_matches(2, true) && clear_matches(2, false));
    }
}
