use super::*;

// The comparers of the routines in ../comp/leagues/eng_prm.rs.

/// Comparer for `construct_eng_prm`.
pub(crate) unsafe extern "thiscall" fn compare_construct_eng_prm(this: u32, year: u32, record: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_ENG_PRM as u32);
    compare_english_constructor("construct_eng_prm", League(this), year, record, &PREMIER_DIVISION, || o(this, year, record))
}

/// Comparer for `eng_prm_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_eng_prm_set_up_rules(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_ENG_PRM_SET_UP_RULES as u32);
    eng_prm_compare_league_rules("eng_prm_set_up_rules", League(this), premier_rules(), || o(this), || eng_prm_set_up_rules(this))
}

/// Comparer for `eng_prm_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_eng_prm_create_table(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_ENG_PRM_CREATE_TABLE as u32);
    eng_prm_compare_league_table("eng_prm_create_table", League(this), 0x14, KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, 0x3d090, || o(this))
}

/// Comparer for `eng_prm_create_schedule`.
pub(crate) unsafe extern "thiscall" fn compare_eng_prm_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_ENG_PRM_CREATE_SCHEDULE as u32);
    compare_league_round_table("eng_prm_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| eng_prm_create_schedule(this, stage, r, e, l))
}
