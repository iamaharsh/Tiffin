use super::recipes::white;
use super::widgets::*;
use super::photos::draw_picture;
use super::{App, CatSel, MealView, Section};
use crate::model::{self, civil_from_days, days_from_civil, weekday, Meal, MealType, Menu, MenuEntry, MONTHS};
use eframe::egui::{self, pos2, vec2, Align, Align2, Color32, Layout, Rect, Sense, Stroke};

pub fn meal_color(k: MealType) -> Color32 {
    match k {
        // meal types are named, not coloured: colour belongs to the recipe's label
        MealType::Breakfast | MealType::Lunch | MealType::Dinner | MealType::Snack => MUTED(),
    }
}

const WD: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

impl App {
    pub(super) fn meal_tab(ui: &mut egui::Ui, label: &str, selected: bool) -> bool {
        let g = ui.fonts(|f| f.layout_no_wrap(label.to_string(), label_font_nav(), TEXT()));
        let w = g.size().x + 24.0;
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
        let p = ui.painter();
        let chip = rect.shrink2(vec2(0.0, 4.0));
        if selected {
            p.rect_filled(chip, 4.0, ACCENT);
        } else if resp.hovered() {
            p.rect_filled(chip, 4.0, gray(238));
        }
        p.text(rect.center(), Align2::CENTER_CENTER, label, label_font_nav(), if selected { Color32::WHITE } else { TEXT() });
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label));
        resp.clicked()
    }

    fn add_meal(&mut self, day: i32, kind: Option<MealType>, rid: u64) {
        let Some(r) = self.lib.recipe(rid) else { return };
        let name = r.name.clone();
        let kind = kind.unwrap_or_else(|| {
            MealType::ALL.iter().copied().find(|k| !self.lib.meals.iter().any(|m| m.day == day && m.kind == *k)).unwrap_or(MealType::Snack)
        });
        let id = self.lib.new_id();
        self.lib.meals.push(Meal { id, day, kind, recipe_id: Some(rid), name, modified: model::now_secs() });
        self.touch();
    }

    pub fn meals_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::TopBottomPanel::top("mtool").exact_height(48.0).frame(white()).show_inside(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.add_space(4.0);
                for (v, l) in [(MealView::Day, "Day"), (MealView::Week, "Week"), (MealView::Month, "Month")] {
                    if Self::meal_tab(ui, l, self.meal_view == v) {
                        self.meal_view = v;
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.add_space(4.0);
                    let more = tool_button(ui, Icon::More, false, "More");
                    dropdown(ui, &more, "mmore", |ui| {
                        let (from, to) = self.visible_range();
                        if ui.button("Make a grocery list for what's shown").clicked() {
                            self.section = Section::Groceries;
                            self.grocery_from_plan = Some((from.max(self.today.min(from)), to, true));
                        }
                        if ui.button("Apply a menu…").clicked() {
                            self.section = Section::Menus;
                        }
                        if ui.button("Go to today").clicked() {
                            self.meal_anchor = self.today;
                        }
                        ui.separator();
                        if ui.button("Clear meals shown").clicked() {
                            let _ = self.store.snapshot(&self.lib, "before clearing meals");
                            self.lib.meals.retain(|m| m.day < from || m.day > to);
                            self.touch();
                        }
                    });
                    let add = tool_button(ui, Icon::Plus, false, "Add the selected recipe to a day");
                    if add.clicked() {
                        match self.meal_pick {
                            Some(rid) => self.meal_add = Some((self.meal_anchor, MealType::Dinner, rid)),
                            None => self.toast("Pick a recipe on the right, then click a day (or drag it onto one)", &ctx),
                        }
                    }
                });
            });
        });
        egui::SidePanel::right("mrecipes").exact_width(super::groceries::side_width(ui)).resizable(false).frame(white()).show_inside(ui, |ui| self.meal_recipe_panel(ui));
        egui::CentralPanel::default().frame(white()).show_inside(ui, |ui| match self.meal_view {
            MealView::Month => self.month_view(ui),
            MealView::Week => self.week_view(ui),
            MealView::Day => self.day_view(ui),
        });
    }

    fn visible_range(&self) -> (i32, i32) {
        match self.meal_view {
            MealView::Day => (self.meal_anchor, self.meal_anchor),
            MealView::Week => {
                let s = self.meal_anchor - weekday(self.meal_anchor) as i32;
                (s, s + 6)
            }
            MealView::Month => {
                let (y, m, _) = civil_from_days(self.meal_anchor);
                let f = days_from_civil(y, m, 1);
                (f, f + model::days_in_month(y, m) as i32 - 1)
            }
        }
    }

    fn meal_recipe_panel(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let (hrect, hresp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
        let label = match &self.meal_cat {
            CatSel::Category(c) => c.clone(),
            CatSel::Favorites => "Favorites".into(),
            _ => "All Recipes".into(),
        };
        ui.painter().text(hrect.center() + vec2(0.0, 1.0), Align2::CENTER_CENTER, &label, font(16.0), TEXT());
        draw_icon(ui.painter(), Icon::ChevronDown, pos2(hrect.right() - 14.0, hrect.center().y), TEXT());
        let cats = self.lib.categories.clone();
        dropdown(ui, &hresp, "mcat", |ui| {
            if ui.button("All Recipes").clicked() {
                self.meal_cat = CatSel::All;
            }
            if ui.button("Favorites").clicked() {
                self.meal_cat = CatSel::Favorites;
            }
            for c in &cats {
                if ui.button(c.replace('/', " › ")).clicked() {
                    self.meal_cat = CatSel::Category(c.clone());
                }
            }
        });
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.meal_search)
                    .hint_text(egui::RichText::new("Search").italics().color(MUTED()))
                    .font(font(15.0))
                    .desired_width(226.0)
                    .min_size(vec2(240.0, 32.0))
                    .margin(egui::Margin::symmetric(5, 6)),
            );
        });
        ui.add_space(4.0);
        let ids = self.filtered_recipes(&self.meal_cat.clone(), &self.meal_search.clone());
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, 39.0, ids.len(), |ui, range| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            for id in &ids[range] {
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 39.0), Sense::click_and_drag());
                let Some(r) = self.lib.recipe(*id) else { continue };
                let p = ui.painter();
                if self.meal_pick == Some(*id) {
                    p.rect_filled(rect, 0.0, ACCENT_SOFT());
                } else if resp.hovered() {
                    p.rect_filled(rect, 0.0, gray(244));
                }
                hline(ui, rect);
                let img = Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 5.0), vec2(28.0, 28.0));
                let tex = self.photos.get(ui.ctx(), &r.photo);
                draw_picture(p, img, tex.as_ref(), r.photo_seed, false);
                text_elided(p, pos2(rect.left() + 40.0, rect.center().y), Align2::LEFT_CENTER, &r.name, fmt(font(15.5), TEXT()), rect.width() - 46.0);
                if resp.drag_started() {
                    resp.dnd_set_drag_payload(*id);
                }
                if resp.clicked() {
                    self.meal_pick = if self.meal_pick == Some(*id) { None } else { Some(*id) };
                }
                if resp.double_clicked() {
                    self.section = Section::Recipes;
                    self.open_recipe = Some(*id);
                }
            }
        });
    }

    /// Draw a day's meals in a cell; handles clicks, drops and context menus.
    fn day_cell(&mut self, ui: &mut egui::Ui, rect: Rect, day: i32, in_month: bool, show_number: bool) {
        let resp = ui.interact(rect, ui.id().with(("day", day)), Sense::click());
        let p = ui.painter().clone();
        let hovering_drop = resp.dnd_hover_payload::<u64>().is_some();
        if hovering_drop {
            p.rect_filled(rect, 0.0, ACCENT_SOFT());
        }
        p.rect_stroke(rect, 0.0, Stroke::new(1.0, gray(225)), egui::StrokeKind::Inside);
        let (_, _, d) = civil_from_days(day);
        if show_number {
            if day == self.today {
                let tr = Rect::from_min_size(pos2(rect.left() + 3.0, rect.top() + 2.0), vec2(22.0, 17.0));
                p.rect_filled(tr, 3.0, ACCENT);
                p.text(tr.center(), Align2::CENTER_CENTER, d.to_string(), label(15.0), Color32::WHITE);
            } else {
                let col = if in_month { gray(110) } else { gray(175) };
                p.text(pos2(rect.left() + 5.0, rect.top() + 2.0), Align2::LEFT_TOP, d.to_string(), label(15.0), col);
            }
        }
        let mut meals: Vec<Meal> = self.lib.meals.iter().filter(|m| m.day == day).cloned().collect();
        meals.sort_by_key(|m| m.kind as u8);
        let mut y = rect.top() + if show_number { 20.0 } else { 6.0 };
        let mut remove = None;
        for m in &meals {
            if y + 15.0 > rect.bottom() {
                break;
            }
            let r = Rect::from_min_size(pos2(rect.left() + 2.0, y), vec2(rect.width() - 4.0, 16.0));
            let mresp = ui.interact(r, ui.id().with(("meal", m.id)), Sense::click());
            let lcol = m.recipe_id.and_then(|id| self.lib.recipe(id)).map(|r| recipe_label(&self.lib.label_colors, &r.categories).1).unwrap_or(UNLABELLED);
            p.rect_filled(Rect::from_min_size(pos2(r.left() + 1.0, r.top() + 2.0), vec2(3.0, r.height() - 4.0)), 1.0, lcol);
            text_elided(&p, pos2(r.left() + 7.0, r.center().y), Align2::LEFT_CENTER, &m.name, fmt(font(12.5), TEXT()), r.width() - 8.0);
            if mresp.hovered() {
                p.rect_stroke(r, 2.0, Stroke::new(1.0, lcol), egui::StrokeKind::Inside);
            }
            if mresp.clicked() {
                if let Some(rid) = m.recipe_id {
                    self.section = Section::Recipes;
                    self.open_recipe = Some(rid);
                }
            }
            let mid = m.id;
            mresp.on_hover_text(format!("{} · {}", m.kind.label(), m.name)).context_menu(|ui| {
                for k in MealType::ALL {
                    if ui.button(format!("Make it {}", k.label())).clicked() {
                        if let Some(x) = self.lib.meals.iter_mut().find(|x| x.id == mid) {
                            x.kind = k;
                            x.modified = model::now_secs();
                        }
                        self.dirty = true;
                        ui.close_menu();
                    }
                }
                if ui.button("Remove").clicked() {
                    remove = Some(mid);
                    ui.close_menu();
                }
            });
            y += 16.0;
        }
        if let Some(mid) = remove {
            self.lib.meals.retain(|m| m.id != mid);
            self.touch();
        }
        if let Some(rid) = resp.dnd_release_payload::<u64>() {
            self.add_meal(day, None, *rid);
        } else if resp.clicked() {
            if let Some(rid) = self.meal_pick {
                self.add_meal(day, None, rid);
            } else {
                self.meal_anchor = day;
            }
        }
    }

    fn period_header(&mut self, ui: &mut egui::Ui, title: &str, step: i32) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, title, font(13.5), TEXT());
        let lr = Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(24.0, 24.0));
        let rr = Rect::from_center_size(pos2(rect.right() - 14.0, rect.center().y), vec2(24.0, 24.0));
        let l = ui.interact(lr, ui.id().with("prev"), Sense::click());
        let r = ui.interact(rr, ui.id().with("next"), Sense::click());
        draw_icon(ui.painter(), Icon::ChevronLeft, lr.center(), gray(if l.hovered() { 60 } else { 140 }));
        draw_icon(ui.painter(), Icon::ChevronLeft, rr.center(), Color32::TRANSPARENT);
        ui.painter().add(egui::Shape::line(
            vec![pos2(rr.center().x - 3.0, rr.center().y - 7.0), pos2(rr.center().x + 3.0, rr.center().y), pos2(rr.center().x - 3.0, rr.center().y + 7.0)],
            Stroke::new(1.8, gray(if r.hovered() { 60 } else { 140 })),
        ));
        if l.clicked() {
            self.shift_period(-step);
        }
        if r.clicked() {
            self.shift_period(step);
        }
    }

    fn shift_period(&mut self, dir: i32) {
        match self.meal_view {
            MealView::Month => {
                let (y, m, _) = civil_from_days(self.meal_anchor);
                let (ny, nm) = if dir > 0 { if m == 12 { (y + 1, 1) } else { (y, m + 1) } } else if m == 1 { (y - 1, 12) } else { (y, m - 1) };
                self.meal_anchor = days_from_civil(ny, nm, 1);
            }
            MealView::Week => self.meal_anchor += 7 * dir.signum(),
            MealView::Day => self.meal_anchor += dir.signum(),
        }
    }

    fn month_view(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let (y, m, _) = civil_from_days(self.meal_anchor);
        self.period_header(ui, &format!("{} {}", MONTHS[m as usize - 1], y), 1);
        let first = days_from_civil(y, m, 1);
        let start = first - weekday(first) as i32;
        let area = ui.available_rect_before_wrap();
        let cw = area.width() / 7.0;
        let (hdr, _) = ui.allocate_exact_size(vec2(area.width(), 16.0), Sense::hover());
        for (i, w) in WD.iter().enumerate() {
            ui.painter().text(pos2(hdr.left() + cw * (i as f32 + 0.5), hdr.center().y), Align2::CENTER_CENTER, *w, font(12.5), TEXT());
        }
        let grid = ui.available_rect_before_wrap();
        let ch = (grid.height() / 6.0).max(60.0);
        ui.allocate_rect(Rect::from_min_size(grid.min, vec2(grid.width(), ch * 6.0)), Sense::hover());
        for wk in 0..6 {
            for d in 0..7 {
                let day = start + wk * 7 + d;
                let rect = Rect::from_min_size(pos2(grid.left() + d as f32 * cw, grid.top() + wk as f32 * ch), vec2(cw, ch));
                let (_, dm, _) = civil_from_days(day);
                self.day_cell(ui, rect, day, dm == m, true);
            }
        }
    }

    fn week_view(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let start = self.meal_anchor - weekday(self.meal_anchor) as i32;
        let title = format!("{} – {}", model::fmt_date(start), model::fmt_date(start + 6));
        self.period_header(ui, &title, 1);
        let area = ui.available_rect_before_wrap();
        let cw = area.width() / 7.0;
        let (hdr, _) = ui.allocate_exact_size(vec2(area.width(), 34.0), Sense::hover());
        for i in 0..7 {
            let day = start + i;
            let (_, mm, dd) = civil_from_days(day);
            let col = if day == self.today { ACCENT } else { TEXT() };
            ui.painter().text(pos2(hdr.left() + cw * (i as f32 + 0.5), hdr.center().y), Align2::CENTER_CENTER, format!("{} {}/{}", WD[i as usize], mm, dd), font(13.5), col);
        }
        let grid = ui.available_rect_before_wrap();
        ui.allocate_rect(grid, Sense::hover());
        for i in 0..7 {
            let rect = Rect::from_min_size(pos2(grid.left() + i as f32 * cw, grid.top()), vec2(cw, grid.height()));
            self.day_cell(ui, rect, start + i, true, false);
        }
    }

    fn day_view(&mut self, ui: &mut egui::Ui) {
        let day = self.meal_anchor;
        let (y, m, d) = civil_from_days(day);
        self.period_header(ui, &format!("{}, {} {}, {}", WD[weekday(day) as usize], MONTHS[m as usize - 1], d, y), 1);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for k in MealType::ALL {
                band(ui, k.label());
                let meals: Vec<Meal> = self.lib.meals.iter().filter(|x| x.day == day && x.kind == k).cloned().collect();
                for meal in &meals {
                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
                    let p = ui.painter();
                    hline(ui, rect);
                    let img = Rect::from_min_size(pos2(rect.left() + 10.0, rect.top() + 6.0), vec2(42.0, 42.0));
                    if let Some(r) = meal.recipe_id.and_then(|id| self.lib.recipe(id)) {
                        let tex = self.photos.get(ui.ctx(), &r.photo);
                        draw_picture(p, img, tex.as_ref(), r.photo_seed, false);
                    }
                    let lcol = meal.recipe_id.and_then(|id| self.lib.recipe(id)).map(|r| recipe_label(&self.lib.label_colors, &r.categories).1).unwrap_or(UNLABELLED);
                    swatch(p, pos2(img.right() + 16.0, rect.center().y), 10.0, lcol);
                    p.text(pos2(img.right() + 28.0, rect.center().y), Align2::LEFT_CENTER, &meal.name, font(15.5), TEXT());
                    if resp.clicked() {
                        if let Some(rid) = meal.recipe_id {
                            self.section = Section::Recipes;
                            self.open_recipe = Some(rid);
                        }
                    }
                }
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
                ui.painter().text(pos2(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, "Drop a recipe here, or pick one on the right and click", font(13.0), MUTED());
                if let Some(rid) = resp.dnd_release_payload::<u64>() {
                    self.add_meal(day, Some(k), *rid);
                } else if resp.clicked() {
                    if let Some(rid) = self.meal_pick {
                        self.add_meal(day, Some(k), rid);
                    }
                }
            }
        });
    }

    // ---------------- Menus ----------------

    pub fn menus_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::SidePanel::left("menulist").exact_width(super::groceries::side_width(ui)).resizable(false).frame(white()).show_inside(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let (hrect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
            ui.painter().text(pos2(hrect.left() + 20.0, hrect.center().y + 1.0), Align2::LEFT_CENTER, "Menus", label(24.0), TEXT());
            let prect = Rect::from_center_size(pos2(hrect.right() - 24.0, hrect.center().y), vec2(32.0, 32.0));
            let presp = ui.interact(prect, ui.id().with("addmenu"), Sense::click());
            draw_icon(ui.painter(), Icon::Plus, prect.center(), if presp.hovered() { TEXT() } else { ICON() });
            presp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "New menu"));
            let presp = presp.on_hover_text("New menu");
            if presp.clicked() {
                let id = self.lib.new_id();
                self.lib.menus.push(Menu { id, name: "New Menu".into(), days: 7, entries: vec![], modified: model::now_secs() });
                self.menu_sel = self.lib.menus.len() - 1;
                self.touch();
            }
            ui.painter().line_segment([hrect.left_bottom(), hrect.right_bottom()], Stroke::new(1.0, DIVIDER()));
            ui.add_space(1.0);
            for i in 0..self.lib.menus.len() {
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
                let sel = i == self.menu_sel;
                let p = ui.painter();
                if sel {
                    p.rect_filled(rect.shrink2(vec2(6.0, 1.0)), 4.0, ACCENT);
                }
                draw_icon(p, Icon::Book, pos2(rect.left() + 34.0, rect.center().y), if sel { Color32::WHITE } else { gray(120) });
                text_elided(p, pos2(rect.left() + 49.0, rect.center().y), Align2::LEFT_CENTER, &self.lib.menus[i].name, fmt(font(15.5), if sel { Color32::WHITE } else { TEXT() }), rect.width() - 56.0);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, sel, &self.lib.menus[i].name));
                if resp.clicked() {
                    self.menu_sel = i;
                }
            }
        });
        egui::CentralPanel::default().frame(white()).show_inside(ui, |ui| {
            if self.lib.menus.is_empty() {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| ui.label(egui::RichText::new("Make a reusable set of meals with +").color(MUTED()).size(16.0)));
                return;
            }
            self.menu_sel = self.menu_sel.min(self.lib.menus.len() - 1);
            let mi = self.menu_sel;
            let mut apply = false;
            let mut delete = false;
            let lib = &mut self.lib;
            let (query, kind, dirty, start_text) = (&mut self.menu_query, &mut self.menu_kind, &mut self.dirty, &mut self.menu_start);
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::default().inner_margin(egui::Margin::symmetric(20, 14)).show(ui, |ui| {
                    let menu = &mut lib.menus[mi];
                    let (recipes, colors) = (&lib.recipes, &lib.label_colors);
                    let label_of = |id: Option<u64>| id.and_then(|id| recipes.iter().find(|r| r.id == id)).map(|r| recipe_label(colors, &r.categories).1).unwrap_or(UNLABELLED);
                    let mut changed = false;
                    ui.horizontal(|ui| {
                        changed |= ui.add(egui::TextEdit::singleline(&mut menu.name).font(font(19.0)).desired_width(320.0)).changed();
                        let l = ui.label("Days:");
                        changed |= ui.add(egui::DragValue::new(&mut menu.days).range(1..=28)).labelled_by(l.id).changed();
                    });
                    ui.add_space(8.0);
                    for d in 1..=menu.days {
                        section_head(ui, &format!("Day {}", d), TEXT());
                        let mut rm = None;
                        for (ei, e) in menu.entries.iter().enumerate().filter(|(_, e)| e.day == d) {
                            ui.horizontal(|ui| {
                                let (mark, _) = ui.allocate_exact_size(vec2(3.0, 18.0), Sense::hover());
                                ui.painter().rect_filled(mark, 1.0, label_of(e.recipe_id));
                                ui.label(egui::RichText::new(e.kind.label()).color(meal_color(e.kind)).size(13.0));
                                ui.label(&e.name);
                                if icon_button(ui, Icon::Close, "Remove from menu").clicked() {
                                    rm = Some(ei);
                                }
                            });
                        }
                        if let Some(i) = rm {
                            menu.entries.remove(i);
                            changed = true;
                        }
                        // one level: pick the meal, search, click a recipe
                        ui.menu_button("Add recipe…", |ui| {
                            ui.set_min_width(280.0);
                            ui.horizontal(|ui| {
                                for k in MealType::ALL {
                                    if ui.selectable_label(*kind == k, k.label()).clicked() {
                                        *kind = k;
                                    }
                                }
                            });
                            let q = ui.add(egui::TextEdit::singleline(query).hint_text("Search recipes").desired_width(f32::INFINITY));
                            if ui.memory(|m| m.focused().is_none()) {
                                q.request_focus();
                            }
                            let enter = q.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            let words = query.trim().to_lowercase();
                            let mut list: Vec<&model::Recipe> = recipes.iter().filter(|r| !r.in_trash && r.name.to_lowercase().contains(&words)).collect();
                            list.sort_by_key(|r| r.name.to_lowercase());
                            let mut pick = if enter { list.first().copied() } else { None };
                            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                                if list.is_empty() {
                                    ui.label(egui::RichText::new("No recipes match").color(MUTED()));
                                }
                                for r in &list {
                                    ui.horizontal(|ui| {
                                        let (c, _) = ui.allocate_exact_size(vec2(10.0, 18.0), Sense::hover());
                                        swatch(ui.painter(), c.center(), 8.0, recipe_label(colors, &r.categories).1);
                                        if ui.selectable_label(false, &r.name).clicked() {
                                            pick = Some(*r);
                                        }
                                    });
                                }
                            });
                            if let Some(r) = pick {
                                menu.entries.push(MenuEntry { day: d, kind: *kind, recipe_id: Some(r.id), name: r.name.clone() });
                                changed = true;
                                query.clear();
                                ui.close_menu();
                            }
                        });
                        ui.add_space(6.0);
                    }
                    let hidden = menu.entries.iter().filter(|e| e.day > menu.days).count();
                    if hidden > 0 {
                        ui.label(
                            egui::RichText::new(format!("{} recipe(s) on days after Day {} are hidden and won't be added. Raise Days to see them.", hidden, menu.days))
                                .color(WARN())
                                .size(13.0),
                        );
                    }
                    if changed {
                        menu.modified = model::now_secs();
                        *dirty = true;
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        let l = ui.label("Start on");
                        ui.add(egui::TextEdit::singleline(start_text).desired_width(100.0)).labelled_by(l.id);
                        if primary_button(ui, "Add to Meal Plan").clicked() {
                            apply = true;
                        }
                        if secondary_button(ui, "Delete Menu…").clicked() {
                            delete = true;
                        }
                    });
                });
            });
            if apply {
                match model::parse_date(&self.menu_start) {
                    None => self.toast_err(format!("\"{}\" isn't a date Recipe Box can read. Type it like {}.", self.menu_start.trim(), model::fmt_date(self.today)), &ctx),
                    Some(start) => {
                        let m = &self.lib.menus[mi];
                        let entries: Vec<MenuEntry> = m.entries.iter().filter(|e| e.day <= m.days).cloned().collect();
                        let n = entries.len();
                        for e in entries {
                            let id = self.lib.new_id();
                            self.lib.meals.push(Meal { id, day: start + e.day as i32 - 1, kind: e.kind, recipe_id: e.recipe_id, name: e.name, modified: model::now_secs() });
                        }
                        self.touch();
                        self.toast(format!("Added {} meal(s) starting {}", n, model::fmt_date(start)), &ctx);
                    }
                }
            }
            if delete {
                self.confirm_menu_delete = true;
            }
            if self.confirm_menu_delete {
                let body = format!("Delete the menu \"{}\"?", self.lib.menus[mi].name);
                match confirm_modal(&ctx, "confirm-menu-delete", "Delete menu?", &body, "Its recipes stay in your library. A copy is kept in Version History.", "Delete") {
                    Some(true) => {
                        let _ = self.store.snapshot(&self.lib, "before deleting a menu");
                        self.lib.menus.remove(mi);
                        self.menu_sel = 0;
                        self.confirm_menu_delete = false;
                        self.touch();
                    }
                    Some(false) => self.confirm_menu_delete = false,
                    None => {}
                }
            }
        });
    }
}
