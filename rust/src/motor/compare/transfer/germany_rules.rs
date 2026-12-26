use super::*;

// The comparers of the routines in ../transfer/germany_rules.rs.

/// Comparer for `germany_rules_init_transfer_windows`.
pub(crate) unsafe extern "thiscall" fn compare_germany_rules_init_transfer_windows(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_GERMANY_RULES_INIT_TRANSFER_WINDOWS as u32);
    compare_transfer_rules_ctor("germany_rules_init_transfer_windows", this, || o(this), |s| germany_rules_init_transfer_windows(s));
}
