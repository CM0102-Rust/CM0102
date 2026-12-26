use super::*;

// The comparers of the routines in ../transfer/belgium_rules.rs.

/// Comparer for `belgium_rules_init_transfer_windows`.
pub(crate) unsafe extern "thiscall" fn compare_belgium_rules_init_transfer_windows(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BELGIUM_RULES_INIT_TRANSFER_WINDOWS as u32);
    compare_transfer_rules_ctor("belgium_rules_init_transfer_windows", this, || o(this), |s| belgium_rules_init_transfer_windows(s));
}
