//! The journal: diary month files (`journal/YYYY-MM.json`) and the profile (`journal/profile.json`)
//! kept beside the library. Tracker data never goes into library.json, so a diary change never
//! rewrites the recipes and a recipe change never rewrites the diary.

use crate::model::{MealType, Nutrients};
use crate::storage;
use crate::tracker::day::is_month_key;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// The number that decides whether a month file or profile.json is too new for this build. Bump it
/// only for a change an older build would lose when it re-saves one of these files (for example a
/// new kind of record in month files), exactly as `LIBRARY_FORMAT` does for the library.
pub const JOURNAL_FORMAT: u32 = 1;

/// Where a diary entry's food came from. Recipes are referenced by uid, never by numeric id.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
pub enum FoodRef {
    /// A food in the bundled database, by its key.
    Bundled(String),
    /// One of the user's My Foods, by name.
    MyFood(String),
    /// An Open Food Facts product, by barcode.
    Off(String),
    /// One of the user's recipes, by uid.
    Recipe(String),
    /// Typed in on the spot.
    #[default]
    Custom,
}

/// One logged food. The nutrition is frozen at log time: later edits to a recipe, My Food or the
/// database never change an entry that is already in the diary.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(default)]
pub struct DiaryEntry {
    pub uid: String,
    /// A valid `YYYY-MM-DD` day (see `Day::parse`), the local day the food was eaten.
    pub day: String,
    pub slot: MealType,
    pub logged_at: u64,
    pub modified: u64,
    /// Set when the entry is deleted, so a deletion survives a sync merge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<u64>,
    pub name: String,
    pub source: FoodRef,
    /// Grams eaten, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grams: Option<f32>,
    pub amount: f32,
    pub unit: String,
    /// The nutrition the entry was logged with: per 100 g when `per_100g`, otherwise for the whole amount.
    pub basis: Nutrients,
    pub per_100g: bool,
}

/// One month's diary. Month files will gain exercise and body records the same way, with a `JOURNAL_FORMAT` bump.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct JournalMonth {
    pub format: u32,
    /// `YYYY-MM`
    pub month: String,
    pub entries: Vec<DiaryEntry>,
}

impl Default for JournalMonth {
    fn default() -> Self {
        JournalMonth { format: JOURNAL_FORMAT, month: String::new(), entries: vec![] }
    }
}

/// The user's body details and targets. Only the format for now; the goal engine fills it in.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Profile {
    pub format: u32,
}

impl Default for Profile {
    fn default() -> Self {
        Profile { format: JOURNAL_FORMAT }
    }
}

/// The journal folder inside a data folder.
pub fn journal_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("journal")
}

/// Month files are read when first asked for and written when changed.
pub struct Journal {
    dir: PathBuf,
    months: BTreeMap<String, JournalMonth>,
    dirty: BTreeSet<String>,
    profile: Option<Profile>,
    profile_dirty: bool,
}

impl Journal {
    /// A journal over a folder. Reads nothing.
    pub fn open(dir: PathBuf) -> Journal {
        Journal { dir, months: BTreeMap::new(), dirty: BTreeSet::new(), profile: None, profile_dirty: false }
    }

    fn path(&self, key: &str) -> PathBuf {
        self.dir.join(format!("{key}.json"))
    }

    fn load<T: serde::de::DeserializeOwned>(&self, key: &str, fresh: T) -> Result<T, String> {
        match fs::read(self.path(key)) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| format!("Can't read {key}.json: {e}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(fresh),
            Err(e) => Err(format!("Can't read {key}.json: {e}")),
        }
    }

    fn ensure_month(&mut self, m: &str) -> Result<(), String> {
        if !is_month_key(m) {
            return Err(format!("\"{m}\" isn't a valid month (use YYYY-MM)."));
        }
        if !self.months.contains_key(m) {
            let month = self.load(m, JournalMonth { month: m.into(), ..Default::default() })?;
            self.months.insert(m.into(), month);
        }
        Ok(())
    }

    /// One month for reading; an empty month when there is no file yet.
    pub fn month(&mut self, m: &str) -> Result<&JournalMonth, String> {
        self.ensure_month(m)?;
        Ok(&self.months[m])
    }

    /// One month for changing. It is marked changed and written by the next [`Journal::save_dirty`].
    pub fn month_mut(&mut self, m: &str) -> Result<&mut JournalMonth, String> {
        self.ensure_month(m)?;
        self.dirty.insert(m.into());
        Ok(self.months.get_mut(m).unwrap())
    }

    /// The profile for changing; marked changed.
    pub fn profile_mut(&mut self) -> Result<&mut Profile, String> {
        if self.profile.is_none() {
            self.profile = Some(self.load("profile", Profile::default())?);
        }
        self.profile_dirty = true;
        Ok(self.profile.as_mut().unwrap())
    }

    /// Write every changed month and the profile (atomically, keeping a `.bak` of the file replaced).
    pub fn save_dirty(&mut self) -> Result<(), String> {
        for m in std::mem::take(&mut self.dirty) {
            let text = serde_json::to_string_pretty(&self.months[&m]).map_err(|e| e.to_string())?;
            storage::write_atomic(&self.path(&m), text.as_bytes(), true)?;
        }
        if self.profile_dirty {
            let text = serde_json::to_string_pretty(self.profile.as_ref().unwrap()).map_err(|e| e.to_string())?;
            storage::write_atomic(&self.path("profile"), text.as_bytes(), true)?;
            self.profile_dirty = false;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_file_round_trip_and_bak() {
        let d = std::env::temp_dir().join(format!("rb-journal-roundtrip-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let mut j = Journal::open(d.clone());
        let e = DiaryEntry { day: "2026-01-31".into(), name: "Oat porridge".into(), basis: Nutrients { calories: Some(150.0), ..Default::default() }, ..Default::default() };
        j.month_mut("2026-01").unwrap().entries.push(e.clone());
        j.save_dirty().unwrap();
        assert!(d.join("2026-01.json").exists() && !d.join("2026-02.json").exists());
        let mut again = Journal::open(d.clone());
        let back = again.month("2026-01").unwrap();
        assert_eq!(back.entries, vec![e.clone()]);
        assert_eq!(back.entries[0].basis.sugar_g, None);
        assert!(!fs::read_to_string(d.join("2026-01.json")).unwrap().contains("null"));
        assert!(!d.join("2026-01.json.bak").exists(), "the first write has nothing to keep");
        again.month_mut("2026-01").unwrap().entries.push(DiaryEntry { name: "Tea".into(), ..e });
        again.save_dirty().unwrap();
        assert!(d.join("2026-01.json.bak").exists());
        assert!(Journal::open(d.clone()).month("../x").is_err());
        let _ = fs::remove_dir_all(&d);
    }
}
