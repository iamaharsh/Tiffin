//! The products Tiffin ships with, found by barcode: foods people sent from a photo of the pack's label (or typed from it),
//! checked before they went into `data/products.tsv`. They are searched the way the Open Food Facts products kept on the
//! device are (see [`merged`]), so a scan finds them offline. None is ever written to the cache.

use std::collections::HashSet;
use std::sync::OnceLock;

use super::off::{code_key, gtin_ok, is_suspect};
use super::OnlineFood;
use crate::model::Nutrients;

const TABLE: &str = include_str!("../../data/products.tsv");

/// The shipped products, read once. A table that doesn't read ships nothing rather than stopping the app (the test below fails first).
pub fn shipped() -> &'static [OnlineFood] {
    static ALL: OnceLock<Vec<OnlineFood>> = OnceLock::new();
    ALL.get_or_init(|| parse(TABLE).unwrap_or_default())
}

/// The one way the table writes a barcode: 13 digits, so a UPC-A gets a 0 in front. A diary entry keeps it for good.
pub(crate) fn canonical(code: &str) -> String {
    let code = code.trim();
    if code.len() == 12 { format!("0{code}") } else { code.to_string() }
}

/// Is this barcode one of the shipped products? A diary entry keeps the code as the table spells it.
pub fn is_shipped(code: &str) -> bool {
    shipped().iter().any(|f| f.code == code)
}

/// `online` with the shipped products first, and any online copy of one of their barcodes dropped, so a scan finds the checked copy.
pub fn merged(online: Vec<OnlineFood>) -> Vec<OnlineFood> {
    merge(shipped(), online)
}

// shortcut: the shipped list is copied on every search, fine for a few thousand products; borrow it instead past about 20,000.
pub(crate) fn merge(shipped: &[OnlineFood], online: Vec<OnlineFood>) -> Vec<OnlineFood> {
    let ours: HashSet<&str> = shipped.iter().map(|f| code_key(&f.code)).collect();
    let mut out = shipped.to_vec();
    out.extend(online.into_iter().filter(|f| !ours.contains(code_key(&f.code))));
    out
}

/// The table as products: 11 tab separated columns a line (see the table's notes), `#` and blank lines skipped. The error names the line.
fn parse(text: &str) -> Result<Vec<OnlineFood>, String> {
    let mut out: Vec<OnlineFood> = vec![];
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let bad = |what: &str| format!("products.tsv line {}: {what}", i + 1);
        let c: Vec<&str> = line.split('\t').map(str::trim).collect();
        if c.len() != 11 {
            return Err(bad("expected 11 columns"));
        }
        if !gtin_ok(c[0]) {
            return Err(bad("the barcode doesn't add up"));
        }
        if out.iter().any(|f| code_key(&f.code) == code_key(c[0])) {
            return Err(bad("the barcode is there twice"));
        }
        if c[1].is_empty() || c[1].chars().any(char::is_control) {
            return Err(bad("the name is missing"));
        }
        let num = |s: &str| -> Result<Option<f32>, String> {
            if s.is_empty() {
                return Ok(None);
            }
            s.parse::<f32>().ok().filter(|x| x.is_finite() && *x >= 0.0).map(Some).ok_or_else(|| bad(&format!("{s:?} isn't a number")))
        };
        let serving_g = num(c[3])?.filter(|g| *g > 0.0).ok_or_else(|| bad("the serving weight is missing"))?;
        let per_serving = Nutrients { calories: num(c[4])?, protein_g: num(c[5])?, carbs_g: num(c[6])?, fat_g: num(c[7])?, fiber_g: num(c[8])?, sugar_g: num(c[9])?, sodium_mg: num(c[10])? };
        if per_serving.calories.is_none() {
            return Err(bad("the calories are missing"));
        }
        let per100 = per_serving.scaled(100.0 / serving_g);
        out.push(OnlineFood { code: c[0].into(), name: c[1].into(), serving: c[2].into(), serving_g, suspect: is_suspect(&per100), per100, shipped: true, ..Default::default() });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foods::{detail, off, search};

    const TOFU: &str = "0196633823717\tSunrise tofu\t1/5 block\t85\t90\t10\t2\t5\t1\t\t10";

    #[test]
    fn a_row_is_a_product_per_100_g() {
        let p = &parse(&format!("# a note\n\n{TOFU}\n")).unwrap()[0];
        assert_eq!((p.code.as_str(), p.name.as_str(), p.serving.as_str(), p.serving_g, p.shipped), ("0196633823717", "Sunrise tofu", "1/5 block", 85.0, true));
        // the label's numbers are for 85 g, the product's are per 100 g; a blank stays unknown, never 0
        assert_eq!((p.per100.calories.map(f32::round), p.per100.protein_g.map(|x| (x * 10.0).round() / 10.0), p.per100.sugar_g), (Some(106.0), Some(11.8), None));
        assert!(!p.suspect);
    }

    #[test]
    fn a_table_with_windows_line_ends_reads_the_same() {
        // a Windows checkout writes \r\n before the table is compiled in; the last column must not keep the \r
        let p = &parse(&format!("# a note\r\n\r\n{TOFU}\r\n")).unwrap()[0];
        assert_eq!((p.name.as_str(), p.per100.sodium_mg.map(f32::round)), ("Sunrise tofu", Some(12.0)));
    }

    #[test]
    fn a_bad_row_names_its_line() {
        for (row, why) in [
            ("0196633823718\tSunrise tofu\t1/5 block\t85\t90\t10\t2\t5\t1\t\t10", "doesn't add up"),
            ("0196633823717\tSunrise tofu\t1/5 block\t85\t90", "11 columns"),
            ("0196633823717\tSunrise tofu\t1/5 block\t0\t90\t10\t2\t5\t1\t\t10", "serving weight"),
            ("0196633823717\tSunrise tofu\t1/5 block\t85\t\t10\t2\t5\t1\t\t10", "calories"),
            ("0196633823717\tSunrise tofu\t1/5 block\t85\t-90\t10\t2\t5\t1\t\t10", "isn't a number"),
            ("0196633823717\t\t1/5 block\t85\t90\t10\t2\t5\t1\t\t10", "name"),
        ] {
            let e = parse(row).unwrap_err();
            assert!(e.contains(why) && e.contains("line 1"), "{row:?}: {e}");
        }
        // the same barcode twice, even as a UPC-A and as an EAN-13
        let twice = format!("{TOFU}\n{}", TOFU.replacen("0196633823717", "196633823717", 1));
        assert!(parse(&twice).unwrap_err().contains("twice"));
    }

    #[test]
    fn the_shipped_table_reads_and_spells_codes_one_way() {
        for f in parse(TABLE).expect("data/products.tsv doesn't read") {
            assert!(matches!(f.code.len(), 8 | 13), "{}: write it as 13 digits (a UPC-A with a 0 in front)", f.code);
        }
    }

    #[test]
    fn a_shipped_product_leads_and_replaces_its_online_copy() {
        let ours = parse(TOFU).unwrap();
        let theirs = OnlineFood { code: "196633823717".into(), name: "Tofu from the web".into(), ..Default::default() };
        let other = OnlineFood { code: "4006381333931".into(), name: "Pretzel".into(), ..Default::default() };
        let all = merge(&ours, vec![theirs, other]);
        assert_eq!(all.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Sunrise tofu", "Pretzel"]);
        // a scan of either spelling finds the shipped one, tagged as ours
        for q in ["196633823717", "0196633823717"] {
            let rows = search(q, &[], &all);
            assert_eq!(rows.iter().map(|r| (r.key.as_str(), r.tag)).collect::<Vec<_>>(), [("off:0196633823717", "Tiffin")], "{q}");
        }
        // opened, it has no "entered by contributors" caution and offers no Save to My Foods; it logs by its serving or by weight
        let d = detail("off:0196633823717", &[], &all, false).unwrap();
        assert_eq!((d.tag, d.online), ("Tiffin", false));
        assert!(d.units.iter().any(|u| u.id == "serving"));
        // saved to My Foods anyway, its numbers are not called Open Food Facts'
        assert_eq!(off::as_my_food(&all[0]).0.source, "Tiffin, product 0196633823717");
        assert_eq!(off::as_my_food(&all[1]).0.source, "Open Food Facts, product 4006381333931");
    }

    #[test]
    fn the_cache_file_never_says_shipped() {
        let kept = serde_json::to_string(&parse(TOFU).unwrap()[0]).unwrap();
        assert!(!kept.contains("shipped"), "{kept}");
        // and a kept copy read back is not mistaken for a shipped one
        assert!(!serde_json::from_str::<OnlineFood>(&kept).unwrap().shipped);
    }
}
