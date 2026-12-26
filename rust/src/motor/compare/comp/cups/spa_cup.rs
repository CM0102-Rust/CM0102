use super::*;

// The comparers of the routines in ../comp/cups/spa_cup.rs.

/// Comparer for `spa_cup_update_for_date`.
pub(crate) unsafe extern "thiscall" fn compare_spa_cup_update_for_date(this: u32, today: u32, stage: u32) -> u32 {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_SPA_CUP_UPDATE_FOR_DATE as u32);
    let before = this.season_set_up();
    let vira = before == 0 && read_i16(read_usize(G_UEFA_SEEDING) + uefa_seeding::SEASON_YEAR) as u16 as i32 == this.year() as i32 && stage != 0;
    let r = o(this.addr(), today, stage);
    let after = this.season_set_up();
    SCOREBOARD.record(after == if vira { 1 } else { before }, || format!("spa_cup_update_for_date({:#x}) vira {} +0x45 {} -> {}", this.addr(), vira, before, after));
    r
}

/// Comparer for `spa_cup_record_season_honours`.
pub(crate) unsafe extern "thiscall" fn compare_spa_cup_record_season_honours(this: u32) -> i32 {
    original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_SPA_CUP_RECORD_SEASON_HONOURS as u32)(this)
}

/// Comparer for `spa_cup_record_season_honours_5e93e0`.
pub(crate) unsafe extern "thiscall" fn compare_spa_cup_record_season_honours_5e93e0(this: u32) -> i32 {
    original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_SPA_CUP_RECORD_SEASON_HONOURS_5E93E0 as u32)(this)
}

/// Comparer for `spa_cup_record_season_honours_637750`.
pub(crate) unsafe extern "thiscall" fn compare_spa_cup_record_season_honours_637750(this: u32) -> i32 {
    original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_SPA_CUP_RECORD_SEASON_HONOURS_637750 as u32)(this)
}

/// Comparer for `spa_cup_record_season_honours_63d770`.
pub(crate) unsafe extern "thiscall" fn compare_spa_cup_record_season_honours_63d770(this: u32) -> i32 {
    original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_SPA_CUP_RECORD_SEASON_HONOURS_63D770 as u32)(this)
}

/// Comparer for `spa_cup_create_round_table`.
pub(crate) unsafe extern "thiscall" fn compare_spa_cup_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_SPA_CUP_CREATE_ROUND_TABLE as u32);
    compare_cup_round_table("spa_cup_create_round_table", stage, rounds, extra, out, || o(this, stage, rounds, extra, out),
        |r, e, s| spa_cup_create_round_table(this, stage, r, e, s))
}
