use super::*;

// The comparers of the routines in ../comp/leagues/bra_nat_second.rs.

/// Comparer for `bra_nat_second_advance_stage`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_second_advance_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BRA_NAT_SECOND_ADVANCE_STAGE as u32);
    compare_state_league_advance_stage("bra_nat_second_advance_stage", League(this), || o(this))
}

/// Comparer for `bra_nat_second_create_play_off_stage`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_second_create_play_off_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_BRA_NAT_SECOND_CREATE_PLAY_OFF_STAGE as u32);
    compare_play_off_stage("bra_nat_second_create_play_off_stage", League(this), &[0, 3, 1, 2], || o(this))
}

/// Comparer for `bra_nat_second_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_second_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_NAT_SECOND_START_NEW_SEASON as u32);
    compare_state_league_new_season("bra_nat_second_start_new_season", League(this), || o(this))
}

/// Comparer for `bra_nat_second_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_second_create_table(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_NAT_SECOND_CREATE_TABLE as u32);
    compare_division_table("bra_nat_second_create_table", League(this), 0x1c, KEY_CLUB_COMP_BRAZILIAN_NATIONAL_SECOND_DIVISION, || o(this))
}

/// Comparer for `bra_nat_second_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_bra_nat_second_set_up_rules(this: u32) -> u32 {
    let reg = league_regions_without_schedule(this);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_NAT_SECOND_SET_UP_RULES as u32)(this), || {
        set_serie_b_rules(this);
        1
    });
    SCOREBOARD.record(igual && r == n, || format!("bra_nat_second_set_up_rules({:x}) original={} rust={} {:?} {:?}", this, r, n, mo, mr));
    r
}
