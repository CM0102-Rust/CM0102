use super::*;

// The comparers of the routines in ../comp/cups/bra_cup.rs.

/// Comparer for `bra_cup_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_bra_cup_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_BRA_CUP_START_NEW_SEASON as u32);
    compare_cup_new_season("bra_cup_start_new_season", Cup(this), || o(this))
}

/// Comparer for `bra_cup_create_round_table`.
pub(crate) unsafe extern "thiscall" fn compare_bra_cup_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_BRA_CUP_CREATE_ROUND_TABLE as u32);
    compare_cup_round_table("bra_cup_create_round_table", stage, rounds, extra, out, || o(this, stage, rounds, extra, out),
        |r, e, s| bra_cup_create_round_table(this, stage, r, e, s))
}

/// Comparer for `bra_cup_build_team_table`.
pub(crate) unsafe extern "thiscall" fn compare_bra_cup_build_team_table(this: u32) -> i32 {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_BRA_CUP_BUILD_TEAM_TABLE as u32);
    let lo = core::cell::Cell::new(0u32);
    let lr = core::cell::Cell::new(0u32);
    let reg = [(this.addr() + cup::TEAM_COUNT, 2u32), (G_MOUSE_LEFT_BUTTON_DOWN, 4)];
    let (a, b, igual, _, _) = crate::comparison::side_by_side(&reg, || {
        let r = o(this.addr());
        lo.set(this.team_table());
        r
    }, || {
        let r = build_brazil_cup_teams(this);
        lr.set(this.team_table());
        this.set_team_table((lo.get() as u32) as u32);
        r
    });
    let (lo, lr) = (lo.get(), lr.get());
    let k = if a == 1 { this.team_count().max(0) as u32 * 6 } else { 0 };
    let list = if lo != 0 && lr != 0 {
        core::slice::from_raw_parts(lo as *const u8, k as usize) == core::slice::from_raw_parts(lr as *const u8, k as usize)
    } else {
        lo == 0 && lr == 0
    };
    if lr != 0 && lr != lo {
        exe::crt_free(lr);
    }
    SCOREBOARD.record(igual && a == b && list, || format!("bra_cup_build_team_table({:#x}) returned {} x {} memory {} list {}", this.addr(), a, b, igual, list));
    a
}

/// Comparer for `bra_cup_set_up_rounds`.
pub(crate) unsafe extern "thiscall" fn compare_bra_cup_set_up_rounds(this: u32) -> i32 {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_BRA_CUP_SET_UP_ROUNDS as u32);
    let to = core::cell::Cell::new(0u32);
    let tr = core::cell::Cell::new(0u32);
    let before = this.round_table();
    let reg = [(this.addr() + cup::PRIZE_FUND, 4u32), (this.addr() + cup::STAGE_LABEL, 4), (this.addr() + cup::SUBSTITUTES_NAMED, 2), (G_MOUSE_LEFT_BUTTON_DOWN, 4)];
    let (a, b, igual, _, _) = crate::comparison::side_by_side(&reg, || {
        let r = o(this.addr());
        to.set(this.round_table());
        this.set_round_table((before as u32) as u32);
        r
    }, || {
        let r = set_up_brazil_cup_rounds(this);
        tr.set(this.round_table());
        this.set_round_table((to.get() as u32) as u32);
        r
    });
    let (to, tr) = (to.get(), tr.get());
    let n = this.round_count();
    let table = if to != 0 && tr != 0 { eng_cc_cup_written_round_bytes(to, n) == eng_cc_cup_written_round_bytes(tr, n) } else { to == 0 && tr == 0 };
    if tr != 0 && tr != to {
        exe::crt_free(tr);
    }
    SCOREBOARD.record(igual && a == b && table, || format!("bra_cup_set_up_rounds({:#x}) returned {} x {} memory {} table {}", this.addr(), a, b, igual, table));
    a
}
