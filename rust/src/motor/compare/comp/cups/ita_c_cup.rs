use super::*;

// The comparers of the routines in ../comp/cups/ita_c_cup.rs.

/// Comparer for `ita_c_cup_create_schedule`.
pub(crate) unsafe extern "thiscall" fn compare_ita_c_cup_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_ITA_C_CUP_CREATE_SCHEDULE as u32);
    ita_cup_compare_schedule("ita_c_cup_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| ita_c_cup_create_schedule(this, stage, r, e, l), 0xf)
}

/// Comparer for `ita_c_cup_select_entrants`.
pub(crate) unsafe extern "thiscall" fn compare_ita_c_cup_select_entrants(this: u32) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_ITA_C_CUP_SELECT_ENTRANTS as u32);
    compare_select_entrants("ita_c_cup_select_entrants", this, || o(this), || select_serie_c_cup_entrants(this))
}

/// Comparer for `ita_c_cup_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_ita_c_cup_set_up_rules(this: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_ITA_C_CUP_SET_UP_RULES as u32)(this);
    check_cup_league_rules("ita_c_cup_set_up_rules", League(this), &SERIE_C_CUP_RULES, r);
    r
}
