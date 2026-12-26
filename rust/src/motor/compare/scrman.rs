use super::*;

// The comparers of the routines in ../scrman.rs.

/// Comparer for `is_forward_unavailable`.
pub(crate) unsafe extern "thiscall" fn compare_is_forward_unavailable(manager: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_IS_FORWARD_UNAVAILABLE as u32)(manager);
    let n = is_forward_unavailable(manager);
    SCOREBOARD.record(r == n, || format!("is_forward_unavailable original={} rust={}", r, n));
    r
}
