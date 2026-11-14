use super::recipes::white;
use super::widgets::*;
use super::App;
use crate::groceries;
use crate::ingredients;
use crate::model::{self, GroceryItem, GroceryList, PantryItem};
use eframe::egui::{self, pos2, vec2, Align, Align2, Color32, Layout, Rect, Sense, Stroke};

/// Which places "Clear all items" empties.
#[derive(Clone, Debug, Default)]
pub struct ClearChoice {
    pub this_list: bool,
    pub all_lists: bool,
    pub pantry: bool,
    /// Which grocery items: 0 all, 1 only bought (checked), 2 only still to buy — the original's
    /// ClearGroceryList (0x0600092a) removes items whose bought state is the opposite of its flag.
    pub which: u8,
}

#[cfg(test)]
mod clear_tests {
    #[test]
    fn recipe_names_for_filter() {
        use crate::model::GroceryItem;
        let items = vec![
            GroceryItem { recipe: "Pad Thai, Pho".into(), ..Default::default() },
            GroceryItem { recipe: "pho".into(), ..Default::default() },
            GroceryItem { recipe: "Apple Pie".into(), ..Default::default() },
            GroceryItem { recipe: "".into(), ..Default::default() },
        ];
        assert_eq!(super::list_recipe_names(&items), vec!["Apple Pie", "Pad Thai", "Pho", "pho"]);
        assert!(super::item_recipes("Pad Thai, Pho").any(|r| r == "Pho"));
    }

    #[test]
    fn which_items_go() {
        use super::clear_matches;
        assert!(clear_matches(0, true) && clear_matches(0, false));
        assert!(clear_matches(1, true) && !clear_matches(1, false));
        assert!(!clear_matches(2, true) && clear_matches(2, false));
    }
}

/// What was there before clearing, for Undo.
#[derive(Clone, Debug)]
pub struct ClearUndo {
    pub lists: Vec<GroceryList>,
    pub pantry: Vec<PantryItem>,
    pub at: f64,
    /// What the undo bar says, e.g. "Removed 3 expired item(s)".
    pub msg: String,
}

pub use crate::groceries::{aisle_rank, all_aisles, clear_matches, item_recipes, list_recipe_names, split_quick_add};

impl App {
    pub fn groceries_page(&mut self, ui: &mut egui::Ui) {
        if self.lib.grocery_lists.is_empty() {
            let id = self.lib.new_id();
            self.lib.grocery_lists.push(GroceryList { id, name: "My Grocery List".into(), ..Default::default() });
        }
        self.grocery_sel = self.grocery_sel.min(self.lib.grocery_lists.len() - 1);
        egui::SidePanel::left("glists").exact_width(side_width(ui)).resizable(false).frame(white()).show_inside(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let (hrect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
            ui.painter().text(pos2(hrect.left() + 20.0, hrect.center().y + 1.0), Align2::LEFT_CENTER, "Grocery Lists", label(24.0), TEXT());
            let prect = Rect::from_center_size(pos2(hrect.right() - 24.0, hrect.center().y), vec2(32.0, 32.0));
            let presp = ui.interact(prect, ui.id().with("addlist"), Sense::click());
            draw_icon(ui.painter(), Icon::Plus, prect.center(), if presp.hovered() { TEXT() } else { ICON() });
            presp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "New grocery list"));
            if presp.on_hover_text("New grocery list").clicked() {
                self.new_list_name = Some(String::new());
            }
            ui.painter().line_segment([hrect.left_bottom(), hrect.right_bottom()], Stroke::new(1.0, DIVIDER()));
            ui.add_space(1.0);
            let mut delete = None;
            for i in 0..self.lib.grocery_lists.len() {
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
                let sel = i == self.grocery_sel;
                let p = ui.painter();
                if sel {
                    p.rect_filled(rect.shrink2(vec2(6.0, 1.0)), 4.0, ACCENT);
                } else if resp.hovered() {
                    p.rect_filled(rect.shrink2(vec2(6.0, 1.0)), 4.0, SIDEBAR_SEL());
                }
                let fg = if sel { Color32::WHITE } else { TEXT() };
                draw_icon(p, Icon::Folder, pos2(rect.left() + 34.0, rect.center().y), if sel { Color32::WHITE } else { gray(120) });
                let l = &self.lib.grocery_lists[i];
                let open = l.items.iter().filter(|x| !x.purchased).count();
                resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, sel, format!("{}, {} to buy", l.name, open)));
                text_elided(p, pos2(rect.left() + 49.0, rect.center().y), Align2::LEFT_CENTER, &l.name, fmt(font(15.5), fg), rect.width() - 90.0);
                if open > 0 && !sel {
                    p.text(pos2(rect.right() - 14.0, rect.center().y), Align2::RIGHT_CENTER, open.to_string(), font(12.5), MUTED());
                }
                if resp.clicked() {
                    self.grocery_sel = i;
                    self.grocery_recipe_filter = None;
                }
                resp.context_menu(|ui| {
                    if ui.add_enabled(self.lib.grocery_lists.len() > 1, egui::Button::new("Delete list")).clicked() {
                        delete = Some(i);
                        ui.close_menu();
                    }
                });
            }
            if let Some(i) = delete {
                self.delete_list(i, ui.input(|x| x.time));
            }
        });
        let li = self.grocery_sel;
        let ctx = ui.ctx().clone();
        egui::TopBottomPanel::top("gtool").exact_height(48.0).frame(white()).show_inside(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.add_space(4.0);
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.grocery_add)
                        .hint_text(egui::RichText::new("Add Item").italics().color(MUTED()))
                        .font(font(15.5))
                        .desired_width((ui.available_width() - 430.0).clamp(120.0, 260.0))
                        .min_size(vec2(120.0, 40.0))
                        .margin(egui::Margin::symmetric(6, 9)),
                );
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.grocery_add.trim().is_empty() {
                    let (name, qty) = split_quick_add(&self.grocery_add);
                    let id = self.lib.new_id();
                    let aisle = ingredients::aisle_for(&name).to_string();
                    let l = &mut self.lib.grocery_lists[li];
                    l.items.push(GroceryItem { id, name, quantity: qty, aisle, recipe: "My Items".into(), ..Default::default() });
                    l.modified = model::now_secs();
                    self.grocery_add.clear();
                    self.touch();
                    r.request_focus();
                }
                ui.add_space(6.0);
                // Filters menu like the original (0x0600122d): bought state, then one entry per recipe.
                let mut parts: Vec<String> = vec![];
                if self.grocery_filter > 0 {
                    parts.push(["", "To buy", "Bought"][self.grocery_filter as usize].to_string());
                }
                if let Some(r) = &self.grocery_recipe_filter {
                    parts.push(r.clone());
                }
                let ftxt = if parts.is_empty() { "None".to_string() } else { parts.join(" · ") };
                let fr = ui.add(egui::Label::new(egui::RichText::new(format!("Filters: {}", ftxt)).size(15.5)).truncate().sense(Sense::click()));
                let (cr, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                draw_icon(ui.painter(), Icon::ChevronDown, cr.center(), TEXT());
                let recipes = list_recipe_names(&self.lib.grocery_lists[li].items);
                dropdown(ui, &fr, "gfilter", |ui| {
                    ui.label(egui::RichText::new("Items").size(12.5).color(MUTED()));
                    for (i, n) in ["All items", "To buy (hide bought items)", "Bought items only"].iter().enumerate() {
                        if ui.selectable_label(self.grocery_filter == i as u8, *n).clicked() {
                            self.grocery_filter = i as u8;
                        }
                    }
                    ui.separator();
                    ui.label(egui::RichText::new("Recipe").size(12.5).color(MUTED()));
                    if ui.selectable_label(self.grocery_recipe_filter.is_none(), "All recipes").clicked() {
                        self.grocery_recipe_filter = None;
                    }
                    egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                        for r in &recipes {
                            if ui.selectable_label(self.grocery_recipe_filter.as_deref() == Some(r.as_str()), r).clicked() {
                                self.grocery_recipe_filter = Some(r.clone());
                            }
                        }
                    });
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.add_space(4.0);
                    let more = tool_button(ui, Icon::More, false, "More");
                    if tool_button(ui, Icon::Trash, false, "Clear all items…").clicked() {
                        self.clear_dialog = Some(ClearChoice { this_list: true, all_lists: false, pantry: false, ..Default::default() });
                    }
                    dropdown(ui, &more, "gmore", |ui| {
                        if ui.button("Clear all items…").clicked() {
                            self.clear_dialog = Some(ClearChoice { this_list: true, all_lists: false, pantry: false, ..Default::default() });
                        }
                        ui.separator();
                        if ui.button("Add ingredients from the meal plan…").clicked() {
                            self.grocery_from_plan = Some((self.today - model::weekday(self.today) as i32, self.today - model::weekday(self.today) as i32 + 6, true));
                        }
                        let now = ctx.input(|i| i.time);
                        if ui.button("Remove items already in the pantry").clicked() {
                            let n = self.undoable(now, "before removing items already in the pantry", |n| format!("Removed {} item(s) you already have", n), |app| {
                                let today = app.today;
                                let pantry: Vec<String> = app.lib.pantry.iter().filter(|p| p.in_stock && p.expires.map(|e| e >= today).unwrap_or(true)).map(|p| p.name.clone()).collect();
                                let l = &mut app.lib.grocery_lists[li];
                                let before = l.items.len();
                                l.items.retain(|it| !pantry.iter().any(|p| ingredients::pantry_covers(p, &it.name)));
                                l.modified = model::now_secs();
                                before - l.items.len()
                            });
                            if n == 0 {
                                self.toast("Nothing on this list is in the pantry", &ctx);
                            }
                        }
                        if ui.button("Move bought items to the pantry").clicked() {
                            let n = self.undoable(now, "before moving bought items to the pantry", |n| format!("Moved {} bought item(s) to the pantry", n), |app| {
                                let bought: Vec<GroceryItem> = app.lib.grocery_lists[li].items.iter().filter(|i| i.purchased).cloned().collect();
                                for b in &bought {
                                    let id = app.lib.new_id();
                                    if let Some(p) = app.lib.pantry.iter_mut().find(|p| ingredients::pantry_covers(&p.name, &b.name)) {
                                        p.in_stock = true;
                                        p.bought = Some(app.today);
                                        p.modified = model::now_secs();
                                    } else {
                                        app.lib.pantry.push(PantryItem { id, name: b.name.clone(), quantity: b.quantity.clone(), aisle: b.aisle.clone(), bought: Some(app.today), expires: None, in_stock: true, modified: model::now_secs() });
                                    }
                                }
                                app.lib.grocery_lists[li].items.retain(|i| !i.purchased);
                                bought.len()
                            });
                            if n == 0 {
                                self.toast("Tick the items you bought first", &ctx);
                            }
                        }
                        if ui.button("Clear bought items…").clicked() {
                            self.clear_dialog = Some(ClearChoice { this_list: true, which: 1, ..Default::default() });
                        }
                        ui.separator();
                        if ui.button("Rename this list…").clicked() {
                            self.rename_list = Some(self.lib.grocery_lists[li].name.clone());
                        }
                        if ui.add_enabled(self.lib.grocery_lists.len() > 1, egui::Button::new("Delete this list")).clicked() {
                            self.delete_list(li, now);
                        }
                    });
                    let sr = tool_button(ui, Icon::Sliders, false, "Group by");
                    dropdown(ui, &sr, "gsort", |ui| {
                        if ui.selectable_label(!self.grocery_by_recipe, "Group by store section").clicked() {
                            self.grocery_by_recipe = false;
                            self.lib.settings.grocery_by_recipe = false;
                            self.touch();
                        }
                        if ui.selectable_label(self.grocery_by_recipe, "Group by recipe").clicked() {
                            self.grocery_by_recipe = true;
                            self.lib.settings.grocery_by_recipe = true;
                            self.touch();
                        }
                    });
                    if tool_button(ui, Icon::ListLines, self.grocery_compact, "Compact").clicked() {
                        self.grocery_compact = true;
                    }
                    if tool_button(ui, Icon::ListDetail, !self.grocery_compact, "Detailed").clicked() {
                        self.grocery_compact = false;
                    }
                });
            });
        });
        self.clear_undo_bar(ui);
        egui::CentralPanel::default().frame(white()).show_inside(ui, |ui| self.grocery_items(ui, li));
    }

    fn grocery_items(&mut self, ui: &mut egui::Ui, li: usize) {
        let filter = self.grocery_filter;
        let recipe_filter = self.grocery_recipe_filter.clone();
        let by_recipe = self.grocery_by_recipe;
        let compact = self.grocery_compact;
        let mut items: Vec<GroceryItem> = self.lib.grocery_lists[li]
            .items
            .iter()
            .filter(|i| match filter {
                1 => !i.purchased,
                2 => i.purchased,
                _ => true,
            })
            .filter(|i| recipe_filter.as_ref().map(|r| item_recipes(&i.recipe).any(|x| x == r.as_str())).unwrap_or(true))
            .cloned()
            .collect();
        let key = |i: &GroceryItem| -> (usize, String) {
            if by_recipe { (0, i.recipe.clone()) } else { aisle_rank(&i.aisle) }
        };
        items.sort_by(|a, b| key(a).cmp(&key(b)).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        let mut toggle = None;
        let mut remove = None;
        let mut set_aisle: Option<(u64, String)> = None;
        let mut step: Option<(u64, f64)> = None;
        // recipe name -> label colour, worked out once per frame instead of per row
        let colors: std::collections::HashMap<&str, Color32> = self.lib.recipes.iter().map(|r| (r.name.as_str(), recipe_label(&self.lib.label_colors, &r.categories).1)).collect();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            if items.is_empty() {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("This list is empty").size(17.0).color(MUTED()));
                    ui.label(egui::RichText::new("Type in Add Item, add a recipe's ingredients from its page, or use ⋯ › Add ingredients from the meal plan.").color(MUTED()));
                });
            }
            let mut last = String::new();
            for it in &items {
                let group = if by_recipe { it.recipe.clone() } else { it.aisle.clone() };
                if group != last {
                    band(ui, &group);
                    last = group;
                }
                let has_note = !it.recipe.is_empty();
                let h = if compact { 36.0 } else if it.quantity.is_empty() && !has_note { 44.0 } else if it.quantity.is_empty() || !has_note { 52.0 } else { 67.0 };
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
                let p = ui.painter();
                if resp.hovered() {
                    p.rect_filled(rect, 0.0, gray(248));
                }
                hline(ui, rect);
                let cb = Rect::from_center_size(pos2(rect.left() + 19.0, rect.center().y), vec2(17.0, 17.0));
                checkbox_paint(p, cb, it.purchased);
                let x = rect.left() + 38.0;
                let name_col = if it.purchased { MUTED() } else { TEXT() };
                let mut job = egui::text::LayoutJob::default();
                job.append(&it.name, 0.0, egui::TextFormat { font_id: font(15.0), color: name_col, strikethrough: if it.purchased { Stroke::new(1.0, MUTED()) } else { Stroke::NONE }, ..Default::default() });
                if !it.note.is_empty() {
                    job.append(&it.note, 6.0, fmt(font(14.0), MUTED()));
                }
                if compact {
                    if !it.quantity.is_empty() {
                        job.append(&format!("  {}", it.quantity), 0.0, fmt(font(13.5), MUTED()));
                    }
                    job.wrap = egui::text::TextWrapping { max_width: rect.width() - 60.0, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
                    let g = ui.fonts(|f| f.layout_job(job));
                    p.galley(pos2(x, rect.center().y - g.size().y / 2.0), g, TEXT());
                } else {
                    job.wrap = egui::text::TextWrapping { max_width: rect.width() - 60.0, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
                    let g = ui.fonts(|f| f.layout_job(job));
                    let mut y = rect.top() + 6.0;
                    p.galley(pos2(x, y), g, TEXT());
                    y += 21.0;
                    if !it.quantity.is_empty() {
                        p.text(pos2(x, y), Align2::LEFT_TOP, &it.quantity, font(13.5), MUTED());
                        y += 19.0;
                    }
                    if has_note {
                        // the source recipe carries its label colour here too
                        let lcol = item_recipes(&it.recipe).next().and_then(|n| colors.get(n).copied());
                        let tx = if let Some(c) = lcol {
                            swatch(p, pos2(x + 5.0, y + 9.0), 9.0, c);
                            x + 15.0
                        } else {
                            x
                        };
                        text_elided(p, pos2(tx, y), Align2::LEFT_TOP, &it.recipe, fmt_italic(font(13.5), MUTED()), rect.width() - 75.0);
                    }
                }
                resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, it.purchased, format!("{} {}", it.name, it.quantity)));
                if resp.has_focus() {
                    p.rect_stroke(rect.shrink(1.0), 2.0, Stroke::new(2.0, ACCENT), egui::StrokeKind::Inside);
                }
                // remove button, shown while the row is hovered or focused
                let xr = Rect::from_center_size(pos2(rect.right() - 24.0, rect.center().y), vec2(28.0, 28.0));
                let xresp = ui.interact(xr, resp.id.with("remove"), Sense::click());
                if resp.hovered() || xresp.hovered() || resp.has_focus() {
                    if xresp.hovered() {
                        p.rect_filled(xr, 4.0, gray(232));
                    }
                    draw_icon(p, Icon::Close, xr.center(), if xresp.hovered() { TEXT() } else { ICON() });
                }
                xresp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Remove {}", it.name)));
                if xresp.on_hover_text("Remove from the list").clicked() {
                    remove = Some(it.id);
                } else if resp.clicked() {
                    toggle = Some(it.id);
                }
                resp.context_menu(|ui| {
                    if ui.button("Increase amount by 1").clicked() {
                        step = Some((it.id, 1.0));
                        ui.close_menu();
                    }
                    if ui.button("Decrease amount by 1").clicked() {
                        step = Some((it.id, -1.0));
                        ui.close_menu();
                    }
                    ui.menu_button("Move to section", |ui| {
                        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                            for a in all_aisles() {
                                if ui.button(a).clicked() {
                                    set_aisle = Some((it.id, a.to_string()));
                                    ui.close_menu();
                                }
                            }
                        });
                    });
                    if ui.button("Remove").clicked() {
                        remove = Some(it.id);
                        ui.close_menu();
                    }
                });
            }
        });
        let l = &mut self.lib.grocery_lists[li];
        if let Some(id) = toggle {
            if let Some(i) = l.items.iter_mut().find(|i| i.id == id) {
                i.purchased = !i.purchased;
            }
            l.modified = model::now_secs();
            self.dirty = true;
        }
        if let Some(id) = remove {
            let now = ui.input(|i| i.time);
            let name = l.items.iter().find(|i| i.id == id).map(|i| i.name.clone()).unwrap_or_default();
            self.undoable(now, "before removing a grocery item", |_| format!("Removed {}", name), |app| {
                let l = &mut app.lib.grocery_lists[li];
                l.items.retain(|i| i.id != id);
                l.modified = model::now_secs();
                1
            });
            return;
        }
        if let Some((id, d)) = step {
            if let Some(i) = l.items.iter_mut().find(|i| i.id == id) {
                i.quantity = groceries::step_quantity(&i.quantity, d);
            }
            l.modified = model::now_secs();
            self.dirty = true;
        }
        if let Some((id, a)) = set_aisle {
            if let Some(i) = l.items.iter_mut().find(|i| i.id == id) {
                i.aisle = a;
            }
            l.modified = model::now_secs();
            self.dirty = true;
        }
    }

    /// Run a removal on the grocery lists and/or pantry so it can be undone: a Version History
    /// snapshot first, then an Undo bar for a few seconds. `f` returns how many things went.
    pub fn undoable(&mut self, now: f64, why: &str, msg: impl Fn(usize) -> String, f: impl FnOnce(&mut Self) -> usize) -> usize {
        let _ = self.store.snapshot(&self.lib, why);
        let (lists, pantry) = (self.lib.grocery_lists.clone(), self.lib.pantry.clone());
        let n = f(self);
        if n > 0 {
            self.clear_undo = Some(ClearUndo { lists, pantry, at: now, msg: msg(n) });
            self.touch();
        }
        n
    }

    /// Empty the chosen grocery list(s) and/or the pantry; keeps what was there for Undo.
    pub fn clear_items(&mut self, c: &ClearChoice, now: f64) -> usize {
        let c = c.clone();
        self.undoable(now, "before clearing items", |n| format!("Cleared {} item(s)", n), |app| {
            let mut n = 0;
            let t = model::now_secs();
            for (i, l) in app.lib.grocery_lists.iter_mut().enumerate() {
                if c.all_lists || (c.this_list && i == app.grocery_sel) {
                    let before = l.items.len();
                    l.items.retain(|it| !clear_matches(c.which, it.purchased));
                    n += before - l.items.len();
                    l.modified = t;
                }
            }
            if c.pantry {
                n += app.lib.pantry.len();
                app.lib.pantry.clear();
                app.pantry_edit = None;
            }
            n
        })
    }

    /// "Cleared N items · Undo" bar for 10 seconds after clearing.
    pub fn clear_undo_bar(&mut self, ui: &mut egui::Ui) {
        let now = ui.input(|i| i.time);
        let Some(u) = &self.clear_undo else { return };
        if now - u.at > super::recipes::UNDO_SECS {
            self.clear_undo = None;
            return;
        }
        let msg = u.msg.clone();
        let mut undo = false;
        let mut dismiss = false;
        egui::TopBottomPanel::bottom("clearundo").exact_height(44.0).frame(egui::Frame::default().fill(RAIL_BG)).show_inside(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(14.0);
                ui.label(egui::RichText::new(msg).color(RAIL_TEXT).size(14.5));
                ui.add_space(10.0);
                if ui.add(egui::Button::new(egui::RichText::new("Undo").color(ACCENT_RING).size(14.5).strong()).frame(false)).clicked() {
                    undo = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(12.0);
                    if ui.add(egui::Button::new(egui::RichText::new("Close").color(RAIL_MUTED).size(14.0)).frame(false)).clicked() {
                        dismiss = true;
                    }
                });
            });
        });
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
        if undo {
            if let Some(u) = self.clear_undo.take() {
                let t = model::now_secs();
                self.lib.grocery_lists = u.lists;
                for l in self.lib.grocery_lists.iter_mut() {
                    l.modified = t;
                }
                self.lib.pantry = u.pantry;
                for p in self.lib.pantry.iter_mut() {
                    p.modified = t;
                }
                self.touch();
            }
        } else if dismiss {
            self.clear_undo = None;
        }
    }

    /// Delete a grocery list (there is always at least one), with Undo.
    pub fn delete_list(&mut self, i: usize, now: f64) {
        if self.lib.grocery_lists.len() < 2 {
            return;
        }
        let name = self.lib.grocery_lists[i].name.clone();
        self.undoable(now, "before deleting a grocery list", |_| format!("Deleted the list \u{201c}{}\u{201d}", name), |app| {
            app.lib.grocery_lists.remove(i);
            app.grocery_sel = 0;
            1
        });
    }

    pub fn grocery_dialogs(&mut self, ctx: &egui::Context) {
        if let Some(mut c) = self.clear_dialog.clone() {
            let li = self.grocery_sel.min(self.lib.grocery_lists.len().saturating_sub(1));
            let this_name = self.lib.grocery_lists.get(li).map(|l| l.name.clone()).unwrap_or_default();
            let this_n = self.lib.grocery_lists.get(li).map(|l| l.items.len()).unwrap_or(0);
            let all_n: usize = self.lib.grocery_lists.iter().map(|l| l.items.len()).sum();
            let pantry_n = self.lib.pantry.len();
            let mut go = false;
            let mut cancel = false;
            let m = egui::Modal::new(egui::Id::new("clear-items")).show(ctx, |ui| {
                ui.set_width(420.0);
                section_head(ui, "Clear all items?", TEXT());
                ui.label("Remove every item from:");
                ui.add_space(4.0);
                ui.add_enabled(!c.all_lists, egui::Checkbox::new(&mut c.this_list, format!("Grocery list \u{201c}{}\u{201d} ({} items)", this_name, this_n)));
                ui.checkbox(&mut c.all_lists, format!("All grocery lists ({} items)", all_n));
                if c.this_list || c.all_lists {
                    ui.horizontal_wrapped(|ui| {
                        ui.add_space(22.0);
                        ui.radio_value(&mut c.which, 0, "All items");
                        ui.radio_value(&mut c.which, 1, "Only bought (checked)");
                        ui.radio_value(&mut c.which, 2, "Only still to buy");
                    });
                }
                ui.checkbox(&mut c.pantry, format!("Pantry ({} items)", pantry_n));
                ui.add_space(4.0);
                ui.label(egui::RichText::new("The lists themselves stay. You can undo this right after, or roll back from Version History.").color(MUTED()).size(13.0));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let any = c.this_list || c.all_lists || c.pantry;
                    if ui.add_enabled_ui(any, |ui| primary_button(ui, "Clear Items")).inner.clicked() {
                        go = true;
                    }
                    if secondary_button(ui, "Cancel").clicked() {
                        cancel = true;
                    }
                });
            });
            if go {
                let now = ctx.input(|i| i.time);
                self.clear_items(&c, now);
                self.clear_dialog = None;
            } else if cancel || m.should_close() {
                self.clear_dialog = None;
            } else {
                self.clear_dialog = Some(c);
            }
        }
        if let Some(name) = &mut self.new_list_name {
            match name_modal(ctx, "new-list", "New grocery list", name, "Create") {
                Some(true) => {
                    let id = self.lib.new_id();
                    let n = name.trim().to_string();
                    self.lib.grocery_lists.push(GroceryList { id, name: n, items: vec![], modified: model::now_secs() });
                    self.grocery_sel = self.lib.grocery_lists.len() - 1;
                    self.new_list_name = None;
                    self.touch();
                }
                Some(false) => self.new_list_name = None,
                None => {}
            }
        }
        if let Some(name) = &mut self.rename_list {
            match name_modal(ctx, "rename-list", "Rename list", name, "Rename") {
                Some(true) => {
                    let n = name.trim().to_string();
                    if let Some(l) = self.lib.grocery_lists.get_mut(self.grocery_sel) {
                        l.name = n;
                        l.modified = model::now_secs();
                    }
                    self.rename_list = None;
                    self.touch();
                }
                Some(false) => self.rename_list = None,
                None => {}
            }
        }
        if let Some((from, to, skip)) = self.grocery_from_plan {
            // the preview is rebuilt only when the dates or the pantry choice change
            if self.plan_preview.as_ref().map(|(k, _)| *k != (from, to, skip)).unwrap_or(true) {
                let recipes = groceries::planned_recipes(&self.lib, from, to);
                self.plan_preview = Some(((from, to, skip), groceries::build(&self.lib, &recipes, skip, self.today)));
            }
            let preview = self.plan_preview.as_ref().map(|(_, p)| p.clone()).unwrap_or_default();
            let (mut from, mut to, mut skip) = (from, to, skip);
            let mut add = false;
            let mut cancel = false;
            let list_name = self.lib.grocery_lists.get(self.grocery_sel).map(|l| l.name.clone()).unwrap_or_default();
            let today = self.today;
            let m = egui::Modal::new(egui::Id::new("from-plan")).show(ctx, |ui| {
                ui.set_width(420.0);
                section_head(ui, "Grocery list from the meal plan", TEXT());
                ui.horizontal(|ui| {
                    let wk = today - model::weekday(today) as i32;
                    if ui.selectable_label(from == wk && to == wk + 6, "This week").clicked() {
                        (from, to) = (wk, wk + 6);
                    }
                    if ui.selectable_label(from == today && to == today + 6, "Next 7 days").clicked() {
                        (from, to) = (today, today + 6);
                    }
                    if ui.selectable_label(from == wk + 7, "Next week").clicked() {
                        (from, to) = (wk + 7, wk + 13);
                    }
                });
                ui.label(format!("{} \u{2013} {}: {} planned recipe(s)", model::fmt_date(from), model::fmt_date(to), preview.recipes));
                ui.checkbox(&mut skip, "Leave out what's already in my pantry");
                ui.label(format!("{} item(s) will be added to \u{201c}{}\u{201d}, combined and grouped by store section.", preview.items.len(), list_name));
                if !preview.in_pantry.is_empty() {
                    ui.label(egui::RichText::new(format!("Skipped (in pantry): {}", preview.in_pantry.join(", "))).size(12.5).color(MUTED()));
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled_ui(!preview.items.is_empty(), |ui| primary_button(ui, "Add to List")).inner.clicked() {
                        add = true;
                    }
                    if secondary_button(ui, "Cancel").clicked() {
                        cancel = true;
                    }
                });
            });
            self.grocery_from_plan = Some((from, to, skip));
            if add {
                let li = self.grocery_sel;
                let n = preview.items.len();
                for mut it in preview.items {
                    it.id = self.lib.new_id();
                    self.lib.grocery_lists[li].items.push(it);
                }
                self.lib.grocery_lists[li].modified = model::now_secs();
                self.touch();
                self.grocery_from_plan = None;
                self.toast(format!("Added {} item(s); {} already in the pantry", n, preview.in_pantry.len()), ctx);
            } else if cancel || m.should_close() {
                self.grocery_from_plan = None;
            }
            if self.grocery_from_plan.is_none() {
                self.plan_preview = None;
            }
        }
    }
}

/// Width of a list-of-lists side panel: full size on a roomy window, narrower on a small one.
pub fn side_width(ui: &egui::Ui) -> f32 {
    (ui.available_width() * 0.3).clamp(170.0, 249.0)
}
