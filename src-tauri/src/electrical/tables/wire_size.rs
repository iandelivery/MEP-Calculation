use std::collections::HashMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::electrical::enums::WireSizeCalculation;

const WIRE_SIZE_CALC_JSON: &str =
    include_str!("../../../../docs/electrical/tables/wire-size-calculation.json");

/// One row of the wire-size selection table for a given calculation mode.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WireSizeEntry {
    pub mcb_rating: f64,
    pub conductor_cross_section: Option<f64>,
    pub cable_count: Option<u32>,
    pub cable_spec: String,
}

/// Wire-size selection table keyed by calculation mode.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WireSizeCalcTable(HashMap<WireSizeCalculation, Vec<WireSizeEntry>>);

static WIRE_SIZE_TABLE: LazyLock<WireSizeCalcTable> = LazyLock::new(|| {
    serde_json::from_str(WIRE_SIZE_CALC_JSON).expect("Failed to parse wire-size-calculation.json")
});

/// Returns the embedded wire-size selection table.
pub fn wire_size_table() -> &'static WireSizeCalcTable {
    &WIRE_SIZE_TABLE
}

/// Returns the first entry in `mode`'s list whose `mcb_rating` is greater
/// than or equal to `mcb_rating`. Lists are assumed to be sorted ascending.
pub fn wire_size_lookup(
    mode: WireSizeCalculation,
    mcb_rating: f64,
) -> Option<&'static WireSizeEntry> {
    WIRE_SIZE_TABLE
        .0
        .get(&mode)?
        .iter()
        .find(|entry| entry.mcb_rating >= mcb_rating)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_size_lookup_three_phase_50() {
        let entry = wire_size_lookup(WireSizeCalculation::ThreePhase, 50.0)
            .expect("expected a wire-size entry for three-phase 50A");
        assert_eq!(entry.mcb_rating, 50.0);
    }
}
