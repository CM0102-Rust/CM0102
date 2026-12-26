use super::*;

// The comparers of the routines in ../comp/leagues/bra_reg_santa.rs.

/// Comparador: como o do Centro-Oeste.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_santa_set_up_rules(this: u32) -> u32 {
    let reg = league_regions_without_schedule(this);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_REG_SANTA_SET_UP_RULES as u32)(this), || {
        catarinense_rules(this);
        1
    });
    SCOREBOARD.record(igual && r == n, || format!("bra_reg_santa_set_up_rules({:x}) original={} rust={} {:?} {:?}", this, r, n, mo, mr));
    r
}

/// Comparer for `bra_reg_santa_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_santa_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_REG_SANTA_START_NEW_SEASON as u32);
    compare_state_league_new_season("bra_reg_santa_start_new_season", League(this), || o(this))
}

/// Comparer for `bra_reg_santa_advance_stage`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_santa_advance_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BRA_REG_SANTA_ADVANCE_STAGE as u32);
    compare_state_league_advance_stage("bra_reg_santa_advance_stage", League(this), || o(this))
}

/// Comparer for `bra_reg_santa_create_semi_final_stage`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_santa_create_semi_final_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BRA_REG_SANTA_CREATE_SEMI_FINAL_STAGE as u32);
    bra_reg_pern_compare_knockout_from_table("bra_reg_santa_create_semi_final_stage", League(this), &[0, 3, 1, 2], || o(this))
}

/// Comparer for `construct_bra_reg_santa`.
pub(crate) unsafe extern "thiscall" fn compare_construct_bra_reg_santa(this: u32, year: u32, record: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_BRA_REG_SANTA as u32);
    bra_reg_rio_compare_state_league_ctor("construct_bra_reg_santa", League(this), year, record, &CATARINENSE_STATE_CHAMPIONSHIP, || o(this, year, record))
}

/// Comparer for `bra_reg_santa_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_santa_create_table(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_REG_SANTA_CREATE_TABLE as u32);
    bra_reg_rio_compare_state_league_table("bra_reg_santa_create_table", League(this), 0xa, KEY_CLUB_COMP_BRAZILIAN_SANTA_CATARINA_STATE_CHAMPIONS, || o(this))
}
