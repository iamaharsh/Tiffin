//! Sending recipes to health trackers.
//! Cronometer and similar services don't offer a public recipe-upload service for desktop apps,
//! so the app writes a ready-to-import file per recipe into a "tracker outbox" folder (estimated
//! format: per-serving custom food CSV plus the ingredient list for the tracker's recipe importer).

use crate::model::{now_secs, Nutrition, Recipe};
use std::path::PathBuf;

pub const SERVICES: &[&str] = &["Cronometer", "MyFitnessPal", "Other (JSON file)"];

pub fn default_folder(service: &str) -> PathBuf {
    crate::storage::documents_dir().join("Recipe Box Tracker Exports").join(service.split(' ').next().unwrap_or("Other"))
}

fn safe_name(s: &str) -> String {
    let n: String = s.chars().map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' { c } else { '_' }).collect();
    n.trim().chars().take(60).collect()
}

fn csv_escape(s: &str) -> String {
    if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() }
}

pub fn per_serving(r: &Recipe) -> Option<Nutrition> {
    r.nutrition.as_ref().map(|n| n.scaled(1.0 / r.servings_count()))
}

pub fn export(r: &Recipe, service: &str, folder: &str) -> Result<PathBuf, String> {
    let n = per_serving(r).ok_or("Calculate nutrition for this recipe first.")?;
    let dir = if folder.trim().is_empty() { default_folder(service) } else { PathBuf::from(folder) };
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let base = safe_name(&r.name);
    let serving = format!("1 serving (1/{} of recipe)", crate::ingredients::format_qty(r.servings_count() as f64));
    match service {
        "Cronometer" | "MyFitnessPal" => {
            let header = "Name,Serving Size,Energy (kcal),Protein (g),Carbs (g),Fat (g),Fiber (g),Sugars (g),Sodium (mg)";
            let row = format!(
                "{},{},{:.0},{:.1},{:.1},{:.1},{:.1},{:.1},{:.0}",
                csv_escape(&r.name), csv_escape(&serving), n.calories, n.protein_g, n.carbs_g, n.fat_g, n.fiber_g, n.sugar_g, n.sodium_mg
            );
            let csv = dir.join(format!("{}.csv", base));
            std::fs::write(&csv, format!("{}\n{}\n", header, row)).map_err(|e| e.to_string())?;
            // Ingredient list for the tracker's own "import recipe" box.
            let txt = format!("{}\nServings: {}\n\n{}\n", r.name, r.servings_count(), r.ingredients);
            std::fs::write(dir.join(format!("{} - ingredients.txt", base)), txt).map_err(|e| e.to_string())?;
            Ok(csv)
        }
        _ => {
            let v = serde_json::json!({
                "name": r.name,
                "servings": r.servings_count(),
                "per_serving": n,
                "ingredients": r.ingredient_lines(),
                "source": r.source_url,
                "exported": now_secs(),
            });
            let p = dir.join(format!("{}.json", base));
            std::fs::write(&p, serde_json::to_string_pretty(&v).unwrap()).map_err(|e| e.to_string())?;
            Ok(p)
        }
    }
}

pub fn service_url(service: &str) -> &'static str {
    match service {
        "Cronometer" => "https://cronometer.com/",
        "MyFitnessPal" => "https://www.myfitnesspal.com/",
        _ => "",
    }
}
