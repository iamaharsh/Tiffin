//! Open Food Facts search, only when the person presses Search Online; sends only the typed text.
//!
//! The service is an enhancement: every state it can be in (offline, slow, throttled) comes back
//! as an [`OffAnswer`], never as a failure of the app. Nothing here logs the query or the response.

use std::collections::{HashMap, VecDeque};
use std::io::Read;
use std::time::Duration;

use serde_json::Value;

use super::OnlineFood;
use crate::model::{Nutrients, APP_VERSION};

pub const OFF_SEARCH_URL: &str = "https://search.openfoodfacts.org/search";

/// Owner's contact for Open Food Facts (they ask apps to name themselves). Sent only to Open Food Facts.
// shortcut: hard-coded for testing only (owner decision, CONTEXT D-09); before the final release it must come from Settings or a user account, not the binary.
pub const OFF_CONTACT: &str = "harshb123456@outlook.com";

/// The User-Agent for every Open Food Facts request: `Tiffin/<version> (<contact>)`.
pub fn user_agent() -> String {
    format!("Tiffin/{} ({})", APP_VERSION, OFF_CONTACT)
}

pub const OFF_MIN_LETTERS: usize = 2;

/// The one rule for when a query may be sent online; the page shows it, the command enforces it.
pub fn query_ready(q: &str) -> bool {
    q.trim().chars().count() >= OFF_MIN_LETTERS
}

/// What came back from one online search.
#[derive(Debug, Clone, PartialEq)]
pub enum OffAnswer {
    Found(Vec<OnlineFood>),
    Empty,
    Offline,
    Slow,
    /// The service said to stop (429 or 503); the seconds to wait.
    Limited(u64),
}

/// Search Open Food Facts for `text`. One request, 8 s timeout, at most 2 MB read.
pub fn search(text: &str) -> OffAnswer {
    search_at(OFF_SEARCH_URL, text)
}

fn search_at(url: &str, text: &str) -> OffAnswer {
    let Ok(tls) = native_tls::TlsConnector::new() else { return OffAnswer::Slow };
    // no redirects: the host is fixed and a search never needs one
    let agent = ureq::AgentBuilder::new().tls_connector(std::sync::Arc::new(tls)).timeout(Duration::from_secs(8)).redirects(0).build();
    let sent = agent
        .get(url)
        .set("User-Agent", &user_agent())
        .query("q", text)
        .query("page_size", "20")
        .query("langs", "en")
        .query("fields", "code,product_name,brands,serving_size,serving_quantity,nutriments")
        .call();
    let resp = match sent {
        Ok(r) => r,
        Err(ureq::Error::Status(429 | 503, r)) => return OffAnswer::Limited(r.header("Retry-After").and_then(|s| s.trim().parse().ok()).unwrap_or(60)),
        Err(ureq::Error::Status(..)) => return OffAnswer::Slow,
        Err(ureq::Error::Transport(t)) => {
            return if matches!(t.kind(), ureq::ErrorKind::Dns | ureq::ErrorKind::ConnectionFailed) { OffAnswer::Offline } else { OffAnswer::Slow };
        }
    };
    if resp.status() != 200 {
        return OffAnswer::Slow;
    }
    let mut body = Vec::new();
    if resp.into_reader().take(2 * 1024 * 1024).read_to_end(&mut body).is_err() {
        return OffAnswer::Slow;
    }
    let Ok(v) = serde_json::from_slice::<Value>(&body) else { return OffAnswer::Slow };
    let hits = parse_hits(&v);
    if hits.is_empty() {
        OffAnswer::Empty
    } else {
        OffAnswer::Found(hits)
    }
}

/// A JSON number, or a number written as text; a missing, non-numeric or non-finite value is `None`.
fn num(v: &Value, key: &str) -> Option<f64> {
    let x = v.get(key)?;
    x.as_f64().or_else(|| x.as_str().and_then(|s| s.trim().parse().ok())).filter(|x| x.is_finite())
}

/// A bare weight such as "40 g" or "30ml".
fn bare_weight(s: &str) -> bool {
    let s = s.trim().to_lowercase();
    let n = ["ml", "oz", "g"].iter().find_map(|u| s.strip_suffix(u)).unwrap_or("");
    n.trim().parse::<f32>().is_ok()
}

/// The serving text without its gram weight: the unit list adds "(40 g)" itself, so "1 bar (40 g)" stays "1 bar"
/// and a bare "40 g" becomes "" (shown as "serving").
fn strip_weight(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(open) = rest.find('(') {
        let Some(close) = rest[open..].find(')') else { break };
        let inner = &rest[open + 1..open + close];
        out.push_str(&rest[..open]);
        if !bare_weight(inner) {
            out.push_str(&rest[open..open + close + 1]);
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if bare_weight(&out) { String::new() } else { out }
}

/// The foods in a search response (`hits`): brands as an array, energy from kcal, then kJ, per 100 g, sodium in mg,
/// a missing value is `None`. A product whose figures look wrong is flagged `suspect`. Codes are deduplicated with
/// leading zeros stripped, keeping the first.
pub fn parse_hits(v: &Value) -> Vec<OnlineFood> {
    let mut seen: HashMap<String, ()> = HashMap::new();
    let mut out = vec![];
    for h in v.get("hits").and_then(|h| h.as_array()).into_iter().flatten() {
        let code = h.get("code").and_then(|c| c.as_str().map(String::from).or_else(|| c.as_i64().map(|n| n.to_string()))).unwrap_or_default();
        let name = h.get("product_name").and_then(|n| n.as_str()).unwrap_or("").trim().to_string();
        let key = code.trim().trim_start_matches('0').to_string();
        if key.is_empty() || name.is_empty() || seen.insert(key, ()).is_some() {
            continue;
        }
        let brands = match h.get("brands") {
            Some(Value::Array(a)) => a.iter().filter_map(|b| b.as_str()).map(str::trim).filter(|b| !b.is_empty()).collect::<Vec<_>>().join(", "),
            Some(Value::String(s)) => s.trim().to_string(),
            _ => String::new(),
        };
        let n = h.get("nutriments").unwrap_or(&Value::Null);
        let kcal = num(n, "energy-kcal_100g").or_else(|| num(n, "energy-kj_100g").map(|kj| kj / 4.184)).or_else(|| num(n, "energy_100g").map(|kj| kj / 4.184));
        let g = |k: &str| num(n, k).map(|x| x as f32);
        let per100 = Nutrients {
            calories: kcal.map(|x| x as f32),
            protein_g: g("proteins_100g"),
            fat_g: g("fat_100g"),
            carbs_g: g("carbohydrates_100g"),
            fiber_g: g("fiber_100g"),
            sugar_g: g("sugars_100g"),
            sodium_mg: num(n, "sodium_100g").map(|x| (x * 1000.0) as f32),
        };
        let serving_g = num(h, "serving_quantity").filter(|x| *x > 0.0).map(|x| x as f32).unwrap_or(0.0);
        let serving = if serving_g > 0.0 { h.get("serving_size").and_then(|s| s.as_str()).map(strip_weight).unwrap_or_default() } else { String::new() };
        out.push(OnlineFood { code, name, brands, suspect: is_suspect(&per100), per100, serving, serving_g, ..Default::default() });
    }
    out
}

/// Calories far from 4P + 4C + 9F (more than 25% and more than 10 kcal off), or a macro above 100 g in 100 g.
fn is_suspect(n: &Nutrients) -> bool {
    let macros = [n.protein_g, n.carbs_g, n.fat_g];
    if macros.iter().flatten().any(|m| *m > 100.0) {
        return true;
    }
    match (n.calories, n.protein_g, n.carbs_g, n.fat_g) {
        (Some(k), Some(p), Some(c), Some(f)) => {
            let expected = 4.0 * p + 4.0 * c + 9.0 * f;
            (k - expected).abs() > 0.25 * expected.max(10.0 * 4.0)
        }
        _ => false,
    }
}

/// Online searches allowed in any rolling minute (OFF documents 10 a minute and a ban for more).
pub const OFF_PER_MINUTE: usize = 8;

/// Counts online sends so the command can refuse the next one before any request is made.
#[derive(Debug, Default)]
pub struct Limiter {
    sent: VecDeque<u64>,
    blocked_until: u64,
}

impl Limiter {
    /// Records a send at `now` (seconds) and says `Ok`, or says `Err(seconds to wait)` and records nothing.
    pub fn allow(&mut self, now: u64) -> Result<(), u64> {
        if now < self.blocked_until {
            return Err(self.blocked_until - now);
        }
        while self.sent.front().is_some_and(|t| t + 60 <= now) {
            self.sent.pop_front();
        }
        if self.sent.len() >= OFF_PER_MINUTE {
            return Err(self.sent[0] + 60 - now);
        }
        self.sent.push_back(now);
        Ok(())
    }

    /// The service said stop: refuse everything until `now + secs`.
    pub fn block(&mut self, now: u64, secs: u64) {
        self.blocked_until = now + secs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn user_agent_names_tiffin_and_the_contact() {
        assert_eq!(user_agent(), format!("Tiffin/{} (harshb123456@outlook.com)", APP_VERSION));
    }

    #[test]
    fn short_queries_are_not_ready() {
        assert!(!query_ready("") && !query_ready("a") && !query_ready("  a  "));
        assert!(query_ready("ab") && query_ready("él") && query_ready(" ab "));
    }

    #[test]
    fn off_hit_parse_array_brands_and_kj() {
        let v = json!({"hits": [
            {"code": "0894700010137", "brands": ["Chobani"], "product_name": "Nonfat Greek Yogurt",
             "nutriments": {"carbohydrates_100g": 3.53, "energy-kcal_100g": 52.9, "fat_100g": 0, "proteins_100g": 9.41, "sodium_100g": 0.0382, "sugars_100g": 3.53}},
            {"code": "111", "product_name": "Kilojoule Bar", "nutriments": {"energy-kj_100g": 418.4}},
            {"code": "222", "product_name": "", "nutriments": {}},
            {"code": "333", "product_name": "Text numbers", "brands": "A, B", "serving_quantity": "40", "serving_size": "1 bar (40 g)", "nutriments": {"energy-kcal_100g": "120"}}
        ]});
        let f = parse_hits(&v);
        assert_eq!(f.len(), 3, "the hit without a name is skipped");
        assert_eq!(f[0].brands, "Chobani");
        assert!((f[0].per100.calories.unwrap() - 52.9).abs() < 0.01);
        assert!((f[0].per100.sodium_mg.unwrap() - 38.2).abs() < 0.01);
        assert_eq!((f[0].per100.fiber_g, f[0].serving_g, f[0].serving.as_str()), (None, 0.0, ""));
        assert_eq!(f[1].per100.calories, Some(100.0));
        // a serving that already holds its weight keeps only the name; the unit list adds the "(40 g)"
        assert_eq!((f[2].brands.as_str(), f[2].per100.calories, f[2].serving_g, f[2].serving.as_str()), ("A, B", Some(120.0), 40.0, "1 bar"));
    }

    #[test]
    fn serving_text_loses_its_weight() {
        assert_eq!(strip_weight("1 bar (40 g)"), "1 bar");
        assert_eq!(strip_weight("2 cookies (30g) (about)"), "2 cookies (about)");
        assert_eq!(strip_weight("40 g"), "");
        assert_eq!(strip_weight("1 scoop"), "1 scoop");
    }

    #[test]
    fn off_dedupes_leading_zero_codes() {
        let v = json!({"hits": [{"code": "00043963", "product_name": "Soup"}, {"code": "0043963", "product_name": "Soup again"}, {"code": "7", "product_name": "Other"}]});
        let f = parse_hits(&v);
        assert_eq!(f.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Soup", "Other"]);
    }

    #[test]
    fn off_suspect_values_are_flagged() {
        let v = json!({"hits": [
            {"code": "1", "product_name": "Bad", "nutriments": {"energy-kcal_100g": 0.39, "proteins_100g": 78.8, "carbohydrates_100g": 1, "fat_100g": 1}},
            {"code": "2", "product_name": "Over", "nutriments": {"proteins_100g": 150}},
            {"code": "3", "product_name": "Fine", "nutriments": {"energy-kcal_100g": 52.9, "proteins_100g": 9.41, "carbohydrates_100g": 3.53, "fat_100g": 0}},
            {"code": "4", "product_name": "Water", "nutriments": {"energy-kcal_100g": 0, "proteins_100g": 0, "carbohydrates_100g": 0, "fat_100g": 0}},
            {"code": "5", "product_name": "Only kcal", "nutriments": {"energy-kcal_100g": 300}}
        ]});
        let s: Vec<bool> = parse_hits(&v).iter().map(|f| f.suspect).collect();
        assert_eq!(s, [true, true, false, false, false]);
    }

    #[test]
    fn unreachable_service_reads_as_offline() {
        // nothing listens on port 9 of this machine: no real network is touched
        assert_eq!(search_at("http://127.0.0.1:9/search", "yogurt"), OffAnswer::Offline);
    }

    #[test]
    fn limiter_allows_8_then_reports_wait() {
        let mut l = Limiter::default();
        for i in 0..8 {
            assert_eq!(l.allow(1000 + i), Ok(()));
        }
        assert_eq!(l.allow(1010), Err(50), "oldest send at 1000 leaves the window at 1060");
        assert_eq!(l.allow(1060), Ok(()), "the oldest has left");
        assert_eq!(l.allow(1060), Err(1), "1001 leaves at 1061");
        let mut b = Limiter::default();
        b.block(2000, 30);
        assert_eq!(b.allow(2010), Err(20));
        assert_eq!(b.allow(2030), Ok(()));
    }
}
