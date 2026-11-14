//! Saving, history snapshots (rollback), one-file backup/restore and folder sync.
//!
//! The library lives in the user's own data folder (not the install folder), so updates and
//! reinstalls never touch it. Every save is atomic (write temp file, then rename) and a snapshot
//! is taken before risky operations and at most every SNAPSHOT_MIN_GAP seconds.

use crate::model::{now_secs, Library, Recipe, APP_VERSION};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const SNAPSHOT_MIN_GAP: u64 = 600;
/// Periodic sync interval (original sync service: static 300 set in 0x060003a2, used ×1000 ms
/// by the timer built in 0x06000386). The 120 s timers in 0x060005c6 belong to another component.
pub const AUTO_SYNC_SECS: f64 = 300.0;
/// Retry back-off base and cap (original: 0x060003a2 sets 5 and 600).
pub const SYNC_RETRY_BASE_SECS: f64 = 5.0;
pub const SYNC_RETRY_MAX_SECS: f64 = 600.0;
/// Delay after a reconnect (original: 0x0600039c calls the scheduler with 1).
pub const SYNC_RECONNECT_SECS: f64 = 1.0;

/// Seconds before retry number `failures` (original 0x0600039d: base × (n+1)², capped).
pub fn sync_retry_delay(failures: u32) -> f64 {
    (SYNC_RETRY_BASE_SECS * ((failures as f64) + 1.0).powi(2)).min(SYNC_RETRY_MAX_SECS)
}
/// "Remind me later" for updates (original: 0x060012a6, TimeSpan.FromDays(7)).
pub const UPDATE_REMIND_DAYS: u64 = 7;
pub const BACKUP_EXT: &str = "recipebox";
pub const SYNC_FILE: &str = "recipe-box-sync.json";

pub fn data_dir() -> PathBuf {
    let base = std::env::var("APPDATA")
        .or_else(|_| std::env::var("XDG_DATA_HOME"))
        .or_else(|_| std::env::var("HOME").map(|h| format!("{}/.local/share", h)))
        .unwrap_or_else(|_| ".".into());
    PathBuf::from(base).join("RecipeBox")
}

pub fn documents_dir() -> PathBuf {
    let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("Documents")
}

pub fn backups_dir() -> PathBuf {
    documents_dir().join("Recipe Box Backups")
}

fn library_path(dir: &Path) -> PathBuf {
    dir.join("library.json")
}
fn history_dir(dir: &Path) -> PathBuf {
    dir.join("history")
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    if path.exists() {
        let _ = fs::copy(path, path.with_extension("json.bak"));
    }
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

pub struct Store {
    pub dir: PathBuf,
    pub read_only: bool,
    last_snapshot: u64,
}

impl Store {
    pub fn new(dir: PathBuf, read_only: bool) -> Store {
        Store { dir, read_only, last_snapshot: 0 }
    }

    /// Load the library; falls back to the last good copy if the main file is damaged.
    pub fn load(&mut self) -> Option<Library> {
        for p in [library_path(&self.dir), library_path(&self.dir).with_extension("json.bak")] {
            if let Ok(t) = fs::read_to_string(&p) {
                if let Ok(mut lib) = serde_json::from_str::<Library>(&t) {
                    if lib.app_version != APP_VERSION && !self.read_only {
                        // Protect the library across app updates: keep a snapshot of the old one.
                        let _ = self.snapshot(&lib, &format!("before update from {}", lib.app_version));
                        lib.app_version = APP_VERSION.into();
                    }
                    return Some(lib);
                }
            }
        }
        None
    }

    pub fn save(&mut self, lib: &Library) -> Result<(), String> {
        if self.read_only {
            return Ok(());
        }
        let text = serde_json::to_string_pretty(lib).map_err(|e| e.to_string())?;
        write_atomic(&library_path(&self.dir), &text)?;
        if now_secs().saturating_sub(self.last_snapshot) > SNAPSHOT_MIN_GAP {
            self.snapshot(lib, "automatic")?;
        }
        Ok(())
    }

    pub fn snapshot(&mut self, lib: &Library, reason: &str) -> Result<(), String> {
        if self.read_only {
            return Ok(());
        }
        let t = now_secs();
        self.last_snapshot = t;
        let snap = Snapshot { taken: t, reason: reason.into(), library: lib.clone() };
        let text = serde_json::to_string(&snap).map_err(|e| e.to_string())?;
        let dir = history_dir(&self.dir);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        write_atomic(&dir.join(format!("snapshot-{}.json", t)), &text)?;
        self.prune(lib.settings.snapshots_to_keep.max(5));
        Ok(())
    }

    /// A snapshot, unless one was taken in the last `within` seconds (for small, frequent
    /// changes such as ticking off a shopping list one item at a time).
    pub fn snapshot_unless_recent(&mut self, lib: &Library, reason: &str, within: u64) -> Result<(), String> {
        if now_secs().saturating_sub(self.last_snapshot) < within {
            return Ok(());
        }
        self.snapshot(lib, reason)
    }

    fn prune(&self, keep: usize) {
        let mut list = self.snapshots();
        if list.len() > keep {
            list.sort_by_key(|s| s.taken);
            for s in &list[..list.len() - keep] {
                let _ = fs::remove_file(&s.path);
            }
        }
    }

    pub fn snapshots(&self) -> Vec<SnapshotInfo> {
        let mut out = vec![];
        let Ok(rd) = fs::read_dir(history_dir(&self.dir)) else { return out };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "json").unwrap_or(false) {
                if let Ok(t) = fs::read_to_string(&p) {
                    if let Ok(s) = serde_json::from_str::<Snapshot>(&t) {
                        out.push(SnapshotInfo {
                            path: p,
                            taken: s.taken,
                            reason: s.reason,
                            recipes: s.library.recipes.iter().filter(|r| !r.in_trash).count(),
                            favorites: s.library.recipes.iter().filter(|r| r.favorite).count(),
                        });
                    }
                }
            }
        }
        out.sort_by(|a, b| b.taken.cmp(&a.taken));
        out
    }
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    taken: u64,
    reason: String,
    library: Library,
}

#[derive(Clone, Debug)]
pub struct SnapshotInfo {
    pub path: PathBuf,
    pub taken: u64,
    pub reason: String,
    pub recipes: usize,
    pub favorites: usize,
}

pub fn load_snapshot(path: &Path) -> Result<Library, String> {
    let t = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let s: Snapshot = serde_json::from_str(&t).map_err(|e| e.to_string())?;
    Ok(s.library)
}

// ---------------- backup / restore ----------------

#[derive(Serialize, Deserialize)]
pub struct BackupFile {
    pub kind: String,
    pub app_version: String,
    pub created: u64,
    pub device: String,
    pub library: Library,
    /// Recipe photos (file name → base64 JPEG), so one file restores everything.
    #[serde(default)]
    pub photos: std::collections::BTreeMap<String, String>,
}

// ---------------- recipe photos ----------------

pub const PHOTO_MAX_SIDE: u32 = 1200;

pub fn photos_dir(store_dir: &Path) -> PathBuf {
    store_dir.join("photos")
}

/// Turn any picture (JPEG, PNG, WebP, GIF, BMP) into a JPEG of at most 1200 px in the photos folder.
pub fn photo_name(stem: &str) -> String {
    let safe: String = stem.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(40).collect();
    format!("{}-{}.jpg", if safe.is_empty() { "photo".to_string() } else { safe }, now_secs())
}

pub fn save_photo_bytes(bytes: &[u8], photos: &Path, stem: &str) -> Result<String, String> {
    let name = photo_name(stem);
    write_photo(bytes, photos, &name)?;
    Ok(name)
}

/// JPEG quality for saved photos (original: 0x060005f6, `QualityLevel = 90`).
pub const PHOTO_JPEG_QUALITY: u8 = 90;

/// Scale factor and new size (original 0x060005f3). Fit mode: max ÷ longer side; fill mode:
/// max ÷ shorter side. Only shrinks (factor < 1), sizes rounded.
pub fn photo_scale(fill: bool, max: u32, w: u32, h: u32) -> (u32, u32, f64) {
    let (w, h, m) = (w as f64, h as f64, max as f64);
    let s = if fill { if w < h { m / w } else { m / h } } else if w > h { m / w } else { m / h };
    if s < 1.0 {
        ((w * s).round().max(1.0) as u32, (h * s).round().max(1.0) as u32, s)
    } else {
        (w as u32, h as u32, 1.0)
    }
}

/// Decode, turn upright, shrink to ≤ 1200 px and save as JPEG under `name`.
pub fn write_photo(bytes: &[u8], photos: &Path, name: &str) -> Result<(), String> {
    use image::ImageDecoder;
    let bad = || "That file isn't a picture Recipe Box can read (use JPEG, PNG, WebP, GIF or BMP).".to_string();
    let mut decoder = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().map_err(|_| bad())?.into_decoder().map_err(|_| bad())?;
    let orientation = decoder.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = image::DynamicImage::from_decoder(decoder).map_err(|_| bad())?;
    // Camera orientation (original 0x060005f8): 3 → 180°, 6 → 90°, 8 → 270°; other values untouched.
    use image::metadata::Orientation::*;
    img = match orientation {
        Rotate180 => img.rotate180(),
        Rotate90 => img.rotate90(),
        Rotate270 => img.rotate270(),
        _ => img,
    };
    let (nw, nh, s) = photo_scale(false, PHOTO_MAX_SIDE, img.width(), img.height());
    if s < 1.0 {
        img = img.resize_exact(nw, nh, image::imageops::FilterType::Triangle);
    }
    fs::create_dir_all(photos).map_err(|e| e.to_string())?;
    let rgb = img.to_rgb8();
    let mut out = std::io::Cursor::new(Vec::new());
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, PHOTO_JPEG_QUALITY).encode_image(&rgb).map_err(|e| e.to_string())?;
    fs::write(photos.join(name), out.into_inner()).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn import_photo_file(path: &Path, photos: &Path, stem: &str) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("Can't open {}: {}", path.display(), e))?;
    save_photo_bytes(&bytes, photos, stem)
}

fn b64() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::STANDARD
}

fn collect_photos(lib: &Library, photos: &Path) -> std::collections::BTreeMap<String, String> {
    use base64::Engine;
    let mut map = std::collections::BTreeMap::new();
    for r in &lib.recipes {
        if r.photo.is_empty() {
            continue;
        }
        if let Ok(b) = fs::read(photos.join(&r.photo)) {
            map.insert(r.photo.clone(), b64().encode(b));
        }
    }
    map
}

/// Write the photos stored in a backup back into the photos folder.
pub fn restore_photos(b: &BackupFile, photos: &Path) -> usize {
    use base64::Engine;
    let _ = fs::create_dir_all(photos);
    let mut n = 0;
    for (name, data) in &b.photos {
        if name.contains(['/', '\\']) || name.contains("..") {
            continue;
        }
        if let Ok(bytes) = b64().decode(data) {
            if fs::write(photos.join(name), bytes).is_ok() {
                n += 1;
            }
        }
    }
    n
}

/// Copy photos both ways between this device and the sync folder (missing files only).
pub fn sync_photos(lib: &Library, local: &Path, shared: &Path) {
    let _ = fs::create_dir_all(local);
    let _ = fs::create_dir_all(shared);
    for r in &lib.recipes {
        if r.photo.is_empty() {
            continue;
        }
        let (a, b) = (local.join(&r.photo), shared.join(&r.photo));
        if a.exists() && !b.exists() {
            let _ = fs::copy(&a, &b);
        } else if b.exists() && !a.exists() {
            let _ = fs::copy(&b, &a);
        }
    }
}

pub fn fmt_stamp(secs: u64) -> String {
    let day = (secs / 86400) as i32;
    let (y, m, d) = crate::model::civil_from_days(day);
    let s = secs % 86400;
    format!("{:04}-{:02}-{:02} {:02}:{:02}", y, m, d, s / 3600, (s % 3600) / 60)
}

/// Whole library in one file.
pub fn backup_to(lib: &Library, dir: &Path) -> Result<PathBuf, String> {
    backup_with_photos(lib, dir, None)
}

/// Whole library plus its photos in one file.
pub fn backup_with_photos(lib: &Library, dir: &Path, photos: Option<&Path>) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let t = now_secs();
    let name = format!("Recipe Box backup {}.{}", fmt_stamp(t).replace([':', ' '], "-"), BACKUP_EXT);
    let path = dir.join(name);
    let b = BackupFile {
        kind: "recipe-box-backup".into(),
        app_version: APP_VERSION.into(),
        created: t,
        device: lib.settings.device_name.clone(),
        library: lib.clone(),
        photos: photos.map(|p| collect_photos(lib, p)).unwrap_or_default(),
    };
    write_atomic(&path, &serde_json::to_string(&b).map_err(|e| e.to_string())?)?;
    Ok(path)
}

pub fn read_backup(path: &Path) -> Result<BackupFile, String> {
    let t = fs::read_to_string(path).map_err(|e| format!("Can't open the backup: {}", e))?;
    let b: BackupFile = serde_json::from_str(&t).map_err(|_| "This file isn't a Recipe Box backup.".to_string())?;
    if b.kind != "recipe-box-backup" {
        return Err("This file isn't a Recipe Box backup.".into());
    }
    Ok(b)
}

pub fn list_backups(extra: &[PathBuf]) -> Vec<(PathBuf, u64, usize)> {
    let mut out = vec![];
    let mut dirs = vec![backups_dir()];
    dirs.extend(extra.iter().cloned());
    for d in dirs {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().map(|x| x == BACKUP_EXT).unwrap_or(false) {
                if let Ok(b) = read_backup(&p) {
                    out.push((p, b.created, b.library.recipes.len()));
                }
            }
        }
    }
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out
}

// ---------------- sync (through a shared folder such as OneDrive or Dropbox) ----------------

#[derive(Default, Debug, Clone)]
pub struct SyncReport {
    pub pulled: usize,
    pub pushed: usize,
    pub deleted: usize,
    pub message: String,
}

fn merge_by<T: Clone, K: PartialEq>(mine: &mut Vec<T>, theirs: &[T], key: impl Fn(&T) -> K, modified: impl Fn(&T) -> u64) -> usize {
    let mut pulled = 0;
    for t in theirs {
        match mine.iter_mut().find(|m| key(m) == key(t)) {
            Some(m) => {
                if modified(t) > modified(m) {
                    *m = t.clone();
                    pulled += 1;
                }
            }
            None => {
                mine.push(t.clone());
                pulled += 1;
            }
        }
    }
    pulled
}

/// Two-way merge: newest edit of each recipe wins; favorites, ratings and collections travel with
/// the recipe; deletions travel as tombstones so they don't come back.
pub fn merge_libraries(mine: &mut Library, theirs: &Library) -> SyncReport {
    let mut rep = SyncReport::default();
    // tombstones
    for (uid, t) in &theirs.tombstones {
        if !mine.tombstones.iter().any(|(u, _)| u == uid) {
            mine.tombstones.push((uid.clone(), *t));
        }
    }
    let before = mine.recipes.len();
    let tomb = mine.tombstones.clone();
    mine.recipes.retain(|r| !tomb.iter().any(|(u, t)| *u == r.uid && *t >= r.modified));
    rep.deleted = before - mine.recipes.len();

    let mut next = mine.next_id;
    for t in &theirs.recipes {
        if tomb.iter().any(|(u, ts)| *u == t.uid && *ts >= t.modified) {
            continue;
        }
        match mine.recipes.iter_mut().find(|m| m.uid == t.uid) {
            Some(m) => {
                if t.modified > m.modified {
                    let id = m.id;
                    *m = t.clone();
                    m.id = id;
                    rep.pulled += 1;
                }
            }
            None => {
                let mut r: Recipe = t.clone();
                r.id = next;
                next += 1;
                mine.recipes.push(r);
                rep.pulled += 1;
            }
        }
    }
    mine.next_id = next.max(theirs.next_id);
    for c in &theirs.categories {
        if !mine.categories.contains(c) {
            mine.categories.push(c.clone());
        }
    }
    // Other lists merge by id (ids are allocated per library; collisions are rare and the newer wins).
    rep.pulled += merge_by(&mut mine.pantry, &theirs.pantry, |p| p.name.to_lowercase(), |p| p.modified);
    rep.pulled += merge_by(&mut mine.grocery_lists, &theirs.grocery_lists, |g| g.name.clone(), |g| g.modified);
    rep.pulled += merge_by(&mut mine.meals, &theirs.meals, |m| (m.day, m.kind as u8, m.name.clone()), |m| m.modified);
    rep.pulled += merge_by(&mut mine.menus, &theirs.menus, |m| m.name.clone(), |m| m.modified);
    rep.pulled += merge_by(&mut mine.my_foods, &theirs.my_foods, |f| f.name.to_lowercase(), |f| f.modified);
    crate::nutrition::set_my_foods(&mine.my_foods);
    rep.pushed = mine.recipes.iter().filter(|m| !theirs.recipes.iter().any(|t| t.uid == m.uid && t.modified >= m.modified)).count();
    rep
}

pub fn sync_folder(lib: &mut Library, store: &mut Store) -> Result<SyncReport, String> {
    let folder = lib.settings.sync_folder.trim().to_string();
    if folder.is_empty() {
        return Err("Choose a sync folder first (for example a OneDrive or Dropbox folder).".into());
    }
    let dir = PathBuf::from(&folder);
    fs::create_dir_all(&dir).map_err(|e| format!("Can't use that folder: {}", e))?;
    let path = dir.join(SYNC_FILE);
    store.snapshot(lib, "before sync")?;
    let mut rep = SyncReport::default();
    if let Ok(t) = fs::read_to_string(&path) {
        let theirs: Library = serde_json::from_str(&t).map_err(|_| "The sync file is damaged; your library was not changed.".to_string())?;
        // keep local-only settings
        let settings = lib.settings.clone();
        rep = merge_libraries(lib, &theirs);
        lib.settings = settings;
    } else {
        rep.pushed = lib.recipes.len();
    }
    lib.settings.last_sync = Some(now_secs());
    let mut shared = lib.clone();
    shared.settings = Default::default();
    write_atomic(&path, &serde_json::to_string(&shared).map_err(|e| e.to_string())?)?;
    sync_photos(lib, &photos_dir(&store.dir), &dir.join("photos"));
    store.save(lib)?;
    rep.message = format!("Synced: {} received, {} sent, {} removed", rep.pulled, rep.pushed, rep.deleted);
    Ok(rep)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Recipe;

    fn test_jpeg(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_fn(w, h, |x, y| image::Rgb([(x * 255 / w) as u8, (y * 255 / h) as u8, 120]));
        let mut out = std::io::Cursor::new(Vec::new());
        image::codecs::png::PngEncoder::new(&mut out);
        image::DynamicImage::ImageRgb8(img).write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn original_photo_scale_rule() {
        // fit: longer side to the limit, never enlarged (0x060005f3)
        assert_eq!(photo_scale(false, 1200, 2400, 1600), (1200, 800, 0.5));
        assert_eq!(photo_scale(false, 1200, 800, 600), (800, 600, 1.0));
        // fill: shorter side to the limit
        assert_eq!(photo_scale(true, 300, 1200, 600).0, 600);
        assert_eq!(photo_scale(true, 300, 1200, 600).1, 300);
    }

    #[test]
    fn photos_shrink_and_survive_backup() {
        let dir = std::env::temp_dir().join(format!("rb-photo-{}", std::process::id()));
        let photos = dir.join("photos");
        let name = save_photo_bytes(&test_jpeg(2400, 1600), &photos, "Pad Thai").unwrap();
        let saved = image::open(photos.join(&name)).unwrap();
        assert_eq!((saved.width(), saved.height()), (1200, 800));
        let mut lib = Library::default();
        lib.add_recipe(Recipe { name: "Pad Thai".into(), photo: name.clone(), ..Default::default() });
        let p = backup_with_photos(&lib, &dir.join("bk"), Some(&photos)).unwrap();
        let b = read_backup(&p).unwrap();
        assert_eq!(b.photos.len(), 1);
        let other = dir.join("restored");
        assert_eq!(restore_photos(&b, &other), 1);
        assert!(other.join(&name).exists());
        assert!(save_photo_bytes(b"not a picture", &photos, "x").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    /// Builds a library with photos for screenshot checks: RB_DEMO=<folder> cargo test photo_demo -- --ignored
    #[test]
    #[ignore]
    fn photo_demo() {
        let dir = PathBuf::from(std::env::var("RB_DEMO").unwrap());
        let mut lib = crate::model::sample_library(crate::model::today());
        let photos = photos_dir(&dir);
        for (i, r) in lib.recipes.iter_mut().enumerate().take(4) {
            let img = image::RgbImage::from_fn(800, 600, |x, y| {
                let t = (x as f32 / 800.0, y as f32 / 600.0);
                image::Rgb([(200.0 - 120.0 * t.1 + 20.0 * i as f32) as u8, (120.0 + 80.0 * t.0) as u8, (60.0 + 40.0 * i as f32) as u8])
            });
            let mut out = std::io::Cursor::new(Vec::new());
            image::DynamicImage::ImageRgb8(img).write_to(&mut out, image::ImageFormat::Png).unwrap();
            r.photo = save_photo_bytes(&out.into_inner(), &photos, &format!("demo{}", i)).unwrap();
        }
        let mut st = Store::new(dir, false);
        st.save(&lib).unwrap();
    }

    #[test]
    fn pantry_expiry_order() {
        use crate::model::{days_from_civil, expiry_status, Expiry};
        let today = days_from_civil(2026, 11, 4); // a Wednesday
        assert_eq!(expiry_status(today - 1, today), Expiry::Expired);
        assert_eq!(expiry_status(today, today), Expiry::Today);
        assert_eq!(expiry_status(today + 3, today), Expiry::ThisWeek); // Saturday
        assert_eq!(expiry_status(today + 4, today), Expiry::ThisMonth); // next Sunday
        assert_eq!(expiry_status(today + 30, today), Expiry::Later);
    }

    #[test]
    fn favorites_survive_sync_and_newest_wins() {
        let mut a = Library::default();
        let id = a.add_recipe(Recipe { name: "Soup".into(), uid: "u1".into(), modified: 10, ..Default::default() });
        let mut b = a.clone();
        b.recipe_mut(id).unwrap().favorite = true;
        b.recipe_mut(id).unwrap().categories.push("Soups".into());
        b.recipe_mut(id).unwrap().modified = 20;
        b.add_recipe(Recipe { name: "Bread".into(), uid: "u2".into(), modified: 15, ..Default::default() });
        let rep = merge_libraries(&mut a, &b);
        assert_eq!(rep.pulled, 2);
        let s = a.recipes.iter().find(|r| r.uid == "u1").unwrap();
        assert!(s.favorite);
        assert_eq!(s.categories, vec!["Soups".to_string()]);
        // deletion travels
        let mut c = a.clone();
        c.recipes.retain(|r| r.uid != "u2");
        c.tombstones.push(("u2".into(), 30));
        merge_libraries(&mut a, &c);
        assert!(!a.recipes.iter().any(|r| r.uid == "u2"));
    }

    #[test]
    fn backup_round_trip_and_snapshots() {
        let dir = std::env::temp_dir().join(format!("recipebox-test-{}", now_secs() ^ std::process::id() as u64));
        let mut lib = crate::model::sample_library(20000);
        let p = backup_to(&lib, &dir).unwrap();
        let b = read_backup(&p).unwrap();
        assert_eq!(b.library.recipes.len(), lib.recipes.len());
        let mut st = Store::new(dir.clone(), false);
        st.snapshot(&lib, "one").unwrap();
        lib.recipes.clear();
        std::thread::sleep(std::time::Duration::from_millis(1100));
        st.snapshot(&lib, "two").unwrap();
        let snaps = st.snapshots();
        assert_eq!(snaps.len(), 2);
        let old = load_snapshot(&snaps[1].path).unwrap();
        assert!(!old.recipes.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
