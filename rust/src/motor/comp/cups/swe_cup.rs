use super::*;

/// Destroys the Swedish Cup (`drop_cup_with_stages`, the club pool freed before the stages).
/// Original: `SweCup::~SweCup` (0x88ce20, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_swe_cup(this: usize) {
    drop_cup_with_stages(this, 0x970044, ClubListFree::BeforeStages);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_swe_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_SWE_CUP)(this)
}

/// The scalar deleting destructor of the Swedish Cup: `SweCup::~SweCup` and, with bit 0 of `flags`, the object (`delete_through`).
/// Original: `SweCup::scalar_deleting_destructor` (0x88ce00, swe_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_swe_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x88ce20)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_swe_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_SWE_CUP)(this, flags)
}

/// rule: the Swedish Cup's 244 clubs are all the Second Division clubs, the Swedish clubs of the lower divisions (up to
/// 214 in all), the First Division clubs (the last 16 added shuffled) and the Allsvenskan clubs; the first 232 are
/// sorted (`exe::crt_qsort` with 0x53fd40) and dealt in order into eight sections, alternately 30 (with 2 seeds) and 31
/// (with 1 seed) clubs: the unseeded slots from the front of the pool, the seeds at the back of the section, drawn at
/// random among the last 12 of the pool (`exe::utils_random`(12) + 232, again while the slot is taken). The dealt
/// sections become the new pool. Returns 1; out of memory 0.
///
/// `SWE_CUP_CLUB_POOL_SIZE` = 244; the pool (`exe::crt_malloc` of 0x3d0 into `SWE_CUP_CLUB_POOL`; none: the box of
/// line 0x29e of swe_cup.cpp and 0); four passes over the club table: the Second Division (key
/// `KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION`, no size check), the lower division clubs of Sweden (`club.nation()` key
/// `KEY_NATION_SWEDEN` and division `KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION`) while fewer than size − 30, the First
/// Division while fewer than the size, then 16 entries before the end shuffled (`exe::comp_util_shuffle_pointer_array`,
/// cdecl), and the Premier Division while fewer than the size. The sections (`exe::crt_malloc` of 4 per club; none: the
/// box of line 0x2d9 and 0) as above; the old pool freed (`exe::crt_free`) and the sections stored in its place.
/// Original: `SweCup::build_club_pool` (0x88da20, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_cup_build_club_pool(this: usize) -> u32 {
    let this = Cup(this);
    write_i16(this.addr() + SWE_CUP_CLUB_POOL_SIZE, 0xf4);
    let pool = exe::crt_malloc(0x3d0);
    write_usize(this.addr() + SWE_CUP_CLUB_POOL, pool);
    if pool == 0 {
        show_error_at(0xa8b4a0, 0x29e);
        return 0;
    }
    let size = || read_i16(this.addr() + SWE_CUP_CLUB_POOL_SIZE) as i32;
    let in_division = |c: Club, key: usize| division_comp_id(c.addr()) == Some(read_usize(key));
    let mut k = 0i32;
    swe_cup_pool_pass(pool, &mut k, |c, _| in_division(c, KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION));
    swe_cup_pool_pass(pool, &mut k, |c, k| {
        let nation = c.nation().addr();
        nation != 0 && read_usize(nation) == read_usize(KEY_NATION_SWEDEN) && in_division(c, KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION) && k < size() - 0x1e
    });
    swe_cup_pool_pass(pool, &mut k, |c, k| in_division(c, KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION) && k < size());
    exe::comp_util_shuffle_pointer_array(pool + k as usize * 4 - 0x40, 0x10); // the last 16 added
    swe_cup_pool_pass(pool, &mut k, |c, k| in_division(c, KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION) && k < size());
    exe::crt_qsort(pool, 0xe8, 4, 0x53fd40usize);
    let sections = exe::crt_malloc(size() as u32 * 4);
    if sections == 0 {
        show_error_at(0xa8b4a0, 0x2d9);
        return 0;
    }
    covered!("cx03_21 swedish cup club pool");
    let mut start: i16 = 0;
    for g in 0..8i32 {
        let (count, seeds): (i8, i8) = if g % 2 == 0 { (0x1e, 2) } else { (0x1f, 1) };
        let unseeded = count as i32 - seeds as i32;
        let (mut taken, mut i) = (0i32, 0i32);
        while taken < unseeded && i < size() {
            let club = read_usize(pool + i as usize * 4);
            if club != 0 {
                write_usize(sections + (start as i32 + taken) as usize * 4, club);
                taken += 1;
                write_usize(pool + i as usize * 4, 0);
            }
            i += 1;
        }
        let mut slot = count as i32;
        for _ in 0..seeds {
            let mut r = exe::utils_random(0xc) + 0xe8; // one of the last 12 of the pool
            while read_usize(pool + r as usize * 4) == 0 {
                r = exe::utils_random(0xc) + 0xe8;
            }
            write_usize(sections + (start as i32 + slot - 1) as usize * 4, read_usize(pool + r as usize * 4));
            slot -= 1;
            write_usize(pool + r as usize * 4, 0);
        }
        start = start.wrapping_add(count as i16);
    }
    exe::crt_free(pool);
    write_usize(this.addr() + SWE_CUP_CLUB_POOL, sections);
    1
}

/// rule: the Swedish Cup's own entrants are the first 30 clubs of the pool (the first section), taken out of it.
///
/// `cup::TEAM_COUNT` = 30; the list (`exe::crt_malloc` of 0xb4 into `cup::TEAM_TABLE`; none: the box of line 0x1a4 and
/// −1); entry k the pool's club k with class and status 0, and the pool slot cleared. Returns 1.
/// Original: `SweCup::collect_entrants` (0x88d5a0, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_cup_collect_entrants(this: usize) -> i32 {
    collect_swedish_cup_entrants(Cup(this)).0
}

/// rule: each of the Swedish Cup's seven preliminary sections (stages below 7) plays two single-match rounds: 30 clubs
/// (even stages) or 28 (odd stages) on 27/7, and the 16 left on 27/8 with one or two clubs entering there; the main
/// draw (stage 7) has six rounds: 64 clubs on 25/9, then 29/3, 9/4, the quarter-finals on 30/4, the semi-finals on 7/5
/// of the next year and the two-legged final from 21/5; the round prizes a share of the fund (−1); category 4 up to the
/// round of 16, 6 after.
///
/// `create_round_table(stage, &rounds, &extra, &out)` (virtual `comp_vtable::CREATE_SCHEDULE`). Stage (a signed byte)
/// below 7: `out` (if requested) = 0, 2 rounds, the extra label 0x464 + stage, the table (`exe::crt_malloc` of 0xd0;
/// none: the box of line 0xcb and 0) with `SWEDISH_CUP_EVEN_SECTION_ROUNDS` or `SWEDISH_CUP_ODD_SECTION_ROUNDS` by the
/// stage's parity (the remainder of a negative stage is −1: odd). Stage 7: `out` = 0, 6 rounds, extra 0, the table
/// (0x270; the box of line 0x119) with `SWEDISH_CUP_MAIN_DRAW_ROUNDS`. Above: 0, nothing written. Each round through
/// `fra_super_write_cup_round` (the dates, then the fields, as the original).
/// Original: `SweCup::create_round_table` (0x88cf40, swe_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn swe_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let cup = Cup(this);
    let s = stage as u8 as i8;
    let (table, label, row): (&[FraSuperCupRound], i16, u32) = if s < 7 {
        (if s % 2 == 0 { &SWEDISH_CUP_EVEN_SECTION_ROUNDS } else { &SWEDISH_CUP_ODD_SECTION_ROUNDS }, 0x464 + s as i16, 0xcb)
    } else if s == 7 {
        (&SWEDISH_CUP_MAIN_DRAW_ROUNDS, 0, 0x119)
    } else {
        return 0;
    };
    if !out.is_null() {
        *out = 0;
    }
    *rounds = table.len() as i16;
    *extra = label;
    let t = exe::crt_malloc(table.len() as u32 * 0x68);
    if t == 0 {
        show_error_at(0xa8b4a0, row);
        return 0;
    }
    covered!("cx03_21 swedish cup round table");
    let year = cup.year() as i32 as u32;
    for (i, r) in table.iter().enumerate() {
        fra_super_write_cup_round(t, i as u32, r, year);
    }
    t
}

/// Comparer for `swe_cup_build_club_pool`: side by side (the random generator in the compared regions, the copy's draws
/// not counted: `without_counting`); the original's
/// sections kept, the copy's compared with them (the 244 club pointers) and freed.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_build_club_pool(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_SWE_CUP_BUILD_CLUB_POOL);
    let cup = Cup(this);
    let before = read_usize(this + SWE_CUP_CLUB_POOL);
    let (lo, lr) = (core::cell::Cell::new(0usize), core::cell::Cell::new(0usize));
    let mut regions = crate::rng::STATE_REGIONS.to_vec();
    regions.push((this + SWE_CUP_CLUB_POOL_SIZE, 2));
    regions.push((0xb67a34, 4));
    let (a, b, same, mo, mc) = crate::comparison::side_by_side(&regions, || {
        let r = o(this);
        lo.set(read_usize(this + SWE_CUP_CLUB_POOL));
        write_usize(this + SWE_CUP_CLUB_POOL, before);
        r
    }, || crate::rng::without_counting(|| {
        let r = swe_cup_build_club_pool(this);
        lr.set(read_usize(this + SWE_CUP_CLUB_POOL));
        write_usize(this + SWE_CUP_CLUB_POOL, lo.get());
        r
    }));
    let (lo, lr) = (lo.get(), lr.get());
    let n = 4 * swe_cup_pool(cup).1.max(0) as usize;
    let pools = a == 0 || (lo != 0 && lr != 0 && core::slice::from_raw_parts(lo as *const u8, n) == core::slice::from_raw_parts(lr as *const u8, n));
    if lr != 0 && lr != lo && a != 0 {
        exe::crt_free(lr);
    }
    SCOREBOARD.record(same && a == b && pools, || format!("swe_cup_build_club_pool({:#x}) returned {} x {} memory {} pools {} {:x?} {:x?}", this, a, b, same, pools, mo, mc));
    a
}

/// Comparer for `swe_cup_collect_entrants`: side by side over the team count and the first 30 pool slots (which it
/// clears), the return and the list (`eng_cc_cup_compare_entrant_list`, the copy's list freed).
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_collect_entrants(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_SWE_CUP_COLLECT_ENTRANTS);
    let cup = Cup(this);
    let pool = read_usize(this + SWE_CUP_CLUB_POOL);
    eng_cc_cup_compare_entrant_list("swe_cup_collect_entrants", cup, &[(this + cup::TEAM_COUNT, 2), (pool, 0x78)], || o(this),
        || collect_swedish_cup_entrants(cup), |_, n| 6 * n.max(0) as usize)
}

/// Comparer for `swe_cup_create_round_table`: side by side for every stage (the table bytes the rounds write, the
/// outputs and the return); the copy's table freed. Unlike the single-stage cups, every stage up to 7 builds a table.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_SWE_CUP_CREATE_ROUND_TABLE);
    if (stage as u8 as i8) > 7 {
        let a = o(this, stage, rounds, extra, out);
        SCOREBOARD.record(a == 0, || format!("swe_cup_create_round_table(stage {}) returned {:#x}", stage as u8 as i8, a));
        return a;
    }
    let (mut r2, mut e2) = (*rounds, *extra);
    let mut s2 = if out.is_null() { 0 } else { *out };
    let (a, b, same, _, _) = crate::comparison::side_by_side(&[(0xb67a34usize, 4usize)], || o(this, stage, rounds, extra, out),
        || swe_cup_create_round_table(this, stage, &mut r2, &mut e2, if out.is_null() { core::ptr::null_mut() } else { &mut s2 }));
    let outs = *rounds == r2 && *extra == e2 && (out.is_null() || *out == s2);
    let table = if a != 0 && b != 0 { eng_cc_cup_written_round_bytes(a, *rounds) == eng_cc_cup_written_round_bytes(b, r2) } else { a == 0 && b == 0 };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(same && outs && table, || format!("swe_cup_create_round_table(stage {}): outs {} ({} x {}) table {}", stage as u8 as i8, outs, *rounds, r2, table));
    a
}

/// rule: each of the Swedish Cup's seven preliminary sections is a stage of its own: the next 31 clubs of the pool for
/// even stages, 30 for odd ones (the pool's sections, after the cup's own first 30), taken out of the pool.
///
/// `create_preliminary_stage(stage)` (thiscall, ret 4; the stage a signed byte): the vector (`exe::crt_malloc` of 4 per
/// club; none: the box of line 0x32b of swe_cup.cpp); the first non-empty pool slots (`SWE_CUP_CLUB_POOL`, up to the
/// pool size) cleared into it; the stage (`swe_cup_new_stage` with the stage, the count and the importance bias
/// `cup::IMPORTANCE_BIAS`); the vector and the round table freed; no stage: the box of line 0x347; otherwise
/// `cup::CURRENT_STAGE` = stage. Its first round is not drawn here.
/// Original: `SweCup::create_preliminary_stage` (0x88dda0, swe_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn swe_cup_create_preliminary_stage(this: usize, stage: u32) {
    let this = Cup(this);
    let g = stage as u8 as i8 as i32;
    let n: i16 = if g % 2 == 0 { 0x1f } else { 0x1e };
    let teams = exe::crt_malloc(n as i32 as u32 * 4);
    if teams == 0 {
        return show_error_at(0xa8b4a0, 0x32b);
    }
    covered!("cx03_22 swedish cup preliminary stage");
    let (pool, size) = swe_cup_pool(this);
    let (mut k, mut i): (i16, i16) = (0, 0);
    while k < n && i < size {
        let club = read_usize(pool + i as usize * 4);
        if club != 0 {
            write_usize(teams + k as usize * 4, club);
            k += 1;
            write_usize(pool + i as usize * 4, 0);
        }
        i += 1;
    }
    // the stage goes on as the caller passed it (only its low byte is meaningful; the slot uses the signed byte)
    let (created, table) = swe_cup_new_stage(this, stage, n as i32 as u32, teams, this.importance_bias() as u32);
    exe::crt_free(teams);
    exe::crt_free(table);
    if created == 0 {
        return show_error_at(0xa8b4a0, 0x347);
    }
    this.set_current_stage(g as usize);
}

/// rule: the Swedish Cup moves to its next stage; on reaching stage 7 it builds the main draw.
///
/// `advance_stage` (virtual `comp_vtable::ADVANCE_STAGE`): already at the last stage (`cup::CURRENT_STAGE` ≥
/// `cup::STAGE_COUNT` − 1): the box of line 0x35b; otherwise the stage + 1, and at 7 `swe_cup_create_main_draw_stage`
/// (thiscall, ret 0, through its detour).
/// Original: `SweCup::advance_stage` (0x88dfd0, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_cup_advance_stage(this: usize) {
    let cup = Cup(this);
    let current = cup.current_stage() as i32;
    if current >= cup.stage_count() as i32 - 1 {
        return show_error_at(0xa8b4a0, 0x35b);
    }
    cup.set_current_stage((current + 1) as usize);
    if current + 1 == 7 {
        covered!("cx03_22 swedish cup main draw due");
        let main_draw: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_SWECUP_CREATE_MAIN_DRAW_STAGE); // SweCup::create_main_draw_stage
        main_draw(this);
    }
}

/// rule: the Swedish Cup's main draw (stage 7) has the 64 clubs still in: those through (status 1) in the cup's own
/// first section and in each of the seven preliminary sections, in that order; its first round is drawn at once.
///
/// The vector (`exe::crt_malloc`(0x100); none: the box of line 0x380); for the cup itself and stages 0 to 6, each
/// entry of their team tables (`cup::TEAM_TABLE`, `cup::TEAM_COUNT`) with status (+5) 1 goes into it; a 65th: the box of
/// line 0x393 and nothing more (the vector stays allocated). The stage (`swe_cup_new_stage`: stage 7, 64 clubs, the
/// importance 0x14); the round table freed; no stage: the box of line 0x3a8 (the vector stays allocated); otherwise its
/// first round drawn (`exe::cup_draw_round`(stage, 0)) and the vector freed.
/// Original: `SweCup::create_main_draw_stage` (0x88e060, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_cup_create_main_draw_stage(this: usize) {
    let this = Cup(this);
    let teams = exe::crt_malloc(0x100);
    if teams == 0 {
        return show_error_at(0xa8b4a0, 0x380);
    }
    let mut n: i16 = 0;
    for g in -1i8..7 {
        let section = if g == -1 { this } else { Cup(read_usize(this.stages() + g as usize * 4)) };
        let mut i = 0i32;
        while i < section.team_count() as i32 {
            let entry = section.team_table() + i as usize * 6;
            if read_u8(entry + 5) == 1 {
                if n == 0x40 {
                    return show_error_at(0xa8b4a0, 0x393);
                }
                write_usize(teams + n as usize * 4, read_usize(entry));
                n += 1;
            }
            i += 1;
        }
    }
    covered!("cx03_22 swedish cup main draw");
    let (_, table) = swe_cup_new_stage(this, 7, 0x40, teams, 0x14);
    exe::crt_free(table);
    let main_draw = read_usize(this.stages() + 7 * 4);
    if main_draw == 0 {
        return show_error_at(0xa8b4a0, 0x3a8);
    }
    exe::cup_draw_round(main_draw, 0);
    exe::crt_free(teams);
}

/// Comparer for `swe_cup_create_preliminary_stage`: only the original runs (it allocates the stage); the plan: with a
/// stage in its slot, `cup::CURRENT_STAGE` is the stage.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_create_preliminary_stage(this: usize, stage: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_SWE_CUP_CREATE_PRELIMINARY_STAGE)(this, stage);
    let cup = Cup(this);
    let g = stage as u8 as i8 as i32;
    let created = read_usize(cup.stages() + g as usize * 4);
    SCOREBOARD.record(created == 0 || cup.current_stage() as i32 == g, || format!("swe_cup_create_preliminary_stage({:#x}, {}) stage {:#x} current {}", this, g, created, cup.current_stage() as i32));
}

/// Comparer for `swe_cup_advance_stage`: only the original runs (at stage 7 it builds and draws the main draw); the
/// plan: the stage up by one unless it was the last.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_advance_stage(this: usize) {
    let cup = Cup(this);
    let before = cup.current_stage() as i32;
    let last = before >= cup.stage_count() as i32 - 1;
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_CUP_ADVANCE_STAGE)(this);
    let after = cup.current_stage() as i32;
    SCOREBOARD.record(after == if last { before } else { before + 1 }, || format!("swe_cup_advance_stage({:#x}) {} -> {}", this, before, after));
}

/// Comparer for `swe_cup_create_main_draw_stage`: only the original runs (it allocates and draws); the plan: a stage
/// of 64 clubs in slot 7, all of them through (status 1) in the sections before.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_create_main_draw_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_CUP_CREATE_MAIN_DRAW_STAGE)(this);
    let stage = Cup(read_usize(Cup(this).stages() + 7 * 4));
    SCOREBOARD.record(!stage.is_null() && stage.team_count() == 0x40, || format!("swe_cup_create_main_draw_stage({:#x}) stage {:#x}", this, stage.addr()));
}

/// The Swedish Cup at career creation (`SweCup(year, record)`): 5 substitutes named and 3 substitutions, discipline rule
/// 0x1d, eight stages (seven preliminary sections and the main draw), a prize fund of 800,000; a new cup builds its
/// pool, its own 30 entrants, its rounds and tie tree, its statistics, the seven preliminary stages and the predicted
/// positions.
///
/// On the Cup base (`exe::new_cup`): the competition record (+4), the vtable 0x970044, the year, `cup::CURRENT_ROUND` =
/// 0, `cup::STAGE_INDEX` 0xff, `cup::CURRENT_STAGE` −1, `cup::STAGE_COUNT` 8, `cup::CLUB_SIDES` 1, 5 substitutes, 3
/// substitutions, `cup::DISCIPLINE_INDEX` 0x1d, `cup::RUN_BY_STAGES` 0 and the pool (`SWE_CUP_CLUB_POOL`) null. If the
/// saved state loads (`exe::cup_load_from_disk`(this, 1) ≠ 0), returns this. Otherwise: the stage vector
/// (`exe::crt_malloc` of 4 per stage; none with no stages); the pool (`build_club_pool`); the entrants
/// (`collect_entrants`; only 0 shows the box of line 0x55 and returns: its −1 for no memory goes on); the prize fund
/// 800,000 and the round table (`build_cup_round_table_by_vtable`); the tie tree (`exe::cup_map_fixture_tree`; 0: the
/// box of line 0x63 and this); the statistics (`create_comp_stats_at_8`; none: the box of line 0x6a and this); the
/// stages and the predicted positions (`swe_cup_stages_and_ranking` with `rank_teams`). Returns this.
/// Original: `SweCup::SweCup` (0x88cbb0, swe_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_swe_cup(this: usize, year: u32, record: usize) -> usize {
    let cup = Cup(this);
    exe::new_cup(this);
    write_usize(this + 4, record);
    write_usize(this, 0x970044); // the Swedish Cup vtable
    cup.set_year(year as i16);
    cup.set_current_round(0);
    cup.set_stage_index(0xff);
    cup.set_current_stage(0xffff_ffff);
    cup.set_stage_count(8);
    cup.set_club_sides(1);
    cup.set_substitutes_named(5);
    cup.set_substitutions_allowed(3);
    cup.set_discipline_index(0x1d);
    cup.set_run_by_stages(0);
    write_usize(this + SWE_CUP_CLUB_POOL, 0);
    if exe::cup_load_from_disk(this, 1) != 0 {
        return this;
    }
    covered!("cx03_23 swedish cup new");
    let stages = cup.stage_count() as i32;
    cup.set_stages(if stages > 0 { exe::crt_malloc(stages as u32 * 4) } else { 0 });
    swe_cup_call(cup, FN_SWECUP_BUILD_CLUB_POOL);
    if swe_cup_call(cup, FN_SWECUP_COLLECT_ENTRANTS) == 0 {
        show_error_at(0xa8b4a0, 0x55);
        return this;
    }
    cup.set_prize_fund(800_000);
    build_cup_round_table_by_vtable(cup);
    if exe::cup_map_fixture_tree(this) == 0 {
        show_error_at(0xa8b4a0, 0x63);
        return this;
    }
    if !create_comp_stats_at_8(this) {
        show_error_at(0xa8b4a0, 0x6a);
        return this;
    }
    swe_cup_stages_and_ranking(cup, || {
        swe_cup_call(cup, FN_SWECUP_RANK_TEAMS);
    });
    this
}

/// rule: at the turnover the Swedish Cup frees last season's teams, rounds and ties, archives its statistics and
/// moves to the next year; then a new pool, the cup's own 30 entrants, the rounds, the tie tree, the seven preliminary
/// stages and the predicted positions. Last season's stage objects are not destroyed (the new stages take their slots:
/// the old ones are lost; `DEFEITOS`).
///
/// `cup::SEASON_CLOSED` = 0; the team table and the round table freed and cleared; each round's tie table freed and
/// cleared, then the array freed and cleared; the season archived (`exe::comp_stats_archive_season_and_reset`(stats, 1),
/// with statistics); the year up by one, `cup::CURRENT_ROUND` and `cup::RUN_BY_STAGES` 0; the pool (`build_club_pool`);
/// the entrants (`collect_entrants`; negative: the box of line 0x1f1 and out), the rules (virtual
/// `comp_vtable::SET_UP_RULES`; negative: 0x1f8), the tie tree (virtual `cup_vtable::MAP_FIXTURE_TREE`; negative:
/// 0x1ff); then `swe_cup_stages_and_ranking` with the virtual `comp_vtable::SET_PREDICTED_POSITIONS`. The original
/// returns what the last call left in eax; the copy returns 0.
/// Original: `SweCup::start_new_season` (0x88d690, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_cup_start_new_season(this: usize) -> u32 {
    let cup = Cup(this);
    cup.set_season_closed(0);
    if cup.team_table() != 0 {
        exe::crt_free(cup.team_table());
        cup.set_team_table(0);
    }
    if cup.round_table() != 0 {
        exe::crt_free(cup.round_table());
        cup.set_round_table(0);
    }
    if cup.tie_tables() != 0 {
        let mut r = 0i32;
        while r < cup.round_count() as i32 {
            let slot = cup.tie_tables() + r as usize * 4;
            if read_usize(slot) != 0 {
                exe::crt_free(read_usize(slot));
                write_usize(slot, 0);
            }
            r += 1;
        }
        exe::crt_free(cup.tie_tables());
        cup.set_tie_tables(0);
    }
    let stats = League(this).comp_stats();
    if stats != 0 {
        exe::comp_stats_archive_season_and_reset(stats, 1);
    }
    cup.set_year(cup.year().wrapping_add(1)); // the next edition
    cup.set_current_round(0);
    cup.set_run_by_stages(0);
    swe_cup_call(cup, FN_SWECUP_BUILD_CLUB_POOL);
    if swe_cup_call(cup, FN_SWECUP_COLLECT_ENTRANTS) < 0 {
        show_error_at(0xa8b4a0, 0x1f1);
        return 0;
    }
    if call_cup_virtual(cup, comp_vtable::SET_UP_RULES) < 0 {
        show_error_at(0xa8b4a0, 0x1f8);
        return 0;
    }
    if call_cup_virtual(cup, cup_vtable::MAP_FIXTURE_TREE) < 0 {
        show_error_at(0xa8b4a0, 0x1ff);
        return 0;
    }
    covered!("cx03_23 swedish cup turnover");
    swe_cup_stages_and_ranking(cup, || {
        call_cup_virtual(cup, comp_vtable::SET_PREDICTED_POSITIONS);
    });
    0
}

/// rule: the Swedish Cup's predicted positions: the pool sorted by reputation (`exe::crt_qsort` with 0x4b07d0); from
/// the pool's second club on, 32 clubs share place 1, the next 16 place 33, then 8 at 49, 4 at 57, 2 at 61 and 1 at 63;
/// every club after them place 63 as well. The pool's first club gets no place (`DEFEITOS`: the count starts at 1).
///
/// Without statistics (+8): the box of line 0x408 and nothing. Each place through Comp_Stats::set_club_final_position
/// (`exe::comp_stats_set_club_final_position`(stats, club, place), thiscall, ret 8; the original pushes the place byte
/// in a dword whose high bytes are stack garbage: the routine reads the byte).
/// Original: `SweCup::rank_teams` (0x88e420, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_cup_rank_teams(this: usize) {
    let cup = Cup(this);
    let stats = League(this).comp_stats();
    if stats == 0 {
        return show_error_at(0xa8b4a0, 0x408);
    }
    covered!("cx03_23 swedish cup predicted positions");
    let (pool, size) = swe_cup_pool(cup);
    exe::crt_qsort(pool, size as i32 as u32, 4, 0x4b07d0usize);
    let mut k: i16 = 1;
    let mut next: u8 = 1;
    let mut place: u8 = 0;
    for &count in SWEDISH_CUP_PLACE_GROUPS.iter() {
        place = next;
        next = next.wrapping_add(count);
        for _ in 0..count {
            exe::comp_stats_set_club_final_position(stats, read_usize(pool + k as usize * 4), place as u32);
            k += 1;
        }
    }
    while k < size {
        exe::comp_stats_set_club_final_position(stats, read_usize(pool + k as usize * 4), place as u32);
        k += 1;
    }
}

/// Comparer for `construct_swe_cup`: only the original runs (it allocates, draws and reads the save file), then the
/// plan is checked (`cup_constructor_plan_mismatch`).
pub(crate) unsafe extern "thiscall" fn compare_construct_swe_cup(this: usize, year: u32, record: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_SWE_CUP)(this, year, record);
    let error = cup_constructor_plan_mismatch(this, r, year, record, 0x970044, &SWEDISH_CUP_CONSTRUCTOR_FIELDS, false);
    SCOREBOARD.record(error.is_none(), || format!("construct_swe_cup({:#x}, {}, {:#x}): {}", this, year as u16, record, error.clone().unwrap_or_default()));
    r
}

/// Comparer for `swe_cup_start_new_season`: only the original runs; the plan: the year up by one.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_SWE_CUP_START_NEW_SEASON);
    compare_cup_new_season("swe_cup_start_new_season", Cup(this), || o(this))
}

/// Comparer for `swe_cup_rank_teams`: the original first; the pool's order put back, the copy run, and the pool and
/// every pool club's place compared.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_rank_teams(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_CUP_RANK_TEAMS);
    let cup = Cup(this);
    let (pool, size) = swe_cup_pool(cup);
    if League(this).comp_stats() == 0 || pool == 0 || size <= 0 {
        return o(this);
    }
    let n = 4 * size as usize;
    let before = core::slice::from_raw_parts(pool as *const u8, n).to_vec();
    o(this);
    let order = core::slice::from_raw_parts(pool as *const u8, n).to_vec();
    let places = swe_cup_pool_places(cup);
    core::ptr::copy_nonoverlapping(before.as_ptr(), pool as *mut u8, n);
    swe_cup_rank_teams(this);
    let same_order = core::slice::from_raw_parts(pool as *const u8, n) == &order[..];
    let after = swe_cup_pool_places(cup);
    SCOREBOARD.record(same_order && after == places, || format!("swe_cup_rank_teams({:#x}): order {} places {:?} x {:?}", this, same_order, places, after));
}

/// rule: the Swedish Cup news of a club's fate: with a news object, the cup tie result; without one, a club winning
/// (outcome 1) a preliminary section (stages below 7) gets "{club} through to {competition} Third Round." (0xa8b4d4,
/// the competition's short name); otherwise the generic competition news.
///
/// `build_fate_news_text(club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)` (10 dwords, ret 0x28). With `news`:
/// `exe::comp_util_write_cup_tie_result_news`(club_id, a5, a8, outcome, a6, text) (cdecl). Without: stage (a signed
/// byte) below 7 and outcome (a byte) 1, `european_cup_fate_text` with the format 0xa8b4d4,
/// `competition::SHORT_GENDER_NAME` and `competition::SHORT_NAME` of the competition `+4`, the competition linked;
/// anything else Comp::build_fate_news_text (`exe::comp_build_fate_news_text`, thiscall, ret 0x28) with a7 and `news`
/// cleared.
/// Original: `SweCup::build_fate_news_text` (0x88d910, swe_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn swe_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    if news != 0 {
        return exe::comp_util_write_cup_tie_result_news(club_id, a5, a8, outcome, a6, text);
    }
    if (stage as u8 as i8) < 7 && outcome as u8 == 1 {
        covered!("cx03_24 swedish cup through to the third round");
        let comp = Competition(read_usize(this + 4));
        return european_cup_fate_text(text, club_id, 0xa8b4d4, comp.short_gender_name(), comp.addr() + competition::SHORT_NAME, comp.addr());
    }
    exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, 0, a8, 0, text);
}

/// rule: the Swedish Cup's staff records: in the preliminary sections (stages below 7) a club going out (0xff) or
/// beaten (2) gets the knocked-out record, a club going through (0) the record of the next round, a section winner (1)
/// the record of qualifying for the main draw (round 0x1e, weight 0x5a); the weights from 1 to 80 by round (of 2); in
/// the main draw (stage 7) the winner and the runner-up get the final records.
///
/// `update_staff_records_for_status(club, outcome, stage, _, fixture, final)` (virtual
/// `comp_vtable::UPDATE_STAFF_RECORDS_FOR_STATUS`, ret 0x18); returns 0. Stage (a signed byte) below 7, weight =
/// `scale_by_round`(1, 0x50, the fixture's `round_number()`, 2): 0xff or 2, the knocked-out record
/// (`european_cup_add_knocked_out_record`: `round_prefix()`, `round_name()`, the weight); 0, the qualified record with
/// `round_prefix()` and the code (+7) of the round after the fixture's in `cup::ROUND_TABLE`; 1, the qualified record with
/// 0, 0x1e and 0x5a. Stage 7: 1, the winners record (0x86a800); 2, the runners-up record (0x86b0b0)
/// (`cup_record_final_result`). Anything else: nothing.
/// Original: `SweCup::update_staff_records_for_status` (0x88e2f0, swe_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn swe_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, final_: u32) -> u32 {
    let g = Fixture(game);
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let comp = read_usize(this + 4);
    if f < 7 {
        match d {
            0xff | 2 => {
                let weight = scale_by_round(1, 0x50, g.round_number(), 2);
                european_cup_add_knocked_out_record(club, comp, g.round_prefix() as u16 as u32, g.round_name() as u16 as u32, weight);
            }
            0 => {
                covered!("cx03_24 swedish cup section round won");
                let weight = scale_by_round(1, 0x50, g.round_number(), 2);
                let next = read_u16(Cup(this).round_table() + (g.round_number() as i32 as usize + 1) * cup_round::SIZE + cup_round::ROUND_CODE) as u32;
                european_cup_add_qualified_record(club, comp, g.round_prefix() as u16 as u32, next, weight);
            }
            1 => european_cup_add_qualified_record(club, comp, 0, 0x1e, 0x5a), // through to the main draw
            _ => {}
        }
    } else if f == 7 {
        match d {
            1 => cup_record_final_result(0x86a800, club, g, final_),
            2 => cup_record_final_result(0x86b0b0, club, g, final_),
            _ => {}
        }
    }
    0
}

/// Comparer for `swe_cup_build_fate_news_text`: the paths that only write the text (the tie result 0x4b0b80 and the
/// "through" text) side by side with `compare_text_writer`; the generic competition news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_SWE_CUP_BUILD_FATE_NEWS_TEXT);
    let text_only = text != 0 && (news != 0 || ((stage as u8 as i8) < 7 && outcome as u8 == 1));
    if !text_only {
        return o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| swe_cup_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
        || format!("swe_cup_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
}

/// Comparer for `swe_cup_update_staff_records_for_status`: only the original runs (the records go to the history);
/// the plan: it returns 0.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, final_: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_SWE_CUP_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, final_);
    SCOREBOARD.record(r == 0, || format!("swe_cup_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

/// The club pool of a Swedish Cup and its size.
pub(crate) unsafe fn swe_cup_pool(this: Cup) -> (usize, i16) {
    (read_usize(this.addr() + SWE_CUP_CLUB_POOL), read_i16(this.addr() + SWE_CUP_CLUB_POOL_SIZE))
}

/// One pass of the Swedish Cup's club pool over the club table: each club `accept`ed (with the count so far) goes to
/// slot `k` of the pool.
pub(crate) unsafe fn swe_cup_pool_pass(pool: usize, k: &mut i32, accept: impl Fn(Club, i32) -> bool) {
    let mut i = 0i32;
    while i < read_i32(G_CLUB_COUNT) {
        let c = Club(eng_cc_cup_club_by_index(i as i16));
        if accept(c, *k) {
            write_usize(pool + *k as usize * 4, c.addr());
            *k += 1;
        }
        i += 1;
    }
}

/// The body of `swe_cup_collect_entrants`: the result and the number of entrants.
pub(crate) unsafe fn collect_swedish_cup_entrants(this: Cup) -> (i32, i32) {
    this.set_team_count(0x1e);
    let list = exe::crt_malloc(0xb4);
    this.set_team_table(list);
    if list == 0 {
        show_error_at(0xa8b4a0, 0x1a4);
        return (-1, 0);
    }
    covered!("cx03_21 swedish cup entrants");
    let pool = read_usize(this.addr() + SWE_CUP_CLUB_POOL);
    let mut k = 0i32;
    while k < this.team_count() as i32 {
        eng_cc_cup_write_entrant(this, k, read_usize(pool + k as usize * 4), 0);
        write_usize(pool + k as usize * 4, 0);
        k += 1;
    }
    (1, k)
}

/// Builds a Cup_Stage of the cup for `stage` with `n` clubs from `teams`: the rounds by virtual
/// `comp_vtable::CREATE_SCHEDULE` (stage, &rounds, &extra, 0), the stage object (`exe::crt_operator_new`(0xb2);
/// Cup_Stage::Cup_Stage, thiscall, ret 0x3c: the cup, n, the vector, the rounds, the competition `+4`, the round table,
/// the year, the stage, 1, the extra, `bias`, 0, 0, 0 and no seeds) stored in `cup::STAGES`[stage]; returns it (null
/// without memory) and the round table, which the caller frees.
pub(crate) unsafe fn swe_cup_new_stage(this: Cup, stage: u32, n: u32, teams: usize, bias: u32) -> (usize, usize) {
    let slot = stage as u8 as i8 as usize;
    let rounds_of_cup: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = rounds_of_cup(this.addr(), stage, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let created = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, usize) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this.addr(), n, teams, rounds as u16 as u32, League(this.addr()).competition().addr(), table, this.year() as u16 as u32, stage, 1,
            extra as u16 as u32, bias, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(this.stages() + slot * 4, created);
    (created, table)
}

/// Calls one of the Swedish Cup's own routines with no argument (thiscall, ret 0), through its detour.
pub(crate) unsafe fn swe_cup_call(this: Cup, f: usize) -> i32 {
    let f: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(f);
    f(this.addr())
}

/// The seven preliminary stages (`create_preliminary_stage` 0..6; the stage pushed as a dword whose high bytes the
/// original leaves as they were: the routine reads the low byte), then a fresh pool for the predicted positions:
/// the pool freed and cleared, built again (`build_club_pool`), `ranking` run, the pool freed and cleared.
pub(crate) unsafe fn swe_cup_stages_and_ranking(this: Cup, ranking: impl FnOnce()) {
    let stage: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(FN_SWECUP_CREATE_PRELIMINARY_STAGE);
    for g in 0..7u32 {
        stage(this.addr(), g);
    }
    let pool = this.addr() + SWE_CUP_CLUB_POOL;
    exe::crt_free(read_usize(pool));
    write_usize(pool, 0);
    swe_cup_call(this, FN_SWECUP_BUILD_CLUB_POOL);
    ranking();
    exe::crt_free(read_usize(pool));
    write_usize(pool, 0);
}

/// The predicted place of each club of the pool (`comp_stats_club::FINAL_POSITION`; 0 without an entry).
pub(crate) unsafe fn swe_cup_pool_places(this: Cup) -> Vec<u8> {
    let stats = League(this.addr()).comp_stats();
    let (pool, size) = swe_cup_pool(this);
    (0..size.max(0) as usize).map(|i| {
        let club = read_usize(pool + i * 4);
        let e = if club != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
        if e != 0 { read_u8(e + comp_stats_club::FINAL_POSITION) } else { 0 }
    }).collect()
}

/// The size of the pool (+0xb6, a signed word): 244.
pub(crate) const SWE_CUP_CLUB_POOL_SIZE: usize = 0xb6;

/// A preliminary section of the Swedish Cup with an even stage: a first round of 30 clubs.
pub(crate) const SWEDISH_CUP_EVEN_SECTION_ROUNDS: [FraSuperCupRound; 2] = [
    cql12r((0xf, 6, 0, 5), (0x1b, 6, 0, 6, 1, 0), 0xa, (1, 0x83, 0), 4, (0x1e, 0xf, 0x1e, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql12r((0x1c, 6, 0, 0), (0x1b, 7, 0, 2, 2, 0), 0x14, (1, 0x83, 0), 4, (0x10, 8, 1, 0x1e), (0, 1, 0), (0, 0xffff_ffff, 0)),
];

/// A preliminary section of the Swedish Cup with an odd stage: a first round of 28 clubs.
pub(crate) const SWEDISH_CUP_ODD_SECTION_ROUNDS: [FraSuperCupRound; 2] = [
    cql12r((0xf, 6, 0, 5), (0x1b, 6, 0, 6, 1, 0), 0xa, (1, 0x83, 0), 4, (0x1c, 0xe, 0x1c, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql12r((0x1c, 6, 0, 0), (0x1b, 7, 0, 2, 2, 0), 0x14, (1, 0x83, 0), 4, (0x10, 8, 2, 0x1c), (0, 1, 0), (0, 0xffff_ffff, 0)),
];

/// The Swedish Cup's main draw: six rounds of 64 clubs, from August to the final in May.
pub(crate) const SWEDISH_CUP_MAIN_DRAW_ROUNDS: [FraSuperCupRound; 6] = [
    cql12r((0x1d, 7, 0, 3), (0x19, 8, 0, 2, 2, 0), 0x1e, (1, 0x83, 0), 4, (0x40, 0x20, 0x40, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql12r((0x1a, 8, 0, 3), (0x1d, 2, 1, 6, 1, 0), 0x28, (1, 0x83, 0), 4, (0x20, 0x10, 0, 0), (0, 0, 0), (0, 0xffff_ffff, 0)),
    cql12r((0x1e, 2, 1, 0), (9, 3, 1, 2, 2, 0), 0x32, (1, 0x83, 3), 4, (0x10, 8, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql12r((0xa, 3, 1, 3), (0x1e, 3, 1, 2, 2, 0), 0x78, (0, 0x83, 0), 6, (8, 4, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql12r((1, 4, 1, 3), (7, 4, 1, 2, 1, 0), 0x82, (0, 0x83, 0), 6, (4, 2, 0, 0), (0, 0, 0), (0, 0xffff_ffff, 0)),
    cql12r((8, 4, 1, 3), (0x15, 4, 1, 2, 1, 4), 0x96, (0, 0, 0x83), 6, (2, 1, 0, 0), (0, 2, 7), (0, 0xffff_ffff, 0)),
];

/// SweCup::build_club_pool (thiscall, ret 0).
pub(crate) const FN_SWECUP_BUILD_CLUB_POOL: usize = 0x88da20;

/// SweCup::collect_entrants (thiscall, ret 0).
pub(crate) const FN_SWECUP_COLLECT_ENTRANTS: usize = 0x88d5a0;

/// SweCup::create_preliminary_stage (thiscall, ret 4).
pub(crate) const FN_SWECUP_CREATE_PRELIMINARY_STAGE: usize = 0x88dda0;

/// SweCup::rank_teams (thiscall, ret 0).
pub(crate) const FN_SWECUP_RANK_TEAMS: usize = 0x88e420;

/// The fixed fields the Swedish Cup's constructor leaves on a new cup, for the comparer.
pub(crate) const SWEDISH_CUP_CONSTRUCTOR_FIELDS: [(usize, u8, u32); 10] = [(cup::PRIZE_FUND, 4, 0xc3500), (cup::STAGE_COUNT, 4, 8), (cup::CURRENT_STAGE, 4, 6),
    (cup::CLUB_SIDES, 1, 1), (cup::STAGE_INDEX, 1, 0xff), (cup::SUBSTITUTES_NAMED, 1, 5), (cup::SUBSTITUTIONS_ALLOWED, 1, 3), (cup::DISCIPLINE_INDEX, 1, 0x1d),
    (cup::CURRENT_ROUND, 1, 0), (SWE_CUP_CLUB_POOL, 4, 0)];

/// How many clubs share each predicted place, from the first group of the pool on: 32, 16, 8, 4, 2 and 1 (read from the
/// last byte of the original's table backwards).
pub(crate) const SWEDISH_CUP_PLACE_GROUPS: [u8; 6] = [0x20, 0x10, 8, 4, 2, 1];

/// The Swedish Cup's pool of clubs (+0xb2): an array of club pointers, dealt into sections by `swe_cup_build_club_pool`
/// and emptied slot by slot as the entrants and the preliminary stages take them.
pub(crate) const SWE_CUP_CLUB_POOL: usize = 0xb2;

/// rule: the Swedish Cup starts its next edition on 1 July (month 6 counted from 0) once the current one is over; then
/// the cup's day (`update_cup_with_turnover_on`).
/// Original: `SweCup::update_for_date` (0x88d8a0, swe_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn swe_cup_update_for_date(this: usize, today: usize, stage: u32) -> u32 {
    update_cup_with_turnover_on(Cup(this), today, stage, 1, 6, "cx03_12 swedish cup next edition") // cx03_12: the Swedish Cup on 1 July
}

/// rule: in the Swedish Cup's seven preliminary sections (stages below 7) a club's progress codes n become 8n − 7 (byte
/// arithmetic), the section's place on the scale of the 64-club main draw [inference]; in the main draw the codes as
/// they come (`store_club_progress`).
/// Original: `SweCup::set_club_progress` (0x88e580, swe_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn swe_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let (mut current, mut best, mut worst) = (current as u8, best as u8, worst as u8);
    if (stage as u8 as i8) < 7 {
        covered!("cx03_12 swedish cup section progress");
        let scale = |code: u8| (code << 3).wrapping_sub(7);
        current = scale(current);
        best = scale(best);
        worst = scale(worst);
    }
    store_club_progress(this, club, current, best, worst);
}

pub(crate) unsafe extern "thiscall" fn compare_swe_cup_update_for_date(this: usize, today: usize, stage: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_SWE_CUP_UPDATE_FOR_DATE);
    compare_update_cup_with_turnover_on("swe_cup_update_for_date", Cup(this), today, stage, 1, 6, || o(this, today, stage))
}

pub(crate) unsafe extern "thiscall" fn compare_swe_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_SWE_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("swe_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || swe_cup_set_club_progress(this, club, stage, current, best, worst));
}
