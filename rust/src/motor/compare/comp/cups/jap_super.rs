use super::*;

// The comparers of the routines in ../comp/cups/jap_super.rs.

/// Comparer for `jap_super_create_round_table`.
pub(crate) unsafe extern "thiscall" fn compare_jap_super_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_JAP_SUPER_CREATE_ROUND_TABLE as u32);
    compare_cup_round_table("jap_super_create_round_table", stage, rounds, extra, out, || o(this, stage, rounds, extra, out),
        |r, e, s| jap_super_create_round_table(this, stage, r, e, s))
}

/// Comparer for `jap_super_select_teams`.
pub(crate) unsafe extern "thiscall" fn compare_jap_super_select_teams(this: u32) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_JAP_SUPER_SELECT_TEAMS as u32);
    compare_team_list("jap_super_select_teams", Cup(this), || o(this), || select_japanese_super_cup_teams(this))
}

/// Comparer for `jap_super_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_jap_super_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_JAP_SUPER_START_NEW_SEASON as u32);
    compare_cup_new_season("jap_super_start_new_season", Cup(this), || o(this))
}
