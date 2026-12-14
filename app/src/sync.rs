//! Sync with the Tiffin sync service (`sync-server/`): end-to-end encryption (the account's data key, the recovery key
//! that unlocks it, the encrypted blobs the server stores) and the engine that merges downloaded blobs and picks what
//! to upload. The server never sees a key, an item's name or a byte of its content. This module makes no network
//! calls: each shell's driver lists, downloads and uploads, and hands the bytes here.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::model::Library;
use crate::storage::{self, Store};
use crate::tracker::day::is_month_key;
use crate::tracker::journal::{self, Journal, JournalMonth, Profile, JOURNAL_FORMAT, PROFILE_FORMAT};

/// The one key that encrypts everything an account syncs. It leaves a device only wrapped.
pub type DataKey = [u8; 32];

pub const WRONG_RECOVERY_KEY: &str = "That recovery key doesn't unlock this account. Check it and try again.";
pub const NOT_A_RECOVERY_KEY: &str = "A recovery key is 32 letters and digits, in 8 groups of 4.";
pub const DAMAGED: &str = "A synced item is damaged or wasn't made by this account, so it was left alone.";

const VERSION: u8 = 1;
const NONCE: usize = 24;
const TAG: usize = 16;
const RECOVERY_BYTES: usize = 20;
/// Crockford's base32: no I, L, O or U, so a written-down key can't be misread.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// A new random data key, made once when an account is created.
pub fn new_data_key() -> Result<DataKey, String> {
    random()
}

/// A new recovery key, as the person writes it down: 8 groups of 4 letters and digits (160 random bits).
pub fn new_recovery_key() -> Result<String, String> {
    Ok(recovery_text(&random()?))
}

fn recovery_text(b: &[u8; RECOVERY_BYTES]) -> String {
    base32(b).as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join("-")
}

const DAMAGED_KEYS: &str = "This account's keys on the sync service are damaged, so this device can't sign in.";

/// The keys a new account keeps on the server (a new data key locked with a new recovery key, as text), and that
/// recovery key for the person to write down.
pub fn new_account_keys() -> Result<(String, String), String> {
    let recovery = new_recovery_key()?;
    let wrapped = wrap_with_recovery(&new_data_key()?, &recovery)?;
    Ok((serde_json::json!({ "recovery": base64::engine::general_purpose::STANDARD.encode(wrapped) }).to_string(), recovery))
}

/// Sign this device in to an account: its keys as the server keeps them, unlocked with the recovery key the person
/// typed. The recovery key is kept too (tidied), so a signed-in device can show it again.
pub fn join(email: &str, token: &str, keys: &str, recovery: &str) -> Result<Account, String> {
    #[derive(Deserialize)]
    struct Keys {
        recovery: String,
    }
    let k: Keys = serde_json::from_str(keys).map_err(|_| DAMAGED_KEYS.to_string())?;
    let wrapped = base64::engine::general_purpose::STANDARD.decode(k.recovery).map_err(|_| DAMAGED_KEYS.to_string())?;
    let key = unwrap_with_recovery(&wrapped, recovery)?;
    Ok(Account { recovery: recovery_text(&parse_recovery(recovery)?), ..Account::new(email, token, &key) })
}

/// The data key locked with a recovery key, for the server to hold.
pub fn wrap_with_recovery(key: &DataKey, recovery: &str) -> Result<Vec<u8>, String> {
    seal_raw(&recovery_kek(recovery)?, b"tiffin data key", key)
}

/// The data key from its wrapped copy and the recovery key the person typed (case, spaces and dashes don't matter).
pub fn unwrap_with_recovery(wrapped: &[u8], recovery: &str) -> Result<DataKey, String> {
    let k = open_raw(&recovery_kek(recovery)?, b"tiffin data key", wrapped).ok_or(WRONG_RECOVERY_KEY)?;
    k.try_into().map_err(|_| WRONG_RECOVERY_KEY.to_string())
}

/// The server's id for an item: the same on every device of the account, and meaningless without the key.
pub fn blob_id(key: &DataKey, name: &str) -> String {
    label(&label(key, b"tiffin name"), name.as_bytes())[..16].iter().map(|b| format!("{b:02x}")).collect()
}

/// An item encrypted for upload: its id and bytes. The name travels inside, so another device can tell what it is.
pub fn seal(key: &DataKey, name: &str, content: &[u8]) -> Result<(String, Vec<u8>), String> {
    let id = blob_id(key, name);
    let mut plain = Vec::with_capacity(name.len() + 1 + content.len());
    plain.extend_from_slice(name.as_bytes());
    plain.push(0);
    plain.extend_from_slice(content);
    let bytes = seal_raw(&label(key, b"tiffin blob"), id.as_bytes(), &plain)?;
    Ok((id, bytes))
}

/// A downloaded item → its name and content. Refused when it was changed, made with another key, or stored under
/// another item's id.
pub fn open(key: &DataKey, id: &str, bytes: &[u8]) -> Result<(String, Vec<u8>), String> {
    let mut plain = open_raw(&label(key, b"tiffin blob"), id.as_bytes(), bytes).ok_or(DAMAGED)?;
    let cut = plain.iter().position(|&b| b == 0).ok_or(DAMAGED)?;
    let content = plain.split_off(cut + 1);
    plain.pop();
    let name = String::from_utf8(plain).map_err(|_| DAMAGED.to_string())?;
    if blob_id(key, &name) != id {
        return Err(DAMAGED.into());
    }
    Ok((name, content))
}

// ---------------- the engine ----------------

pub const LIBRARY: &str = "library";
pub const PROFILE: &str = "profile";
/// The time of the latest "delete all health data", so every device deletes the same diary.
pub const WIPE: &str = "health-wipe";
const MONTH: &str = "journal/";
const PHOTO: &str = "photo/";

/// This device's sync account, in `sync.json` in the data folder. It is never in a backup or a sync.
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Account {
    pub email: String,
    pub token: String,
    /// The data key, base64.
    pub key: String,
    /// The recovery key, to show again on this device (it unlocks no more than `key` does).
    pub recovery: String,
    /// What this device last merged or sent, by blob id.
    pub seen: BTreeMap<String, Seen>,
    /// The latest health wipe applied here (seconds): a diary record changed at or before it never comes back.
    pub wiped: u64,
    /// A wipe made on this device whose old diary copies on the server are still to delete.
    pub wipe_pending: bool,
    pub last_sync: Option<u64>,
}

/// One blob as this device last merged or sent it.
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Seen {
    pub name: String,
    pub rev: u64,
    /// SHA-256 of this device's copy right after it merged or sent that revision (empty for photos, which never change).
    pub hash: String,
    /// The server's copy lacks something this device has.
    pub push: bool,
}

/// A blob in the server's list, or one to send (`rev` = the revision it replaces, 0 for a new one).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Rev {
    pub id: String,
    pub rev: u64,
}

/// What [`take`] did with one downloaded blob.
#[derive(Debug, PartialEq)]
pub enum Taken {
    Merged,
    /// Another device deleted all health data at this time: apply it with [`apply_wipe`], then set [`Account::wiped`].
    Wipe(u64),
    /// Left alone, with the reason. Nothing is uploaded over it.
    Skipped(String),
}

/// What this device's data needs from the server after a round of downloads.
#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Plan {
    pub uploads: Vec<Rev>,
    pub deletions: Vec<Rev>,
}

/// Everything on this device that sync reads and changes.
pub struct Local<'a> {
    pub lib: &'a mut Library,
    pub store: &'a mut Store,
    pub journal: &'a mut Journal,
    pub photos: &'a Path,
}

pub fn account_path(data: &Path) -> PathBuf {
    data.join("sync.json")
}

pub fn load_account(data: &Path) -> Result<Option<Account>, String> {
    match fs::read(account_path(data)) {
        Ok(b) => serde_json::from_slice(&b).map(Some).map_err(|_| "This device's sync settings are damaged. Sign in to sync again.".to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Can't read this device's sync settings: {e}")),
    }
}

pub fn save_account(data: &Path, a: &Account) -> Result<(), String> {
    storage::write_atomic(&account_path(data), serde_json::to_string_pretty(a).map_err(|e| e.to_string())?.as_bytes(), false)
}

/// Sign this device out: its data stays, only the session and key go.
pub fn forget_account(data: &Path) -> Result<(), String> {
    match fs::remove_file(account_path(data)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("Couldn't sign this device out: {e}")),
        _ => Ok(()),
    }
}

impl Account {
    pub fn new(email: &str, token: &str, key: &DataKey) -> Account {
        Account { email: email.into(), token: token.into(), key: base64::engine::general_purpose::STANDARD.encode(key), ..Default::default() }
    }

    pub fn data_key(&self) -> Result<DataKey, String> {
        let b = base64::engine::general_purpose::STANDARD.decode(&self.key).map_err(|_| BAD_ACCOUNT.to_string())?;
        b.try_into().map_err(|_| BAD_ACCOUNT.to_string())
    }
}

const BAD_ACCOUNT: &str = "This device's sync key is damaged. Sign out of sync, then sign in again.";

/// The blobs to download: every one whose revision this device hasn't merged. The health wipe comes first (so an old
/// diary month is never merged before it) and the library second (so its photos are known).
pub fn wanted(a: &Account, key: &DataKey, list: &[Rev]) -> Vec<String> {
    let first = [blob_id(key, WIPE), blob_id(key, LIBRARY)];
    let mut ids: Vec<String> = list.iter().filter(|r| a.seen.get(&r.id).map(|s| s.rev) != Some(r.rev)).map(|r| r.id.clone()).collect();
    ids.sort_by_key(|id| first.iter().position(|f| f == id).unwrap_or(first.len()));
    ids
}

/// Merge one downloaded blob into this device's data with the same rules as folder sync. The caller saves the
/// library and the journal afterwards. A library is merged only after a "before sync" snapshot.
pub fn take(a: &mut Account, key: &DataKey, l: Local, id: &str, rev: u64, bytes: &[u8]) -> Result<Taken, String> {
    let (name, content) = match open(key, id, bytes) {
        Ok(x) => x,
        Err(e) => return Ok(Taken::Skipped(e)),
    };
    let newer = |v: String| Taken::Skipped(format!("A synced item was saved by {v} of Tiffin. Update this app to sync it; it was left alone."));
    let (hash, push, out) = if name == LIBRARY {
        if let Some(v) = storage::too_new(&content) {
            return Ok(newer(v));
        }
        let Ok(theirs) = serde_json::from_slice::<Library>(&content) else { return Ok(Taken::Skipped(DAMAGED.into())) };
        l.store.snapshot(l.lib, "before sync")?;
        let settings = l.lib.settings.clone(); // the settings stay this device's own
        storage::merge_libraries(l.lib, &theirs);
        l.lib.settings = settings;
        crate::nutrition::set_my_foods(&l.lib.my_foods);
        (sha(&shared_library(l.lib)?), library_lacks(&theirs, l.lib)?, Taken::Merged)
    } else if name == WIPE {
        let Some(t) = std::str::from_utf8(&content).ok().and_then(|s| s.parse::<u64>().ok()) else { return Ok(Taken::Skipped(DAMAGED.into())) };
        if t > a.wiped {
            return Ok(Taken::Wipe(t)); // noted by `wiped` once applied, so a failed apply is fetched again
        }
        (sha(a.wiped.to_string().as_bytes()), a.wiped > t, Taken::Merged)
    } else if let Some(m) = name.strip_prefix(MONTH).filter(|m| is_month_key(m)) {
        if let Some(v) = storage::newer_than(&content, JOURNAL_FORMAT) {
            return Ok(newer(v));
        }
        let Ok(mut theirs) = serde_json::from_slice::<JournalMonth>(&content) else { return Ok(Taken::Skipped(DAMAGED.into())) };
        keep_after(&mut theirs, a.wiped);
        let mine = match l.journal.month_mut(m) {
            Ok(x) => x,
            Err(e) => return Ok(Taken::Skipped(e)),
        };
        journal::merge_month(mine, &theirs);
        mine.month = m.into();
        let push = journal::merge_month(&mut theirs.clone(), mine) > 0;
        (sha(&serde_json::to_vec(mine).map_err(|e| e.to_string())?), push, Taken::Merged)
    } else if name == PROFILE {
        if let Some(v) = storage::newer_than(&content, PROFILE_FORMAT) {
            return Ok(newer(v));
        }
        let Ok(theirs) = serde_json::from_slice::<Profile>(&content) else { return Ok(Taken::Skipped(DAMAGED.into())) };
        let mine = match l.journal.profile_mut() {
            Ok(x) => x,
            Err(e) => return Ok(Taken::Skipped(e)),
        };
        // a wipe made here deletes the server's profile next, so the old one is not taken back in
        if !a.wipe_pending {
            journal::merge_profile(mine, &theirs);
        }
        let push = !a.wipe_pending && journal::merge_profile(&mut theirs.clone(), mine) > 0;
        (sha(&serde_json::to_vec(mine).map_err(|e| e.to_string())?), push, Taken::Merged)
    } else if let Some(p) = name.strip_prefix(PHOTO) {
        if !safe_photo_name(p) {
            return Ok(Taken::Skipped(DAMAGED.into()));
        }
        let path = l.photos.join(p);
        if l.lib.recipes.iter().any(|r| r.photo == p) && !path.exists() {
            fs::create_dir_all(l.photos).map_err(|e| e.to_string())?;
            storage::write_atomic(&path, &content, false)?;
        }
        (String::new(), false, Taken::Merged)
    } else {
        (String::new(), false, Taken::Merged) // a kind of item from a newer version: noted, so it isn't fetched again
    };
    a.seen.insert(id.into(), Seen { name, rev, hash, push });
    Ok(out)
}

/// After downloads: what to send, and (after a wipe made here) the old diary copies to delete. An item is sent when
/// the server lacks it, or when this device has merged the server's latest copy and has something it lacks. An item
/// whose latest copy this device couldn't take is never sent over.
pub fn plan(a: &mut Account, key: &DataKey, lib: &Library, j: &mut Journal, photos: &Path, list: &[Rev]) -> Plan {
    let mut out = Plan::default();
    if a.wipe_pending {
        out.deletions = list.iter().filter(|r| a.seen.get(&r.id).is_some_and(|s| s.rev == r.rev && (s.name == PROFILE || s.name.starts_with(MONTH)))).cloned().collect();
    }
    for name in local_names(a, lib, j) {
        let id = blob_id(key, &name);
        let remote = list.iter().find(|r| r.id == id).map(|r| r.rev);
        if out.deletions.iter().any(|d| d.id == id) {
            continue;
        }
        if let Some(p) = name.strip_prefix(PHOTO) {
            if remote.is_none() && photos.join(p).is_file() {
                out.uploads.push(Rev { id, rev: 0 });
            }
            continue;
        }
        let Ok(Some(c)) = content(&name, a, lib, j, photos) else { continue };
        match (remote, a.seen.get(&id)) {
            (None, _) => out.uploads.push(Rev { id, rev: 0 }),
            (Some(r), Some(s)) if s.rev == r && (s.push || s.hash != sha(&c)) => out.uploads.push(Rev { id, rev: r }),
            _ => {}
        }
    }
    // the wipe has reached the server: nothing old is left there and the marker went up
    let wipe = blob_id(key, WIPE);
    if a.wipe_pending && out.deletions.is_empty() && !out.uploads.iter().any(|u| u.id == wipe) && list.iter().any(|r| r.id == wipe) {
        a.wipe_pending = false;
    }
    out
}

/// One planned upload, encrypted, with what to note in [`Account::seen`] once the server took it (set its `rev` to the
/// server's answer first).
pub fn seal_upload(a: &Account, key: &DataKey, lib: &Library, j: &mut Journal, photos: &Path, id: &str) -> Result<(Vec<u8>, Seen), String> {
    let name = local_names(a, lib, j).into_iter().find(|n| blob_id(key, n) == id).ok_or("That item is no longer on this device.")?;
    let c = content(&name, a, lib, j, photos)?.ok_or("That item is no longer on this device.")?;
    let hash = if name.starts_with(PHOTO) { String::new() } else { sha(&c) };
    let (_, bytes) = seal(key, &name, &c)?;
    Ok((bytes, Seen { name, rev: 0, hash, push: false }))
}

/// Apply a "delete all health data" made at `t` on another device: the same deletion as the button here (the journal
/// folder and the diary in every backup), keeping only the diary records changed after `t`. The profile goes too.
pub fn apply_wipe(j: &mut Journal, dir: &Path, backup_dirs: &[PathBuf], t: u64) -> Result<String, String> {
    let mut keep = vec![];
    for m in j.months_with_data() {
        // a month that can't be read is deleted with the rest: the person asked for all of it to go
        if let Ok(month) = j.month(&m) {
            let mut month = month.clone();
            keep_after(&mut month, t);
            month.complete.clear();
            if !is_empty(&month) {
                keep.push((m, month));
            }
        }
    }
    let msg = journal::delete_all(dir, backup_dirs)?;
    *j = Journal::open(dir.to_path_buf());
    for (m, month) in keep {
        *j.month_mut(&m)? = month;
    }
    j.save_dirty()?;
    Ok(msg)
}

/// Note a health wipe from another device as applied here (after [`apply_wipe`] succeeded).
pub fn wiped(a: &mut Account, key: &DataKey, rev: u64, t: u64) {
    a.wiped = t;
    a.seen.insert(blob_id(key, WIPE), Seen { name: WIPE.into(), rev, hash: sha(t.to_string().as_bytes()), push: false });
}

/// Drop the records changed at or before a wipe.
fn keep_after(m: &mut JournalMonth, t: u64) {
    if t == 0 {
        return;
    }
    let after = |modified: u64, deleted: Option<u64>| modified.max(deleted.unwrap_or(0)) > t;
    m.entries.retain(|e| after(e.modified, e.deleted_at));
    m.exercise.retain(|e| after(e.modified, e.deleted_at));
    m.body.retain(|e| after(e.modified, e.deleted_at));
}

fn is_empty(m: &JournalMonth) -> bool {
    m.entries.is_empty() && m.exercise.is_empty() && m.body.is_empty() && m.complete.is_empty()
}

/// The names of everything this device would sync.
fn local_names(a: &Account, lib: &Library, j: &Journal) -> Vec<String> {
    let mut names = vec![LIBRARY.to_string(), PROFILE.to_string()];
    if a.wiped > 0 {
        names.push(WIPE.into());
    }
    names.extend(j.months_with_data().into_iter().map(|m| format!("{MONTH}{m}")));
    let mut photos: Vec<&str> = lib.recipes.iter().map(|r| r.photo.as_str()).filter(|p| safe_photo_name(p)).collect();
    photos.sort();
    photos.dedup();
    names.extend(photos.into_iter().map(|p| format!("{PHOTO}{p}")));
    names
}

/// An item's plain content, or None when there is nothing to send (an empty month, a profile never filled in).
fn content(name: &str, a: &Account, lib: &Library, j: &mut Journal, photos: &Path) -> Result<Option<Vec<u8>>, String> {
    if name == LIBRARY {
        return shared_library(lib).map(Some);
    }
    if name == WIPE {
        return Ok((a.wiped > 0).then(|| a.wiped.to_string().into_bytes()));
    }
    if name == PROFILE {
        let p = j.profile()?;
        return if *p == Profile::default() { Ok(None) } else { serde_json::to_vec(p).map(Some).map_err(|e| e.to_string()) };
    }
    if let Some(m) = name.strip_prefix(MONTH) {
        let month = j.month(m)?;
        return if is_empty(month) { Ok(None) } else { serde_json::to_vec(month).map(Some).map_err(|e| e.to_string()) };
    }
    if let Some(p) = name.strip_prefix(PHOTO) {
        return match fs::read(photos.join(p)) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.to_string()),
        };
    }
    Ok(None)
}

/// The library as it is synced: without this device's own settings.
fn shared_library(lib: &Library) -> Result<Vec<u8>, String> {
    let mut s = lib.clone();
    s.settings = Default::default();
    serde_json::to_vec(&s).map_err(|e| e.to_string())
}

/// Whether merging `mine` into the server's copy would change it. Ids are each device's own, so the two copies never
/// match byte for byte, and comparing them would send the library on every sync.
fn library_lacks(theirs: &Library, mine: &Library) -> Result<bool, String> {
    let mut t = theirs.clone();
    storage::merge_libraries(&mut t, mine);
    Ok(serde_json::to_vec(&t).map_err(|e| e.to_string())? != serde_json::to_vec(theirs).map_err(|e| e.to_string())?)
}

/// A photo file name as Tiffin makes them: letters, digits, dashes and one dot, never a path.
fn safe_photo_name(p: &str) -> bool {
    !p.is_empty() && p.len() <= 80 && !p.starts_with('.') && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.' || c == '_') && !p.contains("..")
}

fn sha(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|e| format!("This device couldn't make a secure random key ({e})."))?;
    Ok(b)
}

/// A subkey for one purpose (HMAC-SHA256 under a fixed label; the input key is already uniformly random).
fn label(key: &[u8], what: &[u8]) -> [u8; 32] {
    let mut m = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("HMAC takes a key of any length");
    m.update(what);
    m.finalize().into_bytes().into()
}

fn recovery_kek(recovery: &str) -> Result<[u8; 32], String> {
    Ok(label(&parse_recovery(recovery)?, b"tiffin wrap"))
}

/// `version | nonce | ciphertext and tag`, with `aad` bound in.
fn seal_raw(key: &[u8; 32], aad: &[u8], msg: &[u8]) -> Result<Vec<u8>, String> {
    let nonce: [u8; NONCE] = random()?;
    let ct = XChaCha20Poly1305::new(&(*key).into())
        .encrypt(&XNonce::from(nonce), Payload { msg, aad })
        .map_err(|_| "Couldn't encrypt this item for sync.".to_string())?;
    let mut out = Vec::with_capacity(1 + NONCE + ct.len());
    out.push(VERSION);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    Ok(out)
}

fn open_raw(key: &[u8; 32], aad: &[u8], bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() < 1 + NONCE + TAG || bytes[0] != VERSION {
        return None;
    }
    let nonce = XNonce::try_from(&bytes[1..1 + NONCE]).ok()?;
    XChaCha20Poly1305::new(&(*key).into()).decrypt(&nonce, Payload { msg: &bytes[1 + NONCE..], aad }).ok()
}

fn base32(b: &[u8]) -> String {
    let (mut out, mut acc, mut bits) = (String::new(), 0u32, 0);
    for &x in b {
        acc = ((acc << 8) | x as u32) & 0xFFFF;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((acc >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((acc << (5 - bits)) & 31) as usize] as char);
    }
    out
}

/// The typed recovery key → its 20 bytes. Case, spaces and dashes are ignored, and O, I and L read as 0, 1 and 1.
fn parse_recovery(typed: &str) -> Result<[u8; RECOVERY_BYTES], String> {
    let (mut out, mut acc, mut bits) = (Vec::with_capacity(RECOVERY_BYTES), 0u32, 0);
    for c in typed.chars().filter(|c| !c.is_whitespace() && *c != '-') {
        let c = match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        };
        let v = ALPHABET.iter().position(|&a| a as char == c).ok_or(NOT_A_RECOVERY_KEY)?;
        acc = ((acc << 5) | v as u32) & 0xFFFF;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out.try_into().map_err(|_| NOT_A_RECOVERY_KEY.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_opens_with_its_name_and_content() {
        let k = new_data_key().unwrap();
        let (id, bytes) = seal(&k, "journal/2026-12", b"{\"entries\":[]}").unwrap();
        assert_eq!(id, blob_id(&k, "journal/2026-12"));
        assert_eq!(id.len(), 32);
        assert_eq!(open(&k, &id, &bytes).unwrap(), ("journal/2026-12".to_string(), b"{\"entries\":[]}".to_vec()));
        let (_, again) = seal(&k, "journal/2026-12", b"{\"entries\":[]}").unwrap();
        assert_ne!(bytes, again, "a fresh nonce every time");
        assert!(!bytes.windows(7).any(|w| w == b"journal"), "the name is not readable on the server");
        let (eid, empty) = seal(&k, "profile", b"").unwrap();
        assert_eq!(open(&k, &eid, &empty).unwrap().1, b"");
    }

    #[test]
    fn a_changed_moved_or_foreign_item_is_refused() {
        let k = new_data_key().unwrap();
        let (id, bytes) = seal(&k, "library", b"recipes").unwrap();
        let mut changed = bytes.clone();
        *changed.last_mut().unwrap() ^= 1;
        assert_eq!(open(&k, &id, &changed).unwrap_err(), DAMAGED);
        assert_eq!(open(&k, &blob_id(&k, "profile"), &bytes).unwrap_err(), DAMAGED, "stored under another item's id");
        let other = new_data_key().unwrap();
        assert_ne!(blob_id(&other, "library"), id, "ids differ between accounts");
        assert_eq!(open(&other, &id, &bytes).unwrap_err(), DAMAGED);
        assert_eq!(open(&k, &id, &bytes[..20]).unwrap_err(), DAMAGED, "cut short");
        assert_eq!(open(&k, &id, b"").unwrap_err(), DAMAGED);
    }

    #[test]
    fn the_recovery_key_unlocks_the_data_key_however_it_is_typed() {
        let k = new_data_key().unwrap();
        let r = new_recovery_key().unwrap();
        assert_eq!(r.len(), 39);
        assert_eq!(r.split('-').count(), 8);
        assert!(r.chars().all(|c| c == '-' || ALPHABET.contains(&(c as u8))));
        let w = wrap_with_recovery(&k, &r).unwrap();
        assert_eq!(unwrap_with_recovery(&w, &r).unwrap(), k);
        let typed = r.to_lowercase().replace('-', " ").replace('0', "o").replace('1', "l");
        assert_eq!(unwrap_with_recovery(&w, &typed).unwrap(), k);
        assert_eq!(unwrap_with_recovery(&w, &new_recovery_key().unwrap()).unwrap_err(), WRONG_RECOVERY_KEY);
        assert_eq!(unwrap_with_recovery(&w, &r[..30]).unwrap_err(), NOT_A_RECOVERY_KEY);
        assert_eq!(unwrap_with_recovery(&w, &format!("{r}-AAAA")).unwrap_err(), NOT_A_RECOVERY_KEY);
        assert_eq!(unwrap_with_recovery(&w, &r.replacen(|c: char| c.is_ascii_alphanumeric(), "U", 1)).unwrap_err(), NOT_A_RECOVERY_KEY);
    }

    #[test]
    fn a_new_accounts_keys_let_another_device_join_with_the_recovery_key() {
        let (keys, recovery) = new_account_keys().unwrap();
        assert!(keys.len() < 8 * 1024, "the server keeps at most 8 KB of keys");
        let a = join("cook@example.com", "t", &keys, &recovery).unwrap();
        let typed = join("cook@example.com", "t", &keys, &recovery.to_lowercase().replace('-', " ")).unwrap();
        assert_eq!(a.data_key().unwrap(), typed.data_key().unwrap(), "both devices hold the same data key");
        assert_eq!(typed.recovery, recovery, "kept as written down, however it was typed");
        assert_eq!(join("cook@example.com", "t", &keys, &new_recovery_key().unwrap()).unwrap_err(), WRONG_RECOVERY_KEY);
        assert_eq!(join("cook@example.com", "t", "{}", &recovery).unwrap_err(), DAMAGED_KEYS);
        assert!(!keys.contains(&a.key), "the server never holds the data key itself");
    }

    use crate::model::Recipe;
    use crate::tracker::journal::DiaryEntry;

    /// A device: its own data folder, library, journal and sync account.
    struct Device {
        dir: PathBuf,
        lib: Library,
        store: Store,
        journal: Journal,
        acct: Account,
    }

    impl Device {
        fn new(tag: &str, key: &DataKey) -> Device {
            let dir = crate::scratch_dir().join(format!("rb-sync-{tag}-{}", crate::test_pid()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Device { lib: Library::default(), store: Store::new(dir.clone(), false), journal: Journal::open(journal::journal_dir(&dir)), acct: Account::new("cook@example.com", "token", key), dir }
        }
        fn photos(&self) -> PathBuf {
            storage::photos_dir(&self.dir)
        }
        fn recipe(&mut self, name: &str, photo: &str) -> String {
            self.lib.add_recipe(Recipe { name: name.into(), photo: photo.into(), modified: 10, ..Default::default() });
            self.lib.recipes.last().unwrap().uid.clone()
        }
        fn log(&mut self, uid: &str, modified: u64) {
            self.journal.month_mut("2026-12").unwrap().entries.push(DiaryEntry { uid: uid.into(), day: "2026-12-03".into(), modified, name: uid.into(), ..Default::default() });
            self.journal.save_dirty().unwrap();
        }
        fn logged(&mut self) -> Vec<String> {
            let mut v: Vec<String> = self.journal.month("2026-12").unwrap().entries.iter().map(|e| e.uid.clone()).collect();
            v.sort();
            v
        }
        fn has(&self, uid: &str) -> bool {
            self.lib.recipes.iter().any(|r| r.uid == uid)
        }
    }

    impl Drop for Device {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    #[derive(Default)]
    struct Server {
        blobs: BTreeMap<String, (u64, Vec<u8>)>,
    }

    impl Server {
        fn list(&self) -> Vec<Rev> {
            self.blobs.iter().map(|(id, (rev, _))| Rev { id: id.clone(), rev: *rev }).collect()
        }
        fn put(&mut self, id: &str, rev: u64, bytes: Vec<u8>) -> Option<u64> {
            let now = self.blobs.get(id).map_or(0, |b| b.0);
            (rev == now).then(|| {
                self.blobs.insert(id.into(), (now + 1, bytes));
                now + 1
            })
        }
    }

    /// One sync, the way the shells' driver runs it: rounds of list, download and merge, then upload, until a round has
    /// nothing to do. `between` runs once, after the first round's downloads (another device's upload landing then).
    /// Answers how many items were sent.
    fn sync(d: &mut Device, s: &mut Server, key: &DataKey, mut between: Option<&mut dyn FnMut(&mut Server)>) -> usize {
        let mut sent = 0;
        for _ in 0..5 {
            let list = s.list();
            for id in wanted(&d.acct, key, &list) {
                let (rev, bytes) = s.blobs[&id].clone();
                let photos = d.photos();
                let l = Local { lib: &mut d.lib, store: &mut d.store, journal: &mut d.journal, photos: &photos };
                // take() sets the estimator's global My Foods; held for this call only, since `between` syncs another device
                let turn = crate::nutrition::my_foods_test_lock();
                let taken = take(&mut d.acct, key, l, &id, rev, &bytes).unwrap();
                drop(turn);
                if let Taken::Wipe(t) = taken {
                    apply_wipe(&mut d.journal, &journal::journal_dir(&d.dir), &[], t).unwrap();
                    wiped(&mut d.acct, key, rev, t);
                }
            }
            d.store.save(&d.lib).unwrap();
            d.journal.save_dirty().unwrap();
            if let Some(f) = between.take() {
                f(s);
            }
            let photos = d.photos();
            let p = plan(&mut d.acct, key, &d.lib, &mut d.journal, &photos, &list);
            if p.uploads.is_empty() && p.deletions.is_empty() {
                return sent;
            }
            for del in p.deletions {
                if s.blobs.get(&del.id).is_some_and(|b| b.0 == del.rev) {
                    s.blobs.remove(&del.id);
                    d.acct.seen.remove(&del.id);
                }
            }
            for up in p.uploads {
                let (bytes, mut seen) = seal_upload(&d.acct, key, &d.lib, &mut d.journal, &photos, &up.id).unwrap();
                if let Some(rev) = s.put(&up.id, up.rev, bytes) {
                    seen.rev = rev;
                    d.acct.seen.insert(up.id, seen);
                    sent += 1;
                }
            }
        }
        panic!("sync never settled");
    }

    #[test]
    fn two_devices_end_up_with_everything_and_then_send_nothing() {
        let key = new_data_key().unwrap();
        let (mut a, mut b, mut s) = (Device::new("two-a", &key), Device::new("two-b", &key), Server::default());
        let r1 = a.recipe("Dal", "dal-1.jpg");
        fs::create_dir_all(a.photos()).unwrap();
        fs::write(a.photos().join("dal-1.jpg"), b"jpeg bytes").unwrap();
        a.log("e1", 10);
        let r2 = b.recipe("Rice", ""); // the same local id as Dal on A: ids are each device's own
        b.log("e2", 11);
        b.lib.settings.device_name = "Phone".into();

        assert_eq!(sync(&mut a, &mut s, &key, None), 3, "library, month and photo");
        sync(&mut b, &mut s, &key, None);
        sync(&mut a, &mut s, &key, None);
        for d in [&mut a, &mut b] {
            assert!(d.has(&r1) && d.has(&r2));
            assert_eq!(d.logged(), ["e1", "e2"]);
        }
        assert_eq!(fs::read(b.photos().join("dal-1.jpg")).unwrap(), b"jpeg bytes");
        assert_eq!(b.lib.settings.device_name, "Phone", "settings stay each device's own");
        assert_ne!(a.lib.settings.device_name, "Phone");
        let revs = s.list();
        assert_eq!((sync(&mut a, &mut s, &key, None), sync(&mut b, &mut s, &key, None)), (0, 0), "settled: nothing more to send");
        assert_eq!(s.list(), revs);
        assert_eq!(load_account(&a.dir).unwrap(), None, "the engine never writes the account file itself");
    }

    #[test]
    fn a_deletion_travels_and_does_not_come_back() {
        let key = new_data_key().unwrap();
        let (mut a, mut b, mut s) = (Device::new("del-a", &key), Device::new("del-b", &key), Server::default());
        let r1 = a.recipe("Dal", "");
        let r2 = a.recipe("Rice", "");
        sync(&mut a, &mut s, &key, None);
        sync(&mut b, &mut s, &key, None);
        assert!(b.has(&r1));
        b.lib.recipes.retain(|r| r.uid != r1);
        b.lib.tombstones.push((r1.clone(), 20));
        sync(&mut b, &mut s, &key, None);
        sync(&mut a, &mut s, &key, None);
        assert!(!a.has(&r1) && a.has(&r2));
        sync(&mut b, &mut s, &key, None);
        assert!(!b.has(&r1));
        assert_eq!((sync(&mut a, &mut s, &key, None), sync(&mut b, &mut s, &key, None)), (0, 0));
    }

    #[test]
    fn an_upload_overtaken_by_another_device_is_merged_and_sent_again() {
        let key = new_data_key().unwrap();
        let (mut a, mut b, mut s) = (Device::new("race-a", &key), Device::new("race-b", &key), Server::default());
        a.recipe("Dal", "");
        sync(&mut a, &mut s, &key, None);
        sync(&mut b, &mut s, &key, None);
        let r3 = a.recipe("Soup", "");
        a.log("from-a", 30);
        let r4 = b.recipe("Bread", "");
        b.log("from-b", 31);
        // A's upload lands after B downloaded and before B uploads: B's upload is refused, so B merges and sends again
        sync(&mut b, &mut s, &key, Some(&mut |s: &mut Server| {
            sync(&mut a, s, &key, None);
        }));
        sync(&mut a, &mut s, &key, None);
        for d in [&mut a, &mut b] {
            assert!(d.has(&r3) && d.has(&r4));
            assert_eq!(d.logged(), ["from-a", "from-b"]);
        }
        assert_eq!((sync(&mut a, &mut s, &key, None), sync(&mut b, &mut s, &key, None)), (0, 0));
    }

    #[test]
    fn a_health_wipe_deletes_the_old_diary_everywhere_and_keeps_what_came_after() {
        let key = new_data_key().unwrap();
        let (mut a, mut b, mut s) = (Device::new("wipe-a", &key), Device::new("wipe-b", &key), Server::default());
        a.log("old", 10);
        a.journal.profile_mut().unwrap().height_cm = Some(170.0);
        a.journal.save_dirty().unwrap();
        sync(&mut a, &mut s, &key, None);
        sync(&mut b, &mut s, &key, None);
        assert_eq!(b.logged(), ["old"]);
        assert_eq!(b.journal.profile().unwrap().height_cm, Some(170.0));

        // Delete All Health Data on A at time 50 (the button, then the account notes it); B logs after that, offline
        journal::delete_all(&journal::journal_dir(&a.dir), &[]).unwrap();
        a.journal = Journal::open(journal::journal_dir(&a.dir));
        (a.acct.wiped, a.acct.wipe_pending) = (50, true);
        b.log("after", 60);

        sync(&mut a, &mut s, &key, None);
        assert!(!a.acct.wipe_pending);
        assert_eq!(s.blobs.len(), 2, "only the library and the wipe are left on the server");
        sync(&mut b, &mut s, &key, None);
        assert_eq!(b.logged(), ["after"]);
        assert_eq!(*b.journal.profile().unwrap(), Profile::default());
        sync(&mut a, &mut s, &key, None);
        assert_eq!(a.logged(), ["after"]);

        let mut c = Device::new("wipe-c", &key);
        c.log("old", 10); // a copy of the old diary on a device that hasn't synced since: it doesn't come back
        sync(&mut c, &mut s, &key, None);
        assert_eq!(c.logged(), ["after"]);
        assert_eq!(*c.journal.profile().unwrap(), Profile::default());
        assert_eq!((sync(&mut a, &mut s, &key, None), sync(&mut b, &mut s, &key, None), sync(&mut c, &mut s, &key, None)), (0, 0, 0));
    }

    #[test]
    fn an_old_diary_month_sent_just_after_a_wipe_is_not_taken_in() {
        let key = new_data_key().unwrap();
        let (mut a, mut b, mut d, mut s) = (Device::new("race-wipe-a", &key), Device::new("race-wipe-b", &key), Device::new("race-wipe-d", &key), Server::default());
        a.log("old", 10);
        sync(&mut a, &mut s, &key, None);
        sync(&mut b, &mut s, &key, None);
        // D holds a month nobody else has, logged before the wipe; A wipes while D is between its list and its upload
        d.journal.month_mut("2026-11").unwrap().entries.push(DiaryEntry { uid: "stale".into(), day: "2026-11-20".into(), modified: 20, ..Default::default() });
        d.journal.save_dirty().unwrap();
        sync(&mut d, &mut s, &key, Some(&mut |s: &mut Server| {
            journal::delete_all(&journal::journal_dir(&a.dir), &[]).unwrap();
            a.journal = Journal::open(journal::journal_dir(&a.dir));
            (a.acct.wiped, a.acct.wipe_pending) = (50, true);
            sync(&mut a, s, &key, None);
        }));
        sync(&mut b, &mut s, &key, None);
        assert!(b.journal.months_with_data().iter().all(|m| b.journal.month(m).unwrap().entries.is_empty()), "nothing from before the wipe on B");
        assert!(d.journal.month("2026-11").unwrap().entries.is_empty(), "D applied the wipe on its next round");
    }

    #[test]
    fn items_it_cant_read_are_left_alone_and_never_overwritten() {
        let _turn = crate::nutrition::my_foods_test_lock();
        let key = new_data_key().unwrap();
        let mut s = Server::default();
        let (lib_id, newer) = seal(&key, LIBRARY, br#"{"format":99,"min_reader":99,"app_version":"9.9.9"}"#).unwrap();
        s.blobs.insert(lib_id.clone(), (4, newer.clone()));
        let month_id = blob_id(&key, "journal/2026-12");
        s.blobs.insert(month_id.clone(), (2, b"not a blob".to_vec()));
        let (escape_id, escape) = seal(&key, "photo/../escape.jpg", b"x").unwrap();
        s.blobs.insert(escape_id, (1, escape));

        let mut a = Device::new("alone", &key);
        a.recipe("Dal", "../escape.jpg");
        a.log("mine", 10);
        let list = s.list();
        for id in wanted(&a.acct, &key, &list) {
            let (rev, bytes) = s.blobs[&id].clone();
            let photos = a.photos();
            let got = take(&mut a.acct, &key, Local { lib: &mut a.lib, store: &mut a.store, journal: &mut a.journal, photos: &photos }, &id, rev, &bytes).unwrap();
            assert!(matches!(&got, Taken::Skipped(why) if why.contains("9.9.9") || why == DAMAGED), "{got:?}");
        }
        assert!(!a.dir.join("escape.jpg").exists());
        let photos = a.photos();
        let p = plan(&mut a.acct, &key, &a.lib, &mut a.journal, &photos, &list);
        assert_eq!(p, Plan::default(), "nothing is sent over what couldn't be read");
        assert_eq!(s.blobs[&lib_id], (4, newer));
        assert_eq!(a.logged(), ["mine"]);
    }

    #[test]
    fn the_account_file_round_trips() {
        let key = new_data_key().unwrap();
        let d = Device::new("acct", &key);
        assert_eq!(load_account(&d.dir).unwrap(), None);
        let mut acct = Account::new("cook@example.com", "abc.def", &key);
        acct.seen.insert("x".into(), Seen { name: LIBRARY.into(), rev: 3, hash: "h".into(), push: true });
        save_account(&d.dir, &acct).unwrap();
        assert_eq!(load_account(&d.dir).unwrap(), Some(acct.clone()));
        assert_eq!(acct.data_key().unwrap(), key);
        fs::write(account_path(&d.dir), "{").unwrap();
        assert!(load_account(&d.dir).is_err());
        forget_account(&d.dir).unwrap();
        forget_account(&d.dir).unwrap();
        assert_eq!(load_account(&d.dir).unwrap(), None);
        assert!(Account { key: "short".into(), ..acct }.data_key().is_err());
    }

    #[test]
    fn photo_names_never_leave_the_photos_folder() {
        for ok in ["dal-1765432100.jpg", "photo-12.jpg", "a_b.jpg"] {
            assert!(safe_photo_name(ok), "{ok}");
        }
        for bad in ["", "../x.jpg", "a/b.jpg", "a\\b.jpg", ".hidden", "C:x.jpg", "x..jpg"] {
            assert!(!safe_photo_name(bad), "{bad}");
        }
    }

    #[test]
    fn base32_round_trips() {
        assert_eq!(base32(&[0xFF; 5]), "ZZZZZZZZ");
        assert_eq!(base32(&[0; 5]), "00000000");
        let b: [u8; RECOVERY_BYTES] = random().unwrap();
        assert_eq!(parse_recovery(&base32(&b)).unwrap(), b);
    }
}
