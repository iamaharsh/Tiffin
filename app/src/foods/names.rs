//! Plain names for the bundled foods. The databases write "Chicken, broilers or fryers, breast, meat only, cooked,
//! fried"; the app says "Fried chicken breast". The database name stays the food's identity (ids, the recipe estimator);
//! this is only what is shown and ranked. UK and restaurant dishes are already named in the table (tools/build_foods.py).
//!
//! shortcut: word lists read the comma parts of a name, so an unlisted part lands in brackets ("Pasta (corn)");
//! add the word to a list below when one reads badly.

use crate::ingredients;
use crate::nutrition::DbFood;

/// What the window shows for a bundled food, and the words the search ranks it by.
pub(crate) struct Plain {
    pub label: String,
    /// every word of the label
    pub words: Vec<String>,
    /// the words outside the trailing brackets: what the food is
    pub core: Vec<String>,
    /// the words of the food itself ("rice" in "White rice")
    pub head: Vec<String>,
    /// words naming an odd part of an animal ("neck")
    pub odd: Vec<String>,
    /// how many details the brackets hold ("no skin")
    pub details: usize,
    /// how many "not specified" marks the name has: the database's own pick for someone who didn't say
    pub generic: u8,
    /// a restaurant or fast-food dish: it comes after an equally good plain one
    pub eatery: bool,
}

/// Whole phrases the databases write their own way, and how the app says them. Replaced before anything is read.
const PHRASES: &[(&str, &str)] = &[
    ("Yogourt (yogurt)", "Yogurt"), ("fat free (skim)", "skim"), ("reduced fat (2%)", "2%"), ("low fat (1%)", "1%"),
    ("meat, skin, giblets and neck", "meat and skin and giblets and neck"), ("canned in ", "canned, in "),
    (", prepared with calcium sulfate and magnesium chloride (nigari)", ""), (", prepared with calcium sulfate", ""),
    (", prepared with nigari", ""), (", prepared with tap water", ""), ("prepared with water", "made with water"),
    ("Chicken or turkey, breaded, fried, ", "Fried chicken or turkey "), ("Lettuce, salad", "Lettuce salad"),
    (", with or without other vegetables", ""), (" with assorted vegetables including tomatoes and/or carrots", " with vegetables"),
    (" with assorted vegetables excluding tomatoes and carrots", " with vegetables"),
    ("Indian, bread, chapati or roti", "Roti or chapati"), ("Bread, chapati or roti", "Roti or chapati"),
    ("Bread, chappatti or roti", "Roti or chapati"), ("Macaroni or noodles with cheese", "Macaroni and cheese"),
    ("Nutrition bar or meal replacement bar", "Protein or nutrition bar"), ("southern))", "southern)"),
    (", fresh or raw, including citrus fruits, no dressing", ""), (", fresh or raw, excluding citrus fruits, no dressing", ""),
    ("cooked, scrambled or omelet", "cooked, scrambled"),
    ("Egg, chicken, Western omelet, with peppers, onion and ham", "Western omelet with peppers, onion, and ham"),
    ("Egg, chicken, Spanish omelet, with onion, peppers, tomatoes and mushrooms", "Spanish omelet"),
    // wording from the shelves of the databases that a child would not follow
    ("Leavening agents, ", ""), ("Leavening agent, ", ""), ("Formulated bar, ", "Nutrition bar, "), ("Formulated Bar, ", "Nutrition bar, "), ("processed product", "processed"),
    (" -- water added", ", with water added"), ("composite of trimmed leg, loin, shoulder, and spareribs, (includes cuts to be cured)", "composite of cuts"),
    ("ready-to-bake / fry", "ready to bake or fry"), ("hamburger / hot dog", "hamburger or hot dog"), ("bars / chips", "bars or chips"),
    ("20% butter / 80% canola oil", "20% butter and 80% canola oil"),
    // a maker's name or a long list that says nothing to a child, said once and plainly
    ("MARS SNACKFOOD US, ", ""), ("Nabisco, Nabisco ", "Nabisco "), ("Keebler, Keebler ", "Keebler "), ("America's Beef Roast, ", ""), ("Aust. marble score ", "marbling "),
    ("Cheese, pasteurized process cheese food or product, ", "Cheese, processed, "), ("Cheese, pasteurized process, ", "Cheese, processed, "),
    ("Cheese food, pasteurized process, ", "Cheese food, "), ("Cheese spread, pasteurized process, ", "Cheese spread, "),
    ("Cheese product, pasteurized process, ", "Cheese product, "),
    ("diluted with 3 volume water without added ascorbic acid", "made with water"), ("diluted with 3 volume water", "made with water"),
    ("Restaurant, Chinese, fried rice, without meat", "Fried rice without meat (Chinese restaurant)"), ("Restaurant, Latino, tamale, pork", "Pork tamale (Latino restaurant)"),
    ("Restaurant, Latino, pupusas con frijoles (pupusas, bean)", "Bean pupusas (Latino restaurant)"),
    ("Restaurant, Chinese, sweet and sour pork", "Sweet and sour pork (Chinese restaurant)"),
    ("Meatless, ", "Meatless "), (", contains caffeine", ", with caffeine"), ("Pasteurized Process ", "Processed "), ("flavoued", "flavoured"), (", no bake", ", no-bake"), ("whiskey sour, prepared from item 14028", "whiskey sour"),
    ("GEROLSTEINER BRUNNEN GmbH & Co. KG (Gerolsteiner), ", "Gerolsteiner, "), ("GEROLSTEINER BRUNNEN GmbH & Co. KG,Gerolsteiner ", "Gerolsteiner, "),
    ("with starch item, vegetable", "with starch and vegetable"), (", gravy and other components reported separately", ""),
    ("Chicken or turkey fricassee, with sauce, no potatoes, potatoes reported separately, Puerto Rican style", "Puerto Rican style chicken or turkey fricassee, with sauce, no potatoes"),
    ("Luncheon meat, pork, ham, and chicken, minced, canned, reduced sodium, added ascorbic acid, includes SPAM, 25% less sodium", "Luncheon meat (pork, ham and chicken), canned, reduced sodium"),
    ("soy (partially hydrogenated), cottonseed, and soy, principal use flaky pastries", "for flaky pastries"),
    ("Chicken nuggets, macaroni in cheese sauce, corn in a seasoned sauce and chocolate pudding, frozen", "Chicken nuggets meal (macaroni and cheese, corn, chocolate pudding), frozen"),
    ("Bread, 'fry bread', made with lard (Navajo)", "Fry bread, made with lard (Navajo)"), ("Other vegetables as ingredient in omelet", "Vegetables as omelet filling"),
    ("made with sour cream and/or buttermilk and oil", "sour cream based"), ("Syrups, table blends, corn, refiner, and sugar", "Corn and sugar table syrup"),
    ("Turnover, chicken- or turkey-, and vegetable-filled, ", "Turnover (chicken or turkey and vegetables), "),
    ("JIMMY DEAN, Sausage, Egg, and Cheese Breakfast Biscuit, frozen, unprepared", "Breakfast biscuit with sausage, egg and cheese (Jimmy Dean), frozen"),
    // frozen treats: "juice type" and "ice type" mean nothing to a child
    ("Frozen novelties, ice type, sugar free, orange, cherry, and grape POPSICLE pops", "Popsicle ice pops, sugar free (orange, cherry or grape)"),
    ("Frozen novelties, ice type, pop", "Ice pop"), ("Frozen novelties, ice type, ", "Ice pop, "), ("Frozen novelties, juice type, ", "Frozen juice pop, "),
    ("Frozen novelties, ice cream type, ", "Ice cream bar, "), ("Frozen novelties, fruit and juice bars", "Frozen fruit and juice bars"),
    ("Frozen novelties, No Sugar Added, FUDGSICLE pops", "Fudgsicle pops, no sugar added"), ("Frozen novelties, No Sugar Added CREAMSICLE Pops", "Creamsicle pops, no sugar added"),
    ("Frozen novelties, Sugar Free, CREAMSICLE Pops", "Creamsicle pops, sugar free"),
    ("THE COCA-COLA COMPANY, ", ""), (", fortified with vitamins B6 and B12", ""), ("pre-lightened and pre-sweetened", "lightened and sweetened"),
    ("Seven-layer salad, lettuce salad made with a combination of onion, celery, green pepper, peas, mayonnaise, cheese, eggs, and/or bacon", "Seven-layer salad"),
    ("soybean and partially hydrogenated soybean", "soybean"),
    (",, ", ", "),
];

/// Parts that say nothing a person logging a meal needs.
const DROP: &[&str] = &[
    "broilers or fryers", "broiler", "choice", "select", "prime", "imported", "domestic", "new zealand", "australian",
    "composite of trimmed retail cuts", "composite cuts", "year round average", "mature seeds",
    "enriched", "unenriched", "fortified", "not fortified", "fluid", "commercial", "commercially prepared",
    "commercially", "prepared", "ready-to-serve", "ready-to-eat", "ready to eat", "ready-to-heat", "heated", "unheated",
    "regular", "plain", "boneless", "bone-in", "lip-on", "lip off", "solids and liquids", "solids and liquid",
    "drained solids", "drained", "drained and rinsed", "shelf stable", "shelf-stable", "fresh", "dry heat",
    "moist heat", "with salt", "with salt added", "salt added", "sodium added", "salad or cooking",
    "variety meats and by-products", "mixed species", "flesh and skin", "with skin", "peel eaten", "prepared skinless",
    "for use on a sandwich", "for use with vegetables", "from other sources", "prepared from recipe",
    "prepared-from-recipe", "regular or quick", "regular and quick", "microwaved", "fat added", "separable lean and fat",
    "lean and fat", "lean and fat eaten", "made from home recipe or purchased at a bakery",
    "made from home recipe or purchased at bakery", "meat", "from restaurant or fast food",
    "from restaurant / fast food", "from fast food / restaurant", "fast food / restaurant", "school", "school lunch",
    "salt added in processing", "salt not added in processing", "oven-heated", "as purchased", "home-prepared",
    "as ingredient", "in skin", "cooked in skin", "flesh", "100%",
    // how thick a pizza's crust is changes little
    "thin crust", "medium crust", "thick crust",
    // where an animal or a plant came from, how it was sold, what was added to it
    "indigenous", "domesticated", "composite of cuts", "retail parts", "tom", "hen", "young tom", "young hen",
    "extruded", "made from any kind of meat", "water added", "niacin", "pantothenic acid", "riboflavin", "thiamin",
    "zinc", "iron", "calcium", "caffeine", "phosphorus", "potassium", "sodium", "a", "c", "d", "e", "b2", "b3", "b6", "b12",
    "common", "bone in", "heel on", "young duckling", "duckling", "white pekin", "pekin", "leaf",
    // the grade of beef, the can's pack, "other" for the survey's cereals and candy, and the databases' "not said" notes
    "usda choice", "usda select", "usda prime", "regular pack", "other", "not specified", "not further specified",
];

/// Parts of an animal that are not what "chicken" means: ranked lower unless asked for.
const ODD_PARTS: &[&str] = &["skin", "back", "neck", "giblets", "tail", "feet", "gizzard", "heart", "tongue", "brain", "kidneys", "kidney", "tripe", "lungs", "spleen"];

/// Fish whose name alone does not say it is a fish.
const ODD_FISH: &[&str] = &["spot", "drum", "pout", "cusk", "ling", "scup"];

/// The fat something was cooked in changes little and nobody remembers it: these read as the dish without it.
const FATS: &[(&str, &str)] = &[
    ("fried with animal fat or meat drippings", "fried"), ("fried with cooking spray", "fried"), ("fried with margarine", "fried"),
    ("fried with butter", "fried"), ("fried with oil", "fried"), ("cooked with butter or margarine", "cooked"),
    ("cooked with oil", "cooked"), ("made with animal fat or meat drippings", "fat added"), ("made with cooking spray", "fat added"),
    ("made with margarine", "fat added"), ("made with butter", "fat added"), ("made with oil", "fat added"),
];

/// Parts that describe the food and so go in front of it.
const ADJECTIVES: &[&str] = &[
    "white", "brown", "wild", "black", "red", "green", "yellow", "sweet", "sour", "greek", "whole wheat", "whole-wheat",
    "whole grain", "whole-grain", "multigrain", "gluten free", "gluten-free", "nonfat", "fat free", "low fat",
    "reduced fat", "light", "unsweetened", "sweetened", "sugar free", "sugar-free", "diet", "reduced sodium",
    "low sodium", "reduced sugar", "low calorie", "decaffeinated", "caffeine free", "instant", "meatless", "vegetarian", "no-bake",
    "iced", "hot", "ground", "cured", "sliced", "chopped", "shredded", "condensed", "evaporated",
    "lactose free", "skim", "2%", "1%", "salted", "english", "atlantic", "pacific", "farmed", "ripe", "flavored",
    "fruit flavored", "chocolate flavored", "extra firm", "firm", "soft", "silken", "nonalcoholic", "carbonated",
    "whole milk", "unroasted", "seasoned", "hard", "chewy", "crunchy", "canadian", "grass-fed", "swiss",
];

/// Cooking words, and what each is called.
const METHODS: &[(&str, &str)] = &[
    ("fried", "fried"), ("pan-fried", "fried"), ("pan fried", "fried"), ("deep fried", "fried"), ("deep-fried", "fried"),
    ("baked", "baked"), ("baked or broiled", "baked"), ("broiled", "broiled"), ("pan-broiled", "broiled"),
    ("roasted", "roasted"), ("fast roasted", "roasted"), ("oil roasted", "roasted"), ("dry roasted", "dry roasted"),
    ("honey roasted", "honey roasted"), ("grilled", "grilled"), ("grilled without sauce", "grilled"),
    ("rotisserie", "rotisserie"), ("boiled", "boiled"), ("boiled or poached", "boiled"), ("boiled or steamed", "boiled"),
    ("steamed", "steamed"), ("steamed or boiled", "steamed"), ("poached", "poached"), ("stewed", "stewed"),
    ("braised", "braised"), ("simmered", "simmered"), ("sauteed", "sauteed"), ("toasted", "toasted"),
    ("smoked", "smoked"), ("pickled", "pickled"), ("breaded", "breaded"), ("breaded and fried", "fried"), ("mashed", "mashed"),
    ("scalloped", "scalloped"), ("scrambled", "scrambled"), ("candied", "candied"), ("brewed", "brewed"),
];

/// Database headings that are only a shelf: the food is the next part ("Nuts, almonds" is "Almonds").
const SHELVES: &[&str] = &[
    "beverages", "beverage", "snacks", "snack", "candies", "sweets", "nuts", "seeds", "spices", "game meat", "alcoholic beverage", "alcohol",
    "fish", "crustaceans", "mollusks", "grains", "dessert", "desserts", "frozen novelties", "frozen entree",
    "cereals ready-to-eat", "cereals", "carbonated drinks", "plant-based beverage", "fast foods", "restaurant",
    "indian", "mexican",
];

/// Headings whose next part says which kind, and reads in front ("Cheese, Cheddar" is "Cheddar cheese").
const KINDS: &[&str] = &[
    "cheese", "bread", "cookie", "cookies", "soup", "pie", "cake", "oil", "vegetable oil", "juice", "tea", "coffee",
    "sauce", "salad dressing", "muffin", "muffins", "bagel", "roll", "rolls", "pizza", "pasta", "cereal", "yogurt",
    "milk", "ice cream", "ice creams", "candy", "crackers", "cracker", "pancakes", "waffle", "waffles", "pudding",
    "puddings", "beans", "flour", "gravy", "syrup", "syrups", "vinegar", "butter", "sugar", "sugars", "pretzels",
    "popcorn", "squash", "peppers", "mushroom", "mushrooms", "lettuce", "cabbage", "drink", "juice drink", "cream",
    "sausage", "noodles", "salt", "margarine", "wine", "salad", "stew", "honey", "rice", "chips", "deli-meat",
    "candy bar", "granola bars",
];

/// Animals: their cuts and parts read after the name ("Chicken, breast" is "Chicken breast").
const MEATS: &[&str] = &[
    "beef", "pork", "lamb", "veal", "chicken", "turkey", "duck", "goose", "ham", "venison", "bison", "emu", "ostrich",
    "chicken or turkey", "caribou", "moose", "elk", "goat", "rabbit", "deer", "antelope", "bear", "boar", "horse",
    "beaver", "muskrat", "squirrel", "raccoon", "opossum", "porcupine", "walrus", "seal", "whale",
];

/// Cuts that close a meat's name ("Beef ribeye steak").
const CUTS_LAST: &[&str] = &["steak", "roast", "chop", "chops", "ribs"];

/// Coffee drinks the database files under "Coffee": their own name is the plain one.
const COFFEES: &[&str] = &["latte", "iced latte", "cappuccino", "cafe mocha", "iced cafe mocha", "macchiato", "espresso"];

/// Head words that keep their capital when something is put in front of them.
const PROPER: &[&str] = &["french", "swiss", "italian", "greek", "english", "chinese", "mexican", "spanish", "brussels", "caesar", "boston", "swedish", "german", "canadian", "salisbury", "hawaiian", "belgian", "danish", "polish", "indian", "thai", "japanese", "korean", "cuban", "puerto", "benedict"];

/// The comma parts of a name, commas inside brackets kept.
fn parts(name: &str) -> Vec<&str> {
    let (mut out, mut depth, mut from) = (vec![], 0i32, 0);
    for (i, c) in name.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth <= 0 => {
                out.push(name[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    out.push(name[from..].trim());
    out.retain(|p| !p.is_empty());
    out
}

/// `part` without its explaining brackets; a brand or a place stays ("(McDonalds)").
fn unbracket(part: &str) -> String {
    let (mut out, mut rest) = (String::new(), part);
    while let Some(open) = rest.find('(') {
        out.push_str(&rest[..open]);
        let inner = &rest[open + 1..];
        let close = inner.find(')').unwrap_or(inner.len());
        let text = &inner[..close];
        if text.starts_with(char::is_uppercase) && !text.starts_with("Includes") {
            out.push_str(&format!("({text})"));
        }
        rest = inner.get(close + 1..).unwrap_or("");
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What one comma part is.
enum Role {
    Drop,
    /// raw, dry, canned, frozen: first in the name
    State(&'static str),
    Method(&'static str),
    Cooked,
    Raw,
    Coated,
    /// batter or flour on something fried
    Batter,
    Skin,
    NoSkin,
    Adjective(String),
    /// read straight after the food: "with cheese"
    With(String),
    /// in brackets at the end: "no skin", "fast food"
    Note(String),
    Noun(String),
}

/// What the part `text` (brackets already handled) is.
fn role(text: &str) -> Role {
    let low = text.to_lowercase();
    let s = low.as_str();
    let note = |n: &str| Role::Note(n.to_string());
    if DROP.contains(&s)
        || s.starts_with("ns as to")
        || s == "nfs"
        || s.ends_with(" nfs")
        || s.starts_with("unspecified")
        || s.ends_with(" unspecified")
        || s.starts_with("or ")
        || s.starts_with("all ")
        || s.starts_with("trimmed to")
        || s.starts_with("includes ")
        || s.ends_with(" trim")
        || s.starts_with("with added ")
        || s.starts_with("added ")
        || s.starts_with("assorted brands")
        || s.starts_with("nfsmi recipe")
        || s.starts_with("vitamins ")
        || s.starts_with("vitamin ") && s.len() <= 11
        || s.starts_with(|c: char| c.is_ascii_digit()) && s.ends_with("steak")
        || (s.ends_with("added") || s.starts_with("without added")) && (s.contains("vitamin") || s.contains("calcium"))
    {
        return Role::Drop;
    }
    if let Some(&(_, m)) = METHODS.iter().find(|m| m.0 == s) {
        return Role::Method(m);
    }
    match s {
        "cooked" => return Role::Cooked,
        "raw" => return Role::Raw,
        "coated" => return Role::Coated,
        "batter" | "batter dipped" | "flour coated" => return Role::Batter,
        "1% fat" => return Role::Adjective("1%".into()),
        "2% fat" => return Role::Adjective("2%".into()),
        "no added fat" => return note("no added fat"),
        "no dressing" => return note("no dressing"),
        "dry mix" => return note("dry mix"),
        "homemade" => return note("homemade"),
        "home recipe" => return note("home recipe"),
        "whole wheat thin crust" | "whole wheat thick crust" => return note("whole wheat"),
        "gluten-free thin crust" | "gluten-free thick crust" => return note("gluten free"),
        "canned" => return Role::State("canned"),
        "frozen" => return Role::State("frozen"),
        "dried" | "dehydrated" | "freeze-dried" => return Role::State("dried"),
        "dry" => return Role::State("dry"),
        "uncooked" | "unprepared" => return Role::State("uncooked"),
        "skin eaten" | "skin / coating eaten" | "coating eaten" => return Role::Skin,
        "skin not eaten" | "skin / coating not eaten" | "skinless" | "without skin" | "meat only" => return Role::NoSkin,
        "separable lean only" | "lean only eaten" | "lean" | "lean only" => return note("lean only"),
        "separable fat" | "separable fat only" => return note("fat only"),
        "composite of separable fat" => return note("fat only, mixed cuts"),
        // powder and concentrate come in two states with very different calories: say which
        "reconstituted" => return note("mixed with water"),
        "not reconstituted" => return note("not mixed with water"),
        "immature seeds" => return note("green"),
        "without salt" | "without added salt" | "unsalted" | "no salt added" => return note("unsalted"),
        "peel not eaten" => return note("no peel"),
        "from fast food" | "fast food" => return note("fast food"),
        "from restaurant" | "restaurant prepared" => return note("restaurant"),
        "restaurant" => return note("restaurant"),
        "lowfat" => return Role::Adjective("low fat".into()),
        "2% milkfat" => return Role::Adjective("2%".into()),
        "1% milkfat" => return Role::Adjective("1%".into()),
        "3.25% milkfat" => return Role::Drop,
        "nonfat milk" => return Role::Adjective("nonfat".into()),
        "low fat milk" => return Role::Adjective("low fat".into()),
        "light meat" => return Role::Noun("white meat".into()),
        "skin only" => return Role::Noun("skin".into()),
        _ => {}
    }
    // the word lists below read lower case only: "On Track" is a brand
    let starts = |ways: &[&str]| ways.iter().any(|p| text.starts_with(p));
    if s.starts_with("meat and skin") {
        Role::Skin
    } else if s.starts_with("cooked from ") {
        Role::Cooked
    } else if s.starts_with("from ") {
        Role::Drop
    } else if ADJECTIVES.contains(&s) || s.ends_with("-based") {
        Role::Adjective(text.to_string())
    } else if starts(&["with ", "and ", "on ", "topped ", "cooked "]) {
        Role::With(text.to_string())
    } else if let Some(missing) = text.strip_prefix("no ").or_else(|| text.strip_prefix("without ")) {
        // "no cheese" is a different food, so it is part of the name, not a bracket
        Role::With(format!("with no {missing}"))
    } else if let Some(x) = ["flavors other than ", "flavours other than ", "flavors not ", "flavours not "].iter().find_map(|p| s.strip_prefix(p)) {
        Role::Note(format!("not {x} flavor"))
    } else if let Some(x) = s.strip_prefix("other than ") {
        Role::Note(format!("not {x}"))
    } else if s.starts_with("not ") {
        Role::Note(text.to_string())
    } else if starts(&["in ", "made ", "for ", "including ", "excluding "])
        || s.ends_with(" crust")
        || s.starts_with(|c: char| c.is_ascii_digit()) && (s.contains('%') || s.contains("m.f"))
    {
        Role::Note(text.to_string())
    } else {
        Role::Noun(text.to_string())
    }
}

/// The count of "not specified" marks.
fn generic_marks(all: &[&str]) -> u8 {
    all.iter().filter(|p| { let l = p.to_lowercase(); l.starts_with("ns as to") || l == "nfs" || l.ends_with(" nfs") }).count().min(9) as u8
}

fn words(s: &str) -> Vec<String> {
    ingredients::match_key(s).split(' ').filter(|w| !w.is_empty()).map(String::from).collect()
}

/// A capital word in the middle of a name goes lower case ("Fried chicken"), a proper one or a brand does not.
fn lower_first(s: &str) -> String {
    let first = s.split([' ', ',']).next().unwrap_or("");
    let mut c = first.chars();
    let ordinary = c.next().is_some_and(char::is_uppercase) && c.all(|x| !x.is_uppercase()) && !PROPER.contains(&first.to_lowercase().as_str());
    let mut it = s.chars();
    match it.next() {
        Some(f) if ordinary => f.to_lowercase().chain(it).collect(),
        _ => s.to_string(),
    }
}

fn capital(s: &str) -> String {
    let mut it = s.chars();
    it.next().map(|f| f.to_uppercase().chain(it).collect()).unwrap_or_default()
}

/// What a shelf's foods are, said in one word, for a brand written in capitals that says nothing else ("Heath Bites candy").
fn shelf_type(shelf: &str) -> Option<&'static str> {
    Some(match shelf {
        "candies" | "sweets" => "candy",
        "cereals ready-to-eat" | "cereals" => "cereal",
        "snacks" | "snack" => "snack",
        "beverages" | "beverage" | "carbonated drinks" | "plant-based beverage" => "drink",
        "frozen novelties" | "dessert" | "desserts" => "dessert",
        _ => return None,
    })
}

/// "90% lean meat / 10% fat" is said "90% lean".
fn lean(s: &str) -> String {
    let mut out = s.to_string();
    for lead in ["% lean meat / ", "% lean / "] {
        let mut from = 0;
        while let Some(at) = out[from..].find(lead).map(|i| i + from) {
            let tail = &out[at + lead.len()..];
            let digits = tail.chars().take_while(char::is_ascii_digit).count();
            if digits > 0 && tail[digits..].starts_with("% fat") {
                out.replace_range(at..at + lead.len() + digits + "% fat".len(), "% lean");
            }
            from = at + 1;
        }
    }
    out
}

/// Short capitals that people write that way, so they stay as they are.
const CAPITALS: &[&str] = &["USDA", "US", "USA", "UK", "BBQ", "KFC", "UHT", "DHA", "EPA", "GMO", "TV", "XL", "II", "III"];

/// One shouted word said as a name: "MALT-O-MEAL" is "Malt-O-Meal", "5TH" is "5th", "REESE'S" is "Reese's".
fn quiet(word: &str, first: bool) -> String {
    let (stem, tail) = match word.strip_suffix("'S").or_else(|| word.strip_suffix("’S")) {
        Some(stem) => (stem, &word[stem.len()..]),
        None => (word, ""),
    };
    let tail = tail.to_lowercase();
    if CAPITALS.contains(&stem) {
        return word.to_string();
    }
    if stem.starts_with(|c: char| c.is_ascii_digit()) && ["ST", "ND", "RD", "TH"].iter().any(|e| stem.ends_with(e)) {
        return format!("{}{tail}", stem.to_lowercase());
    }
    if !first && ["OF", "AND", "THE", "IN", "WITH", "FOR", "ON", "A", "AN", "TO"].contains(&stem) {
        return format!("{}{tail}", stem.to_lowercase());
    }
    let (mut out, mut start) = (String::new(), true);
    for c in stem.chars() {
        if c.is_alphabetic() {
            if start { out.extend(c.to_uppercase()) } else { out.extend(c.to_lowercase()) }
            start = false;
        } else {
            out.push(c);
            start = matches!(c, '-' | '&');
        }
    }
    out + &tail
}

/// A brand the database shouts ("QUAKER", "MALT-O-MEAL OAT BLENDERS") reads like any other name ("Quaker", "Malt-O-Meal Oat Blenders").
/// Three capital letters or fewer stay as written ("BBQ"); words beside a shouted brand follow it.
fn brand_case(s: &str) -> String {
    let mut parts: Vec<(String, bool)> = Vec::new(); // (text, is a word): the two kinds alternate
    for c in s.chars() {
        let word = c.is_alphanumeric() || matches!(c, '\'' | '’' | '&' | '-');
        match parts.last_mut() {
            Some((t, w)) if *w == word => t.push(c),
            _ => parts.push((c.to_string(), word)),
        }
    }
    let loud = |t: &str| {
        let stem = t.strip_suffix("'S").or_else(|| t.strip_suffix("'s")).unwrap_or(t);
        stem.chars().any(char::is_alphabetic) && !stem.chars().any(char::is_lowercase)
    };
    let mut i = 0;
    while i < parts.len() {
        if !(parts[i].1 && loud(&parts[i].0)) {
            i += 1;
            continue;
        }
        let mut j = i; // the run of loud words with one space between each
        while j + 2 < parts.len() && parts[j + 1].0 == " " && parts[j + 2].1 && loud(&parts[j + 2].0) {
            j += 2;
        }
        let letters: usize = (i..=j).step_by(2).map(|k| parts[k].0.chars().filter(|c| c.is_alphabetic()).count()).sum();
        if letters >= 4 {
            for k in (i..=j).step_by(2) {
                parts[k].0 = quiet(&parts[k].0, k == i);
            }
        }
        i = j + 1;
    }
    parts.into_iter().map(|(t, _)| t).collect()
}

/// Database wording said the way people say it. The search finds the foods by the same words; only what is shown changes.
fn tidy(s: &str) -> String {
    let s = s.replace("and/or", "or").replace("% M.F. milk", "% milk").replace("M.F.", "fat").replace("separable ", "").replace(" -- ", " ").replace(" w/", " with ");
    brand_case(&lean(&s)).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// "X with A with B" is "X with A and B".
fn one_with(core: &str) -> String {
    let (mut out, mut depth, mut seen, mut at) = (String::new(), 0i32, false, 0);
    while at < core.len() {
        if depth <= 0 && core[at..].starts_with(" with ") {
            if seen {
                out.push_str(" and ");
                at += " with ".len();
                continue;
            }
            seen = true;
        }
        let c = core[at..].chars().next().unwrap_or(' ');
        depth += i32::from(c == '(') - i32::from(c == ')');
        out.push(c);
        at += c.len_utf8();
    }
    out
}

/// `finish` for a name read from the database: its wording tidied and a second "with" made "and". No detail is ever cut for
/// length: two details can be two different foods, and a long name is better than a wrong merge.
fn finish_plain(core: String, notes: &[String], head: &str, meat: bool, generic: u8) -> Plain {
    let core = one_with(&tidy(&core));
    let mut notes: Vec<String> = notes.iter().map(|n| tidy(n)).filter(|n| !n.is_empty()).collect();
    // a dry mix says it once
    if notes.iter().any(|n| n == "from dry mix") {
        notes.retain(|n| n != "mixed with water");
    }
    finish(core, &notes, head, meat, generic)
}

fn finish(core: String, notes: &[String], head: &str, meat: bool, generic: u8) -> Plain {
    let core = capital(&core);
    let label = if notes.is_empty() { core.clone() } else { format!("{core} ({})", notes.join(", ")) };
    let core = words(&core);
    let odd = if meat { core.iter().filter(|w| ODD_PARTS.contains(&w.as_str())).cloned().collect() } else { vec![] };
    let details = notes.iter().filter(|n| *n != OMELET).count();
    Plain { words: words(&label), core, head: words(head), odd, details, label, generic, eatery: false }
}

/// Said of the database's one entry for both; it is not a detail that narrows the food.
const OMELET: &str = "or omelet";

/// "raw (Alaska Native)" is "raw" and a bracket of its own; "(Alaska Native)" is only the bracket.
fn split_bracket(part: &str) -> (&str, Option<&str>) {
    match part.find('(') {
        Some(i) if part.ends_with(')') && (i == 0 || part[..i].ends_with(' ')) => (part[..i].trim_end(), Some(&part[i + 1..part.len() - 1])),
        _ => (part, None),
    }
}

/// Where `what` first stands in `name` outside brackets.
fn outside(name: &str, what: &str) -> Option<usize> {
    name.match_indices(what).map(|m| m.0).find(|&i| name[..i].matches('(').count() == name[..i].matches(')').count())
}

/// `name` without the survey's note on which vegetables a dish has ("including carrots, broccoli, and/or dark-green leafy").
fn without_vegetable_list(name: &str) -> String {
    let mut out = name.to_string();
    for lead in [" including ", " excluding ", " other than "] {
        let Some(at) = out.find(lead) else { continue };
        let tail = out[at + lead.len()..].trim_start();
        if !["carro", "dark", "tomato and carrots"].iter().any(|v| tail.starts_with(v)) {
            continue;
        }
        let to = [";", ", fat added", ", no added fat", ", NS as to", ", no dressing"].iter().filter_map(|e| out[at..].find(e)).min().map_or(out.len(), |i| at + i);
        out.replace_range(out[..at].trim_end_matches(',').len()..to, "");
    }
    out
}

/// What follows ';' in a survey dish ("no potatoes, cream sauce, white sauce, or mushroom sauce") as "with cream sauce".
fn sauce(tail: &str) -> Option<String> {
    let s = tail.split(',').map(str::trim).find(|p| !p.is_empty() && !p.starts_with("no "))?;
    let s = s.strip_prefix("with ").unwrap_or(s);
    let whole = ["sauce", "gravy", "cheese"].iter().any(|w| s.contains(w));
    Some(if whole { format!("with {s}") } else { format!("with {s} sauce") })
}

/// The plain name of a bundled food.
pub(crate) fn of(f: &DbFood) -> Plain {
    if f.is_dish() { Plain { eatery: f.source == 'S', ..written(f.name) } } else { plain(f.name, f.category) }
}

/// A name the table already holds as shown, "Fried chicken breast (no skin, KFC)": only read into its parts.
fn written(name: &str) -> Plain {
    let (core, notes) = match name.split_once(" (").filter(|_| name.ends_with(')')) {
        Some((core, notes)) => (core, notes[..notes.len() - 1].split(", ").map(String::from).collect()),
        None => (name, vec![]),
    };
    // the food is what stands before what it comes with: "chickpea dal" in "Chickpea dal with spinach"
    let head = core.split(" with ").next().and_then(|c| c.split(" in ").next()).unwrap_or(core);
    finish(core.to_string(), &notes, head, false, 0)
}

/// The plain name of the database food `name`, from its `category` (which says whether raw is how it is eaten).
pub(crate) fn plain(name: &str, category: &str) -> Plain {
    // phrases that must be read before the brackets go and the commas split them
    let name = PHRASES.iter().fold(name.to_string(), |n, (from, to)| if n.contains(from) { n.replace(from, to) } else { n });
    let name = name.replace(" no added fat", ", no added fat");
    let mut name = without_vegetable_list(&name);
    let mut after = None;
    if let Some(at) = outside(&name, ";") {
        after = sauce(&name[at + 1..]);
        name.truncate(at);
    }
    // a salad's list of what is in it is left out
    let mut extra_note = None;
    if let Some(cut) = name.find("garden salad").and_then(|at| name[at..].find(", ").map(|i| at + i)) {
        extra_note = name.contains("no dressing").then(|| "no dressing".to_string());
        name.truncate(cut);
    } else if name.starts_with("Lettuce salad") {
        name = name.replace(", tomato, and/or carrots", "").replace(", tomato and/or carrots", "");
    }
    // what a dish comes with is one phrase, however many commas it has
    let mut served = None;
    if let Some(mut at) = outside(&name, " with ").filter(|&at| outside(&name[at..], ", and ").is_some()) {
        if name[..at].ends_with(" made") {
            at -= " made".len();
        }
        let mut list: Vec<&str> = parts(&name[at + 1..]);
        let mut back = String::new();
        while let Some(&last) = list.last() {
            if !["fat added", "no added fat", "home recipe", "restaurant", "ready-to-heat", "frozen meal"].contains(&last) && !last.starts_with("NS as to") {
                break;
            }
            back = format!(", {last}{back}");
            list.pop();
        }
        served = Some(list.join(", ")).filter(|list| !list.starts_with("with added"));
        name = format!("{}{back}", name[..at].trim_end_matches(','));
    }
    let low = name.to_lowercase();
    // "grilled with sauce" is two things; "made with milk" is one
    let all: Vec<&str> = parts(&name)
        .into_iter()
        // exact parts only: "made with oils and/or shortening" is something else
        .map(|p| FATS.iter().find(|f| f.0 == p).map_or(p, |f| f.1))
        .flat_map(|p| match p.find(" with ") {
            Some(i) if !p.contains("made with") && !p.starts_with("cooked ") && !p.contains('(') => vec![&p[..i], &p[i + 1..]],
            _ => vec![p],
        })
        .collect();
    let generic = generic_marks(&all);
    let Some(first) = all.first() else { return finish(String::new(), &[], "", false, 0) };
    let mut head = unbracket(first);

    // a dish written as a list of what is in it ("Beef, noodles, and vegetables") stays in its own order
    if outside(&low, ", and ").is_some() {
        let unsaid = |p: &str| p.starts_with("ns as to") || p == "nfs";
        let mut notes: Vec<String> = extra_note.into_iter().collect();
        let mut kept = vec![];
        for p in &all {
            match p.to_lowercase().as_str() {
                l if unsaid(l) || l == "fat added" => {}
                "no added fat" => notes.push("no added fat".into()),
                _ => kept.push(*p),
            }
        }
        let core = [Some(kept.join(", ")), served, after].into_iter().flatten().collect::<Vec<_>>().join(" ");
        return finish_plain(core, &notes, &head, false, generic);
    }

    let mut notes: Vec<String> = extra_note.into_iter().collect();
    let mut rest: Vec<String> = all[1..].iter().map(|p| unbracket(p)).filter(|p| !p.is_empty()).collect();
    let take = |rest: &mut Vec<String>, wanted: &[&str]| rest.iter().position(|p| wanted.contains(&p.to_lowercase().as_str())).map(|i| rest.remove(i));

    match head.to_lowercase().as_str() {
        "egg omelet or scrambled egg" => {
            head = "Scrambled eggs".into();
            notes.push(OMELET.into());
        }
        "cake or cupcake" => head = "Cake".into(),
        "eggs" => head = "Egg".into(),
        "hot chocolate / cocoa" => head = "Hot chocolate".into(),
        "potato" | "potatoes" => {
            if take(&mut rest, &["french fries", "french fried"]).is_some() {
                head = "French fries".into();
            } else if take(&mut rest, &["hash brown", "hashed brown"]).is_some() {
                head = "Hash browns".into();
            } else if take(&mut rest, &["home fries"]).is_some() {
                head = "Home fries".into();
            }
        }
        "coffee" => {
            if let Some(drink) = take(&mut rest, COFFEES) {
                head = drink;
            }
        }
        shelf if SHELVES.contains(&shelf) => {
            // the first part that names something is the food; a brand in capitals takes the name after it
            if let Some(i) = rest.iter().position(|p| matches!(role(p), Role::Noun(_))) {
                if shelf == "frozen entree" {
                    notes.push("frozen meal".into());
                }
                head = rest.remove(i);
                if rest.get(i).is_some_and(|next| next.starts_with(&head)) {
                    head = rest.remove(i); // "KELLOGG, KELLOGG'S"
                }
                let brand = head.chars().any(char::is_alphabetic) && !head.chars().any(char::is_lowercase);
                if brand && i < rest.len() && matches!(role(&rest[i]), Role::Noun(_)) {
                    head = format!("{head} {}", rest.remove(i));
                }
                head = capital(&head);
                // a brand's name alone does not say what it is; the shelf does ("Heath Bites candy")
                if head.chars().any(char::is_alphabetic) && !head.chars().any(char::is_lowercase) {
                    if let Some(kind) = shelf_type(shelf) {
                        head = format!("{head} {kind}");
                    }
                }
            }
            let low = head.to_lowercase();
            if shelf == "candies" && low == "bars" {
                head = "Candy bar".into(); // "Candies, bars, Baby Ruth" is a "Baby Ruth candy bar"
            } else if shelf == "candies" && (low.ends_with(" covered") || low.ends_with(" coated")) {
                head = format!("{head} candy");
            } else if shelf == "fish" && ODD_FISH.contains(&low.as_str()) {
                head = format!("{head} fish");
            }
        }
        _ => {}
    }

    let head_low = head.to_lowercase();
    let meat = MEATS.contains(&head_low.as_str()) || head_low.split(' ').next().is_some_and(|w| MEATS.contains(&w) && w != "ham");
    let egg = head_low == "egg";
    let kind = KINDS.contains(&head_low.as_str());
    let starchy = head_low.contains("potato") || head_low.contains("cassava") || head_low.contains("yam");
    let fnd = |first_two: &str| category.len() == 4 && category.starts_with(first_two);
    let vegetable = !starchy && (matches!(category, "11" | "cnf11") || fnd("64"));
    let eaten_raw = head_low == "tofu" || !starchy && (vegetable || matches!(category, "9" | "12" | "cnf9" | "cnf12" | "2804") || fnd("60"));

    let (mut states, mut methods, mut adjectives, mut nouns, mut with, mut cuts) = (vec![], vec![], vec![], vec![], vec![], vec![]);
    let (mut cooked, mut coated, mut batter, mut skin, mut no_skin, mut coating) = (false, false, false, false, false, false);
    for part in &rest {
        let l = part.to_lowercase();
        coating |= l.contains("coating");
        // "whole" says something about milk, not about an egg or a chicken
        if l == "whole" {
            if head_low == "milk" || head_low == "yogurt" {
                adjectives.push("whole".to_string());
            }
            continue;
        }
        if egg {
            match l.as_str() {
                "white" | "white only" | "whites" | "egg white" => nouns.push("white".to_string()),
                "yolk" | "yolk only" | "egg yolk" => nouns.push("yolk".to_string()),
                _ => {}
            }
            // the egg's own kind and size are what "egg" already means
            if matches!(l.as_str(), "white" | "white only" | "whites" | "egg white" | "yolk" | "yolk only" | "egg yolk" | "egg whole" | "whole egg" | "chicken" | "grade a" | "large") {
                continue;
            }
        }
        if l == "flour" {
            // flour on fried chicken is a coating; of rice it is the food
            if meat {
                batter = true;
            } else if head_low.contains("shell") || head_low.contains("tortilla") {
                adjectives.push("flour".to_string());
            } else {
                cuts.push("flour".to_string());
            }
            continue;
        }
        let (base, extra) = split_bracket(part);
        notes.extend(extra.map(String::from));
        if base.is_empty() {
            continue;
        }
        match role(base) {
            Role::Drop => {}
            Role::State(x) => states.push(x),
            Role::Method(x) => methods.push(x),
            Role::Cooked => cooked = true,
            Role::Raw if eaten_raw => {}
            Role::Raw => states.push("raw"),
            Role::Coated => coated = true,
            Role::Batter => batter = true,
            Role::Skin => skin = true,
            Role::NoSkin => no_skin = true,
            Role::Adjective(x) => adjectives.push(if PROPER.contains(&x.as_str()) { capital(&x) } else { lower_first(&x) }),
            Role::With(x) => with.push(x),
            Role::Note(x) => notes.push(x),
            Role::Noun(x) => nouns.push(x),
        }
    }

    // one cooking word is enough: the first ("baked, broiled, or roasted"); fries are already fried
    if head == "French fries" {
        methods.retain(|&m| m != "fried");
    }
    methods.truncate(1);
    let fried = methods.first() == Some(&"fried");
    if coated && !fried {
        methods.insert(0, "breaded");
    }
    if batter && !fried {
        notes.push("battered".into());
    }
    // a vegetable or a cereal is said cooked (hot cereal is not the cereal out of the box), and so is a dried fruit
    if cooked && methods.is_empty() && (vegetable || head_low.contains("cereal")) {
        methods.push("cooked");
    } else if cooked && methods.is_empty() && states.contains(&"dried") {
        states.insert(0, "cooked");
    }
    states.dedup();
    // cooked or made up with water, it is no longer dry
    if cooked || !methods.is_empty() {
        states.retain(|&s| s != "dry");
    }
    let said = |w: &str| rest.iter().any(|p| p.eq_ignore_ascii_case(w));
    if rest.iter().any(|p| p.starts_with("prepared from ")) {
        states.retain(|&s| s != "dried" && s != "dry"); // made up from flakes, it is not dry
    }
    if (said("water added") || said("reconstituted") || said("made with water")) && states.iter().any(|&s| s == "dried" || s == "dry") {
        states.retain(|&s| s != "dried" && s != "dry");
        notes.push("from dry mix".into());
    }
    // a powder with water added is the drink, not the powder: they share every other word and differ by hundreds of kcal
    if said("water added") {
        nouns.retain(|n| !n.eq_ignore_ascii_case("powder"));
        if !notes.iter().any(|n| n.contains("water") || n == "from dry mix") {
            notes.push("made with water".into());
        }
    }
    if notes.iter().any(|n| n == "dry mix") {
        states.retain(|&s| s != "uncooked");
        if said("prepared") {
            notes.iter_mut().filter(|n| *n == "dry mix").for_each(|n| *n = "from dry mix".into());
        }
    }
    // breast is eaten without its skin, the rest of a bird with it: only the other way round is said
    let breast = !coating && (head_low.contains("breast") || nouns.iter().any(|n| n == "breast" || n == "white meat"));
    if no_skin && !breast {
        notes.push("no skin".into());
    }
    if skin && breast {
        notes.push("with skin".into());
    }
    adjectives.sort_by_key(|a| a == "greek" || a == "Greek"); // "nonfat Greek yogurt"

    // a noun another one holds is already said ("rib", "rib eye roast")
    let every: Vec<String> = nouns.iter().map(|n| format!(" {} ", n.to_lowercase())).collect();
    nouns.retain(|n| {
        let n = format!(" {} ", n.to_lowercase());
        !every.iter().any(|m| *m != n && m.contains(&n))
    });

    // where the other named parts go
    let mut kind_word: Option<String> = None;
    if meat {
        nouns.sort_by_key(|n| CUTS_LAST.contains(&n.to_lowercase().as_str()));
        cuts.extend(nouns.iter().map(|n| lower_first(n)));
    } else if egg {
        for n in &nouns {
            // what is made of an egg reads after it: "Egg omelet"
            if ["white", "yolk", "omelet", "substitute", "benedict"].contains(&n.to_lowercase().as_str()) {
                cuts.push(lower_first(n));
            } else if kind_word.is_none() {
                kind_word = Some(lower_first(n));
            } else {
                notes.push(n.clone());
            }
        }
    } else {
        let mut named = nouns.into_iter();
        if kind {
            kind_word = named.next().map(|n| if n.starts_with(char::is_uppercase) { n } else { lower_first(&n) });
        }
        notes.splice(0..0, named);
    }

    // FNDDS writes some cheeses capitalised ("Cheddar"); "Latte" keeps its own capital as the head
    let mut name_words: Vec<String> = states.into_iter().chain(methods).map(String::from).collect();
    name_words.extend(adjectives);
    let kind_said = kind_word.clone();
    name_words.extend(kind_word);
    // "ranch dressing" is already a salad dressing, a "coffeecake" a cake
    let last = head_low.rsplit(' ').next().unwrap_or("");
    if !kind || !kind_said.as_ref().is_some_and(|k| k.to_lowercase().ends_with(last)) {
        name_words.push(if name_words.is_empty() { head.clone() } else { lower_first(&head) });
    }
    name_words.extend(cuts.clone());
    name_words.extend(with);
    name_words.extend(served);
    name_words.extend(after);
    notes.dedup();
    // two parts that meet on one word say it once ("whole wheat" "wheat flour")
    let mut said: Vec<&str> = vec![];
    for piece in &name_words {
        let mut new = piece.split(' ').peekable();
        if said.last().is_some_and(|l| new.peek().is_some_and(|w| w.eq_ignore_ascii_case(l))) {
            new.next();
        }
        said.extend(new);
    }
    // the kind is what is asked for by name ("cheddar", "paneer"), so it counts as the food's word too
    let head_words = kind_said.into_iter().chain([head]).chain(cuts).collect::<Vec<_>>().join(" ");
    finish_plain(said.join(" "), &notes, &head_words, meat, generic)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (category, database name, what is shown)
    const CASES: &[(&str, &str, &str)] = &[
        ("", "Chicken, NS as to part, fried, coated, skin / coating eaten", "Fried chicken"),
        ("", "Chicken, NS as to part, fried, coated, skin / coating not eaten", "Fried chicken (no skin)"),
        ("", "Chicken, NS as to part and cooking method, NS as to skin eaten", "Chicken"),
        // wording a child would not follow
        ("cnf1", "Yogourt (yogurt), fat free, 0-0.5% M.F., plain", "Fat free yogurt (0-0.5% fat)"),
        ("10", "Pork, fresh, composite of separable fat, with added solution, raw", "Raw pork (fat only, mixed cuts)"),
        ("17", "Lamb, New Zealand, imported, frozen, composite of trimmed retail cuts, separable fat, raw", "Frozen raw lamb (fat only)"),
        ("1008", "Milk, dry, reconstituted, nonfat", "Nonfat milk (from dry mix)"),
        ("9999", "Milk, dry, not reconstituted", "Dry milk (not mixed with water)"),
        ("7002", "Orange juice, 100%, frozen, reconstituted", "Frozen orange juice (mixed with water)"),
        ("7002", "Orange juice, 100%, frozen, not reconstituted", "Frozen orange juice (not mixed with water)"),
        ("cnf14", "Coffee, instant, regular, powder", "Instant powder coffee"),
        ("cnf14", "Coffee, instant, regular, powder, water added", "Instant coffee (made with water)"),
        ("19", "Frozen yogurts, flavors other than chocolate", "Frozen yogurts (not chocolate flavor)"),
        ("13", "Beef, short loin, porterhouse steak, separable lean and fat, trimmed to 0\" fat, USDA choice, cooked, broiled", "Broiled beef short loin porterhouse steak"),
        ("8", "Cereals ready-to-eat, POST, GOLDEN CRISP", "Post Golden Crisp cereal"),
        ("19", "Candies, HEATH BITES", "Heath Bites candy"),
        ("8", "Cereals, CREAM OF RICE, dry", "Dry Cream of Rice cereal"),
        ("19", "Candies, NESTLE, BUTTERFINGER Bar", "Nestle Butterfinger Bar"),
        ("cnf7", "Pâté, liver, unspecified meat, canned", "Canned pâté (liver)"),
        ("4602", "Cereal, other, NFS", "Cereal"),
        ("4804", "Cereal, cooked, NFS", "Cooked cereal"),
        ("3202", "Rice, white, with tomatoes and/or tomato-based sauce, fat added", "White rice with tomatoes or tomato-based sauce"),
        ("11", "Lima beans, immature seeds, raw", "Lima beans (green)"),
        ("cnf1", "Cheese, processed product, swiss, loaf", "Swiss processed cheese (loaf)"),
        ("14", "Beverages, coffee, instant, decaffeinated, prepared with water", "Instant decaffeinated coffee (made with water)"),
        ("18", "Leavening agents, yeast, baker's, compressed", "Yeast (baker's, compressed)"),
        ("23", "Formulated bar, MARS SNACKFOOD US, COCOAVIA, Chocolate Blueberry Snack Bar", "Nutrition bar (Cocoavia, Chocolate Blueberry Snack Bar)"),
        ("19", "Candies, MARS SNACKFOOD US, MILKY WAY Midnight Bar", "Milky Way Midnight Bar"),
        ("19", "Frozen novelties, juice type, orange", "Frozen juice pop (orange)"),
        ("6", "Soup, chicken gumbo, canned, condensed", "Canned condensed chicken gumbo soup"),
        ("", "Stew/soup, caribou (Alaska Native)", "Stew/soup (caribou, Alaska Native)"),
        ("5", "Chicken, broilers or fryers, breast, meat only, cooked, fried", "Fried chicken breast"),
        ("cnf5", "Chicken, broiler, breast, meat and skin, flour coated, fried", "Fried chicken breast (with skin)"),
        ("5", "Chicken, broilers or fryers, thigh, meat and skin, cooked, fried, batter", "Fried chicken thigh"),
        ("", "Chicken breast, NS as to cooking method, skin not eaten", "Chicken breast"),
        ("", "Chicken thigh, fried, coated, skin / coating eaten, from fast food", "Fried chicken thigh (fast food)"),
        ("5", "Chicken, breast, boneless, skinless, raw", "Raw chicken breast"),
        ("", "Rice, white, cooked, NS as to fat", "White rice"),
        ("", "Rice, cooked, NFS", "Rice"),
        ("", "Egg, whole, cooked, NS as to cooking method", "Egg"),
        ("", "Egg, whole, fried with butter", "Fried egg"),
        ("1", "Egg, white, raw, fresh", "Raw egg white"),
        ("", "Milk, NFS", "Milk"),
        ("", "Milk, reduced fat (2%)", "2% milk"),
        ("6004", "Banana, raw", "Banana"),
        ("9", "Apples, raw, with skin (Includes foods for USDA's Food Distribution Program)", "Apples"),
        ("6407", "Broccoli, NS as to form, cooked", "Cooked broccoli"),
        ("", "Potato, french fries, NFS", "French fries"),
        ("", "Potato, french fries, from frozen, baked", "Baked French fries"),
        ("6407", "Broccoli, fresh, cooked with oil", "Cooked broccoli"),
        ("", "Chicken breast, baked, broiled, or roasted with marinade, skin not eaten, from raw", "Baked chicken breast with marinade"),
        ("", "Fish, salmon, NFS", "Salmon"),
        ("", "Cheese, Cheddar", "Cheddar cheese"),
        ("", "Pizza, cheese, from restaurant or fast food, NS as to type of crust", "Cheese pizza"),
        ("", "Yogurt, Greek, nonfat milk, plain", "Nonfat Greek yogurt"),
        ("12", "Nuts, almonds", "Almonds"),
        ("2", "Spices, pepper, black", "Black pepper"),
        ("4", "Oil, olive, salad or cooking", "Olive oil"),
        ("", "Egg omelet or scrambled egg, made with margarine", "Scrambled eggs (or omelet)"),
        ("13", "Beef, ground, 90% lean meat / 10% fat, raw", "Raw ground beef (90% lean)"),
        ("", "Pizza, no cheese, thin crust", "Pizza with no cheese"),
        ("", "Potato, french fries, from fresh, fried", "French fries"),
        ("1", "Eggs, Grade A, Large, egg yolk", "Egg yolk"),
        ("cnf20", "Grains, rice, white, glutinous, flour", "White glutinous rice flour"),
        ("15", "Fish, salmon, coho, raw (Alaska Native)", "Raw salmon (coho, Alaska Native)"),
        ("", "Rice, cooked with coconut milk", "Rice cooked with coconut milk"),
        ("", "Beef, noodles, and vegetables including carrots, broccoli, and/or dark-green leafy; soy-based sauce", "Beef, noodles, and vegetables with soy-based sauce"),
        ("", "Beef with vegetables excluding carrots, broccoli, and dark-green leafy; no potatoes, mushroom sauce", "Beef with vegetables and mushroom sauce"),
        ("", "Rice, white, with carrots, dark green vegetables, and tomatoes and/or tomato-based sauce, fat added", "White rice with carrots, dark green vegetables, and tomatoes or tomato-based sauce"),
        ("", "Chicken or turkey garden salad with cheese, chicken and/or turkey, cheese, lettuce and/or greens, other vegetables, no dressing", "Chicken or turkey garden salad with cheese (no dressing)"),
        ("", "Salad dressing, ranch dressing, fat free", "Fat free ranch dressing"),
        ("", "Cake, coffeecake, cinnamon with crumb topping", "Coffeecake with crumb topping (cinnamon)"),
        ("", "Candies, bars, Baby Ruth", "Baby Ruth candy bar"),
        ("", "Candies, 5TH AVENUE Candy Bar", "5th Avenue Candy Bar"),
        ("", "Game meat, Indigenous, bearded seal, blubber, raw", "Raw bearded seal (blubber)"),
        ("", "Game meat, deer, loin, separable lean only, 1\" steak, cooked, broiled", "Broiled deer loin (lean only)"),
        ("", "Fish, spot, raw", "Raw spot fish"),
        ("", "Taco shell, flour", "Flour taco shell"),
        ("cnf16", "Beans, lima, dry, large, mature seeds, boiled", "Boiled lima beans (large)"),
        ("cnf6", "Soup, beef noodle, dehydrated, water added", "Beef noodle soup (from dry mix)"),
        ("", "Snacks, corn-based, extruded, puffs or twists, cheese", "Corn-based puffs or twists (cheese)"),
        ("", "Beef, round, outside round, bottom round, steak, raw", "Raw beef outside round bottom round steak"),
        ("cnf20", "Grains, wheat flour, whole wheat", "Whole wheat flour"),
        ("cnf16", "Beans, lima, dry, large, mature seeds, dry", "Dry lima beans (large)"),
        ("", "Lau lau", "Lau lau"),
        ("", "Pasta with cream sauce, poultry, and added vegetables, home recipe", "Pasta with cream sauce, poultry, and added vegetables (home recipe)"),
        ("", "Apple juice, canned or bottled, unsweetened, with added ascorbic acid, calcium, and potassium", "Unsweetened apple juice (canned or bottled)"),
        ("", "Tofu, raw, regular, prepared with calcium sulfate", "Tofu"),
        ("", "Bread, chappatti or roti", "Roti or chapati"),
        ("", "Macaroni or noodles with cheese", "Macaroni and cheese"),
        ("", "Tea, hot, leaf, black", "Hot black tea"),
        ("", "Indian, bread, naan", "Naan bread"),
        ("cnf1", "Egg, omelet", "Egg omelet"),
        ("", "Egg, Benedict", "Egg Benedict"),
        ("cnf1", "Egg, chicken, whole, cooked, scrambled or omelet", "Scrambled egg"),
        ("11", "Chard, swiss, raw", "Swiss chard"),
        ("11", "Potatoes, mashed, dehydrated, prepared from flakes without milk", "Mashed potatoes (prepared from flakes without milk)"),
        ("", "Fruit salad, fresh or raw, including citrus fruits, no dressing", "Fruit salad"),
    ];

    #[test]
    fn every_bundled_food_has_a_readable_name() {
        for f in crate::nutrition::db_foods() {
            let label = of(f).label;
            let broken = label.trim().is_empty() || ["()", "  ", " )", "( ", " ,", ",,"].iter().any(|b| label.contains(b)) || label.matches('(').count() != label.matches(')').count();
            assert!(!broken, "{:?} -> {label:?}", f.name);
        }
    }

    /// What a person reading the list must never meet: database shorthand, a maker's shouting capitals, a name too long to take in.
    /// Dishes are written for this app and stay as written, so only the names read from the databases are held to it.
    #[test]
    fn every_name_reads_plainly() {
        const BANNED: &[&str] = &[
            "M.F.", "separable", "reconstituted", "unspecified", "not specified", "not further specified", "and/or", " -- ", " w/",
            "reported separately", "processed product", "flavors other", "flavours other", "regular pack", "solids and liquids",
            "drained solids", "mature seeds", "ncludes", "(other)", ";",
        ];
        // longest a name may run: no detail is cut for length, so a long name is a long food
        const LONGEST: usize = 110;
        let top_with = |label: &str| {
            let (mut depth, mut n) = (0i32, 0);
            for (i, c) in label.char_indices() {
                depth += i32::from(c == '(') - i32::from(c == ')');
                n += usize::from(depth <= 0 && label[i..].starts_with(" with "));
            }
            n
        };
        let (mut checked, mut wrong) = (0, vec![]);
        for f in crate::nutrition::db_foods().iter().filter(|f| !f.is_dish()) {
            let label = of(f).label;
            checked += 1;
            let mut why = vec![];
            why.extend(BANNED.iter().filter(|b| label.contains(**b)).map(|b| format!("says {b:?}")));
            if label.split("item ").skip(1).any(|t| t.starts_with(|c: char| c.is_ascii_digit())) { why.push("says an item number".into()) }
            // database abbreviations, in any case: the brand-case rule turns "NFSMI" into "Nfsmi"
            let abbreviation = label.split(|c: char| !c.is_alphanumeric()).find(|w| ["ns", "nfs", "nlea", "nfsmi", "usda"].contains(&w.to_lowercase().as_str()));
            if let Some(w) = abbreviation { why.push(format!("says {w}")) }
            if label.starts_with("Other ") { why.push("starts with Other".into()) }
            let shouting = |w: &str| w.chars().filter(|c| c.is_alphabetic()).count() >= 4 && !w.chars().any(char::is_lowercase);
            if label.split(|c: char| !c.is_alphanumeric() && !matches!(c, '\'' | '-')).any(shouting) { why.push("shouts in capitals".into()) }
            if top_with(&label) > 1 { why.push("says with twice".into()) }
            if label.chars().count() > LONGEST { why.push(format!("is {} letters long", label.chars().count())) }
            if !label.trim_start_matches(['\'', '"']).starts_with(|c: char| c.is_uppercase() || c.is_ascii_digit()) { why.push("does not start with a capital".into()) }
            if !why.is_empty() { wrong.push(format!("{:?} -> {label:?}: {}", f.name, why.join(", "))) }
        }
        assert!(checked > 10_000, "only {checked} names checked");
        assert!(wrong.is_empty(), "{} names do not read plainly:\n{}", wrong.len(), wrong.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
    }

    #[test]
    fn dish_names_are_shown_as_written() {
        let p = written("Extra Crispy fried chicken breast (no skin or breading, KFC)");
        assert_eq!(p.label, "Extra Crispy fried chicken breast (no skin or breading, KFC)");
        assert_eq!((p.core.len(), p.details), (5, 2));
        assert_eq!(written("Chickpea dal with spinach").head, ["chickpea", "dal"]);
        for f in crate::nutrition::db_foods().iter().filter(|f| f.is_dish()) {
            assert_eq!(of(f).label, f.name, "{}", f.id);
        }
    }

    #[test]
    fn database_names_become_plain_ones() {
        let wrong: Vec<String> = CASES.iter().filter_map(|&(c, raw, want)| { let got = plain(raw, c).label; (got != want).then(|| format!("{raw:?} -> {got:?}, not {want:?}")) }).collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
