//! Sync with a Tiffin account (Settings › Sync): the steps the screens' driver (desktop/src/lib/sync.svelte.ts) runs
//! between its calls to the sync service. The driver only carries encrypted bytes, as base64; the data key stays in
//! this process, in `sync.json` (`recipe_box::sync`).

use crate::settings::sync_dirs;
use crate::{mutate, mutate_journal, AppState, Shared};
use base64::Engine as _;
use recipe_box::model::now_secs;
use recipe_box::storage;
use recipe_box::sync::{self, Account, Plan, Rev, Seen, Taken};
use recipe_box::tracker::journal;
use serde::Serialize;
use std::path::Path;

const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::STANDARD;
const SIGNED_OUT: &str = "This device isn't signed in to sync.";

#[derive(Serialize)]
pub struct Status {
    email: String,
    /// the session the driver shows the sync service
    token: String,
    last_sync: Option<String>,
}

#[derive(Serialize)]
pub struct NewKeys {
    /// what the server keeps: the data key, locked with the recovery key
    keys: String,
    recovery: String,
}

#[derive(Serialize)]
pub struct Sealed {
    bytes: String,
    /// handed back with [`sync_sent`] once the server took it
    seen: Seen,
}

/// This device's sync account, or None when it isn't signed in.
pub fn sync_status(state: &Shared) -> Result<Option<Status>, String> {
    let a = sync::load_account(&state.lock().unwrap().store.dir)?;
    Ok(a.map(|a| Status { email: a.email, token: a.token, last_sync: a.last_sync.map(storage::fmt_stamp) }))
}

/// Keys for a new account. The data key leaves this process only locked.
pub fn sync_new_keys() -> Result<NewKeys, String> {
    let (keys, recovery) = sync::new_account_keys()?;
    Ok(NewKeys { keys, recovery })
}

/// Sign this device in: the account's keys from the server, unlocked with the recovery key.
pub fn sync_join(state: &Shared, email: String, token: String, keys: String, recovery: String) -> Result<(), String> {
    let a = sync::join(&email, &token, &keys, &recovery)?;
    sync::save_account(&state.lock().unwrap().store.dir, &a)
}

pub fn sync_recovery_key(state: &Shared) -> Result<String, String> {
    Ok(signed_in(&state.lock().unwrap().store.dir)?.recovery)
}

/// Sign this device out of sync. Its data stays.
pub fn sync_forget(state: &Shared) -> Result<(), String> {
    sync::forget_account(&state.lock().unwrap().store.dir)
}

/// The items in the server's list to download.
pub fn sync_wanted(state: &Shared, list: Vec<Rev>) -> Result<Vec<String>, String> {
    let a = signed_in(&state.lock().unwrap().store.dir)?;
    Ok(sync::wanted(&a, &a.data_key()?, &list))
}

/// Merge one downloaded item; answers why it was left alone, if it was. Only the library's own item saves library.json
/// (photos and diary months are most of a first sync).
pub fn sync_take(state: &Shared, id: String, rev: u64, bytes: String) -> Result<Option<String>, String> {
    let bytes = B64.decode(bytes).map_err(|_| sync::DAMAGED.to_string())?;
    let library = {
        let a = signed_in(&state.lock().unwrap().store.dir)?;
        sync::blob_id(&a.data_key()?, sync::LIBRARY) == id
    };
    let take = |st: &mut AppState| take_in(st, &id, rev, &bytes);
    if library {
        mutate(state, take)
    } else {
        mutate_journal(state, take)
    }
}

/// What to send and delete after the downloads. A plan with nothing in it means this device is in step: noted as synced.
pub fn sync_plan(state: &Shared, list: Vec<Rev>) -> Result<Plan, String> {
    let mut guard = state.lock().unwrap();
    let st = &mut *guard;
    st.store.check_unlocked()?; // a damaged library's empty stand-in must never be sent
    let mut a = signed_in(&st.store.dir)?;
    let key = a.data_key()?;
    let p = sync::plan(&mut a, &key, &st.lib, &mut st.journal, &storage::photos_dir(&st.store.dir), &list);
    if p.uploads.is_empty() && p.deletions.is_empty() {
        a.last_sync = Some(now_secs());
    }
    sync::save_account(&st.store.dir, &a)?;
    Ok(p)
}

/// One planned upload, encrypted.
pub fn sync_seal(state: &Shared, id: String) -> Result<Sealed, String> {
    let mut guard = state.lock().unwrap();
    let st = &mut *guard;
    st.store.check_unlocked()?;
    let a = signed_in(&st.store.dir)?;
    let (bytes, seen) = sync::seal_upload(&a, &a.data_key()?, &st.lib, &mut st.journal, &storage::photos_dir(&st.store.dir), &id)?;
    Ok(Sealed { bytes: B64.encode(bytes), seen })
}

/// The server took an upload as revision `rev`.
pub fn sync_sent(state: &Shared, id: String, rev: u64, seen: Seen) -> Result<(), String> {
    change(state, |a| {
        a.seen.insert(id, Seen { rev, ..seen });
    })
}

/// The server deleted an old diary copy (after a health wipe made here).
pub fn sync_deleted(state: &Shared, id: String) -> Result<(), String> {
    change(state, |a| {
        a.seen.remove(&id);
    })
}

/// Note a "delete all health data" made here, so each signed-in device deletes the same diary when it next syncs.
pub(crate) fn note_wipe(dir: &Path) -> Result<(), String> {
    let Some(mut a) = sync::load_account(dir)? else { return Ok(()) };
    a.wiped = now_secs().max(a.wiped + 1); // later than any wipe already noted, even with a clock that went back
    a.wipe_pending = true;
    sync::save_account(dir, &a)
}

fn take_in(st: &mut AppState, id: &str, rev: u64, bytes: &[u8]) -> Result<Option<String>, String> {
    st.store.check_unlocked()?;
    let dir = st.store.dir.clone();
    let mut a = signed_in(&dir)?;
    let key = a.data_key()?;
    let photos = storage::photos_dir(&dir);
    let local = sync::Local { lib: &mut st.lib, store: &mut st.store, journal: &mut st.journal, photos: &photos };
    let skipped = match sync::take(&mut a, &key, local, id, rev, bytes)? {
        Taken::Merged => None,
        Taken::Skipped(why) => Some(why),
        Taken::Wipe(t) => {
            sync::apply_wipe(&mut st.journal, &journal::journal_dir(&dir), &storage::backup_dirs(&dir, &sync_dirs(&st.lib)), t)?;
            sync::wiped(&mut a, &key, rev, t);
            None
        }
    };
    sync::save_account(&dir, &a)?;
    Ok(skipped)
}

fn change(state: &Shared, f: impl FnOnce(&mut Account)) -> Result<(), String> {
    let st = state.lock().unwrap();
    let mut a = signed_in(&st.store.dir)?;
    f(&mut a);
    sync::save_account(&st.store.dir, &a)
}

fn signed_in(dir: &Path) -> Result<Account, String> {
    sync::load_account(dir)?.ok_or_else(|| SIGNED_OUT.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use recipe_box::model::{MealType, Recipe};
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    type Server = BTreeMap<String, (u64, Vec<u8>)>;

    fn device(tag: &str) -> Shared {
        let dir = crate::scratch_dir().join(format!("tiffin-commands-sync-{tag}-{}", crate::test_pid()));
        let _ = std::fs::remove_dir_all(&dir);
        Mutex::new(crate::load_state(dir))
    }

    /// The driver's loop (desktop/src/lib/sync.svelte.ts), with a map for the sync service.
    fn sync_once(s: &Shared, server: &mut Server) {
        for _ in 0..5 {
            let list: Vec<Rev> = server.iter().map(|(id, (rev, _))| Rev { id: id.clone(), rev: *rev }).collect();
            for id in sync_wanted(s, list.clone()).unwrap() {
                let (rev, bytes) = server[&id].clone();
                assert_eq!(sync_take(s, id, rev, B64.encode(bytes)).unwrap(), None);
            }
            let p = sync_plan(s, list).unwrap();
            if p.uploads.is_empty() && p.deletions.is_empty() {
                return;
            }
            for d in p.deletions {
                server.remove(&d.id);
                sync_deleted(s, d.id).unwrap();
            }
            for u in p.uploads {
                let sealed = sync_seal(s, u.id.clone()).unwrap();
                server.insert(u.id.clone(), (u.rev + 1, B64.decode(sealed.bytes).unwrap()));
                sync_sent(s, u.id, u.rev + 1, sealed.seen).unwrap();
            }
        }
        panic!("sync never settled");
    }

    fn logged(s: &Shared) -> Vec<String> {
        let v = crate::diary::diary_day(s, "2026-12-03".into(), "2026-12-03".into()).unwrap();
        v.slots.iter().flat_map(|sl| sl.entries.iter().map(|e| e.name.clone())).collect()
    }

    #[test]
    fn a_second_device_joins_with_the_recovery_key_and_gets_the_library_diary_and_wipe() {
        let (a, b) = (device("a"), device("b"));
        let mut server = Server::new();
        assert!(sync_status(&a).unwrap().is_none());
        assert_eq!(sync_plan(&a, vec![]).unwrap_err(), SIGNED_OUT);

        let k = sync_new_keys().unwrap();
        sync_join(&a, "cook@example.com".into(), "tok-a".into(), k.keys.clone(), k.recovery.clone()).unwrap();
        assert_eq!(sync_recovery_key(&a).unwrap(), k.recovery);
        crate::mutate(&a, |st| Ok(st.lib.add_recipe(Recipe { name: "Only on A".into(), ..Default::default() }))).unwrap();
        crate::diary::quick_add(&a, "2026-12-03".into(), "2026-12-03".into(), MealType::Lunch, "Dal".into(), Some(300.0), None, None, None).unwrap();
        sync_once(&a, &mut server);
        assert!(sync_status(&a).unwrap().unwrap().last_sync.is_some());

        assert!(sync_join(&b, "cook@example.com".into(), "tok-b".into(), k.keys.clone(), "0000-0000-0000-0000-0000-0000-0000-0000".into()).is_err());
        sync_join(&b, "cook@example.com".into(), "tok-b".into(), k.keys, k.recovery.to_lowercase()).unwrap();
        sync_once(&b, &mut server);
        assert!(b.lock().unwrap().lib.recipes.iter().any(|r| r.name == "Only on A"));
        assert_eq!(logged(&b), ["Dal"]);

        // Delete All Health Data on B reaches A
        crate::settings::delete_health_data_in(&b).unwrap();
        sync_once(&b, &mut server);
        sync_once(&a, &mut server);
        assert!(logged(&a).is_empty());

        sync_forget(&b).unwrap();
        assert!(sync_status(&b).unwrap().is_none());
        assert!(b.lock().unwrap().lib.recipes.iter().any(|r| r.name == "Only on A"), "signing out keeps the data");
        for s in [a, b] {
            let _ = std::fs::remove_dir_all(&s.lock().unwrap().store.dir);
        }
    }
}
