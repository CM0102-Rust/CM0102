use super::*;

// The comparers of the routines in ../comp/eurocomp/european_cup.rs.

/// Comparer for `draw_phase1_groups`.
///
/// Only the original runs (it draws, pays prizes, allocates the stages and sends news), checked against the plan made
/// beforehand: with 32 clubs, the 8 stages in [+0xc], +0x30 = 7, and the clubs of the stage tables (+0xb1, rows of 0x3b
/// bytes, 4 per stage) are exactly the 32 of the plan.
pub(crate) unsafe extern "thiscall" fn compare_draw_phase1_groups(this: u32) {
    let this = Cup(this);
    let plan = group_draw_clubs(this);
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_DRAW_PHASE1_GROUPS as u32)(this.addr());
    if plan.len() != 32 || read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(KEY_CLUB_COMP_UEFA_CUP) * 4) == 0 {
        return;
    }
    let stages = this.stages();
    let mut vistos = Vec::with_capacity(32);
    let mut ok = this.current_stage() == 7;
    for g in 0..8u32 {
        let f = League(read_usize(stages + g * 4));
        if f.is_null() || f.table() == 0 {
            ok = false;
            break;
        }
        for r in 0..4u32 {
            vistos.push(read_usize(f.table() + r * league_table_row::SIZE));
        }
    }
    vistos.sort_unstable();
    ok = ok && vistos == plan;
    SCOREBOARD.record(ok, || format!("draw_phase1_groups: as stages not has os 32 clubs of the plan (+0x30 = {})", this.current_stage() as i32));
}

/// Comparer for `european_cup_compare_clubs_by_seed`.
pub(crate) unsafe extern "C" fn compare_european_cup_compare_clubs_by_seed(a: *const u32, b: *const u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(*const u32, *const u32) -> i32>(IDX_EUROPEAN_CUP_COMPARE_CLUBS_BY_SEED as u32)(a, b);
    let n = european_cup_compare_clubs_by_seed(a, b);
    SCOREBOARD.record(r == n, || format!("european_cup_compare_clubs_by_seed: original={} rust={}", r, n));
    r
}

/// Comparer for `european_cup_rank_teams`.
pub(crate) unsafe extern "thiscall" fn compare_european_cup_rank_teams(this: u32) {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_EUROPEAN_CUP_RANK_TEAMS as u32);
    if read_usize(this.addr() + 8) == 0 || this.entrant_book() == 0 || this.entrant_count() <= 0 {
        return o(this.addr());
    }
    let n = this.entrant_count() as u32;
    let mut v: Vec<u32> = (0..n).map(|i| read_usize(this.entrant_book() + i * 6) as u32).collect();
    exe::comp_util_sort_clubs_by_strength((v.as_mut_ptr()) as u32, n as i32);
    let rounds_of_cup: unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, u32) -> u32 = core::mem::transmute((read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE)) as usize);
    let (mut nm, mut id) = (0i16, 0i16);
    let knockout = rounds_of_cup(this.addr(), 0xc, &mut nm, &mut id, 0);
    let plan = if knockout != 0 { planned_final_positions(this, knockout, nm).0 } else { Vec::new() };
    exe::crt_free(knockout);
    o(this.addr());
    if plan.iter().any(|&(k, _)| k as u32 >= n) {
        return; // the original reads past the vector: no check
    }
    let wrong = plan.iter().find(|&&(k, p)| {
        let c = v[k as u32 as usize] as u32;
        c != 0 && {
            let e = CompStatsClub(exe::comp_stats_find_club_entry(read_usize(this.addr() + 8), c));
            e.is_null() || e.final_position() != p
        }
    });
    SCOREBOARD.record(wrong.is_none(), || format!("european_cup_rank_teams: a position {:?} not bate", wrong));
}

/// Comparer for `draw_phase2_groups`.
///
/// Only the original routine runs (it draws, pays prize money, allocates the stages and sends news; and it calls itself
/// again), checking the plan: on the outer call (attempt 0), stages 8..11 exist, +0x30 = 11 and the clubs of their
/// tables (+0xb1, 0x3b-byte rows) are the 16 qualified clubs.
pub(crate) unsafe extern "thiscall" fn compare_draw_phase2_groups(this: u32, attempt: u32) {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_DRAW_PHASE2_GROUPS as u32);
    if attempt as u8 != 0 || read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(KEY_CLUB_COMP_UEFA_CUP) * 4) == 0 {
        return o(this.addr(), attempt);
    }
    let plan = second_stage_clubs(this);
    o(this.addr(), attempt);
    let mut vistos = Vec::with_capacity(16);
    let mut ok = this.current_stage() == 11;
    for h in 8..12u32 {
        let f = League(read_usize(this.stages() + h * 4));
        if f.is_null() || f.table() == 0 {
            ok = false;
            break;
        }
        for r in 0..4u32 {
            vistos.push(read_usize(f.table() + r * league_table_row::SIZE));
        }
    }
    vistos.sort_unstable();
    ok = ok && vistos == plan;
    SCOREBOARD.record(ok, || format!("draw_phase2_groups: as stages not has os 16 classificados (+0x30 = {})", this.current_stage() as i32));
}

/// Comparer for `european_cup_compare_phase2_draw_entries`.
pub(crate) unsafe extern "C" fn compare_european_cup_compare_phase2_draw_entries(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_EUROPEAN_CUP_COMPARE_PHASE2_DRAW_ENTRIES as u32)(a, b);
    let n = european_cup_compare_phase2_draw_entries(a, b);
    SCOREBOARD.record(r == n, || format!("european_cup_compare_phase2_draw_entries: original={} rust={}", r, n));
    r
}

/// Comparer for `european_cup_update_staff_records_for_status`.
pub(crate) unsafe extern "thiscall" fn compare_european_cup_update_staff_records_for_status(this: u32, club: u32, outcome: u32, stage: u32, a: u32, game: u32, end: u32) -> u32 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32) -> u32>(IDX_EUROPEAN_CUP_UPDATE_STAFF_RECORDS_FOR_STATUS as u32);
    let (d, f) = (outcome as u8, stage as u8);
    // the original’s bands compare the stage byte as signed (0x80 to 0xfe count as stage 1)
    let sai = if f == 0xff {
        d == 0xff || d == 2
    } else if (f as i8) < 0xc {
        d == 0xfe
    } else if f == 0xc {
        d == 1 || d == 2 || d == 0xff
    } else {
        false
    };
    let before = if !club.is_null() { club.continental_comp_id() as i32  } else { 0 };
    let r = o(this, club.addr(), outcome, stage, a, game, end);
    let after = if !club.is_null() { club.continental_comp_id() as i32  } else { 0 };
    let same = r == 0 && (club.is_null() || after == if sai { -1 } else { before });
    SCOREBOARD.record(same, || format!("european_cup_update_staff_records_for_status({:#x}, {:#x}, {}, {}) original={} +0x1db {} -> {} sai={}", this, club.addr(), d, f, r, before, after, sai));
    r
}

/// Comparer for `draw_quarter_finals`.
pub(crate) unsafe extern "thiscall" fn compare_draw_quarter_finals(this: u32) {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_DRAW_QUARTER_FINALS as u32);
    let mut vivos: Vec<u32> = Vec::new();
    let mut away: Vec<u32> = Vec::new();
    for g in 0..4i8 {
        vivos.push((second_stage_group_club(this, g, 0)).addr());
        vivos.push((second_stage_group_club(this, g, 1)).addr());
        away.push((second_stage_group_club(this, g, 2)).addr());
        away.push((second_stage_group_club(this, g, 3)).addr());
    }
    o(this.addr());
    let stage = Cup(read_usize(this.stages() + 0x30));
    if stage.is_null() {
        SCOREBOARD.record(false, || format!("draw_quarter_finals({:#x}) without stage", this.addr()));
        return;
    }
    let list = stage.team_table();
    let mut found: Vec<u32> = (0..8).map(|k| read_usize(list + 6 * k)).collect();
    let mut expected = vivos.clone();
    found.sort_unstable();
    expected.sort_unstable();
    let left = away.iter().all(|&c| read_i32(c + club::CONTINENTAL_COMP_ID) == -1);
    let same = found == expected && left && stage.team_count() == 8 && (this.current_stage() as i32) == 0xc;
    SCOREBOARD.record(same, || format!("draw_quarter_finals({:#x}) expected={:x?} list={:x?} left={} +0x30={}", this.addr(), expected, found, left, (this.current_stage() as i32)));
}

/// Comparer for `european_cup_collect_club_list`.
///
/// Comparer of `european_cup_collect_club_list`: the original routine allocates the list (only it runs; the caller frees). The plan, made
/// beforehand in a local list from the same entrants: the count (low word of the return value) and the clubs of its
/// list must be equal.
///
/// For the types that go to `comp_collect_club_list` and without a list: the return value and the output as the original left them.
pub(crate) unsafe extern "thiscall" fn compare_european_cup_collect_club_list(this: u32, out: u32, kind: u32) -> u32 {
    let this = Cup(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_EUROPEAN_CUP_COLLECT_CLUB_LIST as u32);
    let t = kind as u8;
    let without_7 = match t {
        1 => Some(true),
        2 => Some(false),
        3 if (this.current_stage() as i32) == 0xb => Some(false),
        _ => None,
    };
    let mut plan = [0u32; 71];
    let n = match without_7 {
        Some(s) if this.entrant_capacity() <= 71 => active_entrants(this, s, plan.as_mut_ptr()),
        _ => return o(this.addr(), out, kind),
    };
    let r = o(this.addr(), out, kind);
    let v = read_usize(out);
    if v == 0 {
        SCOREBOARD.record(r as u16 == 0, || format!("european_cup_collect_club_list({:#x}, {}) without list original={:#x}", this.addr(), t, r));
        return r;
    }
    let list = core::slice::from_raw_parts(v as *const u32, (n.max(0) as u32).min(71) as usize);
    let same = r as u16 as i16 == n && list == &plan[..list.len()];
    SCOREBOARD.record(same, || format!("european_cup_collect_club_list({:#x}, {}) original={:#x} rust={} list={:x?} plan={:x?}", this.addr(), t, r, n, list, &plan[..list.len()]));
    r
}

/// Comparer for `european_cup_collect_entrants` (`european_cup_collect_entrants`; comparison mode: see the header of motor.rs).
///
/// The original allocates (only it runs); the plan then checks everything it wrote: the new list, copied and refilled
/// by the copy (fill_champions_league_entrants only reads the clubs, which the original does not change), must come out
/// equal, as must +0x36, +0x38 and the return value.
pub(crate) unsafe extern "thiscall" fn compare_european_cup_collect_entrants(this: u32) -> u32 {
    let this = Cup(this);
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_EUROPEAN_CUP_COLLECT_ENTRANTS as u32)(this.addr());
    let t = this.entrant_book();
    if t == 0 {
        SCOREBOARD.record(r == 0, || format!("european_cup_collect_entrants({:x}) without list original={}", this.addr(), r));
        return r;
    }
    let mut v = core::slice::from_raw_parts(t as *const u8, 0x47 * 6).to_vec();
    let total = fill_champions_league_entrants(v.as_mut_ptr() as u32);
    let n = if total == 0x47 { 1 } else { 0 };
    let same = r == n
        && v[..] == *core::slice::from_raw_parts(t as *const u8, 0x47 * 6)
        && this.entrant_count() == if n == 1 { 0x47 } else { 0 }
        && this.entrant_capacity() == 0x47;
    SCOREBOARD.record(same, || format!("european_cup_collect_entrants({:x}) original={} +0x36={} rust={} total={}", this.addr(), r, this.entrant_count(), n, total));
    r
}

/// Comparer for `build_qualifying_entry_table`.
pub(crate) unsafe extern "thiscall" fn compare_build_qualifying_entry_table(this: u32) -> i32 {
    let this = Cup(this);
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_BUILD_QUALIFYING_ENTRY_TABLE as u32)(this.addr());
    let t = this.team_table();
    if t == 0 || this.team_count() != 0x37 {
        SCOREBOARD.record(r == -1 && t == 0, || format!("build_qualifying_entry_table({:x}) original={} table={:x} +0x3e={}", this.addr(), r, t, this.team_count()));
        return r;
    }
    let mut v = core::slice::from_raw_parts(t as *const u8, 0x14a).to_vec();
    fill_qualifying_table(this, v.as_mut_ptr() as u32);
    let same = r == 1 && v[..] == *core::slice::from_raw_parts(t as *const u8, 0x14a);
    SCOREBOARD.record(same, || format!("build_qualifying_entry_table({:x}) original={} table={:x?}", this.addr(), r, &v[..]));
    r
}

/// Comparer for `european_cup_advance_stage`.
pub(crate) unsafe extern "thiscall" fn compare_european_cup_advance_stage(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_EUROPEAN_CUP_ADVANCE_STAGE as u32)(this)
}

/// Comparer for `process_fixture` (comparison mode: see the header of motor.rs): the comparer of `0x583b10`, as a dry
/// run.
///
/// The copy runs without the news and without the base, and the original routine runs fully, from the same state (the
/// coefficient words of the two nations and the finance records of the two clubs, restored after the dry run).
///
/// It checks the coefficient words, which the base does not touch, except through the stage draws (`0x585290`,
/// `0x585ab0`: the coefficient of the qualified clubs), which only run when the stage (`+0x30`) advances: then, no
/// comparison. The finances are not compared (the base pays the cup round prize into the same fields, `0x51a2fe`); the
/// prize follows the score branch that the coefficient points already check. Without a club, nation, national team or
/// finances: only the original routine.
pub(crate) unsafe extern "thiscall" fn compare_process_fixture(this: u32, game: u32, arg: u32) {
    let this = Cup(this);
    let game = Fixture(game);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_PROCESS_FIXTURE as u32);
    let (a, b) = if !game.is_null() { (game.home_club(), game.away_club()) } else { (Club(0), Club(0)) };
    if a.is_null() || b.is_null() {
        return o(this.addr(), game.addr(), arg); // simplification: without a club, original only
    }
    let (ca, cb) = (nation_coefficient_word(a), nation_coefficient_word(b));
    let (fa, fb) = (european_cup_club_finance(a.addr()), european_cup_club_finance(b.addr()));
    if ca == 0 || cb == 0 || fa == 0 || fb == 0 {
        return o(this.addr(), game.addr(), arg); // simplification: without nation, national team or finances, original only (crashes the same way)
    }
    let check = [(ca, 2), (cb, 2)];
    let before = crate::comparison::MemorySnapshot::read(&[(ca as usize as u32, 2), (cb as usize as u32, 2), (fa as usize as u32, 0x167), (fb as usize as u32, 0x167)]);
    let stage = this.current_stage() as i32;
    EUROPEAN_CUP_FIXTURE_DRY_RUN.store(true, Relaxed);
    crate::rng::pause_trace(|| crate::rng::without_counting(|| process_fixture(this.addr(), game.addr(), arg)));
    EUROPEAN_CUP_FIXTURE_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&check);
    before.write_back();
    o(this.addr(), game.addr(), arg);
    if (this.current_stage() as i32) != stage {
        return; // simplification: the stage advanced in the database and the draw added coefficient: no comparison
    }
    let mo = crate::comparison::MemorySnapshot::read(&check);
    SCOREBOARD.record(mo == mr, || format!("process_fixture(game {:x}) original={:x?} rust={:x?}", game.addr(), mo, mr));
}

/// Comparer for `european_cup_set_club_progress`.
pub(crate) unsafe extern "thiscall" fn compare_european_cup_set_club_progress(this: u32, club: u32, stage: u32, p1: u32, p2: u32, p3: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32)>(IDX_EUROPEAN_CUP_SET_CLUB_PROGRESS as u32);
    let e = CompStatsClub(exe::comp_stats_find_club_entry(read_usize(this + 8), club));
    if e.is_null() {
        return o(this, club, stage, p1, p2, p3); // simplification: without a record, original only
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(
        &[((e.addr() + comp_stats_club::CURRENT_POSITION) as usize as u32, 3)],
        || o(this, club, stage, p1, p2, p3),
        || european_cup_set_club_progress(this, club, stage, p1, p2, p3),
    );
    SCOREBOARD.record(igual, || format!("european_cup_set_club_progress(stage {} {} {} {}) original={:x?} rust={:x?}", stage as u8 as i8, p1 as u8, p2 as u8, p3 as u8, mo, mr));
}

/// Comparer for `european_cup_create_round_table`.
///
/// Side by side in the group stages: the original routine with the caller's outputs, the copy with its own outputs,
/// from the same [0xb67a34]; the outputs and the bytes written to the two tables must be equal (the copy's is freed).
///
/// The preliminaries and the knockout: only the original.
pub(crate) unsafe extern "thiscall" fn compare_european_cup_create_round_table(this: u32, stage: u32, rounds: *mut i16, id: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_EUROPEAN_CUP_CREATE_ROUND_TABLE as u32);
    let f = stage as u8 as i8;
    if f == -1 || f >= 0xc {
        return o(this, stage, rounds, id, league);
    }
    let (mut r2, mut i2, mut l2) = (0i16, 0i16, 0i32);
    let reg = [(0xb67a34u32, 4u32)];
    let (a, b, igual, _, _) = crate::comparison::side_by_side(
        &reg,
        || o(this, stage, rounds, id, league),
        || european_cup_create_round_table(this, stage, &mut r2, &mut i2, if league.is_null() { core::ptr::null_mut() } else { &mut l2 }),
    );
    let outs = *rounds == r2 && *id == i2 && (league.is_null() || *league == l2);
    let table = if a != 0 && b != 0 { league_written_table_bytes(a) == league_written_table_bytes(b) } else { a == 0 && b == 0 };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(igual && outs && table, || format!("european_cup_create_round_table({}): outs {} table {}", f, outs, table));
    a
}
