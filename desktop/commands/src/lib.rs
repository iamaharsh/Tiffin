//! The commands Tiffin's screens call, shared by the desktop window (Tauri, `tauri` feature) and
//! the web version (WebAssembly, through [`dispatch`]). Each command is a plain function taking the
//! shared state; the [`commands!`] list at the bottom names each one once for both.

pub mod grocery;
pub mod meals;
pub mod menus;
pub mod pantry;
pub mod reports;

use recipe_box::model::{self, GroceryList, Library, MealType, PantryItem};
use recipe_box::{nutrition, storage, tracker};
use std::path::PathBuf;
use std::sync::Mutex;

/// Everything the commands work on: the library, its store, and the diary.
pub struct AppState {
    pub lib: Library,
    pub store: storage::Store,
    /// Grocery lists and pantry as they were before the last removal, for Undo.
    pub undo: Option<(Vec<GroceryList>, Vec<PantryItem>)>,
    /// Diary month files and the profile, in the journal folder beside library.json.
    pub journal: tracker::journal::Journal,
    /// A page holds typed input that is not saved yet (set by the page through set_unsaved); an update install waits for it.
    pub unsaved: bool,
}

pub type Shared = Mutex<AppState>;

pub const GONE: &str = "That recipe isn't in the library any more.";

/// Open the library and the diary in `data_dir`: a first run gets the sample library, older
/// libraries get cuisines, label colours and newer nutrition estimates, and a damaged or newer
/// library stays as it is on disk.
pub fn load_state(data_dir: PathBuf) -> AppState {
    let journal = tracker::journal::Journal::open(tracker::journal::journal_dir(&data_dir));
    let mut store = storage::Store::new(data_dir, false);
    // Samples only for a true first run. A damaged file gives an empty placeholder in memory and no save at all.
    let (mut lib, first_run) = match store.load() {
        storage::LoadOutcome::Loaded { lib } => (lib, false),
        storage::LoadOutcome::Missing => (model::sample_library(model::today()), true),
        storage::LoadOutcome::Damaged => (Library::default(), false),
        // A newer library stays in memory so browsing, cook mode and timers work; the store refuses every save.
        storage::LoadOutcome::TooNew { lib } => (lib, false),
    };
    let cuisines = lib.ensure_cuisines();
    let labels = model::assign_label_colors(&mut lib);
    nutrition::set_my_foods(&lib.my_foods);
    // Newer nutrition estimator: redo the saved estimates once (never ones typed in by hand), with a
    // snapshot first so the old numbers can be brought back. `modified` stays as it is, so this device
    // does not win every later sync conflict.
    let mut estimates = false;
    if store.problem.is_none() && lib.nutrition_estimator < nutrition::ESTIMATOR_VERSION {
        // no snapshot, no rewrite: the old estimates stay and the next start tries again
        if first_run || store.snapshot(&lib, "before updating nutrition estimates").is_ok() {
            for r in lib.recipes.iter_mut().filter(|r| !r.nutrition_edited) {
                r.nutrition = Some(nutrition::calculate(r).total);
            }
            lib.nutrition_estimator = nutrition::ESTIMATOR_VERSION;
            estimates = true;
        }
    }
    if (first_run || cuisines || labels || estimates) && store.problem.is_none() {
        let _ = store.save(&lib);
    }
    AppState { lib, store, undo: None, journal, unsaved: false }
}

/// Change the library and save. This app is the only writer; a change is refused only while the
/// library is damaged (DAMAGED) or from a newer version (READ_ONLY).
pub fn mutate<T>(state: &Shared, f: impl FnOnce(&mut AppState) -> Result<T, String>) -> Result<T, String> {
    // Any other change ends the grocery/pantry Undo, so Undo can't throw that change away.
    mutate_keeping_undo(state, |st| {
        let out = f(st)?;
        st.undo = None;
        Ok(out)
    })
}

/// Swap the whole library (restore a backup or a saved version, start empty). The only way out of
/// the damaged state: it refuses unless the damaged file has a verified copy, runs `f` while the
/// store is still read-only (so no "before restore" snapshot of the empty placeholder is taken),
/// then unlocks and saves. The damaged file is overwritten only because its copy exists, and it
/// never reaches `.bak` (the save gate sees the copied stamp).
pub fn replace_library<T>(state: &Shared, f: impl FnOnce(&mut AppState) -> Result<T, String>) -> Result<T, String> {
    replace_library_then(state, f, |_| Ok(()))
}

/// [`replace_library`] plus a step that runs only after the library file was saved, under the same lock
/// (a restore replaces the diary here, so a failed library save can't leave the diary replaced and the library not).
pub fn replace_library_then<T>(state: &Shared, f: impl FnOnce(&mut AppState) -> Result<T, String>, after: impl FnOnce(&mut AppState) -> Result<(), String>) -> Result<T, String> {
    // Not through mutate on purpose: mutate refuses while the library is damaged and this is the
    // only way out of that state. It keeps mutate's single lock and gated save.
    let mut guard = state.lock().unwrap();
    let st = &mut *guard;
    st.store.can_replace()?;
    let out = f(st)?;
    st.lib.format = model::LIBRARY_FORMAT; // a restored or rolled-back older library is saved in this build's format, so an older build opens it read-only (newer ones were refused by ensure_not_newer)
    st.store.clear_damage();
    st.undo = None;
    st.store.save(&st.lib)?;
    after(st)?;
    Ok(out)
}

/// [`mutate`] for the removals that set up Undo, and for Undo itself.
pub fn mutate_keeping_undo<T>(state: &Shared, f: impl FnOnce(&mut AppState) -> Result<T, String>) -> Result<T, String> {
    let mut guard = state.lock().unwrap();
    let st = &mut *guard;
    st.store.check_unlocked()?;
    let out = f(st)?;
    st.store.save(&st.lib)?;
    Ok(out)
}

/// Change the diary or profile and save the journal files that changed. It never touches
/// library.json (no save, no library snapshot), and it doesn't check the library's lock: a damaged
/// or newer library must not block the diary. Each journal file guards itself. When `f` or the save
/// fails, the unsaved change is dropped from memory too (and the pending undo goes back), so what the
/// next read shows is what is on disk.
pub fn mutate_journal<T>(state: &Shared, f: impl FnOnce(&mut AppState) -> Result<T, String>) -> Result<T, String> {
    let mut guard = state.lock().unwrap();
    let st = &mut *guard;
    let out = f(st).and_then(|v| st.journal.save_dirty().map(|_| v));
    if out.is_err() {
        st.journal.discard_unsaved();
    }
    out
}

/// Names each command once: `module::name(arg: Type, …) -> Ok;` for a function
/// `module::name(&Shared, arg, …) -> Result<Ok, String>`. Gives [`NAMES`], the web's [`dispatch`]
/// (arguments by their camelCase names, as Tauri sends them), and with the `tauri` feature the
/// desktop's Tauri commands and [`tauri_handler`].
macro_rules! commands {
    ($( $module:ident :: $name:ident ( $( $arg:ident : $ty:ty ),* $(,)? ) -> $ok:ty ; )*) => {
        /// Every command in the shared list, by the name the screens call it.
        pub const NAMES: &[&str] = &[$( stringify!($name) ),*];

        /// Run one command by name with its arguments as JSON, and answer as JSON: the web
        /// version's stand-in for Tauri's invoke.
        pub fn dispatch(state: &Shared, name: &str, args: serde_json::Value) -> Result<serde_json::Value, String> {
            let args = if args.is_null() { serde_json::json!({}) } else { args };
            match name {
                $( stringify!($name) => {
                    #[derive(serde::Deserialize)]
                    #[serde(rename_all = "camelCase")]
                    struct Args { $( $arg: $ty ),* }
                    let Args { $( $arg ),* } = serde_json::from_value(args).map_err(|e| format!("Bad arguments for {name}: {e}"))?;
                    serde_json::to_value($module::$name(state, $( $arg ),*)?).map_err(|e| e.to_string())
                } )*
                _ => Err(format!("Unknown command {name}")),
            }
        }

        #[cfg(feature = "tauri")]
        mod tauri_commands {
            use super::*;
            // private on purpose: a public #[tauri::command] exports its helper macros at the crate root
            $(
                #[tauri::command]
                fn $name(state: tauri::State<'_, Shared>, $( $arg: $ty ),*) -> Result<$ok, String> {
                    $module::$name(&state, $( $arg ),*)
                }
            )*

            pub fn handler<R: tauri::Runtime>() -> impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static {
                tauri::generate_handler![$( $name ),*]
            }
        }

        /// The desktop's Tauri handler for every command in the shared list.
        #[cfg(feature = "tauri")]
        pub use tauri_commands::handler as tauri_handler;
    };
}

commands! {
    meals::meals(from: i32, to: i32) -> Vec<meals::MealOut>;
    meals::update_meal(id: u64, day: Option<i32>, kind: Option<MealType>) -> ();
    meals::remove_meals(ids: Vec<u64>, from: Option<i32>, to: Option<i32>) -> Vec<model::Meal>;
    meals::restore_meals(meals: Vec<model::Meal>) -> ();
    menus::menus() -> Vec<menus::MenuOut>;
    menus::new_menu() -> u64;
    menus::save_menu(id: u64, name: String, days: u32, entries: Vec<model::MenuEntry>) -> ();
    menus::delete_menu(id: u64) -> model::Menu;
    menus::restore_menu(menu: model::Menu) -> ();
    menus::apply_menu(id: u64, start: i32) -> usize;
    reports::report_view(range: tracker::body::BodyRange, today: String) -> tracker::reports::Report;
    grocery::groceries(list: u64) -> grocery::Groceries;
    grocery::grocery_preview(id: u64, times: u32, skip: bool) -> grocery::Preview;
    grocery::add_recipe_to_list(id: u64, list: u64, times: u32, skip: bool) -> String;
    grocery::plan_preview(from: i32, to: i32, skip: bool) -> grocery::Preview;
    grocery::add_plan_to_list(list: u64, from: i32, to: i32, skip: bool) -> String;
    grocery::add_item(list: u64, text: String) -> ();
    grocery::update_item(list: u64, id: u64, change: grocery::ItemChange) -> ();
    grocery::remove_item(list: u64, id: u64) -> Option<String>;
    grocery::new_list(name: String) -> u64;
    grocery::rename_list(list: u64, name: String) -> ();
    grocery::delete_list(list: u64) -> Option<String>;
    grocery::clear_items(list: u64, all_lists: bool, pantry: bool, which: u8) -> Option<String>;
    grocery::remove_pantry_items(list: u64) -> Option<String>;
    grocery::move_bought_to_pantry(list: u64) -> Option<String>;
    grocery::undo_groceries() -> ();
    grocery::set_grocery_by_recipe(on: bool) -> ();
    pantry::pantry() -> pantry::Pantry;
    pantry::add_pantry(text: String) -> ();
    pantry::update_pantry(item: pantry::PantryEdit) -> ();
    pantry::delete_pantry(id: u64) -> Option<String>;
    pantry::remove_expired() -> Option<String>;
    pantry::remove_out_of_stock() -> Option<String>;
    pantry::pantry_to_list(ids: Vec<u64>, list: u64) -> String;
    pantry::set_pantry_sort(sort: u8) -> ();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn state(name: &str) -> Shared {
        let dir = std::env::temp_dir().join(format!("tiffin-commands-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let journal = tracker::journal::Journal::open(tracker::journal::journal_dir(&dir));
        let mut lib = Library::default();
        lib.recipes.push(recipe_box::model::Recipe { id: 1, name: "Soup".into(), ..Default::default() });
        lib.next_id = 2;
        Mutex::new(AppState { lib, store: storage::Store::new(dir, false), undo: None, journal, unsaved: false })
    }

    #[test]
    fn the_web_calls_commands_by_name_with_json() {
        let s = state("dispatch");
        s.lock().unwrap().lib.meals.push(model::Meal { id: 7, day: 10, recipe_id: Some(1), kind: MealType::Lunch, ..Default::default() });
        let got = dispatch(&s, "meals", json!({ "from": 9, "to": 11 })).unwrap();
        assert_eq!(got[0]["id"], 7);
        // camelCase keys like Tauri's, Option arguments may be left out
        dispatch(&s, "update_meal", json!({ "id": 7, "day": 12 })).unwrap();
        assert_eq!(s.lock().unwrap().lib.meals[0].day, 12);
        let removed = dispatch(&s, "remove_meals", json!({ "ids": [7] })).unwrap();
        assert!(s.lock().unwrap().lib.meals.is_empty());
        dispatch(&s, "restore_meals", json!({ "meals": removed })).unwrap();
        assert_eq!(s.lock().unwrap().lib.meals.len(), 1);
        // the change was saved, as through Tauri
        assert!(s.lock().unwrap().store.dir.join("library.json").exists());
    }

    #[test]
    fn a_wrong_call_is_an_error_not_a_panic() {
        let s = state("wrong");
        assert_eq!(dispatch(&s, "no_such_thing", json!({})).unwrap_err(), "Unknown command no_such_thing");
        assert!(dispatch(&s, "meals", json!({ "from": "monday" })).unwrap_err().starts_with("Bad arguments for meals"));
        assert!(dispatch(&s, "update_meal", json!({ "id": 99 })).is_err(), "a missing meal is the command's own error");
        // like Tauri: no arguments may come as null, and keys a command doesn't take are ignored
        assert_eq!(dispatch(&s, "meals", json!({ "from": 0, "to": 1, "extra": true })).unwrap(), json!([]));
        assert!(dispatch(&s, "meals", serde_json::Value::Null).unwrap_err().starts_with("Bad arguments for meals"), "null is no arguments, and meals needs two");
    }

    /// Through Tauri's own IPC (mock runtime): the names and camelCase arguments the screens send.
    #[cfg(feature = "tauri")]
    #[test]
    fn the_desktop_calls_the_same_commands_through_tauri() {
        use tauri::test::{get_ipc_response, mock_builder, mock_context, noop_assets, INVOKE_KEY};
        use tauri::Manager;
        let app = mock_builder().manage(state("tauri")).invoke_handler(tauri_handler()).build(mock_context(noop_assets())).unwrap();
        let w = tauri::WebviewWindowBuilder::new(&app, "main", Default::default()).build().unwrap();
        let call = |cmd: &str, body: serde_json::Value| {
            let req = tauri::webview::InvokeRequest {
                cmd: cmd.into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: "http://tauri.localhost".parse().unwrap(),
                body: tauri::ipc::InvokeBody::Json(body),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_string(),
            };
            get_ipc_response(&w, req).map(|r| r.deserialize::<serde_json::Value>().unwrap())
        };
        app.state::<Shared>().lock().unwrap().lib.meals.push(model::Meal { id: 7, day: 10, recipe_id: Some(1), ..Default::default() });
        assert_eq!(call("meals", json!({ "from": 9, "to": 11 })).unwrap()[0]["id"], 7);
        call("update_meal", json!({ "id": 7, "day": 12 })).unwrap();
        assert_eq!(app.state::<Shared>().lock().unwrap().lib.meals[0].day, 12);
        assert!(call("update_meal", json!({ "id": 99 })).is_err());
    }

    #[test]
    fn a_first_run_opens_the_samples_and_saves_them() {
        let dir = std::env::temp_dir().join(format!("tiffin-commands-first-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut st = load_state(dir.clone());
        assert!(!st.lib.recipes.is_empty(), "the sample library");
        assert!(dir.join("library.json").exists(), "saved on the first run");
        // change what is on disk: the second start must open that, not fresh samples
        st.lib.recipes[0].name = "Only on disk".into();
        st.lib.recipes.truncate(1);
        st.store.save(&st.lib).unwrap();
        let again = load_state(dir.clone());
        assert_eq!(again.lib.recipes.len(), 1, "the second start opens what was saved");
        assert_eq!(again.lib.recipes[0].name, "Only on disk");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_listed_name_is_unique() {
        let mut names = NAMES.to_vec();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), NAMES.len());
    }
}
