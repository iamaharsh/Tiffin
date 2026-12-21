//! Automatic nutrition from the ingredient list.
//!
//! Food values come from the official food-composition databases, bundled so it works offline
//! (data/foods.tsv, built by tools/build_foods.py):
//!   * USDA FoodData Central — Foundation Foods, SR Legacy and FNDDS
//!   * Health Canada — Canadian Nutrient File 2026
//! FNDDS rows (mixed dishes) and foods that don't report protein, fat and carbs are used by food
//! search only; recipe lines are matched against the other foods (see `in_estimator`).
//! Each ingredient line is matched to the closest food (your own "My Foods" from package labels
//! first, then a short list of hand-checked matches for common recipe wording, then a scored
//! search of the whole database), weighed in grams using the database's own portion weights
//! (cup, tbsp, medium, slice…), and added up.

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

use crate::ingredients::{self, parse_ingredient, ParsedIngredient};
use crate::model::{now_secs, Library, MyFood, Nutrients, Recipe};

/// Bump when the database or matching changes enough that saved estimates should be redone.
/// 3: food table rebuilt from Canadian Nutrient File 2026 and Foundation Foods 2026-04.
/// 4: recipe totals keep a value an ingredient does not report unknown (02-08).
/// 5: a food in a liquid is no longer counted as the liquid; mixed numbers and two-unit amounts read right.
/// 6: sardines, peppers, clams, yeast, artichoke hearts, sea salt, smoked salmon and dried foods match the food meant, with their weights.
pub const ESTIMATOR_VERSION: u32 = 6;

#[allow(dead_code)]
pub struct DbFood {
    pub id: &'static str,
    pub source: char,
    pub name: &'static str,
    /// kcal, protein, fat, carbs, fiber, sugar, sodium per 100 g; a value the source does not report is 0.0 here
    /// and its bit is clear in `known`. Food search reads values through [`DbFood::nutrients`].
    pub per100: [f32; 7],
    /// bit i is set when column i of `per100` was a number in the table (blank means unknown)
    pub known: u8,
    /// grams per millilitre, from the database's cup/tbsp/ml portions
    pub density: Option<f32>,
    /// grams for one "medium", "large", "slice", "clove", "scoop"…
    pub counts: Vec<(&'static str, f32)>,
    /// the source's food group (the table's third column), which the plain name reads
    pub(crate) category: &'static str,
    pub(crate) tokens: Vec<String>,
    pub(crate) head: Vec<String>,
}

/// A dried food matched by hand: only its own weights count, a fresh food's are 5 to 10 times heavier. Spices keep their own rule.
fn dried_by_hand(f: &DbFood) -> bool {
    !f.name.starts_with("Spices") && ALIASES.iter().any(|(a, _, n)| a.contains("dried") && *n == f.name)
}

/// Grams for one `key` ("steak", "drumstick", "each"), from this food or, when its own entry
/// lists none (Foundation Foods rarely do), from the closest food with the same heading.
fn count_like(f: &DbFood, key: &str) -> Option<f32> {
    if let Some(g) = f.count(key) {
        return Some(g);
    }
    // its own "piece" is one of it
    if dried_by_hand(f) {
        return f.count("piece").filter(|_| key == "each");
    }
    let d = db();
    let mut best: Option<(usize, f32)> = None;
    // a hot pepper's whole size comes only from its own kind: a bell pepper's is 5 to 10 times heavier
    let own_kind = ["small", "medium", "large", "each"].contains(&key)
        && (f.name.starts_with("Peppers, ") || f.name.starts_with("Pepper, "))
        && f.tokens.get(1).is_some_and(|k| ["jalapeno", "serrano", "poblano", "ancho", "banana", "hot"].contains(&k.as_str()));
    for o in d.by_token.get(f.head.first()?)?.iter().map(|&i| &d.foods[i]) {
        if o.head != f.head || own_kind && o.tokens.get(1) != f.tokens.get(1) {
            continue;
        }
        let Some(g) = o.count(key) else { continue };
        let overlap = o.tokens.iter().filter(|t| f.tokens.contains(t)).count();
        if best.map(|b| overlap > b.0).unwrap_or(true) {
            best = Some((overlap, g));
        }
    }
    best.map(|b| b.1)
}

impl DbFood {
    pub fn source_name(&self) -> &'static str {
        match self.source {
            'F' => "USDA Foundation Foods",
            'S' => "USDA SR Legacy",
            'N' => "USDA FNDDS",
            'U' => "UK CoFID",
            'I' => "Indian Nutrient Databank",
            'Q' => "CIQUAL (France)",
            'A' => "AUSNUT (Australia)",
            _ => "Canadian Nutrient File",
        }
    }
    /// The seven values, `None` where the source does not report one (never 0 for unknown).
    pub fn nutrients(&self) -> Nutrients {
        let v = |i: usize| (self.known >> i & 1 == 1).then_some(self.per100[i]);
        Nutrients { calories: v(0), protein_g: v(1), fat_g: v(2), carbs_g: v(3), fiber_g: v(4), sugar_g: v(5), sodium_mg: v(6) }
    }
    /// A UK, Indian, French, Australian, restaurant or fast-food dish: the table holds the name the app shows, and recipe lines never match it.
    pub(crate) fn is_dish(&self) -> bool {
        matches!(self.source, 'U' | 'I' | 'Q' | 'A') || self.source == 'S' && matches!(self.category, "21" | "25")
    }
    fn count(&self, k: &str) -> Option<f32> {
        self.counts.iter().find(|(n, _)| *n == k).map(|(_, g)| *g)
    }
}

struct Db {
    foods: Vec<DbFood>,
    by_token: HashMap<String, Vec<usize>>,
}

static DB: OnceLock<Db> = OnceLock::new();
static MY_FOODS: RwLock<Vec<MyFood>> = RwLock::new(Vec::new());

fn keyw(s: &str) -> Vec<String> {
    ingredients::match_key(s).split(' ').filter(|w| !w.is_empty()).map(|w| w.to_string()).collect()
}

/// One table row: `None` for a comment, a blank line or a short row. A blank or non-numeric value
/// cell is unknown (its bit in `known` stays clear); a 0 is a real zero.
fn parse_row(line: &'static str) -> Option<DbFood> {
    if line.starts_with('#') || line.trim().is_empty() {
        return None;
    }
    let c: Vec<&'static str> = line.split('\t').collect();
    if c.len() < 11 {
        return None;
    }
    let mut per100 = [0f32; 7];
    let mut known = 0u8;
    for (i, v) in c[4..11].iter().enumerate() {
        if let Ok(x) = v.parse::<f32>() {
            per100[i] = x;
            known |= 1 << i;
        }
    }
    let mut density = None;
    let mut counts = vec![];
    if let Some(p) = c.get(11) {
        for part in p.split(';').filter(|s| !s.is_empty()) {
            if let Some((k, v)) = part.split_once('=') {
                let g: f32 = v.parse().unwrap_or(0.0);
                if g <= 0.0 {
                    continue;
                }
                if k == "ml" {
                    density = Some(g);
                } else {
                    counts.push((k, g));
                }
            }
        }
    }
    let name = c[3];
    Some(DbFood {
        id: c[0],
        source: c[1].chars().next().unwrap_or('S'),
        name,
        per100,
        known,
        density,
        counts,
        category: c[2],
        tokens: keyw(name),
        head: keyw(name.split(',').next().unwrap_or(name)),
    })
}

/// Whether recipe lines may be matched to this food. Not FNDDS, UK or restaurant dishes, and not a food missing
/// protein, fat or carbs: such a food would make every recipe using it show unknown macros, so recipe lines match
/// complete foods. Food search sees every food.
fn in_estimator(f: &DbFood) -> bool {
    f.source != 'N' && !f.is_dish() && f.known & 0b1110 == 0b1110
}

fn db() -> &'static Db {
    DB.get_or_init(|| {
        let foods: Vec<DbFood> = include_str!("../data/foods.tsv").lines().filter_map(parse_row).collect();
        let mut by_token: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, f) in foods.iter().enumerate().filter(|(_, f)| in_estimator(f)) {
            let mut seen = vec![];
            for t in &f.tokens {
                if !seen.contains(t) {
                    by_token.entry(t.clone()).or_default().push(i);
                    seen.push(t.clone());
                }
            }
        }
        Db { foods, by_token }
    })
}

/// Every bundled food, including those kept out of the recipe estimator (food search shows them all).
pub(crate) fn db_foods() -> &'static [DbFood] {
    &db().foods
}

/// Number of foods in the bundled database.
pub fn food_count() -> usize {
    db().foods.len()
}

/// Replace the foods entered from package labels (call after loading or editing the library).
pub fn set_my_foods(foods: &[MyFood]) {
    if let Ok(mut m) = MY_FOODS.write() {
        *m = foods.to_vec();
    }
}

// ---------------------------------------------------------------------------------------------
// Matching

/// Hand-checked matches for common recipe wording that a word search gets wrong
/// ("cauliflower rice" is cauliflower, "almond milk" is not almonds). `state` picks the cooked or
/// dry version when the line says so. The food name must exist in data/foods.tsv (a test checks).
const ALIASES: &[(&str, &str, &str)] = &[
    // (ingredient words, state "", "cooked", "dry", "canned" or "named", exact database name)
    // "named": the words stand together in the ingredient's name ("washed and dried" is not "dried tomatoes")
    ("cauliflower rice", "", "Cauliflower, raw"),
    ("riced cauliflower", "", "Cauliflower, raw"),
    ("almond milk", "", "Beverages, almond milk, unsweetened, shelf stable"),
    ("sweetened almond milk", "", "Beverages, almond milk, sweetened, vanilla flavor, ready-to-drink"),
    ("soy milk", "", "Soymilk, original and vanilla, unfortified"),
    ("oat milk", "", "Oat milk, unsweetened, plain, refrigerated"),
    ("coconut milk", "", "Nuts, coconut milk, canned (liquid expressed from grated meat and water)"),
    ("milk", "", "Milk, whole, 3.25% milkfat, with added vitamin D"),
    ("whole milk", "", "Milk, whole, 3.25% milkfat, with added vitamin D"),
    ("skim milk", "", "Milk, nonfat, fluid, with added vitamin A and vitamin D (fat free or skim)"),
    ("nonfat milk", "", "Milk, nonfat, fluid, with added vitamin A and vitamin D (fat free or skim)"),
    ("lactose free milk", "", "Milk, lowfat, fluid, 1% milkfat, with added vitamin A and vitamin D"),
    ("2% milk", "", "Milk, reduced fat, fluid, 2% milkfat, with added vitamin A and vitamin D"),
    ("1% milk", "", "Milk, lowfat, fluid, 1% milkfat, with added vitamin A and vitamin D"),
    ("greek yogurt", "", "Yogurt, Greek, plain, whole milk"),
    ("nonfat greek yogurt", "", "Yogurt, Greek, plain, nonfat"),
    ("non fat greek yogurt", "", "Yogurt, Greek, plain, nonfat"),
    ("plain nonfat greek yogurt", "", "Yogurt, Greek, plain, nonfat"),
    ("yogurt", "", "Yogurt, plain, whole milk"),
    ("heavy cream", "", "Cream, fluid, heavy whipping"),
    ("whipping cream", "", "Cream, fluid, heavy whipping"),
    ("sour cream", "", "Cream, sour, cultured"),
    ("cream cheese", "", "Cheese, cream"),
    ("butter", "", "Butter, salted"),
    ("unsalted butter", "", "Butter, without salt"),
    ("egg", "", "Egg, whole, raw, fresh"),
    ("large egg", "", "Egg, whole, raw, fresh"),
    ("egg yolk", "", "Egg, yolk, raw, fresh"),
    ("egg white", "", "Egg, white, raw, fresh"),
    ("liquid egg white", "", "Egg, white, raw, fresh"),
    ("parmesan", "", "Cheese, parmesan, grated"),
    ("cheddar", "", "Cheese, cheddar"),
    ("mozzarella", "", "Cheese, mozzarella, whole milk"),
    ("feta", "", "Cheese, feta"),
    ("cottage cheese", "", "Cheese, cottage, creamed, large or small curd"),
    // grains and pasta: dry unless the line says cooked
    ("rice", "", "Rice, white, long-grain, regular, raw, enriched"),
    ("rice", "cooked", "Rice, white, long-grain, regular, enriched, cooked"),
    ("white rice", "", "Rice, white, long-grain, regular, raw, enriched"),
    ("white rice", "cooked", "Rice, white, long-grain, regular, enriched, cooked"),
    ("jasmine rice", "", "Rice, white, long-grain, regular, raw, enriched"),
    ("jasmine rice", "cooked", "Rice, white, long-grain, regular, enriched, cooked"),
    ("basmati rice", "", "Rice, white, long-grain, regular, raw, enriched"),
    ("basmati rice", "cooked", "Rice, white, long-grain, regular, enriched, cooked"),
    ("brown rice", "", "Rice, brown, long-grain, raw (Includes foods for USDA's Food Distribution Program)"),
    ("brown rice", "cooked", "Rice, brown, long-grain, cooked (Includes foods for USDA's Food Distribution Program)"),
    ("black rice", "", "Rice, brown, long-grain, raw (Includes foods for USDA's Food Distribution Program)"),
    ("black rice", "cooked", "Rice, brown, long-grain, cooked (Includes foods for USDA's Food Distribution Program)"),
    ("wild rice", "", "Wild rice, raw"),
    ("wild rice", "cooked", "Wild rice, cooked"),
    ("quinoa", "", "Quinoa, uncooked"),
    ("quinoa", "cooked", "Quinoa, cooked"),
    ("bulgur", "", "Bulgur, dry"),
    ("bulgur wheat", "", "Bulgur, dry"),
    ("bulgur", "cooked", "Bulgur, cooked"),
    ("couscous", "", "Couscous, dry"),
    ("couscous", "cooked", "Couscous, cooked"),
    ("oat", "", "Cereals, oats, regular and quick, not fortified, dry"),
    ("rolled oat", "", "Cereals, oats, regular and quick, not fortified, dry"),
    ("oatmeal", "", "Cereals, oats, regular and quick, not fortified, dry"),
    ("pasta", "", "Pasta, dry, enriched"),
    ("pasta", "cooked", "Pasta, cooked, enriched, without added salt"),
    ("spaghetti", "", "Pasta, dry, enriched"),
    ("spaghetti", "cooked", "Pasta, cooked, enriched, without added salt"),
    ("penne", "", "Pasta, dry, enriched"),
    ("macaroni", "", "Pasta, dry, enriched"),
    ("rice noodle", "", "Rice noodles, dry"),
    ("rice noodle", "cooked", "Rice noodles, cooked"),
    ("flour", "", "Wheat flour, white, all-purpose, enriched, bleached"),
    ("all purpose flour", "", "Wheat flour, white, all-purpose, enriched, bleached"),
    ("whole wheat flour", "", "Flour, whole wheat, unenriched"),
    ("vital wheat gluten", "", "Vital wheat gluten"),
    ("seitan", "", "Vital wheat gluten"),
    ("bread", "", "Bread, whole-wheat, commercially prepared"),
    ("toast", "", "Bread, whole-wheat, commercially prepared"),
    ("sprouted whole grain toast", "", "Bread, whole-wheat, commercially prepared"),
    ("sprouted wheat bread", "", "Bread, whole-wheat, commercially prepared"),
    ("corn tortilla", "", "Tortillas, ready-to-bake or -fry, corn"),
    ("flour tortilla", "", "Tortillas, ready-to-bake or -fry, flour, refrigerated"),
    // legumes: dry unless cooked/canned
    ("lentil", "", "Lentils, raw"),
    ("lentil", "cooked", "Lentils, mature seeds, cooked, boiled, without salt"),
    ("red lentil", "", "Lentils, pink or red, raw"),
    ("red split lentil", "", "Lentils, pink or red, raw"),
    ("green lentil", "", "Lentils, raw"),
    ("brown lentil", "", "Lentils, raw"),
    ("chickpea", "", "Chickpeas (garbanzo beans, bengal gram), mature seeds, raw"),
    ("chickpea", "cooked", "Chickpeas (garbanzo beans, bengal gram), mature seeds, cooked, boiled, without salt"),
    ("chickpea", "canned", "Chickpeas (garbanzo beans, bengal gram), mature seeds, canned, drained, rinsed in tap water"),
    ("black bean", "", "Beans, black, mature seeds, raw"),
    ("black bean", "cooked", "Beans, black, mature seeds, cooked, boiled, without salt"),
    ("black bean", "canned", "Beans, black, mature seeds, canned, low sodium"),
    ("kidney bean", "", "Beans, kidney, all types, mature seeds, raw"),
    ("kidney bean", "cooked", "Beans, kidney, all types, mature seeds, cooked, boiled, without salt"),
    ("kidney bean", "canned", "Beans, kidney, red, mature seeds, canned, drained solids"),
    ("edamame", "", "Edamame, frozen, prepared"),
    ("shelled edamame", "", "Edamame, frozen, prepared"),
    ("tofu", "", "Tofu, raw, firm, prepared with calcium sulfate"),
    ("firm tofu", "", "Tofu, raw, firm, prepared with calcium sulfate"),
    ("extra firm tofu", "", "Tofu, raw, firm, prepared with calcium sulfate"),
    ("silken tofu", "", "Tofu, soft, prepared with calcium sulfate and magnesium chloride (nigari)"),
    ("tempeh", "", "Tempeh"),
    ("hummus", "", "Hummus, commercial"),
    ("peanut butter", "", "Peanut butter, smooth style, without salt"),
    ("powdered peanut butter", "", "Peanut flour, defatted"),
    ("peanut butter powder", "", "Peanut flour, defatted"),
    // meat and fish (raw weight)
    ("chicken breast", "", "Chicken, breast, boneless, skinless, raw"),
    ("boneless skinless chicken breast", "", "Chicken, breast, boneless, skinless, raw"),
    ("lean chicken breast", "", "Chicken, breast, boneless, skinless, raw"),
    ("chicken thigh", "", "Chicken, broilers or fryers, dark meat, thigh, meat only, raw"),
    ("whole chicken", "", "Chicken, broilers or fryers, meat and skin, raw"),
    ("chicken", "", "Chicken, broilers or fryers, meat and skin, raw"),
    ("ground turkey", "", "Turkey, ground, raw"),
    ("lean ground turkey", "", "Turkey, ground, 93% lean, 7% fat, raw"),
    ("extra lean ground turkey", "", "Turkey, ground, fat free, raw"),
    ("99% lean ground turkey", "", "Turkey, ground, fat free, raw"),
    ("fat free ground turkey", "", "Turkey, ground, fat free, raw"),
    ("ground beef", "", "Beef, ground, 80% lean meat / 20% fat, raw"),
    ("lean ground beef", "", "Beef, ground, 93% lean meat / 7% fat, raw"),
    ("ground pork", "", "Pork, fresh, ground, raw"),
    ("bacon", "", "Pork, cured, bacon, unprepared"),
    ("salmon", "", "Fish, salmon, Atlantic, farmed, raw"),
    ("shrimp", "", "Crustaceans, shrimp, raw"),
    ("prawn", "", "Crustaceans, shrimp, raw"),
    ("tuna", "canned", "Fish, tuna, light, canned in water, drained solids"),
    // vegetables and fruit
    ("broccoli", "", "Broccoli, raw"),
    ("broccoli floret", "", "Broccoli, raw"),
    ("snap pea", "", "Peas, edible-podded, raw"),
    ("sugar snap pea", "", "Peas, edible-podded, raw"),
    ("snow pea", "", "Peas, edible-podded, raw"),
    ("pea", "", "Peas, green, frozen, unprepared"),
    ("sweet potato", "", "Sweet potato, raw, unprepared (Includes foods for USDA's Food Distribution Program)"),
    ("potato", "", "Potatoes, flesh and skin, raw"),
    ("spinach", "", "Spinach, raw"),
    ("baby spinach", "", "Spinach, raw"),
    ("kale", "", "Kale, raw"),
    ("lettuce", "", "Lettuce, cos or romaine, raw"),
    ("romaine", "", "Lettuce, cos or romaine, raw"),
    ("butter lettuce", "", "Lettuce, butterhead (includes boston and bibb types), raw"),
    ("cauliflower", "", "Cauliflower, raw"),
    ("zucchini", "", "Squash, summer, zucchini, includes skin, raw"),
    ("bell pepper", "", "Peppers, sweet, red, raw"),
    ("red bell pepper", "", "Peppers, sweet, red, raw"),
    ("green bell pepper", "", "Peppers, sweet, green, raw"),
    ("roasted red pepper", "", "Peppers, sweet, red, canned, solids and liquids"),
    ("onion", "", "Onions, raw"),
    ("red onion", "", "Onions, raw"),
    ("green onion", "", "Onions, spring or scallions (includes tops and bulb), raw"),
    ("scallion", "", "Onions, spring or scallions (includes tops and bulb), raw"),
    ("garlic", "", "Garlic, raw"),
    ("garlic clove", "", "Garlic, raw"),
    ("ginger", "", "Ginger root, raw"),
    ("fresh ginger", "", "Ginger root, raw"),
    ("ginger garlic paste", "", "Garlic, raw"),
    ("carrot", "", "Carrots, raw"),
    ("tomato", "", "Tomatoes, red, ripe, raw, year round average"),
    ("cherry tomato", "", "Tomatoes, red, ripe, raw, year round average"),
    ("crushed tomato", "", "Tomatoes, crushed, canned"),
    ("diced tomato", "", "Tomatoes, red, ripe, canned, packed in tomato juice"),
    ("canned diced tomato", "", "Tomatoes, red, ripe, canned, packed in tomato juice"),
    ("tomato paste", "", "Tomato products, canned, paste, without salt added (Includes foods for USDA's Food Distribution Program)"),
    ("tomato sauce", "", "Tomato products, canned, sauce"),
    ("mushroom", "", "Mushrooms, white, raw"),
    ("cucumber", "", "Cucumber, with peel, raw"),
    ("eggplant", "", "Eggplant, raw"),
    ("avocado", "", "Avocados, raw, all commercial varieties"),
    ("cabbage", "", "Cabbage, raw"),
    ("celery", "", "Celery, raw"),
    ("corn", "", "Corn, sweet, yellow, raw"),
    ("banana", "", "Bananas, raw"),
    ("apple", "", "Apples, raw, with skin (Includes foods for USDA's Food Distribution Program)"),
    ("blueberry", "", "Blueberries, raw"),
    ("raspberry", "", "Raspberries, raw"),
    ("strawberry", "", "Strawberries, raw"),
    ("mixed berry", "", "Blueberries, raw"),
    ("berry", "", "Blueberries, raw"),
    ("lemon", "", "Lemons, raw, without peel"),
    ("lime", "", "Limes, raw"),
    ("lemon juice", "", "Lemon juice, raw"),
    ("lime juice", "", "Lime juice, raw"),
    ("lemon zest", "", "Lemon peel, raw"),
    ("orange juice", "", "Orange juice, raw"),
    // fats, nuts, seeds
    ("olive oil", "", "Oil, olive, salad or cooking"),
    ("extra virgin olive oil", "", "Oil, olive, salad or cooking"),
    ("olive oil cooking spray", "", "Oil, olive, salad or cooking"),
    ("cooking spray", "", "Oil, olive, salad or cooking"),
    ("oil", "", "Oil, canola"),
    ("vegetable oil", "", "Oil, canola"),
    ("canola oil", "", "Oil, canola"),
    ("sesame oil", "", "Oil, sesame, salad or cooking"),
    ("coconut oil", "", "Oil, coconut"),
    ("chia seed", "", "Seeds, chia seeds, dried"),
    ("hemp heart", "", "Seeds, hemp seed, hulled"),
    ("hemp seed", "", "Seeds, hemp seed, hulled"),
    ("flaxseed", "", "Seeds, flaxseed"),
    ("ground flaxseed", "", "Seeds, flaxseed"),
    ("tahini", "", "Seeds, sesame butter, tahini, from roasted and toasted kernels (most common type)"),
    ("sesame seed", "", "Seeds, sesame seeds, whole, dried"),
    ("almond", "", "Nuts, almonds"),
    ("walnut", "", "Nuts, walnuts, english"),
    ("peanut", "", "Peanuts, all types, raw"),
    // sweeteners, baking, pantry
    ("sugar", "", "Sugars, granulated"),
    ("brown sugar", "", "Sugars, brown"),
    ("honey", "", "Honey"),
    ("maple syrup", "", "Syrups, maple"),
    ("vanilla", "", "Vanilla extract"),
    ("vanilla extract", "", "Vanilla extract"),
    ("cocoa powder", "", "Cocoa, dry powder, unsweetened"),
    ("baking powder", "", "Leavening agents, baking powder, double-acting, sodium aluminum sulfate"),
    ("baking soda", "", "Leavening agents, baking soda"),
    ("cornstarch", "", "Cornstarch"),
    ("salt", "", "Salt, table"),
    ("sea salt", "", "Salt, table"),
    ("kosher salt", "", "Salt, table"),
    ("pepper", "", "Spices, pepper, black"),
    ("black pepper", "", "Spices, pepper, black"),
    ("nutritional yeast", "", "Leavening agents, yeast, baker's, active dry"),
    ("soy sauce", "", "Soy sauce made from soy and wheat (shoyu)"),
    ("low sodium soy sauce", "", "Soy sauce made from soy and wheat (shoyu), low sodium"),
    ("tamari", "", "Soy sauce made from soy (tamari)"),
    ("rice vinegar", "", "Vinegar, distilled"),
    ("vinegar", "", "Vinegar, distilled"),
    ("balsamic vinegar", "", "Vinegar, balsamic"),
    ("apple cider vinegar", "", "Vinegar, cider"),
    ("fish sauce", "", "Sauce, fish, ready-to-serve"),
    ("broth", "", "Soup, chicken broth, ready-to-serve"),
    ("chicken broth", "", "Soup, chicken broth, ready-to-serve"),
    ("vegetable broth", "", "Soup, vegetable broth, ready to serve"),
    ("water", "", "Beverages, water, tap, drinking"),
    ("protein powder", "", "Beverages, Protein powder whey based"),
    ("whey protein", "", "Beverages, Protein powder whey based"),
    ("vanilla protein powder", "", "Beverages, Protein powder whey based"),
    ("dijon mustard", "", "Mustard, prepared, yellow"),
    ("mustard", "", "Mustard, prepared, yellow"),
    ("mayonnaise", "", "Salad dressing, mayonnaise, regular"),
    ("salsa", "", "Sauce, salsa, ready-to-serve"),
    ("sriracha", "", "Sauce, hot chile, sriracha"),
    ("hot sauce", "", "Sauce, ready-to-serve, pepper or hot"),
    ("gochujang", "", "Sauce, hoisin, ready-to-serve"),
    ("harissa", "", "Sauce, hot chile, sriracha"),
    ("harissa paste", "", "Sauce, hot chile, sriracha"),
    ("curry paste", "", "Sauce, hot chile, sriracha"),
    ("miso", "", "Miso"),
    // spices
    ("cinnamon", "", "Spices, cinnamon, ground"),
    ("cardamom", "", "Spices, cardamom"),
    ("clove", "", "Spices, cloves, ground"),
    ("ground clove", "", "Spices, cloves, ground"),
    ("nutmeg", "", "Spices, nutmeg, ground"),
    ("cumin", "", "Spices, cumin seed"),
    ("turmeric", "", "Spices, turmeric, ground"),
    ("paprika", "", "Spices, paprika"),
    ("smoked paprika", "", "Spices, paprika"),
    ("chili powder", "", "Spices, chili powder"),
    ("chili flake", "", "Spices, pepper, red or cayenne"),
    ("red pepper flake", "", "Spices, pepper, red or cayenne"),
    ("cayenne", "", "Spices, pepper, red or cayenne"),
    ("curry powder", "", "Spices, curry powder"),
    ("garam masala", "", "Spices, curry powder"),
    ("coriander", "", "Spices, coriander seed"),
    ("oregano", "", "Spices, oregano, dried"),
    ("dried oregano", "", "Spices, oregano, dried"),
    ("thyme", "", "Thyme, fresh"),
    ("dried thyme", "", "Spices, thyme, dried"),
    ("basil", "", "Basil, fresh"),
    ("parsley", "", "Parsley, fresh"),
    ("cilantro", "", "Coriander (cilantro) leaves, raw"),
    ("mint", "", "Spearmint, fresh"),
    ("rosemary", "", "Rosemary, fresh"),
    ("garlic powder", "", "Spices, garlic powder"),
    ("onion powder", "", "Spices, onion powder"),
    ("ground ginger", "", "Spices, ginger, ground"),
    ("bay leaf", "", "Spices, bay leaf"),
    ("star anise", "", "Spices, anise seed"),
    ("cinnamon stick", "", "Spices, cinnamon, ground"),
    ("baguette", "", "Bread, french or vienna (includes sourdough)"),
    ("french bread", "", "Bread, french or vienna (includes sourdough)"),
    ("sourdough", "", "Bread, french or vienna (includes sourdough)"),
    ("pie crust", "", "Pie crust, refrigerated, regular, unbaked"),
    ("pizza dough", "", "Bread, white, commercially prepared (includes soft bread crumbs)"),
    ("vinaigrette", "", "Salad dressing, italian dressing, commercial, regular"),
    ("italian dressing", "", "Salad dressing, italian dressing, commercial, regular"),
    ("mirin", "", "Alcoholic beverage, rice (sake)"),
    ("sake", "", "Alcoholic beverage, rice (sake)"),
    ("dashi", "", "Soup, stock, fish, home-prepared"),
    ("chili bean paste", "", "Miso"),
    ("doubanjiang", "", "Miso"),
    // the search takes these for fish oil, a fritter, a yeast spread, hearts of palm and raw salmon
    ("sardine", "", "Fish, sardine, Atlantic, canned in oil, drained solids with bone"),
    ("clam", "", "Mollusks, clam, mixed species, raw"),
    ("clam", "cooked", "Mollusks, clam, mixed species, cooked, moist heat"),
    ("clam", "canned", "Mollusks, clam, mixed species, canned, drained solids"),
    ("yeast", "", "Leavening agents, yeast, baker's, active dry"),
    ("fresh yeast", "named", "Leavening agents, yeast, baker's, compressed"),
    ("cake yeast", "named", "Leavening agents, yeast, baker's, compressed"),
    ("compressed yeast", "named", "Leavening agents, yeast, baker's, compressed"),
    ("artichoke heart", "", "Artichoke, canned"),
    ("marinated artichoke heart", "named", "Artichoke, marinated"),
    ("smoked salmon", "named", "Fish, salmon, chinook, smoked"),
    // dried: the search drops the word and takes the fresh food, at about a tenth of the calories
    ("dried apricot", "named", "Apricots, dried, sulfured, uncooked"),
    ("dried apple", "named", "Apples, dried, sulfured, uncooked"),
    ("dried fig", "named", "Figs, dried, uncooked"),
    ("dried cranberry", "named", "Cranberries, dried, sweetened (Includes foods for USDA's Food Distribution Program)"),
    ("dried cherry", "named", "Cherries, tart, dried, sweetened"),
    ("dried mango", "named", "Mango, dried, sweetened"),
    ("dried mushroom", "named", "Mushrooms, shiitake, dried"),
    ("dried wild mushroom", "named", "Mushrooms, shiitake, dried"),
    ("dried porcini", "named", "Mushrooms, shiitake, dried"),
    ("dried porcini mushroom", "named", "Mushrooms, shiitake, dried"),
    ("dried shiitake", "named", "Mushrooms, shiitake, dried"),
    ("dried shiitake mushroom", "named", "Mushrooms, shiitake, dried"),
    ("dried tomato", "named", "Tomatoes, sun-dried"),
    ("sundried tomato", "named", "Tomatoes, sun-dried"),
];

/// Weight of one whole item when the databases list none (g).
const WHOLE_ITEM: &[(&str, f32)] = &[
    ("baguette", 250.0),
    ("pizza dough", 450.0),
    ("loaf", 450.0),
];

/// Hand-checked matches that are only the closest thing the databases have; the recipe page
/// names them so the real product can be added to My Foods.
const STAND_INS: &[&str] = &[
    "black rice", "gochujang", "harissa", "harissa paste", "curry paste", "mirin", "chili bean paste",
    "doubanjiang", "protein powder", "whey protein", "vanilla protein powder", "seitan", "nutritional yeast",
    "pizza dough", "ginger garlic paste", "garam masala", "sprouted whole grain toast", "sprouted wheat bread",
    "mixed berry", "rice vinegar", "star anise", "lactose free milk", "powdered peanut butter",
    "peanut butter powder", "cooking spray", "olive oil cooking spray",
];

/// If this line was matched through a stand-in, the ingredient's name ("gochujang").
fn stand_in_for(line: &str, food_name: &str) -> Option<&'static str> {
    let lk = keyw(line);
    STAND_INS
        .iter()
        .filter(|s| ingredients::match_key(s).split(' ').all(|w| lk.iter().any(|x| x == w)))
        .filter(|s| ALIASES.iter().any(|(a, _, n)| a == *s && *n == food_name))
        .max_by_key(|s| s.len())
        .copied()
}

/// Ingredient words that describe preparation, not the food.
const DESCRIPTIVE: &[&str] = &[
    "fresh", "chopped", "diced", "minced", "sliced", "grated", "shredded", "cubed", "halved", "peeled",
    "large", "small", "medium", "organic", "finely", "roughly", "thinly", "crushed", "pressed",
    "softened", "melted", "packed", "heaping", "level", "trimmed", "rinsed", "drained", "divided",
    "about", "approx", "approximately", "optional", "plus", "more", "for", "serving", "garnish",
    "to", "taste", "and", "or", "of", "the", "a", "an", "into", "piece", "pieces", "cut", "inch",
    "room", "temperature", "cold", "warm", "hot", "boneless", "skinless", "raw", "dry", "dried",
    "uncooked", "cooked", "canned", "frozen", "thawed", "ripe", "whole", "plain", "unsweetened",
    "g", "gram", "ml", "oz", "cup", "tbsp", "tsp", "scoop", "before", "hydrating",
];
const NEUTRAL_FOOD: &[&str] = &[
    "raw", "fresh", "n", "s", "as", "and", "or", "with", "without", "of", "all", "type", "unspecified",
    "regular", "plain", "commercial", "commercially", "includes", "include", "food", "distribution",
    "program", "usda", "s", "for", "variety", "varieties", "mature", "seed", "kernel", "kernels",
    "unprepared", "salt", "added", "enriched", "year", "round", "average", "red", "ripe", "edible",
    "flesh", "skin", "fluid", "whole", "ready", "to", "serve", "prepared",
];
const COOKED: &[&str] = &[
    "cooked", "boiled", "roasted", "baked", "steamed", "braised", "grilled", "broiled", "fried",
    "stewed", "microwaved", "simmered", "sauteed", "toasted",
];
const RAW: &[&str] = &["raw", "dry", "uncooked", "unprepared", "unheated"];
const ODD: &[&str] = &[
    "babyfood", "infant", "imitation", "dehydrated", "flavored", "fortified", "candied", "powder",
    "frozen", "breaded", "batter", "meal", "school", "lunch", "industrial", "glaze", "concentrate",
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Any,
    Cooked,
    Dry,
    Canned,
}

fn line_state(line: &str) -> State {
    let w = keyw(line);
    let has = |s: &str| w.iter().any(|x| x == s);
    if has("canned") || has("can") || has("tinned") {
        return State::Canned;
    }
    if COOKED.iter().any(|c| has(c)) {
        // "cooked seitan", "100 g cooked brown rice", but not "for cooking"
        return State::Cooked;
    }
    if has("dry") || has("uncooked") || has("raw") || has("dried") {
        return State::Dry;
    }
    State::Any
}

/// What a line matched.
#[derive(Clone, Debug)]
pub enum Matched {
    Mine(usize),
    Db(usize),
}

fn find_db_by_name(name: &str) -> Option<usize> {
    let d = db();
    let mut best: Option<usize> = None;
    for (i, f) in d.foods.iter().enumerate() {
        if in_estimator(f) && f.name.eq_ignore_ascii_case(name) {
            let rank = |c: char| match c {
                'F' => 0,
                'S' => 1,
                _ => 2,
            };
            if best.map(|b| rank(f.source) < rank(d.foods[b].source)).unwrap_or(true) {
                best = Some(i);
            }
        }
    }
    best
}

/// Words naming a part of a food ("lettuce leaves", "broccoli florets"): not the food itself.
const PARTS: &[&str] = &[
    "leaf", "leave", "floret", "fillet", "piece", "slice", "cube", "strip", "spear", "sprig", "stalk",
    "wedge", "chunk", "half", "clove",
];

/// The main word of an ingredient name ("broccoli" in "broccoli florets").
fn head_word(name_key: &str) -> Option<String> {
    let w: Vec<&str> = name_key.split(' ').filter(|w| !w.is_empty() && !DESCRIPTIVE.contains(w)).collect();
    let food: Vec<&str> = w.iter().copied().filter(|x| !PARTS.contains(x)).collect();
    food.last().or(w.last()).map(|s| s.to_string())
}

/// Hand-checked match: the alias with the most words that all appear in the line and that
/// includes the ingredient's main word ("non-fat plain Greek yogurt" → "non fat greek yogurt";
/// "milk chocolate chips" does not match "milk").
fn alias_match(name_key: &str, scope: &[String], state: State) -> Option<usize> {
    let head = head_word(name_key)?;
    let in_scope = |w: &str| scope.iter().any(|s| s == w) || name_key.split(' ').any(|n| n == w);
    let mut best: Option<(usize, bool, &str, &str)> = None; // (words, state-specific, alias, state)
    for (a, st, _) in ALIASES {
        let ak = ingredients::match_key(a);
        let aw: Vec<&str> = ak.split(' ').collect();
        if !aw.contains(&head.as_str()) || !aw.iter().all(|w| in_scope(w)) {
            continue;
        }
        let st_ok = match (*st, state) {
            ("", _) => true,
            ("cooked", State::Cooked) => true,
            ("canned", State::Canned) => true,
            ("dry", State::Dry) => true,
            ("named", _) => format!(" {name_key} ").contains(&format!(" {ak} ")),
            _ => false,
        };
        if !st_ok {
            continue;
        }
        let key = (aw.len(), !st.is_empty());
        if best.map(|b| key > (b.0, b.1)).unwrap_or(true) {
            best = Some((aw.len(), !st.is_empty(), a, st));
        }
    }
    let (_, _, a, st) = best?;
    // canned beans without their own canned entry: the cooked one is closest
    if state == State::Canned && st.is_empty() {
        if let Some(c) = ALIASES.iter().find(|(x, s, _)| *x == a && *s == "cooked") {
            return find_db_by_name(c.2);
        }
    }
    let entry = ALIASES.iter().find(|(x, s, _)| *x == a && *s == st)?;
    find_db_by_name(entry.2)
}

fn search(name_key: &str, line_key: &[String], state: State) -> Option<usize> {
    let d = db();
    let q: Vec<String> = name_key
        .split(' ')
        .filter(|w| !w.is_empty() && !DESCRIPTIVE.contains(w) && !w.chars().all(|c| c.is_ascii_digit()))
        .map(|w| w.to_string())
        .collect();
    // "fine, flaky sea salt" parses with "fine" as the name, which found fine semolina: leave it to the words after the comma
    if q.iter().all(|w| ["fine", "flaky", "coarse"].contains(&w.as_str())) {
        return None;
    }
    let headword = q.last()?.clone();
    let cands = d.by_token.get(&headword)?;
    let has_line = |s: &str| line_key.iter().any(|x| x == s);
    let mut best: Option<(f32, usize)> = None;
    for &i in cands {
        let f = &d.foods[i];
        let mut s = 0.0f32;
        for t in &q {
            if f.tokens.contains(t) {
                s += if f.head.contains(t) { 2.0 } else { 1.2 };
            } else {
                s -= 1.5;
            }
        }
        if f.head.iter().all(|h| q.contains(h)) {
            s += 1.5;
        }
        let extras = f.tokens.iter().filter(|t| !q.contains(t) && !NEUTRAL_FOOD.contains(&t.as_str()) && !has_line(t)).count();
        s -= 0.3 * extras.min(8) as f32;
        let f_cooked = f.tokens.iter().any(|t| COOKED.contains(&t.as_str()));
        let f_raw = f.tokens.iter().any(|t| RAW.contains(&t.as_str()));
        let f_canned = f.tokens.iter().any(|t| t == "canned");
        match state {
            State::Cooked => s += if f_cooked { 1.5 } else if f_raw { -1.5 } else { 0.0 },
            State::Dry => s += if f_raw { 1.5 } else if f_cooked { -2.0 } else { 0.0 },
            State::Canned => s += if f_canned { 1.5 } else if f_cooked { 0.5 } else { -0.5 },
            State::Any => s += if f_raw { 0.8 } else if f_cooked { -0.8 } else if f_canned { -0.4 } else { 0.0 },
        }
        for o in ODD {
            if f.tokens.iter().any(|t| t == o) && !has_line(o) {
                s -= 1.0;
            }
        }
        // brand names are written in capitals in the USDA data
        if f.name.split(|c: char| !c.is_alphabetic()).any(|w| w.len() > 3 && w.chars().all(|c| c.is_ascii_uppercase())) {
            s -= 1.5;
        }
        s += match f.source {
            'F' => 0.4,
            'S' => 0.3,
            _ => 0.0,
        };
        if best.map(|b| s > b.0).unwrap_or(true) {
            best = Some((s, i));
        }
    }
    // must at least share the main word in the food's own heading
    best.filter(|(s, i)| *s > 0.5 && d.foods[*i].tokens.contains(&headword)).map(|b| b.1)
}

fn my_food_match(mine: &[MyFood], line_key: &str) -> Option<usize> {
    let padded = format!(" {} ", line_key);
    let mut best: Option<(usize, usize)> = None;
    for (i, f) in mine.iter().enumerate() {
        for n in std::iter::once(f.name.as_str()).chain(f.aliases.split(',')) {
            let k = ingredients::match_key(n);
            if !k.is_empty() && padded.contains(&format!(" {} ", k)) && best.map(|b| k.len() > b.1).unwrap_or(true) {
                best = Some((i, k.len()));
            }
        }
    }
    best.map(|b| b.0)
}

/// What a food can sit in.
const LIQUIDS: &[&str] = &["water", "oil", "brine", "juice", "syrup", "sauce", "broth", "stock", "vinegar", "milk", "puree", "marinade", "gravy", "wine", "liquid", "jelly", "adobo"];

/// Packed foods that need a particular entry: (words of the food, what it is packed in, entry). First wins.
const PACKED_IN: &[(&str, &[&str], &str)] = &[
    ("white tuna", &["oil"], "Fish, tuna, white, canned in oil, drained solids"),
    ("white tuna", &["water", "brine"], "Fish, tuna, white, canned in water, drained solids"),
    ("tuna", &["oil"], "Fish, tuna, light, canned in oil, drained solids"),
    ("salmon", &["water", "brine", "oil"], "Fish, salmon, pink, canned, drained solids"),
    ("sardine", &["sauce"], "Fish, sardine, Pacific, canned in tomato sauce, drained solids with bone"),
    ("sardine", &["water", "brine", "oil"], "Fish, sardine, Atlantic, canned in oil, drained solids with bone"),
    ("clam", &["water", "brine", "juice", "oil"], "Mollusks, clam, mixed species, canned, drained solids"),
    ("sun dried tomato", &["oil"], "Tomatoes, sun-dried, packed in oil, drained"),
    ("sundried tomato", &["oil"], "Tomatoes, sun-dried, packed in oil, drained"),
    ("pineapple", &["juice"], "Pineapple, canned, juice pack, drained"),
    ("jalapeno pepper", &["water", "brine", "vinegar"], "Peppers, jalapeno, canned, solids and liquids"),
    ("chipotle", &["adobo", "sauce"], "Peppers, hot chili, red, canned, excluding seeds, solids and liquids"),
    ("chipotle pepper", &["adobo", "sauce"], "Peppers, hot chili, red, canned, excluding seeds, solids and liquids"),
    ("chipotle chile", &["adobo", "sauce"], "Peppers, hot chili, red, canned, excluding seeds, solids and liquids"),
    ("chipotle chili", &["adobo", "sauce"], "Peppers, hot chili, red, canned, excluding seeds, solids and liquids"),
    ("pepper", &["water", "brine", "oil", "vinegar", "sauce"], "Peppers, sweet, red, canned, solids and liquids"),
];

/// "tuna in olive oil", "lentils soaked in water": the food, the liquid, and whether the food was only packed in it
/// (not soaked, cooked or warmed, no amount of liquid given).
fn food_in_liquid(name: &str) -> Option<(String, &'static str, bool)> {
    let lc = name.to_lowercase();
    let w: Vec<&str> = lc.split_whitespace().collect();
    let i = (1..w.len()).find(|&i| w[i] == "in" && w[i - 1] != "bone")?;
    // "cut in half for juice" is not a food in juice
    let after: Vec<&str> = w[i + 1..].iter().take(4).copied().take_while(|x| !["for", "with", "plus", "to", "and", "or", "then"].contains(x)).collect();
    // the last liquid word names it: "red wine vinegar" is vinegar
    let liquid = after.iter().rev().find_map(|x| {
        let s = ingredients::singular(x.trim_matches(|c: char| !c.is_alphabetic()));
        LIQUIDS.iter().find(|l| **l == s).copied()
    })?;
    let mut packed = !after.iter().any(|x| x.contains(|c: char| c.is_numeric()) || ["hot", "warm", "lukewarm", "boiling"].contains(x));
    // "rice soaked for 30 minutes in water"
    let mut end = w[..i].iter().position(|x| *x == "for").filter(|&k| k > 0).unwrap_or(i);
    packed &= !w[end..i].iter().any(|x| x.contains(|c: char| c.is_numeric()));
    while end > 0 {
        let x = w[end - 1];
        if COOKED.contains(&x) || ["soaked", "dissolved", "mixed", "marinated", "poached", "beaten", "whisked", "steeped", "infused", "bloomed", "rehydrated", "dipped", "overnight"].contains(&x) {
            packed = false;
        } else if !["packed", "canned", "tinned", "jarred", "bottled", "preserved", "pickled", "stored", "drained", "lightly", "gently", "briefly", "deep", "shallow", "pan", "stir"].contains(&x) {
            break;
        }
        end -= 1;
    }
    // "juice from tuna in water" is the juice
    (end > 0 && !w[..end].contains(&"from")).then(|| (w[..end].join(" "), liquid, packed))
}

/// A database food that is itself a liquid.
fn is_a_liquid(food: &str) -> bool {
    let lc = food.to_lowercase();
    let first = lc.split(',').next().unwrap_or("");
    lc.starts_with("tomato products, canned, sauce")
        || lc.starts_with("tomato, puree")
        // "Pulled pork in barbecue sauce" is the pork
        || !first.contains(" in ") && first.split_whitespace().any(|w| ["water", "beverage", "beverages", "oil", "juice", "syrup", "syrups", "toppings", "sauce", "soup", "gravy", "milk", "vinegar"].contains(&w))
}

/// The match for "<food> in <liquid>". The whole name's match stands unless it is the liquid ("tuna in olive oil" finds
/// the oil); where it found nothing, only a hand-checked match is added.
fn match_in_liquid(p: &ParsedIngredient, line: &str, (food, liquid, packed): (String, &str, bool), whole: Option<usize>) -> Option<usize> {
    // "walnuts in syrup" really is the nut topping
    let nuts = keyw(&food).last().is_some_and(|w| ["nut", "walnut", "pecan", "almond", "hazelnut"].contains(&w.as_str()));
    if whole.is_some_and(|i| !is_a_liquid(db().foods[i].name) || nuts && db().foods[i].name == "Toppings, nuts in syrup") {
        return whole;
    }
    // the first choice, without its shape ("pineapple rings", "pear slices")
    let mut words = keyw(&first_choice(&food, line_state(line)));
    while words.len() > 1 && words.last().is_some_and(|w| ["ring", "segment", "slice", "chunk", "piece", "half", "wedge", "spear", "cube", "strip"].contains(&w.as_str())) {
        words.pop();
    }
    let key = words.join(" ");
    // neither the words from "in" on ("chicken in broth" is not "chicken broth") nor those of the other choices
    // ("white or brown sugar") may pick the food; "cooked" before "in" stays
    let tail: Vec<String> = keyw(&p.name).into_iter().skip_while(|w| w != "in").collect();
    let others: Vec<String> = food.split(" or ").skip(1).flat_map(keyw).collect();
    let mut scope: Vec<String> = keyw(line).into_iter().filter(|w| !(tail.contains(w) || others.contains(w)) || words.contains(w)).collect();
    let any_of = |list: &[String], these: &[&str]| list.iter().any(|w| these.contains(&w.as_str()));
    // fried in oil, or cooked in a measured liquid: the amount is of the food before cooking
    if liquid == "oil" || tail.iter().any(|w| w.chars().any(|c| c.is_numeric())) {
        scope.retain(|w| words.contains(w) || !COOKED.contains(&w.as_str()));
    }
    // a fresh cut in a liquid is being cooked, not sold in it
    let packed = packed && !any_of(&scope, &["fresh", "steak", "fillet", "filet"]);
    let tinned = any_of(&scope, &["can", "canned", "tin", "tinned"]) || packed && any_of(&scope, &["jar", "drained"]);
    // "peppers" are the vegetable unless the words say spice, though the table files the word under black pepper
    let spice = any_of(&words, &["black", "white", "flake", "ground", "powder", "cayenne", "crushed", "peppercorn"]);
    let names = |food: &str| keyw(food).iter().all(|w| words.contains(w));
    // "chipotle chicken" is not chipotles: a table row's last word is the food's
    let is_the = |food: &str| names(food) && keyw(food).last() == words.last();
    if packed {
        if let Some(i) = PACKED_IN.iter().find(|(f, l, _)| l.contains(&liquid) && is_the(f) && !(spice && f.ends_with("pepper"))).and_then(|x| find_db_by_name(x.2)) {
            return Some(i);
        }
    }
    // tinned food, or a food with a canned entry that sits in a liquid, is the canned one
    if line_state(line) == State::Any && (tinned || packed && ALIASES.iter().any(|(a, st, _)| *st == "canned" && names(a))) {
        scope.push("canned".into());
    }
    let alone = scope.join(" ");
    let state = line_state(&alone);
    let not_the_spice = |i: &usize| spice || db().foods[*i].name != "Spices, pepper, black";
    // a liquid is no answer, unless the food is one ("oyster sauce mixed in water", not "oil cured olives")
    let usable = |i: &usize| not_the_spice(i) && (!is_a_liquid(db().foods[*i].name) || words.last().is_some_and(|w| LIQUIDS.contains(&w.as_str())));
    let food_itself = |i: &usize| usable(i) && (scope.iter().any(|w| w == "dried") || !db().foods[*i].tokens.iter().any(|t| t == "dried"));
    let found = || {
        let by_hand = alias_match(&key, &scope, state).filter(usable);
        if by_hand.is_some() || whole.is_none() {
            return by_hand;
        }
        // "peaches in water": an entry canned in that liquid
        if packed && state != State::Dry && ["water", "brine", "juice", "syrup", "oil"].contains(&liquid) {
            let canned_in = |i: &usize| food_itself(i) && ["canned", liquid].iter().all(|t| db().foods[*i].tokens.iter().any(|x| x == t));
            if let Some(i) = search(&format!("{liquid} {key}"), &keyw(line), State::Canned).filter(canned_in) {
                return Some(i);
            }
        }
        // else whatever the food would match on its own
        let food_only = ParsedIngredient { name: key.clone(), prep: String::new(), ..p.clone() };
        match match_whole_name(&[], &food_only, &alone) {
            Some(Matched::Db(i)) if food_itself(&i) => Some(i),
            _ => None,
        }
    };
    // a pulse or grain out of a tin is not the dry one, which has about three times the calories
    let dry = |i: usize| {
        let f = &db().foods[i];
        tinned && f.nutrients().calories.is_some_and(|c| c > 250.0) && f.tokens.iter().any(|t| RAW.contains(&t.as_str())) && !f.name.starts_with("Nuts") && !f.name.starts_with("Seeds")
    };
    match found() {
        // "green lentils" has only a dry entry: take plain "lentils" from a tin
        Some(i) if dry(i) => {
            let last = words.last()?;
            let plain = [last.clone(), "canned".into()];
            alias_match(last, &plain, State::Canned).or_else(|| search(last, &plain, State::Canned)).filter(|i| !dry(*i) && food_itself(i))
        }
        other => other,
    }
}

/// Words a pepper to buy is named with. Anything else ("10 grinds pepper", "lemon pepper", "guajillo peppers") is left alone.
const PEPPER_WORDS: &[&str] = &[
    "pepper", "peppers", "bell", "sweet", "red", "green", "yellow", "orange", "mixed", "colored", "coloured", "and", "or",
    "small", "medium", "large", "big", "mini", "baby", "fresh", "ripe", "whole", "frozen", "roasted", "stuffed", "salted", "dried",
    "chopped", "diced", "sliced", "seeded", "deseeded", "cored", "julienned", "halved", "quartered", "strips", "rings",
    "finely", "roughly", "thinly", "canned", "jarred", "drained", "pickled", "cooked", "grilled", "fried", "charred",
    "jalapeno", "jalapenos", "jalapeño", "jalapeños", "serrano", "serranos", "poblano", "poblanos",
    "banana", "ancho", "chili", "chilli", "chile", "chiles", "chilies", "chillies", "thai", "hot",
];

/// The bare word "pepper" is filed under black pepper. A plural, counted or cut one, or a named kind, is the vegetable,
/// unless any word says spice.
fn pepper_vegetable(p: &ParsedIngredient, line: &str) -> Option<&'static str> {
    let words = |s: &str| s.to_lowercase().split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(String::from).collect::<Vec<_>>();
    let any = |list: &[String], these: &[&str]| list.iter().any(|x| these.contains(&x.as_str()));
    let (w, name) = (words(line), words(&p.name));
    let spice = ["black", "white", "ground", "cracked", "crushed", "flake", "flakes", "powder", "cayenne", "peppercorn", "peppercorns", "sichuan", "szechuan", "salt"];
    // "8 whole peppers" may well be peppercorns
    let whole_only = matches!(name.as_slice(), [a, b] if a == "whole" && b.starts_with("pepper"));
    if any(&w, &spice) || whole_only || !name.iter().all(|x| PEPPER_WORDS.contains(&x.as_str())) {
        return None;
    }
    // the kind comes from the name: "sauteed in hot oil" and "or a jalapeno for heat" are about something else
    let jalapeno = any(&name, &["jalapeno", "jalapenos", "jalapeño", "jalapeños"]);
    let serrano = any(&name, &["serrano", "serranos"]);
    let poblano = any(&name, &["poblano", "poblanos"]);
    let banana = any(&name, &["banana"]);
    // cut up, going by this pepper's own words: "pepper, for the chicken strips" is about the chicken
    let after: Vec<String> = words(&format!("{} {}", p.size_note, p.prep)).into_iter().take_while(|x| !["for", "plus", "with", "over", "on"].contains(&x.as_str())).collect();
    let cuts = ["chopped", "diced", "sliced", "seeded", "deseeded", "cored", "strip", "strips", "julienned", "stuffed", "halved", "quartered", "rings"];
    let cut = any(&name, &cuts) || any(&after, &cuts);
    if !(any(&name, &["peppers"]) || p.quantity.is_some() && (p.unit.is_none() || cut) || jalapeno || serrano || poblano || banana) {
        return None;
    }
    let chili = any(&name, &["chili", "chilli", "chile", "chiles", "chilies", "chillies", "thai", "hot"]);
    // "chilies, dried and chopped"; not "washed and dried"
    let dried = any(&name, &["dried"]) || words(&p.prep).first().is_some_and(|x| x == "dried");
    Some(if jalapeno {
        "Peppers, jalapeno, raw"
    } else if serrano {
        "Peppers, serrano, raw"
    } else if poblano {
        "Peppers, poblano, seeded, raw"
    } else if banana {
        "Pepper, banana, raw"
    } else if any(&name, &["ancho"]) {
        "Peppers, ancho, dried"
    } else if chili && dried {
        "Pepper, hot chili, red, sun-dried"
    } else if chili {
        "Peppers, hot chili, red, raw"
    } else if dried {
        // "dried red peppers" are some kind of chili, not a bell pepper
        return None;
    } else if any(&name, &["green"]) && !any(&name, &["red", "yellow", "orange"]) {
        "Peppers, sweet, green, raw"
    } else {
        "Peppers, sweet, red, raw"
    })
}

/// Pick the food for an ingredient line. A `Matched::Mine` index points into `mine`, the My Foods list searched, so the
/// caller passes the copy it will index (the shared list can change between two reads of it).
pub fn match_line(mine: &[MyFood], p: &ParsedIngredient, line: &str) -> Option<Matched> {
    let whole = match match_whole_name(mine, p, line) {
        Some(Matched::Db(i)) if db().foods[i].name == "Spices, pepper, black" => Some(Matched::Db(pepper_vegetable(p, line).and_then(find_db_by_name).unwrap_or(i))),
        other => other,
    };
    let found = match &whole {
        Some(Matched::Mine(_)) => return whole,
        Some(Matched::Db(i)) => Some(*i),
        None => None,
    };
    match food_in_liquid(&p.name) {
        Some(inside) => match_in_liquid(p, line, inside, found).map(Matched::Db),
        None => whole,
    }
}

/// "skim or lactose-free milk" is skim milk; "chickpeas or white beans" is chickpeas.
fn first_choice(name: &str, state: State) -> String {
    let mut opts = name.split(" or ");
    let first = opts.next().unwrap_or(name).trim().to_string();
    match opts.next() {
        Some(second) if second.trim().contains(' ') && alias_match(&ingredients::match_key(&first), &[], state).is_none() => {
            format!("{} {}", first, second.split_whitespace().last().unwrap_or(""))
        }
        _ => first,
    }
}

/// The match taking the name as written.
fn match_whole_name(mine: &[MyFood], p: &ParsedIngredient, line: &str) -> Option<Matched> {
    let line_key = ingredients::match_key(line);
    if let Some(i) = my_food_match(mine, &line_key) {
        return Some(Matched::Mine(i));
    }
    let state = line_state(line);
    let lk: Vec<String> = keyw(line);
    // "water or unsweetened almond milk": the first choice is what's counted;
    // "skim or lactose-free milk" / "green or brown lentils": the first word goes with the food
    let others: Vec<String> = p.name.split(" or ").skip(1).flat_map(keyw).collect();
    let name = first_choice(&p.name, state);
    let name_key = ingredients::match_key(&name);
    // words that only belong to the other choices don't count ("lactose free" in "skim or lactose-free milk")
    let lk: Vec<String> = lk.into_iter().filter(|w| !others.contains(w) || name_key.split(' ').any(|n| n == w)).collect();
    if let Some(i) = alias_match(&name_key, &lk, state) {
        return Some(Matched::Db(i));
    }
    if let Some(i) = search(&name_key, &lk, state) {
        return Some(Matched::Db(i));
    }
    for other in p.name.split(" or ").skip(1) {
        let ok = ingredients::match_key(other);
        if let Some(i) = alias_match(&ok, &lk, state).or_else(|| search(&ok, &lk, state)) {
            return Some(Matched::Db(i));
        }
    }
    // the name may be in the prep text ("1 can, chickpeas")
    let pk = ingredients::match_key(&p.prep);
    alias_match(&pk, &lk, state).or_else(|| search(&pk, &lk, state)).map(Matched::Db)
}

/// True if the food database knows this ingredient name (used to judge parsed names).
/// (The ingredient parser calls this, so it must not parse.)
pub fn lookup(name: &str) -> Option<&'static str> {
    let k = ingredients::match_key(name);
    if k.is_empty() {
        return None;
    }
    alias_match(&k, &[], State::Any).or_else(|| search(&k, &[], State::Any)).map(|i| db().foods[i].name)
}

// ---------------------------------------------------------------------------------------------
// Weighing

/// Weight of standard count units (g) when the food's own data has no weight for them.
fn unit_grams(unit: &str) -> Option<f32> {
    Some(match unit {
        "clove" => 5.0,
        "slice" => 30.0,
        "can" | "tin" => 400.0,
        "stick" => 113.0,
        "pinch" => 0.4,
        "dash" => 0.6,
        "sprig" => 1.0,
        "bunch" => 60.0,
        "handful" => 30.0,
        "package" | "pkg" | "pack" | "packet" => 250.0,
        "jar" => 450.0,
        "bottle" => 750.0,
        "leaf" => 0.5,
        "drop" => 0.05,
        "piece" | "pc" => 50.0,
        "cube" => 10.0,
        "head" => 500.0,
        "stalk" => 40.0,
        "fillet" | "filet" => 170.0,
        "scoop" => 30.0,
        "spray" => 0.3,
        _ => return None,
    })
}

fn size_word(p: &ParsedIngredient, line: &str) -> Option<&'static str> {
    let w = keyw(&format!("{} {}", p.size_note, line));
    ["small", "medium", "large"].into_iter().find(|s| w.iter().any(|x| x == s))
}

fn amount(p: &ParsedIngredient) -> Option<f32> {
    p.quantity.map(|a| match p.quantity_max {
        Some(b) => (a + b) / 2.0,
        None => a,
    }).map(|v| v as f32)
}

/// "1 whole chicken (4 lbs)", "1 can (400 g) chickpeas": the weight written in brackets.
fn bracket_weight(line: &str) -> Option<f32> {
    let lc = line.to_lowercase();
    let mut rest = lc.as_str();
    while let Some(i) = rest.find('(') {
        let inner = &rest[i + 1..];
        let end = inner.find(')').unwrap_or(inner.len());
        let part = inner[..end].trim().trim_start_matches("about ").trim_start_matches("approx. ");
        let num: String = part.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
        if let Ok(q) = num.parse::<f64>() {
            let unit = part[num.len()..].trim().split(|c: char| !c.is_alphabetic()).next().unwrap_or("");
            let p = parse_ingredient(&format!("1 {} x", unit));
            if let Some(u) = p.unit {
                if ingredients::measurement_kind(&u) == Some('w') {
                    return ingredients::convert(q, &u, "gram").map(|g| g as f32);
                }
            }
        }
        rest = &inner[end..];
    }
    None
}

fn grams_db(p: &ParsedIngredient, line: &str, f: &DbFood) -> Option<f32> {
    let q = amount(p)?;
    let lk = ingredients::match_key(line);
    // nutritional yeast flakes are far lighter than baker's yeast granules
    let density = if lk.contains("nutritional yeast") { Some(0.25) } else { f.density };
    let count_unit = p.unit.as_deref().map(|u| ingredients::measurement_kind(u).is_none()).unwrap_or(true);
    let g = if let (true, Some(w)) = (count_unit, bracket_weight(line)) {
        // a whole bird is weighed with its bones; USDA: 1 lb ready-to-cook chicken → 276 g meat and skin
        let edible = if lk.contains("whole") && (f.name.starts_with("Chicken") || f.name.starts_with("Turkey")) { 0.61 } else { 1.0 };
        Some(q * w * edible)
    } else {
        match p.unit.as_deref() {
            Some(u) => match ingredients::measurement_kind(u) {
                Some('w') => ingredients::convert(q as f64, u, "gram").map(|g| g as f32),
                // a dried food with no cup weight is not weighed as water
                Some('v') if density.is_none() && dried_by_hand(f) => None,
                Some('v') => ingredients::convert(q as f64, u, "milliliter").map(|ml| ml as f32 * density.unwrap_or(1.0)),
                Some(_) => None,
                None => {
                    let mut u1 = ingredients::singular(u);
                    if u1 == "leave" {
                        u1 = "leaf".into();
                    }
                    if f.name.starts_with("Spices") && f.count(&u1).is_none() {
                        // a cinnamon stick, a bay leaf, a star anise: a gram or two
                        return Some(q * 2.0);
                    }
                    // a packet of dried yeast is 7 g, not the 250 g of a packet of food
                    if f.name == "Leavening agents, yeast, baker's, active dry" && !lk.contains("nutritional") && ["packet", "package", "pack", "pkg"].contains(&u1.as_str()) {
                        return Some(q * 7.0);
                    }
                    // of a dried food only its own weights count: a "piece" or "slice" is one of it, and a pack or jar has no guess
                    if dried_by_hand(f) && !["handful", "pinch", "dash"].contains(&u1.as_str()) {
                        let one = ["piece", "pc", "slice"].contains(&u1.as_str());
                        return f.count(&u1).or_else(|| one.then(|| f.count("each").or_else(|| f.count("piece"))).flatten()).map(|g| g * q);
                    }
                    count_like(f, &u1).or_else(|| unit_grams(&u1)).map(|g| g * q)
                }
            },
            None => {
                // "6 butter lettuce leaves", "2 garlic cloves": the part named in the line
                let part = keyw(&p.name).into_iter().rev().find_map(|w| {
                    let w = if w == "leave" { "leaf".to_string() } else { w };
                    if PARTS.contains(&w.as_str()) { f.count(&w).or_else(|| unit_grams(&w).filter(|_| !dried_by_hand(f))) } else { None }
                });
                let name_words = keyw(&p.name);
                let per = part
                    .or_else(|| size_word(p, line).and_then(|s| count_like(f, s)))
                    // "2 ribeye steaks", "8 chicken drumsticks"
                    .or_else(|| name_words.iter().rev().filter(|w| !f.head.contains(w)).find_map(|w| count_like(f, w)))
                    // recipes mean large eggs unless they say otherwise
                    .or_else(|| if f.head.iter().any(|h| h == "egg") { f.count("large") } else { None })
                    // the table gives a poblano no weight
                    .or_else(|| f.name.starts_with("Peppers, poblano").then_some(90.0))
                    .or_else(|| WHOLE_ITEM.iter().find(|(k, _)| lk.contains(k)).map(|(_, g)| *g))
                    .or_else(|| count_like(f, "each"))
                    .or_else(|| count_like(f, "medium"))
                    .or_else(|| if f.name.starts_with("Spices") { Some(2.0) } else { None });
                per.map(|g| g * q)
            }
        }
    }?;
    // oil for deep frying: most stays in the pan; fried foods soak up roughly a tenth of it
    if f.name.starts_with("Oil") && (lk.contains("for frying") || lk.contains("deep fry") || lk.contains("for deep frying")) {
        return Some(g * 0.1);
    }
    // ready-made / home-cooked seitan is vital wheat gluten plus about 1.5 times its weight in water
    if f.name == "Vital wheat gluten" && !lk.contains("gluten") {
        return Some(g * 0.4);
    }
    Some(g)
}

fn grams_mine(p: &ParsedIngredient, f: &MyFood) -> Option<f32> {
    // without a serving weight its per-100 g values are unknown: skip the line rather than count it as a known 0 (08-WR-01)
    if !(f.serving_g.is_finite() && f.serving_g > 0.0) {
        return None;
    }
    let q = amount(p)?;
    let serving_unit = ingredients::singular(f.serving.split_whitespace().last().unwrap_or("serving"));
    match p.unit.as_deref() {
        Some(u) => match ingredients::measurement_kind(u) {
            Some('w') => ingredients::convert(q as f64, u, "gram").map(|g| g as f32),
            Some('v') => {
                // volume: use the label's own volume if it gave one ("1 cup (240 ml)"), else water
                let ml = ingredients::convert(q as f64, u, "milliliter")? as f32;
                Some(ml * if f.serving_ml > 0.0 { f.serving_g / f.serving_ml } else { 1.0 })
            }
            Some(_) => None,
            // "scoop", "serving", "bar"… all mean one label serving
            None => {
                let _ = &serving_unit;
                Some(q * f.serving_g)
            }
        },
        None => Some(q * f.serving_g),
    }
}

// ---------------------------------------------------------------------------------------------
// Results

#[derive(Clone, Debug, Default)]
pub struct LineResult {
    pub line: String,
    pub grams: Option<f32>,
    pub matched: Option<String>,
    pub source: String,
    pub note: String,
    /// Matched to the closest food the databases have (not the thing itself): its name.
    pub stand_in: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct NutritionResult {
    pub total: Nutrients,
    pub lines: Vec<LineResult>,
    pub counted: usize,
    pub skipped: usize,
}

fn small_amount(line: &str) -> bool {
    let lc = line.to_lowercase();
    ["to taste", "garnish", "topping", "pinch", "for serving", "optional", "dash"].iter().any(|w| lc.contains(w))
}

/// Salt is what the line adds ("sea salt", "salt and pepper"), not a word about another food ("unsalted butter", "salt pork").
fn adds_salt(name: &str) -> bool {
    let lc = name.to_lowercase().replace("w/o", "without").replace(['&', '/', '+'], " and ");
    let words: Vec<&str> = lc.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).collect();
    words.split(|w| matches!(*w, "and" | "or" | "for" | "to" | "plus" | "with" | "divided" | "crushed" | "preferably")).any(|part| match part {
        [.., "low" | "reduced", "salt" | "salts"] => false,
        [.., "salt" | "salts"] | [.., "salt", "flakes" | "crystals"] => !part.iter().any(|w| matches!(*w, "no" | "without" | "in")),
        // salted water, but not a food kept in it ("tuna in salt water")
        [.., "salt" | "salted", "water"] | [.., "salt" | "salted", _, "water"] => !part.contains(&"in"),
        ["salting"] => true,
        _ => false,
    })
}

/// The estimate against the shared My Foods (`set_my_foods`), read once.
pub fn calculate(r: &Recipe) -> NutritionResult {
    calculate_with(&MY_FOODS.read().map(|m| m.clone()).unwrap_or_default(), r)
}

/// The estimate against `mine` instead of the shared My Foods. Work that runs outside the state lock passes the My Foods of the
/// library its recipes came from, since the shared list can change while it runs.
pub fn calculate_with(mine: &[MyFood], r: &Recipe) -> NutritionResult {
    let mut res = NutritionResult { total: Nutrients::ZERO, ..Default::default() };
    let d = db();
    for line in r.ingredient_lines() {
        let p = parse_ingredient(line);
        if p.is_heading || p.name.trim().is_empty() {
            continue;
        }
        let mut lr = LineResult { line: line.to_string(), ..Default::default() };
        let (per100, grams): (Nutrients, Option<f32>) = match match_line(mine, &p, line) {
            Some(Matched::Mine(i)) => {
                let f = &mine[i];
                lr.matched = Some(f.name.clone());
                lr.source = "My Foods (from the label)".into();
                let k = if f.serving_g > 0.0 { 100.0 / f.serving_g } else { 0.0 };
                (f.per_serving.scaled(k), grams_mine(&p, f))
            }
            Some(Matched::Db(i)) => {
                let f = &d.foods[i];
                lr.matched = Some(f.name.to_string());
                lr.source = f.source_name().into();
                lr.stand_in = stand_in_for(line, f.name).map(|s| s.to_string());
                (f.nutrients(), grams_db(&p, line, f))
            }
            None => {
                lr.note = "Not found in the food databases".into();
                if !small_amount(line) {
                    res.skipped += 1;
                }
                res.lines.push(lr);
                continue;
            }
        };
        match grams {
            Some(g) => {
                lr.grams = Some(g);
                res.total = res.total.plus(&per100.scaled(g / 100.0));
                res.counted += 1;
            }
            None => {
                // with no amount, salt or spray is a pinch, and so is a salted line that is only water or ground pepper
                let lc = line.to_lowercase();
                // the matcher also files "tuna in water" under water and "peppers" under black pepper: those are food
                let water_or_pepper = ["Beverages, water,", "Spices, pepper,"].iter().any(|f| lr.matched.as_deref().is_some_and(|m| m.starts_with(f)))
                    && !p.name.to_lowercase().split(|c: char| !c.is_alphabetic()).any(|w| w == "in" || w == "peppers");
                if small_amount(line) || p.quantity.is_none() && (lc.contains("spray") || adds_salt(&p.name) || water_or_pepper && lc.contains("salt")) {
                    lr.note = "Small amount, not counted".into();
                } else {
                    lr.note = "No amount to weigh".into();
                    res.skipped += 1;
                }
            }
        }
        res.lines.push(lr);
    }
    // nothing counted: every value is unknown, not a known 0
    if res.counted == 0 {
        res.total = Nutrients::default();
    }
    res
}

/// What the whole recipe's ingredients weigh in grams, or None when that is not known: its nutrition was typed in by hand, a line
/// was skipped, or no line counted. Raw ingredient weight, so it is the "weight known from its matched ingredients" of D-08.
pub fn recipe_grams(r: &Recipe) -> Option<f32> {
    if r.nutrition_edited {
        return None;
    }
    let c = calculate(r);
    let g: f32 = c.lines.iter().filter_map(|l| l.grams).sum();
    (c.counted > 0 && c.skipped == 0 && g > 0.0).then_some(g)
}

/// A recipe total from per-serving values typed in by hand: a blank stays unknown, a typed 0 stays 0, a negative becomes 0, a non-finite value is unknown.
pub fn hand_typed(per_serving: &Nutrients, servings: f32) -> Nutrients {
    let f = |v: Option<f32>| v.map(|v| v * servings).filter(|v| v.is_finite()).map(|v| v.max(0.0));
    Nutrients {
        calories: f(per_serving.calories),
        protein_g: f(per_serving.protein_g),
        fat_g: f(per_serving.fat_g),
        carbs_g: f(per_serving.carbs_g),
        fiber_g: f(per_serving.fiber_g),
        sugar_g: f(per_serving.sugar_g),
        sodium_mg: f(per_serving.sodium_mg),
    }
}

/// Re-estimate every recipe whose nutrition wasn't typed in by hand (after My Foods change).
/// Returns how many changed.
pub fn refresh_estimates(lib: &mut Library) -> usize {
    set_my_foods(&lib.my_foods);
    let mut n = 0;
    for r in lib.recipes.iter_mut().filter(|r| !r.nutrition_edited) {
        let new = calculate(r).total;
        if r.nutrition.as_ref() != Some(&new) {
            r.nutrition = Some(new);
            r.modified = now_secs();
            n += 1;
        }
    }
    n
}

/// Refuse a name another food already has. The form calls this before saving; the inbox doesn't, because it replaces by name on purpose.
pub fn check_my_food_name(lib: &Library, f: &MyFood) -> Result<(), String> {
    let name = f.name.trim();
    match lib.my_foods.iter().any(|x| x.id != f.id && x.name.trim().eq_ignore_ascii_case(name)) {
        true => Err(crate::foods::NAME_TAKEN.to_string()),
        false => Ok(()),
    }
}

fn my_food_slot(lib: &Library, f: &MyFood) -> Option<usize> {
    lib.my_foods.iter().position(|x| if f.id != 0 { x.id == f.id } else { x.name.trim().eq_ignore_ascii_case(f.name.trim()) })
}

/// Add a food to My Foods, or replace one, then re-estimate. A food with an id replaces that id only
/// (so a rename never lands on another food); a new food (id 0) replaces the one with the same name.
/// Renaming keeps the old name in the aliases, so diary history (`FoodRef::MyFood` holds the name) and recipes written with it still find the food.
pub fn save_my_food(lib: &mut Library, mut f: MyFood) {
    f.modified = now_secs();
    // only a code a scan can find again is kept (the form can't show a barcode problem, so a bad one is dropped, not refused)
    f.barcode = f.barcode.trim().to_string();
    if !crate::foods::off::gtin_ok(&f.barcode) {
        f.barcode.clear();
    }
    match my_food_slot(lib, &f) {
        Some(i) => {
            f.id = lib.my_foods[i].id;
            let old = lib.my_foods[i].name.trim();
            if !old.is_empty() && !old.eq_ignore_ascii_case(f.name.trim()) && !f.aliases.split(',').any(|a| a.trim().eq_ignore_ascii_case(old)) {
                let kept = f.aliases.trim().trim_end_matches(',');
                f.aliases = if kept.is_empty() { old.to_string() } else { format!("{kept}, {old}") };
            }
            // the saved food's kept fields survive a save that doesn't carry them (an inbox re-import builds a fresh food)
            for (k, v) in std::mem::take(&mut lib.my_foods[i].extra) {
                f.extra.entry(k).or_insert(v);
            }
            lib.my_foods[i] = f;
        }
        None => {
            f.id = lib.new_id();
            lib.my_foods.push(f);
        }
    }
    lib.my_foods.sort_by_key(|x| x.name.to_lowercase());
    refresh_estimates(lib);
}

/// A food from a file (the inbox): saved like the form saves it, except that a file bringing no barcode keeps the one
/// the food had (the form sends an empty barcode to remove it; a file just doesn't know).
pub fn save_my_food_from_file(lib: &mut Library, mut f: MyFood) {
    if f.barcode.trim().is_empty() {
        if let Some(i) = my_food_slot(lib, &f) {
            f.barcode = lib.my_foods[i].barcode.clone();
        }
    }
    save_my_food(lib, f);
}

/// Tests that set the estimator's global My Foods (directly or through `save_my_food`) take turns, or one reads another's list.
#[cfg(test)]
pub(crate) fn my_foods_test_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Nutrients;

    fn kcal(ings: &str) -> f32 {
        calculate(&Recipe { ingredients: ings.into(), servings: "1".into(), ..Default::default() }).total.calories.expect("calories known")
    }
    fn total(ings: &str) -> Nutrients {
        calculate(&Recipe { ingredients: ings.into(), servings: "1".into(), ..Default::default() }).total
    }
    fn matched(line: &str) -> String {
        let r = calculate(&Recipe { ingredients: line.into(), ..Default::default() });
        r.lines[0].matched.clone().unwrap_or_default()
    }

    #[test]
    fn every_alias_is_in_the_database() {
        for (a, _, name) in ALIASES {
            assert!(find_db_by_name(name).is_some(), "alias {:?} points at missing food {:?}", a, name);
        }
        assert!(food_count() > 10_000);
    }

    #[test]
    fn tsv_row_blank_is_unknown_zero_is_zero() {
        let f = parse_row("X1\tS\t1\tTest food\t100\t1\t1\t1\t\t0\t5\t").unwrap();
        let n = f.nutrients();
        assert_eq!((n.fiber_g, n.sugar_g, n.sodium_mg, n.calories), (None, Some(0.0), Some(5.0), Some(100.0)));
        assert_eq!(f.per100[4], 0.0);
        // a food missing macros is kept (not None), with those macros unknown
        let f = parse_row("X2\tF\t1\tTest food two\t50\t\t2\t\t1\t1\t1\t").unwrap();
        let n = f.nutrients();
        assert_eq!((n.protein_g, n.carbs_g, n.fat_g, n.calories), (None, None, Some(2.0), Some(50.0)));
        assert!(!in_estimator(&f));
        assert!(parse_row("# comment").is_none() && parse_row("").is_none() && parse_row("a\tb").is_none());
    }

    #[test]
    fn database_has_every_source() {
        let count = |s: char| db().foods.iter().filter(|f| f.source == s).count();
        for (s, min) in [('F', 300), ('S', 7_300), ('C', 5_500), ('N', 5_000), ('U', 900), ('I', 750), ('Q', 220), ('A', 50)] {
            assert!(count(s) >= min, "source {} has {} foods, minimum {}", s, count(s), min);
        }
    }

    #[test]
    fn dishes_never_match_recipe_lines() {
        let d = db();
        let dishes: Vec<&DbFood> = d.foods.iter().filter(|f| f.is_dish()).collect();
        assert!(['U', 'I', 'Q', 'A', 'S'].iter().all(|&s| dishes.iter().any(|f| f.source == s)));
        assert!(d.by_token.values().flatten().all(|&i| !d.foods[i].is_dish()));
        // the same words can also name an ingredient ("Honey"); that one is fine
        assert!(dishes.iter().all(|f| find_db_by_name(f.name).is_none_or(|i| !d.foods[i].is_dish())));
    }

    #[test]
    fn fndds_never_matches_recipe_lines() {
        let d = db();
        assert!(d.by_token.values().flatten().all(|&i| d.foods[i].source != 'N'));
        let mut none = 0;
        for f in d.foods.iter().filter(|f| f.source == 'N') {
            match find_db_by_name(f.name) {
                None => none += 1,
                // the same words can also name an F, S or C food; that one is fine
                Some(i) => assert_ne!(d.foods[i].source, 'N', "{}", f.name),
            }
        }
        assert!(none > 1_000, "{}", none);
    }

    #[test]
    fn incomplete_foods_never_match_recipe_lines() {
        let d = db();
        assert!(d.by_token.values().flatten().all(|&i| in_estimator(&d.foods[i])));
        let mut incomplete = 0;
        for f in d.foods.iter().filter(|f| f.known & 0b1110 != 0b1110) {
            incomplete += 1;
            assert!(find_db_by_name(f.name).map(|i| in_estimator(&d.foods[i])).unwrap_or(true), "{}", f.name);
        }
        assert!(incomplete >= 1, "the table has no food missing a macro to test with");
    }

    /// (exact table name, published kcal per 100 g from USDA SR Legacy / FDC or CNF), each within 10%.
    #[test]
    fn food_spot_checks() {
        let table: [(&str, f32); 25] = [
            ("Egg, whole, raw, fresh", 143.0),
            ("Bananas, raw", 89.0),
            ("Rice, white, long-grain, regular, raw, enriched", 365.0),
            ("Rice, white, long-grain, regular, enriched, cooked", 130.0),
            ("Oil, olive, salad or cooking", 884.0),
            ("Chicken, broiler or fryers, breast, skinless, boneless, meat only, raw", 120.0),
            ("Cereals, oats, regular and quick, not fortified, dry", 380.0),
            ("Milk, whole, 3.25% milkfat, with added vitamin D", 61.0),
            ("Cheese, cheddar", 405.0),
            ("Lentils, raw", 352.0),
            ("Lentils, mature seeds, cooked, boiled, without salt", 116.0),
            ("Tofu, raw, firm, prepared with calcium sulfate", 144.0),
            ("Peanut butter, smooth, vitamin and mineral fortified", 590.0),
            ("Broccoli, raw", 34.0),
            ("Yogurt, Greek, plain, whole milk", 97.0),
            ("Butter, salted", 717.0),
            ("Nuts, almonds", 579.0),
            ("Spinach, raw", 23.0),
            ("Sugars, granulated", 387.0),
            ("Wheat flour, white, all-purpose, enriched, bleached", 364.0),
            ("Avocados, raw, all commercial varieties", 160.0),
            ("Fish, salmon, Atlantic, farmed, raw", 208.0),
            ("Apple, raw, with skin", 52.0),
            ("Chicken, breast, boneless, skinless, raw", 120.0),
            ("Milk, fluid, whole, pasteurized, homogenized, 3.25% M.F.", 61.0),
        ];
        let d = db();
        for (name, kcal) in table {
            let f = &d.foods[find_db_by_name(name).unwrap_or_else(|| panic!("{} is not in the table", name))];
            assert!((f.per100[0] - kcal).abs() <= kcal * 0.10, "{}: table {} kcal, published {}", name, f.per100[0], kcal);
        }
        let protein = |n: &str| d.foods[find_db_by_name(n).unwrap()].per100[1];
        assert!((protein("Egg, whole, raw, fresh") - 12.6).abs() < 1.3);
        assert!((protein("Chicken, broiler or fryers, breast, skinless, boneless, meat only, raw") - 22.5).abs() < 2.3);
    }

    #[test]
    fn cnf_milk_250ml_density() {
        // CNF 2026 gives grams per measure (250 ml of whole milk is about 258 g), not a multiple of 100 g
        let f = &db().foods[find_db_by_name("Milk, fluid, whole, pasteurized, homogenized, 3.25% M.F.").unwrap()];
        assert_eq!(f.source, 'C');
        let g = f.density.unwrap();
        assert!(g > 1.02 && g < 1.04, "{}", g);
    }

    #[test]
    fn count_keys_are_words() {
        for f in &db().foods {
            for (k, _) in &f.counts {
                assert!(k.len() >= 3 && !k.chars().any(|c| c.is_ascii_digit()), "{}: count key {:?}", f.name, k);
            }
        }
    }

    #[test]
    fn butter_and_flour() {
        // 1 cup flour 125 g ≈ 455; 2 tbsp butter 28 g ≈ 201; 2 eggs 100 g ≈ 143
        let k = kcal("1 cup flour\n2 tbsp butter\n2 eggs");
        assert!(k > 740.0 && k < 840.0, "{}", k);
    }

    #[test]
    fn the_old_mistakes_are_fixed() {
        // 1 cup unsweetened almond milk ≈ 35 kcal, not a cup of almonds
        let k = kcal("1 cup unsweetened almond milk");
        assert!(k > 20.0 && k < 50.0, "{}", k);
        assert!(matched("150 g cauliflower rice").starts_with("Cauliflower"));
        assert!(matched("100 g cooked brown rice").contains("cooked"));
        assert!(matched("75 grams (dry) black rice").contains("raw"));
        assert!(matched("120 g plain nonfat Greek yogurt").contains("nonfat"));
        assert!(matched("5 oz 99% lean chicken breast, diced").contains("breast"));
        assert!(matched("200 milliliters skim or lactose-free milk").contains("nonfat"));
        assert!(matched("50 g red split lentils (dry)").starts_with("Lentils, pink"));
        assert!(matched("100 g canned chickpeas, drained and rinsed").contains("canned"));
        assert!(matched("45 g protein powder (about 1.5 scoops)").contains("Protein powder"));
        assert!(matched("1 tbsp tahini").contains("tahini"));
        assert!(matched("15 g chia seeds").contains("chia"));
        assert!(matched("10 g hemp hearts").contains("hemp"));
        // 180 g raw chicken breast ≈ 200 kcal (not 390 from whole chicken with skin)
        let k = kcal("180 grams chicken breast, raw, skinless/boneless");
        assert!(k > 180.0 && k < 230.0, "{}", k);
    }

    #[test]
    fn counts_use_the_database_portions() {
        // a medium banana is ~118 g ≈ 105 kcal; a small one less
        let m = kcal("1 medium banana");
        let s = kcal("1 small banana");
        assert!(m > 95.0 && m < 115.0, "{}", m);
        assert!(s < m, "{} {}", s, m);
        // 2 garlic cloves ≈ 6 g
        let r = calculate(&Recipe { ingredients: "2 garlic cloves, minced".into(), ..Default::default() });
        assert!(r.lines[0].grams.unwrap() < 12.0);
    }

    #[test]
    fn my_foods_come_first() {
        let _turn = my_foods_test_lock();
        let mine = MyFood {
            name: "Gold Standard Whey".into(),
            aliases: "test whey blend".into(),
            serving: "1 scoop".into(),
            serving_g: 31.0,
            per_serving: Nutrients { calories: Some(120.0), protein_g: Some(24.0), ..Default::default() },
            ..Default::default()
        };
        set_my_foods(&[mine]);
        let t = total("1.5 scoops test whey blend");
        set_my_foods(&[]);
        let (k, p) = (t.calories.expect("calories known"), t.protein_g.expect("protein known"));
        assert!((k - 180.0).abs() < 0.5, "{}", k);
        assert!((p - 36.0).abs() < 0.5, "{}", p);
        assert_eq!(t.fiber_g, None, "a value the label did not give stays unknown");
    }

    #[test]
    fn a_my_food_match_points_into_the_list_searched() {
        let _turn = my_foods_test_lock();
        let food = |name: &str, aliases: &str| MyFood { name: name.into(), aliases: aliases.into(), serving_g: 30.0, ..Default::default() };
        set_my_foods(&[food("Zqx Shared", "zqx shake mix")]); // the shared list can change while a recipe is estimated
        let line = "2 scoops zqx shake mix";
        let got = match_line(&[food("Zqx Bar", ""), food("Zqx Mine", "zqx shake mix")], &parse_ingredient(line), line);
        set_my_foods(&[]);
        assert!(matches!(got, Some(Matched::Mine(1))), "the index must point into the list searched, not the shared one: {got:?}");
    }

    #[test]
    fn an_estimate_against_its_own_list_never_reads_the_shared_one() {
        let _turn = my_foods_test_lock();
        let food = |name: &str| MyFood { name: name.into(), aliases: "zqx shake mix".into(), serving_g: 30.0, ..Default::default() };
        set_my_foods(&[food("Zqx Shared")]);
        let r = Recipe { ingredients: "2 scoops zqx shake mix".into(), ..Default::default() };
        let (none, own) = (calculate_with(&[], &r).lines[0].matched.clone(), calculate_with(&[food("Zqx Own")], &r).lines[0].matched.clone());
        set_my_foods(&[]);
        assert_ne!(none.as_deref(), Some("Zqx Shared"), "an empty list of its own is no reason to read the shared one");
        assert_eq!(own.as_deref(), Some("Zqx Own"));
    }

    #[test]
    fn my_food_without_serving_weight_is_never_a_known_zero() {
        let _turn = my_foods_test_lock();
        let (mut seen, mut mixed) = (Vec::new(), Vec::new());
        for bad in [0.0, -5.0, f32::INFINITY, f32::NAN] {
            set_my_foods(&[MyFood {
                name: "Zqx Shake".into(),
                aliases: "zqx shake mix".into(),
                serving: "1 scoop".into(),
                serving_g: bad,
                serving_ml: 60.0,
                per_serving: Nutrients { calories: Some(120.0), protein_g: Some(24.0), ..Default::default() },
                ..Default::default()
            }]);
            for line in ["2 scoops zqx shake mix", "100 g zqx shake mix", "1 cup zqx shake mix", "2 zqx shake mix"] {
                let r = calculate(&Recipe { ingredients: line.into(), servings: "1".into(), ..Default::default() });
                seen.push((bad, line, r.lines[0].matched.clone(), r.counted, r.skipped, r.total.calories));
            }
            mixed.push((bad, calculate(&Recipe { ingredients: "200 g chicken breast\n2 scoops zqx shake mix".into(), servings: "1".into(), ..Default::default() })));
        }
        set_my_foods(&[]);
        for (bad, line, matched, counted, skipped, kcal) in seen {
            assert_eq!(matched.as_deref(), Some("Zqx Shake"), "{line}");
            assert_eq!((counted, skipped, kcal), (0, 1, None), "{line} with serving_g {bad}: skipped, not a known 0");
        }
        let chicken = total("200 g chicken breast");
        for (bad, r) in mixed {
            assert_eq!((r.counted, r.skipped), (1, 1), "serving_g {bad}");
            assert_eq!(r.total, chicken, "serving_g {bad}: the skipped line adds nothing to the other line's total");
        }
    }

    #[test]
    fn unknown_fiber_stays_unknown_in_recipe_totals() {
        assert_eq!(matched("200 g chicken breast"), "Chicken, breast, boneless, skinless, raw");
        let food = db().foods.iter().find(|f| f.name == "Chicken, breast, boneless, skinless, raw").unwrap().nutrients();
        assert_eq!((food.fiber_g, food.sugar_g), (None, None));
        let t = total("200 g chicken breast
2 tbsp butter");
        assert_eq!((t.fiber_g, t.sugar_g), (None, None));
        for v in [t.calories, t.protein_g, t.fat_g, t.sodium_mg] {
            assert!(v.is_some_and(|v| v > 0.0), "{:?}", t);
        }
        assert!(t.carbs_g.is_some());
    }

    #[test]
    fn reported_zero_stays_zero_in_recipe_totals() {
        assert_eq!(matched("2 tbsp butter"), "Butter, salted");
        assert_eq!(matched("2 eggs"), "Egg, whole, raw, fresh");
        let t = total("2 tbsp butter
2 eggs");
        assert_eq!(t.fiber_g, Some(0.0));
        assert!(t.sugar_g.is_some_and(|v| v > 0.0) && t.sodium_mg.is_some_and(|v| v > 0.0), "{:?}", t);
    }

    #[test]
    fn no_matched_lines_is_unknown_not_zero() {
        let empty = calculate(&Recipe::default());
        assert_eq!((empty.counted, empty.total), (0, Nutrients::default()));
        let r = calculate(&Recipe { ingredients: "3 flurbs of zzqx".into(), ..Default::default() });
        assert!(r.lines[0].matched.is_none());
        assert_eq!((r.counted, r.total), (0, Nutrients::default()));
    }

    #[test]
    fn hand_typed_keeps_blank_unknown_and_zero_zero() {
        let typed = Nutrients { calories: Some(150.0), protein_g: Some(0.0), fat_g: Some(-3.0), carbs_g: Some(f32::NAN), sugar_g: Some(2.5), ..Default::default() };
        let t = hand_typed(&typed, 4.0);
        assert_eq!((t.calories, t.protein_g, t.fat_g, t.carbs_g), (Some(600.0), Some(0.0), Some(0.0), None));
        assert_eq!((t.fiber_g, t.sugar_g, t.sodium_mg), (None, Some(10.0), None));
    }

    #[test]
    fn a_food_name_never_lands_on_another_food() {
        let food = |id, name: &str| MyFood { id, name: name.into(), ..Default::default() };
        let lib = Library { my_foods: vec![food(1, "Apple"), food(2, "Bread")], ..Default::default() };
        assert!(check_my_food_name(&lib, &food(0, " bread ")).is_err(), "adding a taken name is refused");
        assert!(check_my_food_name(&lib, &food(1, "Bread")).is_err(), "renaming onto another food is refused");
        assert!(check_my_food_name(&lib, &food(2, "bread")).is_ok(), "keeping its own name is fine");
        assert_eq!(my_food_slot(&lib, &food(2, "Apple")), Some(1), "an edit finds its slot by id, not by the new name");
        assert_eq!(my_food_slot(&lib, &food(0, "apple")), Some(0), "the inbox still replaces by name");
    }

    #[test]
    fn liquids_use_the_plain_cup_not_the_whipped_one() {
        // 2 cups heavy cream ≈ 476 g ≈ 1620 kcal (the database also lists "1 cup, whipped" = 120 g)
        let r = calculate(&Recipe { ingredients: "2 cups heavy cream".into(), ..Default::default() });
        let g = r.lines[0].grams.unwrap();
        assert!(g > 460.0 && g < 490.0, "{}", g);
    }

    #[test]
    fn pieces_and_pantry_items() {
        let g = |l: &str| calculate(&Recipe { ingredients: l.into(), ..Default::default() }).lines[0].grams;
        let steak = g("2 ribeye steaks").unwrap();
        assert!(steak > 300.0 && steak < 700.0, "{}", steak);
        let legs = g("8 chicken drumsticks").unwrap();
        assert!(legs > 700.0 && legs < 1300.0, "{}", legs);
        assert!(g("1 cinnamon stick").unwrap() < 5.0);
        assert!(g("1 pie crust").unwrap() > 150.0);
        assert!(g("4 cups dashi or water").is_some());
        // 4 cups of frying oil: only ~90 g ends up in the food
        let oil = g("4 cups vegetable oil, for frying").unwrap();
        assert!(oil < 120.0, "{}", oil);
    }

    #[test]
    fn stand_ins_are_named() {
        let r = calculate(&Recipe { ingredients: "1.5 tbsp gochujang (Korean chili paste)\n100 g broccoli florets".into(), ..Default::default() });
        assert_eq!(r.lines[0].stand_in.as_deref(), Some("gochujang"));
        assert_eq!(r.lines[1].stand_in, None);
    }

    #[test]
    fn tricky_lines_from_real_recipes() {
        assert!(matched("200 g non-fat plain Greek yogurt").contains("nonfat"));
        assert!(matched("55 g dried green or brown lentils, rinsed").starts_with("Lentils"));
        assert!(matched("150 ml water or unsweetened almond milk").contains("water"));
        assert!(matched("150 g ground turkey, 99% lean, raw").contains("fat free"));
        assert!(matched("1 cup milk chocolate chips") != "Milk, whole, 3.25% milkfat, with added vitamin D");
        // cooked seitan ≈ 150 kcal per 100 g, not the 370 of dry gluten powder
        let k = kcal("150 g cooked seitan, cubed");
        assert!(k > 180.0 && k < 260.0, "{}", k);
        let k = kcal("60 g vital wheat gluten (dry, before hydrating), made into seitan");
        assert!(k > 200.0 && k < 240.0, "{}", k);
        // a 4 lb whole chicken: about 1.1 kg of meat and skin
        let r = calculate(&Recipe { ingredients: "1 whole chicken (4 lbs)".into(), ..Default::default() });
        let g = r.lines[0].grams.unwrap();
        assert!(g > 1000.0 && g < 1200.0, "{}", g);
        let r = calculate(&Recipe { ingredients: "1/2 medium cucumber, thinly sliced".into(), ..Default::default() });
        assert!(r.lines[0].grams.unwrap() > 100.0);
        let r = calculate(&Recipe { ingredients: "2 tbsp nutritional yeast".into(), ..Default::default() });
        assert!(r.lines[0].grams.unwrap() < 10.0);
    }

    #[test]
    fn recipe_weight_known_only_when_every_line_weighs() {
        let r = |ings: &str, edited: bool| Recipe { ingredients: ings.into(), servings: "2".into(), nutrition_edited: edited, ..Default::default() };
        let g = recipe_grams(&r("200 g chicken breast
100 g rice", false)).expect("both lines weigh");
        assert!((g - 300.0).abs() < 1.0, "{g}");
        assert_eq!(recipe_grams(&r("200 g chicken breast
100 g rice", true)), None, "typed by hand");
        assert!(recipe_grams(&r("200 g chicken breast
salt and pepper to taste", false)).is_some(), "a small amount is not a skipped line");
        assert_eq!(recipe_grams(&r("200 g chicken breast
3 widgets", false)), None, "a skipped line");
        assert_eq!(recipe_grams(&r("3 widgets", false)), None, "nothing counted");
    }

    #[test]
    fn common_words_match_the_food_meant() {
        let one = |line: &str| {
            let mut r = calculate_with(&[], &Recipe { ingredients: line.into(), ..Default::default() });
            r.lines.remove(0)
        };
        let sardine = "Fish, sardine, Atlantic, canned in oil, drained solids with bone";
        let (red, green) = ("Peppers, sweet, red, raw", "Peppers, sweet, green, raw");
        let black = "Spices, pepper, black";
        let (shiitake, sun_dried) = ("Mushrooms, shiitake, dried", "Tomatoes, sun-dried");
        for (line, want) in [
            ("100 g sardines", sardine),
            ("100 g sardine fillets", sardine),
            ("1 tsp sardine oil", "Oil, canola"), // as before: the alias for "oil"
            ("100 g clams", "Mollusks, clam, mixed species, raw"),
            ("1 can clams", "Mollusks, clam, mixed species, canned, drained solids"),
            ("100 g steamed clams", "Mollusks, clam, mixed species, cooked, moist heat"),
            ("1 tsp yeast", "Leavening agents, yeast, baker's, active dry"),
            ("1 tsp instant yeast", "Leavening agents, yeast, baker's, active dry"),
            ("20 g fresh yeast", "Leavening agents, yeast, baker's, compressed"),
            ("100 g artichoke hearts", "Artichoke, canned"),
            ("100 g marinated artichoke hearts", "Artichoke, marinated"),
            ("1 tsp fine, flaky sea salt", "Salt, table"),
            ("100 g smoked salmon", "Fish, salmon, chinook, smoked"),
            ("100 g salmon", "Fish, salmon, Atlantic, farmed, raw"),
            // the vegetable: plural, counted, cut up, or a named kind
            ("2 peppers", red),
            ("100 g peppers", red),
            ("1 red pepper", red),
            ("1 large pepper", red),
            ("1/2 cup diced red pepper", red),
            ("2 green peppers", green),
            ("1 green pepper, chopped", green),
            ("1 cup chopped green pepper", green),
            ("1 jalapeno pepper", "Peppers, jalapeno, raw"),
            ("2 serrano peppers", "Peppers, serrano, raw"),
            ("2 poblano peppers", "Peppers, poblano, seeded, raw"),
            ("2 banana peppers", "Pepper, banana, raw"),
            ("2 ancho peppers", "Peppers, ancho, dried"),
            ("2 thai chili peppers", "Peppers, hot chili, red, raw"),
            ("2 dried chili peppers", "Pepper, hot chili, red, sun-dried"),
            // the spice stays the spice
            ("1 tsp pepper", black),
            ("1 tsp red pepper", black),
            ("1 tsp lemon pepper", black),
            ("1 pinch pepper", black),
            ("salt and pepper", black),
            ("freshly ground pepper", black),
            ("1 tbsp cracked pepper", black),
            // dried, not the fresh food
            ("100 g dried apricots", "Apricots, dried, sulfured, uncooked"),
            ("100 g dried apples", "Apples, dried, sulfured, uncooked"),
            ("100 g dried figs", "Figs, dried, uncooked"),
            ("100 g dried cranberries", "Cranberries, dried, sweetened (Includes foods for USDA's Food Distribution Program)"),
            ("100 g dried cherries", "Cherries, tart, dried, sweetened"),
            ("100 g dried mango", "Mango, dried, sweetened"),
            ("100 g dried shiitake", shiitake),
            ("100 g dried shiitake mushrooms", shiitake),
            ("100 g dried porcini mushrooms", shiitake),
            ("100 g dried tomatoes", sun_dried),
            ("100 g sun-dried tomatoes", sun_dried),
            ("100 g sundried tomatoes", sun_dried),
        ] {
            assert_eq!(one(line).matched.as_deref(), Some(want), "{line}");
        }
        // weights: a packet of yeast, and dried foods by their own weights only
        for (line, want) in [
            ("1 packet yeast", Some(7.0)),
            ("2 packets instant yeast", Some(14.0)),
            ("1 packet (11 g) instant yeast", Some(11.0)),
            ("8 dried apricots", Some(28.0)),
            ("2 large dried figs", Some(16.8)),
            ("6 sun-dried tomatoes", Some(12.0)),
            ("6 dried shiitake mushrooms", Some(21.6)),
            ("10 dried cherries", Some(9.0)),
            ("2 poblano peppers", Some(180.0)),
            ("10 dried cranberries", None),
        ] {
            let got = one(line).grams;
            assert!(got.map(|g| (g * 10.0).round()) == want.map(|g: f32| (g * 10.0).round()), "{line}: {got:?}, want {want:?}");
        }
        assert!(one("1 package nutritional yeast").grams.is_some_and(|g| g > 100.0), "a bag of nutritional yeast is not a 7 g packet");
    }

    /// Lines a first version of the matches above got wrong.
    #[test]
    fn a_note_or_an_unknown_amount_word_does_not_change_the_food() {
        let one = |line: &str| {
            let mut r = calculate_with(&[], &Recipe { ingredients: line.into(), ..Default::default() });
            r.lines.remove(0)
        };
        let (white, black) = ("Mushrooms, white, raw", "Spices, pepper, black");
        let (dry, compressed) = ("Leavening agents, yeast, baker's, active dry", "Leavening agents, yeast, baker's, compressed");
        for (line, want) in [
            // "dried", "smoked" and "fresh" said about something else
            ("1 lb mushrooms, cleaned and dried", white),
            ("1 lb fresh mushrooms, or 1 oz dried porcini", white),
            ("4 tomatoes, washed and dried", "Tomatoes, red, ripe, raw, year round average"),
            ("1 lb cherries, rinsed and dried", "Cherries, sweet, raw"),
            ("1 lb salmon fillet, rubbed with smoked paprika", "Fish, salmon, Atlantic, farmed, raw"),
            ("2 1/4 tsp active dry yeast (or 1 cake fresh yeast)", dry),
            ("1 tsp compressed yeast", compressed),
            ("1 cake yeast", compressed),
            // amount words and pepper kinds the app does not know are left as before
            ("10 grinds pepper", black),
            ("2 shakes of pepper", black),
            ("1 TB pepper", black),
            ("1/4 teas. pepper", black),
            ("6 dried red peppers", black),
            ("2 habanero peppers", black),
            ("4 dried guajillo peppers", black),
            ("1 tsp white pepper", black),
            ("1 tsp ground pepper", black),
            // the kind of pepper is the one named
            ("2 green peppers, sautéed in hot oil", "Peppers, sweet, green, raw"),
            ("1 red pepper, diced, or a jalapeno for heat", "Peppers, sweet, red, raw"),
            ("2 grilled peppers", "Peppers, sweet, red, raw"),
            ("1 cup green pepper (chopped)", "Peppers, sweet, green, raw"),
            ("2 red chili peppers, dried", "Pepper, hot chili, red, sun-dried"),
            ("2 red chili peppers, dried and chopped", "Pepper, hot chili, red, sun-dried"),
            ("2 chili peppers, washed and dried", "Peppers, hot chili, red, raw"),
            ("1 tsp pepper, for the chicken strips", black),
            ("8 whole peppers", black),
            // "fine" is ignored only when it is all the name there is
            ("1 tsp coarse, grey sea salt", "Salt, table"),
            ("200 g fine semolina", "Flour, semolina, fine"),
            // unchanged neighbours
            ("1 tsp fish oil", "Oil, canola"),
            ("1 tsp yeast extract", "Yeast extract spread"),
            ("1 tsp nutritional yeast", dry),
        ] {
            assert_eq!(one(line).matched.as_deref(), Some(want), "{line}");
        }
        for (line, want) in [
            ("1 packet active dry yeast (or 1 cube fresh yeast)", Some(7.0)),
            ("2 large ancho peppers", Some(34.0)),
            ("1 large red chili pepper", Some(45.0)),
            ("4 small dried red chili peppers", Some(2.0)),
            ("2 large jalapeno peppers", Some(28.0)),
            ("2 serrano peppers", Some(12.2)),
            ("1 poblano", Some(90.0)),
            ("3 jalapenos, or 1 poblano", Some(42.0)),
            ("1 onion (or 1 poblano)", Some(110.0)),
            ("1 cup dried shiitake mushrooms", None),
            ("4 slices jalapeno peppers", Some(20.8)),
            ("1 packet dried mushrooms", None),
            ("1 jar sun-dried tomatoes", None),
            // a seeded hot pepper keeps its own kind's weight
            ("1 jalapeno, seeded", Some(14.0)),
            ("2 jalapenos, seeded and minced", Some(28.0)),
            ("1 serrano, seeded", Some(6.1)),
            ("2 green chiles, seeded", Some(28.0)),
            // a piece or slice of a dried food is its own, never a guess
            ("6 pieces dried apricots", Some(21.0)),
            ("12 dried apple slices", Some(76.8)),
            ("10 pieces dried mango", None),
            ("4 dried mango slices", None),
            ("1 handful dried cranberries", Some(30.0)),
        ] {
            let got = one(line).grams;
            assert!(got.map(|g| (g * 10.0).round()) == want.map(|g: f32| (g * 10.0).round()), "{line}: {got:?}, want {want:?}");
        }
        assert_eq!(one("1 cup dried shiitake mushrooms").note, "No amount to weigh");
    }

    #[test]
    fn a_food_in_a_liquid_is_the_food_not_the_liquid() {
        let food = |line: &str| calculate_with(&[], &Recipe { ingredients: line.into(), ..Default::default() }).lines[0].matched.clone().unwrap_or_default();
        for (line, want) in [
            ("1 can tuna in water", "Fish, tuna, light, canned in water, drained solids"),
            ("100g tuna in spring water", "Fish, tuna, light, canned in water, drained solids"),
            ("1 can tuna in water or olive oil", "Fish, tuna, light, canned in water, drained solids"),
            ("1 can tuna in olive oil", "Fish, tuna, light, canned in oil, drained solids"),
            ("200 g white tuna in water", "Fish, tuna, white, canned in water, drained solids"),
            ("200 g white tuna in oil", "Fish, tuna, white, canned in oil, drained solids"),
            ("400 g chickpeas in water, drained", "Chickpeas (garbanzo beans, bengal gram), mature seeds, canned, drained, rinsed in tap water"),
            ("1 can salmon in water", "Fish, salmon, pink, canned, drained solids"),
            ("1 tin sardines in olive oil", "Fish, sardine, Atlantic, canned in oil, drained solids with bone"),
            ("1 tin sardines in tomato sauce", "Fish, sardine, Pacific, canned in tomato sauce, drained solids with bone"),
            ("1 can clams in juice", "Mollusks, clam, mixed species, canned, drained solids"),
            ("100 g sun-dried tomatoes in oil", "Tomatoes, sun-dried, packed in oil, drained"),
            ("1 can tomatoes in juice", "Tomatoes, red, ripe, canned, packed in tomato juice"),
            ("1 can pineapple chunks in juice", "Pineapple, canned, juice pack, drained"),
            ("1 jar roasted peppers in oil", "Peppers, sweet, red, canned, solids and liquids"),
            ("100 g jalapeno peppers in vinegar", "Peppers, jalapeno, canned, solids and liquids"),
            ("2 chipotle peppers in adobo sauce", "Peppers, hot chili, red, canned, excluding seeds, solids and liquids"),
            ("100 g peaches in juice", "Peaches, canned, juice pack, solids and liquids"),
            ("100 g pears in syrup", "Pears, canned, heavy syrup, drained"),
            ("1 can mandarin oranges in juice", "Tangerines, (mandarin oranges), canned, juice pack"),
            ("200 g tofu packed in water", "Tofu, raw, firm, prepared with calcium sulfate"),
            // soaked, cooked or with an amount of liquid: not the canned food
            ("1 cup lentils soaked in water", "Lentils, raw"),
            ("1 cup chickpeas in 4 cups water", "Chickpeas (garbanzo beans, bengal gram), mature seeds, raw"),
            ("2 salmon fillets in olive oil", "Fish, salmon, Atlantic, farmed, raw"),
            ("2 tbsp cornstarch dissolved in water", "Cornstarch"),
            ("2 tbsp cornstarch in 2 tbsp water", "Cornstarch"),
            ("2 eggs lightly beaten in milk", "Egg, whole, raw, fresh"),
            ("2 slices bread soaked in milk", "Bread, whole-wheat, commercially prepared"),
            ("100 g chicken in broth", "Chicken, broilers or fryers, meat and skin, raw"),
            // no food for it: unmatched, never the liquid (or a dried one)
            ("1 can water chestnuts in water", ""),
            ("1 can lychees in syrup", ""),
            ("100 g roasted peppers in marinade", ""),
            ("100 g roasted peppers in broth", ""),
            ("1 tbsp tamarind paste in water", ""),
            ("1 tbsp anchovy paste in oil", ""),
            // the whole name already found the food: left as it was
            ("1 can peaches in light syrup", "Peaches, canned, light syrup pack, solids and liquids"),
            ("1 can strawberries in syrup", "Strawberries, canned, heavy syrup pack, solids and liquids"),
            ("1 can pineapple rings in syrup", "Pineapple, canned, light syrup pack, solids and liquids"),
            ("1 can pear slices in syrup", "Pears, canned, heavy syrup, drained"),
            ("2 lb pork ribs in sauce", "Pulled pork in barbecue sauce"),
            // shapes, mixed liquids and drained wording
            ("1 can pineapple rings in juice", "Pineapple, canned, juice pack, drained"),
            ("100 g red peppers in red wine vinegar", "Peppers, sweet, red, canned, solids and liquids"),
            ("100 g sundried tomatoes in oil", "Tomatoes, sun-dried, packed in oil, drained"),
            ("200 g tuna in water or brine", "Fish, tuna, light, canned in water, drained solids"),
            ("200 g chicken in butter sauce", "Chicken, broilers or fryers, meat and skin, raw"),
            ("1 cup cashews soaked in warm water", "Nuts, cashew nuts, raw"),
            ("1 can peaches in water", "Peaches, canned, water pack, solids and liquids"),
            // out of a tin or jar: never the dry pulse or grain
            ("1 tin lentils in water", "Lentils, mature seeds, cooked, boiled, without salt"),
            ("1 tin lentils in vegetable stock", "Lentils, mature seeds, cooked, boiled, without salt"),
            ("1 can green lentils in water", "Lentils, mature seeds, cooked, boiled, without salt"),
            ("400g tin spaghetti in tomato sauce", "Pasta, cooked, enriched, without added salt"),
            // the spice, the vegetable, a sauce that is the food, and soaking times
            ("1 tsp black pepper in oil", "Spices, pepper, black"),
            ("1 tsp red pepper flakes in olive oil", "Spices, pepper, red or cayenne"),
            ("1 chipotle pepper in adobo sauce", "Peppers, hot chili, red, canned, excluding seeds, solids and liquids"),
            ("2 chipotles in adobo sauce", "Peppers, hot chili, red, canned, excluding seeds, solids and liquids"),
            ("2 tbsp soy sauce mixed in 2 tbsp water", "Soy sauce made from soy and wheat (shoyu)"),
            ("1 cup chickpeas soaked overnight in water", "Chickpeas (garbanzo beans, bengal gram), mature seeds, raw"),
            ("1 cup rice soaked for 30 minutes in water", "Rice, white, long-grain, regular, raw, enriched"),
            ("2 cups chickpeas cooked in water", "Chickpeas (garbanzo beans, bengal gram), mature seeds, cooked, boiled, without salt"),
            // "or", look-alike nouns and nuts
            ("2 tbsp white or brown sugar dissolved in water", "Sugars, granulated"),
            ("1 lb chipotle chicken in adobo sauce", "Chicken, broilers or fryers, meat and skin, raw"),
            ("1 jar oil cured olives in brine", ""),
            ("1 jar pine nuts in oil", "Nuts, pine nuts, raw"),
            ("1 tin chickpeas for hummus in water", "Chickpeas (garbanzo beans, bengal gram), mature seeds, canned, drained, rinsed in tap water"),
            ("1 tin lentils in 200 ml stock", "Lentils, mature seeds, cooked, boiled, without salt"),
            ("1 cup rice toasted in oil", "Rice, white, long-grain, regular, raw, enriched"),
            ("2 cups rice cooked in 4 cups water", "Rice, white, long-grain, regular, raw, enriched"),
            ("1 jar nuts in syrup", "Toppings, nuts in syrup"),
            ("100 g fresh lychees in syrup", ""),
            // not a food in a liquid
            ("1 lemon cut in half for juice", "Lemon juice, raw"),
            ("1 cup water", "Beverages, water, tap, drinking"),
            ("1 cup olive oil", "Oil, olive, salad or cooking"),
            ("200 ml juice from tuna in water", "Beverages, water, tap, drinking"),
            ("4 bone in pork chops", "Pork, loin, sirloin chop, bone-in, lean, raw"),
        ] {
            assert_eq!(food(line), want, "{line}");
        }
    }

    #[test]
    fn a_word_about_salt_does_not_make_a_food_a_pinch() {
        let one = |line: &str| {
            let r = calculate_with(&[], &Recipe { ingredients: line.into(), ..Default::default() });
            (r.lines[0].note.clone(), r.skipped)
        };
        for line in [
            "salt", "sea salt", "kosher salt, plus more", "garlic salt", "salt and pepper", "salt & pepper", "salt/pepper", "salt+pepper",
            "pepper and salt", "salt or pepper", "salt and freshly ground black pepper", "salt for the pasta water", "salt, as needed",
            "salt (to season)", "cooking spray", "sea salts",
            // a salted line that is only water or ground pepper
            "salted water", "salt water", "lightly salted water", "salted boiling water", "boiling salted water", "large pot of salted water",
            "generously salted water", "water, salted", "boiling water, salted", "water with salt", "salt pepper", "salt n pepper",
            "salt - pepper", "salt; pepper", "salt freshly ground black pepper", "pepper (and salt)", "pepper, salt",
            // salted water the matcher files under something else
            "salt water for boiling", "lightly salted water for boiling", "lightly salted boiling water for blanching", "water for salting, for the pasta",
            // each of these words splits the name
            "salt & sugar", "salt/sugar", "salt+sugar", "salt and sugar", "salt or lemon juice", "salt for the potatoes",
            "salt to season the chicken", "salt plus lemon juice", "salt with lemon juice", "salt divided", "sea salt crushed",
            "salt preferably kosher",
        ] {
            assert_eq!(one(line), ("Small amount, not counted".to_string(), 0), "{line}");
        }
        for line in [
            "unsalted butter", "salted butter", "butter, unsalted", "butter (unsalted)", "unsalted butter, softened", "salted peanuts",
            "salt pork", "salt beef", "salt fish", "low-salt soy sauce", "salt-free butter", "butter, salt free",
            "peanut butter (no added salt)", "tomatoes no added salt", "tomatoes without salt", "tomatoes w/o salt", "soy sauce low salt",
            "chicken stock reduced salt", "chicken stock low in salt", "spinach, cooked in salted water", "salted egg yolks",
            "butter or unsalted margarine", "tuna in salt water", "pork in salted water", "spinach cooked in salted water", "salted peppers",
            "salted peppers.", "capers in sea salt",
        ] {
            assert_eq!(one(line), ("No amount to weigh".to_string(), 1), "{line}");
        }
        // the word list for small amounts is separate, and a weighed line is counted as before
        assert_eq!(one("unsalted butter, to taste"), ("Small amount, not counted".to_string(), 0));
        let r = calculate_with(&[], &Recipe { ingredients: "100 g unsalted butter".into(), ..Default::default() });
        assert_eq!((r.counted, r.skipped, r.lines[0].grams), (1, 0, Some(100.0)));
        // a My Food with no amount: salt flakes and salt crystals are salt
        for name in ["Zqx salt flakes", "Zqx salt crystals"] {
            let mine = MyFood { name: name.into(), serving_g: 1.0, ..Default::default() };
            let r = calculate_with(&[mine], &Recipe { ingredients: name.into(), ..Default::default() });
            assert_eq!((r.lines[0].note.as_str(), r.skipped), ("Small amount, not counted", 0), "{name}");
        }
    }

    #[test]
    fn a_saved_food_keeps_only_a_real_barcode() {
        let _turn = my_foods_test_lock();
        // odd names: save_my_food sets the estimator's global My Foods, which other tests share
        let mut lib = Library::default();
        save_my_food(&mut lib, MyFood { name: "Zqx tofu".into(), serving_g: 85.0, barcode: " 196633823717 ".into(), ..Default::default() });
        assert_eq!(lib.my_foods[0].barcode, "196633823717");
        // a replacement by name from a file with no barcode keeps it
        save_my_food_from_file(&mut lib, MyFood { name: "zqx TOFU".into(), serving_g: 90.0, ..Default::default() });
        assert_eq!((lib.my_foods.len(), lib.my_foods[0].serving_g, lib.my_foods[0].barcode.as_str()), (1, 90.0, "196633823717"));
        // the form saving it with an empty barcode removes it
        let id = lib.my_foods[0].id;
        save_my_food(&mut lib, MyFood { id, name: "Zqx tofu".into(), serving_g: 90.0, ..Default::default() });
        assert_eq!(lib.my_foods[0].barcode, "");
        // digits that don't add up, or a UPC-E nobody expanded, are dropped rather than blocking the save
        for bad in ["196633823718", "04252614", "tofu"] {
            save_my_food(&mut lib, MyFood { name: "Zqx bar".into(), serving_g: 60.0, barcode: bad.into(), ..Default::default() });
            assert_eq!(lib.my_foods.iter().find(|f| f.name == "Zqx bar").unwrap().barcode, "", "{bad}");
        }
    }

    #[test]
    fn renaming_a_my_food_keeps_the_old_name_as_an_alias() {
        let _turn = my_foods_test_lock();
        // odd names: save_my_food sets the estimator's global My Foods, which other tests share
        let mut lib = Library::default();
        save_my_food(&mut lib, MyFood { name: "Zxq whey".into(), serving_g: 31.0, ..Default::default() });
        let id = lib.my_foods[0].id;
        save_my_food(&mut lib, MyFood { id, name: "Zxq vanilla whey".into(), aliases: "zxqalias".into(), serving_g: 31.0, ..Default::default() });
        assert_eq!((lib.my_foods[0].name.as_str(), lib.my_foods[0].aliases.as_str()), ("Zxq vanilla whey", "zxqalias, Zxq whey"));
        let kept = lib.my_foods[0].aliases.clone();
        save_my_food(&mut lib, MyFood { id, name: "Zxq vanilla whey".into(), aliases: kept.clone(), serving_g: 31.0, ..Default::default() });
        assert_eq!(lib.my_foods[0].aliases, "zxqalias, Zxq whey", "saving again adds nothing");
        save_my_food(&mut lib, MyFood { id, name: "ZXQ VANILLA WHEY".into(), aliases: kept, serving_g: 31.0, ..Default::default() });
        assert_eq!(lib.my_foods[0].aliases, "zxqalias, Zxq whey", "a case change is not a rename");
        set_my_foods(&[]);
    }
}
