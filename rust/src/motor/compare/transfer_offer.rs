use super::*;

// The comparers of the routines in ../transfer_offer.rs.

/// Comparer for `transfer_offer_closed`.
pub(crate) unsafe extern "system" fn compare_transfer_offer_closed(o: u32) -> u32 {
    let o = Offer(o);
    let r = original_fn::<unsafe extern "system" fn(u32) -> u32>(IDX_TRANSFER_OFFER_CLOSED as u32)(o.addr());
    let n = transfer_offer_closed(o.addr());
    SCOREBOARD.record(r == n, || format!("transfer_offer_closed(state {:#x}, {:#x}) original={} rust={}", o.status(), o.response_round(), r, n));
    r
}
