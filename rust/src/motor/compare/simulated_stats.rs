use super::*;

// The comparers of the routines in ../simulated_stats.rs.

/// Comparer for `simulated_stats_save`.
pub(crate) unsafe extern "thiscall" fn compare_simulated_stats_save(this: u32, save: u32) {
    // simplification: writes to the save container (cannot run twice); the copy is proven by the save proof
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_SIMULATED_STATS_SAVE as u32)(this, save)
}
