use super::*;

// The comparers of the routines in ../comp/eurocomp/uefa_cup.rs.

/// Comparer for `build_entrants`.
pub(crate) unsafe extern "thiscall" fn compare_build_entrants(this: u32) -> i32 {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_BUILD_ENTRANTS as u32);
    let (a0, t0) = (this.team_table(), this.entrant_book());
    let base = read_usize(G_CLUB_TABLE);
    let mut reg: Vec<(u32, u32)> = vec![(this.addr() + cup::ENTRANT_COUNT, 4), (this.addr() + cup::TEAM_COUNT, 2), (this.addr() + uefa_cup::PRELIMINARY_CLUB_COUNT, 1), (G_MOUSE_LEFT_BUTTON_DOWN, 4)];
    reg.extend((0..read_usize(G_CLUB_COUNT)).map(|i| (base + i * club::SIZE + club::CONTINENTAL_COMP_ID, 4)));
    let lo = core::cell::Cell::new((0u32, 0u32));
    let lr = core::cell::Cell::new((0u32, 0u32));
    let (a, b, igual, _, _) = crate::comparison::side_by_side(&reg, || {
        let r = o(this.addr());
        lo.set((this.team_table(), this.entrant_book()));
        this.set_team_table(a0);
        this.set_entrant_book(t0);
        r
    }, || {
        let r = uefa_cup_build_entrants(this);
        lr.set((this.team_table(), this.entrant_book()));
        this.set_team_table(lo.get().0);
        this.set_entrant_book(lo.get().1);
        r
    });
    let ((ao, to), (ar, tr)) = (lo.get(), lr.get());
    let same_in = |x: u32, y: u32, n: u32| (x == 0 && y == 0) || (x != 0 && y != 0 && core::slice::from_raw_parts(x as *const u8, n as usize) == core::slice::from_raw_parts(y as *const u8, n as usize));
    // the entrant book is malloc'd and each entry gets only the club and the class (bytes 0 to 4; 0x902ea3, 0x902eb0):
    // byte 5 is the block's garbage in both (batch 349's real game, 2002-212)
    let same_book = |x: u32, y: u32, n: u32| (x == 0 && y == 0) || (x != 0 && y != 0 && (0..n).all(|k| core::slice::from_raw_parts((x + k * 6) as *const u8, 5) == core::slice::from_raw_parts((y + k * 6) as *const u8, 5)));
    let lists = same_in(ao, ar, 0xa1 * 6) && (a != 1 || same_book(to, tr, this.entrant_count().max(0) as u32));
    if ar != 0 && ar != ao {
        exe::crt_free(ar);
    }
    if tr != 0 && tr != to && tr != t0 {
        exe::crt_free(tr);
    }
    SCOREBOARD.record(igual && a == b && lists, || format!("build_entrants({:#x}) returned {} x {} memory {} lists {}", this.addr(), a, b, igual, lists));
    a
}

/// Comparer for `uefa_cup_create_round_table`.
pub(crate) unsafe extern "thiscall" fn compare_uefa_cup_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_UEFA_CUP_CREATE_ROUND_TABLE as u32);
    compare_cup_round_table("uefa_cup_create_round_table", stage, rounds, extra, out, || o(this, stage, rounds, extra, out),
        |r, e, s| uefa_cup_create_round_table(this, stage, r, e, s))
}

/// Comparer for `uefa_cup_update_staff_records_for_status`.
pub(crate) unsafe extern "thiscall" fn compare_uefa_cup_update_staff_records_for_status(this: u32, club: u32, outcome: u32, a3: u32, a4: u32, game: u32, a6: u32) -> u32 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32) -> u32>(IDX_UEFA_CUP_UPDATE_STAFF_RECORDS_FOR_STATUS as u32);
    if club.is_null() {
        return o(this, club.addr(), outcome, a3, a4, game, a6);
    }
    let d = outcome as u8;
    let before = club.continental_comp_id() as u32;
    let predicted = if d == 1 || d == 2 || d == 0xff { 0xffff_ffff } else { before };
    let r = o(this, club.addr(), outcome, a3, a4, game, a6);
    let after = club.continental_comp_id() as u32;
    SCOREBOARD.record(r == 0 && after == predicted, || format!("uefa_cup_update_staff_records_for_status({:#x}, outcome {}) +0x1db {:x} -> {:x}, predicted {:x}, returned {}", club.addr(), d, before, after, predicted, r));
    r
}
