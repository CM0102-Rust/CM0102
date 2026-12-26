use super::*;

// The comparers of the routines in ../comp/leagues/ita_ser_c1a.rs.

/// Comparer for `ita_ser_c1a_advance_stage`.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c1a_advance_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ITA_SER_C1A_ADVANCE_STAGE as u32);
    ita_ser_c1a_compare_advance_stage("ita_ser_c1a_advance_stage", League(this), || o(this), || ita_ser_c1a_advance_stage(this))
}

/// Comparer for `create_playoff_stages`.
pub(crate) unsafe extern "thiscall" fn compare_create_playoff_stages(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_CREATE_PLAYOFF_STAGES as u32);
    compare_end_of_league_stages("create_playoff_stages", League(this), || o(this))
}

/// Comparer for `ita_ser_c1a_create_schedule`.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c1a_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_ITA_SER_C1A_CREATE_SCHEDULE as u32);
    compare_c1_schedule("ita_ser_c1a_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| ita_ser_c1a_create_schedule(this, stage, r, e, l))
}

/// Comparer for `ita_ser_c1a_set_club_progress`.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c1a_set_club_progress(this: u32, club: u32, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32)>(IDX_ITA_SER_C1A_SET_CLUB_PROGRESS as u32);
    compare_c1_club_progress("ita_ser_c1a_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || ita_ser_c1a_set_club_progress(this, club, stage, current, best, worst))
}

/// Comparer for `ita_ser_c1a_set_up_fixed_fixtures`.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c1a_set_up_fixed_fixtures(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ITA_SER_C1A_SET_UP_FIXED_FIXTURES as u32);
    fra_first_compare_fixed_fixtures("ita_ser_c1a_set_up_fixed_fixtures", League(this), || o(this))
}

/// Comparer for `construct_ita_ser_c1a`.
pub(crate) unsafe extern "thiscall" fn compare_construct_ita_ser_c1a(this: u32, year: u32, record: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_ITA_SER_C1A as u32);
    compare_italian_constructor("construct_ita_ser_c1a", League(this), year, record, &SERIE_C1A_DIVISION, || o(this, year, record))
}

/// Comparer for `ita_ser_c1a_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c1a_set_up_rules(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_ITA_SER_C1A_SET_UP_RULES as u32);
    ita_ser_a_compare_league_rules("ita_ser_c1a_set_up_rules", League(this), serie_c1a_rules(this), || o(this), || ita_ser_c1a_set_up_rules(this))
}

/// Comparer for `ita_ser_c1a_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c1a_create_table(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_ITA_SER_C1A_CREATE_TABLE as u32);
    ita_ser_a_compare_league_table("ita_ser_c1a_create_table", League(this), 0x12, KEY_CLUB_COMP_ITALIAN_SERIE_C1_A, None, || o(this))
}
