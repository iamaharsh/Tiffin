//! The daily calorie target and macro goals, worked out from the profile and the body log. Every clamp lives
//! here in the crate, never in a UI, so a later web or mobile build shows the same numbers and sentences.

use crate::tracker::day::Day;
use crate::tracker::journal::Profile;
use serde::{Deserialize, Serialize};

/// Sex for the resting-energy formula (the offset) and the lowest target.
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Sex {
    Male,
    Female,
    Other,
}

/// How active an ordinary day is, without workouts (they are logged and added on top).
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Activity {
    Sitting,
    Light,
    OnFeet,
    Physical,
}

impl Activity {
    /// The multiplier on resting energy.
    pub fn factor(self) -> f64 {
        match self {
            Activity::Sitting => 1.2,
            Activity::Light => 1.375,
            Activity::OnFeet => 1.55,
            Activity::Physical => 1.725,
        }
    }
}

/// What the person wants their weight to do.
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum GoalKind {
    Lose,
    #[default]
    Maintain,
    Gain,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum MassUnit {
    #[default]
    Kg,
    Lb,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum HeightUnit {
    #[default]
    Cm,
    FtIn,
}

/// The units the person types and reads in (D-02). Values are stored in kg and cm whatever these say.
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq, Default)]
#[serde(default)]
pub struct UnitChoice {
    pub height: HeightUnit,
    pub weight: MassUnit,
    pub rate: MassUnit,
    pub goal_weight: MassUnit,
}

/// How one macro is set. Stored as `{"mode": "grams", "value": 150}`; `rest` has no value.
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(tag = "mode", content = "value", rename_all = "snake_case")]
pub enum MacroMode {
    /// A fixed number of grams; the percent follows the calories.
    Grams(f64),
    /// A share of the day's calories; the grams follow the calories.
    Percent(f64),
    /// Grams for each kg of body weight (protein only).
    PerKg(f64),
    /// Whatever calories the other two leave (carbs or fat only, one of them).
    Rest,
}

/// The three macro settings. A new one is the Balanced preset (20/50/30).
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct MacroSpec {
    pub protein: MacroMode,
    pub carbs: MacroMode,
    pub fat: MacroMode,
}

impl Default for MacroSpec {
    fn default() -> Self {
        MacroSpec { protein: MacroMode::Percent(20.0), carbs: MacroMode::Percent(50.0), fat: MacroMode::Percent(30.0) }
    }
}

/// A named kind of day: a calorie offset from the base target and its own macros (D-11).
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Template {
    pub id: u32,
    pub name: String,
    pub kcal_offset: i32,
    pub macros: MacroSpec,
}

/// One dated, complete set of targets. The target in force on a day is the last record whose `effective_from`
/// is on or before it, so changing anything later never touches an earlier day (GOAL-06).
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct TargetSet {
    /// `YYYY-MM-DD`, checked with `Day::parse` when it is saved.
    pub effective_from: String,
    /// The base target in force, already clamped. Every consumer reads this one number.
    pub kcal: i32,
    /// What the calculation gave, kept for reference when `manual_kcal` is the number in force.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculated_kcal: Option<i32>,
    /// The person's own number (D-05), when they chose one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual_kcal: Option<i32>,
    /// The lowest a day's number can be in this record (a weekday template is raised to it).
    pub floor_kcal: i32,
    /// The weight the calorie target was built on (the D-07 drift check). For Grams per kg it is only the
    /// fallback for a day with no weigh-in on or before it, never a replacement for the day's own weight (D-09).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis_weight_kg: Option<f64>,
    pub macros: MacroSpec,
    pub templates: Vec<Template>,
    /// The template id for each weekday; index 0 is Sunday, as `model::weekday`.
    pub week: [Option<u32>; 7],
    /// How much of a logged workout's energy is added back to the day, in percent (D-16).
    pub addback_pct: u8,
}

impl Default for TargetSet {
    fn default() -> Self {
        TargetSet {
            effective_from: String::new(),
            kcal: 0,
            calculated_kcal: None,
            manual_kcal: None,
            floor_kcal: 0,
            basis_weight_kg: None,
            macros: MacroSpec::default(),
            templates: vec![],
            week: [None; 7],
            addback_pct: 100,
        }
    }
}

/// Resting energy by the Mifflin-St Jeor formula. The Other offset is the midpoint of the two (D-03).
pub fn bmr(kg: f64, cm: f64, age: u32, sex: Sex) -> f64 {
    let s = match sex {
        Sex::Male => 5.0,
        Sex::Female => -161.0,
        Sex::Other => -78.0,
    };
    10.0 * kg + 6.25 * cm - 5.0 * age as f64 + s
}

/// Whole years between a birth date and `today`. Both come from the caller, never the clock; a birth date
/// after today is refused.
pub fn age_on(birth: &str, today: &str) -> Result<u32, String> {
    let (b, t) = (Day::parse(birth)?, Day::parse(today)?);
    if b.as_str() > t.as_str() {
        return Err("The birth date is in the future.".into());
    }
    let (b, t) = (b.as_str(), t.as_str());
    let years = t[..4].parse::<u32>().unwrap_or(0) - b[..4].parse::<u32>().unwrap_or(0);
    // not yet had this year's birthday: month-day text compares like the date
    Ok(if t[5..] < b[5..] { years - 1 } else { years })
}

/// One printed line of the working.
#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct Line {
    pub label: String,
    pub value: String,
}

/// Why a request was changed.
#[derive(Clone, Copy, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AdjustKind {
    Age,
    BmiGuard,
    RateCap,
    Floor,
    Manual,
}

/// One change the engine made to what was asked: the request, what it used, and the reason in a full sentence.
#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct Adjustment {
    pub kind: AdjustKind,
    pub original: String,
    pub adjusted: String,
    pub reason: String,
}

/// A thing wrong with an input, tied to the field it belongs to.
#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct Problem {
    pub field: String,
    pub text: String,
}

/// A worked-out calorie target and how it was reached.
#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct Breakdown {
    /// Always Resting energy, Daily activity, Maintenance, Goal, Your target, in that order.
    pub lines: Vec<Line>,
    /// In the order the clamps ran: age, BMI guard, rate cap, floor.
    pub adjustments: Vec<Adjustment>,
    pub bmr: f64,
    pub maintenance: i32,
    pub kcal: i32,
    pub floor_kcal: i32,
    /// The weekly change actually used, in kg.
    pub rate_kg_week: f64,
}

fn problem(field: &str, text: String) -> Problem {
    Problem { field: field.into(), text }
}

/// The calorie target for a profile and a weight, as of `today`. With anything missing it returns no target and
/// one problem per missing field; nothing is ever worked out from a default.
pub fn compute(p: &Profile, weight_kg: Option<f64>, today: &str) -> Result<Breakdown, Vec<Problem>> {
    let mut missing = vec![];
    let mut need = |ok: bool, field: &str| {
        if !ok {
            missing.push(problem(field, format!("Enter your {field}.")));
        }
    };
    need(p.sex.is_some(), "sex");
    need(p.birth_date.is_some(), "birth date");
    need(p.height_cm.is_some(), "height");
    need(p.activity.is_some(), "activity level");
    need(weight_kg.is_some(), "weight");
    let (Some(sex), Some(birth), Some(cm), Some(activity), Some(kg)) = (p.sex, p.birth_date.as_deref(), p.height_cm, p.activity, weight_kg) else {
        return Err(missing);
    };
    let age = age_on(birth, today).map_err(|e| vec![problem("birth date", e)])?;
    let resting = bmr(kg, cm, age, sex);
    let maintenance = (resting * activity.factor()).round() as i32;
    let rate = match p.goal {
        GoalKind::Maintain => 0.0,
        GoalKind::Lose => -p.rate_kg_week,
        GoalKind::Gain => p.rate_kg_week,
    };
    let change = (rate * 7700.0 / 7.0).round() as i32;
    let kcal = maintenance + change;
    Ok(Breakdown {
        lines: vec![
            Line { label: "Resting energy (Mifflin-St Jeor)".into(), value: format!("{}", resting.round() as i32) },
            Line { label: format!("Daily activity (x {})", activity.factor()), value: format!("{}", maintenance - resting.round() as i32) },
            Line { label: "Maintenance".into(), value: format!("{maintenance}") },
            Line { label: "Goal".into(), value: format!("{change}") },
            Line { label: "Your target".into(), value: format!("{kcal}") },
        ],
        adjustments: vec![],
        bmr: resting,
        maintenance,
        kcal,
        floor_kcal: 0,
        rate_kg_week: p.rate_kg_week,
    })
}

/// The record in force on `day`: the one with the greatest `effective_from` on or before it. Dates compare as
/// text (`YYYY-MM-DD`). A record whose date fails `Day::parse` (a hand-edited or restored file) is skipped, never fatal.
pub fn target_for_day<'a>(targets: &'a [TargetSet], day: &str) -> Option<&'a TargetSet> {
    targets.iter().filter(|t| Day::parse(&t.effective_from).is_ok() && t.effective_from.as_str() <= day).max_by(|a, b| a.effective_from.cmp(&b.effective_from))
}

/// Save a record: one with the same `effective_from` is replaced, otherwise it is inserted keeping the list ascending.
pub fn put_target(p: &mut Profile, t: TargetSet) {
    match p.targets.iter().position(|x| x.effective_from >= t.effective_from) {
        Some(i) if p.targets[i].effective_from == t.effective_from => p.targets[i] = t,
        Some(i) => p.targets.insert(i, t),
        None => p.targets.push(t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tracker::body;
    use crate::tracker::journal::Journal;
    use std::fs;

    fn tdir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("rb-goals-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn set(day: &str, kcal: i32) -> TargetSet {
        TargetSet { effective_from: day.into(), kcal, ..Default::default() }
    }

    #[test]
    fn a_profile_and_weigh_in_give_a_dated_target() {
        assert_eq!(age_on("2000-05-01", "2026-11-17"), Ok(26));
        assert_eq!(age_on("2000-11-17", "2026-11-17"), Ok(26), "the birthday itself counts");
        assert_eq!(age_on("2000-11-18", "2026-11-17"), Ok(25));
        assert!(age_on("2027-01-01", "2026-11-17").is_err());
        let d = tdir("dated");
        let mut j = Journal::open(d.clone());
        let today = "2026-11-17";
        {
            let p = j.profile_mut().unwrap();
            p.sex = Some(Sex::Male);
            p.birth_date = Some("2000-05-01".into());
            p.height_cm = Some(180.0);
            p.activity = Some(Activity::Light);
        }
        body::set_value(&mut j, today, today, "weight", 80.0, 1).unwrap();
        let w = body::weight_basis(&mut j, today).map(|b| b.kg);
        let b = compute(j.profile().unwrap(), w, today).unwrap();
        assert_eq!((b.bmr, b.kcal), (1800.0, 2475));
        put_target(j.profile_mut().unwrap(), set(today, b.kcal));
        j.save_dirty().unwrap();

        let mut fresh = Journal::open(d.clone());
        let t = &fresh.profile().unwrap().targets;
        assert_eq!(target_for_day(t, "2026-11-17").map(|t| t.kcal), Some(2475));
        assert_eq!(target_for_day(t, "2026-11-30").map(|t| t.kcal), Some(2475));
        assert_eq!(target_for_day(t, "2026-11-16"), None, "the day before has none");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn later_records_leave_earlier_days_alone() {
        let mut p = Profile::default();
        put_target(&mut p, set("2026-11-17", 2475));
        put_target(&mut p, set("2026-11-20", 1925));
        let kcal = |p: &Profile, day: &str| target_for_day(&p.targets, day).map(|t| t.kcal);
        assert_eq!((kcal(&p, "2026-11-18"), kcal(&p, "2026-11-20"), kcal(&p, "2026-12-01")), (Some(2475), Some(1925), Some(1925)));
        put_target(&mut p, set("2026-11-20", 1800));
        assert_eq!((p.targets.len(), kcal(&p, "2026-11-21")), (2, Some(1800)), "the same day replaces its record");
        put_target(&mut p, set("2026-11-10", 2600)); // inserted in order
        assert_eq!(p.targets.iter().map(|t| t.effective_from.as_str()).collect::<Vec<_>>(), ["2026-11-10", "2026-11-17", "2026-11-20"]);
        p.targets.push(set("2026-02-30", 999));
        assert_eq!(kcal(&p, "2026-12-01"), Some(1800), "a record with a bad date is skipped");
    }

    #[test]
    fn missing_fields_give_no_target_and_one_problem_each() {
        let p = Profile { height_cm: Some(180.0), ..Default::default() };
        let e = compute(&p, None, "2026-11-17").unwrap_err();
        assert_eq!(e.iter().map(|x| x.field.as_str()).collect::<Vec<_>>(), ["sex", "birth date", "activity level", "weight"]);
        assert_eq!(e[0].text, "Enter your sex.");
    }
}
