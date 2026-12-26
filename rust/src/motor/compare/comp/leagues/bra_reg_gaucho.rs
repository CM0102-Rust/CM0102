use super::*;

// The comparers of the routines in ../comp/leagues/bra_reg_gaucho.rs.

/// Comparer for `bra_reg_gaucho_create_knockout_stage`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_gaucho_create_knockout_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BRA_REG_GAUCHO_CREATE_KNOCKOUT_STAGE as u32);
    bra_reg_pern_compare_knockout_from_table("bra_reg_gaucho_create_knockout_stage", League(this), &[0, 3, 1, 2], || o(this))
}

/// Comparer for `bra_reg_gaucho_record_season_honours` (comparison mode: see the header of motor.rs): only the original
/// routine runs (simplification: it writes the history, allocates its record and may build the Champions Cup; it cannot
/// run twice).
///
/// The copy runs in Rust mode (counter "cqj_8 state league history") and is proven by the mutations and by the two
/// Rust careers.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_gaucho_record_season_honours(this: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_REG_GAUCHO_RECORD_SEASON_HONOURS as u32)(this)
}

/// Comparer for `construct_bra_reg_gaucho`.
pub(crate) unsafe extern "thiscall" fn compare_construct_bra_reg_gaucho(this: u32, year: u32, record: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_BRA_REG_GAUCHO as u32);
    bra_reg_bahia_compare_state_league_ctor("construct_bra_reg_gaucho", League(this), year, record, &GAUCHO_STATE_LEAGUE, || o(this, year, record))
}

/// Comparer for `bra_reg_gaucho_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_gaucho_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_REG_GAUCHO_START_NEW_SEASON as u32);
    compare_state_league_new_season("bra_reg_gaucho_start_new_season", League(this), || o(this))
}

/// Comparer for `bra_reg_gaucho_advance_stage`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_gaucho_advance_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BRA_REG_GAUCHO_ADVANCE_STAGE as u32);
    compare_state_league_advance_stage("bra_reg_gaucho_advance_stage", League(this), || o(this))
}

/// Comparer for `bra_reg_gaucho_load_region_clubs`.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_gaucho_load_region_clubs(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_REG_GAUCHO_LOAD_REGION_CLUBS as u32);
    bra_reg_rio_compare_state_league_table("bra_reg_gaucho_load_region_clubs", League(this), 0x11, KEY_CLUB_COMP_BRAZILIAN_GAUCHO_STATE_CHAMPIONSHIP, || o(this))
}

/// Comparador: como o do Centro-Oeste.
pub(crate) unsafe extern "thiscall" fn compare_bra_reg_gaucho_set_up_rules(this: u32) -> u32 {
    let reg = league_regions_without_schedule(this);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_REG_GAUCHO_SET_UP_RULES as u32)(this), || {
        gaucho_rules(this);
        1
    });
    SCOREBOARD.record(igual && r == n, || format!("bra_reg_gaucho_set_up_rules({:x}) original={} rust={} {:?} {:?}", this, r, n, mo, mr));
    r
}
