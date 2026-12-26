use super::*;

// The comparers of the routines in ../comp/leagues/bra_nat_first.rs.

/// Comparer for `bra_nat_first_advance_stage`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_first_advance_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BRA_NAT_FIRST_ADVANCE_STAGE as u32);
    compare_state_league_advance_stage("bra_nat_first_advance_stage", League(this), || o(this))
}

/// Comparer for `bra_nat_first_create_play_off_stage`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_first_create_play_off_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BRA_NAT_FIRST_CREATE_PLAY_OFF_STAGE as u32);
    compare_play_off_stage("bra_nat_first_create_play_off_stage", League(this), &[0, 3, 1, 2], || o(this))
}

/// Comparer for `bra_nat_first_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_first_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_NAT_FIRST_START_NEW_SEASON as u32);
    compare_state_league_new_season("bra_nat_first_start_new_season", League(this), || o(this))
}

/// Comparer for `bra_nat_first_process_promotion_relegation_chain`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_first_process_promotion_relegation_chain(this: u32, pairs: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_BRA_NAT_FIRST_PROCESS_PROMOTION_RELEGATION_CHAIN as u32)(this, pairs)
}

/// Comparer for `bra_nat_first_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_first_create_table(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_NAT_FIRST_CREATE_TABLE as u32);
    compare_division_table("bra_nat_first_create_table", League(this), 0x1c, KEY_CLUB_COMP_BRAZILIAN_NATIONAL_FIRST_DIVISION, || o(this))
}

/// Comparer for `bra_nat_first_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_first_set_up_rules(this: u32) -> u32 {
    let reg = league_regions_without_schedule(this);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_NAT_FIRST_SET_UP_RULES as u32)(this), || {
        set_serie_a_rules(this);
        1
    });
    SCOREBOARD.record(igual && r == n, || format!("bra_nat_first_set_up_rules({:x}) original={} rust={} {:?} {:?}", this, r, n, mo, mr));
    r
}

/// Comparer for `bra_nat_first_update_staff_records_for_status`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_first_update_staff_records_for_status(this: u32, club: u32, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let (n, l, dest) = serie_a_staff_records(this, club, status, stage, false);
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32) -> u32>(IDX_BRA_NAT_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS as u32)(this, club, status, stage, a4, a5, a6);
    let written = if l == 0 { dest } else { read_u8(l + league_table_row::STATUS) };
    SCOREBOARD.record(r == n && written == dest, || format!("bra_nat_first_update_staff_records_for_status({:x}, {:x}, {}, {}) original={} rust={} target {} x {}", this, club, status as u8 as i8, stage as u8 as i8, r as i32, n as i32, written as i8, dest as i8));
    r
}
