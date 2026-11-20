//! Exercise logged into the journal month files, estimated from MET values as net calories and frozen at log time (D-17b).
//! A custom activity lives in profile.json; nothing here ever writes the cited activity table.

use crate::tracker::body;
use crate::tracker::day::Day;
use crate::tracker::diary::new_uid;
use crate::tracker::goals::{self, kcal_text};
use crate::tracker::journal::{CustomActivity, ExerciseBasis, ExerciseEntry, ExerciseSource, Journal};
use serde::{Deserialize, Serialize};

pub const BAD_MINUTES: &str = "Enter a duration above 0 minutes.";
pub const TOO_LONG: &str = "A day has 1,440 minutes. Enter a shorter duration.";
pub const BAD_KCAL: &str = "Enter calories from 0 to 10,000.";
pub const NO_ACTIVITY: &str = "That activity isn't in the list.";
pub const NO_CUSTOM: &str = "That activity isn't in your list any more.";
pub const NO_WEIGHT_NOTE: &str = "Add a weight to estimate calories, or enter your own number below.";
const MAX_MINUTES: f64 = 1440.0;
const MAX_KCAL: f64 = 10_000.0;
const MAX_MET: f64 = 30.0;
const MAX_KCAL_PER_HOUR: f64 = 3_000.0;
const MAX_ACTIVITIES: usize = 200;
const NAME_CHARS: usize = 60;

/// The energy above resting, in kcal: (MET - 1) x kg x hours, never below 0. Resting is left out because
/// the daily target already covers it (the carried-forward net rule).
pub fn net_kcal(met: f64, kg: f64, minutes: f64) -> f64 {
    (met - 1.0).max(0.0) * kg * minutes / 60.0
}

/// An activity the page picked: a row of the bundled table by id, or one of the person's own by uid.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ActivityRef {
    Compendium(String),
    Custom(String),
}

/// A number to two places with no trailing zeros: 4.8 is "4.8", 45.0 is "45".
fn trim(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// A MET value as people read it, always with a decimal: "7.5", "14.0".
pub(crate) fn met_str(met: f64) -> String {
    let s = trim(met);
    if s.contains('.') {
        s
    } else {
        format!("{s}.0")
    }
}

/// "45 min", "37.5 min".
pub(crate) fn minutes_text(minutes: f64) -> String {
    format!("{} min", trim(minutes))
}

fn check_minutes(minutes: f64) -> Result<f64, String> {
    if !minutes.is_finite() || minutes <= 0.0 {
        Err(BAD_MINUTES.into())
    } else if minutes > MAX_MINUTES {
        Err(TOO_LONG.into())
    } else {
        Ok(minutes)
    }
}

fn check_kcal(kcal: Option<f64>) -> Result<Option<f64>, String> {
    match kcal {
        Some(k) if !k.is_finite() || !(0.0..=MAX_KCAL).contains(&k) => Err(BAD_KCAL.into()),
        k => Ok(k),
    }
}

/// The calories an activity gives for `minutes` at `weight_kg`; None for a MET activity with no weight (unknown, never 0).
fn estimate_kcal(basis: &ExerciseBasis, weight_kg: Option<f64>, minutes: f64) -> Option<f64> {
    match basis {
        ExerciseBasis::Met(met) => weight_kg.map(|kg| net_kcal(*met, kg, minutes)),
        ExerciseBasis::KcalPerHour(rate) => Some(rate * minutes / 60.0),
    }
}

fn resolve(j: &mut Journal, r: &ActivityRef) -> Result<(String, ExerciseSource, ExerciseBasis), String> {
    match r {
        ActivityRef::Custom(uid) => {
            let a = j.profile()?.activities.iter().find(|a| a.uid == *uid).ok_or(NO_CUSTOM)?;
            Ok((a.name.clone(), ExerciseSource::Custom(uid.clone()), a.basis.clone()))
        }
        ActivityRef::Compendium(_) => Err(NO_ACTIVITY.into()),
    }
}

/// What an activity would give for a duration, with the working shown. Nothing is written.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Estimate {
    pub kcal: Option<i32>,
    /// "288", or "–" when the weight isn't known.
    pub kcal_text: String,
    /// "5.8 MET − 1 resting = 4.8, 80.0 kg, 45 min"
    pub working: Option<String>,
    /// "Using your latest weigh-in, 80.0 kg (Nov 17)."
    pub weight_text: Option<String>,
    pub note: Option<&'static str>,
}

pub fn estimate(j: &mut Journal, day: &str, r: &ActivityRef, minutes: f64) -> Result<Estimate, String> {
    let d = Day::parse(day)?;
    check_minutes(minutes)?;
    let (_, _, basis) = resolve(j, r)?;
    let unit = j.profile().map(|p| p.units.weight).unwrap_or_default();
    let mins = trim(minutes);
    Ok(match basis {
        ExerciseBasis::KcalPerHour(rate) => {
            let k = (rate * minutes / 60.0).round() as i32;
            Estimate { kcal: Some(k), kcal_text: kcal_text(k), working: Some(format!("{} kcal an hour, {mins} min. Counted as net.", trim(rate))), weight_text: None, note: None }
        }
        ExerciseBasis::Met(met) => match body::weight_basis(j, d.as_str()) {
            None => Estimate { kcal: None, kcal_text: "–".into(), working: None, weight_text: None, note: Some(NO_WEIGHT_NOTE) },
            Some(w) => {
                let k = net_kcal(met, w.kg, minutes).round() as i32;
                let kg = goals::mass_text(w.kg, unit);
                let weight_text = if w.trend { format!("Using your trend weight, {kg}.") } else { format!("Using your latest weigh-in, {kg} ({}).", goals::date_text(&w.day)) };
                Estimate { kcal: Some(k), kcal_text: kcal_text(k), working: Some(format!("{} MET \u{2212} 1 resting = {}, {kg}, {mins} min", met_str(met), trim((met - 1.0).max(0.0)))), weight_text: Some(weight_text), note: None }
            }
        },
    })
}

/// Log `minutes` of an activity on `day`. The name, source, MET, weight and estimate are frozen into the entry (D-17b); a MET entry with
/// no weight on record keeps an unknown estimate, which a typed `kcal_override` can still give calories. Returns the activity's name.
pub fn log(j: &mut Journal, day: &str, r: &ActivityRef, minutes: f64, kcal_override: Option<f64>, now: u64) -> Result<String, String> {
    let d = Day::parse(day)?;
    check_minutes(minutes)?;
    let kcal_override = check_kcal(kcal_override)?;
    let (name, source, basis) = resolve(j, r)?;
    let weight_kg = match basis {
        ExerciseBasis::Met(_) => body::weight_basis(j, d.as_str()).map(|w| w.kg),
        ExerciseBasis::KcalPerHour(_) => None,
    };
    let est_kcal = estimate_kcal(&basis, weight_kg, minutes);
    let e = ExerciseEntry { uid: new_uid(), day: d.as_str().into(), logged_at: now, modified: now, deleted_at: None, name: name.clone(), source, basis, minutes, weight_kg, est_kcal, kcal_override };
    j.month_mut(d.month())?.exercise.push(e);
    Ok(name)
}

/// Save one of the person's own activities in profile.json, never in the activity table (D-15). A missing uid makes a new one; a known uid is replaced.
/// Returns the uid.
pub fn save_activity(j: &mut Journal, mut a: CustomActivity) -> Result<String, String> {
    a.name = a.name.trim().chars().take(NAME_CHARS).collect::<String>().trim().to_string();
    if a.name.is_empty() {
        return Err("Give the activity a name.".into());
    }
    match a.basis {
        ExerciseBasis::Met(v) if !v.is_finite() || v <= 0.0 || v > MAX_MET => return Err("Enter a MET value above 0 and up to 30.".into()),
        ExerciseBasis::KcalPerHour(v) if !v.is_finite() || v <= 0.0 || v > MAX_KCAL_PER_HOUR => return Err("Enter calories per hour above 0 and up to 3,000.".into()),
        _ => {}
    }
    let list = &mut j.profile_mut()?.activities;
    if a.uid.is_empty() {
        a.uid = new_uid();
    }
    let uid = a.uid.clone();
    match list.iter().position(|x| x.uid == uid) {
        Some(i) => list[i] = a,
        None if list.len() >= MAX_ACTIVITIES => return Err(format!("You can keep up to {MAX_ACTIVITIES} activities. Delete one to add another.")),
        None => list.push(a),
    }
    Ok(uid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tracker::journal::BodyEntry;
    use std::fs;
    use std::path::PathBuf;

    pub(crate) fn tdir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rb-exercise-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    pub(crate) fn weigh(j: &mut Journal, day: &str, kg: f64) {
        j.month_mut(&day[..7]).unwrap().body.push(BodyEntry { uid: new_uid(), day: day.into(), logged_at: 1, modified: 1, measure: "weight".into(), value: kg, ..Default::default() });
    }

    pub(crate) fn mine(j: &mut Journal, name: &str, basis: ExerciseBasis) -> ActivityRef {
        ActivityRef::Custom(save_activity(j, CustomActivity { uid: String::new(), name: name.into(), basis }).unwrap())
    }

    fn entries(j: &mut Journal, month: &str) -> Vec<ExerciseEntry> {
        j.month(month).unwrap().exercise.clone()
    }

    #[test]
    fn net_formula() {
        assert!((net_kcal(7.5, 82.4, 45.0) - 401.7).abs() < 0.01);
        assert_eq!(net_kcal(1.0, 80.0, 60.0), 0.0);
        assert_eq!(net_kcal(0.9, 80.0, 60.0), 0.0);
    }

    #[test]
    fn log_freezes_weight_and_estimate() {
        let d = tdir("freeze");
        let mut j = Journal::open(d.clone());
        let r = mine(&mut j, "Bouldering", ExerciseBasis::Met(5.8));
        weigh(&mut j, "2026-11-17", 80.0);
        let name = log(&mut j, "2026-11-17", &r, 45.0, None, 100).unwrap();
        assert_eq!(name, "Bouldering");
        weigh(&mut j, "2026-11-18", 70.0);
        let e = entries(&mut j, "2026-11").remove(0);
        assert_eq!((e.weight_kg, e.kcal_override, e.minutes), (Some(80.0), None, 45.0));
        assert!((e.est_kcal.unwrap() - 288.0).abs() < 0.001, "{:?}", e.est_kcal);
        assert_eq!(e.basis, ExerciseBasis::Met(5.8));
        assert!(matches!(e.source, ExerciseSource::Custom(ref u) if !u.is_empty()));
        // a later weigh-in and a later day never move it
        assert!((entries(&mut j, "2026-11")[0].est_kcal.unwrap() - 288.0).abs() < 0.001);
        let est = estimate(&mut j, "2026-11-17", &r, 45.0).unwrap();
        assert_eq!((est.kcal, est.kcal_text.as_str()), (Some(288), "288"));
        assert_eq!(est.working.as_deref(), Some("5.8 MET \u{2212} 1 resting = 4.8, 80.0 kg, 45 min"));
        assert_eq!(est.weight_text.as_deref(), Some("Using your latest weigh-in, 80.0 kg (Nov 17)."));
        assert_eq!(entries(&mut j, "2026-11").len(), 1, "estimate writes nothing");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn unknown_weight_is_not_zero() {
        let d = tdir("noweight");
        let mut j = Journal::open(d.clone());
        let met = mine(&mut j, "Bouldering", ExerciseBasis::Met(5.8));
        let rate = mine(&mut j, "Rowing machine", ExerciseBasis::KcalPerHour(600.0));
        log(&mut j, "2026-11-17", &met, 45.0, None, 1).unwrap();
        log(&mut j, "2026-11-17", &rate, 30.0, None, 2).unwrap();
        log(&mut j, "2026-11-17", &met, 45.0, Some(250.0), 3).unwrap();
        let es = entries(&mut j, "2026-11");
        assert_eq!((es[0].weight_kg, es[0].est_kcal), (None, None));
        assert_eq!(es[1].est_kcal, Some(300.0));
        assert_eq!((es[2].est_kcal, es[2].kcal_override), (None, Some(250.0)));
        let est = estimate(&mut j, "2026-11-17", &met, 45.0).unwrap();
        assert_eq!((est.kcal, est.kcal_text.as_str(), est.note), (None, "–", Some(NO_WEIGHT_NOTE)));
        assert_eq!(estimate(&mut j, "2026-11-17", &rate, 30.0).unwrap().kcal, Some(300));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn custom_activity_rules() {
        let d = tdir("custom");
        let mut j = Journal::open(d.clone());
        let a = |name: &str, basis| CustomActivity { uid: String::new(), name: name.into(), basis };
        assert_eq!(save_activity(&mut j, a("  ", ExerciseBasis::Met(5.0))).unwrap_err(), "Give the activity a name.");
        for bad in [0.0, -1.0, f64::NAN, 30.5] {
            assert!(save_activity(&mut j, a("X", ExerciseBasis::Met(bad))).is_err(), "MET {bad}");
        }
        assert!(save_activity(&mut j, a("X", ExerciseBasis::KcalPerHour(3001.0))).is_err());
        assert!(save_activity(&mut j, a("X", ExerciseBasis::KcalPerHour(0.0))).is_err());
        let uid = save_activity(&mut j, a("Bouldering", ExerciseBasis::Met(5.8))).unwrap();
        assert_eq!(j.profile().unwrap().activities.len(), 1);
        // the same uid replaces, and a long name is cut
        let again = save_activity(&mut j, CustomActivity { uid: uid.clone(), name: "y".repeat(80), basis: ExerciseBasis::Met(6.0) }).unwrap();
        assert_eq!(again, uid);
        let p = j.profile().unwrap();
        assert_eq!((p.activities.len(), p.activities[0].name.chars().count(), p.activities[0].basis.clone()), (1, 60, ExerciseBasis::Met(6.0)));
        for i in 1..200 {
            save_activity(&mut j, a(&format!("A{i}"), ExerciseBasis::Met(3.0))).unwrap();
        }
        assert!(save_activity(&mut j, a("one too many", ExerciseBasis::Met(3.0))).is_err());
        // log refuses what a person can't have done
        let r = ActivityRef::Custom(uid);
        for bad in [0.0, -5.0, f64::NAN, 1441.0] {
            assert!(log(&mut j, "2026-11-17", &r, bad, None, 1).is_err(), "{bad} minutes");
        }
        assert!(log(&mut j, "2026-11-17", &r, 30.0, Some(-1.0), 1).is_err());
        assert!(log(&mut j, "2026-11-17", &r, 30.0, Some(f64::NAN), 1).is_err());
        assert!(log(&mut j, "2026-02-30", &r, 30.0, None, 1).unwrap_err().contains("isn't a valid date"));
        assert!(log(&mut j, "2026-11-17", &ActivityRef::Custom("nope".into()), 30.0, None, 1).is_err());
        assert!(log(&mut j, "2031-01-05", &r, 30.0, None, 1).is_ok(), "planning ahead is allowed");
        let _ = fs::remove_dir_all(&d);
    }
}
