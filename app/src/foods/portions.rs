//! Which units a food can be measured in and what one of each weighs (FOOD-04, D-13 to D-15).

use serde::Serialize;

/// One choice in the unit picker. `grams` is the weight of one of it.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Unit {
    /// `g`, `ml`, `oz`, `cup`, `tbsp`, `serving` or `piece:<name>`
    pub id: String,
    pub label: String,
    pub grams: f32,
}

pub fn units(serving: Option<(&str, f32)>, density: Option<f32>, pieces: &[(String, f32)], us: bool) -> Vec<Unit> {
    let _ = (serving, density, pieces, us);
    unimplemented!()
}
