use super::*;

// The comparers of the routines in ../comp/comp.rs.

/// Comparer for `send_prize_money_news`.
pub(crate) unsafe extern "thiscall" fn compare_send_prize_money_news(this: u32, club: u32, lo: u32, hi: i32, position: u32, round: u32, fixture: u32, kind: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, i32, u32, u32, u32, u32)>(IDX_SEND_PRIZE_MONEY_NEWS as u32)(this, club, lo, hi, position, round, fixture, kind)
}

/// Comparer for `send_tv_rights_news`.
pub(crate) unsafe extern "thiscall" fn compare_send_tv_rights_news(this: u32, club: u32, value: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_SEND_TV_RIGHTS_NEWS as u32)(this, club, value)
}

/// Comparer for `all_stages_complete`.
pub(crate) unsafe extern "thiscall" fn compare_all_stages_complete(this: u32) -> u8 {
    original_fn::<unsafe extern "thiscall" fn(u32) -> u8>(IDX_ALL_STAGES_COMPLETE as u32)(this)
}

/// Comparer for `comp_collect_club_list`.
pub(crate) unsafe extern "thiscall" fn compare_comp_collect_club_list(this: u32, list: *mut u32, x: u32) -> u16 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, *mut u32, u32) -> u16>(IDX_COMP_COLLECT_CLUB_LIST as u32);
    let mut l2 = 0u32;
    let reg = [(0xb67a34u32, 4u32)];
    let (a, b, igual, _, _) = crate::comparison::side_by_side(&reg, || o(this, list, x), || comp_collect_club_list(this, &mut l2, x));
    let mesmas = a == b && (*list == 0) == (l2 == 0) && (*list == 0 || core::slice::from_raw_parts(*list as *const u32, a as u32 as usize) == core::slice::from_raw_parts(l2 as *const u32, b as u32 as usize));
    if l2 != 0 {
        exe::crt_free(l2);
    }
    SCOREBOARD.record(igual && mesmas, || format!("comp_collect_club_list: count original={} rust={}", a, b));
    a
}

/// Comparer for `find_club_progress`.
pub(crate) unsafe extern "thiscall" fn compare_find_club_progress(this: u32, club: u32, stage_id: *mut i16, round: *mut i16, status: *mut u8) {
    let (mut f2, mut r2, mut s2) = (*stage_id, *round, *status);
    original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut u8)>(IDX_FIND_CLUB_PROGRESS as u32)(this, club, stage_id, round, status);
    find_club_progress(this, club, &mut f2, &mut r2, &mut s2);
    let ok = f2 == *stage_id && r2 == *round && s2 == *status;
    SCOREBOARD.record(ok, || format!("find_club_progress: original ({}, {}, {}) rust ({}, {}, {})", *stage_id, *round, *status, f2, r2, s2));
}

/// Comparer for `get_first_stage_of_group`.
pub(crate) unsafe extern "thiscall" fn compare_get_first_stage_of_group(this: u32, k: i32) -> i32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i32) -> i32>(IDX_GET_FIRST_STAGE_OF_GROUP as u32);
    if k < -1 || k > this.current_stage() as i32 {
        return o(this.addr(), k);
    }
    let r = o(this.addr(), k);
    let n = get_first_stage_of_group(this.addr(), k);
    SCOREBOARD.record(r == n, || format!("get_first_stage_of_group({}): original={} rust={}", k, r, n));
    r
}

/// Comparer for `get_current_stage`.
pub(crate) unsafe extern "thiscall" fn compare_get_current_stage(this: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_GET_CURRENT_STAGE as u32)(this)
}

/// Comparador: rotina pura; compara o byte devolvido.
pub(crate) unsafe extern "C" fn compare_comp_active_key_nation_of_club(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_COMP_ACTIVE_KEY_NATION_OF_CLUB as u32)(club);
    let n = comp_active_key_nation_of_club(club);
    SCOREBOARD.record(r == n, || format!("comp_active_key_nation_of_club({:#x}) original={} rust={}", club, r, n));
    r
}

/// Comparador: rotina pura; compara o byte devolvido.
pub(crate) unsafe extern "C" fn compare_comp_active_key_nation_of_stadium(stadium: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_COMP_ACTIVE_KEY_NATION_OF_STADIUM as u32)(stadium);
    let n = comp_active_key_nation_of_stadium(stadium);
    SCOREBOARD.record(r == n, || format!("comp_active_key_nation_of_stadium({:#x}) original={} rust={}", stadium, r, n));
    r
}

/// Comparer for `comp_key_nation_entry_from_active_index`.
pub(crate) unsafe extern "C" fn compare_comp_key_nation_entry_from_active_index(active: i8) -> i32 {
    let o = original_fn::<unsafe extern "C" fn(i8) -> i32>(IDX_COMP_KEY_NATION_ENTRY_FROM_ACTIVE_INDEX as u32);
    if key_nation_by_active_index(active).is_none() {
        return o(active); // simplification: the box does not run twice
    }
    let r = o(active);
    let n = comp_key_nation_entry_from_active_index(active);
    SCOREBOARD.record(r == n, || format!("comp_key_nation_entry_from_active_index({}) original={} rust={}", active, r, n));
    r
}

/// Comparer for `get_fixture_match_importance`.
pub(crate) unsafe extern "thiscall" fn compare_get_fixture_match_importance(this: u32, p: u32, a: u32, b: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32>(IDX_GET_FIXTURE_MATCH_IMPORTANCE as u32)(this, p, a, b);
    let n = get_fixture_match_importance(this, p, a, b);
    SCOREBOARD.record(r == n, || format!("get_fixture_match_importance({:x}, match {:x}, {}, {}) original={} rust={}", this, p, a, b, r, n));
    r
}

/// Comparer for `get_stage`.
pub(crate) unsafe extern "thiscall" fn compare_get_stage(this: u32, k: i32) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i32) -> u32>(IDX_GET_STAGE as u32);
    if k < -1 || k > this.current_stage() as i32 {
        return o(this.addr(), k); // simplification: the box, original only
    }
    let r = o(this.addr(), k);
    let n = get_stage(this.addr(), k);
    SCOREBOARD.record(r == n, || format!("get_stage({:x}, {}) original={:x} rust={:x}", this.addr(), k, r, n));
    r
}

/// Comparer for `comp_active_key_nation_of_fixture`.
pub(crate) unsafe extern "C" fn compare_comp_active_key_nation_of_fixture(comp: u32, fixture: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u8>(IDX_COMP_ACTIVE_KEY_NATION_OF_FIXTURE as u32)(comp, fixture);
    let n = comp_active_key_nation_of_fixture(comp, fixture);
    SCOREBOARD.record(r == n, || format!("comp_active_key_nation_of_fixture(competition {}, match {:x}) original={} rust={}", read_usize(comp) as i32, fixture, r, n));
    r
}

/// Comparer for `are_round_fixtures_known`.
pub(crate) unsafe extern "thiscall" fn compare_are_round_fixtures_known(this: u32, stage: i32, round: i32) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i32, i32) -> u32>(IDX_ARE_ROUND_FIXTURES_KNOWN as u32);
    if stage < -1 && stage <= this.current_stage() as i32 {
        return o(this.addr(), stage, round); // simplification: the box, original only
    }
    let r = o(this.addr(), stage, round);
    let n = are_round_fixtures_known(this.addr(), stage, round);
    SCOREBOARD.record(r == n, || format!("are_round_fixtures_known({:x}, {}, {}) original={} rust={}", this.addr(), stage, round, r, n));
    r
}

/// Comparer for `counts_for_fixture_clash`.
pub(crate) unsafe extern "thiscall" fn compare_counts_for_fixture_clash(this: u32, game: u32, other: u32) -> u32 {
    let game = Fixture(game);
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_COUNTS_FOR_FIXTURE_CLASH as u32)(this, game.addr(), other);
    let n = counts_for_fixture_clash(this, game.addr(), other);
    SCOREBOARD.record(r == n, || format!("counts_for_fixture_clash(round {}) original={} rust={}", game.round_name(), r, n));
    r
}

/// Comparer for `special_club`.
pub(crate) unsafe extern "stdcall" fn compare_special_club(club: u32) -> u32 {
    let r = original_fn::<unsafe extern "stdcall" fn(u32) -> u32>(IDX_SPECIAL_CLUB as u32)(club);
    let v = special_club(club);
    SCOREBOARD.record(r == v, || format!("special_club({:#x}) original={} rust={}", club, r, v));
    r
}
