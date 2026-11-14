use super::recipes::white;
use super::widgets::*;
use super::{App, DupChoice, Review, Section};
use crate::importer;
use crate::ingredients::{check_step, parse_ingredient};
use crate::model;
use crate::nutrition;
use crate::rules;
use eframe::egui::{self, vec2, Align, Color32, Layout, Sense, Stroke};

fn card(ui: &mut egui::Ui, fill: Color32, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::default()
        .fill(fill)
        .stroke(Stroke::new(1.0, DIVIDER()))
        .corner_radius(4.0)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        });
}

fn status_dot(ui: &mut egui::Ui, ok: bool, conf: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
    if ok {
        ui.painter().circle_filled(r.center(), 5.0, OK_GREEN);
    } else {
        draw_icon(ui.painter(), Icon::Warning, r.center(), if conf < 0.5 { RED() } else { WARN() });
    }
}

impl App {
    // ---------------- Browser: import from the web or pasted text ----------------

    pub fn browser_page(&mut self, ui: &mut egui::Ui) {
        let mut go = false;
        egui::TopBottomPanel::top("btool").exact_height(48.0).frame(white()).show_inside(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(8.0);
                let w = ui.available_width() - 260.0;
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.import_url)
                        .hint_text(egui::RichText::new("Paste a recipe's web address, e.g. https://www.allrecipes.com/recipe/…").italics().color(MUTED()))
                        .font(font(15.0))
                        .desired_width(w)
                        .min_size(vec2(0.0, 36.0))
                        .margin(egui::Margin::symmetric(8, 8)),
                );
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    go = true;
                }
                if primary_button(ui, "  Import Recipe  ").clicked() {
                    go = true;
                }
                if secondary_button(ui, "Open in browser").clicked() && !self.import_url.trim().is_empty() {
                    crate::cooking::open_external(self.import_url.trim());
                }
            });
        });
        if go && !self.import_url.trim().is_empty() {
            let u = self.import_url.trim().to_string();
            self.start_fetch(&u, "Web page", None);
            self.import_url.clear();
        }
        egui::CentralPanel::default().frame(white()).show_inside(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::default().inner_margin(egui::Margin::symmetric(20, 14)).show(ui, |ui| self.browser_body(ui));
            });
        });
    }

    fn browser_body(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if !self.fetches.is_empty() || !self.review_queue.is_empty() {
            card(ui, ACCENT_SOFT(), |ui| {
                for f in &self.fetches {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(format!("Reading {}", f.url));
                    });
                }
                let mut open = None;
                for (i, rv) in self.review_queue.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&rv.recipe.name).strong());
                        ui.label(egui::RichText::new(&rv.origin).color(MUTED()).size(12.5));
                        if link_button(ui, "Review", 14.0).clicked() {
                            open = Some(i);
                        }
                    });
                }
                if let Some(i) = open {
                    let rv = self.review_queue.remove(i);
                    self.review = Some(rv);
                }
            });
            ui.add_space(12.0);
        }
        ui.label(egui::RichText::new("Import a recipe").size(19.0));
        ui.label(egui::RichText::new("Paste a web address above. Recipe Box reads the page's built-in recipe data first, then the tested rule for that site, then common recipe layouts, and finally the Ingredients/Directions headings. Anything it isn't sure about is flagged in the review step.").color(MUTED()).size(13.5));
        ui.add_space(14.0);
        section_head(ui, "Or paste recipe text", TEXT());
        ui.add(egui::TextEdit::multiline(&mut self.import_paste).desired_rows(7).desired_width(f32::INFINITY).hint_text("Title on the first line, then Ingredients and Directions. A web page's HTML works too."));
        ui.horizontal(|ui| {
            if primary_button(ui, "Read pasted recipe").clicked() && !self.import_paste.trim().is_empty() {
                let res = importer::import_text(&self.import_paste, &self.lib);
                let rv = Review::from_result(res, &self.lib, "Pasted text");
                self.queue_review(rv, &ctx);
                self.import_paste.clear();
            }
        });
        ui.add_space(20.0);

        // Site rules
        ui.horizontal(|ui| {
            section_head(ui, "Import rules for popular recipe sites", TEXT());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if secondary_button(ui, "Run rule tests").clicked() {
                    self.rule_tests = Some(rules::test_all(&self.lib.rule_overrides));
                }
            });
        });
        ui.label(egui::RichText::new("Each rule is tested against a sample page in that site's layout before release. When a site changes its layout, the rule is marked below and a rules update file replaces it (only rules that pass their test are accepted).").color(MUTED()).size(13.0));
        ui.add_space(6.0);
        let builtin = rules::builtin_rules();
        let mut all: Vec<rules::SiteRule> = builtin.iter().map(|b| self.lib.rule_overrides.iter().find(|o| o.domain == b.domain).cloned().unwrap_or_else(|| b.clone())).collect();
        for o in &self.lib.rule_overrides {
            if !all.iter().any(|a| a.domain == o.domain) {
                all.push(o.clone());
            }
        }
        egui::Grid::new("rules").striped(true).num_columns(5).spacing(vec2(18.0, 6.0)).show(ui, |ui| {
            for h in ["Site", "Rule", "Checked", "Last import", "Test"] {
                ui.label(egui::RichText::new(h).strong().size(13.5));
            }
            ui.end_row();
            for r in &all {
                ui.label(&r.domain);
                let over = self.lib.rule_overrides.iter().any(|o| o.domain == r.domain);
                ui.label(format!("v{}{}", r.version, if over { " (updated)" } else { "" }));
                ui.label(&r.verified);
                match self.lib.rule_health.iter().find(|h| h.domain == r.domain) {
                    Some(h) if h.needs_update => ui.label(egui::RichText::new("Needs update: layout changed").color(RED())),
                    Some(h) => ui.label(egui::RichText::new(&h.last_result).color(OK_GREEN)),
                    None => ui.label(egui::RichText::new("not used yet").color(MUTED())),
                };
                match self.rule_tests.as_ref().and_then(|t| t.iter().find(|t| t.domain == r.domain)) {
                    Some(t) if t.passed => ui.label(egui::RichText::new("Passed").color(OK_GREEN).strong()),
                    Some(t) => ui.label(egui::RichText::new(format!("Failed: {}", t.detail)).color(RED())),
                    None => ui.label(egui::RichText::new("—").color(MUTED())),
                };
                ui.end_row();
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label("Rules update file:");
            ui.add(egui::TextEdit::singleline(&mut self.rules_file).desired_width(300.0).hint_text("path to rules-update.json"));
            if secondary_button(ui, "Load").clicked() {
                let p = self.rules_file.trim().to_string();
                self.load_rules_file(&p, &ctx);
            }
            if !self.lib.settings.sync_folder.is_empty() && secondary_button(ui, "Check sync folder").clicked() {
                let p = std::path::Path::new(&self.lib.settings.sync_folder).join("rules-update.json");
                self.load_rules_file(&p.to_string_lossy(), &ctx);
            }
            if !self.lib.rule_overrides.is_empty() && secondary_button(ui, "Use built-in rules").clicked() {
                self.lib.rule_overrides.clear();
                self.touch();
            }
        });
        ui.add_space(20.0);
        section_head(ui, "Recipe inbox", TEXT());
        ui.label(egui::RichText::new(format!(
            "Claude or any other app can send recipes here: drop a web link, recipe text or recipe JSON into {} (or run recipe_box --import <file or link>). New recipes appear above for review.",
            crate::inbox::inbox_dir().display()
        )).size(13.5).color(MUTED()));
        if link_button(ui, "Set up sending from Claude…", 14.0).clicked() {
            self.open_settings(super::SettingsTab::Inbox);
        }
    }

    fn load_rules_file(&mut self, path: &str, ctx: &egui::Context) {
        match std::fs::read_to_string(path) {
            Ok(t) => match rules::load_update(&t) {
                Ok((ok, rejected)) => {
                    let n = ok.len();
                    for r in ok {
                        self.lib.rule_overrides.retain(|o| o.domain != r.domain);
                        self.lib.rule_health.retain(|h| h.domain != r.domain);
                        self.lib.rule_overrides.push(r);
                    }
                    self.touch();
                    self.rule_tests = Some(rules::test_all(&self.lib.rule_overrides));
                    let msg = if rejected.is_empty() { format!("Updated {} rule(s)", n) } else { format!("Updated {} rule(s); rejected: {}", n, rejected.join("; ")) };
                    self.toast(msg, ctx);
                }
                Err(e) => self.toast_err(e, ctx),
            },
            Err(e) => self.toast_err(format!("Can't open {}: {}", path, e), ctx),
        }
    }

    // ---------------- Review & cleanup ----------------

    pub fn review_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut save = false;
        let mut discard = false;
        let mut fix_all = false;
        let cats = self.lib.categories.clone();
        let short = self.lib.settings.unit_style_short;
        let Some(rv) = &mut self.review else { return };
        let flagged_ing = rv.ing_lines.iter().filter(|l| parse_ingredient(l).flagged()).count();
        let flagged_steps = rv.step_lines.iter().enumerate().filter(|(i, s)| check_step(s, if *i > 0 { Some(rv.step_lines[i - 1].as_str()) } else { None }).flagged()).count();
        egui::TopBottomPanel::top("rvtool").exact_height(48.0).frame(white()).show_inside(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(12.0);
                ui.label(egui::RichText::new(if rv.existing_id.is_some() { "Review & Tidy" } else { "Review Import" }).font(label(24.0)));
                ui.label(egui::RichText::new(&rv.origin).color(MUTED()).size(13.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(12.0);
                    let label = if rv.existing_id.is_some() {
                        "  Save  "
                    } else if rv.duplicate.is_some() && rv.dup_choice == DupChoice::Merge {
                        "  Merge into Library  "
                    } else {
                        "  Save to Library  "
                    };
                    if primary_button(ui, label).clicked() {
                        save = true;
                    }
                    if secondary_button(ui, if rv.existing_id.is_some() { "Cancel" } else { "Discard" }).clicked() {
                        discard = true;
                    }
                    if ui
                        .add(egui::Button::new(egui::RichText::new("Fix all formatting").size(14.5).color(ACCENT_DARK)).min_size(vec2(0.0, 30.0)))
                        .on_hover_text("Standardise amounts and units, remove clutter and numbering, fix capitals and broken steps — all at once")
                        .clicked()
                    {
                        fix_all = true;
                    }
                });
            });
        });
        egui::CentralPanel::default().frame(white()).show_inside(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::default().inner_margin(egui::Margin::symmetric(20, 14)).show(ui, |ui| {
                    let w = ui.available_width();
                    // summary
                    let total_flags = flagged_ing + flagged_steps + rv.field_issues.len();
                    card(ui, if total_flags == 0 { tone(Color32::from_rgb(238, 248, 240), Color32::from_rgb(30, 52, 36)) } else { WARN_BG() }, |ui| {
                        ui.horizontal(|ui| {
                            status_dot(ui, total_flags == 0, 0.6);
                            let msg = if total_flags == 0 {
                                "Everything was read confidently.".to_string()
                            } else {
                                {
                                    let pl = |n: usize, one: &str, many: &str| format!("{} {}", n, if n == 1 { one } else { many });
                                    let mut parts = vec![];
                                    if flagged_ing > 0 { parts.push(pl(flagged_ing, "ingredient line", "ingredient lines")); }
                                    if flagged_steps > 0 { parts.push(pl(flagged_steps, "step", "steps")); }
                                    if !rv.field_issues.is_empty() { parts.push(pl(rv.field_issues.len(), "other item", "other items")); }
                                    let total = flagged_ing + flagged_steps + rv.field_issues.len();
                                    let list = match parts.len() { 1 => parts[0].clone(), 2 => format!("{} and {}", parts[0], parts[1]), _ => format!("{}, {} and {}", parts[0], parts[1], parts[2]) };
                                    format!("{} {} a quick look.", list, if total == 1 { "needs" } else { "need" })
                                }
                            };
                            ui.label(egui::RichText::new(msg).size(15.0));
                        });
                        if !rv.method.is_empty() {
                            ui.label(egui::RichText::new(format!("Read using: {}", rv.method)).size(13.0));
                        }
                        for (m, o) in &rv.tried {
                            ui.label(egui::RichText::new(format!("• {} — {}", m, o)).size(12.0).color(MUTED()));
                        }
                        if rv.rule_worked == Some(false) {
                            ui.label(egui::RichText::new(format!("The import rule for {} found nothing: the site's layout has probably changed. It's marked for an update.", rv.rule_domain.clone().unwrap_or_default())).size(12.5).color(RED()));
                        }
                        for f in &rv.field_issues {
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                                draw_icon(ui.painter(), Icon::Warning, ir.center(), WARN());
                                ui.label(egui::RichText::new(f).size(13.0).color(WARN()));
                            });
                        }
                    });
                    ui.add_space(10.0);
                    if let Some(d) = &rv.duplicate {
                        card(ui, ACCENT_SOFT(), |ui| {
                            ui.label(egui::RichText::new(format!("Already in your library: “{}”", d.name)).size(15.0).strong());
                            ui.label(egui::RichText::new(format!("{} ({}% match)", d.reason, (d.score * 100.0).round())).size(12.5).color(MUTED()));
                            ui.radio_value(&mut rv.dup_choice, DupChoice::Merge, "Merge into it — keeps your favorite, rating, collections and notes, fills in anything missing");
                            ui.radio_value(&mut rv.dup_choice, DupChoice::KeepBoth, "Keep both as separate recipes");
                        });
                        ui.add_space(10.0);
                    }
                    if !rv.changes.is_empty() {
                        card(ui, tone(Color32::from_rgb(238, 248, 240), Color32::from_rgb(30, 52, 36)), |ui| {
                            ui.label(egui::RichText::new("Fixed in one pass:").strong());
                            for c in &rv.changes {
                                ui.horizontal(|ui| {
                                    let (ir, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                                    draw_icon(ui.painter(), Icon::Check, ir.center(), OK_GREEN);
                                    ui.label(egui::RichText::new(c).size(13.0));
                                });
                            }
                        });
                        ui.add_space(10.0);
                    }
                    // fields
                    let field = |ui: &mut egui::Ui, label: &str, v: &mut String, width: f32| {
                        ui.add_sized(vec2(64.0, 24.0), egui::Label::new(label));
                        ui.add(egui::TextEdit::singleline(v).desired_width(width).font(font(15.0)));
                    };
                    ui.horizontal(|ui| {
                        field(ui, "Title", &mut rv.recipe.name, (w - 330.0).max(200.0));
                        field(ui, "Servings", &mut rv.recipe.servings, 140.0);
                    });
                    ui.horizontal(|ui| {
                        field(ui, "Prep", &mut rv.recipe.prep_time, 120.0);
                        field(ui, "Cook", &mut rv.recipe.cook_time, 120.0);
                        field(ui, "Total", &mut rv.recipe.total_time, 120.0);
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Categories:");
                        let is_cuisine = |c: &String| c.split('/').next().map(|t| t.eq_ignore_ascii_case("cuisines")).unwrap_or(false);
                        let chosen: Vec<String> = cats.iter().filter(|c| is_cuisine(c) && rv.recipe.categories.contains(*c)).map(|c| c.rsplit('/').next().unwrap_or(c).to_string()).collect();
                        let mut toggle = |ui: &mut egui::Ui, c: &String, text: String| {
                            let mut on = rv.recipe.categories.contains(c);
                            if ui.checkbox(&mut on, text).changed() {
                                if on {
                                    rv.recipe.categories.push(c.clone());
                                } else {
                                    rv.recipe.categories.retain(|x| x != c);
                                }
                            }
                        };
                        for c in cats.iter().filter(|c| !is_cuisine(c)) {
                            toggle(ui, c, c.replace('/', " › "));
                        }
                        if cats.iter().any(|c| is_cuisine(c)) {
                            egui::ComboBox::from_id_salt("cuisine-pick")
                                .selected_text(format!("Cuisine: {}", if chosen.is_empty() { "none".to_string() } else { chosen.join(", ") }))
                                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                                .height(320.0)
                                .show_ui(ui, |ui| {
                                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                                    for c in cats.iter().filter(|c| is_cuisine(c)) {
                                        let text = if c.contains('/') { c.rsplit('/').next().unwrap_or(c).to_string() } else { "Any cuisine (top level)".to_string() };
                                        toggle(ui, c, text);
                                    }
                                });
                            });
                        }
                    });
                    ui.add_space(10.0);
                    ui.checkbox(&mut rv.only_flagged, "Show only lines that need a look");
                    ui.add_space(6.0);
                    // ingredients
                    section_head(ui, &format!("Ingredients ({})", rv.ing_lines.len()), TEXT());
                    ui.label(egui::RichText::new("Each line is split into amount · unit · ingredient · preparation. Edit the text and the split updates as you type.").size(12.5).color(MUTED()));
                    ui.add_space(4.0);
                    let mut remove = None;
                    for i in 0..rv.ing_lines.len() {
                        let p = parse_ingredient(&rv.ing_lines[i]);
                        if rv.only_flagged && !p.flagged() {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            status_dot(ui, !p.flagged(), p.confidence);
                            ui.add(egui::TextEdit::singleline(&mut rv.ing_lines[i]).desired_width(w * 0.46).font(font(14.5)));
                            let parsed = if p.is_heading {
                                "section heading".to_string()
                            } else {
                                format!(
                                    "{} · {} · {}{}",
                                    if p.qty_text().is_empty() { "—".into() } else { p.qty_text() },
                                    if p.unit_text().is_empty() { "—".into() } else { p.unit_text() },
                                    if p.name.is_empty() { "?".into() } else { p.name.clone() },
                                    if p.prep.is_empty() { String::new() } else { format!(" · {}", p.prep) }
                                )
                            };
                            ui.label(egui::RichText::new(parsed).size(12.5).color(gray(110)));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_button(ui, Icon::Close, "Remove line").clicked() {
                                    remove = Some(i);
                                }
                            });
                        });
                        if p.flagged() {
                            ui.horizontal(|ui| {
                                ui.add_space(26.0);
                                ui.label(egui::RichText::new(p.issues.join(" · ")).size(12.5).color(WARN()));
                            });
                        }
                    }
                    if let Some(i) = remove {
                        rv.ing_lines.remove(i);
                    }
                    if link_button(ui, "+ Add ingredient", 14.0).clicked() {
                        rv.ing_lines.push(String::new());
                    }
                    ui.add_space(14.0);
                    // steps
                    section_head(ui, &format!("Directions ({} steps)", rv.step_lines.len()), TEXT());
                    ui.add_space(4.0);
                    let mut remove = None;
                    let mut join = None;
                    for i in 0..rv.step_lines.len() {
                        let prev = if i > 0 { Some(rv.step_lines[i - 1].clone()) } else { None };
                        let rep = check_step(&rv.step_lines[i], prev.as_deref());
                        if rv.only_flagged && !rep.flagged() {
                            continue;
                        }
                        ui.horizontal_top(|ui| {
                            status_dot(ui, !rep.flagged(), rep.confidence);
                            ui.label(egui::RichText::new(format!("{}.", i + 1)).size(14.5).strong());
                            ui.add(egui::TextEdit::multiline(&mut rv.step_lines[i]).desired_width(w - 120.0).desired_rows(2).font(font(14.5)));
                            ui.vertical(|ui| {
                                if icon_button(ui, Icon::Close, "Remove step").clicked() {
                                    remove = Some(i);
                                }
                                if i > 0 && icon_button(ui, Icon::JoinUp, "Join with the previous step").clicked() {
                                    join = Some(i);
                                }
                            });
                        });
                        if rep.flagged() {
                            ui.horizontal(|ui| {
                                ui.add_space(26.0);
                                ui.label(egui::RichText::new(rep.issues.join(" · ")).size(12.5).color(WARN()));
                            });
                        }
                        ui.add_space(4.0);
                    }
                    if let Some(i) = join {
                        let s = rv.step_lines.remove(i);
                        rv.step_lines[i - 1].push(' ');
                        rv.step_lines[i - 1].push_str(&s);
                    } else if let Some(i) = remove {
                        rv.step_lines.remove(i);
                    }
                    if link_button(ui, "+ Add step", 14.0).clicked() {
                        rv.step_lines.push(String::new());
                    }
                    ui.add_space(14.0);
                    section_head(ui, "Notes", TEXT());
                    ui.add(egui::TextEdit::multiline(&mut rv.recipe.notes).desired_width(w).desired_rows(2));
                });
            });
        });

        if fix_all {
            if let Some(rv) = &mut self.review {
                rv.sync_text();
                rv.changes = importer::tidy_recipe(&mut rv.recipe, short);
                rv.ing_lines = rv.recipe.ingredient_lines().iter().map(|s| s.to_string()).collect();
                rv.step_lines = rv.recipe.steps();
            }
        }
        if discard {
            self.review = self.review_queue.pop();
            return;
        }
        if save {
            let mut rv = self.review.take().unwrap();
            rv.sync_text();
            let mut r = rv.recipe.clone();
            r.review_flags = importer::review_summary(&r);
            if r.name.trim().is_empty() {
                r.name = "Untitled Recipe".into();
            }
            if !r.nutrition_edited {
                r.nutrition = Some(nutrition::calculate(&r).total);
            }
            // Use the page's own picture as the photo (downloaded in the background).
            if r.photo.is_empty() && !rv.image_url.is_empty() && !self.store.read_only {
                let name = crate::storage::photo_name(&r.name.to_lowercase().replace(' ', "-"));
                let dir = crate::storage::photos_dir(&self.store.dir);
                let url = rv.image_url.clone();
                let file = name.clone();
                std::thread::spawn(move || {
                    if let Ok(bytes) = importer::fetch_bytes(&url) {
                        let _ = crate::storage::write_photo(&bytes, &dir, &file);
                    }
                });
                r.photo = name;
            }
            let _ = self.store.snapshot(&self.lib, "before import");
            if let Some(id) = rv.existing_id {
                if let Some(e) = self.lib.recipe_mut(id) {
                    *e = r;
                }
                self.save_recipe_changes(id);
                self.toast("Saved", &ctx);
            } else if let (Some(d), DupChoice::Merge) = (&rv.duplicate, rv.dup_choice) {
                let id = d.id;
                let name = d.name.clone();
                let changes = match self.lib.recipe_mut(id) {
                    Some(e) => {
                        let ch = importer::merge_into(e, &r);
                        if e.review_flags.is_empty() {
                            e.review_flags = importer::review_summary(e);
                        }
                        ch
                    }
                    None => vec![],
                };
                self.save_recipe_changes(id);
                self.toast(format!("Merged into “{}”: {}", name, changes.join("; ")), &ctx);
                self.section = Section::Recipes;
                self.open_recipe = Some(id);
            } else {
                let id = self.lib.add_recipe(r);
                self.save_recipe_changes(id);
                self.toast("Saved to your library", &ctx);
                self.section = Section::Recipes;
                self.open_recipe = Some(id);
            }
            let _ = model::now_secs();
            self.review = if self.review_queue.is_empty() { None } else { Some(self.review_queue.remove(0)) };
        }
    }
}
