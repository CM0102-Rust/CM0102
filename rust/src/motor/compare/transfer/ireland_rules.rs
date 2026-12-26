use super::*;

// The comparers of the routines in ../transfer/ireland_rules.rs.

/// Comparer for `construct_ireland_rules`.
pub(crate) unsafe extern "thiscall" fn compare_construct_ireland_rules(this: u32, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32) -> u32>(IDX_CONSTRUCT_IRELAND_RULES as u32);
    let mut r = 0u32;
    compare_transfer_rules_ctor("construct_ireland_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_ireland_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Comparer for `ireland_rules_can_loan_player`.
pub(crate) unsafe extern "thiscall" fn compare_ireland_rules_can_loan_player(this: u32, club: u32, player: u32, msg: u32, reason: *mut u16) -> u32 {
    england_rules_compare_can_loan(original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, *mut u16) -> u32>(IDX_IRELAND_RULES_CAN_LOAN_PLAYER as u32), ireland_rules_can_loan_player, "ireland_rules_can_loan_player", this, club, player, msg, reason)
}
