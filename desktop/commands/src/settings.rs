//! Settings commands shared by the desktop window and the web version: sidebar order, launch
//! page, preferences, backup/snapshot listing, snapshots, rollback, damaged-library empty start,
//! My Foods, and duplicate merging. Desktop-only settings commands (sync folders, inbox, Explorer,
//! native backups/restore, tracker export, online label lookup/OCR, self-tests) stay in the shell.

use crate::{mutate, replace_library, AppState, Shared};
use recipe_box::model::{self, Library, MyFood};
use recipe_box::{health, importer, nutrition, storage};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// One settings change; only the fields sent are touched.
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Change {
    sync_folder: Option<String>,
    auto_sync: Option<bool>,
    device_name: Option<String>,
    tracker_service: Option<String>,
    tracker_folder: Option<String>,
    tracker_auto_send: Option<bool>,
}

/// Store the sidebar's tab order; an id that isn't a tab refuses the whole change.
pub fn set_sidebar_order(state: &Shared, order: Vec<String>) -> Result<(), String> {
    mutate(state, |st| recipe_box::sidebar::set_order(&mut st.lib.settings, &order))
}

/// Make a tab the one Tiffin opens on.
pub fn set_launch_page(state: &Shared, page: String) -> Result<(), String> {
    mutate(state, |st| recipe_box::sidebar::set_launch_page(&mut st.lib.settings, &page))
}

pub fn set_settings(state: &Shared, change: Change) -> Result<(), String> {
    mutate(state, |st| {
        let set = &mut st.lib.settings;
        if let Some(v) = change.sync_folder {
            set.sync_folder = v.trim().to_string();
        }
        if let Some(v) = change.auto_sync {
            set.auto_sync = v;
        }
        if let Some(v) = change.device_name.filter(|v| !v.trim().is_empty()) {
            set.device_name = v.trim().to_string();
        }
        if let Some(v) = change.tracker_service.filter(|v| health::SERVICES.contains(&v.as_str())) {
            set.tracker_service = v;
        }
        if let Some(v) = change.tracker_folder {
            set.tracker_folder = v.trim().to_string();
        }
        if let Some(v) = change.tracker_auto_send {
            set.tracker_auto_send = v;
        }
        Ok(())
    })
}

#[derive(Serialize)]
pub struct Saved {
    path: String,
    when: String,
    recipes: usize,
    /// snapshots only
    reason: String,
    favorites: usize,
    /// backups only: the file has a food diary section
    has_diary: bool,
}

pub fn sync_dirs(lib: &Library) -> Vec<PathBuf> {
    Some(&lib.settings.sync_folder).filter(|s| !s.is_empty()).map(PathBuf::from).into_iter().collect()
}

/// The backup list, or with `picked` (the text of a file the person chose) the one row for that file.
/// Whether a backup has a diary is decided here, so the page never reads backup files itself.
pub fn backups(state: &Shared, picked: Option<String>) -> Result<Vec<Saved>, String> {
    if let Some(text) = picked {
        return picked_backup(&text).map(|r| vec![r]);
    }
    let (data, extra) = { let s = state.lock().unwrap(); (s.store.dir.clone(), sync_dirs(&s.lib)) };
    Ok(storage::list_backups(&data, &extra)
        .into_iter()
        .take(15)
        .map(|(p, created, n, has_diary)| Saved { path: p.display().to_string(), when: storage::fmt_stamp(created), recipes: n, reason: String::new(), favorites: 0, has_diary })
        .collect())
}

/// The row for a backup file the person picked (its text). The path is empty: it is restored from the text.
fn picked_backup(text: &str) -> Result<Saved, String> {
    let b = storage::parse_backup(text)?;
    Ok(Saved { path: String::new(), when: storage::fmt_stamp(b.created), recipes: b.library.recipes.len(), reason: String::new(), favorites: 0, has_diary: b.journal.is_some() })
}

pub fn snapshots(state: &Shared) -> Result<Vec<Saved>, String> {
    let s = state.lock().unwrap();
    Ok(s.store
        .snapshots()
        .into_iter()
        .take(40)
        .map(|x| Saved { path: x.path.display().to_string(), when: storage::fmt_stamp(x.taken), recipes: x.recipes, reason: x.reason, favorites: x.favorites, has_diary: false })
        .collect())
}

pub fn take_snapshot(state: &Shared) -> Result<(), String> {
    let mut g = state.lock().unwrap();
    let st = &mut *g;
    st.store.check_unlocked()?;
    st.store.snapshot(&st.lib, "taken by you")
}

/// Things every whole-library swap needs afterwards.
pub fn settle(st: &mut AppState) {
    st.lib.ensure_cuisines();
    model::assign_label_colors(&mut st.lib);
    nutrition::set_my_foods(&st.lib.my_foods);
}

/// Roll back to a Version History snapshot; the current version is saved first and settings stay.
pub fn rollback(state: &Shared, path: String) -> Result<String, String> {
    rollback_to(state, &PathBuf::from(&path))
}

/// The rollback itself, split from the command so a test can drive it.
pub fn rollback_to(state: &Shared, p: &Path) -> Result<String, String> {
    let known = state.lock().unwrap().store.snapshots().into_iter().any(|s| s.path == p);
    if !known {
        return Err("That version isn't in Version History any more.".into());
    }
    let mut old = storage::load_snapshot(p)?;
    storage::ensure_not_newer(&old)?;
    replace_library(state, |st| {
        st.store.snapshot(&st.lib, "before rollback")?;
        // While recovering from damage the in-memory settings are defaults, so the snapshot keeps its own.
        if !matches!(st.store.problem, Some(storage::Problem::Damaged { .. })) {
            old.settings = st.lib.settings.clone();
        }
        st.lib = old;
        settle(st);
        Ok("Rolled back".into())
    })
}

/// Start with an empty library (never the samples), after the damaged file has been kept. Refused unless the library is damaged.
pub fn start_empty(state: &Shared) -> Result<String, String> {
    empty_library(state)
}

fn empty_library(state: &Shared) -> Result<String, String> {
    replace_library(state, |st| {
        // Checked under the same lock as the swap, so nothing can unlock in between.
        if !matches!(st.store.problem, Some(storage::Problem::Damaged { .. })) {
            return Err("Start an Empty Library is only for a library file that couldn't be read. Nothing was changed.".into());
        }
        st.lib = Library::default();
        settle(st);
        Ok("Started an empty library".into())
    })
}

// ---- My Foods ----

pub fn my_foods(state: &Shared) -> Result<Vec<MyFood>, String> {
    Ok(state.lock().unwrap().lib.my_foods.clone())
}

/// Add a food or save an edit (a name another food has is refused), then re-estimate every recipe not typed in by hand.
pub fn save_my_food(state: &Shared, food: MyFood) -> Result<(), String> {
    // the crate decides what blocks a save (the form shows the same answer), so a page can't slip an invalid food in
    recipe_box::foods::check_food(&food).map_err(|p| p.message.to_string())?;
    mutate(state, |st| {
        nutrition::check_my_food_name(&st.lib, &food)?; // checked inside mutate, after the reload, so it sees the current list
        nutrition::save_my_food(&mut st.lib, MyFood { name: food.name.trim().to_string(), ..food });
        Ok(())
    })
}

pub fn delete_my_food(state: &Shared, id: u64) -> Result<(), String> {
    mutate(state, |st| {
        st.lib.my_foods.retain(|f| f.id != id);
        nutrition::refresh_estimates(&mut st.lib);
        Ok(())
    })
}

/// Merge every duplicate recipe into its older copy (a Version History snapshot first).
pub fn merge_duplicates(state: &Shared) -> Result<String, String> {
    mutate(state, |st| {
        st.store.snapshot(&st.lib, "before merging duplicates")?;
        Ok(match importer::merge_all_duplicates(&mut st.lib) {
            0 => "No duplicates found".into(),
            1 => "Merged 1 duplicate recipe".into(),
            n => format!("Merged {n} duplicate recipes"),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dispatch, foods::OffState, load_state, Services};
    use recipe_box::model::Nutrients;
    use recipe_box::tracker::journal;
    use serde_json::json;
    use std::sync::Mutex;

    fn state_in(name: &str) -> (PathBuf, Mutex<AppState>) {
        let d = crate::scratch_dir().join(format!("tiffin-commands-settings-{name}-{}", crate::test_pid()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        drop(load_state(d.clone())); // first run writes the sample library
        let shared = Mutex::new(load_state(d.clone()));
        (d, shared)
    }

    fn log(shared: &Shared, month: &str, food: &str) {
        let e = journal::DiaryEntry { day: format!("{month}-13"), name: food.into(), ..Default::default() };
        crate::mutate_journal(shared, |st| {
            st.journal.month_mut(month)?.entries.push(e);
            Ok(())
        })
        .unwrap();
    }

    fn bundle(months: &[(&str, &str)]) -> journal::JournalBundle {
        let mut b = journal::JournalBundle::default();
        for (m, food) in months {
            let e = journal::DiaryEntry { day: format!("{m}-13"), name: (*food).into(), ..Default::default() };
            b.months.insert((*m).into(), journal::JournalMonth { month: (*m).into(), entries: vec![e], ..Default::default() });
        }
        b
    }

    /// Every file in the journal folder (not the history folder) with its bytes.
    fn journal_files(d: &Path) -> Vec<(String, Vec<u8>)> {
        let mut v: Vec<_> = std::fs::read_dir(d.join("journal"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_file())
            .map(|e| (e.file_name().to_string_lossy().to_string(), std::fs::read(e.path()).unwrap()))
            .collect();
        v.sort();
        v
    }

    #[test]
    fn start_empty_only_unlocks_a_damaged_library() {
        let d = crate::scratch_dir().join(format!("tiffin-commands-empty-ok-{}", crate::test_pid()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        drop(load_state(d.clone()));
        let shared = Mutex::new(load_state(d.clone()));
        let main = std::fs::read(d.join("library.json")).unwrap();
        let recipes = shared.lock().unwrap().lib.recipes.len();
        assert!(recipes > 0);
        let err = empty_library(&shared).unwrap_err();
        assert!(err.contains("only for a library file that couldn't be read"), "{err}");
        assert_eq!(std::fs::read(d.join("library.json")).unwrap(), main);
        assert_eq!(shared.lock().unwrap().lib.recipes.len(), recipes);

        let d2 = crate::scratch_dir().join(format!("tiffin-commands-empty-bad-{}", crate::test_pid()));
        let _ = std::fs::remove_dir_all(&d2);
        std::fs::create_dir_all(&d2).unwrap();
        std::fs::write(d2.join("library.json"), "{\"recipes\": [").unwrap();
        let shared2 = Mutex::new(load_state(d2.clone()));
        assert_eq!(empty_library(&shared2), Ok("Started an empty library".to_string()));
        {
            let g = shared2.lock().unwrap();
            assert!(g.store.problem.is_none());
            assert!(g.lib.recipes.is_empty());
        }
        assert!(matches!(storage::Store::new(d2.clone(), true).load(), storage::LoadOutcome::Loaded { .. }));
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&d2);
    }

    #[test]
    fn rollback_never_touches_the_diary() {
        let (d, shared) = state_in("rollback-diary");
        log(&shared, "2026-11", "Soup");
        let before = journal_files(&d);
        let snap = {
            let mut g = shared.lock().unwrap();
            let st = &mut *g;
            st.store.snapshot(&st.lib, "test").unwrap();
            st.store.snapshots().into_iter().next().unwrap().path
        };
        assert_eq!(rollback_to(&shared, &snap), Ok("Rolled back".to_string()));
        assert_eq!(journal_files(&d), before);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn picked_backup_reports_its_diary() {
        let d = crate::scratch_dir().join(format!("tiffin-commands-picked-{}", crate::test_pid()));
        let _ = std::fs::remove_dir_all(&d);
        let lib = model::sample_library(model::today());
        let with = storage::backup_with_photos(&lib, &d.join("with"), None, Some(&bundle(&[("2026-11", "C")]))).unwrap();
        let without = storage::backup_to(&lib, &d.join("without")).unwrap();
        let row = picked_backup(&std::fs::read_to_string(&with).unwrap()).unwrap();
        assert!(row.has_diary && row.recipes == lib.recipes.len() && row.path.is_empty());
        assert!(!picked_backup(&std::fs::read_to_string(&without).unwrap()).unwrap().has_diary);
        assert_eq!(picked_backup("{}").err(), Some("This file isn't a Tiffin backup.".to_string()));
        assert!(!d.join("backups").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn settings_commands_dispatch_with_json() {
        let (d, state) = state_in("dispatch");
        let off = OffState::new(&d);
        let app = Services { state, off };

        // set_sidebar_order & set_launch_page
        let mut order: Vec<String> = recipe_box::sidebar::TABS.iter().map(|s| (*s).to_string()).collect();
        order.swap(0, 1);
        dispatch(&app, "set_sidebar_order", json!({ "order": order })).unwrap();
        assert_eq!(app.state.lock().unwrap().lib.settings.sidebar_order, order);
        assert!(dispatch(&app, "set_sidebar_order", json!({ "order": ["not_a_tab"] })).is_err());

        dispatch(&app, "set_launch_page", json!({ "page": "recipes" })).unwrap();
        assert_eq!(app.state.lock().unwrap().lib.settings.launch_page, "recipes");
        assert!(dispatch(&app, "set_launch_page", json!({ "page": "nope" })).is_err());

        // set_settings (partial changes across all fields: trims text, accepts valid service, ignores unknown)
        dispatch(
            &app,
            "set_settings",
            json!({ "change": { "sync_folder": "  /sync  ", "auto_sync": false, "device_name": "  Kitchen  ", "tracker_service": "MyFitnessPal", "tracker_folder": "  /exports  ", "tracker_auto_send": true } }),
        )
        .unwrap();
        dispatch(&app, "set_settings", json!({ "change": { "tracker_service": "UnknownApp", "sync_folder": "" } })).unwrap();
        {
            let set = &app.state.lock().unwrap().lib.settings;
            assert_eq!(set.sync_folder, "");
            assert!(!set.auto_sync);
            assert_eq!(set.device_name, "Kitchen");
            assert_eq!(set.tracker_service, "MyFitnessPal");
            assert_eq!(set.tracker_folder, "/exports");
            assert!(set.tracker_auto_send);
        }

        // take_snapshot, snapshots, rollback
        let orig_name = app.state.lock().unwrap().lib.recipes[0].name.clone();
        dispatch(&app, "take_snapshot", serde_json::Value::Null).unwrap();
        let snaps = dispatch(&app, "snapshots", serde_json::Value::Null).unwrap();
        let snap = snaps.as_array().unwrap().iter().find(|s| s["reason"] == "taken by you").unwrap();
        let snap_path = snap["path"].as_str().unwrap().to_string();
        assert!(!snap["when"].as_str().unwrap().is_empty());
        assert!(snap["favorites"].is_u64());
        assert_eq!(snap["has_diary"], false);
        assert!(snap["recipes"].as_u64().unwrap() > 0);

        app.state.lock().unwrap().lib.recipes[0].name = "Changed Name".into();
        assert_eq!(dispatch(&app, "rollback", json!({ "path": snap_path })).unwrap(), "Rolled back");
        assert_eq!(app.state.lock().unwrap().lib.recipes[0].name, orig_name);
        assert_eq!(dispatch(&app, "rollback", json!({ "path": "no-such-snapshot.json" })).unwrap_err(), "That version isn't in Version History any more.");

        // backups (list without args via null payload, picked backup text, invalid picked text)
        let lib_copy = app.state.lock().unwrap().lib.clone();
        let saved_backup = storage::backup_to(&lib_copy, &storage::backups_dir(&d)).unwrap();
        let listed = dispatch(&app, "backups", serde_json::Value::Null).unwrap();
        assert_eq!(listed.as_array().unwrap().len(), 1);
        assert_eq!(listed[0]["path"], saved_backup.display().to_string());
        assert!(!listed[0]["when"].as_str().unwrap().is_empty());
        assert_eq!(listed[0]["favorites"], 0);
        assert_eq!(listed[0]["has_diary"], false);

        let with_diary = storage::backup_with_photos(&lib_copy, &d.join("pick"), None, Some(&bundle(&[("2026-11", "Oats")]))).unwrap();
        let picked = dispatch(&app, "backups", json!({ "picked": std::fs::read_to_string(&with_diary).unwrap() })).unwrap();
        assert_eq!(picked.as_array().unwrap().len(), 1);
        assert_eq!(picked[0]["path"], "");
        assert!(!picked[0]["when"].as_str().unwrap().is_empty());
        assert_eq!(picked[0]["has_diary"], true);
        assert_eq!(dispatch(&app, "backups", json!({ "picked": "{}" })).unwrap_err(), "This file isn't a Tiffin backup.");

        // my_foods, save_my_food (validation + duplicate-name refusal), delete_my_food
        assert_eq!(dispatch(&app, "my_foods", serde_json::Value::Null).unwrap(), json!([]));
        let bad_food = MyFood { name: "No Cals".into(), ..Default::default() };
        assert!(dispatch(&app, "save_my_food", json!({ "food": bad_food })).is_err());
        let good_food = MyFood {
            name: "  Oat Milk  ".into(),
            serving: "1 cup".into(),
            serving_g: 240.0,
            per_serving: Nutrients { calories: Some(120.0), ..Default::default() },
            ..Default::default()
        };
        dispatch(&app, "save_my_food", json!({ "food": good_food })).unwrap();
        let dup_food = MyFood { name: "oat milk".into(), ..good_food.clone() };
        assert!(dispatch(&app, "save_my_food", json!({ "food": dup_food })).is_err(), "duplicate My Food name is refused");
        let foods = dispatch(&app, "my_foods", serde_json::Value::Null).unwrap();
        assert_eq!(foods.as_array().unwrap().len(), 1);
        assert_eq!(foods[0]["name"], "Oat Milk");
        let food_id = foods[0]["id"].as_u64().unwrap();
        dispatch(&app, "delete_my_food", json!({ "id": food_id })).unwrap();
        assert_eq!(dispatch(&app, "my_foods", serde_json::Value::Null).unwrap(), json!([]));

        // merge_duplicates
        assert_eq!(dispatch(&app, "merge_duplicates", serde_json::Value::Null).unwrap(), "No duplicates found");
        let before_count = {
            let mut st = app.state.lock().unwrap();
            let dup = st.lib.recipes[0].clone();
            st.lib.add_recipe(dup);
            st.lib.recipes.len()
        };
        assert_eq!(dispatch(&app, "merge_duplicates", serde_json::Value::Null).unwrap(), "Merged 1 duplicate recipe");
        assert_eq!(app.state.lock().unwrap().lib.recipes.len(), before_count - 1);

        // start_empty (refused on healthy library, unlocks damaged library; damaged library also refuses take_snapshot)
        assert!(dispatch(&app, "start_empty", serde_json::Value::Null).unwrap_err().contains("only for a library file that couldn't be read"));
        let d_bad = crate::scratch_dir().join(format!("tiffin-commands-settings-bad-{}", crate::test_pid()));
        let _ = std::fs::remove_dir_all(&d_bad);
        std::fs::create_dir_all(&d_bad).unwrap();
        std::fs::write(d_bad.join("library.json"), "{\"recipes\": [").unwrap();
        let bad_app = Services { state: Mutex::new(load_state(d_bad.clone())), off: OffState::new(&d_bad) };
        assert!(bad_app.state.lock().unwrap().store.problem.is_some());
        assert_eq!(dispatch(&bad_app, "take_snapshot", serde_json::Value::Null).unwrap_err(), storage::DAMAGED);
        assert_eq!(dispatch(&bad_app, "start_empty", serde_json::Value::Null).unwrap(), "Started an empty library");
        {
            let st = bad_app.state.lock().unwrap();
            assert!(st.store.problem.is_none(), "start_empty unlocked the damaged library");
            assert!(st.lib.recipes.is_empty());
        }

        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&d_bad);
    }
}
