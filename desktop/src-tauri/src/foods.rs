//! The Foods page commands: local search on every keystroke, and Open Food Facts only on demand.
//! Network work never runs under a lock; the rules live in `recipe_box::foods`.

use recipe_box::foods::{self, off, FoodRow, OnlineFood};
use recipe_box::model;
use serde::Serialize;
use std::path::Path;
use std::sync::Mutex;

use crate::Shared;

/// Online search state: the send limiter and the hits of the last search. Managed beside `Shared`, never inside it.
pub(crate) struct Off {
    pub(crate) limiter: off::Limiter,
    pub(crate) hits: Vec<OnlineFood>,
}

pub(crate) struct OffState(pub(crate) Mutex<Off>);

impl OffState {
    pub(crate) fn new(_data_dir: &Path) -> OffState {
        OffState(Mutex::new(Off { limiter: off::Limiter::default(), hits: vec![] }))
    }
}

/// The online foods a lookup may use; the hits of the last online search only when asked.
fn online_foods(off: &OffState, with_hits: bool) -> Vec<OnlineFood> {
    let o = off.0.lock().unwrap();
    if with_hits { o.hits.clone() } else { vec![] }
}

/// Rank the My Foods and online foods for `q` (each lock is dropped before the next is taken).
fn rows(shared: &Shared, off: &OffState, q: &str, with_hits: bool) -> Vec<FoodRow> {
    let mine = shared.lock().unwrap().lib.my_foods.clone();
    let online = online_foods(off, with_hits);
    foods::search(q, &mine, &online)
}

/// How an online search went. `status` is `ok`, `empty`, `offline`, `slow`, `limited` or `wait`; the rows are always the local results plus any hits.
#[derive(Serialize)]
pub(crate) struct OnlineResult {
    status: &'static str,
    retry_in: u64,
    added: usize,
    rows: Vec<FoodRow>,
}

/// `Some(seconds to wait)` when the limiter or a hard stop refuses a send now; otherwise the send is counted.
fn begin(off: &OffState, now: u64) -> Option<u64> {
    off.0.lock().unwrap().limiter.allow(now).err()
}

fn finish(shared: &Shared, off: &OffState, q: &str, answer: off::OffAnswer, now: u64) -> OnlineResult {
    let (status, retry_in, added) = {
        let mut o = off.0.lock().unwrap();
        match answer {
            off::OffAnswer::Found(hits) => {
                let n = hits.len();
                o.hits = hits;
                ("ok", 0, n)
            }
            off::OffAnswer::Empty => {
                o.hits.clear();
                ("empty", 0, 0)
            }
            off::OffAnswer::Offline => ("offline", 0, 0),
            off::OffAnswer::Slow => ("slow", 0, 0),
            off::OffAnswer::Limited(s) => {
                o.limiter.block(now, s);
                ("limited", s, 0)
            }
        }
    };
    OnlineResult { status, retry_in, added, rows: rows(shared, off, q, true) }
}

/// Search Online: one request with only the typed words. The limit is checked here, not only by the button.
#[tauri::command]
pub(crate) async fn off_search(state: tauri::State<'_, Shared>, off: tauri::State<'_, OffState>, q: String) -> Result<OnlineResult, String> {
    if !off::query_ready(&q) {
        return Err("Type at least two letters to search online.".into());
    }
    if let Some(wait) = begin(&off, model::now_secs()) {
        return Ok(OnlineResult { status: "wait", retry_in: wait, added: 0, rows: rows(&state, &off, &q, true) });
    }
    let text = q.trim().to_string();
    let answer = tauri::async_runtime::spawn_blocking(move || off::search(&text)).await.map_err(|e| e.to_string())?;
    Ok(finish(&state, &off, &q, answer, model::now_secs()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use recipe_box::model::{MyFood, Nutrients};

    fn tdir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("rb-desktop-foods-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn with_my_food(d: &Path) -> Shared {
        let shared = Mutex::new(crate::load_state(d.to_path_buf()));
        shared.lock().unwrap().lib.my_foods.push(MyFood { id: 7, name: "Vanilla whey".into(), serving: "1 scoop".into(), serving_g: 31.0, per_serving: Nutrients { calories: Some(120.0), ..Default::default() }, ..Default::default() });
        shared
    }

    fn hit(code: &str, name: &str) -> OnlineFood {
        OnlineFood { code: code.into(), name: name.into(), brands: "Fage".into(), per100: Nutrients { calories: Some(59.0), ..Default::default() }, ..Default::default() }
    }

    #[test]
    fn online_search_respects_the_limit_and_keeps_local_results() {
        let d = tdir("limit");
        let shared = with_my_food(&d);
        let off = OffState::new(&d);
        for i in 0..8 {
            assert_eq!(begin(&off, 1000 + i), None);
        }
        assert_eq!(begin(&off, 1010), Some(50), "the ninth send is refused with the seconds to wait");
        assert_eq!(begin(&off, 1060), None, "and allowed once the oldest has left the minute");

        let local = |r: &OnlineResult| r.rows.iter().any(|x| x.key == "my:7");
        let r = finish(&shared, &off, "whey", off::OffAnswer::Offline, 1100);
        assert_eq!((r.status, r.added, local(&r)), ("offline", 0, true));
        let r = finish(&shared, &off, "whey", off::OffAnswer::Slow, 1100);
        assert_eq!((r.status, local(&r)), ("slow", true));
        let r = finish(&shared, &off, "greek yogurt", off::OffAnswer::Found(vec![hit("0123", "Greek Yogurt")]), 1100);
        assert_eq!((r.status, r.added), ("ok", 1));
        let found = r.rows.iter().find(|x| x.key == "off:0123").expect("the hit joins the list");
        assert_eq!(found.tag, "Open Food Facts");

        let fresh = OffState::new(&d);
        let r = finish(&shared, &fresh, "whey", off::OffAnswer::Limited(30), 2000);
        assert_eq!((r.status, r.retry_in, local(&r)), ("limited", 30, true));
        assert_eq!(begin(&fresh, 2010), Some(20), "a hard stop refuses later sends without a request");
        assert_eq!(begin(&fresh, 2030), None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
