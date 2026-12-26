use super::*;

// The comparers of the routines in ../comp/leagues/fra_third.rs.

/// Comparer for `fra_third_create_schedule`.
pub(crate) unsafe extern "thiscall" fn compare_fra_third_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_FRA_THIRD_CREATE_SCHEDULE as u32);
    compare_cfa_schedule("fra_third_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| fra_third_create_schedule(this, stage, r, e, l))
}

/// Comparer for `fra_third_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_fra_third_set_up_rules(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_FRA_THIRD_SET_UP_RULES as u32);
    fra_first_compare_league_rules("fra_third_set_up_rules", League(this), national_division_rules(this), || o(this), || fra_third_set_up_rules(this))
}

/// Comparer for `fra_third_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_fra_third_create_table(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_FRA_THIRD_CREATE_TABLE as u32);
    fra_first_compare_league_table("fra_third_create_table", League(this), 0x14, KEY_CLUB_COMP_FRENCH_NATIONAL, Some(0x4e20), || o(this))
}

/// Comparer for `construct_fra_third`.
pub(crate) unsafe extern "thiscall" fn compare_construct_fra_third(this: u32, year: u32, record: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_FRA_THIRD as u32);
    compare_division_league_ctor("construct_fra_third", League(this), year, record, &FRENCH_THIRD_DIVISION, || o(this, year, record))
}
