use super::widgets::*;
use super::photos::draw_picture;
use super::{App, CatSel, RecipeSort, Review, Section, ViewMode};
use crate::cooking::{self, StepMode, Timer};
use crate::ingredients::{self, find_times, format_qty, parse_ingredient};
use crate::model::{self, MealType, Recipe};
use crate::nutrition;
use eframe::egui::text::LayoutJob;
use eframe::egui::{self, pos2, vec2, Align, Align2, Color32, Layout, Rect, Sense, Stroke};

pub use crate::model::{recipe_matches, search_words};

pub use crate::cooking::Trial;

fn clamp_nutrition(mut n: model::Nutrition) -> model::Nutrition {
    for v in [&mut n.calories, &mut n.protein_g, &mut n.fat_g, &mut n.carbs_g, &mut n.fiber_g, &mut n.sugar_g, &mut n.sodium_mg] {
        *v = v.max(0.0);
    }
    n
}

/// Scale presets: the original lists 8 (0x06000db2, text encrypted) — these values are estimated.
pub const SCALE_PRESETS: &[(f64, &str)] = &[(0.25, "¼×"), (1.0 / 3.0, "⅓×"), (0.5, "½×"), (1.0, "1×"), (1.5, "1½×"), (2.0, "2×"), (3.0, "3×"), (4.0, "4×")];

/// How long the "Moved to Trash · Undo" bar stays.
pub const UNDO_SECS: f64 = 10.0;

pub fn white() -> egui::Frame {
    egui::Frame::default().fill(BG())
}

impl App {
    pub fn filtered_recipes(&self, cat: &CatSel, search: &str) -> Vec<u64> {
        let words = search_words(search);
        let mut v: Vec<&Recipe> = self
            .lib
            .recipes
            .iter()
            .filter(|r| match cat {
                CatSel::Trash => r.in_trash,
                _ => !r.in_trash,
            })
            .filter(|r| match cat {
                CatSel::All | CatSel::Recent | CatSel::Trash => true,
                CatSel::TopRated => r.rating >= 4,
                CatSel::Favorites => r.favorite,
                CatSel::Uncategorized => r.categories.is_empty(),
                CatSel::Category(c) => r.categories.iter().any(|x| x == c || x.starts_with(&format!("{}/", c))),
            })
            .filter(|r| recipe_matches(r, &words))
            .collect();
        let sort = if *cat == CatSel::Recent { RecipeSort::MostRecent } else { self.sort };
        match sort {
            RecipeSort::Name => v.sort_by_key(|r| r.name.to_lowercase()),
            RecipeSort::Rating => v.sort_by(|a, b| b.rating.cmp(&a.rating).then(a.name.cmp(&b.name))),
            RecipeSort::MostRecent => v.sort_by(|a, b| b.created.cmp(&a.created)),
        }
        // No cap on how many recipes a list shows (Paprika has no recipe limit); Top Rated lists
        // the best rated first.
        if *cat == CatSel::TopRated {
            v.sort_by(|a, b| b.rating.cmp(&a.rating).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        }
        v.iter().map(|r| r.id).collect()
    }

    pub fn recipes_page(&mut self, ui: &mut egui::Ui) {
        if self.editing.is_some() {
            self.edit_page(ui);
            return;
        }
        if let Some(id) = self.open_recipe {
            if self.lib.recipe(id).is_some() {
                self.detail_page(ui, id);
                return;
            }
            self.open_recipe = None;
        }
        egui::SidePanel::left("cats").exact_width(189.0).resizable(false).frame(white()).show_inside(ui, |ui| self.categories_column(ui));
        let ids = self.filtered_recipes(&self.cat.clone(), &self.search.clone());
        egui::TopBottomPanel::top("rtool").exact_height(48.0).frame(white()).show_inside(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.add_space(4.0);
                for (m, icon, tip) in [(ViewMode::List, Icon::ListDetail, "List with pictures"), (ViewMode::Compact, Icon::ListLines, "Compact list"), (ViewMode::Grid, Icon::Grid, "Grid")] {
                    if tool_button(ui, icon, self.view_mode == m, tip).clicked() {
                        self.view_mode = m;
                    }
                }
                let sr = tool_button(ui, Icon::Sliders, false, "Sort");
                dropdown(ui, &sr, "sortpop", |ui| {
                    for (s, n) in [(RecipeSort::Name, "Sort by name"), (RecipeSort::Rating, "Sort by rating"), (RecipeSort::MostRecent, "Most recent first")] {
                        if ui.selectable_label(self.sort == s, n).clicked() {
                            self.sort = s;
                            self.lib.settings.recipe_sort = s as u8;
                            self.touch();
                        }
                    }
                });
                if tool_button(ui, Icon::Check, self.select_mode, "Select recipes (to delete several at once)").clicked() {
                    self.select_mode = !self.select_mode;
                    self.selected.clear();
                }
                if self.select_mode {
                    let in_trash = self.cat == CatSel::Trash;
                    let n = self.selected.len();
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(format!("{} selected", n)).size(15.0));
                    if in_trash {
                        if ui.add_enabled(n > 0, egui::Button::new(egui::RichText::new("Restore").size(14.5)).min_size(vec2(0.0, 30.0))).clicked() {
                            let sel = self.selected.clone();
                            self.restore_recipes(&sel);
                        }
                        if ui.add_enabled(n > 0, egui::Button::new(egui::RichText::new("Delete Forever").size(14.5).color(Color32::WHITE)).fill(RED()).min_size(vec2(0.0, 30.0))).clicked() {
                            self.confirm_delete = Some(self.selected.clone());
                        }
                    } else if ui.add_enabled(n > 0, egui::Button::new(egui::RichText::new("Delete").size(14.5).color(Color32::WHITE)).fill(RED()).min_size(vec2(0.0, 30.0))).clicked() {
                        let sel = self.selected.clone();
                        let now = ui.input(|i| i.time);
                        self.trash_recipes(&sel, now);
                    }
                    if link_button(ui, if n == ids.len() && n > 0 { "Select none" } else { "Select all" }, 14.0).clicked() {
                        if n == ids.len() {
                            self.selected.clear();
                        } else {
                            self.selected = ids.clone();
                        }
                    }
                    if link_button(ui, "Done", 14.0).clicked() {
                        self.select_mode = false;
                        self.selected.clear();
                    }
                } else if self.cat == CatSel::Trash && !ids.is_empty() {
                    ui.add_space(6.0);
                    if ui.add(egui::Button::new(egui::RichText::new("Empty Trash").size(14.5).color(RED())).min_size(vec2(0.0, 30.0))).clicked() {
                        self.confirm_delete = Some(ids.clone());
                    }
                }
                if self.select_mode {
                    return; // the selection buttons use the whole toolbar
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let pr = tool_button(ui, Icon::Plus, false, "Add a recipe");
                    dropdown(ui, &pr, "addpop", |ui| {
                        if ui.button("New recipe").clicked() {
                            self.editing = Some(Recipe { categories: match &self.cat { CatSel::Category(c) => vec![c.clone()], _ => vec![] }, ..Default::default() });
                        }
                        if ui.button("Import from a web page…").clicked() {
                            self.section = Section::Browser;
                        }
                        if ui.button("Paste recipe text…").clicked() {
                            self.section = Section::Browser;
                        }
                    });
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .hint_text(egui::RichText::new("Search").italics().color(MUTED()))
                            .font(font(15.0))
                            .desired_width(146.0)
                            .min_size(vec2(160.0, 38.0))
                            .margin(egui::Margin::symmetric(6, 9)),
                    );
                    ui.label(egui::RichText::new(format!("{} {}", ids.len(), if ids.len() == 1 { "recipe" } else { "recipes" })).font(label(17.0)).color(TEXT()));
                });
            });
        });
        // Undo bar after moving recipes to Trash (shown for 10 seconds).
        let now = ui.input(|i| i.time);
        if let Some((undo_ids, t0)) = self.undo_trash.clone() {
            if now - t0 > UNDO_SECS {
                self.undo_trash = None;
            } else {
                egui::TopBottomPanel::bottom("undo").exact_height(44.0).frame(egui::Frame::default().fill(Color32::from_rgb(40, 44, 52))).show_inside(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.add_space(14.0);
                        ui.label(egui::RichText::new(format!("Moved {} recipe(s) to Trash", undo_ids.len())).color(Color32::WHITE).size(14.5));
                        ui.add_space(10.0);
                        if ui.add(egui::Label::new(egui::RichText::new("Undo").color(Color32::from_rgb(120, 180, 255)).size(14.5).strong()).sense(Sense::click())).clicked() {
                            self.restore_recipes(&undo_ids);
                            self.undo_trash = None;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add_space(12.0);
                            if ui.add(egui::Button::new(egui::RichText::new("Close").color(gray(200)).size(14.0)).frame(false)).clicked() {
                                self.undo_trash = None;
                            }
                        });
                    });
                });
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
            }
        }
        // Delete key removes the selection (Select mode).
        if self.select_mode && !self.selected.is_empty() && ui.input(|i| i.key_pressed(egui::Key::Delete)) && !ui.ctx().wants_keyboard_input() {
            let sel = self.selected.clone();
            if self.cat == CatSel::Trash {
                self.confirm_delete = Some(sel);
            } else {
                self.trash_recipes(&sel, now);
            }
        }
        egui::CentralPanel::default().frame(white()).show_inside(ui, |ui| match self.view_mode {
            ViewMode::Grid => self.recipe_grid(ui, &ids),
            _ => self.recipe_list(ui, &ids),
        });
    }

    fn categories_column(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let (hrect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
        ui.painter().text(pos2(hrect.left() + 20.0, hrect.center().y + 1.0), Align2::LEFT_CENTER, "Categories", label(24.0), TEXT());
        let prect = Rect::from_center_size(pos2(hrect.right() - 24.0, hrect.center().y), vec2(32.0, 32.0));
        let presp = ui.interact(prect, ui.id().with("addcat"), Sense::click());
        draw_icon(ui.painter(), Icon::Plus, prect.center(), if presp.hovered() { TEXT() } else { gray(150) });
        if presp.on_hover_text("New category").clicked() {
            self.new_category = Some(String::new());
        }
        ui.painter().line_segment([hrect.left_bottom(), hrect.right_bottom()], Stroke::new(1.0, DIVIDER()));
        ui.add_space(1.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let fixed = [
                (CatSel::All, Icon::Home, "All Recipes"),
                (CatSel::Recent, Icon::Clock, "Most Recent"),
                (CatSel::TopRated, Icon::Star, "Top Rated"),
                (CatSel::Favorites, Icon::Heart, "Favorites"),
                (CatSel::Uncategorized, Icon::Archive, "Uncategorized"),
                (CatSel::Trash, Icon::Trash, "Trash"),
            ];
            for (c, icon, label) in fixed {
                if self.cat_row(ui, &c, icon, label, 0.0, None) {
                    self.cat = c;
                }
            }
            let mut tops: Vec<String> = self.lib.categories.iter().filter(|c| !c.contains('/')).cloned().collect();
            tops.sort_by_key(|c| c.to_lowercase());
            for t in tops {
                let children: Vec<String> = self.lib.categories.iter().filter(|c| c.starts_with(&format!("{}/", t))).cloned().collect();
                let exp = self.expanded.contains(&t);
                let chev = if children.is_empty() { None } else { Some(exp) };
                let c = CatSel::Category(t.clone());
                if self.cat_row(ui, &c, Icon::Folder, &t, 0.0, chev) {
                    self.cat = c;
                }
                if exp {
                    for ch in children {
                        let label = ch.rsplit('/').next().unwrap_or(&ch).to_string();
                        let c = CatSel::Category(ch.clone());
                        if self.cat_row(ui, &c, Icon::Folder, &label, 18.0, None) {
                            self.cat = c;
                        }
                    }
                }
            }
        });
    }

    /// One category row; returns true when selected. Handles the expand chevron and drops.
    fn cat_row(&mut self, ui: &mut egui::Ui, c: &CatSel, icon: Icon, label: &str, indent: f32, chevron: Option<bool>) -> bool {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
        let sel = &self.cat == c;
        let p = ui.painter();
        let chip = rect.shrink2(vec2(6.0, 1.0));
        if sel {
            p.rect_filled(chip, 4.0, ACCENT);
        } else if resp.hovered() {
            p.rect_filled(chip, 4.0, SIDEBAR_SEL());
        }
        let fg = if sel { Color32::WHITE } else { TEXT() };
        let ic = if sel { Color32::WHITE } else { ICON() };
        if let Some(open) = chevron {
            draw_icon(p, if open { Icon::ChevronDown } else { Icon::ChevronRight }, pos2(rect.left() + 14.0, rect.center().y), ic);
        }
        if let CatSel::Category(name) = c {
            // the category's label swatch: the colour its recipes carry everywhere
            let sw = Rect::from_center_size(pos2(rect.left() + 34.0 + indent, rect.center().y), vec2(12.0, 12.0));
            p.rect_filled(sw, 2.0, label_color(&self.lib.label_colors, name));
            if sel {
                p.rect_stroke(sw, 2.0, Stroke::new(1.0, Color32::WHITE), egui::StrokeKind::Outside);
            }
        } else {
            draw_icon(p, icon, pos2(rect.left() + 34.0 + indent, rect.center().y), ic);
        }
        text_elided(p, pos2(rect.left() + 50.0 + indent, rect.center().y), Align2::LEFT_CENTER, label, fmt(font(15.0), fg), rect.width() - 58.0 - indent);
        // drop a recipe on a category to file it
        if let Some(id) = resp.dnd_release_payload::<u64>() {
            if let CatSel::Category(name) = c {
                if let Some(r) = self.lib.recipe_mut(*id) {
                    if !r.categories.contains(name) {
                        r.categories.push(name.clone());
                    }
                }
                self.save_recipe_changes(*id);
            } else if *c == CatSel::Favorites {
                if let Some(r) = self.lib.recipe_mut(*id) {
                    r.favorite = true;
                }
                self.save_recipe_changes(*id);
            }
        }
        if resp.clicked() {
            if chevron.is_some() && resp.interact_pointer_pos().map(|p| p.x < rect.left() + 22.0).unwrap_or(false) {
                let name = label.to_string();
                if let Some(i) = self.expanded.iter().position(|e| *e == name) {
                    self.expanded.remove(i);
                } else {
                    self.expanded.push(name);
                }
                return false;
            }
            return true;
        }
        false
    }

    // ---------------- deleting ----------------

    /// Move recipes to Trash (reversible: an Undo bar appears, and Trash keeps them).
    pub fn trash_recipes(&mut self, ids: &[u64], now: f64) {
        let t = model::now_secs();
        for id in ids {
            if let Some(r) = self.lib.recipe_mut(*id) {
                r.in_trash = true;
                r.modified = t;
            }
        }
        if self.open_recipe.map(|o| ids.contains(&o)).unwrap_or(false) {
            self.open_recipe = None;
        }
        self.selected.retain(|s| !ids.contains(s));
        self.undo_trash = Some((ids.to_vec(), now));
        self.touch();
    }

    pub fn restore_recipes(&mut self, ids: &[u64]) {
        let t = model::now_secs();
        for id in ids {
            if let Some(r) = self.lib.recipe_mut(*id) {
                r.in_trash = false;
                r.modified = t;
            }
        }
        self.selected.retain(|s| !ids.contains(s));
        self.touch();
    }

    /// Remove for good (a snapshot is taken first, so Version History can still bring them back).
    /// Like the original (0x06000f00), only recipes already in Trash are removed; others are skipped.
    pub fn delete_forever(&mut self, ids: &[u64]) {
        let ids: Vec<u64> = ids.iter().copied().filter(|id| self.lib.recipe(*id).map(|r| r.in_trash).unwrap_or(false)).collect();
        if ids.is_empty() {
            return;
        }
        let ids = &ids[..];
        let _ = self.store.snapshot(&self.lib, "before deleting recipes");
        let t = model::now_secs();
        for id in ids {
            if let Some(r) = self.lib.recipe(*id) {
                let uid = r.uid.clone();
                self.lib.tombstones.push((uid, t));
            }
        }
        self.lib.recipes.retain(|r| !ids.contains(&r.id));
        self.selected.retain(|s| !ids.contains(s));
        if self.open_recipe.map(|o| ids.contains(&o)).unwrap_or(false) {
            self.open_recipe = None;
        }
        self.touch();
    }

    /// Small round trash button over a card or row; returns true when clicked.
    fn trash_button(ui: &mut egui::Ui, c: egui::Pos2, id: u64, show: bool, forever: bool) -> bool {
        let rect = Rect::from_center_size(c, vec2(26.0, 26.0));
        let resp = ui.interact(rect, ui.id().with(("del", id)), Sense::click());
        if show || resp.hovered() {
            let p = ui.painter();
            let bg = if resp.hovered() { RED() } else { Color32::from_white_alpha(235) };
            p.circle_filled(c, 13.0, bg);
            p.circle_stroke(c, 13.0, Stroke::new(1.0, gray(200)));
            draw_icon(p, Icon::Trash, c + vec2(0.0, 0.5), if resp.hovered() { Color32::WHITE } else { gray(90) });
        }
        let tip = if forever { "Delete forever" } else { "Move to Trash" };
        resp.on_hover_text(tip).clicked()
    }

    /// Selection checkbox drawn over a card or row.
    fn select_mark(p: &egui::Painter, c: egui::Pos2, on: bool) {
        p.circle_filled(c, 11.0, if on { ACCENT } else { Color32::from_white_alpha(230) });
        p.circle_stroke(c, 11.0, Stroke::new(1.5, if on { ACCENT } else { gray(150) }));
        if on {
            draw_icon(p, Icon::Check, c, Color32::WHITE);
        }
    }

    /// Right-click menu in the original's order (0x06000ee2): in Trash only Restore; otherwise
    /// Open, Edit | Duplicate | Add to Grocery List, Add to Meal Plan, Favorite, Pin | Delete.
    fn recipe_context_menu(&mut self, resp: &egui::Response, id: u64) {
        resp.context_menu(|ui| {
            let Some(r) = self.lib.recipe(id).cloned() else { return };
            if r.in_trash {
                if ui.button("Restore").clicked() {
                    self.restore_recipes(&[id]);
                    ui.close_menu();
                }
                return;
            }
            if ui.button("Open").clicked() {
                self.open_recipe = Some(id);
                ui.close_menu();
            }
            if ui.button("Edit").clicked() {
                self.editing = Some(r.clone());
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Duplicate").clicked() {
                let mut copy = r.clone();
                copy.uid = String::new();
                copy.name = format!("{} (copy)", r.name);
                copy.pinned = false;
                copy.created = model::now_secs();
                copy.modified = copy.created;
                let new_id = self.lib.add_recipe(copy);
                self.save_recipe_changes(new_id);
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Add to Grocery List…").clicked() {
                self.add_to_list = Some((id, 0, true, 1));
                ui.close_menu();
            }
            if ui.button("Add to Meal Plan…").clicked() {
                self.meal_add = Some((self.today, MealType::Dinner, id));
                ui.close_menu();
            }
            if ui.button(if r.favorite { "Remove from Favorites" } else { "Add to Favorites" }).clicked() {
                self.lib.recipe_mut(id).unwrap().favorite = !r.favorite;
                self.save_recipe_changes(id);
                ui.close_menu();
            }
            if ui.button(if r.pinned { "Unpin" } else { "Pin to Sidebar" }).clicked() {
                self.lib.recipe_mut(id).unwrap().pinned = !r.pinned;
                self.save_recipe_changes(id);
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Delete").clicked() {
                let now = ui.input(|i| i.time);
                self.trash_recipes(&[id], now);
                ui.close_menu();
            }
        });
    }

    fn recipe_grid(&mut self, ui: &mut egui::Ui, ids: &[u64]) {
        let in_trash = self.cat == CatSel::Trash;
        let mut delete_one: Option<u64> = None;
        let mut toggle: Option<u64> = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let avail = ui.available_width();
            // 140-px cards on a 160-px pitch; the last card doesn't need its 20-px gap.
            let cols = ((avail + 10.0) / 160.0).floor().max(1.0) as usize;
            let rows = ids.len().div_ceil(cols);
            let (area, _) = ui.allocate_exact_size(vec2(avail, rows as f32 * 256.0 + 16.0), Sense::hover());
            let clip = ui.clip_rect();
            for (i, id) in ids.iter().enumerate() {
                let x = area.left() + 16.0 + (i % cols) as f32 * 160.0;
                let y = area.top() + 16.0 + (i / cols) as f32 * 256.0;
                let card = Rect::from_min_size(pos2(x - 4.0, y - 4.0), vec2(148.0, 248.0));
                if !card.intersects(clip) {
                    continue;
                }
                let resp = ui.interact(card, ui.id().with(("card", id)), Sense::click_and_drag());
                let Some(r) = self.lib.recipe(*id) else { continue };
                let p = ui.painter();
                if resp.hovered() {
                    p.rect_filled(card, 4.0, gray(242));
                }
                // the tin label: category colour band with its name in condensed caps
                let (lname, lcol) = recipe_label(&self.lib.label_colors, &r.categories);
                let band = Rect::from_min_size(pos2(x, y), vec2(140.0, 24.0));
                p.rect_filled(band, egui::CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, lcol);
                let mut lj = caps(&lname, 14.0, Color32::WHITE);
                lj.wrap = egui::text::TextWrapping { max_width: 128.0, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
                let lg = ui.fonts(|f| f.layout_job(lj));
                p.galley(pos2(band.left() + 8.0, band.center().y - lg.size().y / 2.0), lg, Color32::WHITE);
                let img = Rect::from_min_size(pos2(x, y + 24.0), vec2(140.0, 140.0));
                let tex = self.photos.get(ui.ctx(), &r.photo);
                draw_picture(p, img, tex.as_ref(), r.photo_seed, true);
                if !r.review_flags.is_empty() {
                    let c = pos2(img.right() - 13.0, img.top() + 13.0);
                    p.circle_filled(c, 10.0, Color32::WHITE);
                    draw_icon(p, Icon::Warning, c, WARN());
                }
                if r.favorite {
                    let c = pos2(img.left() + 14.0, img.top() + 14.0);
                    p.circle_filled(c, 10.0, Color32::from_white_alpha(220));
                    draw_icon(p, Icon::Heart, pos2(c.x, c.y + 0.5), RED());
                }
                let mut job = LayoutJob::single_section(r.name.clone(), fmt(font(14.0), TEXT()));
                job.wrap = egui::text::TextWrapping { max_width: 142.0, max_rows: 2, break_anywhere: false, overflow_character: Some('…') };
                let g = ui.fonts(|f| f.layout_job(job));
                let lines = g.rows.len();
                p.galley(pos2(x, y + 172.0), g, TEXT());
                let sy = if lines >= 2 { y + 224.0 } else { y + 205.0 };
                stars(p, pos2(x, sy), r.rating, 15.0);
                let selected = self.selected.contains(id);
                if self.select_mode {
                    if selected {
                        p.rect_stroke(card, 4.0, Stroke::new(2.5, ACCENT), egui::StrokeKind::Inside);
                    }
                    Self::select_mark(p, pos2(img.left() + 15.0, img.top() + 15.0), selected);
                } else {
                    let show = resp.hovered();
                    if Self::trash_button(ui, pos2(img.right() - 17.0, img.bottom() - 17.0), *id, show, in_trash) {
                        delete_one = Some(*id);
                    }
                }
                if resp.drag_started() && !self.select_mode {
                    resp.dnd_set_drag_payload(*id);
                }
                if resp.clicked() {
                    if self.select_mode {
                        toggle = Some(*id);
                    } else {
                        self.open_recipe = Some(*id);
                    }
                }
                self.recipe_context_menu(&resp, *id);
            }
        });
        self.apply_card_actions(ui, delete_one, toggle, in_trash);
    }

    fn apply_card_actions(&mut self, ui: &egui::Ui, delete_one: Option<u64>, toggle: Option<u64>, in_trash: bool) {
        if let Some(id) = delete_one {
            if in_trash {
                self.confirm_delete = Some(vec![id]);
            } else {
                let now = ui.input(|i| i.time);
                self.trash_recipes(&[id], now);
            }
        }
        if let Some(id) = toggle {
            if let Some(i) = self.selected.iter().position(|s| *s == id) {
                self.selected.remove(i);
            } else {
                self.selected.push(id);
            }
        }
    }

    fn recipe_list(&mut self, ui: &mut egui::Ui, ids: &[u64]) {
        let compact = self.view_mode == ViewMode::Compact;
        let h = if compact { 34.0 } else { 66.0 };
        let in_trash = self.cat == CatSel::Trash;
        let mut delete_one: Option<u64> = None;
        let mut toggle: Option<u64> = None;
        let select_mode = self.select_mode;
        let lead = if select_mode { 30.0 } else { 0.0 };
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, h, ids.len(), |ui, range| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            for id in &ids[range] {
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click_and_drag());
                let Some(r) = self.lib.recipe(*id) else { continue };
                let p = ui.painter();
                if resp.hovered() {
                    p.rect_filled(rect, 0.0, gray(245));
                }
                hline(ui, rect);
                if select_mode {
                    Self::select_mark(p, pos2(rect.left() + 18.0, rect.center().y), self.selected.contains(id));
                }
                let rect = Rect::from_min_max(pos2(rect.left() + lead, rect.top()), pos2(rect.right() - 36.0, rect.bottom()));
                if compact {
                    text_elided(p, pos2(rect.left() + 14.0, rect.center().y), Align2::LEFT_CENTER, &r.name, fmt(font(15.0), TEXT()), rect.width() - 120.0);
                    stars(p, pos2(rect.right() - 98.0, rect.center().y), r.rating, 13.0);
                } else {
                    let img = Rect::from_min_size(pos2(rect.left() + 10.0, rect.top() + 7.0), vec2(52.0, 52.0));
                    let tex = self.photos.get(ui.ctx(), &r.photo);
                    draw_picture(p, img, tex.as_ref(), r.photo_seed, true);
                    text_elided(p, pos2(img.right() + 12.0, rect.top() + 12.0), Align2::LEFT_TOP, &r.name, fmt(font(15.5), TEXT()), rect.width() - 100.0);
                    stars(p, pos2(img.right() + 12.0, rect.top() + 44.0), r.rating, 13.0);
                    let cats = r.categories.join(", ");
                    text_elided(p, pos2(img.right() + 100.0, rect.top() + 44.0), Align2::LEFT_CENTER, &cats, fmt_italic(font(13.0), MUTED()), rect.width() - 200.0);
                    if !r.review_flags.is_empty() {
                        draw_icon(p, Icon::Warning, pos2(rect.right() - 24.0, rect.center().y), WARN());
                    }
                }
                if !select_mode && Self::trash_button(ui, pos2(rect.right() + 18.0, rect.center().y), *id, resp.hovered(), in_trash) {
                    delete_one = Some(*id);
                }
                if resp.drag_started() && !select_mode {
                    resp.dnd_set_drag_payload(*id);
                }
                if resp.clicked() {
                    if select_mode {
                        toggle = Some(*id);
                    } else {
                        self.open_recipe = Some(*id);
                    }
                }
                self.recipe_context_menu(&resp, *id);
            }
        });
        self.apply_card_actions(ui, delete_one, toggle, in_trash);
    }

    // ---------------- recipe page ----------------

    fn detail_page(&mut self, ui: &mut egui::Ui, id: u64) {
        let r = self.lib.recipe(id).unwrap().clone();
        egui::TopBottomPanel::top("dtool").exact_height(48.0).frame(white()).show_inside(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.add_space(4.0);
                if tool_text_button(ui, Icon::Back, "Back", gray(110)).clicked() {
                    self.open_recipe = None;
                    self.scale = 1.0;
                    self.trial = None; // unsaved trial amounts are discarded
                    self.scale_text.clear();
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let more = tool_button(ui, Icon::More, false, "More");
                    dropdown(ui, &more, "morepop", |ui| {
                        ui.set_min_width(240.0);
                        if ui.button("Step-by-Step Cook Mode").clicked() {
                            self.cook = Some(StepMode::new(id, r.steps()));
                        }
                        if !r.video_url.is_empty() && ui.button("Play Video").clicked() {
                            if let Some(u) = cooking::video_play_url(&r.video_url, 0) {
                                cooking::open_external(&u);
                            }
                        }
                        if ui.button(if r.photo.is_empty() { "Add Photo…" } else { "Change Photo…" }).clicked() {
                            self.choose_photo(id);
                        }
                        if !r.photo.is_empty() && ui.button("Remove Photo").clicked() {
                            self.lib.recipe_mut(id).unwrap().photo.clear();
                            self.save_recipe_changes(id);
                        }
                        if ui.button("Review & Tidy Formatting").clicked() {
                            self.review = Some(Review::from_existing(&r));
                        }
                        if ui.button(if r.pinned { "Unpin from Sidebar" } else { "Pin to Sidebar" }).clicked() {
                            self.lib.recipe_mut(id).unwrap().pinned = !r.pinned;
                            self.save_recipe_changes(id);
                        }
                        ui.separator();
                        if ui.button("Recalculate Nutrition").clicked() {
                            let n = nutrition::calculate(&r).total;
                            let rr = self.lib.recipe_mut(id).unwrap();
                            rr.nutrition = Some(n);
                            rr.nutrition_edited = false;
                            self.save_recipe_changes(id);
                        }
                        if ui.button(format!("Send to {}", self.lib.settings.tracker_service)).clicked() {
                            self.send_to_tracker(id, ui.ctx());
                        }
                        ui.separator();
                        if ui.button("Move to Trash").clicked() {
                            self.lib.recipe_mut(id).unwrap().in_trash = true;
                            self.save_recipe_changes(id);
                            self.open_recipe = None;
                        }
                    });
                    if tool_text_button(ui, Icon::Pencil, "Edit", gray(110)).clicked() {
                        self.editing = Some(r.clone());
                    }
                    let fav_icon = if r.favorite { Icon::Heart } else { Icon::HeartOutline };
                    if tool_text_button(ui, fav_icon, "Favorites", if r.favorite { RED() } else { gray(110) }).clicked() {
                        self.lib.recipe_mut(id).unwrap().favorite = !r.favorite;
                        self.save_recipe_changes(id);
                    }
                    if tool_text_button(ui, Icon::CalendarAdd, "Add Meal", gray(110)).clicked() {
                        self.meal_add = Some((self.today, MealType::Dinner, id));
                    }
                    if tool_text_button(ui, Icon::Basket, "Grocery List", gray(110)).clicked() {
                        self.add_to_list = Some((id, 0, true, 1));
                    }
                });
            });
        });
        egui::CentralPanel::default().frame(white()).show_inside(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::default().inner_margin(egui::Margin { left: 20, right: 24, top: 10, bottom: 30 }).show(ui, |ui| {
                    self.detail_body(ui, &r);
                });
            });
        });
    }

    fn detail_body(&mut self, ui: &mut egui::Ui, r: &Recipe) {
        let id = r.id;
        let head_col = recipe_label(&self.lib.label_colors, &r.categories).1;
        // on the dark theme lift the label colour so headings keep their contrast
        let head_col = if dark() { lighten(head_col, 0.45) } else { head_col };
        ui.data_mut(|d| d.insert_temp(egui::Id::new("label-col"), head_col));
        let full_w = ui.available_width();
        // header
        ui.horizontal_top(|ui| {
            let (img, iresp) = ui.allocate_exact_size(vec2(142.0, 142.0), Sense::click());
            let tex = self.photos.get(ui.ctx(), &r.photo);
            draw_picture(ui.painter(), img, tex.as_ref(), r.photo_seed, true);
            if iresp.hovered() {
                let band = Rect::from_min_max(pos2(img.left(), img.bottom() - 28.0), img.right_bottom());
                ui.painter().rect_filled(band, 0.0, Color32::from_black_alpha(150));
                ui.painter().text(band.center(), Align2::CENTER_CENTER, if r.photo.is_empty() { "Add photo" } else { "Change photo" }, font(13.5), Color32::WHITE);
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if iresp.on_hover_text("Click to choose a picture, or drag one onto this page").clicked() {
                self.choose_photo(id);
            }
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                let (lname, lcol) = recipe_label(&self.lib.label_colors, &r.categories);
                ui.add(egui::Label::new(egui::RichText::new(&r.name).font(label(30.0))).wrap());
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if let Some(v) = stars_edit(ui, r.rating, 17.0) {
                        self.lib.recipe_mut(id).unwrap().rating = v;
                        self.save_recipe_changes(id);
                    }
                    ui.add_space(8.0);
                    label_chip(ui, &lname, lcol);
                });
                ui.add_space(4.0);
                let cats = r.categories.iter().map(|c| c.replace('/', " › ")).collect::<Vec<_>>().join(", ");
                // the chip already names a single plain category; list them only when there's more to say
                if !cats.is_empty() && cats != lname {
                    ui.label(egui::RichText::new(cats).color(MUTED()).size(13.5));
                }
                ui.add_space(10.0);
                if !r.source_url.is_empty() {
                    if link_button(ui, if r.source.is_empty() { &r.source_url } else { &r.source }, 13.5).clicked() {
                        cooking::open_external(&r.source_url);
                    }
                } else {
                    ui.label(egui::RichText::new(&r.source).size(13.5));
                }
                if r.merged_count > 0 {
                    ui.label(egui::RichText::new(format!("Imported {} more time(s); copies were merged here", r.merged_count)).size(12.0).color(MUTED()));
                }
            });
        });
        ui.add_space(14.0);
        if !r.review_flags.is_empty() {
            egui::Frame::default().fill(WARN_BG()).corner_radius(3.0).inner_margin(egui::Margin::symmetric(10, 7)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                    draw_icon(ui.painter(), Icon::Warning, ir.center(), WARN());
                    ui.label(egui::RichText::new({ let n = r.review_flags.len(); format!("{} {} from the import {} a quick look.", n, if n == 1 { "item" } else { "items" }, if n == 1 { "needs" } else { "need" }) }).size(14.0));
                    if link_button(ui, "Review now", 14.0).clicked() {
                        self.review = Some(Review::from_existing(r));
                    }
                    if link_button(ui, "Dismiss", 14.0).clicked() {
                        self.lib.recipe_mut(id).unwrap().review_flags.clear();
                        self.save_recipe_changes(id);
                    }
                });
            });
            ui.add_space(10.0);
        }
        // meta line
        let mut job = LayoutJob::default();
        let add = |job: &mut LayoutJob, label: &str, val: &str| {
            if val.trim().is_empty() {
                return;
            }
            job.append(label, 0.0, fmt(bold(14.0), TEXT()));
            job.append(val, 5.0, fmt(super::widgets::label(16.5), TEXT()));
            job.append("   ", 0.0, fmt(font(14.0), TEXT()));
        };
        add(&mut job, "Prep", &r.prep_time);
        add(&mut job, "Cook", &r.cook_time);
        add(&mut job, "Total", &r.total_time);
        add(&mut job, "Servings", &self.scaled_servings(r));
        add(&mut job, "Difficulty", &r.difficulty);
        job.wrap.max_width = full_w;
        ui.label(job);
        ui.add_space(14.0);

        let left_w = 300.0f32.min(full_w * 0.42);
        let right_w = full_w - left_w - 28.0;
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(left_w, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(left_w);
                self.ingredients_column(ui, r, left_w);
            });
            ui.add_space(28.0);
            ui.allocate_ui_with_layout(vec2(right_w, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(right_w);
                self.directions_column(ui, r, right_w);
            });
        });
    }

    fn scaled_servings(&self, r: &Recipe) -> String {
        if (self.scale - 1.0).abs() < 1e-3 || r.servings.is_empty() {
            return r.servings.clone();
        }
        let n = r.servings_count() * self.scale;
        let rest: String = r.servings.trim().trim_start_matches(|c: char| c.is_ascii_digit() || c == '.').to_string();
        format!("{}{}", format_qty(n as f64), rest)
    }

    fn red_header(ui: &mut egui::Ui, text: &str) {
        // headings take the colour of the recipe's label (set by detail_body)
        let col = ui.data(|d| d.get_temp::<Color32>(egui::Id::new("label-col"))).unwrap_or(ACCENT);
        section_head(ui, text, col);
    }

    fn ingredients_column(&mut self, ui: &mut egui::Ui, r: &Recipe, w: f32) {
        // trial amounts belong to one recipe only
        if self.trial.as_ref().map(|t| t.recipe_id != r.id).unwrap_or(false) {
            self.trial = None;
        }
        Self::red_header(ui, "Ingredients");
        if self.trial.is_none() {
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                draw_icon(ui.painter(), Icon::Sliders, ir.center(), LINK());
                let conv = if self.metric { ", metric" } else if self.us_units { ", US" } else { "" };
                let label = if (self.scale - 1.0).abs() < 1e-3 && conv.is_empty() { "Scale & Convert".to_string() } else { format!("Scale & Convert (×{}{})", format_qty(self.scale as f64), conv) };
                if link_button(ui, &label, 15.5).clicked() {
                    self.show_scale = true;
                }
            });
        }
        ui.horizontal(|ui| {
            let (ir, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
            draw_icon(ui.painter(), Icon::Pencil, ir.center(), LINK());
            let on = self.trial.is_some();
            if link_button(ui, if on { "Done trying amounts" } else { "Try different amounts" }, 15.5)
                .on_hover_text("Change an amount to see how the nutrition changes. The recipe stays the same unless you save.")
                .clicked()
            {
                if on {
                    self.trial = None;
                } else {
                    self.scale = 1.0;
                    self.metric = false;
                    self.us_units = false;
                    self.scale_text.clear();
                    self.trial = Some(Trial { recipe_id: r.id, amounts: Default::default() });
                }
            }
        });
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing.y = 9.0;
        if self.trial.is_some() {
            self.trial_ingredients(ui, r, w);
            ui.spacing_mut().item_spacing.y = 5.0;
            ui.add_space(22.0);
            Self::red_header(ui, "Nutrition");
            let trial_r = self.trial.as_ref().map(|t| t.apply(r));
            self.nutrition_panel(ui, r, trial_r.as_ref());
            return;
        }
        // (amount, rest of the line, is a section heading): amounts get their own right-aligned column
        let mut rows: Vec<(Option<String>, LayoutJob, bool)> = vec![];
        for line in r.ingredient_lines() {
            let (amount, rest, heading) = ingredients::display_row(line, self.scale as f64, self.metric, self.us_units);
            let mut job = LayoutJob::default();
            job.append(&rest, 0.0, fmt(if heading { bold(15.0) } else { font(15.0) }, TEXT()));
            rows.push((amount, job, heading));
        }
        let col_w = rows
            .iter()
            .filter_map(|(a, _, _)| a.clone())
            .map(|a| ui.fonts(|f| f.layout_no_wrap(a, label(16.5), TEXT()).size().x))
            .fold(0.0f32, f32::max)
            .min(90.0);
        for (amount, mut job, heading) in rows {
            if heading {
                ui.add_space(6.0);
                job.wrap.max_width = w;
                ui.label(job);
                continue;
            }
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if col_w > 0.0 {
                    let (cell, _) = ui.allocate_exact_size(vec2(col_w, 20.0), Sense::hover());
                    if let Some(a) = amount {
                        ui.painter().text(pos2(cell.right(), cell.top()), Align2::RIGHT_TOP, a, label(16.5), TEXT());
                    }
                }
                job.wrap.max_width = w - col_w - 10.0;
                ui.label(job);
            });
        }
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.add_space(22.0);
        Self::red_header(ui, "Nutrition");
        self.nutrition_panel(ui, r, None);
        if !r.notes.trim().is_empty() {
            ui.add_space(18.0);
            Self::red_header(ui, "Notes");
            ui.label(egui::RichText::new(&r.notes).size(14.5));
        }
    }

    /// Ingredient rows with − / amount / + controls; changed rows are highlighted with Save/Reset.
    fn trial_ingredients(&mut self, ui: &mut egui::Ui, r: &Recipe, w: f32) {
        let Some(mut trial) = self.trial.clone() else { return };
        let mut save: Option<Vec<usize>> = None;
        let mut reset_all = false;
        egui::Frame::default().fill(ACCENT_SOFT()).corner_radius(4.0).inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
            ui.set_width(w - 16.0);
            ui.label(egui::RichText::new("Trying amounts — the recipe isn't changed unless you save.").size(12.5).color(ACCENT_DARK));
            // calorie change right here, so it's visible without scrolling to Nutrition
            let servings = r.servings_count();
            let base = nutrition::calculate(r).total.calories;
            let tried = nutrition::calculate(&trial.apply(r)).total.calories;
            let saved = r.nutrition.as_ref().map(|n| n.calories).unwrap_or(base);
            let (before, after) = (saved / servings, (saved + tried - base).max(0.0) / servings);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Calories per serving:").size(13.5));
                ui.label(egui::RichText::new(format!("{:.0}", before)).size(13.5).color(MUTED()));
                ui.label(egui::RichText::new("→").size(13.5));
                ui.label(egui::RichText::new(format!("{:.0}", after)).size(14.5).strong());
                let d = after - before;
                if d.abs() >= 0.5 {
                    ui.label(egui::RichText::new(format!("({:+.0})", d)).size(13.5).color(if d > 0.0 { ORANGE } else { OK_GREEN }));
                }
            });
        });
        ui.spacing_mut().item_spacing.y = 6.0;
        for (idx, line) in r.ingredient_lines().iter().enumerate() {
            let p = parse_ingredient(line);
            if p.is_heading {
                ui.label(egui::RichText::new(format!("{}:", p.name)).strong().size(15.0));
                continue;
            }
            let Some(q0) = p.quantity else {
                ui.label(egui::RichText::new(*line).size(14.5).color(MUTED()));
                continue;
            };
            let mut cur = trial.amounts.get(&idx).copied().unwrap_or(q0);
            let changed = (cur - q0).abs() > 1e-9;
            let unit = p.unit.clone();
            let step = ingredients::adjust_step(unit.as_deref(), q0);
            let frame = if changed { egui::Frame::default().fill(WARN_BG()).corner_radius(3.0).inner_margin(egui::Margin::symmetric(4, 3)) } else { egui::Frame::default().inner_margin(egui::Margin::symmetric(4, 3)) };
            frame.show(ui, |ui| {
                ui.set_width(w - 8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    if ui.small_button("−").on_hover_text(format!("Less ({} less)", ingredients::format_amount(step, unit.as_deref()))).clicked() {
                        cur = (cur - step).max(0.0);
                    }
                    let u = unit.clone();
                    ui.add(
                        egui::DragValue::new(&mut cur)
                            .speed(step / 4.0)
                            .range(0.0..=100000.0)
                            .custom_formatter(move |v, _| ingredients::format_amount(v, u.as_deref()))
                            .custom_parser(|s| parse_ingredient(s).quantity),
                    );
                    if ui.small_button("+").on_hover_text(format!("More ({} more)", ingredients::format_amount(step, unit.as_deref()))).clicked() {
                        cur += step;
                    }
                    // the rest of the line after the amount
                    let shown = ingredients::replace_amount(line, cur);
                    let amount = ingredients::format_amount(cur, unit.as_deref());
                    let rest = shown.strip_prefix(&amount).unwrap_or(&shown).trim_start();
                    ui.add(egui::Label::new(egui::RichText::new(rest).size(14.5)).truncate());
                });
                if changed {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("was {}", p.qty_text())).size(12.0).color(MUTED()));
                        if link_button(ui, "Save to recipe", 12.5).on_hover_text("Keep this amount in the recipe").clicked() {
                            save = Some(vec![idx]);
                        }
                        if link_button(ui, "Reset", 12.5).clicked() {
                            cur = q0;
                        }
                    });
                }
            });
            if (cur - q0).abs() > 1e-9 {
                trial.amounts.insert(idx, cur);
            } else {
                trial.amounts.remove(&idx);
            }
        }
        let n_changed = trial.amounts.len();
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(n_changed > 0, egui::Button::new(egui::RichText::new(format!("Save all changes ({})", n_changed)).color(Color32::WHITE).size(14.0)).fill(ACCENT).min_size(vec2(0.0, 28.0)))
                .clicked()
            {
                save = Some(trial.amounts.keys().copied().collect());
            }
            if ui.add_enabled(n_changed > 0, egui::Button::new(egui::RichText::new("Reset all").size(14.0)).min_size(vec2(0.0, 28.0))).clicked() {
                reset_all = true;
            }
        });
        if reset_all {
            trial.amounts.clear();
        }
        self.trial = Some(trial);
        if let Some(idxs) = save {
            self.save_trial_amounts(r.id, &idxs);
            self.toast(if idxs.len() == 1 { "Saved the new amount to the recipe".to_string() } else { format!("Saved {} new amounts to the recipe", idxs.len()) }, ui.ctx());
        }
    }

    /// Write chosen trial amounts into the recipe; nutrition follows (hand-edited values shift by the change).
    pub fn save_trial_amounts(&mut self, id: u64, idxs: &[usize]) {
        let Some(trial) = self.trial.clone() else { return };
        let Some(old) = self.lib.recipe(id).cloned() else { return };
        let mut lines: Vec<String> = old.ingredient_lines().iter().map(|s| s.to_string()).collect();
        for i in idxs {
            if let (Some(q), Some(l)) = (trial.amounts.get(i), lines.get_mut(*i)) {
                *l = ingredients::replace_amount(l, *q);
            }
        }
        let mut new = old.clone();
        new.ingredients = lines.join("\n");
        let before = nutrition::calculate(&old).total;
        let after = nutrition::calculate(&new).total;
        new.nutrition = Some(if old.nutrition_edited {
            let mut n = old.nutrition.clone().unwrap_or(before.clone());
            n.add_scaled(&after, 1.0);
            n.add_scaled(&before, -1.0);
            clamp_nutrition(n)
        } else {
            after
        });
        if let Some(r) = self.lib.recipe_mut(id) {
            *r = new;
        }
        self.save_recipe_changes(id);
        if let Some(t) = &mut self.trial {
            for i in idxs {
                t.amounts.remove(i);
            }
        }
    }

    fn nutrition_panel(&mut self, ui: &mut egui::Ui, r: &Recipe, trial: Option<&Recipe>) {
        let id = r.id;
        let servings = r.servings_count();
        if let Some(mut edit) = self.nutrition_edit.clone() {
            let mut done: Option<bool> = None;
            ui.label(egui::RichText::new("Per serving — edit any value").size(13.0).color(MUTED()));
            egui::Grid::new("nedit").num_columns(2).spacing(vec2(10.0, 4.0)).show(ui, |ui| {
                for (label, v) in [
                    ("Calories", &mut edit.calories),
                    ("Protein (g)", &mut edit.protein_g),
                    ("Fat (g)", &mut edit.fat_g),
                    ("Carbs (g)", &mut edit.carbs_g),
                    ("Fiber (g)", &mut edit.fiber_g),
                    ("Sugar (g)", &mut edit.sugar_g),
                    ("Sodium (mg)", &mut edit.sodium_mg),
                ] {
                    ui.label(label);
                    ui.add(egui::DragValue::new(v).speed(1.0).range(0.0..=100000.0).max_decimals(1));
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                if primary_button(ui, "Save").clicked() {
                    done = Some(true);
                } else if secondary_button(ui, "Cancel").clicked() {
                    done = Some(false);
                }
            });
            match done {
                Some(true) => {
                    let n = edit.scaled(servings);
                    let rr = self.lib.recipe_mut(id).unwrap();
                    rr.nutrition = Some(n);
                    rr.nutrition_edited = true;
                    self.nutrition_edit = None;
                    self.save_recipe_changes(id);
                }
                Some(false) => self.nutrition_edit = None,
                None => self.nutrition_edit = Some(edit),
            }
            return;
        }
        let calc = nutrition::calculate(r);
        let total = r.nutrition.clone().unwrap_or_else(|| calc.total.clone());
        // Trying amounts: saved numbers shifted by the change the new amounts make.
        let (shown_total, delta) = match trial {
            Some(t) => {
                let tc = nutrition::calculate(t).total;
                let mut s = total.clone();
                s.add_scaled(&tc, 1.0);
                s.add_scaled(&calc.total, -1.0);
                let s = clamp_nutrition(s);
                let mut d = s.clone();
                d.add_scaled(&total, -1.0);
                (s, Some(d.scaled(1.0 / servings)))
            }
            None => (total.clone(), None),
        };
        let n = shown_total.scaled(1.0 / servings);
        let delta_text = |v: f32, decimals: usize| -> Option<(String, Color32)> {
            if v.abs() < if decimals == 0 { 0.5 } else { 0.05 } {
                return None;
            }
            let s = if decimals == 0 { format!("{:+.0}", v) } else { format!("{:+.1}", v) };
            Some((s, if v > 0.0 { ORANGE } else { OK_GREEN }))
        };
        egui::Frame::default()
            .stroke(Stroke::new(1.0, if delta.is_some() { ACCENT } else { DIVIDER() }))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("{:.0}", n.calories)).font(label(28.0)));
                ui.label(egui::RichText::new("calories per serving").size(13.5).color(MUTED()));
                if let Some((t, c)) = delta.as_ref().and_then(|d| delta_text(d.calories, 0)) {
                    ui.label(egui::RichText::new(t).size(15.0).strong().color(c));
                }
            });
            egui::Grid::new("ngrid").num_columns(3).spacing(vec2(18.0, 3.0)).show(ui, |ui| {
                let d = delta.clone().unwrap_or_default();
                for (label, v, dv, u) in [
                    ("Protein", n.protein_g, d.protein_g, "g"),
                    ("Fat", n.fat_g, d.fat_g, "g"),
                    ("Carbohydrates", n.carbs_g, d.carbs_g, "g"),
                    ("Fiber", n.fiber_g, d.fiber_g, "g"),
                    ("Sugar", n.sugar_g, d.sugar_g, "g"),
                    ("Sodium", n.sodium_mg, d.sodium_mg, "mg"),
                ] {
                    ui.label(egui::RichText::new(label).size(14.0));
                    ui.label(egui::RichText::new(format!("{:.1} {}", v, u)).size(14.0));
                    match delta_text(dv, if u == "mg" { 0 } else { 1 }) {
                        Some((t, c)) if delta.is_some() => ui.label(egui::RichText::new(t).size(13.0).color(c)),
                        _ => ui.label(""),
                    };
                    ui.end_row();
                }
            });
            ui.add_space(4.0);
            if delta.is_some() {
                ui.label(egui::RichText::new("With the amounts you're trying (changes compared with the saved recipe).").size(12.0).color(ACCENT_DARK));
                return;
            }
            let src = if r.nutrition_edited { "Edited by you".to_string() } else { format!("Estimated from {} of {} ingredients (USDA & Canadian Nutrient File)", calc.counted, calc.counted + calc.skipped) };
            ui.label(egui::RichText::new(format!("{} · {} serving(s)", src, format_qty(servings as f64))).size(12.0).color(MUTED()));
            let missing: Vec<&str> = calc.lines.iter().filter(|l| l.grams.is_none() && !l.note.starts_with("Small")).map(|l| l.line.as_str()).collect();
            if !missing.is_empty() && !r.nutrition_edited {
                ui.label(egui::RichText::new(format!("Not counted: {}", missing.join("; "))).size(12.0).color(WARN()));
            }
            // foods the databases don't have: say what stood in, and offer to add the real product
            let mut add_names: Vec<String> = calc.lines.iter().filter_map(|l| l.stand_in.clone()).collect();
            add_names.extend(calc.lines.iter().filter(|l| l.matched.is_none() && !l.note.starts_with("Small")).map(|l| crate::ingredients::parse_ingredient(&l.line).name));
            add_names.dedup();
            if !r.nutrition_edited && !add_names.is_empty() {
                let subs: Vec<String> = calc
                    .lines
                    .iter()
                    .filter_map(|l| Some(format!("{} (as {})", l.stand_in.clone()?, l.matched.clone()?.split(',').next().unwrap_or("").to_lowercase())))
                    .collect();
                if !subs.is_empty() {
                    ui.label(egui::RichText::new(format!("Closest match used: {}", subs.join("; "))).size(12.0).color(MUTED()));
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Add the real product:").size(12.0).color(MUTED()));
                    for n in &add_names {
                        if link_button(ui, n, 12.5).on_hover_text("From a product link, barcode or photo of the label").clicked() {
                            self.add_my_food(n);
                        }
                    }
                });
            }
            ui.horizontal(|ui| {
                if link_button(ui, "Edit", 13.5).clicked() {
                    self.nutrition_edit = Some(n.clone());
                }
                if link_button(ui, "My Foods", 13.5).on_hover_text("Add a product from its package label").clicked() {
                    self.my_foods_open = true;
                }
                if link_button(ui, "Recalculate", 13.5).clicked() {
                    let rr = self.lib.recipe_mut(id).unwrap();
                    rr.nutrition = Some(calc.total.clone());
                    rr.nutrition_edited = false;
                    self.save_recipe_changes(id);
                }
                if link_button(ui, &format!("Send to {}", self.lib.settings.tracker_service), 13.5).clicked() {
                    self.send_to_tracker(id, ui.ctx());
                }
            });
            if let Some(t) = r.sent_to_tracker {
                ui.label(egui::RichText::new(format!("Last sent {}", crate::storage::fmt_stamp(t))).size(11.5).color(MUTED()));
            }
        });
    }

    /// Ask for a picture file and attach it to a recipe (id 0 = the recipe being edited).
    pub fn choose_photo(&mut self, id: u64) {
        let picked = rfd::FileDialog::new()
            .set_title("Choose a photo for this recipe")
            .add_filter("Pictures", &["jpg", "jpeg", "png", "webp", "gif", "bmp"])
            .pick_file();
        if let Some(path) = picked {
            self.attach_photo(id, &path);
        }
    }

    /// Copy a picture into the library and attach it (id 0 = the recipe being edited).
    pub fn attach_photo(&mut self, id: u64, path: &std::path::Path) {
        if self.store.read_only {
            return;
        }
        let dir = crate::storage::photos_dir(&self.store.dir);
        let stem = if id == 0 {
            self.editing.as_ref().map(|d| d.name.clone()).unwrap_or_default()
        } else {
            self.lib.recipe(id).map(|r| r.name.clone()).unwrap_or_default()
        }
        .to_lowercase()
        .replace(' ', "-");
        match crate::storage::import_photo_file(path, &dir, &stem) {
            Ok(name) => {
                if id == 0 {
                    if let Some(d) = &mut self.editing {
                        d.photo = name;
                    }
                } else if let Some(r) = self.lib.recipe_mut(id) {
                    r.photo = name;
                    self.save_recipe_changes(id);
                }
                self.pending_toast = Some("Photo added".into());
            }
            Err(e) => self.pending_toast = Some(e),
        }
    }

    pub fn send_to_tracker(&mut self, id: u64, ctx: &egui::Context) {
        let service = self.lib.settings.tracker_service.clone();
        let folder = self.lib.settings.tracker_folder.clone();
        let Some(r) = self.lib.recipe_mut(id) else { return };
        if r.nutrition.is_none() {
            r.nutrition = Some(nutrition::calculate(r).total);
        }
        match crate::health::export(r, &service, &folder) {
            Ok(p) => {
                r.sent_to_tracker = Some(model::now_secs());
                self.touch();
                self.toast(format!("Ready for {}: {}", service, p.display()), ctx);
            }
            Err(e) => self.toast_err(e, ctx),
        }
    }

    fn directions_column(&mut self, ui: &mut egui::Ui, r: &Recipe, w: f32) {
        Self::red_header(ui, "Directions");
        ui.add_space(6.0);
        if !r.video_url.is_empty() {
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                draw_icon(ui.painter(), Icon::Play, ir.center(), LINK());
                if link_button(ui, "Watch the video", 15.0).clicked() {
                    if let Some(u) = cooking::video_play_url(&r.video_url, 0) {
                        cooking::open_external(&u);
                    }
                }
            });
            ui.add_space(6.0);
        }
        for step in r.steps() {
            if step.ends_with(':') && step.len() < 50 {
                ui.label(egui::RichText::new(&step).size(15.0).strong());
                continue;
            }
            let spans = find_times(&step);
            let mut job = LayoutJob::default();
            let mut pos = 0;
            for s in &spans {
                job.append(&step[pos..s.start], 0.0, fmt(font(15.0), TEXT()));
                job.append(&step[s.start..s.end], 0.0, fmt(font(15.0), LINK()));
                pos = s.end;
            }
            job.append(&step[pos..], 0.0, fmt(font(15.0), TEXT()));
            job.wrap.max_width = w;
            let galley = ui.fonts(|f| f.layout_job(job));
            let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::click());
            let mut over_link = None;
            if let Some(hp) = resp.hover_pos() {
                let cur = galley.cursor_from_pos(hp - rect.min);
                let ci = cur.ccursor.index;
                for s in &spans {
                    let a = step[..s.start].chars().count();
                    let b = step[..s.end].chars().count();
                    if ci >= a && ci < b {
                        over_link = Some(s.clone());
                    }
                }
            }
            ui.painter().galley(rect.min, galley, TEXT());
            if let Some(s) = &over_link {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                if resp.clicked() {
                    let short: String = r.name.chars().take(18).collect();
                    self.timers.push(Timer::new(&format!("{} · {}", short, s.label), s.seconds));
                    self.toast(format!("Timer started: {}", s.label), ui.ctx());
                }
            }
            ui.add_space(12.0);
        }
    }

    // ---------------- edit ----------------

    fn edit_page(&mut self, ui: &mut egui::Ui) {
        let mut save = false;
        let mut cancel = false;
        let mut tidy = false;
        let mut pick_photo = false;
        let cats = self.lib.categories.clone();
        let Some(d) = &mut self.editing else { return };
        egui::TopBottomPanel::top("etool").exact_height(48.0).frame(white()).show_inside(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(12.0);
                ui.label(egui::RichText::new(if d.id == 0 { "New Recipe" } else { "Edit Recipe" }).size(19.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(12.0);
                    if primary_button(ui, "  Save  ").clicked() {
                        save = true;
                    }
                    if secondary_button(ui, "Cancel").clicked() {
                        cancel = true;
                    }
                    if secondary_button(ui, "Tidy formatting").on_hover_text("Fix amounts, units, numbering and capitals in one pass").clicked() {
                        tidy = true;
                    }
                });
            });
        });
        egui::CentralPanel::default().frame(white()).show_inside(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::default().inner_margin(egui::Margin::symmetric(20, 12)).show(ui, |ui| {
                    let w = ui.available_width();
                    // Photo
                    ui.horizontal(|ui| {
                        let (img, iresp) = ui.allocate_exact_size(vec2(96.0, 96.0), Sense::click());
                        let tex = self.photos.get(ui.ctx(), &d.photo);
                        draw_picture(ui.painter(), img, tex.as_ref(), d.photo_seed.max(1), true);
                        if iresp.clicked() {
                            pick_photo = true;
                        }
                        ui.vertical(|ui| {
                            section_head(ui, "Photo", TEXT());
                            ui.label(egui::RichText::new("Choose a picture, or drag one onto this page.").color(MUTED()).size(13.0));
                            ui.horizontal(|ui| {
                                if secondary_button(ui, if d.photo.is_empty() { "Upload photo…" } else { "Change photo…" }).clicked() {
                                    pick_photo = true;
                                }
                                if !d.photo.is_empty() && secondary_button(ui, "Remove").clicked() {
                                    d.photo.clear();
                                }
                            });
                        });
                    });
                    ui.add_space(8.0);
                    egui::Grid::new("edit").num_columns(2).spacing(vec2(12.0, 8.0)).min_col_width(90.0).show(ui, |ui| {
                        let mut row = |ui: &mut egui::Ui, label: &str, v: &mut String| {
                            ui.label(label);
                            ui.add(egui::TextEdit::singleline(v).desired_width(w - 130.0));
                            ui.end_row();
                        };
                        row(ui, "Name", &mut d.name);
                        ui.label("Rating");
                        if let Some(v) = stars_edit(ui, d.rating, 17.0) {
                            d.rating = v;
                        }
                        ui.end_row();
                        row(ui, "Servings", &mut d.servings);
                        row(ui, "Prep time", &mut d.prep_time);
                        row(ui, "Cook time", &mut d.cook_time);
                        row(ui, "Total time", &mut d.total_time);
                        row(ui, "Difficulty", &mut d.difficulty);
                        row(ui, "Source", &mut d.source);
                        row(ui, "Source link", &mut d.source_url);
                        row(ui, "Video link", &mut d.video_url);
                        ui.label("Categories");
                        ui.horizontal_wrapped(|ui| {
                            for c in &cats {
                                let mut on = d.categories.contains(c);
                                if ui.checkbox(&mut on, c.replace('/', " › ")).changed() {
                                    if on {
                                        d.categories.push(c.clone());
                                    } else {
                                        d.categories.retain(|x| x != c);
                                    }
                                }
                            }
                        });
                        ui.end_row();
                    });
                    ui.add_space(8.0);
                    for (label, v, rows) in [
                        ("Description", &mut d.description, 2),
                        ("Ingredients (one per line)", &mut d.ingredients, 10),
                        ("Directions (one step per line)", &mut d.directions, 10),
                        ("Notes", &mut d.notes, 3),
                    ] {
                        section_head(ui, label, TEXT());
                        ui.add(egui::TextEdit::multiline(v).desired_width(w).desired_rows(rows).font(font(14.5)));
                        ui.add_space(6.0);
                    }
                });
            });
        });
        if pick_photo {
            self.choose_photo(0);
        }
        if tidy {
            let short = self.lib.settings.unit_style_short;
            if let Some(d) = &mut self.editing {
                let ch = crate::importer::tidy_recipe(d, short);
                let msg = ch.join("; ");
                self.toast(msg, ui.ctx());
            }
        }
        if cancel {
            self.editing = None;
        }
        if save {
            let mut d = self.editing.take().unwrap();
            if d.name.trim().is_empty() {
                d.name = "Untitled Recipe".into();
            }
            if !d.nutrition_edited {
                d.nutrition = Some(nutrition::calculate(&d).total);
            }
            d.review_flags = crate::importer::review_summary(&d).into_iter().filter(|_| !d.review_flags.is_empty()).collect();
            if d.id == 0 {
                let id = self.lib.add_recipe(d);
                self.open_recipe = Some(id);
                self.save_recipe_changes(id);
            } else {
                let id = d.id;
                if let Some(r) = self.lib.recipe_mut(id) {
                    *r = d;
                }
                self.save_recipe_changes(id);
                self.open_recipe = Some(id);
            }
        }
    }

    // ---------------- step-by-step ----------------

    pub fn cook_mode(&mut self, ui: &mut egui::Ui) {
        let Some(cm) = &mut self.cook else { return };
        let r = self.lib.recipe(cm.recipe_id).cloned().unwrap_or_default();
        let mut exit = false;
        let mut start_timer: Option<(String, u32)> = None;
        ui.input(|i| {
            if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::Space) {
                cm.next();
            }
            if i.key_pressed(egui::Key::ArrowLeft) {
                cm.prev();
            }
            if i.key_pressed(egui::Key::Escape) {
                exit = true;
            }
        });
        egui::TopBottomPanel::top("cooktool").exact_height(48.0).frame(white()).show_inside(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(4.0);
                if tool_text_button(ui, Icon::Back, "Exit step-by-step", gray(110)).clicked() {
                    exit = true;
                }
                ui.add_space(12.0);
                ui.label(egui::RichText::new(&r.name).size(16.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(12.0);
                    ui.checkbox(&mut cm.show_ingredients, "Show ingredients");
                    if !r.video_url.is_empty() {
                        if tool_text_button(ui, Icon::Play, "Video", LINK()).clicked() {
                            let at = (cm.index as f32 / cm.steps.len().max(1) as f32 * 0.0) as u32;
                            if let Some(u) = cooking::video_play_url(&r.video_url, at) {
                                cooking::open_external(&u);
                            }
                        }
                    }
                });
            });
        });
        if cm.show_ingredients {
            egui::SidePanel::right("cooking").exact_width(260.0).frame(egui::Frame::default().fill(gray(250)).inner_margin(egui::Margin::same(14))).show_inside(ui, |ui| {
                section_head(ui, "Ingredients", TEXT());
                for l in r.ingredient_lines() {
                    ui.label(egui::RichText::new(l).size(14.5));
                }
            });
        }
        egui::CentralPanel::default().frame(white()).show_inside(ui, |ui| {
            let rect = ui.max_rect();
            ui.add_space(18.0);
            let n = cm.steps.len();
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(if n == 0 { "This recipe has no steps yet".into() } else { format!("STEP {} OF {}", cm.index + 1, n) }).font(label(17.0)).color(MUTED()));
                // one segment per step: done and current in teal, the rest on a tin track
                let (bar, _) = ui.allocate_exact_size(vec2(rect.width() * 0.6, 6.0), Sense::hover());
                let segs = n.max(1);
                let gap = 4.0;
                let sw = (bar.width() - gap * (segs as f32 - 1.0)) / segs as f32;
                for i in 0..segs {
                    let sr = Rect::from_min_size(pos2(bar.left() + i as f32 * (sw + gap), bar.top()), vec2(sw, bar.height()));
                    ui.painter().rect_filled(sr, 3.0, if i <= cm.index && n > 0 { ACCENT } else { SIDEBAR_SEL() });
                }
                ui.add_space(30.0);
                ui.allocate_ui(vec2((rect.width() - 80.0).min(760.0), 300.0), |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(cm.current()).size(27.0)).wrap());
                });
                ui.add_space(20.0);
                for t in cm.timers_in_step() {
                    if primary_button(ui, &format!("  Start {} timer  ", t.label)).clicked() {
                        start_timer = Some((t.label.clone(), t.seconds));
                    }
                }
            });
            let by = rect.bottom() - 70.0;
            let prev = Rect::from_min_size(pos2(rect.left() + 30.0, by), vec2(150.0, 46.0));
            let next = Rect::from_min_size(pos2(rect.right() - 180.0, by), vec2(150.0, 46.0));
            if ui.put(prev, egui::Button::new(egui::RichText::new("Previous").size(17.0))).clicked() {
                cm.prev();
            }
            if ui.put(next, egui::Button::new(egui::RichText::new(if cm.index + 1 >= n { "Finish" } else { "Next" }).size(17.0).color(Color32::WHITE)).fill(ACCENT)).clicked() {
                if cm.index + 1 >= n {
                    exit = true;
                } else {
                    cm.next();
                }
            }
        });
        if let Some((label, secs)) = start_timer {
            self.timers.push(Timer::new(&label, secs));
        }
        if exit {
            self.cook = None;
        }
    }

    // ---------------- dialogs ----------------

    pub fn recipe_dialogs(&mut self, ctx: &egui::Context) {
        if let Some(ids) = self.confirm_delete.clone() {
            let mut open = true;
            let mut go = false;
            let names: Vec<String> = ids.iter().filter_map(|i| self.lib.recipe(*i)).map(|r| r.name.clone()).take(3).collect();
            egui::Window::new("Delete Forever?").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).open(&mut open).show(ctx, |ui| {
                let what = if ids.len() == 1 { format!("“{}”", names.first().cloned().unwrap_or_default()) } else { format!("{} recipes", ids.len()) };
                ui.label(egui::RichText::new(format!("Delete {} for good?", what)).size(15.5));
                ui.label(egui::RichText::new("They'll be removed from every synced device. If you change your mind, File › Version History can still roll back.").color(MUTED()).size(13.0));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(egui::RichText::new("Delete Forever").color(Color32::WHITE).size(14.5)).fill(RED()).min_size(vec2(0.0, 30.0))).clicked() {
                        go = true;
                    }
                    if secondary_button(ui, "Cancel").clicked() {
                        self.confirm_delete = None;
                    }
                });
            });
            if go {
                self.delete_forever(&ids);
                self.confirm_delete = None;
                self.toast(format!("Deleted {} recipe(s)", ids.len()), ctx);
            } else if !open {
                self.confirm_delete = None;
            }
        }
        if self.show_scale {
            let mut open = true;
            egui::Window::new("Scale & Convert").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).open(&mut open).show(ctx, |ui| {
                // Scale: a typed fraction or a preset; unreadable text means 1 (original 0x06000db3).
                ui.label(egui::RichText::new("Scale").strong());
                ui.horizontal(|ui| {
                    let r = ui.add(egui::TextEdit::singleline(&mut self.scale_text).desired_width(70.0).hint_text("1"));
                    if r.changed() {
                        self.scale = ingredients::parse_scale(&self.scale_text) as f32;
                    }
                    ui.label(egui::RichText::new(format!("= ×{}", format_qty(self.scale as f64))).color(MUTED()));
                });
                ui.horizontal_wrapped(|ui| {
                    for (v, l) in SCALE_PRESETS {
                        if ui.selectable_label((self.scale as f64 - v).abs() < 1e-3, *l).clicked() {
                            self.scale = *v as f32;
                            self.scale_text = format_qty(*v);
                        }
                    }
                });
                ui.add_space(8.0);
                // Convert: none / US / metric (original 0x06000db4: indices 0, 1, 2).
                ui.label(egui::RichText::new("Convert").strong());
                let mut choice = if self.metric { 2 } else if self.us_units { 1 } else { 0 };
                ui.radio_value(&mut choice, 0, "Keep the recipe's units");
                ui.radio_value(&mut choice, 1, "US (cups, spoons, ounces, pounds)");
                ui.radio_value(&mut choice, 2, "Metric (ml, liters, grams)");
                self.us_units = choice == 1;
                self.metric = choice == 2;
            });
            if !open {
                self.show_scale = false;
            }
        }
        if let Some(name) = &mut self.new_category {
            let mut open = true;
            let mut add = false;
            egui::Window::new("New Category").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).open(&mut open).show(ctx, |ui| {
                ui.label("Name (use Parent/Child for a sub-category)");
                let r = ui.text_edit_singleline(name);
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    add = true;
                }
                if primary_button(ui, "Add").clicked() {
                    add = true;
                }
            });
            if add {
                let n = name.trim().to_string();
                if !n.is_empty() && !self.lib.categories.contains(&n) {
                    self.lib.categories.push(n);
                    self.touch();
                }
                self.new_category = None;
            } else if !open {
                self.new_category = None;
            }
        }
        if let Some((day, kind, rid)) = &mut self.meal_add {
            let mut open = true;
            let mut add = false;
            let name = self.lib.recipe(*rid).map(|r| r.name.clone()).unwrap_or_default();
            egui::Window::new("Add to Meal Plan").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).open(&mut open).show(ctx, |ui| {
                ui.label(egui::RichText::new(&name).strong());
                ui.horizontal(|ui| {
                    if icon_button(ui, Icon::ChevronLeft, "Previous day").clicked() {
                        *day -= 1;
                    }
                    let wd = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][model::weekday(*day) as usize];
                    ui.label(format!("{} {}", wd, model::fmt_date(*day)));
                    if icon_button(ui, Icon::ChevronRight, "Next day").clicked() {
                        *day += 1;
                    }
                });
                ui.horizontal(|ui| {
                    for k in MealType::ALL {
                        ui.radio_value(kind, k, k.label());
                    }
                });
                if primary_button(ui, "Add Meal").clicked() {
                    add = true;
                }
            });
            if add {
                let (d, k, rid) = (*day, *kind, *rid);
                let id = self.lib.new_id();
                self.lib.meals.push(model::Meal { id, day: d, kind: k, recipe_id: Some(rid), name, modified: model::now_secs() });
                self.touch();
                self.meal_add = None;
                self.toast("Added to the meal plan", ctx);
            } else if !open {
                self.meal_add = None;
            }
        }
        if let Some((rid, list_i, skip, times)) = &mut self.add_to_list {
            let mut open = true;
            let mut add = false;
            let lists: Vec<String> = self.lib.grocery_lists.iter().map(|l| l.name.clone()).collect();
            let preview = self.lib.recipe(*rid).map(|r| crate::groceries::build_times(&self.lib, &[(r, *times)], *skip, self.today));
            egui::Window::new("Add to Grocery List").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).open(&mut open).show(ctx, |ui| {
                egui::ComboBox::from_label("List").selected_text(lists.get(*list_i).cloned().unwrap_or_default()).show_ui(ui, |ui| {
                    for (i, l) in lists.iter().enumerate() {
                        ui.selectable_value(list_i, i, l);
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Times I'll cook it");
                    if ui.small_button("−").clicked() && *times > 1 {
                        *times -= 1;
                    }
                    ui.add(egui::DragValue::new(times).range(1..=50).speed(0.1).suffix("×"));
                    if ui.small_button("+").clicked() && *times < 50 {
                        *times += 1;
                    }
                });
                if *times > 1 {
                    ui.label(egui::RichText::new(format!("Every amount will be multiplied by {}.", times)).color(MUTED()).size(12.5));
                }
                ui.checkbox(skip, "Leave out what's already in my pantry");
                if let Some(p) = &preview {
                    ui.label(format!("{} item(s) will be added, grouped by store section.", p.items.len()));
                    if !p.in_pantry.is_empty() {
                        ui.label(egui::RichText::new(format!("Already in pantry: {}", p.in_pantry.join(", "))).color(MUTED()).size(12.5));
                    }
                }
                if primary_button(ui, "Add Items").clicked() {
                    add = true;
                }
            });
            if add {
                if let Some(p) = preview {
                    let li = *list_i;
                    let n = p.items.len();
                    for mut it in p.items {
                        it.id = self.lib.new_id();
                        if let Some(l) = self.lib.grocery_lists.get_mut(li) {
                            l.items.push(it);
                            l.modified = model::now_secs();
                        }
                    }
                    self.touch();
                    self.toast(format!("Added {} item(s) to {}", n, lists.get(li).cloned().unwrap_or_default()), ctx);
                }
                self.add_to_list = None;
            } else if !open {
                self.add_to_list = None;
            }
        }
    }
}
