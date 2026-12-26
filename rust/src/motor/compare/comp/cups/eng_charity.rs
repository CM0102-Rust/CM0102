use super::*;

// The comparers of the routines in ../comp/cups/eng_charity.rs.

/// Comparer for `eng_charity_create_round_table`.
pub(crate) unsafe extern "thiscall" fn compare_eng_charity_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_ENG_CHARITY_CREATE_ROUND_TABLE as u32);
    compare_cup_round_table("eng_charity_create_round_table", stage, rounds, extra, out, || o(this, stage, rounds, extra, out),
        |r, e, s| eng_charity_create_round_table(this, stage, r, e, s))
}

/// Comparer for `eng_charity_select_teams`.
pub(crate) unsafe extern "thiscall" fn compare_eng_charity_select_teams(this: u32) -> i32 {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_ENG_CHARITY_SELECT_TEAMS as u32);
    eng_cc_cup_compare_entrant_list("eng_charity_select_teams", this, &[(this.addr() + cup::TEAM_COUNT, 2), (G_MOUSE_LEFT_BUTTON_DOWN, 4)], || o(this.addr()), || select_charity_shield_teams(this),
        |r, _| if r == 1 { 12 } else { 0 })
}
