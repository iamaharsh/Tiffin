//! The Diary page commands: log a food into a day's meal and read the day back. Every write goes
//! through `mutate_journal`, so library.json is never touched; the rules live in `recipe_box::tracker::diary`.

use crate::foods::OffState;
use crate::{mutate_journal, AppState, Shared};
use recipe_box::model::{self, MealType};
use recipe_box::tracker::diary::{self, DayView};
use serde::Serialize;

/// The day after a log: the whole view, plus the name of the food that was added.
#[derive(Serialize)]
pub(crate) struct Logged {
    view: DayView,
    name: String,
}

fn view(st: &mut AppState, day: &str, today: &str) -> Result<DayView, String> {
    diary::day_view(&mut st.journal, day, today)
}

fn day_of(shared: &Shared, day: &str, today: &str) -> Result<DayView, String> {
    view(&mut shared.lock().unwrap(), day, today)
}

/// Log `amount` of `unit` of the food `key` (a database food, My Food, opened online product or recipe).
/// The food is resolved before the journal lock is taken, and nothing here reaches the network.
pub(crate) fn log(shared: &Shared, off: &OffState, day: &str, today: &str, slot: MealType, key: &str, amount: f32, unit: &str) -> Result<Logged, String> {
    let entry = diary::from_food(&crate::foods::detail_of(shared, off, key, false)?, amount, unit)?;
    let name = entry.name.clone();
    mutate_journal(shared, |st| {
        diary::add(&mut st.journal, day, slot, entry, model::now_secs())?;
        Ok(Logged { view: view(st, day, today)?, name })
    })
}

/// One day's meals and totals. `day` and `today` are the page's local days (`YYYY-MM-DD`).
#[tauri::command]
pub(crate) fn diary_day(state: tauri::State<Shared>, day: String, today: String) -> Result<DayView, String> {
    day_of(&state, &day, &today)
}

#[tauri::command]
pub(crate) fn log_food(state: tauri::State<Shared>, off: tauri::State<OffState>, day: String, today: String, slot: MealType, key: String, amount: f32, unit: String) -> Result<Logged, String> {
    log(&state, &off, &day, &today, slot, &key, amount, &unit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use recipe_box::foods;
    use recipe_box::model::{MyFood, Nutrients};
    use std::path::Path;
    use std::sync::Mutex;

    fn tdir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("rb-desktop-diary-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn with_my_food(d: &Path) -> Shared {
        let shared = Mutex::new(crate::load_state(d.to_path_buf()));
        shared.lock().unwrap().lib.my_foods.push(MyFood { id: 7, name: "Vanilla whey".into(), serving: "1 scoop".into(), serving_g: 31.0, per_serving: Nutrients { calories: Some(120.0), ..Default::default() }, ..Default::default() });
        shared
    }

    #[test]
    fn logging_a_food_writes_only_the_journal() {
        let d = tdir("food");
        let shared = with_my_food(&d);
        let off = OffState::new(&d);
        let lib_before = std::fs::read(d.join("library.json")).unwrap();
        let snaps_before = shared.lock().unwrap().store.snapshots().len();
        let egg = foods::search("egg", &[], &[]).into_iter().find(|r| r.key.starts_with("db:")).unwrap().key;

        let a = log(&shared, &off, "2026-03-10", "2026-03-10", MealType::Breakfast, &egg, 100.0, "g").unwrap();
        let b = log(&shared, &off, "2026-03-10", "2026-03-10", MealType::Snack, "my:7", 2.0, "serving").unwrap();
        assert_eq!(a.view.slots[0].entries.len(), 1);
        assert_eq!((b.name.as_str(), b.view.slots[3].entries[0].calories), ("Vanilla whey", Some(240.0)));
        assert_eq!(b.view.slots[0].entries.len(), 1, "the view holds both entries");

        assert!(d.join("journal").join("2026-03.json").exists());
        assert_eq!(std::fs::read(d.join("library.json")).unwrap(), lib_before);
        assert_eq!(shared.lock().unwrap().store.snapshots().len(), snaps_before);
        assert_eq!(day_of(&shared, "2026-03-11", "2026-03-10").unwrap().slots.iter().map(|s| s.entries.len()).sum::<usize>(), 0);
        assert_eq!(log(&shared, &off, "2026-02-30", "2026-03-10", MealType::Lunch, "my:7", 1.0, "serving").err().map(|e| e.contains("isn't a valid date")), Some(true));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn logging_a_recipe_freezes_its_serving() {
        let d = tdir("recipe");
        let shared = with_my_food(&d);
        let off = OffState::new(&d);
        let (uid, per) = {
            let st = shared.lock().unwrap();
            let r = st.lib.recipes.iter().find(|r| r.nutrition.is_some_and(|n| n.calories.is_some())).unwrap();
            (r.uid.clone(), recipe_box::health::per_serving(r).unwrap())
        };
        let key = format!("recipe:{uid}");
        let a = log(&shared, &off, "2026-03-10", "2026-03-10", MealType::Dinner, &key, 1.5, "serving").unwrap();
        let expect = per.calories.unwrap() * 1.5;
        assert!((a.view.totals.calories.unwrap() - expect).abs() <= 1.0, "{:?} vs {expect}", a.view.totals.calories);
        assert_eq!(a.view.slots[2].entries[0].tag, "Recipe");
        // the recipe changes afterwards; the day does not
        shared.lock().unwrap().lib.recipes.iter_mut().for_each(|r| r.nutrition = Some(Nutrients { calories: Some(99999.0), ..Default::default() }));
        assert_eq!(day_of(&shared, "2026-03-10", "2026-03-10").unwrap().totals, a.view.totals);
        assert_eq!(log(&shared, &off, "2026-03-10", "2026-03-10", MealType::Dinner, "recipe:nope", 1.0, "serving").err().as_deref(), Some("That recipe isn't in the library any more."));
        let _ = std::fs::remove_dir_all(&d);
    }
}
