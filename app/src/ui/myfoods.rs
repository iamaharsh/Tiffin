//! "My Foods": foods typed in from their package labels (protein powder, a seitan brand…).
//! Recipes use these exact numbers before anything from the food databases.

use super::widgets::*;
use super::App;
use crate::model::MyFood;
use crate::nutrition;
use eframe::egui::{self, vec2, Align2, RichText};
use std::sync::mpsc::channel;

impl App {
    /// Re-estimate every recipe whose nutrition you haven't typed in yourself.
    pub fn refresh_estimates(&mut self) -> usize {
        let n = nutrition::refresh_estimates(&mut self.lib);
        self.touch();
        n
    }

    /// Add a food, or replace the one with the same name.
    pub fn save_my_food(&mut self, f: MyFood) {
        nutrition::save_my_food(&mut self.lib, f);
        self.touch();
    }

    /// Open My Foods with a new entry, optionally named after a recipe line.
    pub fn add_my_food(&mut self, name: &str) {
        self.my_foods_open = true;
        self.label_note = None;
        self.my_food_edit = Some(MyFood { name: String::new(), aliases: name.to_string(), serving: "1 serving".into(), ..Default::default() });
    }

    fn start_label_job(&mut self, job: impl FnOnce() -> Result<crate::labels::LabelGuess, String> + Send + 'static) {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(job());
        });
        self.label_job = Some(rx);
        self.label_note = Some(("Looking it up…".into(), false));
    }

    fn poll_label_job(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.label_job else { return };
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
        let Ok(res) = rx.try_recv() else { return };
        self.label_job = None;
        match res {
            Ok(g) => {
                let f = self.my_food_edit.get_or_insert_with(MyFood::default);
                if f.name.trim().is_empty() {
                    f.name = g.food.name.clone();
                }
                f.serving = g.food.serving.clone();
                if g.food.serving_g > 0.0 {
                    f.serving_g = g.food.serving_g;
                }
                f.serving_ml = g.food.serving_ml;
                f.per_serving = g.food.per_serving.clone();
                f.source = g.source.clone();
                let mut msg = format!("Filled in from {}. Check the numbers against the label, then Save.", g.source);
                if !g.missing.is_empty() {
                    msg.push_str(&format!(" Not found: {} (left at 0).", g.missing.join(", ")));
                }
                if g.food.serving_g <= 0.0 {
                    msg.push_str(" Type in the serving's weight in grams.");
                }
                self.label_note = Some((msg, !g.missing.is_empty() || g.food.serving_g <= 0.0));
            }
            Err(e) => self.label_note = Some((e, true)),
        }
    }

    pub fn my_foods_window(&mut self, ctx: &egui::Context) {
        self.poll_label_job(ctx);
        if !self.my_foods_open {
            return;
        }
        let mut open = true;
        let mut delete: Option<u64> = None;
        let screen = ctx.screen_rect();
        egui::Window::new("My Foods")
            .default_size(vec2(620.0, 480.0))
            .max_width(screen.width() - 24.0)
            .max_height(screen.height() - 80.0)
            .pivot(Align2::CENTER_CENTER)
            .default_pos(screen.center())
            .collapsible(false)
            .open(&mut open)
            .show(ctx, |ui| {
              egui::ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
                section_head(ui, "Foods from package labels", TEXT());
                ui.label(
                    RichText::new(
                        "Add a product once (protein powder, a brand of seitan, a bar…) and every recipe that mentions it \
                         uses the label's exact numbers. Fill one in from a product link, a barcode number or a photo of \
                         the label. Foods here replace the database's stand-ins for anything it doesn't have.",
                    )
                    .color(MUTED())
                    .size(13.0),
                );
                ui.add_space(6.0);
                if self.my_food_edit.is_none() && primary_button(ui, "Add a Food").clicked() {
                    self.add_my_food("");
                }
                ui.add_space(6.0);
                if self.my_food_edit.is_some() {
                    let busy = self.label_job.is_some();
                    let mut look_up = false;
                    let mut photo = false;
                    ui.label(RichText::new("Fill in from a product link, its barcode number, or a photo of the label").size(13.5).strong());
                    ui.horizontal(|ui| {
                        let r = ui.add(egui::TextEdit::singleline(&mut self.label_input).hint_text("https://… or 012345678905").desired_width(300.0));
                        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            look_up = true;
                        }
                        if ui.add_enabled(!busy && !self.label_input.trim().is_empty(), egui::Button::new("Look Up")).clicked() {
                            look_up = true;
                        }
                        if ui.add_enabled(!busy, egui::Button::new("Photo of Label…")).clicked() {
                            photo = true;
                        }
                        if busy {
                            ui.spinner();
                        }
                    });
                    if let Some((m, bad)) = &self.label_note {
                        ui.label(RichText::new(m).size(12.5).color(if *bad { WARN() } else { MUTED() }));
                    }
                    if look_up && !busy {
                        let input = self.label_input.trim().to_string();
                        self.start_label_job(move || crate::labels::lookup(&input));
                    }
                    if photo && !busy {
                        let picked = rfd::FileDialog::new()
                            .set_title("Choose a photo of the Nutrition Facts label")
                            .add_filter("Pictures", &["jpg", "jpeg", "png", "webp", "bmp", "gif", "heic"])
                            .pick_file();
                        if let Some(path) = picked {
                            self.start_label_job(move || crate::labels::from_photo(&path));
                        }
                    }
                    ui.add_space(4.0);
                }
                if let Some(f) = &mut self.my_food_edit {
                    let mut save = false;
                    let mut cancel = false;
                    egui::Frame::default().stroke(egui::Stroke::new(1.0, DIVIDER())).corner_radius(4.0).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                        egui::Grid::new("myfood_form").num_columns(2).spacing(vec2(12.0, 6.0)).show(ui, |ui| {
                            let l = ui.label("Name");
                            ui.add(egui::TextEdit::singleline(&mut f.name).hint_text("Gold Standard Whey, vanilla").desired_width(300.0)).labelled_by(l.id);
                            ui.end_row();
                            let l = ui.label("Recipes call it");
                            ui.add(egui::TextEdit::singleline(&mut f.aliases).hint_text("protein powder, whey").desired_width(300.0)).labelled_by(l.id);
                            ui.end_row();
                            let sl = ui.label("Serving size");
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut f.serving).hint_text("1 scoop").desired_width(90.0)).labelled_by(sl.id);
                                ui.label("=");
                                ui.add(egui::DragValue::new(&mut f.serving_g).range(0.0..=5000.0).speed(0.5).suffix(" g")).labelled_by(sl.id);
                                ui.label("or");
                                ui.add(egui::DragValue::new(&mut f.serving_ml).range(0.0..=5000.0).speed(0.5).suffix(" ml")).labelled_by(sl.id);
                                ui.label(RichText::new("(ml optional)").color(MUTED()).size(12.0));
                            });
                            ui.end_row();
                            let n = &mut f.per_serving;
                            for (label, v, unit) in [
                                ("Calories", &mut n.calories, ""),
                                ("Protein", &mut n.protein_g, " g"),
                                ("Fat", &mut n.fat_g, " g"),
                                ("Carbohydrates", &mut n.carbs_g, " g"),
                                ("Fiber", &mut n.fiber_g, " g"),
                                ("Sugar", &mut n.sugar_g, " g"),
                                ("Sodium", &mut n.sodium_mg, " mg"),
                            ] {
                                let l = ui.label(label);
                                ui.add(egui::DragValue::new(v).range(0.0..=100000.0).speed(0.5).suffix(unit)).labelled_by(l.id);
                                ui.end_row();
                            }
                        });
                        let ok = !f.name.trim().is_empty() && f.serving_g > 0.0;
                        if !ok {
                            ui.label(RichText::new("A name and the serving's weight in grams are needed.").color(WARN()).size(12.5));
                        }
                        ui.horizontal(|ui| {
                            if ui.add_enabled_ui(ok, |ui| primary_button(ui, "Save")).inner.clicked() {
                                save = true;
                            }
                            if secondary_button(ui, "Cancel").clicked() {
                                cancel = true;
                            }
                        });
                    });
                    if save {
                        self.label_note = None;
                        self.label_input.clear();
                        let f = self.my_food_edit.take().unwrap();
                        let name = f.name.clone();
                        self.save_my_food(f);
                        self.toast(format!("Saved {}. Recipes updated.", name), ctx);
                    } else if cancel {
                        self.my_food_edit = None;
                        self.label_note = None;
                    }
                    ui.add_space(8.0);
                }
                if self.lib.my_foods.is_empty() {
                    ui.label(RichText::new("No foods yet.").color(MUTED()));
                }
                let mut edit: Option<MyFood> = None;
                {
                    for f in &self.lib.my_foods {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&f.name).size(14.5).strong());
                                let mut also = if f.aliases.trim().is_empty() { String::new() } else { format!(" · also \"{}\"", f.aliases.trim()) };
                                if !f.source.is_empty() {
                                    also.push_str(&format!(" · from {}", f.source));
                                }
                                ui.label(
                                    RichText::new(format!(
                                        "{} ({:.0} g): {:.0} cal, {:.1} g protein, {:.1} g fat, {:.1} g carbs{}",
                                        f.serving, f.serving_g, f.per_serving.calories, f.per_serving.protein_g, f.per_serving.fat_g, f.per_serving.carbs_g, also
                                    ))
                                    .color(MUTED())
                                    .size(12.5),
                                );
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if link_button(ui, "Delete", 13.0).clicked() {
                                    delete = Some(f.id);
                                }
                                if link_button(ui, "Edit", 13.0).clicked() {
                                    edit = Some(f.clone());
                                }
                            });
                        });
                        ui.separator();
                    }
                }
                if edit.is_some() {
                    self.my_food_edit = edit;
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "Everything else comes from {} foods in the USDA FoodData Central (Foundation Foods, SR Legacy) and Health Canada's Canadian Nutrient File, built into the app.",
                        nutrition::food_count()
                    ))
                    .color(MUTED())
                    .size(12.0),
                );
              });
            });
        // Esc backs out of the form first, then closes the window
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.my_food_edit.is_some() {
                self.my_food_edit = None;
                self.label_note = None;
            } else {
                open = false;
            }
        }
        if let Some(id) = delete {
            let _ = self.store.snapshot(&self.lib, "before deleting a food");
            self.lib.my_foods.retain(|f| f.id != id);
            self.refresh_estimates();
            self.toast("Food deleted. Recipes updated.", ctx);
        }
        if !open {
            self.my_foods_open = false;
            self.my_food_edit = None;
            self.label_note = None;
        }
    }
}
