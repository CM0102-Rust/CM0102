use super::*;

// The comparers of the routines in ../comp/cups/spa_super.rs.

/// Comparer for `spa_super_select_teams`.
pub(crate) unsafe extern "thiscall" fn compare_spa_super_select_teams(this: u32) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_SPA_SUPER_SELECT_TEAMS as u32);
    compare_team_list("spa_super_select_teams", Cup(this), || o(this), || select_spanish_super_cup_teams(this))
}

/// Comparer for `spa_super_create_round_table`.
pub(crate) unsafe extern "thiscall" fn compare_spa_super_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_SPA_SUPER_CREATE_ROUND_TABLE as u32);
    compare_cup_round_table("spa_super_create_round_table", stage, rounds, extra, out, || o(this, stage, rounds, extra, out),
        |r, e, s| spa_super_create_round_table(this, stage, r, e, s))
}
