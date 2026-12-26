use super::*;

// The comparers of the routines in ../comp/leagues/fra_lower.rs.

/// Comparer for `construct_fra_lower`.
pub(crate) unsafe extern "thiscall" fn compare_construct_fra_lower(this: u32, year: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_CONSTRUCT_FRA_LOWER as u32);
    compare_construct_group_league("construct_fra_lower", League(this), year, &FRENCH_LOWER_DIVISION, || o(this, year))
}

/// Comparer for `destroy_fra_lower`.
pub(crate) unsafe extern "thiscall" fn compare_destroy_fra_lower(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_DESTROY_FRA_LOWER as u32)(this)
}

/// Comparer for `fra_lower_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_fra_lower_create_table(this: u32, clubs: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_FRA_LOWER_CREATE_TABLE as u32);
    compare_french_table("fra_lower_create_table", League(this), clubs, 0x14, &[KEY_CLUB_COMP_FRENCH_NATIONAL], || o(this, clubs))
}

/// Comparer for `fra_lower_create_schedule`.
pub(crate) unsafe extern "thiscall" fn compare_fra_lower_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_FRA_LOWER_CREATE_SCHEDULE as u32);
    compare_cfa_schedule("fra_lower_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| fra_lower_create_schedule(this, stage, r, e, l))
}
