use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

const RATING_JSON: &str = include_str!("../../../../docs/electrical/tables/mcb-rating-mapping.json");

/// Wrapper for the mcb-rating-mapping.json document:
/// `{ "mcbRatingMappings": [ ...entries... ] }`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct McbRatingMappingTable {
    mcb_rating_mappings: Vec<RatingEntry>,
}

/// One row of the rating table: maps a current half-open interval
/// `(low, up]` to a standard rated current and an optional breaker frame.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RatingEntry {
    pub low: f64,
    pub up: f64,
    pub rating: f64,
    pub frame: Option<f64>,
}

static RATING_TABLE: LazyLock<Vec<RatingEntry>> = LazyLock::new(|| {
    let parsed: McbRatingMappingTable =
        serde_json::from_str(RATING_JSON).expect("Failed to parse mcb-rating-mapping.json");
    parsed.mcb_rating_mappings
});

/// Returns the full embedded rating table as a slice.
pub fn rating_table() -> &'static [RatingEntry] {
    &RATING_TABLE
}

/// Returns the first rating entry whose interval contains `current`,
/// where containment follows the half-open rule `low < current <= up`.
pub fn rating_lookup(current: f64) -> Option<&'static RatingEntry> {
    RATING_TABLE
        .iter()
        .find(|entry| entry.low < current && current <= entry.up)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rating_lookup_50_returns_50_with_frame_630() {
        let entry = rating_lookup(50.0).expect("expected a rating entry for 50A");
        assert_eq!(entry.rating, 50.0);
        assert_eq!(entry.frame, Some(630.0));
    }

    #[test]
    fn rating_lookup_1000_returns_entry_with_no_frame() {
        let entry = rating_lookup(1000.0).expect("expected a rating entry for 1000A");
        assert!(entry.frame.is_none());
    }

    #[test]
    fn rating_lookup_0_returns_none() {
        assert!(rating_lookup(0.0).is_none());
    }
}
