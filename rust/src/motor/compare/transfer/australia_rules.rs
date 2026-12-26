use super::*;

// The comparers of the routines in ../transfer/australia_rules.rs.

/// Comparer for `australia_rules`.
pub(crate) unsafe extern "thiscall" fn compare_australia_rules(this: u32, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32) -> u32>(IDX_AUSTRALIA_RULES as u32);
    let mut r = 0u32;
    compare_transfer_rules_ctor("australia_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        australia_rules(s, a1, a2, a3, a4, a5);
    });
    r
}
