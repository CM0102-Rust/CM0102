use super::*;

// The comparers of the routines in ../comp/cups/eng_auto_cup.rs.

/// Comparer for `select_section_clubs`.
///
/// Side by side from the same state (the random generator, +0xb6, [0xb67a34]); the original routine leaves its list in
/// +0xb2, the copy builds its own (without counting the random draws), compared over the +0xb6 slots and freed.
///
/// When the original does not find the relegated club (the case where it reads the valueless dword from the stack),
/// only the original.
pub(crate) unsafe extern "thiscall" fn compare_select_section_clubs(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_SELECT_SECTION_CLUBS as u32);
    let base = read_usize(G_CLUB_TABLE);
    let has_relegated = (0..read_usize(G_CLUB_COUNT) as i32).any(|i| {
        let c = Club(base + i as u32 * club::SIZE);
        let before = c.last_division().addr();
        eng_auto_cup_is_in_comp(c.addr(), KEY_CLUB_COMP_ENGLISH_CONFERENCE) && before != 0 && read_usize(before) == read_usize(KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION)
    });
    if !has_relegated {
        return o(this);
    }
    let before = read_usize(this + eng_auto_cup::SELECTED_CLUBS);
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.extend([(this + eng_auto_cup::SELECTED_COUNT, 4u32), (G_MOUSE_LEFT_BUTTON_DOWN, 4)]);
    let lo = core::cell::Cell::new(0u32);
    let lr = core::cell::Cell::new(0u32);
    let (a, b, igual, _, _) = crate::comparison::side_by_side(&reg, || {
        let r = o(this);
        lo.set(read_usize(this + eng_auto_cup::SELECTED_CLUBS));
        write_usize(this + eng_auto_cup::SELECTED_CLUBS, before);
        r
    }, || {
        let r = crate::rng::without_counting(|| eng_auto_cup_select_section_clubs(this));
        lr.set(read_usize(this + eng_auto_cup::SELECTED_CLUBS));
        write_usize(this + eng_auto_cup::SELECTED_CLUBS, lo.get());
        r
    });
    let (lo, lr) = (lo.get(), lr.get());
    let k = 4 * read_usize(this + eng_auto_cup::SELECTED_COUNT).min(0x38);
    let list = if lo != 0 && lr != 0 && a == 1 {
        core::slice::from_raw_parts(lo as *const u8, k as usize) == core::slice::from_raw_parts(lr as *const u8, k as usize)
    } else {
        true
    };
    if lr != 0 && lr != lo {
        exe::crt_free(lr);
    }
    SCOREBOARD.record(igual && a == b && list, || format!("select_section_clubs({:#x}) returned {} x {} memory {} list {}", this, a, b, igual, list));
    a
}

/// Comparer for `create_section_stage`.
pub(crate) unsafe extern "thiscall" fn compare_create_section_stage(this: u32) {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_CREATE_SECTION_STAGE as u32);
    o(this.addr());
    let f = read_usize(this.stages());
    SCOREBOARD.record(f != 0 && this.current_stage() == 0, || format!("create_section_stage({:#x}) stage {:#x} +0x30 {}", this.addr(), f, this.current_stage() as i32));
}

/// Comparer for `eng_auto_cup_advance_stage`.
pub(crate) unsafe extern "thiscall" fn compare_eng_auto_cup_advance_stage(this: u32) {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ENG_AUTO_CUP_ADVANCE_STAGE as u32);
    let before = this.current_stage() as i32;
    let last = before >= (this.stage_count() as i32).wrapping_sub(1);
    o(this.addr());
    let after = this.current_stage() as i32;
    SCOREBOARD.record(after == if last { before } else { before + 1 }, || format!("eng_auto_cup_advance_stage({:#x}) stage {} -> {}", this.addr(), before, after));
}

/// Comparer for `eng_auto_cup_create_final_stage`.
pub(crate) unsafe extern "thiscall" fn compare_eng_auto_cup_create_final_stage(this: u32) {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ENG_AUTO_CUP_CREATE_FINAL_STAGE as u32);
    o(this.addr());
    let f = read_usize(this.stages() + 4);
    SCOREBOARD.record(f != 0, || format!("eng_auto_cup_create_final_stage({:#x}) without a stage of the final", this.addr()));
}

/// Comparer for `eng_auto_cup_rank_teams`.
pub(crate) unsafe extern "thiscall" fn compare_eng_auto_cup_rank_teams(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ENG_AUTO_CUP_RANK_TEAMS as u32)(this)
}

/// Comparer for `eng_auto_cup_collect_entrants`.
pub(crate) unsafe extern "thiscall" fn compare_eng_auto_cup_collect_entrants(this: u32) -> i32 {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_ENG_AUTO_CUP_COLLECT_ENTRANTS as u32);
    eng_cc_cup_compare_entrant_list("eng_auto_cup_collect_entrants", this, &[(this.addr() + cup::TEAM_COUNT, 2), (G_MOUSE_LEFT_BUTTON_DOWN, 4)], || o(this.addr()), || collect_auto_cup_entrants(this), |_, n| n.max(0) as u32 * 6)
}

/// Comparer for `eng_auto_cup_create_round_table`.
pub(crate) unsafe extern "thiscall" fn compare_eng_auto_cup_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_ENG_AUTO_CUP_CREATE_ROUND_TABLE as u32);
    asia_club_champ_compare_round_table("eng_auto_cup_create_round_table", stage, ldv_trophy_stage(stage), rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| eng_auto_cup_create_round_table(this, stage, r, e, l))
}
