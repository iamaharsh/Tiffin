//! Body measurements kept in the journal month files: one live value per day and measure, stored canonically
//! (kg, cm, percent or a plain number) and converted only at the edge.

use crate::tracker::day::Day;
use crate::tracker::diary;
use crate::tracker::journal::{BodyEntry, Journal};
use serde::{Deserialize, Serialize};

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
    /// True when the number is a smoothed trend rather than one weigh-in (04-02 adds the trend rule).
    pub trend: bool,
    /// The day of the weigh-in used.
    pub day: String,
}

/// The latest live weight on or before `day`, from the body log only (D-06). Months are searched newest first
/// and the search stops at the first that has one; a month that won't open is skipped. A weigh-in after `day`
/// never counts, so a past day keeps the weight it had.
pub fn weight_basis(j: &mut Journal, day: &str) -> Option<WeightBasis> {
    let d = Day::parse(day).ok()?;
    let months: Vec<String> = j.months_with_data().into_iter().filter(|m| m.as_str() <= d.month()).collect();
    for m in months.iter().rev() {
        let Ok(month) = j.month(m) else { continue };
        let best = month.body.iter().filter(|e| e.deleted_at.is_none() && e.measure == "weight" && e.day.as_str() <= day).max_by(|a, b| a.day.cmp(&b.day).then(a.logged_at.cmp(&b.logged_at)));
        if let Some(e) = best {
            return Some(WeightBasis { kg: e.value, trend: false, day: e.day.clone() });
        }
    }
    None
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
