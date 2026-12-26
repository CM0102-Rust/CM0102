use super::*;

// The comparers of the routines in ../comp/leagues/fra_second.rs.

/// Comparer for `construct_fra_second`.
pub(crate) unsafe extern "thiscall" fn compare_construct_fra_second(this: u32, year: u32, record: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_FRA_SECOND as u32);
    compare_division_league_ctor("construct_fra_second", League(this), year, record, &FRENCH_SECOND_DIVISION, || o(this, year, record))
}

/// Comparer for `fra_second_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_fra_second_set_up_rules(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_FRA_SECOND_SET_UP_RULES as u32);
    fra_first_compare_league_rules("fra_second_set_up_rules", League(this), fra_first_second_division_rules(this), || o(this), || fra_second_set_up_rules(this))
}

/// Comparer for `fra_second_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_fra_second_create_table(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_FRA_SECOND_CREATE_TABLE as u32);
    fra_first_compare_league_table("fra_second_create_table", League(this), 0x14, KEY_CLUB_COMP_FRENCH_SECOND_DIVISION, None, || o(this))
}

/// Comparer for `fra_second_create_schedule`.
pub(crate) unsafe extern "thiscall" fn compare_fra_second_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_FRA_SECOND_CREATE_SCHEDULE as u32);
    compare_cfa_schedule("fra_second_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| fra_second_create_schedule(this, stage, r, e, l))
}
