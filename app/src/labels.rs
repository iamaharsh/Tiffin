//! Filling in a "My Foods" entry from a product link, a barcode or a photo of the label.
//!
//!   * Barcode (or an Open Food Facts link): the free Open Food Facts product database.
//!   * Any other product link: the page's schema.org nutrition data, or failing that the
//!     nutrition panel text on the page.
//!   * Photo of the label: read with the text recognition built into Windows (works offline),
//!     then the same label-text reader.
//! Whatever is found fills the form; the person checks it against the label before saving.

use crate::foods::off::{gtin_ok, upc_e_to_a};
use crate::model::{MyFood, Nutrients};

#[derive(Clone, Debug, Default)]
pub struct LabelGuess {
    pub food: MyFood,
    /// Where the numbers came from, shown next to the form and kept with the food.
    pub source: String,
    /// Label lines that weren't found (so the person knows what to type in).
    pub missing: Vec<&'static str>,
    /// Things to check against the pack before saving: a value that looks misread, a weight that was worked out.
    pub check: Vec<&'static str>,
}

pub const LOOKS_WRONG: &str = "Some numbers look wrong for this serving: the calories don't fit the protein, carbs and fat, or a value is too high. Check them against the label.";
pub const GRAMS_FROM_ML: &str = "The label gives the serving in millilitres, so its weight is counted as 1 g per ml. Change it if the pack gives grams.";

// ---------------------------------------------------------------------------------------------
// Label text ("Serving size 1 scoop (31g) Calories 120 Total Fat 1.5g …")

/// Lower case, commas in numbers resolved ("1,5 g", "1,200 mg"), single spaces. Line breaks are kept: on a photo
/// they say which number belongs to which name.
fn norm(text: &str) -> String {
    let text = crate::ingredients::digit_commas(text).to_lowercase();
    // kJ only: in running text "1 150 kcal" may be a count and a figure
    let text = crate::ingredients::join_thousands(&text, &["kj", "kilojoule"]);
    // "4728 kJ / 1 130 kcal": after the slash or bracket it is the same energy again, so it is one number too
    let text: String = if text.contains("kj") {
        let parts = text.split_inclusive(['/', '(']).enumerate();
        parts.map(|(n, part)| if n == 0 { part.to_string() } else { crate::ingredients::join_thousands(part, &["kcal"]) }).collect()
    } else {
        text
    };
    let lines = text.split('\n').map(|line| {
        let words: Vec<&str> = line.split(|c: char| c.is_whitespace() || c == '|').filter(|w| !w.is_empty()).collect();
        // photos: text recognition reads "1g" as "lg", "0g" as "og" and a lone "0" as the letter "o" (its "g" also as "9")
        words
            .iter()
            .enumerate()
            .map(|(i, &w)| {
                if w == "o" && matches!(words.get(i + 1), None | Some(&"g") | Some(&"mg") | Some(&"9")) {
                    return "0".to_string();
                }
                let (head, unit) = if let Some(h) = w.strip_suffix("mg") { (h, "mg") } else if let Some(h) = w.strip_suffix('g') { (h, "g") } else { (w, "") };
                if !unit.is_empty() && !head.is_empty() && head.chars().all(|c| matches!(c, 'l' | 'i' | 'o' | '|')) {
                    let digits: String = head.chars().map(|c| if c == 'o' { '0' } else { '1' }).collect();
                    format!("{}{}", digits, unit)
                } else {
                    // "sucres09" is "sucres 0g": no amount starts with a 0 followed by a digit
                    let w = match w.strip_suffix("09") {
                        Some(h) if !h.ends_with(|c: char| c.is_ascii_digit() || c == '.') && !matches!(words.get(i + 1), Some(&"g") | Some(&"mg")) => format!("{}0g", h),
                        _ => w.to_string(),
                    };
                    fix_slips(&w)
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    });
    lines.filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

/// First number after position `at` (within a short distance), with the unit word that follows.
fn number_after(t: &str, at: usize, within: usize) -> Option<(f32, String)> {
    let s = &t[at..];
    let lim = s.char_indices().nth(within).map(|(i, _)| i).unwrap_or(s.len());
    let s = &s[..lim];
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let leads = c.is_ascii_digit() || (c == b'.' && i + 1 < b.len() && b[i + 1].is_ascii_digit());
        // "<1 g" counts as 0.5
        if leads {
            let start = i;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
                i += 1;
            }
            let mut v: f32 = s[start..i].trim_end_matches('.').parse().ok()?;
            if start > 0 && b[start - 1] == b'<' {
                v /= 2.0;
            }
            let rest = s[i..].trim_start();
            // "%" (also read as "0/0") counts as a unit, so a daily value is never taken as an amount.
            // The "% Daily Value" heading beside the calories isn't one.
            let after = t[at + i..].trim_start();
            let percent = match after.strip_prefix('%') {
                Some(h) => !["da", "dv", "valeur", "vq"].iter().any(|w| h.trim_start().starts_with(w)),
                None => after.starts_with("/0") || after.starts_with("0/0"),
            };
            let unit: String = if percent { "%".into() } else { rest.chars().take_while(|c| c.is_ascii_alphabetic()).collect() };
            return Some((v, unit));
        }
        i += 1;
    }
    None
}

const KNOWN_UNITS: &[&str] = &["g", "gr", "grams", "gram", "mg", "mcg", "kcal", "kj", "cal", "calories", "ml", "oz", "l"];

/// The names a label prints before its numbers, grouped by the line they share (English and French). A name of
/// three letters is a whole word; a longer one is how the word starts.
const LINE_NAMES: &[&[&str]] = &[
    &["calorie", "energy", "énergie", "\u{fffd}nergie"],
    &["fat", "lipid"],
    &["satur", "trans", "polyunsat", "polyinsat", "monounsat", "monoinsat", "omega", "oméga", "om\u{fffd}ga"],
    &["carbohydrate", "carbs", "glucides"],
    &["fibre", "fiber"],
    &["sugar", "sucres"],
    &["polyol", "polyalcool", "alcohol"],
    &["protein", "protéine", "prot\u{fffd}ine"],
    &["cholest"],
    &["sodium"],
    &["salt", "sel"],
    &["potassium", "calcium", "iron", "fer", "vitamin", "selenium", "sélénium", "magnesium", "magnésium", "zinc", "folate", "thiamin", "riboflavin", "niacin", "pantothen", "phosph", "copper", "cuivre", "manganes", "manganès"],
];

/// A page saved in an old encoding arrives with U+FFFD for its accents, so that is part of a word too.
fn in_word(c: char) -> bool {
    c.is_alphabetic() || c == '\u{fffd}'
}

fn name_group(word: &str) -> Option<usize> {
    LINE_NAMES.iter().position(|names| names.iter().any(|n| if n.len() <= 3 { word == *n } else { word.starts_with(n) }))
}

/// A word that isn't a nutrient name but becomes one by swapping one letter phone text recognition often misreads
/// ("galories", "lipldes", "giucides", "fet": "c" read as "g" at the start, "i" and "l" mixed up, "a" read as "e").
fn name_slip(word: &str) -> Option<String> {
    if word.len() < 3 || name_group(word).is_some() {
        return None;
    }
    let swapped = |i: usize, c: char| format!("{}{}{}", &word[..i], c, &word[i + 1..]);
    let first = word.starts_with('g').then(|| swapped(0, 'c'));
    let inner = word.char_indices().filter_map(|(i, c)| match c {
        'l' => Some(swapped(i, 'i')),
        'i' => Some(swapped(i, 'l')),
        'e' => Some(swapped(i, 'a')),
        _ => None,
    });
    first.into_iter().chain(inner).find(|t| name_group(t).is_some())
}

/// `name_slip` on each run of letters in a word ("fet|", "/lpldes", "sugres09").
fn fix_slips(w: &str) -> String {
    let mut out = String::with_capacity(w.len());
    let mut rest = w;
    while let Some(start) = rest.find(in_word) {
        out.push_str(&rest[..start]);
        let run = &rest[start..];
        let run = &run[..run.find(|c: char| !in_word(c)).unwrap_or(run.len())];
        out.push_str(&name_slip(run).unwrap_or_else(|| run.to_string()));
        rest = &rest[start + run.len()..];
    }
    out + rest
}

/// Where the name of a different line starts in `s`.
fn other_name(s: &str, own: Option<usize>) -> Option<usize> {
    let mut at = 0;
    for piece in s.split_inclusive(|c: char| !in_word(c)) {
        if name_group(piece.trim_end_matches(|c: char| !in_word(c))).is_some_and(|g| Some(g) != own) {
            return Some(at);
        }
        at += piece.len();
    }
    None
}

/// Brackets with no number in them ("fat (of which saturates) 6.5 g") are a note on the name, not another line.
fn without_asides(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('(') {
        let Some(close) = rest[open..].find(')').map(|c| open + c) else { break };
        let numbered = rest[open..close].contains(|c: char| c.is_ascii_digit());
        out.push_str(&rest[..if numbered { close + 1 } else { open }]);
        rest = &rest[close + 1..];
    }
    out + rest
}

/// Whether position `at` is inside such a note: a name there has no amount of its own.
fn in_aside(t: &str, at: usize) -> bool {
    let line = t[..at].rfind('\n').map_or(0, |i| i + 1);
    let Some(open) = t[line..at].rfind('(').map(|i| line + i) else { return false };
    let Some(close) = t[open..].find([')', '\n']).map(|i| open + i) else { return false };
    close > at && t.as_bytes()[close] == b')' && !t[open..close].contains(|c: char| c.is_ascii_digit())
}

/// A line that is an amount in one of `unit_ok` and no other words: more of the same units (a second column) or
/// the daily value, however it was read, may follow.
fn bare_value(line: &str, unit_ok: &[&str]) -> Option<(f32, String)> {
    if !line.starts_with(|c: char| c.is_ascii_digit() || c == '<' || c == '.') {
        return None;
    }
    let (v, unit) = number_after(line, 0, line.len())?;
    let rest = line.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '<' | '.' | ' ')).strip_prefix(unit.as_str())?;
    let only_units = rest.split(|c: char| !in_word(c)).filter(|w| !w.is_empty()).all(|w| unit_ok.contains(&w));
    (only_units && unit_ok.contains(&unit.as_str())).then_some((v, unit))
}

/// The amount printed for the name that ends at `start`: on its line before the next name, or else alone on the
/// line below. A number anywhere else belongs to something else, so the value stays unknown.
fn value_of(t: &str, start: usize, own: Option<usize>, unit_ok: &[&str]) -> Option<(f32, String)> {
    // under another name that has no number we are in a column of names: the numbers below are theirs, in order
    let above = t[..start].rsplit('\n').nth(1).unwrap_or("");
    let name_column = !above.contains(|c: char| c.is_ascii_digit()) && other_name(above, own).is_some();
    let mut lines = t[start..].split('\n');
    let mut line = lines.next()?;
    loop {
        let plain = without_asides(line);
        let cut = other_name(&plain, own);
        let part = &plain[..cut.unwrap_or(plain.len())];
        if part.contains(|c: char| c.is_ascii_digit()) {
            let (v, u) = number_after(part, 0, 28)?;
            if u == "%" {
                return None;
            }
            // a following word that isn't a unit ("calories 130 total fat") counts as no unit
            let u = if KNOWN_UNITS.contains(&u.as_str()) { u } else { String::new() };
            return (u.is_empty() || unit_ok.contains(&u.as_str())).then_some((v, u));
        }
        if cut.is_some() {
            return None;
        }
        line = lines.next()?;
        // the same name again ("carbohydrate /" then "glucides 22 g"), else the amount by itself
        let first = line.trim_start_matches(|c: char| !c.is_alphanumeric() && !matches!(c, '<' | '.' | '\u{fffd}'));
        if own.is_none() || first.split(|c: char| !in_word(c)).next().and_then(name_group) != own {
            return bare_value(line, unit_ok).filter(|_| !name_column);
        }
    }
}

/// Find a nutrient line: the first of `labels` not preceded by one of `not_after`
/// ("fat" but not "saturated fat"), then its amount and unit.
fn amount_of(t: &str, labels: &[&str], not_after: &[&str], unit_ok: &[&str]) -> Option<(f32, String)> {
    for l in labels {
        let mut from = 0;
        while let Some(pos) = t[from..].find(l) {
            let p = from + pos;
            from = p + l.len();
            let before = t[..p].trim_end();
            if not_after.iter().any(|n| before.ends_with(n)) {
                continue;
            }
            // whole word start
            if p > 0 && t.as_bytes()[p - 1].is_ascii_alphabetic() {
                continue;
            }
            // "salt" and "sel" are whole words ("selenium 29" is not salt), plural allowed
            if matches!(*l, "salt" | "sel") && t[from..].trim_start_matches('s').starts_with(char::is_alphabetic) {
                continue;
            }
            // a note in brackets, or French "sucres ajoutés" (added sugars, a line of its own)
            if in_aside(t, p) || t[from..].trim_start_matches('s').trim_start().starts_with("ajout") {
                continue;
            }
            let own = l.rsplit(' ').next().and_then(name_group);
            if let Some(found) = value_of(t, from, own, unit_ok) {
                return Some(found);
            }
        }
    }
    None
}

/// Read the numbers off nutrition-label text (US, Canadian or European style).
pub fn parse_label_text(text: &str) -> Option<LabelGuess> {
    let lined = norm(text);
    // the same text on one line, for what doesn't depend on lines (same positions)
    let t = lined.replace('\n', " ");
    let g = &["g", "gr", "grams", "gram"];
    let value = |labels: &[&str], not_after: &[&str], unit_ok: &[&str]| amount_of(&lined, labels, not_after, unit_ok).map(|(v, _)| v);
    let mut n = Nutrients::default();
    let mut missing = vec![];
    let mut found = 0;
    // a value the label didn't give stays unknown (None), never 0
    let mut take = |v: Option<f32>, slot: &mut Option<f32>, name: &'static str, missing: &mut Vec<&'static str>| match v {
        Some(x) => {
            *slot = Some(x);
            found += 1;
        }
        None => missing.push(name),
    };
    let kcal = value(&["calories", "calorie", "energy", "énergie", "kcal"], &["from fat", "from"], &["kcal", "cal", "calories", ""])
        .or_else(|| {
            // "1590 kj / 380 kcal"
            let p = t.find("kcal")?;
            let before = &t[..p];
            let num: String = before.trim_end().chars().rev().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>().chars().rev().collect();
            // "based on a 2000 kcal diet" is the footnote, not the food
            // shortcut: a real pack of exactly 2000 or 2500 kcal read this way is left blank; tell them apart by the words around it if one turns up
            num.parse().ok().filter(|v| *v != 2000.0 && *v != 2500.0)
        });
    // "energy 1590 kj" without kcal: convert
    let kcal = match kcal {
        Some(v) if t.contains(" kj") && !t.contains("kcal") && !t.contains("calories") => Some(v / 4.184),
        other => other,
    };
    // "energy 1590 kj" or "1590kj" (the unit right after the number), when no kcal figure was found: convert
    let kcal = kcal.or_else(|| value(&["energy", "énergie"], &[], &["kj"]).map(|kj| kj / 4.184));
    take(kcal, &mut n.calories, "Calories", &mut missing);
    take(value(&["total fat", "fat", "lipides", "lipids"], &["saturated", "trans", "sat.", "sat", "poly", "mono", "polyunsaturated", "monounsaturated", "from", "omega-3", "omega-6", "omega 3", "omega 6"], g), &mut n.fat_g, "Fat", &mut missing);
    take(value(&["total carbohydrate", "carbohydrate", "carbohydrates", "total carbs", "carbs", "glucides"], &[], g), &mut n.carbs_g, "Carbohydrates", &mut missing);
    take(value(&["dietary fiber", "dietary fibre", "fibre", "fiber", "fibres"], &["soluble", "insoluble"], g), &mut n.fiber_g, "Fiber", &mut missing);
    take(value(&["total sugars", "sugars", "sugar", "sucres"], &["added", "incl.", "includes", "alcohol"], g), &mut n.sugar_g, "Sugar", &mut missing);
    take(value(&["protein", "proteins", "protéines"], &[], g), &mut n.protein_g, "Protein", &mut missing);
    // "sodium 0.13 g"
    let sodium = amount_of(&lined, &["sodium"], &[], &["mg", "g"]).map(|(v, unit)| if unit == "g" { v * 1000.0 } else { v });
    let sodium = sodium.or_else(|| value(&["salt", "sel"], &[], g).map(|salt| salt * 400.0));
    take(sodium, &mut n.sodium_mg, "Sodium", &mut missing);
    // a panel that states 0 calories is real (salt, diet drinks); without its heading, all zeros is a placeholder
    let stated_zero = n.calories == Some(0.0) && ["nutrition facts", "valeur nutritive", "nutrition information", "nutritional information"].iter().any(|h| t.contains(h));
    if found < 3 || !stated_zero && n.calories.unwrap_or(0.0) <= 0.0 && n.protein_g.unwrap_or(0.0) <= 0.0 && n.carbs_g.unwrap_or(0.0) <= 0.0 {
        return None;
    }
    let (serving, serving_g, serving_ml) = serving_of(&t);
    let mut check = vec![];
    // the same rule as online products, on 100 g; without a serving weight there's nothing to scale by
    // shortcut: servings under 20 g aren't checked (a 1 g sweetener packet's rounding scales to a false alarm); a rounding-aware rule would cover them.
    if serving_g >= 20.0 && crate::foods::off::is_suspect(&n.scaled(100.0 / serving_g)) {
        check.push(LOOKS_WRONG);
    }
    if serving_ml > 0.0 {
        check.push(GRAMS_FROM_ML);
    }
    Some(LabelGuess {
        food: MyFood { serving, serving_g, serving_ml, per_serving: n, ..Default::default() },
        source: String::new(),
        missing,
        check,
    })
}

/// "serving size 1 scoop (31g)", "per 1 scoop (31 g)", "2 tbsp (32g)", "per 100 g".
fn serving_of(t: &str) -> (String, f32, f32) {
    for key in ["serving size", "portion", "per ", "pour "] {
        let mut from = 0;
        while let Some(pos) = t[from..].find(key) {
            let p = from + pos + key.len();
            from = p;
            let rest = t[p..].trim_start_matches([':', ' ']);
            let window: String = rest.chars().take(40).collect();
            // "1 scoop (31 g)"
            if let Some(open) = window.find('(') {
                let what = window[..open].trim().to_string();
                if let Some((v, u)) = number_after(&window, open, 12) {
                    match u.as_str() {
                        "g" | "gr" | "grams" => return (if what.is_empty() { format!("{} g", v) } else { what }, v, 0.0),
                        "ml" => return (if what.is_empty() { format!("{} ml", v) } else { what }, v, v),
                        _ => {}
                    }
                }
            }
            // "31 g", "100 g", "250 ml"
            if let Some((v, u)) = number_after(&window, 0, 6) {
                match u.as_str() {
                    "g" | "gr" | "grams" => return (format!("{} g", v), v, 0.0),
                    "ml" => return (format!("{} ml", v), v, v),
                    _ => {}
                }
            }
        }
    }
    ("1 serving".into(), 0.0, 0.0)
}

// ---------------------------------------------------------------------------------------------
// Links and barcodes

fn is_barcode(s: &str) -> bool {
    let d = s.trim();
    (8..=14).contains(&d.len()) && d.chars().all(|c| c.is_ascii_digit())
}

fn off_barcode_from_url(url: &str) -> Option<String> {
    if !url.contains("openfoodfacts.") {
        return None;
    }
    let after = url.split("/product/").nth(1)?;
    let code: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
    if is_barcode(&code) { Some(code) } else { None }
}

/// What a typed value in the My Food lookup box resolves to before any network call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LookupTarget {
    Barcode(String),
    Url(String),
}

pub const OFF_LABEL_FIELDS: &str = "product_name,brands,serving_size,serving_quantity,nutriments";
pub const BARCODE_NOT_FOUND: &str = "That barcode isn't in Open Food Facts. Try a photo of the label.";
pub const NO_NUTRITION_ON_PAGE: &str = "No nutrition facts found on that page. Try a photo of the label, or the barcode number.";

/// Classify what was typed in the My Food lookup box: a barcode (or Open Food Facts product link)
/// or a validated web product link.
pub fn classify_lookup(input: &str) -> Result<LookupTarget, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("Paste a product link or type the barcode number.".into());
    }
    if let Some(code) = if is_barcode(s) { Some(s.to_string()) } else { off_barcode_from_url(s) } {
        return Ok(LookupTarget::Barcode(code));
    }
    if !(s.starts_with("http://") || s.starts_with("https://") || s.contains('.')) {
        return Err("That doesn't look like a link or a barcode (8–14 digits).".into());
    }
    let url = crate::importer::check_web_url(s)?;
    Ok(LookupTarget::Url(url))
}

/// Look up a link or a barcode number. Runs on a background thread (network). A barcode (or Open Food Facts link) needs the
/// person's contact `email`; without a valid one nothing is sent and the error is `foods::off::NEEDS_EMAIL`.
pub fn lookup(input: &str, email: &str) -> Result<LabelGuess, String> {
    match classify_lookup(input)? {
        LookupTarget::Barcode(code) => open_food_facts(&code, email),
        LookupTarget::Url(url) => {
            let html = crate::importer::fetch(&url)?;
            from_html(&html, &url).ok_or_else(|| NO_NUTRITION_ON_PAGE.to_string())
        }
    }
}

/// Parse the JSON body of an Open Food Facts v2 product lookup into a [`LabelGuess`].
pub fn parse_off_product_response(body: &str, code: &str) -> Result<LabelGuess, String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    if v.get("status").and_then(|s| s.as_i64()) == Some(0) {
        return Err(BARCODE_NOT_FOUND.into());
    }
    off_product(&v["product"], code).ok_or_else(|| "Open Food Facts has this product but no nutrition facts for it. Try a photo of the label.".into())
}

fn open_food_facts(code: &str, email: &str) -> Result<LabelGuess, String> {
    let agent_name = crate::foods::off::user_agent(email).ok_or_else(|| crate::foods::off::NEEDS_EMAIL.to_string())?;
    let url = format!("{}/{}.json?fields={}", crate::foods::off::OFF_PRODUCT_URL, code, OFF_LABEL_FIELDS);
    let agent = crate::importer::secure_agent()?.timeout(std::time::Duration::from_secs(20)).build();
    let text = agent
        .get(&url)
        // Open Food Facts asks apps to name themselves
        .set("User-Agent", &agent_name)
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(404, _) => BARCODE_NOT_FOUND.to_string(),
            other => format!("Couldn't reach Open Food Facts: {}", other),
        })?
        .into_string()
        .map_err(|e| e.to_string())?;
    parse_off_product_response(&text, code)
}

fn off_product(p: &serde_json::Value, code: &str) -> Option<LabelGuess> {
    let n = &p["nutriments"];
    let num = |k: &str| n.get(k).and_then(|x| x.as_f64().or_else(|| x.as_str().and_then(|s| s.parse().ok()))).map(|x| x as f32);
    let sq = p.get("serving_quantity").and_then(|x| x.as_f64().or_else(|| x.as_str().and_then(|s| s.parse().ok()))).map(|x| x as f32).filter(|x| *x > 0.0);
    let (serving, grams) = match sq {
        Some(g) => (p.get("serving_size").and_then(|x| x.as_str()).unwrap_or("1 serving").to_string(), g),
        None => ("100 g".to_string(), 100.0),
    };
    let k = grams / 100.0;
    let per100 = |key: &str| num(&format!("{}_100g", key));
    let kcal = per100("energy-kcal").or_else(|| per100("energy").map(|kj| kj / 4.184))?;
    let mut missing = vec![];
    let mut get = |key: &str, label: &'static str, scale: f32| match per100(key) {
        Some(v) => Some(v * k * scale),
        None => {
            missing.push(label);
            None
        }
    };
    let per_serving = Nutrients {
        calories: Some(kcal * k),
        protein_g: get("proteins", "Protein", 1.0),
        fat_g: get("fat", "Fat", 1.0),
        carbs_g: get("carbohydrates", "Carbohydrates", 1.0),
        fiber_g: get("fiber", "Fiber", 1.0),
        sugar_g: get("sugars", "Sugar", 1.0),
        sodium_mg: get("sodium", "Sodium", 1000.0),
    };
    let name = [p.get("brands").and_then(|x| x.as_str()).unwrap_or("").split(',').next().unwrap_or("").trim(), p.get("product_name").and_then(|x| x.as_str()).unwrap_or("").trim()]
        .iter()
        .filter(|s| !s.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    Some(LabelGuess {
        food: MyFood { name, serving, serving_g: grams, per_serving, barcode: if gtin_ok(code) { code.to_string() } else { String::new() }, ..Default::default() },
        source: format!("Open Food Facts, barcode {}", code),
        missing,
        check: vec![],
    })
}

/// A product page: schema.org nutrition (JSON-LD), else the nutrition panel's text.
pub fn from_html(html: &str, url: &str) -> Option<LabelGuess> {
    let doc = scraper::Html::parse_document(html);
    let title = scraper::Selector::parse("meta[property='og:title'], title").ok().and_then(|s| {
        doc.select(&s).next().map(|e| e.value().attr("content").map(|c| c.to_string()).unwrap_or_else(|| e.text().collect::<String>()))
    });
    let title = title.map(|t| crate::importer::decode_entities(t.split(" | ").next().unwrap_or(&t).split(" - ").next().unwrap_or(&t).trim()));
    let host = url.split("//").nth(1).unwrap_or(url).split('/').next().unwrap_or("").trim_start_matches("www.").to_string();

    if let Ok(sel) = scraper::Selector::parse("script[type='application/ld+json']") {
        for s in doc.select(&sel) {
            let txt: String = s.text().collect();
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                if let Some(mut g) = find_nutrition(&v) {
                    if g.food.name.is_empty() {
                        g.food.name = title.clone().unwrap_or_default();
                    }
                    g.source = format!("Product page ({})", host);
                    return Some(g);
                }
            }
        }
    }
    // the page text: keep only the part around the nutrition panel when there is one
    let body = scraper::Selector::parse("body").ok().and_then(|s| doc.select(&s).next().map(|b| b.text().collect::<Vec<_>>().join(" ")))?;
    // ASCII only, so a position in `lc` is the same position in `body`; the words looked for are all ASCII
    let lc = body.to_ascii_lowercase();
    let start =["nutrition facts", "nutrition information", "nutritional information", "valeur nutritive", "nutrition"].iter().find_map(|k| lc.find(k)).unwrap_or(0);
    let slice: String = body[start..].chars().take(1500).collect();
    // a page's line breaks are only how its source was typed
    let mut g = parse_label_text(&slice.split_whitespace().collect::<Vec<_>>().join(" "))?;
    g.food.name = title.unwrap_or_default();
    g.source = format!("Product page ({})", host);
    Some(g)
}

fn find_nutrition(v: &serde_json::Value) -> Option<LabelGuess> {
    match v {
        serde_json::Value::Array(a) => a.iter().find_map(find_nutrition),
        serde_json::Value::Object(o) => {
            if let Some(n) = o.get("nutrition").filter(|n| n.is_object()) {
                // fields come from the page: on one line, and short (a huge one would stall the reader)
                let s = |k: &str| n.get(k).map(|x| match x {
                    serde_json::Value::String(s) => s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(100).collect(),
                    other => other.to_string().chars().take(100).collect::<String>(),
                });
                let text = format!(
                    "serving size {} calories {} total fat {} carbohydrate {} fiber {} sugars {} protein {} sodium {}",
                    s("servingSize").unwrap_or_default(),
                    // one energy figure, so "1 200 calories" is 1200
                    crate::ingredients::join_thousands(&s("calories").unwrap_or_default(), &["kj", "kilojoule", "kcal", "cal"]),
                    s("fatContent").unwrap_or_default(),
                    s("carbohydrateContent").unwrap_or_default(),
                    s("fiberContent").unwrap_or_default(),
                    s("sugarContent").unwrap_or_default(),
                    s("proteinContent").unwrap_or_default(),
                    s("sodiumContent").unwrap_or_default(),
                );
                if let Some(mut g) = parse_label_text(&text) {
                    g.food.name = o.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
                    return Some(g);
                }
            }
            o.values().find_map(find_nutrition)
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------
// Photos

/// Read the text in a photo with Windows' own text recognition (offline).
pub fn read_photo(path: &std::path::Path) -> Result<String, String> {
    ocr_image(&open_upright(path)?)
}

/// The picture turned the way the camera held it: phones save the pixels sideways plus an EXIF
/// orientation tag, and text recognition reads sideways text as nonsense.
fn open_upright(path: &std::path::Path) -> Result<image::DynamicImage, String> {
    let f = std::fs::File::open(path).map_err(|e| format!("Couldn't open the picture: {}", e))?;
    open_upright_from_reader(std::io::BufReader::new(f))
}

fn open_upright_bytes(bytes: &[u8]) -> Result<image::DynamicImage, String> {
    open_upright_from_reader(std::io::Cursor::new(bytes))
}

fn open_upright_from_reader<R: std::io::BufRead + std::io::Seek>(reader: R) -> Result<image::DynamicImage, String> {
    use image::ImageDecoder;
    let bad = |e: image::ImageError| format!("Couldn't open the picture: {}", e);
    // by content, not file extension (pictures can arrive as extensionless temp files or raw uploads)
    let mut decoder = image::ImageReader::new(reader)
        .with_guessed_format()
        .map_err(|e| format!("Couldn't open the picture: {}", e))?
        .into_decoder()
        .map_err(bad)?;
    let orientation = decoder.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    // the memory cap decode() applied for us: a hostile picture can't claim gigabytes
    image::Limits::default().reserve(decoder.total_bytes()).map_err(bad)?;
    let mut img = image::DynamicImage::from_decoder(decoder).map_err(bad)?;
    img.apply_orientation(orientation);
    Ok(img)
}

#[cfg(feature = "native")]
fn ocr_image(img: &image::DynamicImage) -> Result<String, String> {
    // Windows reads pictures up to about 2600 px; phone photos are bigger, so shrink a copy.
    let small;
    let img = if img.width().max(img.height()) > 2400 { small = img.resize(2400, 2400, image::imageops::FilterType::Lanczos3); &small } else { img };
    let tmp = std::env::temp_dir().join(format!("recipebox-label-{}.png", crate::importer::unique_stamp()));
    let saved = img.save(&tmp).map_err(|e| e.to_string());
    let text = saved.and_then(|_| ocr_png(&tmp));
    let _ = std::fs::remove_file(&tmp);
    text
}

/// The browser build has no Windows text recognition (yet), so a label photo is typed in by hand.
#[cfg(not(feature = "native"))]
fn ocr_image(_img: &image::DynamicImage) -> Result<String, String> {
    Err("Reading a label photo isn't available here yet. Type the numbers from the label instead.".into())
}

/// Windows text recognition. The picture's path travels in an environment variable, so no file or
/// folder name can ever become PowerShell script text.
#[cfg(feature = "native")]
const OCR_SCRIPT: &str = r#"
$path = $env:RECIPEBOX_OCR_IMAGE
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
try {
# without this PowerShell writes the old console code page, and every accented letter is lost on the way back
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTask = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
function Await($op, $type) { $t = $asTask.MakeGenericMethod($type).Invoke($null, @($op)); $t.Wait(-1) | Out-Null; $t.Result }
[Windows.Storage.StorageFile,Windows.Storage,ContentType=WindowsRuntime] | Out-Null
[Windows.Media.Ocr.OcrEngine,Windows.Foundation,ContentType=WindowsRuntime] | Out-Null
[Windows.Graphics.Imaging.BitmapDecoder,Windows.Graphics,ContentType=WindowsRuntime] | Out-Null
$file = Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync($path)) ([Windows.Storage.StorageFile])
$stream = Await ($file.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
$decoder = Await ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($stream)) ([Windows.Graphics.Imaging.BitmapDecoder])
$bitmap = Await ($decoder.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap])
$engine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages()
$result = Await ($engine.RecognizeAsync($bitmap)) ([Windows.Media.Ocr.OcrResult])
$stream.Dispose()
foreach ($l in $result.Lines) { [Console]::Out.WriteLine($l.Text) }
} catch { [Console]::Error.WriteLine($_.Exception.GetBaseException().Message); exit 1 }
"#;

#[cfg(feature = "native")]
fn ocr_command(png: &std::path::Path) -> std::process::Command {
    use base64::Engine;
    // -EncodedCommand takes the script as base64 of UTF-16LE: no script file, no execution-policy override.
    // (The script catches its own errors: with an encoded command PowerShell would put them on stderr as CLIXML.)
    let utf16: Vec<u8> = OCR_SCRIPT.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    let encoded = base64::engine::general_purpose::STANDARD.encode(utf16);
    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded]).env("RECIPEBOX_OCR_IMAGE", png);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

#[cfg(feature = "native")]
fn ocr_png(png: &std::path::Path) -> Result<String, String> {
    let out = ocr_command(png).output().map_err(|e| format!("Couldn't start Windows text recognition: {}", e))?;
    if !out.status.success() {
        return Err(format!("Windows couldn't read the picture: {}", String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or("")));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// The four numbers the diary needs are all there and the calories fit them (4 / 4 / 9 kcal per gram, within 10% or 8 kcal).
/// Anything less and a slower reader is worth a try.
pub fn is_complete(g: &LabelGuess) -> bool {
    let n = &g.food.per_serving;
    let (Some(k), Some(p), Some(f), Some(c)) = (n.calories, n.protein_g, n.fat_g, n.carbs_g) else { return false };
    (4.0 * p + 4.0 * c + 9.0 * f - k).abs() <= (0.1 * k).max(8.0)
}

/// The careful reader's folder inside the data folder: a llama.cpp build (`llama-mtmd-cli`) next to the two PaddleOCR-VL files.
/// Nothing is bundled or downloaded; it exists only if the person put it there.
pub const READER_MODEL: &str = "PaddleOCR-VL-1.6-GGUF.gguf";
pub const READER_PROJECTOR: &str = "PaddleOCR-VL-1.6-GGUF-mmproj.gguf";
const READER_EXE: &str = if cfg!(windows) { "llama-mtmd-cli.exe" } else { "llama-mtmd-cli" };

pub fn reader_ready(dir: &std::path::Path) -> bool {
    [READER_EXE, READER_MODEL, READER_PROJECTOR].iter().all(|f| dir.join(f).is_file())
}

/// Slower second reading of a label photo by a small local vision model, run as a separate program with no network.
/// The picture is shrunk to 768 px (smaller than that loses digits, bigger only costs time).
#[cfg(feature = "native")]
pub fn from_photo_careful(path: &std::path::Path, dir: &std::path::Path) -> Result<LabelGuess, String> {
    const GIVE_UP: std::time::Duration = std::time::Duration::from_secs(120);
    if !reader_ready(dir) {
        return Err("The careful reader isn't installed.".into());
    }
    let img = open_upright(path)?;
    let img = img.resize(768, 768, image::imageops::FilterType::Lanczos3);
    let stamp = crate::importer::unique_stamp();
    let (pic, out) = (std::env::temp_dir().join(format!("recipebox-reader-{stamp}.jpg")), std::env::temp_dir().join(format!("recipebox-reader-{stamp}.txt")));
    let run = || -> Result<String, String> {
        img.to_rgb8().save(&pic).map_err(|e| e.to_string())?;
        let mut cmd = std::process::Command::new(dir.join(READER_EXE));
        cmd.current_dir(dir)
            .args(["-m", READER_MODEL, "--mmproj", READER_PROJECTOR, "--jinja", "--temp", "0", "-n", "700", "-p", "OCR:", "--image"])
            .arg(&pic)
            .stdout(std::fs::File::create(&out).map_err(|e| e.to_string())?)
            .stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd.spawn().map_err(|e| format!("Couldn't start the careful reader: {e}"))?;
        let started = std::time::Instant::now();
        loop {
            match child.try_wait().map_err(|e| e.to_string())? {
                Some(s) if s.success() => break,
                Some(_) => return Err("The careful reader stopped before it finished.".into()),
                None if started.elapsed() > GIVE_UP => {
                    let _ = child.kill();
                    return Err("The careful reader took too long.".into());
                }
                None => std::thread::sleep(std::time::Duration::from_millis(100)),
            }
        }
        std::fs::read_to_string(&out).map_err(|e| e.to_string())
    };
    let text = run();
    let _ = (std::fs::remove_file(&pic), std::fs::remove_file(&out));
    from_texts(&[text?], &path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default())
}

/// The phone and browser builds have no careful reader (yet).
#[cfg(not(feature = "native"))]
pub fn from_photo_careful(_path: &std::path::Path, _dir: &std::path::Path) -> Result<LabelGuess, String> {
    Err("The careful reader isn't available here.".into())
}

/// Photo of a nutrition label → numbers.
pub fn from_photo(path: &std::path::Path) -> Result<LabelGuess, String> {
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    from_photo_image(&open_upright(path)?, &name)
}

/// Raw picture bytes of a nutrition label → numbers (no temp file; used by the web shell).
pub fn from_photo_bytes(bytes: &[u8], name: &str) -> Result<LabelGuess, String> {
    from_photo_image(&open_upright_bytes(bytes)?, name)
}

/// Text a phone read from a label photo (each try, one per way up) → numbers. The phone's own recognizer does the
/// reading; this is the same parsing as a Windows photo.
pub fn from_texts(texts: &[String], name: &str) -> Result<LabelGuess, String> {
    let mut g = texts.iter().find_map(|t| parse_label_text(t)).ok_or_else(|| {
        "Couldn't find the nutrition numbers in that photo. Try a sharper, straight-on photo of just the Nutrition Facts panel.".to_string()
    })?;
    g.source = format!("Photo of the label ({})", name);
    Ok(g)
}

fn from_photo_image(img: &image::DynamicImage, name: &str) -> Result<LabelGuess, String> {
    let mut g = read_either_way_up(img, ocr_image)?.ok_or_else(|| {
        "Couldn't find the nutrition numbers in that photo. Try a sharper, straight-on photo of just the Nutrition Facts panel.".to_string()
    })?;
    g.source = format!("Photo of the label ({})", name);
    Ok(g)
}

/// A box photographed upside down has no orientation tag to fix it, so try it turned round once.
/// Only the first reading's failure is an error; a failed second try just means "not found".
fn read_either_way_up(img: &image::DynamicImage, ocr: impl Fn(&image::DynamicImage) -> Result<String, String>) -> Result<Option<LabelGuess>, String> {
    if let Some(g) = parse_label_text(&ocr(img)?) {
        return Ok(Some(g));
    }
    Ok(ocr(&img.rotate180()).ok().and_then(|t| parse_label_text(&t)))
}

// ---------------------------------------------------------------------------------------------
// Barcode photos

/// Photo of a barcode → the product number, or None when no barcode can be read.
/// First the barcode reader at three sizes: a code counts only when two sizes agree, because on label photos it
/// otherwise "finds" codes that aren't there. Then the digits printed under the bars, read as text, which rescue a
/// slightly blurry photo. Every code passes its check digit; UPC-E comes back as the UPC-A it stands for.
pub fn barcode_from_photo(path: &std::path::Path) -> Result<Option<String>, String> {
    let img = open_upright(path)?;
    Ok(barcode_from_image(&img))
}

/// Raw picture bytes of a barcode → the product number, or `None` when none can be read (no temp file; used by the web shell).
pub fn barcode_from_bytes(bytes: &[u8]) -> Result<Option<String>, String> {
    let img = open_upright_bytes(bytes)?;
    Ok(barcode_from_image(&img))
}

fn barcode_from_image(img: &image::DynamicImage) -> Option<String> {
    agreed(img, decode_retail).or_else(|| ocr_image(img).ok().and_then(|t| code_from_digits(&t)))
}

/// The first code read at two different sizes.
// shortcut: a picture under 1500 px is enlarged, so its sizes aren't independent readings; phone photos are bigger, revisit for webcam stills.
fn agreed(img: &image::DynamicImage, decode: impl Fn(&image::DynamicImage) -> Option<String>) -> Option<String> {
    let mut seen: Vec<String> = Vec::new();
    for size in [1500, 1000, 700] {
        if let Some(code) = decode(&img.resize(size, size, image::imageops::FilterType::Triangle)) {
            if seen.contains(&code) {
                return Some(code);
            }
            seen.push(code);
        }
    }
    None
}

/// Grocery barcodes only (EAN-13, UPC-A, EAN-8, UPC-E). Trying harder also tries the picture turned a quarter.
fn decode_retail(img: &image::DynamicImage) -> Option<String> {
    use rxing::BarcodeFormat as F;
    let formats = [F::EAN_13, F::UPC_A, F::EAN_8, F::UPC_E].into_iter().collect();
    let mut hints = rxing::DecodeHints::default().with(rxing::DecodeHintValue::TryHarder(true)).with(rxing::DecodeHintValue::PossibleFormats(formats));
    let luma = img.to_luma8();
    let (w, h) = luma.dimensions();
    let found = rxing::helpers::detect_in_luma_with_hints(luma.into_raw(), w, h, None, &mut hints).ok()?;
    let code = if *found.getBarcodeFormat() == F::UPC_E { upc_e_to_a(found.getText())? } else { found.getText().to_string() };
    gtin_ok(&code).then_some(code)
}

/// The number printed under a barcode, from text recognition: "8 / 15074 02291 / 5" (UPC-A), "4 006381 333931"
/// (EAN-13) or "1234 5670" (EAN-8): always in groups, never one long run, which is what dates and lot codes look like.
/// Other numbers on the pack can sit in between, so the lone first or last digit is looked for up to two runs away.
/// Only a single valid code counts; two is a guess.
fn code_from_digits(text: &str) -> Option<String> {
    let runs: Vec<&str> = text.split(|c: char| !c.is_ascii_digit()).filter(|r| !r.is_empty()).collect();
    let lone = |ks: &mut dyn Iterator<Item = usize>| ks.take(2).map(|k| runs[k]).find(|r| r.len() == 1);
    let mut found: Vec<String> = Vec::new();
    for (i, run) in runs.iter().enumerate() {
        let Some(next) = runs.get(i + 1).filter(|n| n.len() == run.len() && (4..=6).contains(&run.len())) else { continue };
        let mid = format!("{run}{next}");
        let (before, after) = (lone(&mut (0..i).rev()), lone(&mut (i + 2..runs.len())));
        let code = match (run.len(), before, after) {
            (4, _, _) => mid,
            (5, Some(b), Some(a)) => format!("{b}{mid}{a}"),
            (6, Some(b), _) => format!("{b}{mid}"),
            _ => continue,
        };
        if gtin_ok(&code) && !found.contains(&code) {
            found.push(code);
        }
    }
    if found.len() == 1 { found.pop() } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn us_label() {
        let t = "Nutrition Facts\n30 servings per container\nServing size 1 scoop (31g)\nAmount per serving\nCalories 120\n% Daily Value*\nTotal Fat 1.5g 2%\nSaturated Fat 1g 5%\nTrans Fat 0g\nCholesterol 35mg 12%\nSodium 130mg 6%\nTotal Carbohydrate 3g 1%\nDietary Fiber 0g 0%\nTotal Sugars 1g\nIncludes 0g Added Sugars 0%\nProtein 24g";
        let g = parse_label_text(t).unwrap();
        let n = &g.food.per_serving;
        assert_eq!((n.calories, n.fat_g, n.carbs_g, n.fiber_g, n.sugar_g, n.protein_g, n.sodium_mg), (Some(120.0), Some(1.5), Some(3.0), Some(0.0), Some(1.0), Some(24.0), Some(130.0)));
        assert_eq!(g.food.serving, "1 scoop");
        assert_eq!(g.food.serving_g, 31.0);
        assert!(g.missing.is_empty());
    }

    #[test]
    fn phone_text_tries_each_reading_and_names_the_photo() {
        let good = "Nutrition Facts\nServing size 1 bar (40g)\nCalories 150\nTotal Fat 5g\nTotal Carbohydrate 20g\nProtein 6g\nSodium 90mg".to_string();
        let g = from_texts(&["xqz upside down".to_string(), good], "bar.jpg").unwrap();
        assert_eq!(g.food.per_serving.calories, Some(150.0));
        assert_eq!(g.source, "Photo of the label (bar.jpg)");
        assert!(from_texts(&["nothing here".to_string()], "x").unwrap_err().starts_with("Couldn't find the nutrition numbers"));
    }

    #[test]
    fn a_value_the_label_lacks_stays_unknown() {
        let g = parse_label_text("Nutrition Facts\nServing size 1 bar (40g)\nCalories 150\nTotal Fat 5g\nTotal Carbohydrate 20g\nProtein 6g\nSodium 90mg").unwrap();
        assert_eq!((g.food.per_serving.sugar_g, g.food.per_serving.fiber_g), (None, None));
        assert!(g.missing.contains(&"Sugar"));
        assert_eq!(g.food.per_serving.sodium_mg, Some(90.0));
    }

    #[test]
    fn text_read_from_a_photo() {
        // as Windows text recognition returned it for a test picture
        let t = "Nutrition Facts
28 servings per container
Serving size 1 scoop (32g)
Calories 130
Total Fat 2g
Saturated Fat lg
Trans Fat Og
5%
Cholesterol 40mg 13%
Sodium 150mg 7%
Total Carbohydrate 4g 1%
Dietary Fiber lg 4%
Total Sugars 2g
Protein 25g";
        let g = parse_label_text(t).unwrap();
        let n = &g.food.per_serving;
        assert_eq!((n.calories, n.fat_g, n.carbs_g, n.fiber_g, n.sugar_g, n.protein_g, n.sodium_mg), (Some(130.0), Some(2.0), Some(4.0), Some(1.0), Some(2.0), Some(25.0), Some(150.0)));
        assert_eq!(g.food.serving_g, 32.0);
        assert!(g.missing.is_empty());
    }

    #[test]
    fn text_read_by_the_phone() {
        // as ML Kit returned it on a phone for real packs: "c" read as "g", "i" and "l" swapped, "a" as "e", "g" as "9"
        let ghee = "|Nutrition Facts\nlaleur nutritive\nPer 2 tsp (10 g)\npar 2 tsp (10 o)\nGalories 90\nFet| Lipldes 10 9\nSaturated / saturés 6 9\nTrans I trans O O\nGaraohydrate Glucides 0 g\nFlbre / Fbres O g\n% Daily Value*\n% valeur quotidienne\nSugarsI SuGres09\nProteinI Protbines O 9\nGholesaro I Gholestérol 25 mg\nSodur0 mg";
        let n = parse_label_text(ghee).unwrap().food.per_serving;
        assert_eq!((n.calories, n.fat_g, n.carbs_g, n.fiber_g, n.sugar_g, n.protein_g, n.sodium_mg), (Some(90.0), Some(10.0), Some(0.0), Some(0.0), Some(0.0), Some(0.0), None));
        let seeds = "Nutrition Facts\nValeur nutritive\nPer 3 tbsp (30 o)\nCalories 180\nFet /Lpldes 15 g\nProteln /Protéines 10 g\nSetureted /saturés 1.5 9\n+ Trans /trans Og\nMonounsaturated / monolnsaturés 2 9\nurbohydrate / Glucldes 2 g\nFlbre / Fibres 1 g\nSugars/Sucres 1 g\nSodium 0 mg";
        let n = parse_label_text(seeds).unwrap().food.per_serving;
        assert_eq!((n.calories, n.fat_g, n.carbs_g, n.fiber_g, n.sugar_g, n.protein_g, n.sodium_mg), (Some(180.0), Some(15.0), Some(2.0), Some(1.0), Some(1.0), Some(10.0), Some(0.0)));
        let curry = "Nutrition Facs\nValeur nutritive\nFat/ Ligides 1.5g\nCarbahyrate Giucides 3\nFibre Fores 2g\nSugars Sucres\nPer 1 tsp (5g) /\nCalories 20";
        assert_eq!(parse_label_text(curry).unwrap().food.per_serving.carbs_g, Some(3.0));
        // a swap only counts when it makes a nutrient name: other words are left as read
        assert_eq!(norm("Galories Fet Lipldes Giucides gel feet pie"), "calories fat lipides glucides gel feet pie");
    }

    #[test]
    fn canadian_bilingual_label() {
        let t = "Nutrition Facts Valeur nutritive Per 1/2 cup (85 g) pour 1/2 tasse (85 g) Calories 150 % Daily Value* Fat / Lipides 2 g 3 % Carbohydrate / Glucides 6 g Fibre / Fibres 1 g 4 % Sugars / Sucres 1 g Protein / Protéines 26 g Cholesterol / Cholestérol 0 mg Sodium 370 mg 16 %";
        let g = parse_label_text(t).unwrap();
        let n = &g.food.per_serving;
        assert_eq!((n.calories, n.fat_g, n.carbs_g, n.fiber_g, n.protein_g, n.sodium_mg), (Some(150.0), Some(2.0), Some(6.0), Some(1.0), Some(26.0), Some(370.0)));
        assert_eq!(g.food.serving_g, 85.0);
        assert_eq!(g.food.serving, "1/2 cup");
    }

    #[test]
    fn european_per_100g_label() {
        let t = "Nutrition per 100g: Energy 1590kJ / 380kcal, Fat 6,5g of which saturates 1,2g, Carbohydrate 60g of which sugars 1,1g, Fibre 10g, Protein 13g, Salt 0,02g";
        let g = parse_label_text(t).unwrap();
        let n = &g.food.per_serving;
        assert_eq!((n.calories, n.fat_g, n.sugar_g), (Some(380.0), Some(6.5), Some(1.1)));
        assert!((n.sodium_mg.unwrap() - 8.0).abs() < 0.01);
        assert_eq!(g.food.serving_g, 100.0);
    }

    #[test]
    fn thousands_commas_on_a_label_are_not_decimals() {
        let t = "Nutrition Facts Serving size 1 tray (400g) Calories 1,200 Total Fat 12,5g Total Carbohydrate 90g Protein 40g Sodium 1,590mg";
        let n = parse_label_text(t).unwrap().food.per_serving;
        assert_eq!((n.calories, n.fat_g, n.sodium_mg), (Some(1200.0), Some(12.5), Some(1590.0)));
        // salt in place of sodium, three decimals after a lone zero: 0.125 g salt is 50 mg sodium
        let n = parse_label_text("Per 100g Calories 380 Fat 6,5g Carbohydrate 60g Protein 13g Salt 0,125g").unwrap().food.per_serving;
        assert!((n.sodium_mg.unwrap() - 50.0).abs() < 0.01, "{:?}", n.sodium_mg);
    }

    #[test]
    fn energy_with_thousands_separators_in_label_text() {
        let kcal = |t: &str| parse_label_text(t).and_then(|g| g.food.per_serving.calories).map(f32::round);
        for t in ["Energy 1 130 kJ\nFat 2 g\nProtein 3 g", "Energy 1.130 kJ\nFat 2 g\nProtein 3 g", "Energy 1 130 kJ / 270 kcal\nFat 2 g\nProtein 3 g"] {
            assert_eq!(kcal(t), Some(270.0), "{t}");
        }
        // a large serving gives both figures with a space
        for t in ["Energy 4 728 kJ / 1 130 kcal\nFat 2 g\nProtein 3 g", "Energy 4 728 kJ (1 130 kcal)\nFat 2 g\nProtein 3 g"] {
            assert_eq!(kcal(t), Some(1130.0), "{t}");
        }
        assert_eq!(crate::ingredients::join_thousands("1\u{2009}130 kilojoules, 1,5 g", &["kj", "kilojoule"]), "1130 kilojoules, 1,5 g");
        // a count before a kcal figure stays two numbers
        assert_eq!(kcal("Per slice 1 150 kcal\nFat 2 g\nProtein 3 g"), Some(150.0));
        // two columns, five figures and other units are left alone
        let apart = "451 120 kJ, 1 1300 kJ, 1 130 g";
        assert_eq!(crate::ingredients::join_thousands(apart, &["kj"]), apart);
        assert_eq!(crate::ingredients::join_thousands("1\u{2007}130 kJ", &["kj"]), "1130 kJ");
        // a product page's own nutrition data
        let page = r#"<script type="application/ld+json">{"name":"Bar","nutrition":{"calories":"1 200 calories","fatContent":"2 g","proteinContent":"3 g"}}</script>"#;
        assert_eq!(from_html(page, "https://example.com/x").and_then(|g| g.food.per_serving.calories), Some(1200.0));
    }

    #[test]
    fn a_page_with_letters_that_change_length_in_lowercase_is_read() {
        // one grows when lowercased, the other shrinks
        for letter in ["\u{130}", "\u{1e9e}"] {
            let page = format!("<body>{}nutrition facts calories 100 fat 2 g protein 3 g</body>", letter.repeat(40));
            assert_eq!(from_html(&page, "https://example.com/x").and_then(|g| g.food.per_serving.calories), Some(100.0), "{letter}");
        }
    }

    #[test]
    fn energy_given_only_in_kilojoules() {
        for t in ["Per 100 g: Energy 1590kJ, Fat 6.5g, Carbohydrate 60g, Protein 13g", "Per 100 g: Energy 1590 kJ Fat 6.5 g Carbohydrate 60 g Protein 13 g"] {
            let kcal = parse_label_text(t).unwrap().food.per_serving.calories.unwrap();
            assert!((kcal - 380.0).abs() < 0.1, "{t}: {kcal}");
        }
        // the unit before the number still converts once, and kcal stays as printed
        let kcal = parse_label_text("Per 100 g Energy kJ 1590 Fat 6.5 g Carbohydrate 60 g Protein 13 g").unwrap().food.per_serving.calories.unwrap();
        assert!((kcal - 380.0).abs() < 0.1, "{kcal}");
        assert_eq!(parse_label_text("Per 100 g Energy 1590 kJ / 380 kcal Fat 6.5 g Carbohydrate 60 g Protein 13 g").unwrap().food.per_serving.calories, Some(380.0));
        // a Calories line wins over a kJ figure elsewhere
        assert_eq!(parse_label_text("Per 100 g Calories 380 Fat 6.5 g Carbohydrate 60 g Protein 13 g Energy 1590 kJ").unwrap().food.per_serving.calories, Some(380.0));
    }

    #[test]
    fn misread_or_worked_out_values_are_marked_for_checking() {
        // as Windows text recognition read the owner's three labels: nothing to flag but the soy milk's millilitres
        let soy = "Per 1 cup (250 mL)\r\npour 1 tasse (250 mL)\r\nCalories 100\r\nFat / Lipides 4 g\r\nSaturated / satur\u{e9}s 0.5 g\r\nCarbohydrate / Glucides 8 g\r\nFibre / Fibres 2 g\r\nSugars / Sucres 5 g\r\nProtein / Prot\u{e9}ines 7 g\r\nSodium 115 mg\r\n";
        let bar = "Per 1 bar (60 g)\r\npour 1 barre (60 g)\r\nCalories 240\r\nFat / Lipides 9 g\r\nSaturated / satur\u{e9}s 5 g\r\nCarbohydrate / Glucides 22 g\r\nFibre / Fibres 2 g\r\nSugars / Sucres 1 g\r\nPolyols 9 g\r\nProtein / Prot\u{e9}ines 21 g\r\nSodium 135 mg\r\n";
        let egg = "per 1/3 cup (100 g)\r\npour 1/3 tasse (100 g)\r\nCalories 45\r\nFat / Lipides 0 g\r\nCarbohydrate / Glucides 1 g\r\nFibre / Fibres 0 g\r\nSugars / Sucres 0 g\r\nProtein / Prot\u{e9}ines 10 g\r\nSodium 160 mg\r\n";
        assert_eq!(parse_label_text(soy).unwrap().check, vec![GRAMS_FROM_ML]);
        assert!(parse_label_text(bar).unwrap().check.is_empty());
        assert!(parse_label_text(egg).unwrap().check.is_empty());
        // "21 g" read as "219": far more protein than the bar weighs
        let misread = bar.replace("21 g", "219");
        assert_eq!(parse_label_text(&misread).unwrap().check, vec![LOOKS_WRONG]);
        // no serving weight: nothing to scale by, so no guess either way
        assert!(parse_label_text("Calories 240 Fat 9 g Carbohydrate 22 g Protein 219 g").unwrap().check.is_empty());
        // a tiny serving's rounding isn't a misread: a 1 g sweetener packet at 0 calories, 1 g carbs
        assert!(parse_label_text("Serving size 1 packet (1 g) Calories 0 Fat 0 g Carbohydrate 1 g Protein 0 g").unwrap().check.is_empty());
        // a millilitre serving that also looks wrong gets both, the misread first
        let both = soy.replace("Protein / Prot\u{e9}ines 7 g", "Protein / Prot\u{e9}ines 79 g");
        assert_eq!(parse_label_text(&both).unwrap().check, vec![LOOKS_WRONG, GRAMS_FROM_ML]);
    }

    #[test]
    fn a_number_from_another_line_is_never_taken() {
        // as Windows text recognition read two real labels, gum and chana masala
        let gum = "Nutrition Facts\r\nCalories 5\r\nFat / O\r\n/ Glucides 2 g\r\n/ S.aes O g\r\n/ P$akoois 2 g\r\nProtein / Proteines 0 g\r\n";
        let n = parse_label_text(gum).unwrap().food.per_serving;
        assert_eq!((n.calories, n.fat_g, n.carbs_g, n.protein_g, n.sugar_g), (Some(5.0), Some(0.0), Some(2.0), Some(0.0), None));
        let masala = "Calories 12\r\nFat I Lipides 0 g\r\nCarbohydrate I Glucides\r\nFiber / Fibers 0 g\r\nSugars / Sucres 0 g\r\nProtein I Prot\u{e9}ines 0 g\r\nCholesterol I Cholest\u{e9}ro{\r\nSodium 28 mg\r\n0%\r\n";
        let g = parse_label_text(masala).unwrap();
        assert_eq!((g.food.per_serving.carbs_g, g.food.per_serving.fiber_g, g.food.per_serving.sodium_mg), (None, Some(0.0), Some(28.0)));
        assert_eq!(g.missing, vec!["Carbohydrates"]);
        // all on one line too (a product page's data with a field left out)
        let n = parse_label_text("calories 130 total fat  carbohydrate 4 g protein 24 g sodium 380 mg").unwrap().food.per_serving;
        assert_eq!((n.fat_g, n.carbs_g), (None, Some(4.0)));
        // a missing sugar value isn't the sugar alcohols' on the line below
        for below in ["Polyols 9 g", "Sugar Alcohols 9 g"] {
            let t = format!("Calories 100\nFat 1 g\nCarbohydrate 22 g\nSugars\n{below}\nProtein 3 g");
            assert_eq!(parse_label_text(&t).unwrap().food.per_serving.sugar_g, None, "{below}");
        }
        // a daily value percentage is never the amount, and "selenium" is not salt
        let n = parse_label_text("Calories 100\nFat 1 g\nCarbohydrate / Glucides 6 %\nProtein 3 g\nSodium\nSelenium 29 \u{b5}g 53 %").unwrap().food.per_serving;
        assert_eq!((n.carbs_g, n.sodium_mg), (None, None));
    }

    /// Fat, carbs, sugar, protein and sodium inside an otherwise ordinary label.
    fn read(text: &str) -> (Option<f32>, Option<f32>, Option<f32>, Option<f32>, Option<f32>) {
        let n = parse_label_text(text).unwrap_or_else(|| panic!("refused: {text}")).food.per_serving;
        // sodium worked out from salt carries float noise
        (n.fat_g, n.carbs_g, n.sugar_g, n.protein_g, n.sodium_mg.map(f32::round))
    }

    #[test]
    fn a_later_mention_never_stands_in_for_the_real_line() {
        let kcal = |t: &str| parse_label_text(t).unwrap().food.per_serving.calories;
        assert_eq!(kcal("Nutrition Facts\nCalories\nper cup\n230\nTotal Fat 8g\nTotal Carbohydrate 37g\nProtein 3g\n*Based on a 2000 kcal diet"), None);
        assert_eq!(read("Calories 100\nTotal Fat\n8 g 10%*\nOmega-3 Fat 0.5 g\nCarbohydrate 8 g\nProtein 3 g").0, Some(8.0));
        assert_eq!(read("Calories 100\nTotal Fat\n8 g 100/0\nSatursted Fat 1 g\nCarbohydrate 8 g\nProtein 3 g").0, Some(8.0));
        assert_eq!(read("Calories 100\nFat 1 g\nCarbohydrate 22 g\nSugars / Sucres\n12 g 120/0\nSucres ajout\u{e9}s 10 g\nProtein 3 g").2, Some(12.0));
    }

    #[test]
    fn what_trails_a_value_does_not_lose_it() {
        let t = "Nutrition Facts\nCalories 100\nFat / Lipides\n2 g 30/0\nCarbohydrate / Glucides\n22 g 70/0\nProtein / Prot\u{e9}ines\n7 g\nSodium\n160 mg 70/0";
        assert_eq!(read(t), (Some(2.0), Some(22.0), None, Some(7.0), Some(160.0)));
        for tail in ["3%*", "(3%)", ".", "3", "1.5 g"] {
            assert_eq!(read(&format!("Calories 100\nFat\n2 g {tail}\nCarbohydrate 8 g\nProtein 3 g")).0, Some(2.0), "{tail}");
        }
        // a note in brackets doesn't cut the line, and a name inside one has no amount of its own
        assert_eq!(read("Energy 380kcal, Fat (of which saturates) 6.5g (1.2g), Carbohydrate (of which sugars) 60g (1.1g), Protein 13g, Salt 0.5g"), (Some(6.5), Some(60.0), None, Some(13.0), Some(200.0)));
        assert_eq!(read("Calories 100 Total Carbohydrate (incl. fibre) 20 g Protein (from calcium caseinate) 20 g Fat 1 g"), (Some(1.0), Some(20.0), None, Some(20.0), None));
        // a stacked French name with a lost or capital accent is still the same name
        for second in ["Prot\u{fffd}ines 7 g", "PROT\u{c9}INES 7 g"] {
            assert_eq!(read(&format!("Calories 100\nFat 1 g\nCarbohydrate 8 g\nProtein /\n{second}")).3, Some(7.0), "{second}");
        }
        assert_eq!(read("Calories 100\nFat 1 g\nCarbohydrate 8 g\nProtein 3 g\nSalts 1.2 g").4, Some(480.0));
    }

    #[test]
    fn percentages_salt_and_columns_are_not_taken_as_something_else() {
        let kcal = |t: &str| parse_label_text(t).unwrap().food.per_serving.calories;
        assert_eq!(kcal("Calories 5%\nFat 1 g\nCarbohydrate 8 g\nProtein 3 g"), None);
        assert_eq!(kcal("Energy 19% 380 kcal Fat 1 g Carbohydrate 8 g Protein 3 g"), Some(380.0));
        assert!(parse_label_text("Nutrition Facts\nCalories 0%\nFat 0 g\nCarbohydrate 0 g\nProtein 0 g").is_none());
        assert_eq!(read("Calories 100\nFat 1 g\nCarbohydrate / Glucides 70/0\nProtein 3 g").1, None);
        assert_eq!(read("Calories 100\nFat 1 g\nCarbohydrate 8 g\nProtein 3 g\nSodium\nSalt 1.2 g").4, Some(480.0));
        // names in one column and numbers in another: the last name doesn't get the first number
        assert_eq!(read("Calories 100\nFat 1 g\nCarbohydrate 20 g\nSugars\nProtein\nSodium\n12 g\n3 g\n160 mg"), (Some(1.0), Some(20.0), None, None, None));
    }

    #[test]
    fn page_data_fields_are_read_one_line_and_bounded() {
        let page = |n: serde_json::Value| from_html(&format!("<head><script type=\"application/ld+json\">{}</script></head>", serde_json::json!({ "nutrition": n })), "https://example.com/x").unwrap().food.per_serving;
        // a missing field stays unknown, and line breaks inside a field don't matter
        let n = page(serde_json::json!({ "calories": "\n  130", "carbohydrateContent": "4 g", "proteinContent": "24 g", "sodiumContent": "0.38\ng" }));
        assert_eq!((n.calories, n.fat_g, n.carbs_g, n.sodium_mg), (Some(130.0), None, Some(4.0), Some(380.0)));
        // a huge field is cut before reading
        let n = page(serde_json::json!({ "servingSize": "fat ".repeat(200_000), "calories": "130", "carbohydrateContent": "4 g", "proteinContent": "24 g" }));
        assert_eq!(n.protein_g, Some(24.0));
    }

    #[test]
    fn a_value_on_the_line_below_its_name_is_read() {
        let n = parse_label_text("Calories\n120\nFat / Lipides\n2 g 3 %\nCarbohydrate /\nGlucides 22 g\nProtein\n25 g\nSodium\n0.13 g").unwrap().food.per_serving;
        assert_eq!((n.calories, n.fat_g, n.carbs_g, n.protein_g, n.sodium_mg), (Some(120.0), Some(2.0), Some(22.0), Some(25.0), Some(130.0)));
        // only a line that is just the amount: not a serving line, a bare percentage or a number without its unit
        let n = parse_label_text("Calories\n1 tsp (5 g)\nFat\n3 %\nSugars\n110/0\nCarbohydrate 8 g\nFiber 2 g\nProtein\n219\nSodium 5 mg").unwrap().food.per_serving;
        assert_eq!((n.calories, n.fat_g, n.sugar_g, n.protein_g, n.carbs_g), (None, None, None, None, Some(8.0)));
    }

    #[test]
    fn a_label_that_states_zero_calories_is_read() {
        // as Windows text recognition read a real pink salt label: zeros as the letter O, one as C
        let salt = "Nutrition Facts\r\nper 1/4 tsp (l g)\r\npour 1/4 c. (1 G)\r\nCalories O\r\nFat/ O g\r\nCarbohydrate / O g\r\nProtein / C g\r\nSodium 380\r\n";
        let g = parse_label_text(salt).unwrap();
        let n = &g.food.per_serving;
        assert_eq!((n.calories, n.fat_g, n.carbs_g, n.protein_g, n.sodium_mg), (Some(0.0), Some(0.0), Some(0.0), None, Some(380.0)));
        assert_eq!(g.food.serving_g, 1.0);
        // without a panel heading, all zeros is a page's placeholder
        assert!(parse_label_text("calories 0 total fat 0 g carbohydrate 0 g protein 0 g sodium 0 mg").is_none());
    }

    #[test]
    fn a_page_table_split_over_source_lines_is_read() {
        let html = "<body><h2>Nutrition Facts</h2><table><tr><td>Calories</td>\n<td>120</td></tr><tr><td>Total Fat (g)</td>\n<td>5</td></tr><tr><td>Protein (g)</td>\n<td>24</td></tr></table></body>";
        let n = from_html(html, "https://example.com/x").unwrap().food.per_serving;
        assert_eq!((n.calories, n.fat_g, n.protein_g), (Some(120.0), Some(5.0), Some(24.0)));
    }

    #[test]
    fn product_page_json_ld() {
        let html = r#"<html><head><title>Seitan Strips | Shop</title><script type="application/ld+json">{"@type":"Product","name":"Original Seitan Strips","nutrition":{"@type":"NutritionInformation","servingSize":"3 oz (85 g)","calories":"130 calories","fatContent":"2 g","carbohydrateContent":"4 g","fiberContent":"1 g","sugarContent":"1 g","proteinContent":"24 g","sodiumContent":"380 mg"}}</script></head><body></body></html>"#;
        let g = from_html(html, "https://www.example.com/seitan").unwrap();
        assert_eq!(g.food.name, "Original Seitan Strips");
        assert_eq!(g.food.per_serving.protein_g, Some(24.0));
        assert_eq!(g.food.serving_g, 85.0);
        assert!(g.source.contains("example.com"));
    }

    #[test]
    fn open_food_facts_answer() {
        let v: serde_json::Value = serde_json::from_str(r#"{"product_name":"Vital Wheat Gluten","brands":"Bob's Red Mill","serving_size":"1/4 cup (30 g)","serving_quantity":30,"nutriments":{"energy-kcal_100g":400,"proteins_100g":76.7,"fat_100g":3.3,"carbohydrates_100g":13.3,"fiber_100g":3.3,"sugars_100g":0,"sodium_100g":0.133}}"#).unwrap();
        let g = off_product(&v, "039978003850").unwrap();
        assert_eq!(g.food.name, "Bob's Red Mill Vital Wheat Gluten");
        assert!((g.food.per_serving.calories.unwrap() - 120.0).abs() < 0.1);
        assert!((g.food.per_serving.sodium_mg.unwrap() - 39.9).abs() < 0.1);
        // the numbers belong to this barcode, so the food keeps it (a code that isn't one stays out)
        assert_eq!(g.food.barcode, "039978003850");
        assert_eq!(off_product(&v, "12345").unwrap().food.barcode, "");
        assert!(is_barcode("039978003850"));
        assert_eq!(off_barcode_from_url("https://world.openfoodfacts.org/product/3017620422003/nutella").as_deref(), Some("3017620422003"));
    }

    #[test]
    fn barcode_lookup_sends_nothing_without_an_email() {
        assert_eq!(lookup("039978003850", "").unwrap_err(), crate::foods::off::NEEDS_EMAIL);
        assert_eq!(lookup("https://world.openfoodfacts.org/product/3017620422003/nutella", "nope").unwrap_err(), crate::foods::off::NEEDS_EMAIL);
    }

    #[test]
    #[cfg(feature = "native")]
    fn ocr_path_never_enters_the_script() {
        use base64::Engine;
        let path = std::path::Path::new("C:\\Users\\a b\\it's \u{2019}x\\label.png");
        let cmd = ocr_command(path);
        let args: Vec<String> = cmd.get_args().map(|a| a.to_string_lossy().to_string()).collect();
        assert!(!args.iter().any(|a| a.contains("label.png")), "{args:?}");
        let env = cmd.get_envs().find(|(k, _)| k.to_str() == Some("RECIPEBOX_OCR_IMAGE")).and_then(|(_, v)| v).expect("env var");
        assert_eq!(std::path::Path::new(env), path);
        let at = args.iter().position(|a| a == "-EncodedCommand").expect("-EncodedCommand");
        let bytes = base64::engine::general_purpose::STANDARD.decode(&args[at + 1]).unwrap();
        let units: Vec<u16> = bytes.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        let script = String::from_utf16(&units).unwrap();
        assert_eq!(script, OCR_SCRIPT);
        assert!(script.contains("$env:RECIPEBOX_OCR_IMAGE") && !script.contains("label.png"));
        assert_eq!(args[..3], ["-NoProfile", "-NonInteractive", "-EncodedCommand"]); // no script file, no policy override
        assert_eq!(args.len(), 4);
    }

    #[test]
    fn a_phone_photo_is_turned_the_way_it_was_taken() {
        let mut jpeg = Vec::new();
        image::RgbImage::from_pixel(40, 20, image::Rgb([200, 200, 200])).write_to(&mut std::io::Cursor::new(&mut jpeg), image::ImageFormat::Jpeg).unwrap();
        // EXIF segment right after the JPEG start: big-endian TIFF, one IFD entry, Orientation (0x0112) = 6 (turn 90° clockwise)
        let exif: &[u8] = &[0xFF, 0xE1, 0x00, 0x22, b'E', b'x', b'i', b'f', 0, 0, b'M', b'M', 0, 0x2A, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0];
        jpeg.splice(2..2, exif.iter().copied());
        let path = crate::scratch_dir().join(format!("rb-orient-{}", crate::importer::unique_stamp()));
        std::fs::write(&path, &jpeg).unwrap();
        let img = open_upright(&path);
        let _ = std::fs::remove_file(&path);
        let img = img.unwrap();
        assert_eq!((img.width(), img.height()), (20, 40));
    }

    #[test]
    fn an_upside_down_label_is_read_on_the_second_try() {
        let label = "Nutrition Facts Per 1 bar (60 g) Calories 240 Fat 9 g Carbohydrate 22 g Protein 21 g";
        let img = image::DynamicImage::new_luma8(4, 2);
        let tries = std::cell::Cell::new(0);
        // the fake OCR finds nothing the right way up, the label once turned round
        let g = read_either_way_up(&img, |_| { tries.set(tries.get() + 1); Ok(if tries.get() == 1 { "SPORT".into() } else { label.into() }) });
        assert_eq!(g.unwrap().unwrap().food.per_serving.calories, Some(240.0));
        assert_eq!(tries.get(), 2);
        // a broken first reading is an error and isn't retried
        tries.set(0);
        let e = read_either_way_up(&img, |_| { tries.set(tries.get() + 1); Err("no OCR".into()) });
        assert_eq!((e.unwrap_err(), tries.get()), ("no OCR".to_string(), 1));
        // a broken second reading is just "not found"
        tries.set(0);
        let n = read_either_way_up(&img, |_| { tries.set(tries.get() + 1); if tries.get() == 1 { Ok(String::new()) } else { Err("no OCR".into()) } });
        assert!(n.unwrap().is_none());
    }

    #[test]
    fn upc_e_expands_to_upc_a() {
        assert_eq!(upc_e_to_a("04252614").as_deref(), Some("042100005264"));
        assert_eq!(upc_e_to_a("01234565").as_deref(), Some("012345000065"));
        assert_eq!(upc_e_to_a("01234531").as_deref(), Some("012300000451"));
        assert_eq!(upc_e_to_a("01234147").as_deref(), Some("012340000017"));
        assert_eq!(upc_e_to_a("21234565"), None);
    }

    #[test]
    fn a_barcode_counts_only_when_two_sizes_agree() {
        let img = image::DynamicImage::new_luma8(2000, 1000);
        let answers = |list: [Option<&'static str>; 3]| {
            let n = std::cell::Cell::new(0);
            agreed(&img, |_| { n.set(n.get() + 1); list[n.get() - 1].map(String::from) })
        };
        assert_eq!(answers([Some("A"), Some("B"), Some("C")]), None);
        assert_eq!(answers([Some("A"), None, None]), None);
        assert_eq!(answers([Some("A"), Some("B"), Some("A")]).as_deref(), Some("A"));
        assert_eq!(answers([None, Some("B"), Some("B")]).as_deref(), Some("B"));
    }

    #[test]
    fn barcode_digits_read_as_text() {
        // as Windows text recognition returned them for the owner's photos of a spray can and a tofu box
        let can = "CHAUDE DU BARBECUE. NE PAS R\u{e9}FRJG\u{e9}RER\r\n8\r\n/ ART. '392843\r\n15074 02291\r\n5\r\n";
        assert_eq!(code_from_digits(can).as_deref(), Some("815074022915"));
        let tofu = "ITM. / ART. 9877788\r\n1\r\n96633 82371 7\r\n";
        assert_eq!(code_from_digits(tofu).as_deref(), Some("196633823717"));
        assert_eq!(code_from_digits("4 006381 333931").as_deref(), Some("4006381333931"));
        assert_eq!(code_from_digits("9638 5074").as_deref(), Some("96385074"));
        // a label's numbers, a wrong check digit, and two different codes are all "not found"
        let label = "per 1/3 cup (100 g)\r\nCalories 45\r\nSodium 160 mg\r\nPotassium 125 mg\r\n70/0\r\n0 0/0\r\n3\r\ni\r\n11\r\n";
        assert_eq!(code_from_digits(label), None);
        assert_eq!(code_from_digits("1 96633 82371 8"), None);
        assert_eq!(code_from_digits("1 96633 82371 7 / 4 006381 333931"), None);
        // a date or lot code is one run, even when its check digit happens to fit
        assert_eq!(code_from_digits("Best before 20261122\r\nLOT 815074022915"), None);
    }

    #[test]
    fn a_printed_barcode_is_read_from_a_picture() {
        use rxing::Writer;
        let bars = rxing::MultiFormatWriter.encode("4006381333931", &rxing::BarcodeFormat::EAN_13, 600, 200).unwrap();
        let luma = image::DynamicImage::from(&bars).to_luma8();
        let path = crate::scratch_dir().join(format!("rb-barcode-{}.png", crate::importer::unique_stamp()));
        luma.save(&path).unwrap();
        let found = barcode_from_photo(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(found.unwrap().as_deref(), Some("4006381333931"));

        // Same picture decoded straight from bytes (web path, no temp file)
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageLuma8(luma).write_to(&mut png, image::ImageFormat::Png).unwrap();
        assert_eq!(barcode_from_bytes(&png.into_inner()).unwrap().as_deref(), Some("4006381333931"));

        // Blank image returns None; corrupt bytes return an error
        let mut blank = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(40, 20, image::Rgb([255, 255, 255])))
            .write_to(&mut blank, image::ImageFormat::Png)
            .unwrap();
        assert_eq!(barcode_from_bytes(&blank.into_inner()).unwrap(), None);
        assert!(barcode_from_bytes(b"not an image").is_err());
    }

    #[cfg(not(feature = "native"))]
    #[test]
    fn without_text_recognition_a_label_photo_asks_for_typing() {
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(40, 20, image::Rgb([255, 255, 255])))
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let bytes = png.into_inner();
        let path = crate::scratch_dir().join(format!("rb-noocr-{}.png", crate::importer::unique_stamp()));
        std::fs::write(&path, &bytes).unwrap();
        let read = read_photo(&path);
        let _ = std::fs::remove_file(&path);
        assert!(read.unwrap_err().starts_with("Reading a label photo isn't available here yet."));
        assert!(from_photo_bytes(&bytes, "label.png").unwrap_err().starts_with("Reading a label photo isn't available here yet."));
    }

    #[cfg(all(windows, feature = "native"))]
    #[test]
    fn recognised_accents_arrive_whole() {
        let png = crate::scratch_dir().join(format!("rb-accents-{}.png", crate::importer::unique_stamp()));
        // draw some French with Windows' own drawing, then read it back
        let draw = "Add-Type -AssemblyName System.Drawing; $e = [char]0xE9; $b = New-Object Drawing.Bitmap 900, 160; $g = [Drawing.Graphics]::FromImage($b); \
                    $g.Clear([Drawing.Color]::White); $g.DrawString(('Prot' + $e + 'ines satur' + $e + 's'), (New-Object Drawing.Font 'Arial', 48), [Drawing.Brushes]::Black, 20, 40); $b.Save($env:RB_PNG)";
        let made = std::process::Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-Command", draw]).env("RB_PNG", &png).status().unwrap();
        assert!(made.success());
        let read = ocr_png(&png);
        let _ = std::fs::remove_file(&png);
        let read = read.unwrap();
        // an engine without French may read a plain "e"; what must never happen is a letter lost on the way
        // (and no byte-order mark in front, which would stick to the first word)
        assert!(read.to_lowercase().contains("prot") && !read.contains('\u{fffd}') && !read.starts_with('\u{feff}'), "{read:?}");
    }

    #[cfg(all(windows, feature = "native"))]
    #[test]
    fn ocr_reads_a_picture_whose_path_has_spaces_and_quotes() {
        let dir = crate::scratch_dir().join(format!("rb ocr it's \u{2019}[x] {}", crate::importer::unique_stamp()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("label one.png");
        image::RgbImage::from_pixel(200, 100, image::Rgb([255, 255, 255])).save(&png).unwrap();
        let direct = ocr_png(&png);
        let full = read_photo(&png);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(direct.is_ok(), "{direct:?}");
        assert!(full.is_ok(), "{full:?}");
    }

    #[test]
    fn classify_lookup_splits_barcodes_off_links_and_product_urls() {
        assert!(classify_lookup("   ").unwrap_err().contains("Paste a product link"));
        assert!(classify_lookup("bananas").unwrap_err().contains("8–14 digits"));
        assert_eq!(classify_lookup("4006381333931").unwrap(), LookupTarget::Barcode("4006381333931".into()));
        assert_eq!(
            classify_lookup("https://world.openfoodfacts.org/product/4006381333931/something").unwrap(),
            LookupTarget::Barcode("4006381333931".into())
        );
        assert_eq!(
            classify_lookup("example.com/item").unwrap(),
            LookupTarget::Url("https://example.com/item".into())
        );
        assert!(classify_lookup("ftp://example.com/item").unwrap_err().starts_with(crate::importer::ONLY_WEB));
        assert!(classify_lookup("https://u:p@example.com/item").unwrap_err().starts_with(crate::importer::USER_IN_LINK));
    }

    #[test]
    fn parse_off_product_response_handles_missing_empty_and_valid() {
        assert_eq!(parse_off_product_response(r#"{"status":0}"#, "4006381333931").unwrap_err(), BARCODE_NOT_FOUND);
        assert!(parse_off_product_response(r#"{"status":1,"product":{"product_name":"Water"}}"#, "4006381333931").unwrap_err().contains("no nutrition facts"));
        let g = parse_off_product_response(
            r#"{"status":1,"product":{"brands":"Fage, Other","product_name":"Greek Yogurt","serving_size":"170g","serving_quantity":170,"nutriments":{"energy-kcal_100g":59,"proteins_100g":10}}}"#,
            "4006381333931",
        )
        .unwrap();
        assert_eq!(g.food.name, "Fage Greek Yogurt");
        assert_eq!(g.food.serving_g, 170.0);
        assert_eq!(g.food.barcode, "4006381333931");
        assert_eq!(g.source, "Open Food Facts, barcode 4006381333931");
        assert!((g.food.per_serving.calories.unwrap() - 100.3).abs() < 0.01);
        assert!((g.food.per_serving.protein_g.unwrap() - 17.0).abs() < 0.01);
    }
    fn guess(kcal: Option<f32>, p: Option<f32>, f: Option<f32>, c: Option<f32>) -> LabelGuess {
        let per_serving = Nutrients { calories: kcal, protein_g: p, fat_g: f, carbs_g: c, ..Default::default() };
        LabelGuess { food: MyFood { per_serving, ..Default::default() }, source: String::new(), missing: vec![], check: vec![] }
    }

    #[test]
    fn a_reading_is_complete_only_if_the_four_numbers_are_there_and_fit() {
        assert!(is_complete(&guess(Some(240.0), Some(3.0), Some(12.0), Some(31.0))));
        assert!(is_complete(&guess(Some(0.0), Some(0.0), Some(0.0), Some(0.0))));
        // fat missing (a real miss on a chips bag), and a protein misread as 2.0 instead of 0.2 on a 35 kcal jar
        assert!(!is_complete(&guess(Some(240.0), Some(3.0), None, Some(31.0))));
        assert!(!is_complete(&guess(Some(35.0), Some(2.0), Some(3.5), Some(1.0))));
        assert!(is_complete(&guess(Some(35.0), Some(0.2), Some(3.5), Some(1.0))));
    }

    #[test]
    fn the_careful_reader_needs_all_three_files() {
        let dir = crate::scratch_dir().join(format!("rb-reader-{}", crate::importer::unique_stamp()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!reader_ready(&dir));
        for f in [READER_EXE, READER_MODEL, READER_PROJECTOR] {
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        assert!(reader_ready(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Needs the reader files in LABEL_READER_DIR and a photo in LABEL_PHOTO; run by hand: `cargo test --features native careful -- --ignored`.
    #[cfg(feature = "native")]
    #[test]
    #[ignore]
    fn careful_reader_reads_a_real_photo() {
        let dir = std::path::PathBuf::from(std::env::var("LABEL_READER_DIR").unwrap());
        let g = from_photo_careful(std::path::Path::new(&std::env::var("LABEL_PHOTO").unwrap()), &dir).unwrap();
        println!("{:?}", g.food.per_serving);
        assert!(is_complete(&g));
    }
}
