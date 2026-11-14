use super::groceries::{aisle_rank, all_aisles, split_quick_add};
use super::recipes::white;
use super::widgets::*;
use super::App;
use crate::ingredients;
use crate::model::{self, PantryItem};
use eframe::egui::{self, pos2, vec2, Align, Align2, Layout, Sense};

impl App {
    pub fn pantry_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::TopBottomPanel::top("ptool").exact_height(48.0).frame(white()).show_inside(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.add_space(4.0);
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.pantry_add)
                        .hint_text(egui::RichText::new("Add Item").italics().color(MUTED()))
                        .font(font(15.5))
                        .desired_width(296.0)
                        .min_size(vec2(311.0, 40.0))
                        .margin(egui::Margin::symmetric(6, 9)),
                );
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.pantry_add.trim().is_empty() {
                    let (name, qty) = split_quick_add(&self.pantry_add);
                    let id = self.lib.new_id();
                    self.lib.pantry.push(PantryItem {
                        id,
                        aisle: ingredients::aisle_for(&name).into(),
                        name,
                        quantity: qty,
                        bought: Some(self.today),
                        expires: None,
                        in_stock: true,
                        modified: model::now_secs(),
                    });
                    self.pantry_add.clear();
                    self.touch();
                    r.request_focus();
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.add_space(4.0);
                    let more = tool_button(ui, Icon::More, false, "More");
                    if tool_button(ui, Icon::Trash, false, "Clear all items…").clicked() {
                        self.clear_dialog = Some(super::groceries::ClearChoice { this_list: false, all_lists: false, pantry: true, ..Default::default() });
                    }
                    dropdown(ui, &more, "pmore", |ui| {
                        if ui.button("Clear all items…").clicked() {
                            self.clear_dialog = Some(super::groceries::ClearChoice { this_list: false, all_lists: false, pantry: true, ..Default::default() });
                        }
                        ui.separator();
                        let now = ctx.input(|i| i.time);
                        if ui.button("Remove expired items").clicked() {
                            let n = self.undoable(now, "before removing expired items", |n| format!("Removed {} expired item(s)", n), |app| {
                                let (t, before) = (app.today, app.lib.pantry.len());
                                app.lib.pantry.retain(|p| p.expires.map(|e| e >= t).unwrap_or(true));
                                before - app.lib.pantry.len()
                            });
                            if n == 0 {
                                self.toast("Nothing has expired", &ctx);
                            }
                        }
                        if ui.button("Add Out of Stock items to the grocery list…").clicked() {
                            // the original asks which ones in a chooser (0x06000f63 → ChooseIngredientsDialog)
                            let picks: Vec<(u64, bool)> = self.lib.pantry.iter().filter(|p| !p.in_stock).map(|p| (p.id, true)).collect();
                            if picks.is_empty() {
                                self.toast("Nothing is marked Out of Stock", &ctx);
                            } else {
                                self.pantry_choose = Some((picks, self.grocery_sel));
                            }
                        }
                        if ui.button("Remove Out of Stock items").clicked() {
                            let n = self.undoable(now, "before removing out of stock items", |n| format!("Removed {} Out of Stock item(s)", n), |app| {
                                let before = app.lib.pantry.len();
                                app.lib.pantry.retain(|p| p.in_stock);
                                before - app.lib.pantry.len()
                            });
                            if n == 0 {
                                self.toast("Nothing is marked Out of Stock", &ctx);
                            }
                        }
                    });
                    let sr = tool_button(ui, Icon::Sliders, false, "Sort and show");
                    dropdown(ui, &sr, "psort", |ui| {
                        // Paprika's pantry sorts: Aisle, Date Added, Expiration Date, In Stock
                        for (i, n) in ["Aisle", "Date Added", "Expiration Date", "In Stock"].iter().enumerate() {
                            if ui.selectable_label(self.pantry_sort == i as u8, format!("Sort by {}", n)).clicked() {
                                self.pantry_sort = i as u8;
                                self.lib.settings.pantry_sort = i as u8;
                                self.touch();
                            }
                        }
                        ui.separator();
                        for (i, n) in ["Show all items", "Show In Stock only", "Show Out of Stock only"].iter().enumerate() {
                            if ui.selectable_label(self.pantry_show == i as u8, *n).clicked() {
                                self.pantry_show = i as u8;
                            }
                        }
                    });
                    if tool_button(ui, Icon::ListLines, self.pantry_compact, "Compact").clicked() {
                        self.pantry_compact = true;
                    }
                    if tool_button(ui, Icon::ListDetail, !self.pantry_compact, "Detailed").clicked() {
                        self.pantry_compact = false;
                    }
                });
            });
        });
        self.clear_undo_bar(ui);
        egui::CentralPanel::default().frame(white()).show_inside(ui, |ui| self.pantry_items(ui));
        self.pantry_editor(&ctx);
        self.pantry_chooser(&ctx);
    }

    /// Choose which Out of Stock items go onto which grocery list (like the original's chooser).
    fn pantry_chooser(&mut self, ctx: &egui::Context) {
        let Some((mut picks, mut li)) = self.pantry_choose.clone() else { return };
        let mut cancel = false;
        let mut add = false;
        let lists: Vec<String> = self.lib.grocery_lists.iter().map(|l| l.name.clone()).collect();
        let m = egui::Modal::new(egui::Id::new("pantry-chooser")).show(ctx, |ui| {
            ui.set_width(380.0);
            section_head(ui, "Add to grocery list", TEXT());
            ui.label("Choose the Out of Stock items to buy:");
            ui.horizontal(|ui| {
                if ui.small_button("All").clicked() {
                    picks.iter_mut().for_each(|p| p.1 = true);
                }
                if ui.small_button("None").clicked() {
                    picks.iter_mut().for_each(|p| p.1 = false);
                }
            });
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                for (id, on) in picks.iter_mut() {
                    if let Some(p) = self.lib.pantry.iter().find(|p| p.id == *id) {
                        let label = if p.quantity.is_empty() { p.name.clone() } else { format!("{} ({})", p.name, p.quantity) };
                        ui.checkbox(on, label);
                    }
                }
            });
            if !lists.is_empty() {
                egui::ComboBox::from_label("List").selected_text(lists.get(li).cloned().unwrap_or_default()).show_ui(ui, |ui| {
                    for (i, n) in lists.iter().enumerate() {
                        ui.selectable_value(&mut li, i, n);
                    }
                });
            }
            ui.add_space(10.0);
            let n = picks.iter().filter(|p| p.1).count();
            ui.horizontal(|ui| {
                if ui.add_enabled_ui(n > 0, |ui| primary_button(ui, &format!("Add {} item(s)", n))).inner.clicked() {
                    add = true;
                }
                if secondary_button(ui, "Cancel").clicked() {
                    cancel = true;
                }
            });
        });
        if add {
            let ids: Vec<u64> = picks.iter().filter(|p| p.1).map(|p| p.0).collect();
            let n = self.pantry_to_groceries(&ids, li);
            self.pantry_choose = None;
            self.toast(if n == 0 { "They're already on the list".to_string() } else { format!("Added {} item(s) to the grocery list", n) }, ctx);
        } else if cancel || m.should_close() {
            self.pantry_choose = None;
        } else {
            self.pantry_choose = Some((picks, li));
        }
    }

    /// Put the chosen pantry items on a grocery list (skipping ones already there and not bought).
    pub fn pantry_to_groceries(&mut self, ids: &[u64], li: usize) -> usize {
        if self.lib.grocery_lists.is_empty() {
            let id = self.lib.new_id();
            self.lib.grocery_lists.push(model::GroceryList { id, name: "My Grocery List".into(), ..Default::default() });
        }
        let li = li.min(self.lib.grocery_lists.len() - 1);
        let wanted: Vec<PantryItem> = self.lib.pantry.iter().filter(|p| ids.contains(&p.id)).cloned().collect();
        let mut n = 0;
        for p in wanted {
            let already = self.lib.grocery_lists[li].items.iter().any(|g| !g.purchased && ingredients::pantry_covers(&p.name, &g.name));
            if already {
                continue;
            }
            let id = self.lib.new_id();
            self.lib.grocery_lists[li].items.push(model::GroceryItem {
                id,
                name: p.name.clone(),
                quantity: p.quantity.clone(),
                aisle: if p.aisle.is_empty() { ingredients::aisle_for(&p.name).into() } else { p.aisle.clone() },
                recipe: "Pantry".into(),
                ..Default::default()
            });
            n += 1;
        }
        if n > 0 {
            self.lib.grocery_lists[li].modified = model::now_secs();
            self.touch();
        }
        n
    }

    fn pantry_items(&mut self, ui: &mut egui::Ui) {
        let show = self.pantry_show;
        let mut items: Vec<PantryItem> = self
            .lib
            .pantry
            .iter()
            .filter(|p| match show {
                1 => p.in_stock,
                2 => !p.in_stock,
                _ => true,
            })
            .cloned()
            .collect();
        match self.pantry_sort {
            1 => items.sort_by(|a, b| b.bought.cmp(&a.bought)),
            2 => items.sort_by_key(|p| p.expires.unwrap_or(i32::MAX)),
            3 => items.sort_by(|a, b| b.in_stock.cmp(&a.in_stock).then(a.name.cmp(&b.name))),
            // same store-walk order as the grocery list
            _ => items.sort_by(|a, b| aisle_rank(&a.aisle).cmp(&aisle_rank(&b.aisle)).then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))),
        }
        let today = self.today;
        // Section bands: by aisle, or by expiry category when sorted by Expiration Date
        // (categories from the original's 0x060004c1: expired, today, this week, this month, later).
        let band_of = |it: &PantryItem| -> Option<String> {
            match self.pantry_sort {
                0 => Some(it.aisle.clone()),
                2 => Some(
                    match it.expires.map(|e| model::expiry_status(e, today)) {
                        Some(model::Expiry::Expired) => "Expired",
                        Some(model::Expiry::Today) => "Expires Today",
                        Some(model::Expiry::ThisWeek) => "Expires This Week",
                        Some(model::Expiry::ThisMonth) => "Expires This Month",
                        Some(model::Expiry::Later) => "Expires Later",
                        None => "No Expiration Date",
                    }
                    .to_string(),
                ),
                _ => None,
            }
        };
        let compact = self.pantry_compact;
        let mut open = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            if items.is_empty() {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    let (title, hint) = if self.lib.pantry.is_empty() {
                        ("Your pantry is empty", "Type what you have in Add Item (\u{201c}2 lbs flour\u{201d}), or tick items on a grocery list and use \u{22ef} \u{203a} Move bought items to the pantry.")
                    } else {
                        ("Nothing to show", "No items match the Show choice under the sort button.")
                    };
                    ui.label(egui::RichText::new(title).size(17.0).color(MUTED()));
                    ui.label(egui::RichText::new(hint).color(MUTED()));
                });
            }
            let mut last = String::new();
            for it in &items {
                if let Some(b) = band_of(it) {
                    if b != last {
                        band(ui, &b);
                        last = b;
                    }
                }
                let h = if compact { 36.0 } else if it.quantity.is_empty() { 48.0 } else { 67.0 };
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
                let p = ui.painter();
                if resp.hovered() {
                    p.rect_filled(rect, 0.0, gray(248));
                }
                hline(ui, rect);
                let x = rect.left() + 6.0;
                let mut status = egui::text::LayoutJob::default();
                if let Some(b) = it.bought {
                    status.append(&format!("Bought: {}", model::fmt_date(b)), 0.0, fmt_italic(font(13.5), MUTED()));
                }
                // Original row text (0x06000f8a): "Bought: d", then "Expired: d" if before today
                // else "Expires: d", then a red "Out of Stock".
                // what needs using up stands out in any sort: expired in red, this week in amber
                if let Some(e) = it.expires {
                    let (label, col) = match model::expiry_status(e, today) {
                        model::Expiry::Expired => ("Expired", RED()),
                        model::Expiry::Today => ("Expires today", WARN()),
                        model::Expiry::ThisWeek => ("Expires this week", WARN()),
                        _ => ("Expires", MUTED()),
                    };
                    status.append(&format!("{}: {}", label, model::fmt_date(e)), 9.0, fmt_italic(font(13.5), col));
                }
                if !it.in_stock {
                    status.append("Out of Stock", 9.0, fmt_italic(font(13.5), RED()));
                }
                let spoken = format!("{} {}, {}", it.name, it.quantity, status.text);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &spoken));
                if resp.has_focus() {
                    p.rect_stroke(rect.shrink(1.0), 2.0, egui::Stroke::new(2.0, ACCENT), egui::StrokeKind::Inside);
                }
                if compact {
                    p.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, &it.name, font(15.0), TEXT());
                    let g = ui.fonts(|f| f.layout_job(status));
                    p.galley(pos2(rect.right() - g.size().x - 14.0, rect.center().y - g.size().y / 2.0), g, TEXT());
                } else {
                    let mut y = rect.top() + 6.0;
                    p.text(pos2(x, y), Align2::LEFT_TOP, &it.name, font(15.0), TEXT());
                    y += 21.0;
                    if !it.quantity.is_empty() {
                        p.text(pos2(x, y), Align2::LEFT_TOP, &it.quantity, font(13.5), MUTED());
                        y += 19.0;
                    }
                    let g = ui.fonts(|f| f.layout_job(status));
                    p.galley(pos2(x, y), g, TEXT());
                }
                if resp.clicked() {
                    open = Some(it.id);
                }
            }
        });
        if open.is_some() {
            self.pantry_edit = open;
        }
    }

    fn pantry_editor(&mut self, ctx: &egui::Context) {
        let Some(id) = self.pantry_edit else { return };
        let Some(idx) = self.lib.pantry.iter().position(|p| p.id == id) else {
            self.pantry_edit = None;
            return;
        };
        let mut done = false;
        let mut delete = false;
        let mut changed = false;
        let today = self.today;
        let it = &mut self.lib.pantry[idx];
        let date_key = |label: &str| egui::Id::new(("pantry-date", id, label.to_string()));
        let m = egui::Modal::new(egui::Id::new("pantry-item")).show(ctx, |ui| {
            ui.set_width(400.0);
            section_head(ui, "Pantry item", TEXT());
            egui::Grid::new("pe").num_columns(2).spacing(vec2(10.0, 8.0)).show(ui, |ui| {
                let l = ui.label("Name");
                changed |= ui.text_edit_singleline(&mut it.name).labelled_by(l.id).changed();
                ui.end_row();
                let l = ui.label("Amount");
                changed |= ui.text_edit_singleline(&mut it.quantity).labelled_by(l.id).changed();
                ui.end_row();
                ui.label("Section");
                egui::ComboBox::from_id_salt("aisle").selected_text(it.aisle.clone()).show_ui(ui, |ui| {
                    for a in all_aisles() {
                        if ui.selectable_label(it.aisle == a, a).clicked() {
                            it.aisle = a.into();
                            changed = true;
                        }
                    }
                });
                ui.end_row();
                for (label, v) in [("Bought", &mut it.bought), ("Expires", &mut it.expires)] {
                    let l = ui.label(label);
                    ui.horizontal(|ui| {
                        // the typed text lives here while you type; the date is saved once it reads as one
                        let key = date_key(label);
                        let mut s = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| v.map(model::fmt_date).unwrap_or_default());
                        let r = ui.add(egui::TextEdit::singleline(&mut s).desired_width(100.0).hint_text("m/d/yyyy")).labelled_by(l.id);
                        if r.changed() {
                            if s.trim().is_empty() {
                                *v = None;
                                changed = true;
                            } else if let Some(d) = model::parse_date(&s) {
                                *v = Some(d);
                                changed = true;
                            }
                        }
                        let bad = !s.trim().is_empty() && model::parse_date(&s).is_none();
                        let mut pick: Option<Option<i32>> = None;
                        if ui.small_button("Today").clicked() {
                            pick = Some(Some(today));
                        }
                        if v.is_some() && ui.small_button("Clear").clicked() {
                            pick = Some(None);
                        }
                        if let Some(d) = pick {
                            *v = d;
                            changed = true;
                            s = d.map(model::fmt_date).unwrap_or_default();
                        }
                        ui.data_mut(|m| m.insert_temp(key, s.clone()));
                        if bad && !r.has_focus() {
                            ui.label(egui::RichText::new("Not a date yet").color(WARN()).size(12.5));
                        }
                    });
                    ui.end_row();
                }
                ui.label("");
                changed |= ui.checkbox(&mut it.in_stock, "In Stock").changed();
                ui.end_row();
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if primary_button(ui, "Done").clicked() {
                    done = true;
                }
                if secondary_button(ui, "Delete Item").clicked() {
                    delete = true;
                }
            });
        });
        if changed {
            self.lib.pantry[idx].modified = model::now_secs();
            self.touch();
        }
        if delete {
            let name = self.lib.pantry[idx].name.clone();
            let now = ctx.input(|i| i.time);
            self.undoable(now, "before deleting a pantry item", |_| format!("Deleted {}", name), |app| {
                app.lib.pantry.retain(|p| p.id != id);
                1
            });
        }
        if delete || done || m.should_close() {
            self.pantry_edit = None;
            ctx.data_mut(|d| {
                d.remove::<String>(date_key("Bought"));
                d.remove::<String>(date_key("Expires"));
            });
        }
    }
}
