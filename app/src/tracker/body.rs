//! Body measurements kept in the journal month files: one live value per day and measure, stored canonically
//! (kg, cm, percent or a plain number) and converted only at the edge.

use crate::tracker::day::Day;
use crate::tracker::diary;
use crate::tracker::goals;
use crate::tracker::journal::{BodyEntry, Journal};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a measure's number means, which decides the values it can hold.
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum MeasureKind {
    /// Kilograms.
    Mass,
    /// Centimetres.
    Length,
    /// Percent of the body.
    Percent,
    /// A plain number.
    #[default]
    Number,
}

/// A measure the user added to the built-in list (D-19). It lives in the profile; `archived` hides it from new
/// entries while keeping the ones already logged.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(default)]
pub struct CustomMeasure {
    pub uid: String,
    pub name: String,
    pub kind: MeasureKind,
    pub archived: bool,
}

/// The measures every install has: id, name and kind.
pub const BUILT_IN: [(&str, &str, MeasureKind); 8] = [
    ("weight", "Weight", MeasureKind::Mass),
    ("body_fat", "Body fat", MeasureKind::Percent),
    ("waist", "Waist", MeasureKind::Length),
    ("hips", "Hips", MeasureKind::Length),
    ("chest", "Chest", MeasureKind::Length),
    ("neck", "Neck", MeasureKind::Length),
    ("arms", "Arms", MeasureKind::Length),
    ("thighs", "Thighs", MeasureKind::Length),
];

/// The most a body weight can be, in kg.
pub const MAX_MASS_KG: f64 = 500.0;
/// The most a length can be, in cm.
pub const MAX_LENGTH_CM: f64 = 400.0;

pub const BAD_MASS: &str = "That weight isn't possible. Enter a number above 0 and up to 500 kg.";
pub const BAD_LENGTH: &str = "That measurement isn't possible. Enter a number above 0 and up to 400 cm.";
pub const BAD_PERCENT: &str = "That percentage isn't possible. Enter a number above 0 and below 100.";
pub const BAD_NUMBER: &str = "That number isn't possible. Enter a number above 0.";
pub const FUTURE_DAY: &str = "A body measurement can't be logged for a future day.";
pub const NO_MEASURE: &str = "That measure isn't in your list any more.";

/// Check one value against its kind; Err is the sentence to show. NaN and infinity are never a value.
pub fn check_value(kind: MeasureKind, v: f64) -> Result<(), &'static str> {
    let ok = v.is_finite()
        && v > 0.0
        && match kind {
            MeasureKind::Mass => v <= MAX_MASS_KG,
            MeasureKind::Length => v <= MAX_LENGTH_CM,
            MeasureKind::Percent => v < 100.0,
            MeasureKind::Number => true,
        };
    if ok {
        return Ok(());
    }
    Err(match kind {
        MeasureKind::Mass => BAD_MASS,
        MeasureKind::Length => BAD_LENGTH,
        MeasureKind::Percent => BAD_PERCENT,
        MeasureKind::Number => BAD_NUMBER,
    })
}

/// What `set_value` did: the uid of the entry now holding the value and, when it replaced one, the entry as it was.
#[derive(Clone, Debug, PartialEq)]
pub struct SetBody {
    pub uid: String,
    pub before: Option<BodyEntry>,
}

/// Log one measurement for a day. The same day and measure replace the live entry in place (same uid), so
/// there is never two for one day. A future day, an unknown measure and an impossible value are refused.
pub fn set_value(j: &mut Journal, day: &str, today: &str, measure: &str, value: f64, now: u64) -> Result<SetBody, String> {
    let d = Day::parse(day)?;
    let t = Day::parse(today)?;
    if d.as_str() > t.as_str() {
        return Err(FUTURE_DAY.into());
    }
    let kind = match BUILT_IN.iter().find(|(id, _, _)| *id == measure) {
        Some((_, _, k)) => *k,
        None => j.profile()?.measures.iter().find(|m| m.uid == measure && !m.archived).map(|m| m.kind).ok_or(NO_MEASURE)?,
    };
    check_value(kind, value)?;
    let body = &mut j.month_mut(d.month())?.body;
    if let Some(e) = body.iter_mut().find(|e| e.deleted_at.is_none() && e.day == day && e.measure == measure) {
        let before = e.clone();
        e.value = value;
        e.modified = now;
        return Ok(SetBody { uid: e.uid.clone(), before: Some(before) });
    }
    let uid = diary::new_uid();
    body.push(BodyEntry { uid: uid.clone(), day: day.into(), logged_at: now, modified: now, deleted_at: None, measure: measure.into(), value });
    Ok(SetBody { uid, before: None })
}

/// The weight a target is worked out from, and where it came from.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeightBasis {
    pub kg: f64,
    /// True when the number is the smoothed trend rather than one weigh-in.
    pub trend: bool,
    /// The day of the latest weigh-in on or before the day judged.
    pub day: String,
}

/// Weigh-ins it takes in the last [`TREND_WINDOW_DAYS`] days before the formula uses the trend (D-06; RESEARCH A8).
pub const TREND_MIN_WEIGH_INS: usize = 5;
/// The window those weigh-ins must fall in, ending on the day judged.
pub const TREND_WINDOW_DAYS: i32 = 28;
/// The weight the trend moves toward a new reading each day: the Hacker's Diet 10% a day.
const TREND_ALPHA_PER_DAY: f64 = 0.1;
/// A typed weight this far from the last weigh-in, or this share of it (the larger), is asked about once (D-21; RESEARCH A12).
const PLAUSIBLE_MIN_KG: f64 = 2.0;
const PLAUSIBLE_SHARE: f64 = 0.05;

/// Every live weigh-in on or before `upto` as (day number, kg, day), ascending and one per day (a second one on
/// a day can't happen through `set_value`, but a merged or restored file might hold it: the later logged wins).
/// A month that won't open is skipped.
fn live_weights(j: &mut Journal, upto: &str) -> Vec<(i32, f64, String)> {
    let Ok(u) = Day::parse(upto) else { return vec![] };
    let months: Vec<String> = j.months_with_data().into_iter().filter(|m| m.as_str() <= u.month()).collect();
    let mut by_day: BTreeMap<i32, (u64, f64, String)> = BTreeMap::new();
    for m in &months {
        let Ok(month) = j.month(m) else { continue };
        for e in month.body.iter().filter(|e| e.deleted_at.is_none() && e.measure == "weight" && e.day.as_str() <= u.as_str()) {
            let Ok(n) = diary::day_number(&e.day) else { continue };
            if by_day.get(&n).is_none_or(|(at, _, _)| e.logged_at > *at) {
                by_day.insert(n, (e.logged_at, e.value, e.day.clone()));
            }
        }
    }
    by_day.into_iter().map(|(n, (_, kg, day))| (n, kg, day)).collect()
}

/// Every live weigh-in on or before `upto`: (day number, kg), ascending, one per day.
pub fn weight_points(j: &mut Journal, upto: &str) -> Vec<(i32, f64)> {
    live_weights(j, upto).into_iter().map(|(n, kg, _)| (n, kg)).collect()
}

/// The smoothed weight at each point: an exponentially weighted average that moves toward each reading by 10% a
/// day (the Hacker's Diet smoothing, cited). A gap of `gap` days moves it by `1 - 0.9^gap`, so a missed week
/// counts for more than one reading (RESEARCH A8). The first value is the first weigh-in. Points come in ascending.
pub fn trend(points: &[(i32, f64)]) -> Vec<(i32, f64)> {
    let mut out: Vec<(i32, f64)> = Vec::with_capacity(points.len());
    for &(day, kg) in points {
        let t = match out.last() {
            None => kg,
            Some(&(prev_day, prev)) => prev + (1.0 - (1.0 - TREND_ALPHA_PER_DAY).powi((day - prev_day).max(1))) * (kg - prev),
        };
        out.push((day, t));
    }
    out
}

/// The weight to work from on `day`, from the body log only (D-06): the trend at the latest weigh-in once there are
/// [`TREND_MIN_WEIGH_INS`] in the 28 days ending on `day`, else the latest weigh-in itself. A weigh-in after `day`
/// never counts, so a past day keeps the weight it had.
pub fn weight_basis(j: &mut Journal, day: &str) -> Option<WeightBasis> {
    let d = Day::parse(day).ok()?;
    let points = live_weights(j, d.as_str());
    let (_, latest, latest_day) = points.last()?.clone();
    let today = diary::day_number(d.as_str()).ok()?;
    let recent = points.iter().filter(|p| p.0 > today - TREND_WINDOW_DAYS).count();
    if recent >= TREND_MIN_WEIGH_INS {
        let series: Vec<(i32, f64)> = points.iter().map(|p| (p.0, p.1)).collect();
        let smoothed = trend(&series).last()?.1;
        return Some(WeightBasis { kg: smoothed, trend: true, day: latest_day });
    }
    Some(WeightBasis { kg: latest, trend: false, day: latest_day })
}

/// What the body log says about a typed weight.
#[derive(Clone, Debug, PartialEq)]
pub enum WeightCheck {
    Ok,
    /// Far from the last weigh-in: ask once, with this sentence.
    Confirm(String),
    /// Not a weight at all.
    Refused(String),
}

/// Judge a typed weight against the last weigh-in. Outside 0 to 500 kg (or not a number) is refused; a change
/// strictly greater than max(2 kg, 5% of the last weigh-in) is asked about once; anything else, including a
/// change exactly at that line, goes through. The one boundary rule for every weight the person types.
pub fn check_weight(previous_kg: Option<f64>, new_kg: f64, unit: goals::MassUnit) -> WeightCheck {
    if check_value(MeasureKind::Mass, new_kg).is_err() {
        return WeightCheck::Refused(BAD_MASS.into());
    }
    let Some(prev) = previous_kg else { return WeightCheck::Ok };
    let change = new_kg - prev;
    if change.abs() > PLAUSIBLE_MIN_KG.max(PLAUSIBLE_SHARE * prev) {
        let way = if change < 0.0 { "less" } else { "more" };
        return WeightCheck::Confirm(format!("That's {} {way} than your last weigh-in. Save anyway?", goals::mass_change_text(change, unit)));
    }
    WeightCheck::Ok
}

/// The latest live weigh-in before `day`. An entry on `day` itself is the one being replaced, so it doesn't count.
pub fn previous_weight(j: &mut Journal, day: &str) -> Option<f64> {
    let n = diary::day_number(day).ok()?;
    live_weights(j, day).into_iter().rev().find(|p| p.0 < n).map(|p| p.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tdir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("rb-body-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    const TODAY: &str = "2026-11-17";

    #[test]
    fn a_weigh_in_is_replaced_in_place_and_read_as_of_a_day() {
        let d = tdir("replace");
        let mut j = Journal::open(d.clone());
        let first = set_value(&mut j, TODAY, TODAY, "weight", 80.0, 100).unwrap();
        assert_eq!(first.before, None);
        let second = set_value(&mut j, TODAY, TODAY, "weight", 79.5, 200).unwrap();
        assert_eq!(second.uid, first.uid);
        let before = second.before.unwrap();
        assert_eq!((before.value, before.modified), (80.0, 100));
        let m = j.month("2026-11").unwrap();
        assert_eq!(m.body.len(), 1);
        assert_eq!((m.body[0].value, m.body[0].modified, m.body[0].logged_at), (79.5, 200, 100));
        let b = weight_basis(&mut j, "2026-11-30").unwrap();
        assert_eq!((b.kg, b.trend, b.day.as_str()), (79.5, false, TODAY));
        assert_eq!(weight_basis(&mut j, "2026-11-16"), None);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn weight_basis_looks_back_across_months_and_skips_deleted() {
        let d = tdir("months");
        let mut j = Journal::open(d.clone());
        set_value(&mut j, "2026-09-10", TODAY, "weight", 82.0, 1).unwrap();
        set_value(&mut j, "2026-11-05", TODAY, "weight", 81.0, 2).unwrap();
        set_value(&mut j, "2026-11-05", TODAY, "waist", 90.0, 3).unwrap();
        j.save_dirty().unwrap();
        let mut fresh = Journal::open(d.clone());
        assert_eq!(weight_basis(&mut fresh, "2026-10-20").map(|b| b.kg), Some(82.0), "a later weigh-in never enters an earlier day");
        assert_eq!(weight_basis(&mut fresh, "2026-12-01").map(|b| b.kg), Some(81.0));
        for e in &mut fresh.month_mut("2026-11").unwrap().body {
            e.deleted_at = Some(9);
        }
        assert_eq!(weight_basis(&mut fresh, "2026-12-01").map(|b| b.kg), Some(82.0), "a deleted entry is not a weigh-in");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn set_value_refuses_what_cannot_be_a_measurement() {
        let d = tdir("refuse");
        let mut j = Journal::open(d.clone());
        let mut put = |day: &str, m: &str, v: f64| set_value(&mut j, day, TODAY, m, v, 1).map(|_| ());
        assert_eq!(put("2026-11-18", "weight", 80.0), Err(FUTURE_DAY.into()));
        for bad in [f64::NAN, f64::INFINITY, 0.0, -1.0, 500.1] {
            assert_eq!(put(TODAY, "weight", bad), Err(BAD_MASS.into()), "{bad}");
        }
        assert_eq!(put(TODAY, "weight", 500.0), Ok(()));
        assert_eq!(put(TODAY, "waist", 400.1), Err(BAD_LENGTH.into()));
        assert_eq!(put(TODAY, "body_fat", 100.0), Err(BAD_PERCENT.into()));
        assert_eq!(put(TODAY, "body_fat", 99.9), Ok(()));
        assert_eq!(put(TODAY, "nope", 1.0), Err(NO_MEASURE.into()));
        assert!(put("2026-02-30", "weight", 80.0).unwrap_err().contains("isn't a valid date"));
        let _ = fs::remove_dir_all(&d);
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn trend_ewma() {
        assert_eq!(trend(&[(0, 80.0)]), vec![(0, 80.0)]);
        assert_eq!(trend(&[]), vec![]);
        let t = trend(&[(0, 80.0), (1, 81.0)]);
        assert!(near(t[1].1, 80.1), "{t:?}");
        // a gap of three days weighs the new reading by 1 - 0.9^3 = 0.271
        let t = trend(&[(0, 80.0), (3, 81.0)]);
        assert!(near(t[1].1, 80.271), "{t:?}");
        assert_eq!(t.iter().map(|p| p.0).collect::<Vec<_>>(), [0, 3]);
    }

    #[test]
    fn weight_basis_uses_trend_once_there_are_enough() {
        let d = tdir("trend");
        let mut j = Journal::open(d.clone());
        // logged out of order, across the 4th and the 1st
        for (day, kg) in [("2026-11-03", 81.0), ("2026-11-01", 80.0), ("2026-11-04", 81.5), ("2026-11-02", 80.5)] {
            set_value(&mut j, day, "2026-11-30", "weight", kg, 1).unwrap();
        }
        assert_eq!(weight_points(&mut j, "2026-11-30").iter().map(|p| p.1).collect::<Vec<_>>(), [80.0, 80.5, 81.0, 81.5], "ascending, one per day");
        let b = weight_basis(&mut j, "2026-11-04").unwrap();
        assert_eq!((b.kg, b.trend, b.day.as_str()), (81.5, false, "2026-11-04"), "four weigh-ins: the latest one");
        set_value(&mut j, "2026-11-05", "2026-11-30", "weight", 82.0, 1).unwrap();
        let b = weight_basis(&mut j, "2026-11-05").unwrap();
        assert!(b.trend && near(b.kg, 80.45245), "{b:?}");
        assert_eq!(b.day, "2026-11-05");
        // weigh-ins after the day are ignored: on the 4th there were only four
        let b = weight_basis(&mut j, "2026-11-04").unwrap();
        assert_eq!((b.kg, b.trend), (81.5, false));
        // five weigh-ins spread over more than 28 days are not a trend
        let far = tdir("trend-far");
        let mut k = Journal::open(far.clone());
        for (day, kg) in [("2026-09-01", 90.0), ("2026-09-20", 89.0), ("2026-10-10", 88.0), ("2026-10-30", 87.0), ("2026-11-17", 86.0)] {
            set_value(&mut k, day, "2026-11-30", "weight", kg, 1).unwrap();
        }
        let b = weight_basis(&mut k, "2026-11-17").unwrap();
        assert_eq!((b.kg, b.trend), (86.0, false));
        let _ = fs::remove_dir_all(&d);
        let _ = fs::remove_dir_all(&far);
    }

    #[test]
    fn check_weight_asks_once() {
        use goals::MassUnit::{Kg, Lb};
        let ask = |prev: Option<f64>, new: f64| check_weight(prev, new, Kg);
        assert_eq!(ask(Some(80.0), 84.1), WeightCheck::Confirm("That's 4.1 kg more than your last weigh-in. Save anyway?".into()));
        assert_eq!(ask(Some(80.0), 84.0), WeightCheck::Ok, "exactly at max(2 kg, 5%) does not ask");
        assert_eq!(ask(Some(80.0), 75.9), WeightCheck::Confirm("That's 4.1 kg less than your last weigh-in. Save anyway?".into()));
        assert_eq!(ask(Some(80.0), 82.0), WeightCheck::Ok);
        assert_eq!(ask(Some(150.0), 157.0), WeightCheck::Ok, "5% of 150 is 7.5");
        assert_eq!(ask(Some(150.0), 157.6), WeightCheck::Confirm("That's 7.6 kg more than your last weigh-in. Save anyway?".into()));
        assert_eq!(ask(None, 70.0), WeightCheck::Ok);
        for bad in [0.0, -3.0, 500.1, f64::NAN, f64::INFINITY] {
            assert_eq!(ask(Some(80.0), bad), WeightCheck::Refused(BAD_MASS.into()), "{bad}");
        }
        assert_eq!(ask(None, 500.0), WeightCheck::Ok);
        // the sentence is in the person's unit
        assert_eq!(check_weight(Some(80.0), 90.0, Lb), WeightCheck::Confirm("That's 22 lb more than your last weigh-in. Save anyway?".into()));
    }

    #[test]
    fn the_previous_weigh_in_is_the_one_before_the_day() {
        let d = tdir("previous");
        let mut j = Journal::open(d.clone());
        assert_eq!(previous_weight(&mut j, TODAY), None);
        set_value(&mut j, "2026-11-10", TODAY, "weight", 80.0, 1).unwrap();
        set_value(&mut j, TODAY, TODAY, "weight", 79.0, 2).unwrap();
        assert_eq!(previous_weight(&mut j, TODAY), Some(80.0), "the entry on the day itself is the one being replaced");
        assert_eq!(previous_weight(&mut j, "2026-11-10"), None);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_custom_measure_works_until_it_is_archived() {
        let d = tdir("custom");
        let mut j = Journal::open(d.clone());
        j.profile_mut().unwrap().measures.push(CustomMeasure { uid: "c1".into(), name: "Steps".into(), kind: MeasureKind::Number, archived: false });
        assert!(set_value(&mut j, TODAY, TODAY, "c1", 8000.0, 1).is_ok());
        j.profile_mut().unwrap().measures[0].archived = true;
        assert_eq!(set_value(&mut j, TODAY, TODAY, "c1", 9000.0, 2).map(|_| ()), Err(NO_MEASURE.into()));
        let _ = fs::remove_dir_all(&d);
    }
}
