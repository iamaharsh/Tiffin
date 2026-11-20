//! The Exercise commands: estimate, log, edit and delete a workout, and keep the person's own activities. Every
//! write goes through `mutate_journal`, so library.json is never touched; the rules live in
//! `recipe_box::tracker::exercise`. Each write answers with `crate::diary::view`, so the page gets the whole day back.

use crate::diary::Logged;
use crate::{mutate_journal, Shared};
use recipe_box::model;
use recipe_box::tracker::exercise::{self, Activities, ActivityRef, Estimate};
use recipe_box::tracker::journal::CustomActivity;

/// What an activity gives for a duration on `day`, with the working. Writes nothing.
pub(crate) fn estimate_in(shared: &Shared, day: &str, activity: &ActivityRef, minutes: f64) -> Result<Estimate, String> {
    exercise::estimate(&mut shared.lock().unwrap().journal, day, activity, minutes)
}

/// Log a workout into `day`. A single add ends the pending undo, as a single food add does (Phase 3 D-12).
pub(crate) fn log_in(shared: &Shared, day: &str, today: &str, activity: &ActivityRef, minutes: f64, kcal: Option<f64>) -> Result<Logged, String> {
    mutate_journal(shared, |st| {
        st.journal.take_undo();
        let name = exercise::log(&mut st.journal, day, activity, minutes, kcal, model::now_secs())?;
        Ok(Logged { view: crate::diary::view(st, day, today)?, name })
    })
}

/// What the Add Exercise dialog lists: Recent, My Activities and the common rows for an empty box, ranked rows for what was typed. Writes nothing.
pub(crate) fn activities_in(shared: &Shared, q: &str, today: &str) -> Result<Activities, String> {
    exercise::activities(&mut shared.lock().unwrap().journal, q, today)
}

/// Save one of the person's own activities (a new one, or a known uid replaced) and return its uid.
pub(crate) fn save_in(shared: &Shared, activity: CustomActivity) -> Result<String, String> {
    mutate_journal(shared, |st| exercise::save_activity(&mut st.journal, activity))
}

#[tauri::command]
pub(crate) fn exercise_activities(state: tauri::State<Shared>, q: String, today: String) -> Result<Activities, String> {
    activities_in(&state, &q, &today)
}

#[tauri::command]
pub(crate) fn exercise_estimate(state: tauri::State<Shared>, day: String, activity: ActivityRef, minutes: f64) -> Result<Estimate, String> {
    estimate_in(&state, &day, &activity, minutes)
}

#[tauri::command]
pub(crate) fn log_exercise(state: tauri::State<Shared>, day: String, today: String, activity: ActivityRef, minutes: f64, kcal: Option<f64>) -> Result<Logged, String> {
    log_in(&state, &day, &today, &activity, minutes, kcal)
}

#[tauri::command]
pub(crate) fn save_activity(state: tauri::State<Shared>, activity: CustomActivity) -> Result<String, String> {
    save_in(&state, activity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use recipe_box::model::MealType;
    use recipe_box::tracker::goals::{self, TargetSet};
    use recipe_box::tracker::journal::ExerciseBasis;
    use recipe_box::tracker::body;
    use std::sync::Mutex;

    fn tdir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("rb-desktop-exercise-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn open(d: &std::path::Path) -> Shared {
        Mutex::new(crate::load_state(d.to_path_buf()))
    }

    fn bouldering(shared: &Shared) -> ActivityRef {
        ActivityRef::Custom(save_in(shared, CustomActivity { uid: String::new(), name: "Bouldering".into(), basis: ExerciseBasis::Met(5.8) }).unwrap())
    }

    #[test]
    fn logging_exercise_writes_only_the_journal() {
        let d = tdir("only-journal");
        let shared = open(&d);
        let lib_before = std::fs::read(d.join("library.json")).unwrap();
        let snaps_before = shared.lock().unwrap().store.snapshots().len();
        {
            let mut st = shared.lock().unwrap();
            body::set_value(&mut st.journal, "2026-11-17", "2026-11-17", "weight", 80.0, 1).unwrap();
        }
        let r = bouldering(&shared);
        // a pending undo ends with a single add
        crate::diary::quick(&shared, "2026-11-17", "2026-11-17", MealType::Lunch, "Lunch", Some(500.0), None, None, None).unwrap();
        let uid = shared.lock().unwrap().journal.month("2026-11").unwrap().entries[0].uid.clone();
        crate::diary::remove(&shared, "2026-11-17", "2026-11-17", &uid).unwrap();
        let a = log_in(&shared, "2026-11-17", "2026-11-17", &r, 45.0, None).unwrap();
        assert_eq!(a.name, "Bouldering");
        assert_eq!(a.view.exercise.entries.len(), 1);
        assert_eq!(a.view.exercise.entries[0].kcal, Some(288));
        assert_eq!(a.view.planned_count, 0);
        assert!(shared.lock().unwrap().journal.take_undo().is_none(), "the add ended the pending undo");
        assert!(d.join("journal").join("2026-11.json").exists());
        assert!(d.join("journal").join("profile.json").exists(), "the activity is in the profile");
        assert_eq!(std::fs::read(d.join("library.json")).unwrap(), lib_before);
        assert_eq!(shared.lock().unwrap().store.snapshots().len(), snaps_before);
        assert!(log_in(&shared, "2026-11-17", "2026-11-17", &r, 0.0, None).is_err());
        assert!(estimate_in(&shared, "2026-11-17", &r, 45.0).unwrap().kcal == Some(288));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn exercise_moves_remaining_not_the_target() {
        let d = tdir("remaining");
        let shared = open(&d);
        {
            let mut st = shared.lock().unwrap();
            goals::put_target(st.journal.profile_mut().unwrap(), TargetSet { effective_from: "2026-11-01".into(), kcal: 2100, floor_kcal: 1200, ..Default::default() });
            body::set_value(&mut st.journal, "2026-11-17", "2026-11-17", "weight", 80.0, 1).unwrap();
        }
        let food = crate::diary::quick(&shared, "2026-11-17", "2026-11-17", MealType::Lunch, "Lunch", Some(1700.0), None, None, None).unwrap();
        let b = food.view.budget.unwrap();
        assert_eq!((b.target, b.remaining), (2100, Some(400)));
        let r = bouldering(&shared);
        let b = log_in(&shared, "2026-11-17", "2026-11-17", &r, 45.0, None).unwrap().view.budget.unwrap();
        assert_eq!((b.target, b.remaining), (2100, Some(688)));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn activity_lists_read_without_writing() {
        let d = tdir("lists");
        let shared = open(&d);
        let a = activities_in(&shared, "", "2026-11-17").unwrap();
        assert!(a.recent.is_empty() && a.mine.is_empty() && a.rows.is_empty());
        let r = bouldering(&shared);
        log_in(&shared, "2026-11-17", "2026-11-17", &r, 30.0, Some(120.0)).unwrap();
        let a = activities_in(&shared, "", "2026-11-17").unwrap();
        assert_eq!((a.recent.len(), a.mine.len()), (1, 1));
        assert!(activities_in(&shared, "bould", "2026-11-17").unwrap().rows[0].custom, "the one logged ranks first");
        assert!(activities_in(&shared, "", "not a day").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
