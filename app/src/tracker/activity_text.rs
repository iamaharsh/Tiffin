//! How a Compendium activity name reads for this person. The table writes speeds in mph, paces in min/mile, swimming rates in yards a
//! minute and loads in lb or kg, in whichever mix its source used; here they come out in the person's own units (km/h, min/km, metres a
//! minute and kg, or mph, min/mile, yards a minute and lb), the reference codes the table carries ("Taylor Code 150") are left off, and a
//! range is always "a to b" (the table also writes "12-13.9", "5.5 -5.8" and "5.0 - 5.9", where a lone dash reads as a minus sign).
//! The name kept with a logged workout is the table's own words (D-17b), so this is only how a name is shown: a change of units changes
//! every entry at once. A custom activity is the person's own words and never passes through here.

use crate::tracker::goals::{MassUnit, SpeedUnit, UnitChoice, KG_PER_LB};

const KM_PER_MILE: f64 = 1.609344;
const M_PER_YARD: f64 = 0.9144;

/// What a measure measures. Speed and mass are the two a name can write in both systems; pace and swimming rate follow the speed unit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dim {
    Speed,
    Pace,
    Swim,
    Mass,
}

/// Every unit word a name uses, longest first so "lbs" isn't read as "lb". The flag is true for the metric ones.
const UNITS: [(&str, Dim, bool); 10] = [
    ("yards/minute", Dim::Swim, false),
    ("yards/min", Dim::Swim, false),
    ("min/mile", Dim::Pace, false),
    ("pounds", Dim::Mass, false),
    ("pound", Dim::Mass, false),
    ("km/h", Dim::Speed, true),
    ("mph", Dim::Speed, false),
    ("lbs", Dim::Mass, false),
    ("lb", Dim::Mass, false),
    ("kg", Dim::Mass, true),
];

/// Slips in the table's wording, put right where they are found. The last two are mistyped conversions: 5.0 to 5.5 mph is 8.0 to 8.9 km/h, as the
/// treadmill row of the same speeds says, and the biathlon row beside "8 km/h (5 mph)" can't be 5 mph at 10.7 km/h as well.
const FIXES: [(&str, &str); 4] = [
    ("restistance", "resistance"),
    ("Kettle bell", "Kettlebell"),
    ("(8.8 to 8.9 km/h)", "(8.0 to 8.9 km/h)"),
    ("10.7 km/h (5 mph)", "10.7 km/h (6.6 mph)"),
];

/// Rows that keep their reference code: without it each would read exactly like another row with a different MET ("Basketball, officiating" is
/// 5.8 and its coded twin 7.0). shortcut: a list found by `the_whole_table_reads_in_either_system`, which names any new pair, add the coded row here.
const KEEP_CODE: [&str; 2] = ["Basketball, officiating (Taylor Code 500)", "Tennis, doubles (Taylor Code 430)"];

/// A measure in a name: "5.0 to 5.2 mph", ">19 mph", "20-30 kg". The text is borrowed from the name; `start..end` is where it sits in it.
#[derive(Debug)]
struct Measure<'a> {
    start: usize,
    end: usize,
    dim: Dim,
    metric: bool,
    /// "<", ">", "~" or "≥ " as written, or empty
    prefix: &'a str,
    lo: f64,
    /// a range's join as written (" to ", "-", " - ", where it starts and ends in the name) and its second number
    to: Option<(usize, usize, f64)>,
}

/// A number at `i`: digits with an optional decimal part. Returns it and where it ends.
fn number(s: &str, i: usize) -> Option<(f64, usize)> {
    let b = s.as_bytes();
    let mut j = i;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    if j == i {
        return None;
    }
    if j + 1 < b.len() && b[j] == b'.' && b[j + 1].is_ascii_digit() {
        j += 1;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
    }
    s[i..j].parse().ok().map(|v| (v, j))
}

/// `i` moved past any spaces.
fn spaces(s: &str, i: usize) -> usize {
    i + s[i..].bytes().take_while(|c| *c == b' ').count()
}

/// The measure that starts at `i`, if one does: an optional sign, a number or a range of two, any spaces, then a unit word that ends a word.
fn measure_at(s: &str, i: usize) -> Option<Measure<'_>> {
    // a measure starts at a word's edge, never inside a longer number or word
    if s[..i].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '.') {
        return None;
    }
    let after_sign = match s[i..].chars().next() {
        Some(c @ ('<' | '>' | '~' | '≥' | '≤')) => spaces(s, i + c.len_utf8()),
        _ => i,
    };
    let (lo, mut k) = number(s, after_sign)?;
    let mut to = None;
    let a = spaces(s, k);
    let join = if s[a..].starts_with("to ") {
        Some(2)
    } else if s[a..].starts_with('-') {
        Some(1)
    } else if s[a..].starts_with('–') {
        Some('–'.len_utf8())
    } else {
        None
    };
    if let Some(n) = join {
        let b = spaces(s, a + n);
        if let Some((hi, e)) = number(s, b) {
            to = Some((k, b, hi));
            k = e;
        }
    }
    let u = spaces(s, k);
    let (word, dim, metric) = UNITS.iter().find(|(w, ..)| s[u..].get(..w.len()).is_some_and(|t| t.eq_ignore_ascii_case(w)))?;
    let end = u + word.len();
    if s[end..].chars().next().is_some_and(char::is_alphanumeric) {
        return None;
    }
    Some(Measure { start: i, end, dim: *dim, metric: *metric, prefix: &s[i..after_sign], lo, to })
}

fn find_measures(s: &str) -> Vec<Measure<'_>> {
    let mut out = vec![];
    let mut i = 0;
    while i < s.len() {
        match measure_at(s, i) {
            Some(m) => {
                i = m.end;
                out.push(m);
            }
            None => i += s[i..].chars().next().map_or(1, char::len_utf8),
        }
    }
    out
}

/// A load to one decimal under 10 and whole above it, with no ".0": 4.5, 22.
fn load_text(v: f64) -> String {
    if v >= 10.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}").trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// A pace in minutes as minutes and seconds: 7.456 is "7:27".
fn pace_text(minutes: f64) -> String {
    let secs = (minutes * 60.0).round() as u32;
    format!("{}:{:02}", secs / 60, secs % 60)
}

impl Measure<'_> {
    /// This measure in the other system: km/h for mph and back, min/km for min/mile, metres for yards, kg for lb and back.
    fn converted(&self) -> String {
        let (f, unit): (fn(f64) -> String, &str) = match (self.dim, self.metric) {
            (Dim::Speed, true) => (|v| format!("{:.1}", v / KM_PER_MILE), "mph"),
            (Dim::Speed, false) => (|v| format!("{:.1}", v * KM_PER_MILE), "km/h"),
            (Dim::Pace, _) => (|v| pace_text(v / KM_PER_MILE), "min/km"),
            (Dim::Swim, _) => (|v| format!("{:.0}", v * M_PER_YARD), "m/min"),
            (Dim::Mass, true) => (|v| load_text(v / KG_PER_LB), "lb"),
            (Dim::Mass, false) => (|v| load_text(v * KG_PER_LB), "kg"),
        };
        match self.to {
            Some((.., hi)) => format!("{}{} to {} {unit}", self.prefix, f(self.lo), f(hi)),
            None => format!("{}{} {unit}", self.prefix, f(self.lo)),
        }
    }
}

/// Every range a measure holds, joined as "a to b": "8.9 -9.3 km/h" would read as a minus sign beside "4 to 4.2 mph". Only the join inside a
/// measure is touched, so a grade like "-10% to -15%" stays as it is.
fn ranges_as_to(s: &str) -> String {
    let mut out = s.to_string();
    for m in find_measures(s).iter().rev() {
        if let Some((from, to, _)) = m.to {
            out.replace_range(from..to, " to ");
        }
    }
    out
}

/// The name with every measure in the person's units. A quantity the table gives twice, once in each system, the second in brackets ("4.0 to
/// 4.4 mph (6.4 to 7.0 km/h)"), is said once, in the person's own, where the first stood; any other measure in the wrong system is worked out.
fn convert(s: &str, units: &UnitChoice) -> String {
    let want = |d: Dim| if d == Dim::Mass { units.weight == MassUnit::Kg } else { units.speed == SpeedUnit::Kmh };
    let found = find_measures(s);
    let mut done = vec![false; found.len()];
    let mut edits: Vec<(usize, usize, String)> = vec![];
    for dim in [Dim::Speed, Dim::Mass] {
        let same: Vec<usize> = (0..found.len()).filter(|&n| found[n].dim == dim).collect();
        let [first, second] = same[..] else { continue };
        let (a, b) = (&found[first], &found[second]);
        let bracketed = s[..b.start].ends_with('(') && s[b.end..].starts_with(')');
        if a.metric == b.metric || !bracketed {
            continue;
        }
        if a.metric != want(dim) {
            edits.push((a.start, a.end, s[b.start..b.end].to_string()));
        }
        edits.push((s[..b.start - 1].trim_end().len(), b.end + 1, String::new()));
        (done[first], done[second]) = (true, true);
    }
    for (n, m) in found.iter().enumerate() {
        if !done[n] && m.metric != want(m.dim) {
            edits.push((m.start, m.end, m.converted()));
        }
    }
    edits.sort_by_key(|e| std::cmp::Reverse(e.0));
    let mut out = s.to_string();
    for (from, to, text) in edits {
        out.replace_range(from..to, &text);
    }
    out
}

/// The table's wording without its reference codes, slips and lower-case starts: "gardening, general (Taylor Code 590)" is "Gardening, general",
/// and a bare "Tap" is "Tap dancing".
fn tidy(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    let markers: &[&str] = if KEEP_CODE.contains(&s.as_str()) { &["(formerly code"] } else { &["(Taylor Code", "(formerly code"] };
    for marker in markers {
        while let Some(i) = s.find(marker) {
            let Some(len) = s[i..].find(')') else { break };
            s.replace_range(s[..i].trim_end().len()..i + len + 1, "");
        }
    }
    // the table puts this one last: "..., includes former code 11200"
    const FORMER: &str = ", includes former code ";
    if let Some(i) = s.find(FORMER).filter(|i| s[i + FORMER.len()..].chars().all(|c| c.is_ascii_digit())) {
        s.truncate(i);
    }
    for (bad, good) in FIXES {
        s = s.replace(bad, good);
    }
    if s == "Tap" {
        s = "Tap dancing".into();
    }
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ").replace(" ,", ",").replace(" )", ")");
    let s = s.trim_end_matches(',');
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// A Compendium activity's name as this person reads it.
pub fn shown(raw: &str, units: &UnitChoice) -> String {
    convert(&ranges_as_to(&tidy(raw)), units)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CA: UnitChoice = UnitChoice { height: crate::tracker::goals::HeightUnit::Cm, weight: MassUnit::Lb, rate: MassUnit::Lb, goal_weight: MassUnit::Lb, speed: SpeedUnit::Kmh };
    const US: UnitChoice = UnitChoice { speed: SpeedUnit::Mph, ..CA };
    const METRIC: UnitChoice = UnitChoice { weight: MassUnit::Kg, rate: MassUnit::Kg, goal_weight: MassUnit::Kg, ..CA };
    const UK: UnitChoice = UnitChoice { speed: SpeedUnit::Mph, ..METRIC };

    fn each(raw: &str, expect: [(&UnitChoice, &str); 4]) {
        for (u, want) in expect {
            assert_eq!(shown(raw, u), want, "{raw:?} for {u:?}");
        }
    }

    #[test]
    fn speeds_and_paces_follow_the_speed_unit() {
        // CA is lb and km/h, US lb and mph, METRIC kg and km/h, UK kg and mph
        each("Running, 5.0 to 5.2 mph (12 min/mile)", [(&CA, "Running, 8.0 to 8.4 km/h (7:27 min/km)"), (&US, "Running, 5.0 to 5.2 mph (12 min/mile)"), (&METRIC, "Running, 8.0 to 8.4 km/h (7:27 min/km)"), (&UK, "Running, 5.0 to 5.2 mph (12 min/mile)")]);
        each("Running, 7 mph (8.5 min/mile)", [(&CA, "Running, 11.3 km/h (5:17 min/km)"), (&US, "Running, 7 mph (8.5 min/mile)"), (&METRIC, "Running, 11.3 km/h (5:17 min/km)"), (&UK, "Running, 7 mph (8.5 min/mile)")]);
        // a range is "a to b" however the table joined it, a prefix sign stays, and a name with two speeds converts both
        each("Bicycling, 12-13.9 mph, leisure, moderate effort", [(&CA, "Bicycling, 19.3 to 22.4 km/h, leisure, moderate effort"), (&US, "Bicycling, 12 to 13.9 mph, leisure, moderate effort"), (&METRIC, "Bicycling, 19.3 to 22.4 km/h, leisure, moderate effort"), (&UK, "Bicycling, 12 to 13.9 mph, leisure, moderate effort")]);
        each("Bicycling, 16-19 mph, racing/not drafting or >19 mph drafting, very fast", [(&CA, "Bicycling, 25.7 to 30.6 km/h, racing/not drafting or >30.6 km/h drafting, very fast"), (&US, "Bicycling, 16 to 19 mph, racing/not drafting or >19 mph drafting, very fast"), (&METRIC, "Bicycling, 25.7 to 30.6 km/h, racing/not drafting or >30.6 km/h drafting, very fast"), (&UK, "Bicycling, 16 to 19 mph, racing/not drafting or >19 mph drafting, very fast")]);
        each("Running, 5.5 -5.8 mph", [(&CA, "Running, 8.9 to 9.3 km/h"), (&US, "Running, 5.5 to 5.8 mph"), (&METRIC, "Running, 8.9 to 9.3 km/h"), (&UK, "Running, 5.5 to 5.8 mph")]);
        // a range already in the person's units is still joined the same way, and a grade's signs are not a range
        each("Running, 5.0 - 5.9 mph, -10% to -15% grade", [(&CA, "Running, 8.0 to 9.5 km/h, -10% to -15% grade"), (&US, "Running, 5.0 to 5.9 mph, -10% to -15% grade"), (&METRIC, "Running, 8.0 to 9.5 km/h, -10% to -15% grade"), (&UK, "Running, 5.0 to 5.9 mph, -10% to -15% grade")]);
        each("Running, 8.9 -9.3 km/h", [(&CA, "Running, 8.9 to 9.3 km/h"), (&US, "Running, 5.5 to 5.8 mph"), (&METRIC, "Running, 8.9 to 9.3 km/h"), (&UK, "Running, 5.5 to 5.8 mph")]);
        each("Running, 6–6.3 mph (10 min/mile)", [(&CA, "Running, 9.7 to 10.1 km/h (6:13 min/km)"), (&US, "Running, 6 to 6.3 mph (10 min/mile)"), (&METRIC, "Running, 9.7 to 10.1 km/h (6:13 min/km)"), (&UK, "Running, 6 to 6.3 mph (10 min/mile)")]);
        each("Bicycling, <10 mph, leisure", [(&CA, "Bicycling, <16.1 km/h, leisure"), (&US, "Bicycling, <10 mph, leisure"), (&METRIC, "Bicycling, <16.1 km/h, leisure"), (&UK, "Bicycling, <10 mph, leisure")]);
        // a speed the table gives in km/h only comes out in mph for a mph reader
        each("Rollerskiing, 10-15 km/h, 2-5 degree incline", [(&CA, "Rollerskiing, 10 to 15 km/h, 2-5 degree incline"), (&US, "Rollerskiing, 6.2 to 9.3 mph, 2-5 degree incline"), (&METRIC, "Rollerskiing, 10 to 15 km/h, 2-5 degree incline"), (&UK, "Rollerskiing, 6.2 to 9.3 mph, 2-5 degree incline")]);
        // swimming rates are yards a minute in the table; grades, degrees and other units are left alone
        each("Swimming, crawl, slow speed, 30-45 yards/minute, moderate effort", [(&CA, "Swimming, crawl, slow speed, 27 to 41 m/min, moderate effort"), (&US, "Swimming, crawl, slow speed, 30 to 45 yards/minute, moderate effort"), (&METRIC, "Swimming, crawl, slow speed, 27 to 41 m/min, moderate effort"), (&UK, "Swimming, crawl, slow speed, 30 to 45 yards/minute, moderate effort")]);
        each("Swimming, crawl, fast speed, ~75 yards/minute, vigorous effort", [(&CA, "Swimming, crawl, fast speed, ~69 m/min, vigorous effort"), (&US, "Swimming, crawl, fast speed, ~75 yards/minute, vigorous effort"), (&METRIC, "Swimming, crawl, fast speed, ~69 m/min, vigorous effort"), (&UK, "Swimming, crawl, fast speed, ~75 yards/minute, vigorous effort")]);
        assert_eq!(shown("Walking, treadmill, 3.0 mph, 5% grade, 100 to 120 skips/min", &CA), "Walking, treadmill, 4.8 km/h, 5% grade, 100 to 120 skips/min");
    }

    #[test]
    fn a_quantity_written_twice_is_said_once() {
        each("Walking, 4.0 to 4.4 mph (6.4 to 7.0 km/h), level, firm surface, very brisk pace", [
            (&CA, "Walking, 6.4 to 7.0 km/h, level, firm surface, very brisk pace"),
            (&US, "Walking, 4.0 to 4.4 mph, level, firm surface, very brisk pace"),
            (&METRIC, "Walking, 6.4 to 7.0 km/h, level, firm surface, very brisk pace"),
            (&UK, "Walking, 4.0 to 4.4 mph, level, firm surface, very brisk pace"),
        ]);
        // the km/h came first
        each("Roller blading, in-line skating, 14.4 km/h (9.0 mph), recreational pace", [
            (&CA, "Roller blading, in-line skating, 14.4 km/h, recreational pace"),
            (&US, "Roller blading, in-line skating, 9.0 mph, recreational pace"),
            (&METRIC, "Roller blading, in-line skating, 14.4 km/h, recreational pace"),
            (&UK, "Roller blading, in-line skating, 9.0 mph, recreational pace"),
        ]);
        // the second copy is not beside the first
        each("Walking, treadmill, 1.2 to 1.9 mph, 0% grade (1.9 to 3.0 km/h)", [
            (&CA, "Walking, treadmill, 1.9 to 3.0 km/h, 0% grade"),
            (&US, "Walking, treadmill, 1.2 to 1.9 mph, 0% grade"),
            (&METRIC, "Walking, treadmill, 1.9 to 3.0 km/h, 0% grade"),
            (&UK, "Walking, treadmill, 1.2 to 1.9 mph, 0% grade"),
        ]);
        each("Biathalon training, 5 degree incline, 10.7 km/h (5 mph), with/without rifle", [
            (&CA, "Biathalon training, 5 degree incline, 10.7 km/h, with/without rifle"),
            (&US, "Biathalon training, 5 degree incline, 6.6 mph, with/without rifle"),
            (&METRIC, "Biathalon training, 5 degree incline, 10.7 km/h, with/without rifle"),
            (&UK, "Biathalon training, 5 degree incline, 6.6 mph, with/without rifle"),
        ]);
        // a mistyped conversion in the table is put right
        assert_eq!(shown("Walking, 5.0 to 5.5 mph (8.8 to 8.9 km/h), level, firm surface", &CA), "Walking, 8.0 to 8.9 km/h, level, firm surface");
        // speed and weight are separate: a load in kg and a speed in mph each follow their own unit
        each("Walking, treadmill, 2.5 mph, 0% grade, 5 to 20 degrees C, 40 lb (18.2 kg) load", [
            (&CA, "Walking, treadmill, 4.0 km/h, 0% grade, 5 to 20 degrees C, 40 lb load"),
            (&US, "Walking, treadmill, 2.5 mph, 0% grade, 5 to 20 degrees C, 40 lb load"),
            (&METRIC, "Walking, treadmill, 4.0 km/h, 0% grade, 5 to 20 degrees C, 18.2 kg load"),
            (&UK, "Walking, treadmill, 2.5 mph, 0% grade, 5 to 20 degrees C, 18.2 kg load"),
        ]);
    }

    #[test]
    fn measures_that_are_not_a_bracketed_copy_are_each_worked_out() {
        // two speeds and the second is a different quantity, not in brackets: nothing is merged
        assert_eq!(shown("Cycling, 10 mph then 12 mph", &CA), "Cycling, 16.1 km/h then 19.3 km/h");
        // three: the first is not the bracketed copy's twin
        assert_eq!(shown("Cycling, 10 mph, then 12 mph (19.3 km/h)", &US), "Cycling, 10 mph, then 12 mph (12.0 mph)");
        assert_eq!(shown("Cycling, 10 mph, then 12 mph (19.3 km/h)", &CA), "Cycling, 16.1 km/h, then 19.3 km/h (19.3 km/h)");
    }

    #[test]
    fn loads_follow_the_weight_unit() {
        each("Food shopping with or without a grocery cart; carrying a 10 lb bag; standing or walking", [
            (&CA, "Food shopping with or without a grocery cart; carrying a 10 lb bag; standing or walking"),
            (&US, "Food shopping with or without a grocery cart; carrying a 10 lb bag; standing or walking"),
            (&METRIC, "Food shopping with or without a grocery cart; carrying a 4.5 kg bag; standing or walking"),
            (&UK, "Food shopping with or without a grocery cart; carrying a 4.5 kg bag; standing or walking"),
        ]);
        assert_eq!(shown("Carrying moderate loads up stairs, moving boxes, 25-49 lbs", &METRIC), "Carrying moderate loads up stairs, moving boxes, 11 to 22 kg");
        assert_eq!(shown("Standing, moderate-to-heavy effort, manual labor, lifting ≥ 50 lbs, heavy maintenance", &METRIC), "Standing, moderate-to-heavy effort, manual labor, lifting ≥ 23 kg, heavy maintenance");
        assert_eq!(shown("Shoveling, more than 16 lbs/minute, deep digging", &METRIC), "Shoveling, more than 7.3 kg/minute, deep digging");
        assert_eq!(shown("Soldiers, military marching, 1.5-2.5 mph, 10 to 30 kg load", &CA), "Soldiers, military marching, 2.4 to 4.0 km/h, 22 to 66 lb load");
        assert_eq!(shown("Forestry, ax chopping, slow, 1.25 kg axe, 19 blows/min, moderate effort", &CA), "Forestry, ax chopping, slow, 2.8 lb axe, 19 blows/min, moderate effort");
        assert_eq!(shown("Carrying 5 to 14 lb (2.3 to 6.4 kg) load (e.g. suitcase, boxes, groceries), level ground, moderate pace", &METRIC), "Carrying 2.3 to 6.4 kg load (e.g. suitcase, boxes, groceries), level ground, moderate pace");
        assert_eq!(shown("Carrying 5 to 14 lb (2.3 to 6.4 kg) load (e.g. suitcase, boxes, groceries), level ground, moderate pace", &US), "Carrying 5 to 14 lb load (e.g. suitcase, boxes, groceries), level ground, moderate pace");
        // a word that only looks like a unit is left alone
        assert_eq!(shown("Pound, combination of Pilates and body movements with drumming", &METRIC), "Pound, combination of Pilates and body movements with drumming");
    }

    #[test]
    fn plain_names() {
        assert_eq!(shown("Calisthenics, light or moderate effort, general (e.g., back exercises), going up & down from floor (Taylor Code 150)", &CA), "Calisthenics, light or moderate effort, general (e.g., back exercises), going up & down from floor");
        assert_eq!(shown("Swimming, lake, ocean, river (Taylor Codes 280, 295)", &CA), "Swimming, lake, ocean, river");
        assert_eq!(shown("Walking, treadmill (Taylor Code xxx), light", &CA), "Walking, treadmill, light");
        assert_eq!(shown("Carpentry, outside house, (Taylor Code 640)", &CA), "Carpentry, outside house");
        assert_eq!(shown("Rock or mountain climbing (Taylor Code 060), (formerly code 17120)", &CA), "Rock or mountain climbing");
        assert_eq!(shown("Farming, vigorous effort (e.g., baling hay, cleaning barn), includes former code 11200", &CA), "Farming, vigorous effort (e.g., baling hay, cleaning barn)");
        assert_eq!(shown("Bicycling, interactive virtual cycling, indoor cycle ergometer,", &CA), "Bicycling, interactive virtual cycling, indoor cycle ergometer");
        // words that only look like a code are the table's own
        assert_eq!(shown("Hooping (formerly known as hula\u{ae} hooping)", &CA), "Hooping (formerly known as hula\u{ae} hooping)");
        // a code that tells two rows apart stays
        assert_eq!(shown("Basketball, officiating (Taylor Code 500)", &CA), "Basketball, officiating (Taylor Code 500)");
        assert_eq!(shown("Basketball, officiating", &CA), "Basketball, officiating");
        assert_eq!(shown("gardening, general", &CA), "Gardening, general");
        assert_eq!(shown("Tap", &CA), "Tap dancing");
        assert_eq!(shown("Body weight restistance exercises (e.g., squat, lunge, push-up, crunch), general", &CA), "Body weight resistance exercises (e.g., squat, lunge, push-up, crunch), general");
        assert_eq!(shown("Kettle bell swings", &CA), "Kettlebell swings");
        assert_eq!(shown("  Yoga,  Hatha ", &CA), "Yoga, Hatha");
        assert_eq!(shown("", &CA), "");
    }

    /// The compiled table's rows as (heading, MET as printed, description, listed); none in a stand-in build.
    fn rows() -> Vec<(&'static str, &'static str, &'static str, bool)> {
        include_str!("../../data/mets.tsv")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let f: Vec<&str> = l.trim_end_matches(['\r', '\n']).split('\t').collect();
                (f.len() >= 6 && f[3].parse::<f64>().is_ok()).then(|| (f[2], f[3], f[4], f[5].trim() != "hidden"))
            })
            .collect()
    }

    /// Every row of the compiled table, in every mix of units.
    #[test]
    fn the_whole_table_reads_in_either_system() {
        let rows = rows();
        if rows.is_empty() {
            return;
        }
        assert!(rows.len() > 1000, "{} rows", rows.len());
        for units in [CA, US, METRIC, UK] {
            // what each listed row reads as, to catch two different rows made to read alike
            let mut read: Vec<(String, &str, &str, &str)> = vec![];
            for &(heading, met, raw, listed) in &rows {
                let out = shown(raw, &units);
                assert_eq!(shown(&out, &units), out, "{raw:?} changes when shown again");
                let coded = out.contains("Taylor") || out.contains("ormer code") || out.contains("ormerly code");
                assert!((!coded || KEEP_CODE.contains(&raw)) && !out.contains("  ") && !out.contains(" ,") && !out.ends_with(',') && out.chars().next().is_some_and(|c| !c.is_lowercase()), "{raw:?} -> {out:?}");
                let (before, now) = (find_measures(raw), find_measures(&out));
                assert!(now.len() <= before.len(), "{raw:?} -> {out:?} gained a measure");
                for (n, x) in now.iter().enumerate() {
                    let want = if x.dim == Dim::Mass { units.weight == MassUnit::Kg } else { units.speed == SpeedUnit::Kmh };
                    assert_eq!(x.metric, want, "{raw:?} -> {out:?} still has {:?} in the other system", &out[x.start..x.end]);
                    assert!(x.to.map_or(true, |(a, b, _)| &out[a..b] == " to "), "{raw:?} -> {out:?} writes {:?} as a range without \"to\"", &out[x.start..x.end]);
                    assert!(now[..n].iter().all(|y| out[y.start..y.end] != out[x.start..x.end]) || before.len() > now.len() || raw_repeats(raw), "{raw:?} -> {out:?} says {:?} twice", &out[x.start..x.end]);
                }
                if listed {
                    read.push((out, heading, met, raw));
                }
            }
            for (i, a) in read.iter().enumerate() {
                for b in &read[..i] {
                    assert!(a.0 != b.0 || a.1 != b.1 || a.2 == b.2, "{:?} and {:?} read alike but are MET {} and {} ({:?})", a.3, b.3, a.2, b.2, a.0);
                }
            }
        }
    }

    /// A name that says the same measure twice in the table itself.
    fn raw_repeats(raw: &str) -> bool {
        let m = find_measures(raw);
        m.iter().enumerate().any(|(n, x)| m[..n].iter().any(|y| raw[y.start..y.end] == raw[x.start..x.end]))
    }
}
