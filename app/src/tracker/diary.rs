//! The diary: foods logged into a day's meal, kept in the journal month files. An entry freezes its
//! nutrition at log time and totals are computed on read, so editing a food or recipe later never
//! changes a day that is already logged. The day always comes from the shell (see `day.rs`).

use crate::foods;
use crate::model::{civil_from_days, days_from_civil, MealType, Nutrients};
use crate::tracker::day::Day;
use crate::tracker::journal::{DiaryEntry, FoodRef, Journal};
use serde::Serialize;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

pub const BAD_AMOUNT: &str = "Enter an amount above 0.";

/// A fresh entry id: 32 hex characters, so two devices never mint the same one.
pub fn new_uid() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let part = || {
        let mut h = RandomState::new().build_hasher();
        h.write_u128(nanos);
        h.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
        h.finish()
    };
    // shortcut: ids come from std's randomly keyed hashers (128 bits), not a CSPRNG; fine for unique record ids, switch to getrandom if an id ever has to be secret
    format!("{:016x}{:016x}", part(), part())
}

/// What the diary needs to log one food: its source, name, how much was eaten and the nutrition it was logged with.
#[derive(Clone, Debug, PartialEq)]
pub struct NewEntry {
    pub name: String,
    pub source: FoodRef,
    pub grams: Option<f32>,
    pub amount: f32,
    pub unit: String,
    pub basis: Nutrients,
    pub per_100g: bool,
}

/// An entry for `amount` of `unit` of the opened food `d`, with the food's nutrition frozen into it.
pub fn from_food(d: &foods::FoodDetail, amount: f32, unit: &str) -> Result<NewEntry, String> {
    if !amount.is_finite() || amount <= 0.0 {
        return Err(BAD_AMOUNT.into());
    }
    let m = foods::amount(d, Some(amount), unit, None)?;
    let (kind, id) = d.key.split_once(':').ok_or(foods::GONE)?;
    let source = match kind {
        "db" => FoodRef::Bundled(id.into()),
        // a My Food is known by its name, as the library's own sync knows it
        "my" => FoodRef::MyFood(d.name.trim().into()),
        "off" => FoodRef::Off(id.into()),
        "recipe" => FoodRef::Recipe(id.into()),
        _ => return Err(foods::GONE.into()),
    };
    // a unit with no weight (a recipe serving of unknown size): the basis is one serving and the entry counts servings
    let weightless = d.units.iter().find(|u| u.id == unit).is_some_and(|u| u.grams <= 0.0);
    let (basis, per_100g) = match d.per_serving.filter(|_| weightless) {
        Some(per_serving) => (per_serving, false),
        None => (d.per100, true),
    };
    Ok(NewEntry { name: d.name.clone(), source, grams: m.grams, amount, unit: unit.into(), basis, per_100g })
}

/// Put `e` into `day`'s month and return its uid. The day is checked before any month is touched.
pub fn add(j: &mut Journal, day: &str, slot: MealType, e: NewEntry, now: u64) -> Result<String, String> {
    let d = Day::parse(day)?;
    let uid = new_uid();
    let entry = DiaryEntry { uid: uid.clone(), day: d.as_str().into(), slot, logged_at: now, modified: now, deleted_at: None, name: e.name, source: e.source, grams: e.grams, amount: e.amount, unit: e.unit, basis: e.basis, per_100g: e.per_100g };
    j.month_mut(d.month())?.entries.push(entry);
    Ok(uid)
}

/// What the entry holds, from its frozen basis only. Unknown stays unknown.
pub fn entry_nutrients(e: &DiaryEntry) -> Nutrients {
    if e.per_100g {
        e.grams.map_or(Nutrients::default(), |g| e.basis.scaled(g / 100.0))
    } else {
        e.basis.scaled(e.amount)
    }
}

// D-16: the owner's chosen exception to TRK-03, for net carbs only: an unreported fiber counts as 0, so net carbs is known whenever carbs is.
pub fn net_carbs(n: &Nutrients) -> Option<f32> {
    n.carbs_g.map(|c| c - n.fiber_g.unwrap_or(0.0))
}

/// Sums for a meal or a day, rounded for display. `None` is "not reported for some food", never a partial sum.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Totals {
    pub calories: Option<f32>,
    pub protein: Option<f32>,
    pub carbs: Option<f32>,
    pub fat: Option<f32>,
    pub fiber: Option<f32>,
    pub net_carbs: Option<f32>,
}

fn totals(entries: &[&DiaryEntry]) -> Totals {
    let (mut sum, mut net) = (Nutrients::ZERO, Some(0.0f32));
    for e in entries {
        let n = entry_nutrients(e);
        sum = sum.plus(&n);
        // folded on its own: deriving it from the summed fiber would count a known fiber as 0 whenever another entry lacks it
        net = net.zip(net_carbs(&n)).map(|(a, b)| a + b);
    }
    let s = foods::display(&sum);
    Totals { calories: s.calories, protein: s.protein_g, carbs: s.carbs_g, fat: s.fat_g, fiber: s.fiber_g, net_carbs: net.map(|x| (x * 10.0).round() / 10.0) }
}

/// One logged food as the page lists it.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct EntryView {
    pub uid: String,
    pub name: String,
    pub tag: &'static str,
    pub amount_text: String,
    pub calories: Option<f32>,
    pub protein: Option<f32>,
    pub carbs: Option<f32>,
    pub fat: Option<f32>,
}

fn tag_of(s: &FoodRef) -> &'static str {
    match s {
        FoodRef::Bundled(id) if id.starts_with('C') => "Canada",
        FoodRef::Bundled(_) => "USDA",
        FoodRef::MyFood(_) => "My Food",
        FoodRef::Off(_) => "Open Food Facts",
        FoodRef::Recipe(_) => "Recipe",
        FoodRef::Custom => "Quick Add",
    }
}

fn amount_text(e: &DiaryEntry) -> String {
    if e.source == FoodRef::Custom {
        return "Quick add".into();
    }
    let a = foods::num1(e.amount);
    if e.unit == "g" {
        return format!("{a} g");
    }
    let unit = e.unit.strip_prefix("piece:").unwrap_or(&e.unit);
    match e.grams {
        Some(g) => format!("{a} {unit} ({} g)", foods::num1(g)),
        None => format!("{a} {unit}"),
    }
}

fn entry_view(e: &DiaryEntry) -> EntryView {
    let n = foods::display(&entry_nutrients(e));
    EntryView { uid: e.uid.clone(), name: e.name.clone(), tag: tag_of(&e.source), amount_text: amount_text(e), calories: n.calories, protein: n.protein_g, carbs: n.carbs_g, fat: n.fat_g }
}

/// One meal of a day: its entries in log order and their subtotal.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SlotView {
    pub slot: MealType,
    pub label: &'static str,
    pub totals: Totals,
    pub entries: Vec<EntryView>,
}

/// A day as the diary page shows it. `prev` and `next` are the neighbouring days, across month and year ends.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct DayView {
    pub day: String,
    pub prev: String,
    pub next: String,
    pub is_today: bool,
    pub totals: Totals,
    pub slots: Vec<SlotView>,
}

fn shift(d: &Day, n: i32) -> String {
    let s = d.as_str();
    // a Day is already checked, so these parts always parse
    let (y, m, dd): (i32, u32, u32) = (s[..4].parse().unwrap_or(1970), s[5..7].parse().unwrap_or(1), s[8..].parse().unwrap_or(1));
    let (y, m, dd) = civil_from_days(days_from_civil(y, m, dd) + n);
    format!("{y:04}-{m:02}-{dd:02}")
}

/// The four meals of `day` with their entries and totals. `today` is the shell's local day; this crate never reads the clock for it.
pub fn day_view(j: &mut Journal, day: &str, today: &str) -> Result<DayView, String> {
    let (d, t) = (Day::parse(day)?, Day::parse(today)?);
    let live: Vec<DiaryEntry> = j.month(d.month())?.entries.iter().filter(|e| e.deleted_at.is_none() && e.day == d.as_str()).cloned().collect();
    let slots = MealType::ALL
        .iter()
        .map(|&slot| {
            let mine: Vec<&DiaryEntry> = live.iter().filter(|e| e.slot == slot).collect();
            let label = if slot == MealType::Snack { "Snacks" } else { slot.label() };
            SlotView { slot, label, totals: totals(&mine), entries: mine.into_iter().map(entry_view).collect() }
        })
        .collect();
    let all: Vec<&DiaryEntry> = live.iter().collect();
    Ok(DayView { day: d.as_str().into(), prev: shift(&d, -1), next: shift(&d, 1), is_today: d == t, totals: totals(&all), slots })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::MyFood;
    use std::fs;
    use std::path::PathBuf;

    fn tdir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rb-diary-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// A My Food whose serving is 100 g, so its per-serving numbers are also its per-100 g numbers.
    fn per100(id: u64, n: Nutrients) -> MyFood {
        MyFood { id, name: format!("Food {id}"), serving: "1 serving".into(), serving_g: 100.0, per_serving: n, ..Default::default() }
    }

    fn detail(f: &MyFood) -> foods::FoodDetail {
        foods::detail(&format!("my:{}", f.id), std::slice::from_ref(f), &[], false).unwrap()
    }

    fn log(j: &mut Journal, day: &str, slot: MealType, f: &MyFood, amount: f32, unit: &str) -> String {
        add(j, day, slot, from_food(&detail(f), amount, unit).unwrap(), 1000).unwrap()
    }

    fn n(calories: f32, carbs: Option<f32>, fiber: Option<f32>) -> Nutrients {
        Nutrients { calories: Some(calories), carbs_g: carbs, fiber_g: fiber, ..Default::default() }
    }

    #[test]
    fn day_totals_carry_unknown() {
        let d = tdir("totals");
        let mut j = Journal::open(d.clone());
        let a = per100(1, Nutrients { calories: Some(150.0), protein_g: Some(10.0), carbs_g: Some(30.0), fiber_g: Some(5.0), fat_g: Some(2.0), ..Default::default() });
        let b = per100(2, n(100.0, Some(20.0), None));
        log(&mut j, "2026-03-10", MealType::Breakfast, &a, 100.0, "g");
        log(&mut j, "2026-03-10", MealType::Breakfast, &b, 200.0, "g");
        let v = day_view(&mut j, "2026-03-10", "2026-03-10").unwrap();
        let t = &v.totals;
        assert_eq!((t.calories, t.carbs, t.fiber, t.net_carbs), (Some(350.0), Some(70.0), None, Some(65.0)));
        assert_eq!(t.protein, None, "the second food does not report protein");
        assert_eq!(v.slots[0].totals, v.totals);
        // an entry whose carbs are unknown makes net carbs unknown for its meal and the day
        let c = per100(3, n(50.0, None, None));
        log(&mut j, "2026-03-10", MealType::Lunch, &c, 100.0, "g");
        let v = day_view(&mut j, "2026-03-10", "2026-03-10").unwrap();
        assert_eq!((v.slots[1].totals.net_carbs, v.slots[1].totals.calories, v.totals.net_carbs), (None, Some(50.0), None));
        assert_eq!(v.slots[0].totals.net_carbs, Some(65.0));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn net_carbs_counts_unreported_fiber_as_zero() {
        assert_eq!(net_carbs(&n(1.0, Some(30.0), None)), Some(30.0));
        assert_eq!(net_carbs(&n(1.0, Some(30.0), Some(5.0))), Some(25.0));
        assert_eq!(net_carbs(&n(1.0, None, Some(5.0))), None);
    }

    #[test]
    fn late_evening_entry_files_on_its_local_day() {
        let d = tdir("late");
        let mut j = Journal::open(d.clone());
        log(&mut j, "2026-01-31", MealType::Dinner, &per100(1, n(80.0, Some(1.0), None)), 100.0, "g");
        j.save_dirty().unwrap();
        assert!(d.join("2026-01.json").exists() && !d.join("2026-02.json").exists());
        assert_eq!(day_view(&mut j, "2026-01-31", "2026-02-01").unwrap().slots[2].entries.len(), 1);
        assert!(day_view(&mut j, "2026-02-01", "2026-02-01").unwrap().slots.iter().all(|s| s.entries.is_empty()));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn day_view_lists_four_slots_in_order() {
        let d = tdir("slots");
        let mut j = Journal::open(d.clone());
        let v = day_view(&mut j, "2026-12-31", "2026-12-31").unwrap();
        assert_eq!((v.prev.as_str(), v.next.as_str(), v.is_today), ("2026-12-30", "2027-01-01", true));
        assert_eq!(v.slots.iter().map(|s| s.label).collect::<Vec<_>>(), ["Breakfast", "Lunch", "Dinner", "Snacks"]);
        let zero = Totals { calories: Some(0.0), protein: Some(0.0), carbs: Some(0.0), fat: Some(0.0), fiber: Some(0.0), net_carbs: Some(0.0) };
        assert!(v.slots.iter().all(|s| s.totals == zero && s.entries.is_empty()) && v.totals == zero);
        let m = day_view(&mut j, "2024-03-01", "2026-12-31").unwrap();
        assert_eq!((m.prev.as_str(), m.is_today), ("2024-02-29", false));
        // entries keep log order inside a meal
        let f = per100(1, n(10.0, None, None));
        for amount in [100.0, 200.0, 300.0] {
            log(&mut j, "2026-12-31", MealType::Snack, &f, amount, "g");
        }
        let v = day_view(&mut j, "2026-12-31", "2026-12-31").unwrap();
        assert_eq!(v.slots[3].entries.iter().map(|e| e.amount_text.as_str()).collect::<Vec<_>>(), ["100 g", "200 g", "300 g"]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn logged_values_stay_frozen() {
        let d = tdir("frozen");
        let mut j = Journal::open(d.clone());
        let mut f = MyFood { id: 7, name: "Whey".into(), serving: "1 scoop".into(), serving_g: 31.0, per_serving: n(120.0, None, None), piece: "slice".into(), piece_g: 28.0, ..Default::default() };
        log(&mut j, "2026-03-10", MealType::Snack, &f, 1.0, "serving");
        f.per_serving.calories = Some(999.0);
        f.name = "Renamed".into();
        let again = detail(&f);
        assert_eq!(foods::amount(&again, Some(1.0), "serving", None).unwrap().nutrients.calories, Some(999.0));
        let v = day_view(&mut j, "2026-03-10", "2026-03-10").unwrap();
        assert_eq!((v.totals.calories, v.slots[3].entries[0].name.as_str(), v.slots[3].entries[0].tag), (Some(120.0), "Whey", "My Food"));
        assert_eq!(v.slots[3].entries[0].amount_text, "1 serving (31 g)");
        // a piece unit reads with its weight, grams read plainly, a Canada id gets its tag
        f.per_serving.calories = Some(120.0);
        log(&mut j, "2026-03-10", MealType::Snack, &f, 2.0, "piece:slice");
        let v = day_view(&mut j, "2026-03-10", "2026-03-10").unwrap();
        assert_eq!(v.slots[3].entries[1].amount_text, "2 slice (56 g)");
        let mut e = DiaryEntry { source: FoodRef::Bundled("C1234".into()), unit: "g".into(), amount: 150.0, grams: Some(150.0), ..Default::default() };
        assert_eq!((tag_of(&e.source), amount_text(&e).as_str()), ("Canada", "150 g"));
        e.source = FoodRef::Bundled("F321358".into());
        assert_eq!(tag_of(&e.source), "USDA");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn amounts_and_bad_days_are_refused() {
        let d = tdir("refused");
        let mut j = Journal::open(d.clone());
        let f = per100(1, n(10.0, None, None));
        for bad in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(from_food(&detail(&f), bad, "g").unwrap_err(), BAD_AMOUNT);
        }
        assert_eq!(from_food(&detail(&f), 1.0, "cup").unwrap_err(), "That unit doesn't work for this food.");
        let mut gone = detail(&f);
        gone.key = "zzz:abc".into();
        assert!(from_food(&gone, 1.0, "g").is_err());
        let e = from_food(&detail(&f), 1.0, "g").unwrap();
        assert!(add(&mut j, "2026-02-30", MealType::Lunch, e, 1).unwrap_err().contains("isn't a valid date"));
        j.save_dirty().unwrap();
        assert!(!d.join("2026-02.json").exists(), "a refused day touches no month");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn recipe_logs_by_serving_with_unknowns() {
        let d = tdir("recipe");
        let mut j = Journal::open(d.clone());
        let per = Nutrients { calories: Some(400.0), protein_g: Some(20.0), carbs_g: Some(50.0), ..Default::default() };
        let soup = foods::RecipeFood { uid: "u1".into(), name: "Tomato soup".into(), per_serving: Some(per) };
        // with a known weight it is measured in grams too
        let e = from_food(&foods::recipe_detail(&soup, Some(250.0), false), 1.5, "serving").unwrap();
        assert_eq!((e.source.clone(), e.per_100g, e.grams), (FoodRef::Recipe("u1".into()), true, Some(375.0)));
        add(&mut j, "2026-03-10", MealType::Dinner, e, 1).unwrap();
        // without one the basis is a serving and the entry counts servings
        let e = from_food(&foods::recipe_detail(&soup, None, false), 2.0, "serving").unwrap();
        assert_eq!((e.per_100g, e.grams, e.unit.as_str(), e.basis), (false, None, "serving", per));
        add(&mut j, "2026-03-10", MealType::Lunch, e, 2).unwrap();
        let v = day_view(&mut j, "2026-03-10", "2026-03-10").unwrap();
        assert_eq!((v.slots[2].totals.calories, v.slots[1].totals.calories, v.slots[1].totals.carbs), (Some(600.0), Some(800.0), Some(100.0)));
        assert_eq!((v.slots[1].entries[0].tag, v.slots[1].entries[0].amount_text.as_str(), v.slots[2].entries[0].amount_text.as_str()), ("Recipe", "2 serving", "1.5 serving (375 g)"));
        assert_eq!(v.slots[1].totals.fiber, None, "an unreported value stays unknown while the known ones are kept");
        // a recipe with no estimate still logs, with every value unknown
        let e = from_food(&foods::recipe_detail(&foods::RecipeFood { per_serving: None, ..soup }, None, false), 1.0, "serving").unwrap();
        add(&mut j, "2026-03-11", MealType::Lunch, e, 3).unwrap();
        let v = day_view(&mut j, "2026-03-11", "2026-03-10").unwrap();
        assert_eq!((v.slots[1].entries.len(), v.totals.calories, v.slots[1].entries[0].calories), (1, None, None));
        let _ = fs::remove_dir_all(&d);
    }
}
