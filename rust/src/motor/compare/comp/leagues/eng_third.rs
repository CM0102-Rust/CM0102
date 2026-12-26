use super::*;

// The comparers of the routines in ../comp/leagues/eng_third.rs.

/// Comparer for `eng_third_create_play_off_stage`.
pub(crate) unsafe extern "thiscall" fn compare_eng_third_create_play_off_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ENG_THIRD_CREATE_PLAY_OFF_STAGE as u32);
    compare_playoff_stage("eng_third_create_play_off_stage", League(this), [6, 3, 5, 4], || o(this))
}

/// Comparer for `construct_eng_third`.
pub(crate) unsafe extern "thiscall" fn compare_construct_eng_third(this: u32, year: u32, record: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_ENG_THIRD as u32);
    compare_english_constructor("construct_eng_third", League(this), year, record, &THIRD_DIVISION, || o(this, year, record))
}

/// Comparer for `eng_third_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_eng_third_set_up_rules(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_ENG_THIRD_SET_UP_RULES as u32);
    eng_prm_compare_league_rules("eng_third_set_up_rules", League(this), third_division_rules(this), || o(this), || eng_third_set_up_rules(this))
}

/// Comparer for `eng_third_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_eng_third_create_table(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_ENG_THIRD_CREATE_TABLE as u32);
    eng_prm_compare_league_table("eng_third_create_table", League(this), 0x18, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION, 0x2710, || o(this))
}

/// Comparer for `eng_third_create_schedule`.
pub(crate) unsafe extern "thiscall" fn compare_eng_third_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_ENG_THIRD_CREATE_SCHEDULE as u32);
    compare_league_round_table("eng_third_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| eng_third_create_schedule(this, stage, r, e, l))
}

/// Comparer for `eng_third_set_club_progress`.
pub(crate) unsafe extern "thiscall" fn compare_eng_third_set_club_progress(this: u32, club: u32, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32)>(IDX_ENG_THIRD_SET_CLUB_PROGRESS as u32);
    compare_club_stage_status("eng_third_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || eng_third_set_club_progress(this, club, stage, current, best, worst))
}

/// Comparer for `eng_third_advance_stage`.
pub(crate) unsafe extern "thiscall" fn compare_eng_third_advance_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ENG_THIRD_ADVANCE_STAGE as u32);
    ita_ser_c1a_compare_advance_stage("eng_third_advance_stage", League(this), || o(this), || eng_third_advance_stage(this))
}
