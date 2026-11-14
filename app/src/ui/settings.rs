use super::widgets::*;
use super::{App, SettingsTab};
use crate::model::{self, UpdateChannel};
use crate::storage;
use eframe::egui::{self, vec2, Align2};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

/// The result of a background job, once it is ready (a job whose thread died is dropped).
fn take_job<T>(job: &mut Option<Receiver<T>>) -> Option<T> {
    match job.as_ref()?.try_recv() {
        Ok(v) => {
            *job = None;
            Some(v)
        }
        Err(TryRecvError::Disconnected) => {
            *job = None;
            None
        }
        Err(TryRecvError::Empty) => None,
    }
}

/// Content pushed right to line up under a numbered step.
fn indented(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::default().inner_margin(egui::Margin { left: 32, right: 0, top: 0, bottom: 0 }).show(ui, add);
}

impl App {
    /// Run the release checks off the UI thread; the Self-tests window opens when they finish.
    pub fn start_selftests(&mut self, ctx: &egui::Context) {
        if self.selftest_job.is_some() {
            return;
        }
        let lib = self.lib.clone();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(crate::selftest::run_all(&lib));
        });
        self.selftest_job = Some(rx);
        self.toast("Running self-tests…", ctx);
    }

    fn poll_jobs(&mut self, ctx: &egui::Context) {
        if self.selftest_job.is_none() && self.tracker_job.is_none() {
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
        if let Some(r) = take_job(&mut self.selftest_job) {
            self.selftest = Some(r);
        }
        if let Some((done, svc)) = take_job(&mut self.tracker_job) {
            let (n, now) = (done.len(), model::now_secs());
            for (id, calc) in done {
                if let Some(r) = self.lib.recipe_mut(id) {
                    if r.nutrition.is_none() {
                        r.nutrition = calc;
                    }
                    r.sent_to_tracker = Some(now);
                }
            }
            self.touch();
            self.toast(format!("Prepared {} recipe(s) for {}", n, svc), ctx);
        }
    }

    pub fn settings_window(&mut self, ctx: &egui::Context) {
        self.poll_jobs(ctx);
        if !self.settings_open {
            self.restore_dialog(ctx);
            return;
        }
        let mut open = true;
        let screen = ctx.screen_rect();
        egui::Window::new("Sync & Safety")
            .default_size(vec2(680.0, 520.0))
            .max_width(screen.width() - 24.0)
            .max_height(screen.height() - 80.0)
            .pivot(Align2::CENTER_CENTER)
            .default_pos(screen.center())
            .collapsible(false)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
                    for (t, n) in [
                        (SettingsTab::Sync, "Sync"),
                        (SettingsTab::Backup, "Backup & Restore"),
                        (SettingsTab::History, "Version History"),
                        (SettingsTab::Updates, "Updates"),
                        (SettingsTab::Trackers, "Health Trackers"),
                        (SettingsTab::Inbox, "Send from Claude"),
                    ] {
                        if Self::meal_tab(ui, n, self.settings_tab == t) {
                            self.settings_tab = t;
                            self.backup_list = None;
                            self.snap_list = None;
                        }
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.settings_tab {
                    SettingsTab::Sync => self.tab_sync(ui),
                    SettingsTab::Backup => self.tab_backup(ui),
                    SettingsTab::History => self.tab_history(ui),
                    SettingsTab::Updates => self.tab_updates(ui),
                    SettingsTab::Trackers => self.tab_trackers(ui),
                    SettingsTab::Inbox => self.tab_inbox(ui),
                });
            });
        if self.confirm_restore.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            open = false;
        }
        if !open {
            self.settings_open = false;
        }
        self.restore_dialog(ctx);
    }

    fn note(ui: &mut egui::Ui, t: &str) {
        ui.label(egui::RichText::new(t).color(MUTED()).size(13.0));
    }

    /// A folder path box with a "Choose…" button that opens the Windows folder picker.
    fn folder_row(ui: &mut egui::Ui, label: &str, path: &mut String, hint: &str, title: &str) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            let l = ui.label(label);
            let w = (ui.available_width() - 100.0).max(140.0);
            changed |= ui.add(egui::TextEdit::singleline(path).desired_width(w).hint_text(hint)).labelled_by(l.id).changed();
            if secondary_button(ui, "Choose…").clicked() {
                if let Some(d) = rfd::FileDialog::new().set_title(title).pick_folder() {
                    *path = d.to_string_lossy().to_string();
                    changed = true;
                }
            }
        });
        changed
    }

    fn tab_sync(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        section_head(ui, "Keep your library the same on every device", TEXT());
        Self::note(ui, "Choose a folder that your devices share (OneDrive, Dropbox, iCloud Drive or a network folder). Recipe Box keeps one sync file there and merges changes both ways: the newest edit of each recipe wins, and favorites, ratings and categories travel with their recipe. Deleted recipes stay deleted. A snapshot is taken before every sync.");
        ui.add_space(8.0);
        Self::folder_row(ui, "Sync folder", &mut self.sync_folder_edit, "", "Choose the folder your devices share");
        ui.horizontal_wrapped(|ui| {
            for var in ["OneDrive", "OneDriveConsumer"] {
                if let Ok(p) = std::env::var(var) {
                    if ui.small_button("Use OneDrive").on_hover_text(&p).clicked() {
                        self.sync_folder_edit = std::path::Path::new(&p).join("Recipe Box").to_string_lossy().to_string();
                    }
                    break;
                }
            }
            let dropbox = storage::documents_dir().parent().map(|h| h.join("Dropbox"));
            if let Some(d) = dropbox.filter(|d| d.exists()) {
                if ui.small_button("Use Dropbox").clicked() {
                    self.sync_folder_edit = d.join("Recipe Box").to_string_lossy().to_string();
                }
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if primary_button(ui, "Save & Sync Now").clicked() {
                self.lib.settings.sync_folder = self.sync_folder_edit.trim().to_string();
                if let Some(m) = self.sync_now(true) {
                    self.toast(m, &ctx);
                }
            }
            if !self.lib.settings.sync_folder.is_empty() && secondary_button(ui, "Stop syncing").clicked() {
                self.lib.settings.sync_folder.clear();
                self.sync_folder_edit.clear();
                self.touch();
            }
        });
        ui.add_space(6.0);
        if ui.checkbox(&mut self.lib.settings.auto_sync, "Sync automatically (at start and every 5 minutes; retries sooner after a failure)").changed() {
            self.touch();
        }
        ui.horizontal(|ui| {
            let l = ui.label("This device's name");
            if ui.text_edit_singleline(&mut self.lib.settings.device_name).labelled_by(l.id).changed() {
                self.touch();
            }
        });
        let last = self.lib.settings.last_sync.map(storage::fmt_stamp).unwrap_or_else(|| "never".into());
        Self::note(ui, &format!("Last synced: {}", last));
    }

    fn tab_backup(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        section_head(ui, "Back up everything in one file", TEXT());
        Self::note(ui, &format!(
            "Recipes, favorites, categories, meal plan, menus, grocery lists, pantry and settings go into a single file in {}{}.",
            storage::backups_dir().display(),
            if self.lib.settings.sync_folder.is_empty() { "" } else { " and a copy in your sync folder" }
        ));
        if primary_button(ui, "Back Up Now").clicked() {
            self.do_backup(&ctx);
            self.backup_list = None;
        }
        ui.add_space(14.0);
        section_head(ui, "Restore on this or a new device", TEXT());
        Self::note(ui, "Pick a backup below, choose a backup file (from a USB stick, say), or drop one onto this window. Your current library is saved to Version History first, so a restore can be undone.");
        ui.add_space(4.0);
        if secondary_button(ui, "Choose a Backup File…").clicked() {
            let picked = rfd::FileDialog::new().set_title("Choose a Recipe Box backup").add_filter("Recipe Box backup", &[storage::BACKUP_EXT]).pick_file();
            if let Some(p) = picked {
                self.confirm_restore = Some((p, "that backup file".into(), false));
            }
        }
        ui.add_space(6.0);
        if self.backup_list.is_none() {
            let extra: Vec<std::path::PathBuf> = Some(&self.lib.settings.sync_folder).filter(|s| !s.is_empty()).map(std::path::PathBuf::from).into_iter().collect();
            self.backup_list = Some(storage::list_backups(&extra));
        }
        let list: Vec<_> = self.backup_list.iter().flatten().take(15).cloned().collect();
        if list.is_empty() {
            Self::note(ui, "No backups found yet.");
        }
        egui::Grid::new("bk").striped(true).num_columns(3).spacing(vec2(16.0, 6.0)).show(ui, |ui| {
            for (p, created, n) in list {
                ui.label(storage::fmt_stamp(created));
                ui.label(format!("{} recipes", n));
                if ui.button("Restore").clicked() {
                    self.confirm_restore = Some((p, format!("the backup from {}", storage::fmt_stamp(created)), false));
                }
                ui.end_row();
            }
        });
    }

    fn tab_history(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        section_head(ui, "Roll back to an earlier version of your library", TEXT());
        Self::note(ui, "Recipe Box keeps snapshots automatically (every 10 minutes of changes, and before imports, merges, syncs, restores, app updates and deletions). Rolling back saves the current version first.");
        if secondary_button(ui, "Take a snapshot now").clicked() {
            let _ = self.store.snapshot(&self.lib, "taken by you");
            self.snap_list = None;
            self.toast("Snapshot saved", &ctx);
        }
        ui.add_space(6.0);
        if self.snap_list.is_none() {
            self.snap_list = Some(self.store.snapshots());
        }
        let snaps: Vec<_> = self.snap_list.iter().flatten().take(40).cloned().collect();
        if snaps.is_empty() {
            Self::note(ui, if self.store.read_only { "History is off in preview mode." } else { "No snapshots yet." });
            return;
        }
        let when = |ui: &mut egui::Ui, stamp: String, reason: &str| {
            ui.vertical(|ui| {
                ui.add(egui::Label::new(stamp).extend());
                ui.add(egui::Label::new(egui::RichText::new(reason).color(MUTED()).size(12.5)).extend());
            });
        };
        egui::Grid::new("hist").striped(true).num_columns(3).spacing(vec2(16.0, 6.0)).show(ui, |ui| {
            let live = &self.lib.recipes;
            when(ui, "Now".into(), "your library as it is");
            ui.label(format!("{} recipes, {} favorites", live.iter().filter(|r| !r.in_trash).count(), live.iter().filter(|r| r.favorite).count()));
            ui.label(egui::RichText::new("Current").color(MUTED()));
            ui.end_row();
            for s in snaps {
                when(ui, storage::fmt_stamp(s.taken), &s.reason);
                ui.label(format!("{} recipes, {} favorites", s.recipes, s.favorites));
                if ui.button("Roll back").clicked() {
                    self.confirm_restore = Some((s.path.clone(), format!("the version from {}", storage::fmt_stamp(s.taken)), true));
                }
                ui.end_row();
            }
        });
    }

    fn tab_updates(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        section_head(ui, &format!("Recipe Box {}", model::APP_VERSION), TEXT());
        let mut ch = self.lib.settings.update_channel;
        ui.radio_value(&mut ch, UpdateChannel::Stable, "Stable — updates after they've been tested on the beta channel");
        ui.radio_value(&mut ch, UpdateChannel::Beta, "Beta — get new versions early and help catch problems before everyone else");
        if ch != self.lib.settings.update_channel {
            self.lib.settings.update_channel = ch;
            self.touch();
        }
        Self::note(ui, "Your library is stored outside the program folder and a snapshot is taken whenever a new version first opens it, so updates and reinstalls can't remove your recipes, favorites or collections.");
        ui.add_space(10.0);
        section_head(ui, "Release checks", TEXT());
        Self::note(ui, "Before each release (and after major system updates) these checks cover timers, step-by-step mode, video playback links, every site import rule, the ingredient reader and data safety.");
        ui.horizontal(|ui| {
            let running = self.selftest_job.is_some();
            if ui.add_enabled_ui(!running, |ui| primary_button(ui, "Run self-tests now")).inner.clicked() {
                self.start_selftests(&ctx);
            }
            if running {
                ui.spinner();
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if secondary_button(ui, "Check for updates").clicked() {
                self.toast("No update server is set up for this build yet; you have the latest local version.", &ctx);
            }
            if secondary_button(ui, "Remind me later").clicked() {
                let t = model::now_secs() + storage::UPDATE_REMIND_DAYS * 86_400;
                self.lib.settings.update_remind_after = Some(t);
                self.touch();
            }
        });
        if let Some(t) = self.lib.settings.update_remind_after {
            Self::note(ui, &format!("Next update reminder: {}", storage::fmt_stamp(t)));
        }
    }

    fn tab_trackers(&mut self, ui: &mut egui::Ui) {
        section_head(ui, "Send recipes to a health tracker", TEXT());
        Self::note(ui, "Recipe Box prepares each recipe's per-serving nutrition (and its ingredient list) as a file your tracker can import — for Cronometer, add it as a Custom Food or paste the ingredient list into its recipe importer.");
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Service");
            egui::ComboBox::from_id_salt("svc").selected_text(self.lib.settings.tracker_service.clone()).show_ui(ui, |ui| {
                for s in crate::health::SERVICES {
                    if ui.selectable_label(self.lib.settings.tracker_service == *s, *s).clicked() {
                        self.lib.settings.tracker_service = s.to_string();
                        self.dirty = true;
                    }
                }
            });
            let url = crate::health::service_url(&self.lib.settings.tracker_service);
            if !url.is_empty() && link_button(ui, "Open website", 13.5).clicked() {
                crate::cooking::open_external(url);
            }
        });
        let def = crate::health::default_folder(&self.lib.settings.tracker_service).to_string_lossy().to_string();
        if Self::folder_row(ui, "Save files to", &mut self.lib.settings.tracker_folder, &def, "Choose where tracker files go") {
            self.dirty = true;
        }
        if ui.checkbox(&mut self.lib.settings.tracker_auto_send, "Send automatically whenever I save a recipe").changed() {
            self.touch();
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let running = self.tracker_job.is_some();
            if ui.add_enabled_ui(!running, |ui| primary_button(ui, "Send all recipes now")).inner.clicked() {
                let recipes: Vec<model::Recipe> = self.lib.recipes.iter().filter(|r| !r.in_trash).cloned().collect();
                let (svc, folder) = (self.lib.settings.tracker_service.clone(), self.lib.settings.tracker_folder.clone());
                let (tx, rx) = channel();
                std::thread::spawn(move || {
                    let mut done = vec![];
                    for mut r in recipes {
                        let calc = r.nutrition.is_none().then(|| crate::nutrition::calculate(&r).total);
                        if calc.is_some() {
                            r.nutrition = calc.clone();
                        }
                        if crate::health::export(&r, &svc, &folder).is_ok() {
                            done.push((r.id, calc));
                        }
                    }
                    let _ = tx.send((done, svc));
                });
                self.tracker_job = Some(rx);
            }
            if running {
                ui.spinner();
            }
        });
    }

    fn tab_inbox(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let dir = crate::inbox::inbox_dir();
        let ready = dir.join(crate::inbox::README_NAME).exists();
        section_head(ui, "Send recipes from Claude", TEXT());
        Self::note(ui, "Ask Claude for a recipe, then say \"save it to Recipe Box\". Claude drops it in a folder this app watches, and it appears here within seconds for a quick review.");
        ui.add_space(8.0);

        let step = |ui: &mut egui::Ui, n: &str, title: &str, done: bool| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::hover());
                if done {
                    ui.painter().circle_filled(r.center(), 11.0, OK_GREEN);
                    draw_icon(ui.painter(), Icon::Check, r.center(), egui::Color32::WHITE);
                } else {
                    ui.painter().circle_stroke(r.center(), 10.5, egui::Stroke::new(1.5, MUTED()));
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, n, label(16.0), TEXT());
                }
                ui.label(egui::RichText::new(title).size(15.5).strong());
            });
        };

        // one primary at a time: set up first, then copying the instructions is the next step
        step(ui, "1", "Set up the inbox", ready);
        indented(ui, |ui| {
            ui.horizontal(|ui| {
                let label = if ready { "Set up again" } else { "Set up inbox" };
                let b = if ready { secondary_button(ui, label) } else { primary_button(ui, label) };
                if b.clicked() {
                    match crate::inbox::setup_inbox() {
                        Ok(d) => self.toast(format!("Inbox ready: {}", d.display()), &ctx),
                        Err(e) => self.toast_err(e, &ctx),
                    }
                }
                if ready && secondary_button(ui, "Open folder").clicked() {
                    crate::cooking::open_external(&dir.to_string_lossy());
                }
            });
            ui.label(egui::RichText::new(dir.to_string_lossy()).size(12.5).color(MUTED()));
        });
        ui.add_space(10.0);

        step(ui, "2", "Tell Claude how to reach it", false);
        indented(ui, |ui| {
            let label = "Copy instructions for Claude";
            let b = if ready { primary_button(ui, label) } else { secondary_button(ui, label) };
            if b.clicked() {
                if !ready {
                    let _ = crate::inbox::setup_inbox();
                }
                ctx.copy_text(crate::inbox::claude_instructions());
                self.toast("Copied. Paste it into Claude.", &ctx);
            }
            ui.label(egui::RichText::new("• Claude Code: paste it into a chat, or into your CLAUDE.md so it always knows. Claude Code writes the file itself.").size(13.5));
            ui.label(egui::RichText::new("• Claude desktop app: turn on a file-access connector (for example Filesystem), allow the inbox folder above, then paste the instructions into a project or chat.").size(13.5));
            ui.label(egui::RichText::new("• Claude on the web or phone can't reach your computer: ask it for the recipe as JSON, copy the reply, and paste it under Browser › Paste recipe text.").size(13.5));
        });
        ui.add_space(10.0);

        step(ui, "3", "Ask for a recipe", false);
        indented(ui, |ui| {
            ui.label(egui::RichText::new("For example: \"Find me a good weeknight chili and save it to Recipe Box.\" Keep Recipe Box open: the recipe opens for review, and duplicates are merged.").italics().size(13.5));
        });
        ui.add_space(12.0);

        egui::CollapsingHeader::new("What the instructions say").show(ui, |ui| {
            let mut t = crate::inbox::claude_instructions();
            ui.add(egui::TextEdit::multiline(&mut t).code_editor().interactive(false).desired_width(f32::INFINITY).desired_rows(14));
        });
        egui::CollapsingHeader::new("Other ways to send recipes").show(ui, |ui| {
            for l in [
                "• a .url or .txt file containing a recipe's web address",
                "• a .txt or .md file with recipe text (title, then Ingredients and Directions)",
                "• a .html file of a saved recipe page",
                "• a .json file: schema.org Recipe data, or the simple form in the instructions",
                "• from a terminal: recipe_box --import <file or web address>",
            ] {
                ui.label(egui::RichText::new(l).size(13.5));
            }
        });
    }

    /// Asks before a backup restore or a Version History rollback replaces the library.
    fn restore_dialog(&mut self, ctx: &egui::Context) {
        let Some((path, label, is_snapshot)) = self.confirm_restore.clone() else { return };
        let (title, action) = if is_snapshot { ("Roll back library?", "Roll Back") } else { ("Restore library?", "Restore") };
        let answer = confirm_modal(
            ctx,
            "confirm-restore",
            title,
            &format!("Replace your library with {}?", label),
            "Your current library is saved to Version History first, so you can switch back.",
            action,
        );
        match answer {
            None => return,
            Some(false) => {}
            Some(true) if is_snapshot => match storage::load_snapshot(&path) {
                Ok(mut old) => {
                    let _ = self.store.snapshot(&self.lib, "before rollback");
                    old.settings = self.lib.settings.clone();
                    self.lib = old;
                    self.open_recipe = None;
                    self.touch();
                    self.toast(format!("Rolled back to {}", label), ctx);
                }
                Err(e) => self.toast_err(e, ctx),
            },
            Some(true) => match storage::read_backup(&path) {
                Ok(b) => {
                    let _ = self.store.snapshot(&self.lib, "before restore");
                    let device = self.lib.settings.device_name.clone();
                    if !self.store.read_only {
                        storage::restore_photos(&b, &storage::photos_dir(&self.store.dir));
                    }
                    self.photos.clear();
                    self.lib = b.library;
                    self.lib.ensure_cuisines();
                    self.lib.settings.device_name = device;
                    self.lib.app_version = model::APP_VERSION.into();
                    self.open_recipe = None;
                    self.touch();
                    self.toast(format!("Restored {} recipes", self.lib.recipes.len()), ctx);
                }
                Err(e) => self.toast_err(e, ctx),
            },
        }
        self.confirm_restore = None;
        self.snap_list = None;
    }
}
