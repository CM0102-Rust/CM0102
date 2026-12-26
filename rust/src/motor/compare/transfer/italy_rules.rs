use super::*;

// The comparers of the routines in ../transfer/italy_rules.rs.

/// Comparer for `italy_rules_can_loan_player`.
pub(crate) unsafe extern "thiscall" fn compare_italy_rules_can_loan_player(this: u32, club: u32, player: u32, msg: u32, reason: *mut u16) -> u32 {
    england_rules_compare_can_loan(original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, *mut u16) -> u32>(IDX_ITALY_RULES_CAN_LOAN_PLAYER as u32), italy_rules_can_loan_player, "italy_rules_can_loan_player", this, club, player, msg, reason)
}

/// Comparer for `italy_rules_init_transfer_windows`.
pub(crate) unsafe extern "thiscall" fn compare_italy_rules_init_transfer_windows(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ITALY_RULES_INIT_TRANSFER_WINDOWS as u32);
    compare_transfer_rules_ctor("italy_rules_init_transfer_windows", this, || o(this), |s| italy_rules_init_transfer_windows(s));
}
