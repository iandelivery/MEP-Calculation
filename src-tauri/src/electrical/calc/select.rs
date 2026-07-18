use crate::electrical::enums::WireSizeCalculation;
use crate::electrical::tables::{self, RatingEntry, WireSizeEntry};

/// Select a wire-size entry by calculation mode and MCB rating. Thin wrapper
/// over [`tables::wire_size_lookup`] returning the first entry whose
/// `mcbRating >= mcb_rating`.
pub fn select_wire_size(
    mode: WireSizeCalculation,
    mcb_rating: f64,
) -> Option<&'static WireSizeEntry> {
    tables::wire_size_lookup(mode, mcb_rating)
}

/// Select a rating entry by calculated current. Thin wrapper over
/// [`tables::rating_lookup`] returning the entry whose interval `(low, up]`
/// contains `current`.
pub fn select_rating(current: f64) -> Option<&'static RatingEntry> {
    tables::rating_lookup(current)
}
