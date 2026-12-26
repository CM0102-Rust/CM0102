use super::*;

// The comparers of the routines in ../comp/cups/jap_emp_cup.rs.

/// Comparer for `jap_emp_cup_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_jap_emp_cup_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_JAP_EMP_CUP_START_NEW_SEASON as u32);
    compare_cup_new_season("jap_emp_cup_start_new_season", Cup(this), || o(this))
}

/// Comparer for `jap_emp_cup_create_round_table`.
pub(crate) unsafe extern "thiscall" fn compare_jap_emp_cup_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_JAP_EMP_CUP_CREATE_ROUND_TABLE as u32);
    compare_cup_round_table("jap_emp_cup_create_round_table", stage, rounds, extra, out, || o(this, stage, rounds, extra, out),
        |r, e, s| jap_emp_cup_create_round_table(this, stage, r, e, s))
}

/// Comparer for `jap_emp_cup_collect_entrants`.
pub(crate) unsafe extern "thiscall" fn compare_jap_emp_cup_collect_entrants(this: u32) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_JAP_EMP_CUP_COLLECT_ENTRANTS as u32);
    jap_j_cup_compare_entrant_list("jap_emp_cup_collect_entrants", Cup(this), || o(this), || collect_emperors_cup_entrants(Cup(this)))
}
