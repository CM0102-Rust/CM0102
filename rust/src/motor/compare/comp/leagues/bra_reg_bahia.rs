use super::*;

// The comparers of the routines in ../comp/leagues/bra_reg_bahia.rs.

/// Comparer for `construct_bra_reg_bahia`.
pub(crate) unsafe extern "thiscall" fn compare_construct_bra_reg_bahia(this: u32, year: u32, record: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_BRA_REG_BAHIA as u32);
    bra_reg_bahia_compare_state_league_ctor("construct_bra_reg_bahia", League(this), year, record, &BAHIA_CHAMPIONSHIP, || o(this, year, record))
}

/// Comparer for `bra_reg_bahia_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_bahia_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_REG_BAHIA_START_NEW_SEASON as u32);
    compare_state_league_new_season("bra_reg_bahia_start_new_season", League(this), || o(this))
}

/// Comparer for `bra_reg_bahia_advance_stage`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_bahia_advance_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BRA_REG_BAHIA_ADVANCE_STAGE as u32);
    compare_state_league_advance_stage("bra_reg_bahia_advance_stage", League(this), || o(this))
}

/// Comparer for `bra_reg_bahia_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_bahia_create_table(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_REG_BAHIA_CREATE_TABLE as u32);
    bra_reg_rio_compare_state_league_table("bra_reg_bahia_create_table", League(this), 0xa, KEY_CLUB_COMP_BRAZILIAN_BAHIA_STATE_CHAMPIONSHIP, || o(this))
}

/// Comparer for `bra_reg_bahia_create_semi_final_stage`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_bahia_create_semi_final_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BRA_REG_BAHIA_CREATE_SEMI_FINAL_STAGE as u32);
    bra_reg_pern_compare_knockout_from_table("bra_reg_bahia_create_semi_final_stage", League(this), &[0, 3, 1, 2], || o(this))
}

/// Comparer for `bra_reg_bahia_update_staff_records_for_status`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_bahia_update_staff_records_for_status(this: u32, club: u32, status: u32, stage: u32, a4: u32, game: u32, a6: u32) -> u32 {
    let (n, l, dest) = baiano_staff_records(League(this), club, status, stage, game, false);
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32) -> u32>(IDX_BRA_REG_BAHIA_UPDATE_STAFF_RECORDS_FOR_STATUS as u32)(this, club, status, stage, a4, game, a6);
    let written = if l == 0 { dest } else { read_u8(l + league_table_row::STATUS) };
    SCOREBOARD.record(r == n && written == dest, || format!("bra_reg_bahia_update_staff_records_for_status({:x}, {:x}, {}, {}) original={} rust={} target {} x {}", this, club, status as u8 as i8, stage as u8 as i8, r as i32, n as i32, written as i8, dest as i8));
    r
}
