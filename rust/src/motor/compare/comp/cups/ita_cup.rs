use super::*;

// The comparers of the routines in ../comp/cups/ita_cup.rs.

/// Comparer for `ita_cup_create_first_group_table`.
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_create_first_group_table(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_ITA_CUP_CREATE_FIRST_GROUP_TABLE as u32);
    compare_first_group_table("ita_cup_create_first_group_table", League(this), 4, || o(this))
}

/// Comparer for `init_first_group`.
pub(crate) unsafe extern "thiscall" fn compare_init_first_group(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_INIT_FIRST_GROUP as u32);
    compare_first_group_table("init_first_group", League(this), 5, || o(this))
}

/// Comparer for `ita_cup_advance_stage`.
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_advance_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ITA_CUP_ADVANCE_STAGE as u32);
    ita_cup_compare_advance_stage("ita_cup_advance_stage", League(this), || o(this))
}

/// Comparer for `ita_cup_advance_stage_63d950`.
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_advance_stage_63d950(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ITA_CUP_ADVANCE_STAGE_63D950 as u32);
    ita_cup_compare_advance_stage("ita_cup_advance_stage_63d950", League(this), || o(this))
}

/// Comparer for `ita_cup_create_group_stage`.
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_create_group_stage(this: u32, g: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_ITA_CUP_CREATE_GROUP_STAGE as u32);
    compare_group_stage("ita_cup_create_group_stage", League(this), g, || o(this, g))
}

/// Comparer for `ita_cup_create_group_stage_63d9e0`.
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_create_group_stage_63d9e0(this: u32, g: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_ITA_CUP_CREATE_GROUP_STAGE_63D9E0 as u32);
    compare_group_stage("ita_cup_create_group_stage_63d9e0", League(this), g, || o(this, g))
}

/// Comparer for `ita_cup_create_knockout_stage`.
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_create_knockout_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ITA_CUP_CREATE_KNOCKOUT_STAGE as u32);
    // simplification: allocates the stage and draws the first round; cannot run twice: original only, with the plan
    ita_cup_compare_knockout_stage("ita_cup_create_knockout_stage", League(this), 7, 16, || o(this))
}

/// Comparer for `ita_cup_create_knockout_stage_63dc10`.
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_create_knockout_stage_63dc10(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ITA_CUP_CREATE_KNOCKOUT_STAGE_63DC10 as u32);
    // simplification: builds and destroys the provisional league, allocates the stage and draws; cannot run twice: original only
    ita_cup_compare_knockout_stage("ita_cup_create_knockout_stage_63dc10", League(this), 0xf, 10, || o(this))
}

/// Comparer for `ita_cup_create_schedule`.
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_ITA_CUP_CREATE_SCHEDULE as u32);
    ita_cup_compare_schedule("ita_cup_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| ita_cup_create_schedule(this, stage, r, e, l), 7)
}

/// Comparer for `ita_cup_select_entrants`.
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_select_entrants(this: u32) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_ITA_CUP_SELECT_ENTRANTS as u32);
    compare_select_entrants("ita_cup_select_entrants", this, || o(this), || select_coppa_italia_entrants(this))
}

/// Comparer for `ita_cup_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_set_up_rules(this: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_ITA_CUP_SET_UP_RULES as u32)(this);
    check_cup_league_rules("ita_cup_set_up_rules", League(this), &ITALIAN_CUP_GROUP_RULES, r);
    r
}

