use super::*;

// The comparers of the routines in ../transfer/scotland_rules.rs.

/// Comparer for `scotland_rules_can_loan_player`.
pub(crate) unsafe extern "thiscall" fn compare_scotland_rules_can_loan_player(this: u32, club: u32, player: u32, msg: u32, reason: *mut u16) -> u32 {
    england_rules_compare_can_loan(original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, *mut u16) -> u32>(IDX_SCOTLAND_RULES_CAN_LOAN_PLAYER as u32), scotland_rules_can_loan_player, "scotland_rules_can_loan_player", this, club, player, msg, reason)
}

/// Comparer for `scotland_rules_get_loan_period`.
pub(crate) unsafe extern "thiscall" fn compare_scotland_rules_get_loan_period(this: u32, a1: u32, a2: u32, start_month: *mut i8, start_year: *mut i16, end_month: *mut i8, end_year: *mut i16, player: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, *mut i8, *mut i16, *mut i8, *mut i16, u32)>(IDX_SCOTLAND_RULES_GET_LOAN_PERIOD as u32);
    let regions = [(start_month as u32, 1u32), (start_year as u32, 2), (end_month as u32, 1), (end_year as u32, 2), (G_CONTRACT_LOOKUP_RESULT, 4)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, a1, a2, start_month, start_year, end_month, end_year, player), || scotland_rules_get_loan_period(this, a1, a2, start_month, start_year, end_month, end_year, player));
    SCOREBOARD.record(igual, || format!("scotland_rules_get_loan_period(rules {:#x}, player {:#x}) original={:x?} rust={:x?}", this, player, mo, mr));
}

/// Comparer for `construct_scotland_rules`.
pub(crate) unsafe extern "thiscall" fn compare_construct_scotland_rules(this: u32, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32) -> u32>(IDX_CONSTRUCT_SCOTLAND_RULES as u32);
    let mut r = 0u32;
    compare_transfer_rules_ctor("construct_scotland_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_scotland_rules(s, a1, a2, a3, a4, a5);
    });
    r
}
