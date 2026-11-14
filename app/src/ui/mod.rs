//! Main window: menu bar, sidebar, section routing, dialogs, autosave, inbox and screenshots.

mod groceries;
mod myfoods;
mod meals;
mod pantry;
mod photos;
mod recipes;
mod review;
mod settings;
pub mod widgets;

use crate::cooking::{StepMode, Timer};
use crate::importer::{self, DuplicateMatch, ImportResult};
use crate::inbox::{self, InboxItem};
use crate::model::{self, Library, MealType, Recipe};
use crate::selftest::TestResult;
use crate::storage::{self, Store};
use eframe::egui::{self, pos2, vec2, Align2, Color32, Rect, Sense, Stroke};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use widgets::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    Recipes,
    Browser,
    Groceries,
    Pantry,
    Meals,
    Menus,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CatSel {
    All,
    Recent,
    TopRated,
    Favorites,
    Uncategorized,
    Trash,
    Category(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ViewMode {
    List,
    Compact,
    Grid,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecipeSort {
    Name,
    Rating,
    MostRecent,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MealView {
    Day,
    Week,
    Month,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DupChoice {
    Merge,
    KeepBoth,
}

/// The cleanup/review page shown after an import.
pub struct Review {
    pub recipe: Recipe,
    pub ing_lines: Vec<String>,
    pub step_lines: Vec<String>,
    pub method: String,
    pub tried: Vec<(String, String)>,
    pub field_issues: Vec<String>,
    pub duplicate: Option<DuplicateMatch>,
    pub dup_choice: DupChoice,
    pub only_flagged: bool,
    pub changes: Vec<String>,
    pub rule_domain: Option<String>,
    pub rule_worked: Option<bool>,
    /// Reviewing a recipe that is already in the library.
    pub existing_id: Option<u64>,
    pub origin: String,
    pub image_url: String,
}

impl Review {
    pub fn from_result(res: ImportResult, lib: &Library, origin: &str) -> Review {
        let dup = importer::find_duplicate(lib, &res.recipe, None);
        Review {
            ing_lines: res.recipe.ingredient_lines().iter().map(|s| s.to_string()).collect(),
            step_lines: res.recipe.steps(),
            recipe: res.recipe,
            method: res.method,
            tried: res.tried,
            field_issues: res.field_issues,
            dup_choice: DupChoice::Merge,
            duplicate: dup,
            only_flagged: false,
            changes: vec![],
            rule_domain: res.rule_domain,
            rule_worked: res.rule_worked,
            existing_id: None,
            origin: origin.into(),
            image_url: res.image_url,
        }
    }
    pub fn from_existing(r: &Recipe) -> Review {
        Review {
            ing_lines: r.ingredient_lines().iter().map(|s| s.to_string()).collect(),
            step_lines: r.steps(),
            recipe: r.clone(),
            method: "Recipe in your library".into(),
            tried: vec![],
            field_issues: vec![],
            duplicate: None,
            dup_choice: DupChoice::Merge,
            only_flagged: true,
            changes: vec![],
            rule_domain: None,
            rule_worked: None,
            existing_id: Some(r.id),
            origin: "Review".into(),
            image_url: String::new(),
        }
    }
    pub fn sync_text(&mut self) {
        self.recipe.ingredients = self.ing_lines.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n");
        self.recipe.directions = self.step_lines.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n");
    }
}

pub struct Fetch {
    pub label: String,
    pub url: String,
    pub rx: Receiver<Result<String, String>>,
    pub extra: Option<String>,
}

pub struct Screenshot {
    pub path: String,
    pub frame: u32,
    pub requested: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Sync,
    Backup,
    History,
    Updates,
    Trackers,
    Inbox,
}

pub struct Options {
    pub screenshot: Option<String>,
    pub view: Option<String>,
    pub data_dir: Option<String>,
    /// Arguments from later launches (single instance, see instance.rs).
    pub instance_rx: Option<Receiver<Vec<String>>>,
}

pub struct App {
    pub lib: Library,
    pub store: Store,
    pub dirty: bool,
    pub today: i32,
    pub section: Section,
    // recipes
    pub cat: CatSel,
    pub expanded: Vec<String>,
    pub view_mode: ViewMode,
    pub sort: RecipeSort,
    pub search: String,
    pub open_recipe: Option<u64>,
    pub editing: Option<Recipe>,
    pub scale: f32,
    pub metric: bool,
    pub us_units: bool,
    pub scale_text: String,
    pub show_scale: bool,
    pub nutrition_edit: Option<model::Nutrition>,
    pub my_foods_open: bool,
    pub my_food_edit: Option<model::MyFood>,
    pub label_input: String,
    pub label_job: Option<Receiver<Result<crate::labels::LabelGuess, String>>>,
    /// Result of the last link/photo look-up: (message, is it a problem)
    pub label_note: Option<(String, bool)>,
    pub new_category: Option<String>,
    pub trial: Option<recipes::Trial>,
    pub clear_dialog: Option<groceries::ClearChoice>,
    pub clear_undo: Option<groceries::ClearUndo>,
    pub select_mode: bool,
    pub selected: Vec<u64>,
    pub confirm_delete: Option<Vec<u64>>,
    pub undo_trash: Option<(Vec<u64>, f64)>,
    // import / review
    pub import_url: String,
    pub import_paste: String,
    pub fetches: Vec<Fetch>,
    pub review: Option<Review>,
    pub review_queue: Vec<Review>,
    pub rule_tests: Option<Vec<crate::rules::RuleTest>>,
    pub rules_file: String,
    // groceries
    pub grocery_sel: usize,
    pub grocery_add: String,
    pub grocery_by_recipe: bool,
    pub grocery_filter: u8,
    pub grocery_recipe_filter: Option<String>,
    pub grocery_compact: bool,
    pub grocery_from_plan: Option<(i32, i32, bool)>,
    pub new_list_name: Option<String>,
    pub rename_list: Option<String>,
    /// "Grocery list from the meal plan" preview, keyed by (from, to, skip pantry).
    pub plan_preview: Option<((i32, i32, bool), crate::groceries::BuildReport)>,
    // pantry
    pub pantry_add: String,
    pub pantry_sort: u8,
    pub pantry_show: u8,
    pub pantry_choose: Option<(Vec<(u64, bool)>, usize)>,
    pub pantry_compact: bool,
    pub pantry_edit: Option<u64>,
    // meals
    pub meal_view: MealView,
    pub meal_anchor: i32,
    pub meal_search: String,
    pub meal_pick: Option<u64>,
    pub meal_add: Option<(i32, MealType, u64)>,
    pub meal_cat: CatSel,
    pub menu_sel: usize,
    pub menu_start: String,
    // grocery-from-recipe dialog
    pub add_to_list: Option<(u64, usize, bool, u32)>,
    // timers & cooking
    pub timers: Vec<Timer>,
    pub add_timer: Option<(String, u32, u32, u32)>,
    pub cook: Option<StepMode>,
    // dialogs
    pub settings_open: bool,
    pub settings_tab: SettingsTab,
    pub sync_folder_edit: String,
    pub selftest: Option<Vec<TestResult>>,
    pub selftest_job: Option<Receiver<Vec<TestResult>>>,
    /// Recipes sent to a tracker in the background: (recipe id, nutrition worked out for it), service.
    pub tracker_job: Option<Receiver<(Vec<(u64, Option<model::Nutrition>)>, String)>>,
    /// (file, what it is, true when it is a Version History snapshot rather than a backup)
    pub confirm_restore: Option<(std::path::PathBuf, String, bool)>,
    /// Backup and snapshot lists, read once when their tab opens (reading them parses every file).
    pub backup_list: Option<Vec<(std::path::PathBuf, u64, usize)>>,
    pub snap_list: Option<Vec<storage::SnapshotInfo>>,
    pub menu_query: String,
    pub menu_kind: MealType,
    pub confirm_menu_delete: bool,
    pub show_inbox_help: bool,
    pub show_about: bool,
    /// Desktop Shortcut window: (label, path) of each shortcut place, looked up when opened.
    pub shortcut_window: Option<Vec<(String, std::path::PathBuf)>>,
    pub toast: Option<(String, f64, bool)>,
    pub screenshot: Option<Screenshot>,
    pub last_inbox_scan: f64,
    pub last_auto_sync: f64,
    pub sync_failures: u32,
    pub compact: bool,
    pub photos: photos::PhotoCache,
    pub pending_toast: Option<String>,
    pub instance_rx: Option<Receiver<Vec<String>>>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, opts: Options) -> App {
        setup_style(&cc.egui_ctx);
        let today = model::today();
        let shot = opts.screenshot.is_some();
        let dir = opts.data_dir.clone().map(std::path::PathBuf::from).unwrap_or_else(storage::data_dir);
        let has_dir = opts.data_dir.is_some();
        let mut store = Store::new(dir, shot);
        // Screenshot mode reads a library only when a folder is given (for checks with photos).
        let lib = if shot && !has_dir {
            None
        } else {
            match store.load() {
                crate::storage::LoadOutcome::Loaded { lib } => Some(lib),
                _ => None,
            }
        };
        let first_run = lib.is_none();
        let mut lib = lib.unwrap_or_else(|| model::sample_library(today));
        let cuisines_added = lib.ensure_cuisines();
        // Newer nutrition estimator: redo the saved estimates once (never ones typed in by hand),
        // with a snapshot first so the old numbers can be brought back.
        crate::nutrition::set_my_foods(&lib.my_foods);
        let mut estimates_updated = 0;
        if lib.nutrition_estimator < crate::nutrition::ESTIMATOR_VERSION && !shot {
            if !first_run {
                let _ = store.snapshot(&lib, "before updating nutrition estimates");
            }
            for r in lib.recipes.iter_mut().filter(|r| !r.nutrition_edited) {
                r.nutrition = Some(crate::nutrition::calculate(r).total);
                estimates_updated += 1;
            }
            lib.nutrition_estimator = crate::nutrition::ESTIMATOR_VERSION;
        }
        // keep the note Claude reads in the inbox up to date
        if !shot && inbox::inbox_dir().join(inbox::README_NAME).exists() {
            let _ = inbox::setup_inbox();
        }
        let photo_root = store.dir.clone();
        let sorts = (lib.settings.recipe_sort, lib.settings.pantry_sort, lib.settings.grocery_by_recipe);
        let mut app = App {
            sync_folder_edit: lib.settings.sync_folder.clone(),
            lib,
            store,
            dirty: (first_run || cuisines_added || estimates_updated > 0) && !shot,
            today,
            section: Section::Recipes,
            cat: CatSel::All,
            expanded: vec![],
            view_mode: ViewMode::Grid,
            sort: match sorts.0 { 1 => RecipeSort::Rating, 2 => RecipeSort::MostRecent, _ => RecipeSort::Name },
            search: String::new(),
            open_recipe: None,
            editing: None,
            scale: 1.0,
            metric: false,
            us_units: false,
            scale_text: String::new(),
            show_scale: false,
            nutrition_edit: None,
            my_foods_open: false,
            my_food_edit: None,
            label_input: String::new(),
            label_job: None,
            label_note: None,
            new_category: None,
            trial: None,
            clear_dialog: None,
            clear_undo: None,
            select_mode: false,
            selected: vec![],
            confirm_delete: None,
            undo_trash: None,
            import_url: String::new(),
            import_paste: String::new(),
            fetches: vec![],
            review: None,
            review_queue: vec![],
            rule_tests: None,
            rules_file: String::new(),
            grocery_sel: 0,
            grocery_add: String::new(),
            grocery_by_recipe: sorts.2,
            grocery_filter: 0,
            grocery_recipe_filter: None,
            grocery_compact: false,
            grocery_from_plan: None,
            new_list_name: None,
            rename_list: None,
            plan_preview: None,
            pantry_add: String::new(),
            pantry_sort: sorts.1,
            pantry_show: 0,
            pantry_choose: None,
            pantry_compact: false,
            pantry_edit: None,
            meal_view: MealView::Month,
            meal_anchor: today,
            meal_search: String::new(),
            meal_pick: None,
            meal_add: None,
            meal_cat: CatSel::All,
            menu_sel: 0,
            menu_start: model::fmt_date(today),
            add_to_list: None,
            timers: vec![],
            add_timer: None,
            cook: None,
            settings_open: false,
            settings_tab: SettingsTab::Sync,
            selftest: None,
            selftest_job: None,
            tracker_job: None,
            confirm_restore: None,
            backup_list: None,
            snap_list: None,
            menu_query: String::new(),
            menu_kind: MealType::Dinner,
            confirm_menu_delete: false,
            show_inbox_help: false,
            show_about: false,
            shortcut_window: None,
            toast: None,
            screenshot: opts.screenshot.map(|p| Screenshot { path: p, frame: 0, requested: false }),
            last_inbox_scan: -10.0,
            last_auto_sync: 0.0,
            sync_failures: 0,
            compact: false,
            photos: photos::PhotoCache::new(storage::photos_dir(&photo_root)),
            pending_toast: None,
            instance_rx: None,
        };
        app.instance_rx = opts.instance_rx;
        // several views can be combined for screenshots, e.g. "dark,detail"
        for v in opts.view.as_deref().unwrap_or("").split(',').filter(|v| !v.is_empty()) {
            app.apply_view(v);
        }
        set_dark(app.lib.settings.dark_mode);
        apply_theme(&cc.egui_ctx);
        if !shot && app.lib.settings.auto_sync && !app.lib.settings.sync_folder.is_empty() {
            app.sync_now(false);
        }
        if estimates_updated > 0 && !first_run {
            app.pending_toast = Some(format!("Nutrition re-estimated for {} recipe(s) with the USDA and Canadian food databases", estimates_updated));
        }
        app
    }

    fn apply_view(&mut self, v: &str) {
        match v {
            "detail" => {
                self.open_recipe = self.lib.recipes.iter().find(|r| r.name.contains("Brûlée")).map(|r| r.id);
            }
            "groceries" => self.section = Section::Groceries,
            "pantry" => self.section = Section::Pantry,
            "pantry-item" => {
                self.section = Section::Pantry;
                self.pantry_edit = self.lib.pantry.iter().find(|p| p.expires.is_some()).map(|p| p.id);
            }
            "pantry-undo" => {
                self.section = Section::Pantry;
                self.clear_undo = Some(groceries::ClearUndo { lists: self.lib.grocery_lists.clone(), pantry: self.lib.pantry.clone(), at: 0.0, msg: "Removed 2 expired item(s)".into() });
            }
            "groceries-clear" => {
                self.section = Section::Groceries;
                self.clear_dialog = Some(groceries::ClearChoice { this_list: true, ..Default::default() });
            }
            "meals" => self.section = Section::Meals,
            "menus" => self.section = Section::Menus,
            "menus-delete" => {
                self.section = Section::Menus;
                self.confirm_menu_delete = true;
            }
            "settings-rollback" => {
                self.open_settings(SettingsTab::History);
                self.confirm_restore = Some(("none".into(), "the version from 2026-11-11 09:32".into(), true));
            }
            "browser" => self.section = Section::Browser,
            "list" => self.view_mode = ViewMode::List,
            "dark" => self.lib.settings.dark_mode = true,
            "review" => {
                let html = r#"<html><head><title>BEST EVER BROWNIES | Example Kitchen</title><script type="application/ld+json">{"@type":"Recipe","name":"BEST EVER BROWNIES","recipeYield":"16","prepTime":"PT15M","cookTime":"PT25M","recipeIngredient":["▢ 1 cup butter, melted","2 cups sugar","4 large eggs","1 tsp. vanilla extract","3/4 cup cocoa powder","1 cup all-purpose flour","Advertisement","1/2 tsp salt","2 blorps. walnuts","1 cup chocolate chips"],"recipeInstructions":[{"@type":"HowToStep","text":"1. Heat the oven to 350&deg;F and line a 9x13 pan."},{"@type":"HowToStep","text":"whisk the butter and sugar, then beat in the eggs and vanilla"},{"@type":"HowToStep","text":"Fold in the cocoa, flour and salt. Stir in the chips."},{"@type":"HowToStep","text":"Jump to Recipe"},{"@type":"HowToStep","text":"Bake for 25 minutes and cool for 1 hour before cutting."}]}</script></head><body></body></html>"#;
                let res = importer::import_html(html, "https://www.example-kitchen.com/brownies", &self.lib);
                self.review = Some(Review::from_result(res, &self.lib, "Web page"));
            }
            "claude" => self.open_settings(SettingsTab::Inbox),
            "settings" | "settings-sync" => self.open_settings(SettingsTab::Sync),
            "settings-backup" => self.open_settings(SettingsTab::Backup),
            "settings-history" => self.open_settings(SettingsTab::History),
            "settings-updates" => self.open_settings(SettingsTab::Updates),
            "settings-trackers" => self.open_settings(SettingsTab::Trackers),
            "shortcut" => self.open_shortcut_window(),
            "pantry-expiry" => {
                self.section = Section::Pantry;
                self.pantry_sort = 2;
            }
            "add-times" => {
                self.apply_view("detail");
                self.add_to_list = self.open_recipe.map(|id| (id, 0, true, 5));
            }
            "standin" => {
                self.open_recipe = self.lib.recipes.iter().find(|r| r.name.contains("Mapo")).map(|r| r.id);
            }
            "myfoods" => {
                self.label_input = "https://world.openfoodfacts.org/product/0748927028669".into();
                self.label_note = Some(("Filled in from Photo of the label (whey-label.jpg). Check the numbers against the label, then Save.".into(), false));
                self.my_foods_open = true;
                self.my_food_edit = Some(model::MyFood {
                    name: "Gold Standard Whey, vanilla".into(),
                    aliases: "protein powder, whey".into(),
                    serving: "1 scoop".into(),
                    serving_g: 31.0,
                    per_serving: model::Nutrition { calories: 120.0, protein_g: 24.0, fat_g: 1.5, carbs_g: 3.0, sugar_g: 1.0, sodium_mg: 130.0, ..Default::default() },
                    ..Default::default()
                });
            }
            "clear" => {
                self.section = Section::Groceries;
                self.clear_dialog = Some(groceries::ClearChoice { this_list: true, all_lists: false, pantry: true, ..Default::default() });
            }
            "scale" => {
                self.apply_view("detail");
                self.show_scale = true;
                self.scale_text = "1 1/2".into();
                self.scale = 1.5;
                self.us_units = true;
            }
            "trial" => {
                self.apply_view("detail");
                if let Some(id) = self.open_recipe {
                    let mut t = recipes::Trial { recipe_id: id, amounts: Default::default() };
                    t.amounts.insert(0, 2.5); // 2 → 2 1/2 cups cream
                    t.amounts.insert(2, 0.125); // 1/4 → 1/8 cup sugar
                    self.trial = Some(t);
                }
            }
            "select" => {
                self.select_mode = true;
                let ids = self.filtered_recipes(&CatSel::All, "");
                self.selected = ids.iter().skip(1).step_by(3).copied().take(3).collect();
            }
            "cuisines" => {
                self.expanded.push(model::CUISINES_PARENT.into());
                self.cat = CatSel::Category(model::CUISINES_PARENT.into());
            }
            "review-fixed" => {
                self.apply_view("review");
                if let Some(rv) = &mut self.review {
                    rv.sync_text();
                    rv.changes = importer::tidy_recipe(&mut rv.recipe, false);
                    rv.ing_lines = rv.recipe.ingredient_lines().iter().map(|s| s.to_string()).collect();
                    rv.step_lines = rv.recipe.steps();
                }
            }
            "cook" => {
                if let Some(r) = self.lib.recipes.iter().find(|r| r.name.contains("Brûlée")) {
                    self.cook = Some(StepMode::new(r.id, r.steps()));
                }
            }
            _ => {}
        }
    }

    /// Pictures dragged onto the window go to the recipe being edited, opened or reviewed.
    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let files: Vec<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if let Some(b) = files.iter().find(|p| p.extension().map(|e| e.eq_ignore_ascii_case(storage::BACKUP_EXT)).unwrap_or(false)) {
            self.confirm_restore = Some((b.clone(), "that backup file".into(), false));
            return;
        }
        let Some(path) = files.into_iter().find(|p| {
            let e = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            ["jpg", "jpeg", "png", "webp", "gif", "bmp"].contains(&e.as_str())
        }) else {
            return;
        };
        if self.editing.is_some() {
            self.attach_photo(0, &path);
        } else if let Some(id) = self.open_recipe.filter(|_| self.section == Section::Recipes && self.review.is_none()) {
            self.attach_photo(id, &path);
        } else if self.review.is_some() {
            if let Ok(name) = storage::import_photo_file(&path, &storage::photos_dir(&self.store.dir), "import") {
                if let Some(rv) = &mut self.review {
                    rv.recipe.photo = name;
                }
            }
        } else {
            self.toast("Open a recipe first, then drop its picture on it", ctx);
        }
    }

    /// Another launch (e.g. the desktop shortcut clicked again): restore and bring this window to
    /// the front, and take a single recipe file or link (original 0x06000bd8: un-minimize,
    /// Activate, open when exactly one argument).
    fn handle_second_launch(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.instance_rx else { return };
        let mut got = vec![];
        while let Ok(args) = rx.try_recv() {
            got.push(args);
        }
        for args in got {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            if args.len() == 1 {
                match inbox::send_to_inbox(&args[0]) {
                    Ok(_) => {
                        self.last_inbox_scan = -10.0;
                        self.toast("Got it — the recipe will open for review in a moment", ctx);
                    }
                    Err(e) => self.toast_err(e, ctx),
                }
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
    }

    pub fn open_shortcut_window(&mut self) {
        self.shortcut_window = Some(crate::shortcut::shortcut_places().into_iter().map(|(l, p)| (l.to_string(), p)).collect());
    }

    /// Shows exactly where the shortcut files are, with Show in folder / Copy / Create buttons.
    fn shortcut_dialog(&mut self, ctx: &egui::Context) {
        let Some(places) = self.shortcut_window.clone() else { return };
        let mut open = true;
        let mut recreate = false;
        let mut msg: Option<(String, bool)> = None;
        egui::Window::new("Desktop Shortcut").collapsible(false).resizable(false).default_width(560.0).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).open(&mut open).show(ctx, |ui| {
            ui.label(egui::RichText::new("Recipe Box keeps its shortcut in these places:").size(15.0));
            ui.add_space(6.0);
            for (label, path) in &places {
                let exists = path.exists();
                egui::Frame::default().stroke(Stroke::new(1.0, DIVIDER())).corner_radius(4.0).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                    ui.set_width(520.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(label).strong().size(14.5));
                        ui.label(egui::RichText::new(if exists { "Created" } else { "Not created yet" }).size(12.5).color(if exists { OK_GREEN } else { MUTED() }));
                    });
                    ui.label(egui::RichText::new(path.display().to_string()).monospace().size(12.5));
                    if exists {
                        ui.horizontal(|ui| {
                            if ui.button("Show in folder").clicked() {
                                crate::shortcut::show_in_folder(path);
                            }
                            if ui.button("Copy shortcut").on_hover_text("Then paste it (Ctrl+V) into any folder or on the desktop").clicked() {
                                msg = Some(match crate::shortcut::copy_file_to_clipboard(path) {
                                    Ok(()) => ("Copied. Press Ctrl+V on your desktop or in any folder to paste it.".into(), false),
                                    Err(e) => (format!("Couldn't copy: {}", e), true),
                                });
                            }
                            if ui.button("Copy path").clicked() {
                                ui.ctx().copy_text(path.display().to_string());
                                msg = Some(("Path copied".into(), false));
                            }
                        });
                    }
                });
                ui.add_space(4.0);
            }
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Don't see it on your desktop? Right-click the desktop › Refresh, or check View › Show desktop icons.").color(MUTED()).size(13.0));
            ui.add_space(6.0);
            if primary_button(ui, "Create / Refresh Shortcuts").clicked() {
                recreate = true;
            }
        });
        if let Some((m, err)) = msg {
            if err { self.toast_err(m, ctx) } else { self.toast(m, ctx) }
        }
        if recreate {
            match crate::shortcut::create_desktop_shortcut() {
                Ok(p) => self.toast(format!("Shortcut ready: {}", p.display()), ctx),
                Err(e) => self.toast_err(format!("Couldn't create the shortcut: {}", e), ctx),
            }
            self.open_shortcut_window();
        } else if !open {
            self.shortcut_window = None;
        }
    }

    pub fn toast(&mut self, msg: impl Into<String>, ctx: &egui::Context) {
        self.toast = Some((msg.into(), ctx.input(|i| i.time), false));
    }
    pub fn toast_err(&mut self, msg: impl Into<String>, ctx: &egui::Context) {
        self.toast = Some((msg.into(), ctx.input(|i| i.time), true));
    }

    pub fn touch(&mut self) {
        self.dirty = true;
    }

    pub fn save_recipe_changes(&mut self, id: u64) {
        let auto = self.lib.settings.tracker_auto_send;
        let service = self.lib.settings.tracker_service.clone();
        let folder = self.lib.settings.tracker_folder.clone();
        if let Some(r) = self.lib.recipe_mut(id) {
            r.modified = model::now_secs();
            if auto && r.nutrition.is_some() {
                if crate::health::export(r, &service, &folder).is_ok() {
                    r.sent_to_tracker = Some(model::now_secs());
                }
            }
        }
        self.touch();
    }

    pub fn start_fetch(&mut self, url: &str, label: &str, extra: Option<String>) {
        let (tx, rx) = channel();
        let u = url.to_string();
        std::thread::spawn(move || {
            let _ = tx.send(importer::fetch(&u));
        });
        self.fetches.push(Fetch { label: label.into(), url: url.into(), rx, extra });
    }

    fn poll_fetches(&mut self, ctx: &egui::Context) {
        let mut done = vec![];
        for (i, f) in self.fetches.iter().enumerate() {
            if let Ok(r) = f.rx.try_recv() {
                done.push((i, r));
            }
        }
        for (i, r) in done.into_iter().rev() {
            let f = self.fetches.remove(i);
            match r {
                Ok(html) => {
                    let res = importer::import_html(&html, &f.url, &self.lib);
                    self.note_rule_health(&res);
                    let mut rv = Review::from_result(res, &self.lib, &f.label);
                    if let Some(extra) = f.extra {
                        apply_extra(&mut rv.recipe, &extra);
                    }
                    self.queue_review(rv, ctx);
                }
                Err(e) => self.toast_err(format!("{}: {}", f.url, e), ctx),
            }
        }
        if !self.fetches.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }

    pub fn note_rule_health(&mut self, res: &ImportResult) {
        if let (Some(d), Some(w)) = (&res.rule_domain, res.rule_worked) {
            let other_found = res.tried.iter().any(|(m, o)| !m.starts_with("Site rule") && !o.contains("none") && !o.contains("no "));
            let h = match self.lib.rule_health.iter_mut().find(|h| &h.domain == d) {
                Some(h) => h,
                None => {
                    self.lib.rule_health.push(model::RuleHealth { domain: d.clone(), ..Default::default() });
                    self.lib.rule_health.last_mut().unwrap()
                }
            };
            h.last_checked = model::now_secs();
            h.needs_update = !w && other_found;
            h.last_result = if w { "Worked on the last import".into() } else { "Found nothing on the last import".into() };
            self.dirty = true;
        }
    }

    pub fn queue_review(&mut self, rv: Review, ctx: &egui::Context) {
        if self.review.is_none() {
            self.review = Some(rv);
        } else {
            self.review_queue.push(rv);
            let n = self.review_queue.len();
            self.toast(format!("{} more recipe(s) waiting for review", n), ctx);
        }
    }

    fn poll_inbox(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if now - self.last_inbox_scan < 3.0 {
            return;
        }
        self.last_inbox_scan = now;
        let dir = inbox::inbox_dir();
        if !dir.exists() {
            return;
        }
        for (name, item) in inbox::take_items(&dir) {
            match item {
                InboxItem::Url(u) => self.start_fetch(&u, &format!("Inbox: {}", name), None),
                InboxItem::Html { html, url } => {
                    let res = importer::import_html(&html, &url, &self.lib);
                    let rv = Review::from_result(res, &self.lib, &format!("Inbox: {}", name));
                    self.queue_review(rv, ctx);
                }
                InboxItem::Food(f) => {
                    let n = f.name.clone();
                    self.save_my_food(f);
                    self.toast(format!("Added {} to My Foods. Recipes updated.", n), ctx);
                }
                InboxItem::Text(t) => {
                    let (body, extra) = match t.split_once('\u{1}') {
                        Some((a, b)) => (a.to_string(), Some(b.to_string())),
                        None => (t.clone(), None),
                    };
                    let res = importer::import_text(&body, &self.lib);
                    let mut rv = Review::from_result(res, &self.lib, &format!("Inbox: {}", name));
                    if let Some(e) = extra {
                        apply_extra(&mut rv.recipe, &e);
                        rv.duplicate = importer::find_duplicate(&self.lib, &rv.recipe, None);
                    }
                    self.queue_review(rv, ctx);
                }
            }
        }
    }

    pub fn sync_now(&mut self, report: bool) -> Option<String> {
        match storage::sync_folder(&mut self.lib, &mut self.store) {
            Ok(r) => {
                self.dirty = false;
                if report { Some(r.message) } else { None }
            }
            Err(e) => Some(e),
        }
    }

    fn timers_tick(&mut self, ctx: &egui::Context) {
        let dt = ctx.input(|i| i.stable_dt).min(0.5) as f64;
        let mut finished = vec![];
        for t in self.timers.iter_mut() {
            if t.tick(dt) {
                finished.push(t.label.clone());
            }
        }
        for f in finished {
            self.toast(format!("Timer done: {}", f), ctx);
        }
        if self.timers.iter().any(|t| t.running) {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }

    // ---------------- menu bar ----------------

    fn menu_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("menubar")
            .exact_height(32.0)
            .show_separator_line(false)
            .frame(egui::Frame::default().fill(MENU_BG()).inner_margin(egui::Margin { left: 2, right: 0, top: 0, bottom: 0 }))
            .show(ctx, |ui| {
                ui.style_mut().spacing.button_padding = vec2(8.0, 4.0);
                ui.style_mut().override_font_id = Some(font(15.0));
                egui::menu::bar(ui, |ui| {
                    ui.set_min_height(32.0);
                    ui.menu_button("File", |ui| {
                        if ui.button("New Recipe").clicked() {
                            self.section = Section::Recipes;
                            self.editing = Some(Recipe { name: String::new(), ..Default::default() });
                            ui.close_menu();
                        }
                        if ui.button("Import from the Web…").clicked() {
                            self.section = Section::Browser;
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Back Up Whole Library").clicked() {
                            self.do_backup(ui.ctx());
                            ui.close_menu();
                        }
                        if ui.button("Restore Library…").clicked() {
                            self.open_settings(SettingsTab::Backup);
                            ui.close_menu();
                        }
                        if ui.button("Version History (Roll Back)…").clicked() {
                            self.open_settings(SettingsTab::History);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Send Recipes to Health Tracker…").clicked() {
                            self.open_settings(SettingsTab::Trackers);
                            ui.close_menu();
                        }
                        if ui.button("Desktop Shortcut…").clicked() {
                            self.open_shortcut_window();
                            ui.close_menu();
                        }
                        if ui.button("Send Recipes from Claude…").clicked() {
                            self.open_settings(SettingsTab::Inbox);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Exit").clicked() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.menu_button("Edit", |ui| {
                        if ui.button("My Foods (from package labels)…").clicked() {
                            self.my_foods_open = true;
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Find & Merge Duplicate Recipes").clicked() {
                            let n = self.merge_all_duplicates();
                            self.toast(if n == 0 { "No duplicates found".to_string() } else { format!("Merged {} duplicate recipe(s)", n) }, ui.ctx());
                            ui.close_menu();
                        }
                        let flagged = self.lib.recipes.iter().filter(|r| !r.review_flags.is_empty() && !r.in_trash).count();
                        if ui.add_enabled(flagged > 0, egui::Button::new(format!("Review Flagged Imports ({})", flagged))).clicked() {
                            if let Some(r) = self.lib.recipes.iter().find(|r| !r.review_flags.is_empty() && !r.in_trash) {
                                self.review = Some(Review::from_existing(r));
                            }
                            ui.close_menu();
                        }
                        ui.separator();
                        let mut dark_on = self.lib.settings.dark_mode;
                        if ui.checkbox(&mut dark_on, "Dark mode").changed() {
                            self.lib.settings.dark_mode = dark_on;
                            set_dark(dark_on);
                            apply_theme(ui.ctx());
                            self.touch();
                        }
                        let mut short = self.lib.settings.unit_style_short;
                        if ui.checkbox(&mut short, "Short unit names when tidying (tbsp, tsp)").changed() {
                            self.lib.settings.unit_style_short = short;
                            self.touch();
                        }
                    });
                    ui.menu_button("Sync", |ui| {
                        if ui.button("Sync Now").clicked() {
                            if let Some(m) = self.sync_now(true) {
                                self.toast(m, ui.ctx());
                            }
                            ui.close_menu();
                        }
                        if ui.button("Set Up Sync…").clicked() {
                            self.open_settings(SettingsTab::Sync);
                            ui.close_menu();
                        }
                        ui.separator();
                        let last = self.lib.settings.last_sync.map(storage::fmt_stamp).unwrap_or_else(|| "never".into());
                        ui.label(egui::RichText::new(format!("Last synced: {}", last)).color(MUTED()).size(13.0));
                    });
                    ui.menu_button("View", |ui| {
                        for (s, n) in [
                            (Section::Recipes, "Recipes"),
                            (Section::Browser, "Browser"),
                            (Section::Groceries, "Groceries"),
                            (Section::Pantry, "Pantry"),
                            (Section::Meals, "Meals"),
                            (Section::Menus, "Menus"),
                        ] {
                            if ui.selectable_label(self.section == s, n).clicked() {
                                self.go(s);
                                ui.close_menu();
                            }
                        }
                        ui.separator();
                        if ui.checkbox(&mut self.compact, "Compact sidebar (tablet layout)").clicked() {
                            ui.close_menu();
                        }
                        if let Some(id) = self.open_recipe {
                            if ui.button("Step-by-Step Cook Mode").clicked() {
                                if let Some(r) = self.lib.recipe(id) {
                                    self.cook = Some(StepMode::new(id, r.steps()));
                                }
                                ui.close_menu();
                            }
                        }
                    });
                    ui.menu_button("Help", |ui| {
                        if ui.button("Run Self-Tests (timers, step mode, video, import rules)").clicked() {
                            self.start_selftests(ctx);
                            ui.close_menu();
                        }
                        if ui.button("Import Rules for Recipe Sites").clicked() {
                            self.section = Section::Browser;
                            self.rule_tests = Some(crate::rules::test_all(&self.lib.rule_overrides));
                            ui.close_menu();
                        }
                        if ui.button("Where Is the Desktop Shortcut?").clicked() {
                            self.open_shortcut_window();
                            ui.close_menu();
                        }
                        if ui.button("How to Send Recipes from Claude").clicked() {
                            self.open_settings(SettingsTab::Inbox);
                            ui.close_menu();
                        }
                        if ui.button("Update Channel (Stable / Beta)…").clicked() {
                            self.open_settings(SettingsTab::Updates);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("About Recipe Box").clicked() {
                            self.show_about = true;
                            ui.close_menu();
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.lib.settings.update_channel == model::UpdateChannel::Beta {
                            ui.add_space(10.0);
                            ui.label(egui::RichText::new("BETA").color(Color32::WHITE).background_color(ORANGE).size(11.0).strong());
                        }
                    });
                });
            });
    }

    pub fn open_settings(&mut self, tab: SettingsTab) {
        self.settings_open = true;
        self.settings_tab = tab;
        self.backup_list = None;
        self.snap_list = None;
        self.sync_folder_edit = self.lib.settings.sync_folder.clone();
    }

    pub fn go(&mut self, s: Section) {
        self.section = s;
        self.open_recipe = None;
        self.editing = None;
    }

    pub fn do_backup(&mut self, ctx: &egui::Context) {
        let mut extra = vec![];
        if !self.lib.settings.sync_folder.is_empty() {
            extra.push(std::path::PathBuf::from(&self.lib.settings.sync_folder));
        }
        match storage::backup_with_photos(&self.lib, &storage::backups_dir(), Some(&storage::photos_dir(&self.store.dir))) {
            Ok(p) => {
                // Second copy in the sync folder so a new device can restore in one step.
                for d in extra {
                    let _ = storage::backup_with_photos(&self.lib, &d, Some(&storage::photos_dir(&self.store.dir)));
                }
                self.toast(format!("Backed up to {}", p.display()), ctx)
            }
            Err(e) => self.toast_err(format!("Backup failed: {}", e), ctx),
        }
    }

    pub fn merge_all_duplicates(&mut self) -> usize {
        let _ = self.store.snapshot(&self.lib, "before merging duplicates");
        let merged = importer::merge_all_duplicates(&mut self.lib);
        if merged > 0 {
            self.touch();
        }
        merged
    }

    // ---------------- sidebar ----------------

    fn sidebar(&mut self, ctx: &egui::Context) {
        let w = if self.compact { 56.0 } else { 208.0 };
        egui::SidePanel::left("sidebar")
            .exact_width(w)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::default().fill(RAIL_BG))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let full = ui.max_rect();
                let compact = self.compact;
                let header = |ui: &mut egui::Ui, text: &str| {
                    let (rect, _) = ui.allocate_exact_size(vec2(w, 40.0), Sense::hover());
                    if !compact {
                        let g = ui.fonts(|f| f.layout_job(caps(text, 13.0, RAIL_MUTED)));
                        ui.painter().galley(pos2(rect.left() + 24.0, rect.bottom() - 8.0 - g.size().y), g, RAIL_MUTED);
                    }
                };
                header(ui, "MAIN MENU");
                let items = [
                    (Section::Recipes, Icon::Inbox, "Recipes"),
                    (Section::Browser, Icon::Compass, "Browser"),
                    (Section::Groceries, Icon::Cart, "Groceries"),
                    (Section::Pantry, Icon::Apple, "Pantry"),
                    (Section::Meals, Icon::Calendar, "Meals"),
                    (Section::Menus, Icon::Book, "Menus"),
                ];
                for (s, icon, label) in items {
                    let (rect, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
                    let sel = self.section == s && self.review.is_none();
                    let p = ui.painter();
                    let chip = rect.shrink2(vec2(8.0, 2.0));
                    if sel {
                        p.rect_filled(chip, 4.0, ACCENT);
                    } else if resp.hovered() {
                        p.rect_filled(chip, 4.0, RAIL_HOVER);
                    }
                    let fg = if sel { Color32::WHITE } else { RAIL_TEXT };
                    if compact {
                        draw_icon(p, icon, rect.center(), fg);
                    } else {
                        draw_icon(p, icon, pos2(rect.left() + 32.0, rect.center().y), fg);
                        p.text(pos2(rect.left() + 54.0, rect.center().y), Align2::LEFT_CENTER, label, label_font_nav(), fg);
                    }
                    let mut badge = 0;
                    if s == Section::Browser {
                        badge = self.review_queue.len() + self.fetches.len();
                    }
                    if badge > 0 {
                        let c = pos2(rect.right() - 22.0, rect.center().y);
                        p.circle_filled(c, 9.0, RED());
                        p.text(c, Align2::CENTER_CENTER, badge.to_string(), font(11.0), Color32::WHITE);
                    }
                    if resp.clicked() {
                        self.review = None;
                        self.go(s);
                    }
                    resp.on_hover_text(label);
                }
                header(ui, "PINNED RECIPES");
                let pinned: Vec<(u64, String)> = self.lib.recipes.iter().filter(|r| r.pinned && !r.in_trash).map(|r| (r.id, r.name.clone())).collect();
                for (id, name) in pinned {
                    let (rect, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
                    let p = ui.painter();
                    if resp.hovered() {
                        p.rect_filled(rect.shrink2(vec2(8.0, 1.0)), 4.0, RAIL_HOVER);
                    }
                    draw_icon(p, Icon::Pin, pos2(rect.left() + if compact { 28.0 } else { 32.0 }, rect.center().y), RAIL_MUTED);
                    if !compact {
                        text_elided(p, pos2(rect.left() + 50.0, rect.center().y), Align2::LEFT_CENTER, &name, fmt(font(14.5), RAIL_TEXT), w - 60.0);
                    }
                    if resp.clicked() {
                        self.review = None;
                        self.section = Section::Recipes;
                        self.editing = None;
                        self.open_recipe = Some(id);
                    }
                }
                header(ui, "TIMERS");
                let mut remove = None;
                for (i, t) in self.timers.iter_mut().enumerate() {
                    let (rect, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
                    let p = ui.painter();
                    let col = if t.done { Color32::from_rgb(240, 110, 96) } else if t.running { ACCENT_RING } else { RAIL_MUTED };
                    draw_icon(p, Icon::Clock, pos2(rect.left() + 32.0, rect.center().y), col);
                    if !compact {
                        text_elided(p, pos2(rect.left() + 50.0, rect.center().y), Align2::LEFT_CENTER, &t.label, fmt(font(14.0), RAIL_TEXT), 80.0);
                        p.text(pos2(rect.right() - 14.0, rect.center().y), Align2::RIGHT_CENTER, t.display(), label(17.0), col);
                    }
                    if resp.clicked() {
                        t.toggle();
                    }
                    resp.context_menu(|ui| {
                        if ui.button(if t.running { "Pause" } else { "Resume" }).clicked() {
                            t.toggle();
                            ui.close_menu();
                        }
                        if ui.button("Reset").clicked() {
                            t.reset();
                            ui.close_menu();
                        }
                        if ui.button("Remove").clicked() {
                            remove = Some(i);
                            ui.close_menu();
                        }
                    })
                    .map(|_| ());
                }
                if let Some(i) = remove {
                    self.timers.remove(i);
                }
                let (rect, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
                {
                    let p = ui.painter();
                    if resp.hovered() {
                        p.rect_filled(rect.shrink2(vec2(8.0, 1.0)), 4.0, RAIL_HOVER);
                    }
                    draw_icon(p, Icon::PlusCircle, pos2(rect.left() + 32.0, rect.center().y), RAIL_MUTED);
                    if !compact {
                        p.text(pos2(rect.left() + 50.0, rect.center().y), Align2::LEFT_CENTER, "Add Timer", font(14.5), RAIL_TEXT);
                    }
                }
                if resp.clicked() {
                    let (h, m, s) = timer_parts(crate::cooking::NEW_TIMER_SECS);
                    self.add_timer = Some(("Timer".into(), h, m, s));
                }

                // bottom: sync status
                let brect = Rect::from_min_max(pos2(full.left(), full.bottom() - 78.0), full.right_bottom());
                let bresp = ui.interact(brect, ui.id().with("syncbtn"), Sense::click());
                let p = ui.painter();
                p.rect_filled(brect, 0.0, if bresp.hovered() { RAIL_HOVER } else { RAIL_FOOT });
                let synced = !self.lib.settings.sync_folder.is_empty();
                draw_icon(p, Icon::Sync, pos2(brect.left() + 32.0, brect.center().y), RAIL_MUTED);
                if !compact {
                    let label = if synced { "Sync Now" } else { "Set Up Sync" };
                    p.text(pos2(brect.left() + 54.0, brect.center().y - if synced { 8.0 } else { 0.0 }), Align2::LEFT_CENTER, label, label_font_nav(), RAIL_TEXT);
                    if synced {
                        let last = self.lib.settings.last_sync.map(storage::fmt_stamp).unwrap_or_else(|| "not yet".into());
                        p.text(pos2(brect.left() + 54.0, brect.center().y + 11.0), Align2::LEFT_CENTER, format!("Last: {}", last), font(12.0), RAIL_MUTED);
                    }
                }
                if bresp.clicked() {
                    if synced {
                        if let Some(m) = self.sync_now(true) {
                            self.toast(m, ui.ctx());
                        }
                    } else {
                        self.open_settings(SettingsTab::Sync);
                    }
                }
            });
    }

    // ---------------- small dialogs ----------------

    fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some((label, h, m, s)) = &mut self.add_timer {
            let mut open = true;
            let mut start = false;
            egui::Window::new("Add Timer").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).open(&mut open).show(ctx, |ui| {
                egui::Grid::new("tg").num_columns(2).spacing(vec2(10.0, 8.0)).show(ui, |ui| {
                    ui.label("Name");
                    ui.text_edit_singleline(label);
                    ui.end_row();
                    ui.label("Time");
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(h).range(0..=23).suffix(" h"));
                        ui.add(egui::DragValue::new(m).range(0..=59).suffix(" min"));
                        ui.add(egui::DragValue::new(s).range(0..=59).suffix(" s"));
                    });
                    ui.end_row();
                });
                ui.add_space(6.0);
                if primary_button(ui, "Start").clicked() {
                    start = true;
                }
            });
            if start {
                let secs = timer_seconds(*h, *m, *s);
                if secs > 0 {
                    self.timers.push(Timer::new(label, secs));
                }
                self.add_timer = None;
            } else if !open {
                self.add_timer = None;
            }
        }

        if let Some(results) = &self.selftest {
            let mut open = true;
            let passed = results.iter().filter(|r| r.passed).count();
            egui::Window::new("Self-tests").default_size(vec2(560.0, 520.0)).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).open(&mut open).show(ctx, |ui| {
                let all = passed == results.len();
                ui.label(egui::RichText::new(format!("{} of {} checks passed", passed, results.len())).size(17.0).color(if all { OK_GREEN } else { RED() }));
                ui.label(egui::RichText::new("Run before each release and after major system updates. The same checks run with `--self-test` and in the build's automatic tests.").color(MUTED()).size(12.5));
                ui.add_space(6.0);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let mut group = "";
                    for r in results {
                        if r.group != group {
                            group = r.group;
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new(group).strong().size(14.5));
                        }
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(if r.passed { "Pass" } else { "Fail" }).strong().color(if r.passed { OK_GREEN } else { RED() }));
                            ui.label(&r.name);
                            if !r.detail.is_empty() {
                                ui.label(egui::RichText::new(&r.detail).color(MUTED()).size(12.0));
                            }
                        });
                    }
                });
            });
            if !open {
                self.selftest = None;
            }
        }

        self.shortcut_dialog(ctx);
        if self.show_about {
            let mut open = true;
            egui::Window::new("About Recipe Box").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).open(&mut open).show(ctx, |ui| {
                ui.label(egui::RichText::new(format!("Recipe Box {}", model::APP_VERSION)).size(18.0));
                ui.label(format!("Update channel: {:?}", self.lib.settings.update_channel));
                ui.label(format!("Library: {}", self.store.dir.display()));
                ui.label("Runs the same on Windows, macOS and Linux; the tablet layout is under View.");
            });
            if !open {
                self.show_about = false;
            }
        }

        if let Some((label, t0, err)) = &self.toast {
            let now = ctx.input(|i| i.time);
            if now - *t0 > 5.0 {
                self.toast = None;
            } else {
                let label = label.clone();
                let err = *err;
                egui::Area::new(egui::Id::new("toast")).anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, -16.0)).order(egui::Order::Foreground).show(ctx, |ui| {
                    egui::Frame::default()
                        .fill(if err { Color32::from_rgb(120, 20, 30) } else { Color32::from_rgb(40, 44, 52) })
                        .corner_radius(4.0)
                        .inner_margin(egui::Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_max_width(420.0);
                            ui.label(egui::RichText::new(label).color(Color32::WHITE).size(14.0));
                        });
                });
                ctx.request_repaint_after(std::time::Duration::from_millis(300));
            }
        }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(ss) = &mut self.screenshot else { return };
        ss.frame += 1;
        if ss.frame >= 120 && !ss.requested {
            ss.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        let mut shot: Option<Arc<egui::ColorImage>> = None;
        ctx.input(|i| {
            for e in &i.raw.events {
                if let egui::Event::Screenshot { image, .. } = e {
                    shot = Some(image.clone());
                }
            }
        });
        if let Some(img) = shot {
            let [w, h] = img.size;
            let mut bytes = Vec::with_capacity(w * h * 4);
            for p in &img.pixels {
                bytes.extend_from_slice(&[p.r(), p.g(), p.b(), 255]);
            }
            if let Some(parent) = std::path::Path::new(&ss.path).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                // Save at the window's logical size (e.g. 1040×768) whatever the display scaling.
                let ppp = ctx.pixels_per_point();
                let buf = if (ppp - 1.0).abs() > 0.01 {
                    let lw = (w as f32 / ppp).round() as u32;
                    let lh = (h as f32 / ppp).round() as u32;
                    image::imageops::resize(&buf, lw, lh, image::imageops::FilterType::Triangle)
                } else {
                    buf
                };
                if let Err(e) = buf.save(&ss.path) {
                    eprintln!("screenshot failed: {}", e);
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }
}

use crate::cooking::{timer_parts, timer_seconds};

use crate::importer::apply_extra;

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // new categories (typed, imported or synced) get their label colour once, then keep it
        if assign_label_colors(&mut self.lib) {
            self.touch();
        }
        self.timers_tick(ctx);
        self.handle_dropped_files(ctx);
        self.handle_second_launch(ctx);
        if let Some(m) = self.pending_toast.take() {
            self.toast(m, ctx);
        }
        self.poll_fetches(ctx);
        if self.screenshot.is_none() {
            self.poll_inbox(ctx);
            let now = ctx.input(|i| i.time);
            let wait = if self.sync_failures == 0 { storage::AUTO_SYNC_SECS } else { storage::sync_retry_delay(self.sync_failures - 1) };
            if self.lib.settings.auto_sync && !self.lib.settings.sync_folder.is_empty() && now - self.last_auto_sync > wait {
                self.last_auto_sync = now;
                if now > 1.0 {
                    // sync_now(false) returns Some(message) only on failure
                    match self.sync_now(false) {
                        None => self.sync_failures = 0,
                        Some(_) => self.sync_failures += 1,
                    }
                }
            }
            ctx.request_repaint_after(std::time::Duration::from_secs(3));
        }
        let width = ctx.screen_rect().width();
        if width < 760.0 {
            self.compact = true;
        }

        self.menu_bar(ctx);
        self.sidebar(ctx);
        egui::CentralPanel::default().frame(egui::Frame::default().fill(BG())).show(ctx, |ui| {
            if self.cook.is_some() {
                self.cook_mode(ui);
            } else if self.review.is_some() {
                self.review_page(ui);
            } else {
                match self.section {
                    Section::Recipes => self.recipes_page(ui),
                    Section::Browser => self.browser_page(ui),
                    Section::Groceries => self.groceries_page(ui),
                    Section::Pantry => self.pantry_page(ui),
                    Section::Meals => self.meals_page(ui),
                    Section::Menus => self.menus_page(ui),
                }
            }
        });
        self.recipe_dialogs(ctx);
        self.grocery_dialogs(ctx);
        self.my_foods_window(ctx);
        self.settings_window(ctx);
        self.dialogs(ctx);

        if self.dirty && self.screenshot.is_none() {
            if let Err(e) = self.store.save(&self.lib) {
                self.toast_err(format!("Couldn't save: {}", e), ctx);
            }
            self.dirty = false;
        }
        self.handle_screenshot(ctx);
    }
}

/// Colours for the current light/dark choice; called at start-up and when the setting changes.
fn apply_theme(ctx: &egui::Context) {
    // Pin egui to one style slot so the Windows theme can't swap in egui's own dark/light style.
    ctx.set_theme(egui::Theme::Light);
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if dark() { egui::SystemTheme::Dark } else { egui::SystemTheme::Light }));
    ctx.style_mut(|s| {
        s.visuals = if dark() { egui::Visuals::dark() } else { egui::Visuals::light() };
        s.visuals.panel_fill = BG();
        s.visuals.window_fill = BG();
        s.visuals.override_text_color = Some(TEXT());
        s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, DIVIDER());
        s.visuals.selection.bg_fill = ACCENT;
        s.visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        s.visuals.hyperlink_color = LINK();
        s.visuals.extreme_bg_color = BG();
        // 3:1 against the page so text boxes are findable
        s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, gray(145));
        s.visuals.window_corner_radius = egui::CornerRadius::same(6);
        s.visuals.menu_corner_radius = egui::CornerRadius::same(6);
        let r4 = egui::CornerRadius::same(4);
        for w in [&mut s.visuals.widgets.noninteractive, &mut s.visuals.widgets.inactive, &mut s.visuals.widgets.hovered, &mut s.visuals.widgets.active, &mut s.visuals.widgets.open] {
            w.corner_radius = r4;
        }
        // buttons sit on tin and darken a step on hover; text fields stay page-coloured
        s.visuals.widgets.inactive.weak_bg_fill = SIDEBAR_BG();
        s.visuals.widgets.inactive.bg_fill = SIDEBAR_BG();
        s.visuals.widgets.hovered.weak_bg_fill = SIDEBAR_SEL();
        s.visuals.widgets.hovered.bg_fill = SIDEBAR_SEL();
        s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, gray(110));
        // window title bars use the band colour, not egui's cool grey
        s.visuals.widgets.open.weak_bg_fill = BAND();
        s.visuals.widgets.active.weak_bg_fill = ACCENT_SOFT();
        s.visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
        s.visuals.selection.bg_fill = if dark() { Color32::from_rgb(31, 92, 85) } else { Color32::from_rgb(190, 224, 218) };
        s.visuals.selection.stroke = Stroke::new(1.5, ACCENT);
        s.visuals.text_cursor.stroke = Stroke::new(2.0, ACCENT);
        // flat rack: no drop shadows on windows or pop-ups, a hairline edge instead
        s.visuals.window_shadow = egui::Shadow::NONE;
        s.visuals.popup_shadow = egui::Shadow::NONE;
        s.visuals.window_stroke = Stroke::new(1.0, DIVIDER());
    });
}

fn setup_style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let load = |name: &str| std::fs::read(format!("{}\\Fonts\\{}", windir, name)).ok();
    let base_prop = fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    let mut prop = base_prop.clone();
    let mut boldf = base_prop.clone();
    let mut lightf = base_prop.clone();
    if let Some(b) = load("segoeui.ttf") {
        fonts.font_data.insert("segoe".into(), Arc::new(egui::FontData::from_owned(b)));
        prop.insert(0, "segoe".into());
        lightf.insert(0, "segoe".into());
        boldf.insert(0, "segoe".into());
    }
    if let Some(b) = load("seguisb.ttf").or_else(|| load("segoeuib.ttf")) {
        fonts.font_data.insert("segoe-bold".into(), Arc::new(egui::FontData::from_owned(b)));
        boldf.insert(0, "segoe-bold".into());
    }
    if let Some(b) = load("segoeuisl.ttf") {
        fonts.font_data.insert("segoe-light".into(), Arc::new(egui::FontData::from_owned(b)));
        lightf.insert(0, "segoe-light".into());
    }
    if let Some(b) = load("seguisym.ttf") {
        fonts.font_data.insert("segoe-symbol".into(), Arc::new(egui::FontData::from_owned(b)));
        prop.push("segoe-symbol".into());
        boldf.push("segoe-symbol".into());
    }
    // Barlow Condensed (SIL Open Font License, app/data/fonts/OFL.txt): the label voice.
    fonts.font_data.insert("barlow-cond".into(), Arc::new(egui::FontData::from_static(include_bytes!("../../data/fonts/BarlowCondensed-SemiBold.ttf"))));
    let mut labelf = vec!["barlow-cond".to_string()];
    labelf.extend(prop.iter().cloned());
    fonts.families.insert(egui::FontFamily::Name("label".into()), labelf);
    fonts.families.insert(egui::FontFamily::Proportional, prop);
    fonts.families.insert(egui::FontFamily::Name("bold".into()), boldf);
    fonts.families.insert(egui::FontFamily::Name("light".into()), lightf);
    ctx.set_fonts(fonts);

    apply_theme(ctx);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(8.0, 6.0);
        s.spacing.interact_size.y = 28.0;
        s.spacing.button_padding = vec2(12.0, 4.0);
        use egui::{FontFamily::Proportional, FontId, TextStyle::*};
        s.text_styles = [
            (Heading, FontId::new(24.0, egui::FontFamily::Name("label".into()))),
            (Body, FontId::new(14.5, Proportional)),
            (Button, FontId::new(14.5, Proportional)),
            (Small, FontId::new(12.0, Proportional)),
            (Monospace, FontId::new(13.0, egui::FontFamily::Monospace)),
        ]
        .into();
    });
}
