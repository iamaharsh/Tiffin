//! Settings commands that need the desktop (app/folder info, sync folders, native backups,
//! tracker exports, the Claude inbox, Explorer, online label lookup/OCR, self-tests).
//! Everything else about settings is shared, in tiffin_commands::settings.

use crate::{mutate, Shared};
use recipe_box::model::{self, Library, MyFood};
use recipe_box::tracker::journal;
use recipe_box::{cooking, health, labels, nutrition, storage};
#[cfg(desktop)]
use recipe_box::inbox;
use serde::Serialize;
use std::path::Path;
pub(crate) use tiffin_commands::settings::backup_parts;
use tiffin_commands::settings::{delete_health_data_in, run_self_tests, settings_info_in, Check, DesktopInfo, Info};

#[tauri::command]
pub(crate) fn settings_info(state: tauri::State<Shared>) -> Info {
    let onedrive = ["OneDrive", "OneDriveConsumer"].iter().find_map(|v| std::env::var(v).ok()).map(|p| Path::new(&p).join("Tiffin").display().to_string());
    let dropbox = storage::documents_dir().parent().map(|h| h.join("Dropbox")).filter(|d| d.exists()).map(|d| d.join("Tiffin").display().to_string());
    #[cfg(desktop)]
    let (inbox_dir, inbox_ready, instructions) = {
        let dir = inbox::inbox_dir();
        (dir.display().to_string(), dir.join(inbox::README_NAME).exists(), inbox::claude_instructions())
    };
    #[cfg(not(desktop))]
    let (inbox_dir, inbox_ready, instructions) = (String::new(), false, String::new());
    settings_info_in(
        &state,
        DesktopInfo {
            onedrive,
            dropbox,
            inbox_ready,
            inbox_dir,
            instructions,
        },
    )
}

/// Sync with the shared folder now (a snapshot is taken first, inside storage::sync_folder).
#[tauri::command]
pub(crate) async fn sync_now(state: tauri::State<'_, Shared>) -> Result<String, String> {
    mutate(&state, |st| storage::sync_folder(&mut st.lib, &mut st.store).map(|r| r.message))
}

/// The automatic sync the page runs at start and every few minutes: nothing happens unless a
/// folder is set and auto-sync is on and the library can be changed (not damaged or newer).
#[tauri::command]
pub(crate) async fn auto_sync(state: tauri::State<'_, Shared>) -> Result<Option<String>, String> {
    let on = {
        let s = state.lock().unwrap();
        !s.lib.settings.sync_folder.trim().is_empty() && s.lib.settings.auto_sync && s.store.check_unlocked().is_ok()
    };
    if !on {
        return Ok(None);
    }
    sync_now(state).await.map(Some)
}

/// One-file backup in Documents\Tiffin Backups (a test copy's own Backups folder), plus a library-only copy in the sync folder if set.
#[tauri::command]
pub(crate) async fn backup_now(state: tauri::State<'_, Shared>) -> Result<String, String> {
    let (lib, photos, jdir, into) = {
        let s = state.lock().unwrap();
        let (lib, photos, jdir) = backup_parts(&s)?;
        (lib, photos, jdir, storage::backups_dir(&s.store.dir))
    };
    tauri::async_runtime::spawn_blocking(move || backup_into(&lib, &photos, &jdir, &into)).await.map_err(|e| e.to_string())?
}

/// Delete all health data: the journal folder and the diary in every backup. The lock is held throughout, so no
/// diary change can write a cached month back; it runs off the main thread because large backups take a while.
#[tauri::command]
pub(crate) async fn delete_health_data(app: tauri::AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Manager;
        delete_health_data_in(&app.state::<Shared>())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Write the full backup (library, photos, diary and profile) into `backups`, and the library-only
/// copy into the sync folder when one is set. A diary month that can't be read is left out and named.
fn backup_into(lib: &Library, photos: &Path, journal_dir: &Path, backups: &Path) -> Result<String, String> {
    let (bundle, left_out) = journal::bundle_from_disk(journal_dir);
    let p = storage::backup_with_photos(lib, backups, Some(photos), bundle.as_ref()).map_err(|e| format!("Backup failed: {e}"))?;
    if !lib.settings.sync_folder.is_empty() {
        // PRIV-01: diary, exercise, body and profile never go to the sync folder
        let _ = storage::backup_with_photos(lib, Path::new(&lib.settings.sync_folder), Some(photos), None);
    }
    let mut msg = format!("Backed up to {}", p.display());
    if !left_out.is_empty() {
        msg.push_str(&format!(" These diary months couldn't be read and were left out: {}.", left_out.join(", ")));
    }
    Ok(msg)
}

/// Write a tracker file for every recipe (estimating nutrition where there is none yet).
#[tauri::command]
pub(crate) async fn send_all_to_tracker(state: tauri::State<'_, Shared>) -> Result<String, String> {
    state.lock().unwrap().store.check_unlocked()?;
    let (recipes, mine, svc, folder) = tracker_copy(&state.lock().unwrap().lib);
    let svc2 = svc.clone();
    let done = tauri::async_runtime::spawn_blocking(move || export_each(recipes, &mine, &svc2, &folder)).await.map_err(|e| e.to_string())?;
    let n = done.len();
    let _ = mutate(&state, |st| {
        let t = model::now_secs();
        for (id, calc) in done {
            if let Some(r) = st.lib.recipe_mut(id) {
                r.sent_to_tracker = Some(t);
                if r.nutrition.is_none() {
                    r.nutrition = calc;
                }
            }
        }
        Ok(())
    });
    Ok(format!("Prepared {n} recipe{} for {svc}", if n == 1 { "" } else { "s" }))
}

/// What a tracker export needs, copied in one lock so the My Foods it estimates with belong to the recipes it writes: the
/// recipes not in the trash, the My Foods, and the tracker's service and folder.
fn tracker_copy(lib: &Library) -> (Vec<model::Recipe>, Vec<MyFood>, String, String) {
    (lib.recipes.iter().filter(|r| !r.in_trash).cloned().collect(), lib.my_foods.clone(), lib.settings.tracker_service.clone(), lib.settings.tracker_folder.clone())
}

/// Write a tracker file for each recipe, estimating the ones with no nutrition yet against `mine`, the My Foods copied with the
/// recipes (the shared list can change while this runs). Gives each recipe written, with the estimate it got, if any.
fn export_each(recipes: Vec<model::Recipe>, mine: &[MyFood], svc: &str, folder: &str) -> Vec<(u64, Option<model::Nutrients>)> {
    let mut done = vec![];
    for mut r in recipes {
        let calc = r.nutrition.is_none().then(|| nutrition::calculate_with(mine, &r).total);
        if calc.is_some() {
            r.nutrition = calc.clone();
        }
        if health::export(&r, svc, folder).is_ok() {
            done.push((r.id, calc));
        }
    }
    done
}

#[cfg(desktop)]
#[tauri::command]
pub(crate) fn setup_inbox() -> Result<String, String> {
    inbox::setup_inbox().map(|d| format!("Inbox ready: {}", d.display()))
}

/// Open one of the app's own folders in Explorer (only these, never a path from the page).
#[tauri::command]
pub(crate) fn open_folder(state: tauri::State<Shared>, which: String) -> Result<(), String> {
    let dir = match which.as_str() {
        #[cfg(desktop)]
        "inbox" => inbox::inbox_dir(),
        "backups" => storage::backups_dir(&state.lock().unwrap().store.dir),
        "tracker" => {
            let set = &state.lock().unwrap().lib.settings;
            health::folder_for(&set.tracker_service, &set.tracker_folder)
        }
        _ => return Err("Unknown folder.".into()),
    };
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    cooking::open_external(&dir.display().to_string()).then_some(()).ok_or_else(|| "Couldn't open the folder.".into())
}

// ---- My Foods (online lookup & Windows label OCR) ----

/// What a product link, barcode or label photo filled in; the page merges it into the open form.
#[derive(Serialize)]
pub(crate) struct Guess {
    food: MyFood,
    source: String,
    missing: Vec<&'static str>,
    /// Sentences to check against the pack before saving (a misread-looking value, a weight worked out from ml).
    check: Vec<&'static str>,
    /// Calories, protein, fat and carbs all read, and the calories fit them; if not, a slower reader is worth trying.
    complete: bool,
}

impl From<labels::LabelGuess> for Guess {
    fn from(g: labels::LabelGuess) -> Self {
        let complete = labels::is_complete(&g);
        Guess { food: g.food, source: g.source, missing: g.missing, check: g.check, complete }
    }
}

/// A product link or a barcode (Open Food Facts) → label numbers. Goes online; a barcode with no saved contact email is refused with `needs_email`.
#[tauri::command]
pub(crate) async fn label_lookup(state: tauri::State<'_, Shared>, input: String) -> Result<Guess, String> {
    let email = state.lock().unwrap().lib.settings.off_email.clone();
    tauri::async_runtime::spawn_blocking(move || labels::lookup(input.trim(), &email).map(Guess::from)).await.map_err(|e| e.to_string())?
}

/// Text the phone's recognizer read from a label photo (one reading per way up) → label numbers.
#[tauri::command]
pub(crate) fn label_text(texts: Vec<String>, name: String) -> Result<Guess, String> {
    let name: String = name.chars().filter(|c| c.is_alphanumeric() || " .-_".contains(*c)).take(60).collect();
    labels::from_texts(&texts, &name).map(Guess::from)
}

/// A photo of the Nutrition Facts panel (raw bytes, `name` header) → label numbers, read
/// offline with Windows' own text recognition. Fast: the careful reader is a separate call.
#[tauri::command]
pub(crate) async fn label_photo(request: tauri::ipc::Request<'_>) -> Result<Guess, String> {
    read_photo(&request, |tmp| labels::from_photo(tmp)).await
}

/// Is the slower, more accurate reader installed (its folder is inside the data folder; nothing is bundled)?
#[tauri::command]
pub(crate) fn label_reader_ready(state: tauri::State<Shared>) -> bool {
    labels::reader_ready(&state.lock().unwrap().store.dir.join("reader"))
}

/// The same photo read by a small local vision model: about 5 to 10 s, for when the fast reading left something out.
#[tauri::command]
pub(crate) async fn label_photo_careful(state: tauri::State<'_, Shared>, request: tauri::ipc::Request<'_>) -> Result<Guess, String> {
    let dir = state.lock().unwrap().store.dir.join("reader");
    read_photo(&request, move |tmp| labels::from_photo_careful(tmp, &dir)).await
}

/// Raw photo bytes from a request → temp file → `read` on a worker thread → the label numbers.
async fn read_photo(request: &tauri::ipc::Request<'_>, read: impl FnOnce(&Path) -> Result<labels::LabelGuess, String> + Send + 'static) -> Result<Guess, String> {
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("No picture was sent.".into());
    };
    let name: String = request.headers().get("name").and_then(|v| v.to_str().ok()).unwrap_or("label").chars().filter(|c| c.is_alphanumeric() || " .-_".contains(*c)).take(60).collect();
    let tmp = std::env::temp_dir().join(format!("recipebox-label-in-{}", std::process::id()));
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    let res = tauri::async_runtime::spawn_blocking({
        let tmp = tmp.clone();
        move || read(&tmp)
    })
    .await
    .map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&tmp);
    let mut g = res?;
    g.source = format!("Photo of the label ({name})");
    Ok(g.into())
}

/// The release checks (timers, step-by-step, video links, site rules, the ingredient reader,
/// data safety), run against the sample library so nothing of the person's is touched.
#[tauri::command]
pub(crate) async fn self_tests(state: tauri::State<'_, Shared>) -> Result<Vec<Check>, String> {
    let overrides = state.lock().unwrap().lib.rule_overrides.clone();
    tauri::async_runtime::spawn_blocking(move || run_self_tests(overrides)).await.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Every backup file in a folder, newest name last, read back.
    fn backups_in(dir: &Path) -> Vec<storage::BackupFile> {
        let mut names: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == storage::BACKUP_EXT)).collect();
        names.sort();
        names.iter().map(|p| storage::read_backup(p).unwrap()).collect()
    }

    #[test]
    fn tracker_export_estimates_against_the_copied_my_foods() {
        crate::test_turn(); // it sets the estimator's shared My Foods
        let d = std::env::temp_dir().join(format!("rb-desktop-tracker-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let shake = |name: &str, kcal: f32| MyFood { name: name.into(), aliases: "zqx shake mix".into(), serving_g: 30.0, per_serving: model::Nutrients { calories: Some(kcal), ..Default::default() }, ..Default::default() };
        nutrition::set_my_foods(&[shake("Zqx Shared", 50.0)]); // the shared list changed after the recipes were copied
        let r = model::Recipe { id: 7, name: "Zqx Shake".into(), ingredients: "2 scoops zqx shake mix".into(), servings: "1".into(), ..Default::default() };
        let kept = model::Recipe { id: 8, name: "Zqx Kept".into(), servings: "1".into(), nutrition: Some(model::Nutrients { calories: Some(300.0), ..Default::default() }), ..Default::default() };
        let done = export_each(vec![r, kept], &[shake("Zqx Copied", 120.0)], "Cronometer", &d.display().to_string());
        nutrition::set_my_foods(&[]);
        let csv = |name: &str| std::fs::read_to_string(d.join(format!("{name}.csv"))).unwrap_or_default();
        let (estimated, stored) = (csv("Zqx Shake"), csv("Zqx Kept"));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(done.iter().map(|x| x.0).collect::<Vec<_>>(), vec![7, 8], "both recipes are written");
        let kcal = done[0].1.as_ref().and_then(|n| n.calories);
        assert!(kcal.is_some_and(|k| (k - 240.0).abs() < 0.5), "the estimate uses the My Foods copied with the recipes: {kcal:?}");
        assert!(estimated.contains(",240,"), "the file has that estimate: {estimated}");
        assert!(done[1].1.is_none() && stored.contains(",300,"), "a recipe that has nutrition keeps it: {stored}");
    }

    #[test]
    fn tracker_copy_takes_the_my_foods_with_the_recipes() {
        let mut lib = model::sample_library(model::today());
        lib.my_foods = vec![MyFood { name: "Zqx Copied".into(), ..Default::default() }];
        lib.recipes[0].in_trash = true;
        lib.settings.tracker_service = "Zqx Service".into();
        lib.settings.tracker_folder = "zqx-folder".into();
        let (recipes, mine, svc, folder) = tracker_copy(&lib);
        assert_eq!(mine.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Zqx Copied"], "the My Foods come with the recipes");
        assert_eq!(recipes.len(), lib.recipes.len() - 1, "a recipe in the trash isn't sent");
        assert_eq!((svc.as_str(), folder.as_str()), ("Zqx Service", "zqx-folder"));
    }

    #[test]
    fn sync_folder_backup_has_no_journal() {
        use recipe_box::model::Nutrients;
        use recipe_box::tracker::journal::DiaryEntry;
        let d = std::env::temp_dir().join(format!("rb-desktop-privsync-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let shared = std::sync::Mutex::new(crate::load_state(d.clone()));
        shared.lock().unwrap().lib.settings.sync_folder = d.join("sync").display().to_string();
        let sentinel = DiaryEntry { day: "2026-11-13".into(), name: "SENTINEL-DIARY-7731".into(), basis: Nutrients { calories: Some(100.0), ..Default::default() }, ..Default::default() };
        crate::mutate_journal(&shared, |st| {
            let m = st.journal.month_mut("2026-11")?;
            m.entries.push(sentinel.clone());
            m.exercise.push(journal::ExerciseEntry { uid: "x1".into(), day: "2026-11-13".into(), name: "SENTINEL-EXERCISE-4411".into(), minutes: 30.0, est_kcal: Some(90.0), ..Default::default() });
            m.body.push(journal::BodyEntry { uid: "b1".into(), day: "2026-11-13".into(), measure: "waist".into(), value: 123.456, ..Default::default() });
            let template = recipe_box::tracker::goals::Template { id: 1, name: "SENTINEL-TEMPLATE-5523".into(), kcal_offset: 300, ..Default::default() };
            st.journal.profile_mut()?.targets.push(recipe_box::tracker::goals::TargetSet { effective_from: "2026-11-13".into(), kcal: 2100, templates: vec![template], ..Default::default() });
            Ok(())
        })
        .unwrap();
        let parts = || backup_parts(&shared.lock().unwrap()).unwrap();
        let (lib, photos, jdir) = parts();
        let msg = backup_into(&lib, &photos, &jdir, &d.join("backups")).unwrap();
        assert!(msg.starts_with("Backed up to ") && !msg.contains("left out"), "{msg}");
        let full = std::fs::read_dir(d.join("backups")).unwrap().flatten().next().unwrap().path();
        let text = std::fs::read_to_string(&full).unwrap();
        assert!(text.contains("SENTINEL-DIARY-7731") && text.contains("\"journal\""));
        for marker in ["SENTINEL-EXERCISE-4411", "SENTINEL-TEMPLATE-5523", "123.456"] {
            assert!(text.contains(marker), "the full backup holds {marker}");
        }
        assert_eq!(storage::read_backup(&full).unwrap().journal.unwrap().months.keys().collect::<Vec<_>>(), vec!["2026-11"]);
        let synced = std::fs::read_dir(d.join("sync")).unwrap().flatten().next().unwrap().path();
        let text = std::fs::read_to_string(&synced).unwrap();
        for marker in ["SENTINEL-DIARY-7731", "SENTINEL-EXERCISE-4411", "SENTINEL-TEMPLATE-5523", "123.456"] {
            assert!(!text.contains(marker), "the sync-folder copy never holds {marker}");
        }
        assert!(!text.contains("journal"));
        assert!(storage::read_backup(&synced).unwrap().journal.is_none());

        // a damaged month is left out and named; the backup still happens
        std::fs::write(d.join("journal").join("2026-10.json"), "{\"entries\": [").unwrap();
        let msg = backup_into(&lib, &photos, &jdir, &d.join("backups")).unwrap();
        assert!(msg.contains("2026-10"), "{msg}");
        let all = backups_in(&d.join("backups"));
        assert_eq!(all.len(), 2);
        assert!(all.iter().all(|b| b.journal.as_ref().is_some_and(|j| j.months.keys().collect::<Vec<_>>() == vec!["2026-11"])));

        // no journal files at all: no diary section
        let e = d.join("empty");
        let msg = backup_into(&lib, &photos, &e.join("journal"), &e.join("backups")).unwrap();
        assert!(!msg.contains("left out"));
        assert!(backups_in(&e.join("backups"))[0].journal.is_none());
        let _ = std::fs::remove_dir_all(&d);
    }
}
