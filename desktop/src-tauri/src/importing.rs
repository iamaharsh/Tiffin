//! Importing commands that need the desktop (fetching web pages and photos, the inbox folder,
//! site-rules sync). Everything else about importing is shared, in tiffin_commands::importing.

use crate::{mutate, touched, Shared, GONE};
use recipe_box::importer;
use recipe_box::inbox::{self, InboxItem};
use recipe_box::{nutrition, rules, storage};
use serde::Serialize;
use tiffin_commands::importing::{dup_of, from_html, load_rules, review_of, web_url, Review};

async fn fetch(url: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || importer::fetch(&url)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub(crate) async fn import_url(state: tauri::State<'_, Shared>, url: String) -> Result<Review, String> {
    let url = web_url(&url)?;
    let html = fetch(url.clone()).await.map_err(|e| format!("Couldn't read {url}: {e}"))?;
    Ok(from_html(&state, &html, &url, "Web page"))
}

#[derive(Serialize)]
pub(crate) struct Saved {
    id: u64,
    message: String,
}

#[tauri::command]
pub(crate) fn save_review(state: tauri::State<Shared>, mut review: Review) -> Result<Saved, String> {
    review.sync_text();
    mutate(&state, |st| {
        let mut r = review.recipe.clone();
        r.review_flags = importer::review_summary(&r);
        if r.name.trim().is_empty() {
            r.name = "Untitled Recipe".into();
        }
        if !r.nutrition_edited {
            r.nutrition = Some(nutrition::calculate(&r).total);
        }
        // The page's own picture becomes the photo, downloaded in the background.
        if r.photo.is_empty() && crate::web_address(&review.image_url) {
            let name = storage::photo_name(&r.name.to_lowercase().replace(' ', "-"));
            let dir = storage::photos_dir(&st.store.dir);
            let (url, file) = (review.image_url.clone(), name.clone());
            std::thread::spawn(move || {
                if let Ok(bytes) = importer::fetch_bytes(&url) {
                    let _ = storage::write_photo(&bytes, &dir, &file);
                }
            });
            r.photo = name;
        }
        st.store.snapshot(&st.lib, "before import")?;
        let set = st.lib.settings.clone();
        if let Some(id) = review.existing_id {
            let e = st.lib.recipe_mut(id).ok_or(GONE)?;
            *e = r;
            touched(e, &set);
            return Ok(Saved { id, message: "Saved".into() });
        }
        if let (Some(d), true) = (&review.duplicate, review.merge) {
            if let Some(e) = st.lib.recipe_mut(d.id) {
                let changes = importer::merge_into(e, &r);
                if e.review_flags.is_empty() {
                    e.review_flags = importer::review_summary(e);
                }
                touched(e, &set);
                let what = if changes.is_empty() { "nothing new to add".to_string() } else { changes.join("; ") };
                return Ok(Saved { id: d.id, message: format!("Merged into “{}”: {}", d.name, what) });
            }
        }
        touched(&mut r, &set);
        Ok(Saved { id: st.lib.add_recipe(r), message: "Saved to your library".into() })
    })
}

#[derive(Serialize, Default)]
pub(crate) struct Inbox {
    reviews: Vec<Review>,
    notes: Vec<String>,
}

/// Pick up anything dropped in the inbox folder (by Claude, `--import`, or by hand). While the
/// library can't be changed (damaged or newer), the files stay where they are.
#[tauri::command]
pub(crate) async fn take_inbox(state: tauri::State<'_, Shared>) -> Result<Inbox, String> {
    // Locked (damaged or newer library): leave the files where they are until the problem is gone (D-06).
    let locked = state.lock().unwrap().store.problem.is_some();
    if locked {
        return Ok(Inbox::default());
    }
    let items = tauri::async_runtime::spawn_blocking(inbox::take_waiting).await.map_err(|e| e.to_string())?;
    let mut out = Inbox::default();
    for (name, item) in items {
        let origin = format!("Inbox: {name}");
        match item {
            InboxItem::Url(u) => match web_url(&u) {
                Ok(u) => match fetch(u.clone()).await {
                    Ok(html) => out.reviews.push(from_html(&state, &html, &u, &origin)),
                    Err(e) => out.notes.push(format!("{u}: {e}")),
                },
                Err(e) => out.notes.push(format!("{name}: {e}")),
            },
            InboxItem::Html { html, url } => out.reviews.push(from_html(&state, &html, &url, &origin)),
            InboxItem::Text(t) => {
                let s = state.lock().unwrap();
                let (body, extra) = t.split_once('\u{1}').map_or((t.as_str(), None), |(a, b)| (a, Some(b)));
                let mut rv = review_of(importer::import_text(body, &s.lib), &s.lib, &origin);
                if let Some(e) = extra {
                    importer::apply_extra(&mut rv.recipe, e);
                    rv.duplicate = dup_of(&s.lib, &rv.recipe);
                }
                out.reviews.push(rv);
            }
            InboxItem::Food(f) => {
                let food = f.name.clone();
                // the same gate the form uses: no calories or a negative value never reaches My Foods
                if let Err(p) = recipe_box::foods::check_food(&f) {
                    out.notes.push(format!("{food}: {}", p.message));
                    continue;
                }
                match mutate(&state, |st| {
                    nutrition::save_my_food_from_file(&mut st.lib, f);
                    Ok(())
                }) {
                    Ok(()) => out.notes.push(format!("Added {food} to My Foods. Recipes updated.")),
                    Err(e) => out.notes.push(format!("{food}: {e}")),
                }
            }
        }
    }
    Ok(out)
}

#[derive(Serialize)]
pub(crate) struct RuleRow {
    domain: String,
    name: String,
    version: u32,
    updated: bool,
    verified: String,
    last_import: Option<String>,
    needs_update: bool,
    /// (passed, detail) when the tests were run
    test: Option<(bool, String)>,
}

#[derive(Serialize)]
pub(crate) struct RulesOverview {
    rules: Vec<RuleRow>,
    updated_any: bool,
    inbox: String,
}

#[tauri::command]
pub(crate) fn rules_overview(state: tauri::State<Shared>, test: bool) -> RulesOverview {
    let s = state.lock().unwrap();
    let lib = &s.lib;
    let mut all: Vec<rules::SiteRule> = rules::builtin_rules()
        .into_iter()
        .map(|b| lib.rule_overrides.iter().find(|o| o.domain == b.domain).cloned().unwrap_or(b))
        .collect();
    for o in &lib.rule_overrides {
        if !all.iter().any(|a| a.domain == o.domain) {
            all.push(o.clone());
        }
    }
    let tests = if test { rules::test_all(&lib.rule_overrides) } else { vec![] };
    let rules = all
        .into_iter()
        .map(|r| {
            let h = lib.rule_health.iter().find(|h| h.domain == r.domain);
            RuleRow {
                updated: lib.rule_overrides.iter().any(|o| o.domain == r.domain),
                last_import: h.map(|h| h.last_result.clone()),
                needs_update: h.is_some_and(|h| h.needs_update),
                test: tests.iter().find(|t| t.domain == r.domain).map(|t| (t.passed, t.detail.clone())),
                domain: r.domain,
                name: r.name,
                version: r.version,
                verified: r.verified,
            }
        })
        .collect();
    RulesOverview { rules, updated_any: !lib.rule_overrides.is_empty(), inbox: inbox::inbox_dir().display().to_string() }
}

/// Load rules-update.json from the sync folder, if one is set.
#[tauri::command]
pub(crate) fn rules_from_sync(state: tauri::State<Shared>) -> Result<String, String> {
    let folder = state.lock().unwrap().lib.settings.sync_folder.clone();
    if folder.trim().is_empty() {
        return Err("No sync folder is set up (Settings › Sync).".into());
    }
    let p = std::path::Path::new(&folder).join("rules-update.json");
    let text = std::fs::read_to_string(&p).map_err(|_| format!("There's no rules-update.json in {folder}."))?;
    load_rules(&state, text)
}
