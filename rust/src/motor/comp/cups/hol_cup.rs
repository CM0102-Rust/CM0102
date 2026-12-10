use super::*;

/// Rule: the next stage of the Dutch Cup: past the last stage, the error box; otherwise the current stage goes up by
/// one; on reaching stage 19 (after the group stages) the knockout stage is built.
///
/// At the last stage (`league::CURRENT_STAGE` ≥ `league::STAGE_COUNT` − 1, signed) the box of hol_cup.cpp at line
/// 0x24f. Otherwise the current stage + 1; at 0x13, HolCup::create_knockout_stage (0x5f4480, thiscall, ret 0, not
/// ported).
/// Original: `HolCup::advance_stage` (0x5f4190, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_advance_stage(this: usize) {
    let l = League(this);
    let stage = l.current_stage() as i32;
    if stage >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0x9cedd4, 0x24f);
    }
    let stage = stage + 1;
    l.set_current_stage(stage as usize);
    covered!("mwc_25 dutch cup next stage");
    if stage == 0x13 {
        call_on_league(0x5f4480, l);
    }
}

/// Comparer for `hol_cup_advance_stage`: side by side on the current stage when nothing is built; at the last stage or
/// on reaching stage 0x13, only the original.
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_advance_stage(this: usize) {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_HOL_CUP_ADVANCE_STAGE);
    let l = this;
    let stage = l.current_stage() as i32;
    if stage >= (l.stage_count() as i32).wrapping_sub(1) || stage + 1 == 0x13 {
        return o(this.addr());
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&[(this.addr() + league::CURRENT_STAGE, 4)], || o(this.addr()), || hol_cup_advance_stage(this.addr()));
    SCOREBOARD.record(same, || format!("hol_cup_advance_stage({:#x}) original={:x?} rust={:x?}", this.addr(), mo, mr));
}

/// The Dutch Cup entrant list (`load_group_cup_entrants`, hol_cup.cpp lines 0x44b, 0x455 and 0x45d; a count of 0
/// leaves the list null).
/// Original: `HolCup::load_extra_data` (0x5f4e90, hol_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn hol_cup_load_extra_data(this: usize, file: usize) -> u32 {
    load_group_cup_entrants(this, file, 0x9cedd4, (0x44b, 0x455, 0x45d), true)
}

/// The Dutch Cup entrant list written (`save_group_cup_entrants`, not written when the list is null).
/// Original: `HolCup::save_extra_data` (0x5f5070, hol_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn hol_cup_save_extra_data(this: usize, file: usize) -> u32 {
    save_group_cup_entrants(this, file, true)
}

pub(crate) unsafe extern "thiscall" fn compare_hol_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_HOL_CUP_LOAD_EXTRA_DATA);
    compare_group_cup_entrants_load("hol_cup_load_extra_data", this, file, || o(this, file), || hol_cup_load_extra_data(this, file))
}

pub(crate) unsafe extern "thiscall" fn compare_hol_cup_save_extra_data(this: usize, file: usize) -> u32 {
    compare_group_cup_entrants_save("hol_cup_save_extra_data", this, || original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_HOL_CUP_SAVE_EXTRA_DATA)(this, file))
}

/// Rule: the Dutch Cup groups (stages up to 18) play three matchdays in August, each group a league stage (is_league =
/// 1, label 0x3e9 + stage); the knockout (stage 19) has six single-match rounds: 40 clubs in the 1st round (late
/// September), 20 in the 2nd (October), 16 in the 3rd (January, six new) and then quarter-finals, semi-finals and the
/// final in May.
///
/// `create_schedule` with the knockout at stage 19, the label 0x3e9, `DUTCH_CUP_GROUP_ROUNDS`,
/// `DUTCH_CUP_KNOCKOUT_ROUNDS` and the boxes at lines 0xa7 and 0xc6 of hol_cup.cpp (checked by emulation of the
/// original for every stage −128..127 in an odd and an even year: the same calls and the same 16 fields per round as
/// ItaCup::create_schedule). Above stage 19: 0.
/// Original: `HolCup::create_schedule` (0x5f36e0, hol_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn hol_cup_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    create_schedule(League(this), stage, rounds, extra, league, 0x13, 0x3e9, &DUTCH_CUP_GROUP_ROUNDS, &DUTCH_CUP_KNOCKOUT_ROUNDS, 0x9cedd4, 0xa7, 0xc6,
        "sbF_1 dutch cup groups", "sbF_1 dutch cup knockout rounds")
}

/// Comparer for `hol_cup_create_schedule` (side by side: `ita_cup_compare_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_HOL_CUP_CREATE_SCHEDULE);
    ita_cup_compare_schedule("hol_cup_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| hol_cup_create_schedule(this, stage, r, e, l), 0x13)
}

/// Rule: Dutch Cup group stage g (0 to 18) is a league stage of the next four entrants still in the pool (three in the
/// last group, stage 18), which leave the pool; the group draw news follows and the current stage becomes g.
///
/// `build_cup_group_stage` with `dutch_cup_group_stage(g)`: club k is the next non-null pool entry from entry 0 on,
/// zeroed (the scan has no bound: the original reads past the pool when it holds too few clubs) (against
/// WelPrmCup::create_group_stage: the clubs come from a scan, the club count and the local tie-break depend on the
/// stage and the 4th argument of League_Stage::League_Stage is 1).
/// Original: `HolCup::create_group_stage` (0x5f4220, hol_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn hol_cup_create_group_stage(this: usize, g: u32) -> u32 {
    let this = League(this);
    let mut i = 0usize;
    build_cup_group_stage(this, g, &dutch_cup_group_stage(g), |_k| loop {
        let e = cup_pool_entry(this, i);
        i += 1;
        let c = read_usize(e);
        if c != 0 {
            write_usize(e, 0);
            return c;
        }
    }, "sbF_6 dutch cup group stage")
}

/// Comparer for `hol_cup_create_group_stage`: the plan (the next non-null pool entries), then only the original (it
/// builds a stage with its fixtures and sends the news); returns 1, the stage in slot g with the planned clubs (in any
/// order: the constructor sorts the table), the current stage g and the planned pool entries zeroed.
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_create_group_stage(this: usize, g: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_HOL_CUP_CREATE_GROUP_STAGE);
    let t = League(this);
    let n = dutch_cup_group_stage(g).clubs as usize;
    let count = read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT).max(0) as usize;
    let slots: Vec<usize> = (0..count).filter(|&i| read_usize(cup_pool_entry(t, i)) != 0).take(n).collect();
    let mut plan: Vec<usize> = slots.iter().map(|&i| read_usize(cup_pool_entry(t, i))).collect();
    let r = o(this, g);
    let f = League(read_usize(t.stages() + 4 * g as usize));
    let mut ok = r == 1 && !f.is_null() && t.current_stage() as u32 == g && f.club_count() as usize == n && slots.len() == n
        && slots.iter().all(|&i| read_usize(cup_pool_entry(t, i)) == 0);
    if ok && f.table() != 0 {
        let mut found: Vec<usize> = (0..n).map(|k| read_usize(f.table() + k * league_table_row::SIZE)).collect();
        found.sort_unstable();
        plan.sort_unstable();
        ok = found == plan;
    }
    SCOREBOARD.record(ok, || format!("hol_cup_create_group_stage({:#x}, {}) returned {}, stage {:#x}, plan {:x?}", this, g, r, f.addr(), plan));
    r
}

/// The Dutch Cup knockout draw: 20 ties of a group winner against a group runner-up, then six entrants straight in.
///
/// Two vectors of 46 clubs (`exe::crt_malloc` of 0xb8 each; out of memory, the box at line 0x2b9 or 0x2c1 and nothing
/// more; when the second fails the first is not freed, a defect of the original). The draw pool: slots 0 to 19 the
/// winners (the first row of the cup's own table, then of stages 0 to 18 by League::get_table_row(stage, 0)), slots 20
/// on the runners-up (the cup's second row, then the second row of each stage with four clubs, `league::CLUB_COUNT`
/// = 4: stage 18 has three and none). One winner drawn at random (`exe::utils_random`(20), its low byte signed) moves
/// to the end of the runners-up and its slot takes pool entry `ita_cup_fields::ENTRANT_CLUB_COUNT` − 7. Then 20 times:
/// a winner slot `utils_random`(20) and a runner-up slot `utils_random`(20) + 20, each moved on to the next filled slot
/// (16-bit, wrapping 19 → 0 and 39 → 20), the pair in the drawn order (`utils_random`(2) ≠ 0: the winner at home) into
/// the next two entries of the second vector and both slots emptied. Entries 40 to 45 the last six pool entries.
/// Then the round table of stage 19 (virtual `comp_vtable::CREATE_SCHEDULE`(19, &rounds, &extra, 0)), the Cup_Stage
/// (`exe::crt_operator_new`(0xb2) and Cup_Stage::Cup_Stage: this, 46 clubs, the vector, the rounds, the competition,
/// the round table, the year, stage 19, 1, the extra, 0x14, 0, 0, 0, no seeds) into stage slot 19, the vector, the
/// draw pool and the round table freed (in that order); no stage: the box at line 0x30e; otherwise the first round
/// drawn (Cup::draw_round(0)).
/// Original: `HolCup::create_knockout_stage` (0x5f4480, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_create_knockout_stage(this: usize) {
    let this = League(this);
    let pool = exe::crt_malloc(0xb8);
    if pool == 0 {
        return show_error_at(0x9cedd4, 0x2b9);
    }
    let teams = exe::crt_malloc(0xb8);
    if teams == 0 {
        return show_error_at(0x9cedd4, 0x2c1);
    }
    covered!("sbF_6 dutch cup knockout");
    let slot = |i: isize| pool.wrapping_add((i * 4) as usize);
    write_usize(pool, read_usize(this.table()));
    for g in 0..0x13usize {
        write_usize(slot(g as isize + 1), read_usize(exe::league_get_table_row(read_usize(this.stages() + 4 * g), 0)));
    }
    write_usize(slot(0x14), read_usize(this.table() + league_table_row::SIZE));
    let mut n = 0x15isize;
    for g in 0..0x13usize {
        let stage = read_usize(this.stages() + 4 * g);
        if League(stage).club_count() == 4 {
            write_usize(slot(n), read_usize(exe::league_get_table_row(stage, 1)));
            n += 1;
        }
    }
    let r = exe::utils_random(0x14) as u8 as i8 as isize; // sbF6: the winner that crosses to the runners-up
    write_usize(slot(n), read_usize(slot(r)));
    let count = read_i32(this.addr() + ita_cup_fields::ENTRANT_CLUB_COUNT) as isize;
    write_usize(slot(r), read_usize(cup_pool_entry(this, (count - 7) as usize)));
    let drawn = n + 1;
    let mut out = teams;
    for _ in 0..0x14 {
        let mut a = exe::utils_random(0x14) as i16;
        let mut b = (exe::utils_random(0x14) + 0x14) as i16;
        while read_usize(slot(a as isize)) == 0 {
            a = if a + 1 > 0x13 { 0 } else { a + 1 };
        }
        while read_usize(slot(b as isize)) == 0 {
            b = if b + 1 > 0x27 { 0x14 } else { b + 1 };
        }
        let (home, away) = if exe::utils_random(2) != 0 { (a, b) } else { (b, a) };
        write_usize(out, read_usize(slot(home as isize)));
        write_usize(out + 4, read_usize(slot(away as isize)));
        write_usize(slot(away as isize), 0);
        write_usize(slot(home as isize), 0);
        out += 8;
    }
    let count = read_i32(this.addr() + ita_cup_fields::ENTRANT_CLUB_COUNT);
    for (k, i) in (count - 6..count).enumerate() {
        write_usize(teams + 4 * (drawn as usize + k), read_usize(cup_pool_entry(this, i as usize))); // sbF6: the six entrants straight in
    }
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this.addr(), 0x13, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let s = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this.addr(), 0x2e, teams, rounds as u16 as u32, this.competition().addr(), table, this.year() as u16 as u32, 0x13, 1, extra as u16 as u32, 0x14, 0, 0, 0, core::ptr::null())
    } else {
        0
    };
    write_usize(this.stages() + 4 * 0x13, s);
    exe::crt_free(teams);
    exe::crt_free(pool);
    exe::crt_free(table);
    let s = read_usize(this.stages() + 4 * 0x13);
    if s == 0 {
        return show_error_at(0x9cedd4, 0x30e);
    }
    exe::cup_draw_round(s, 0);
}

/// Comparer for `hol_cup_create_knockout_stage`: the plan (the 20 winners, the 19 runners-up and the last seven pool
/// entries), then only the original (it draws with the game's random numbers, builds the stage and draws its first
/// round); the stage in slot 19 with 46 clubs, the planned ones (as a set).
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_create_knockout_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_HOL_CUP_CREATE_KNOCKOUT_STAGE);
    let t = League(this);
    let row = |stage: usize, r: i32| read_usize(exe::league_get_table_row(stage, r));
    let mut plan = vec![read_usize(t.table()), read_usize(t.table() + league_table_row::SIZE)];
    for g in 0..0x13usize {
        let stage = read_usize(t.stages() + 4 * g);
        plan.push(row(stage, 0));
        if League(stage).club_count() == 4 {
            plan.push(row(stage, 1));
        }
    }
    let count = read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT);
    plan.extend((count - 7..count).map(|i| read_usize(cup_pool_entry(t, i as usize))));
    o(this);
    let s = Cup(read_usize(t.stages() + 4 * 0x13));
    let mut ok = !s.is_null() && s.team_count() == 0x2e && s.team_table() != 0;
    if ok {
        let mut teams: Vec<usize> = (0..0x2e).map(|k| read_usize(s.team_table() + k * 6)).collect();
        teams.sort_unstable();
        plan.sort_unstable();
        ok = teams == plan;
    }
    SCOREBOARD.record(ok, || format!("hol_cup_create_knockout_stage({:#x}) stage {:#x} plan {:x?}", this, s.addr(), plan));
}

/// Rule: the Dutch Cup is a cup played as a league with the cup's own group, 19 group stages and the knockout (20
/// stage slots), with 7 substitutes on the bench and 3 substitutions under the Dutch discipline rules; with nothing
/// saved, the statistics and the rules are made and the cup stays empty (no clubs, no table) until its first full day.
///
/// Over League::League (`exe::new_league`, thiscall, ret 0): `league::COMPETITION` = the record, the vtable, the year,
/// the entrant list (`ita_cup_fields::ENTRANT_CLUBS`) = 0, 3 substitutions allowed, 7 substitutes named,
/// `discipline_rule::HOLLAND`, importance 0xc. If the saved state loads (`exe::league_load_from_temp_file`(this, 1) ≠ 0)
/// it returns this. Otherwise: `league::LEAGUE_FLAGS` = 0x28, `league::STAGE_INDEX` = `stage_index::MAIN`,
/// `league::CURRENT_STAGE` = −1, 20 stages and their array (`exe::crt_malloc` of 0x50, unchecked); the statistics
/// (`ita_cups_create_comp_stats`; without them the box at line 0x54); the rules (HolCup::set_up_rules 0x5f3e70,
/// thiscall, ret 0; 0: the box at line 0x5b); then `league::ACTIVE` = 0, `league::CLUB_COUNT` = 0 and `league::TABLE` =
/// 0. Returns this.
/// Original: `HolCup::HolCup` (0x5f3450, hol_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_hol_cup(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), DUTCH_CUP_VTABLE);
    this.set_year(year as u16 as i16);
    write_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS, 0);
    this.set_substitutions_allowed(3);
    this.set_substitutes_named(7);
    this.set_discipline_rule(discipline_rule::HOLLAND);
    this.set_importance(0xc);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this.addr();
    }
    covered!("sbF_8 dutch cup new");
    this.set_league_flags(0x28);
    this.set_stage_index(stage_index::MAIN);
    write_i32(this.addr() + league::CURRENT_STAGE, -1);
    this.set_stage_count(0x14); // sbF8: the own group, 19 group stages and the knockout share 20 slots
    this.set_stages(exe::crt_malloc(0x50));
    if !ita_cups_create_comp_stats(this) {
        show_error_at(0x9cedd4, 0x54);
        return this.addr();
    }
    let rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(FN_HOLCUP_SET_UP_RULES); // HolCup::set_up_rules
    if rules(this.addr()) == 0 {
        show_error_at(0x9cedd4, 0x5b);
        return this.addr();
    }
    this.set_active(0);
    this.set_club_count(0);
    this.set_table(0);
    this.addr()
}

/// Only the original (it allocates and reads the save file), checking the plan (`ita_cups_check_constructor_plan`:
/// this, the vtable, the record, the year and, on a new cup, the fixed fields and the statistics; also no clubs and no
/// table yet).
pub(crate) unsafe extern "thiscall" fn compare_construct_hol_cup(this: usize, year: u32, record: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_HOL_CUP)(this, year, record);
    let fields = [(league::STAGE_COUNT, 4u8, 0x14), (league::STAGE_INDEX, 1, 0xff), (league::SUBSTITUTES_NAMED, 1, 7), (league::SUBSTITUTIONS_ALLOWED, 1, 3),
        (league::DISCIPLINE_RULE, 1, discipline_rule::HOLLAND as u32), (league::IMPORTANCE, 1, 0xc), (league::LEAGUE_FLAGS, 2, 0x28), (league::CLUB_COUNT, 2, 0), (league::TABLE, 4, 0)];
    let error = ita_cups_check_constructor_plan(this, r, year, record, DUTCH_CUP_VTABLE, &fields, false);
    SCOREBOARD.record(error.is_none(), || format!("construct_hol_cup({:#x}, {}, {:#x}): {}", this, year as u16, record, error.clone().unwrap_or_default()));
    r
}

/// Rule: at the season turn the Dutch Cup is emptied: last edition's table, round dates and entrants are freed, the
/// statistics archived, the stages destroyed, the year goes up by one and the rules are made again; the clubs come on
/// the cup's first full day (`hol_cup_update_for_date`).
///
/// `league::SEASON_CLOSED` = 0; the table freed (`exe::league_free_table`(this, 0)); the round dates freed and zeroed;
/// the season archived in the statistics (`exe::comp_stats_archive_season_and_reset`(stats, 1), when there); the
/// entrant list freed (when there) and zeroed with its count; with a current stage ≥ 0, stages 0 to the current one
/// destroyed (their virtual 0 with 1; the slots are not zeroed); the year up by one; `league::CURRENT_STAGE` = −1; the
/// rules (virtual `comp_vtable::SET_UP_RULES`); 0: the box at line 0x204 (the original then returns the message box's
/// eax; the copy returns 0: the callers ignore it); otherwise `league::ACTIVE` = 0 and the rules' return.
/// Original: `HolCup::start_new_season` (0x5f3f10, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    exe::league_free_table(this, 0);
    if this.round_dates() != 0 {
        exe::crt_free(this.round_dates());
        this.set_round_dates(0);
    }
    if this.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(this.comp_stats(), 1);
    }
    let list = read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS);
    if list != 0 {
        exe::crt_free(list);
    }
    write_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS, 0);
    write_u32(this.addr() + ita_cup_fields::ENTRANT_CLUB_COUNT, 0);
    let mut i = 0i32;
    while i <= this.current_stage() as i32 {
        let f = read_usize(this.stages() + i as usize * 4);
        if f != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(f)));
            destroy(f, 1);
        }
        i += 1;
    }
    covered!("sbF_8 dutch cup turnover");
    this.set_year(this.year().wrapping_add(1)); // sbF8: the next Dutch Cup
    write_i32(this.addr() + league::CURRENT_STAGE, -1);
    let rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_UP_RULES));
    let r = rules(this.addr());
    if r == 0 {
        show_error_at(0x9cedd4, 0x204);
        return 0;
    }
    this.set_active(0);
    r
}

/// Comparer for `hol_cup_start_new_season`: only the original (it frees and destroys the old edition); the year up by
/// one (`compare_state_league_new_season`).
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_CUP_START_NEW_SEASON);
    compare_state_league_new_season("hol_cup_start_new_season", League(this), || o(this))
}

/// The Dutch Cup rules: `set_cup_league_rules` with `DUTCH_CUP_GROUP_RULES` and one meeting (checked instruction by
/// instruction against NirLgeCup::set_up_rules: only the tie-break order and the prize change), then the round table.
/// Returns 1.
/// Original: `HolCup::set_up_rules` (0x5f3e70, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_set_up_rules(this: usize) -> u32 {
    covered!("cx02_21 dutch cup rules");
    set_cup_league_rules(League(this), &DUTCH_CUP_GROUP_RULES, 1)
}

/// The Dutch Cup predicted positions: `italian_cup_predicted_positions` with the knockout at stage 19, bands of 20 and
/// the boxes at lines 0x4be and 0x4c6 of hol_cup.cpp (checked instruction by instruction against
/// ItaCup::set_predicted_positions: only the file, the lines, the stage and the band change).
/// Original: `HolCup::set_predicted_positions` (0x5f5120, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_set_predicted_positions(this: usize) {
    italian_cup_predicted_positions(this, 0x9cedd4, (0x4be, 0x4c6), 0x13, 0x14, "cx02_21 dutch cup predicted")
}

/// The Dutch Cup staff records: `italian_cup_staff_records` with the knockout at stage 19 and the group qualification
/// round 0x14 (checked instruction by instruction against ItaCup::update_staff_records_for_status). Returns 0.
/// Original: `HolCup::update_staff_records_for_status` (0x5f4d40, hol_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn hol_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, final_: u32) -> u32 {
    italian_cup_staff_records(this, club, outcome, stage, game, final_, 0x13, 0x14, "cx02_21 dutch cup group qualified")
}

pub(crate) unsafe extern "thiscall" fn compare_hol_cup_set_up_rules(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_CUP_SET_UP_RULES)(this);
    check_cup_league_rules("hol_cup_set_up_rules", League(this), &DUTCH_CUP_GROUP_RULES, r);
    r
}

pub(crate) unsafe extern "thiscall" fn compare_hol_cup_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_HOL_CUP_SET_PREDICTED_POSITIONS);
    compare_italian_cup_predicted("hol_cup_set_predicted_positions", this, hol_cup_set_predicted_positions, || o(this));
}

pub(crate) unsafe extern "thiscall" fn compare_hol_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, final_: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_HOL_CUP_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, final_);
    SCOREBOARD.record(r == 0, || format!("hol_cup_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

/// The Dutch Cup's own group (the cup is the league of its first group): four clubs, the first four entrants of the
/// pool (`welsh_cup_group_table` with stride 1; out of memory the box at line 0x196 of hol_cup.cpp and 0), each taken
/// out of the pool, then the group draw news (checked instruction by instruction against WelPrmCup::create_group_table:
/// only the file, the line and the stride change). Returns 1.
/// Original: `HolCup::create_group_table` (0x5f3d70, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_create_group_table(this: usize) -> u32 {
    welsh_cup_group_table(League(this), 4, 1, 0x9cedd4, 0x196, 0, "cx02_24 dutch cup first group")
}

/// The Dutch Cup's season honours are those of its knockout stage (stage slot 19): the call goes on to that stage's
/// own `record_season_honours` (virtual `comp_vtable::RECORD_SEASON_HONOURS`, a tail jump), whose eax it returns.
/// Original: `HolCup::record_season_honours` (0x5f3f00, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_record_season_honours(this: usize) -> u32 {
    covered!("cx02_24 dutch cup honours");
    let knockout = read_usize(League(this).stages() + 4 * 0x13); // the knockout stage slot
    let f: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(knockout) + comp_vtable::RECORD_SEASON_HONOURS));
    f(knockout)
}

/// Comparer for `hol_cup_create_group_table` (the plan, original only).
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_create_group_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_CUP_CREATE_GROUP_TABLE);
    compare_welsh_cup_group_table("hol_cup_create_group_table", League(this), 4, 1, || o(this))
}

/// Comparer for `hol_cup_record_season_honours` (original only: the honours write the histories).
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_record_season_honours(this: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_CUP_RECORD_SEASON_HONOURS)(this)
}

/// The Dutch Cup group stages: four clubs (three in stage 18, with the local tie-break 1), the local tie-break 2, 1 as
/// the 4th argument, the boxes at lines 0x280 and 0x299 of hol_cup.cpp.
pub(crate) fn dutch_cup_group_stage(g: u32) -> CupGroupStage {
    let last = g == 0x12; // sbF6: the last group has three clubs
    CupGroupStage { clubs: if last { 3 } else { 4 }, tiebreak: if last { 1 } else { 2 }, arg4: 1, arg18: 0, file: 0x9cedd4, rows: (0x280, 0x299) }
}

/// The Dutch Cup groups: three matchdays in August (4, 11 and 18; weekday 2, code 2).
pub(crate) const DUTCH_CUP_GROUP_ROUNDS: [ItaCupGroupRound; 3] = [(4, 7, 2, 2), (0xb, 7, 2, 2), (0x12, 7, 2, 2)]; // sbF1: the Dutch Cup group matchdays

/// The Dutch Cup knockout: six single-match rounds from September to May of the next year: the 1st round drawn on
/// 26 August and played on 25 September (40 clubs, 20 ties, tie rules 0x283), the 2nd drawn 30 September and played 31
/// October (20 clubs), the 3rd drawn 5 November and played 29 January (16 clubs, 6 new from entry 40), the
/// quarter-finals drawn 30 January and played 12 February, the semi-finals drawn 13 February and played 12 April and
/// the final drawn 13 April and played 21 May at a neutral ground [inference: venue 4]; tie rules 0x83 after the 1st
/// round; category 4 up to the 3rd round and 6 after; no prize per round (−1).
pub(crate) const DUTCH_CUP_KNOCKOUT_ROUNDS: [EngCcCupCupRound; 6] = [
    cql10r((0x1a, 7, 0, 3), (0x19, 8, 0, 5, 2, 0), 0xa, (0, 0x283, 0), 4, (0x28, 0x14, 0x28, 0), (0, 1, 0), (0, 0xffff_ffff, 0)), // sbF1: the Dutch Cup 1st round
    cql10r((0x1e, 8, 0, 3), (0x1f, 9, 0, 6, 2, 0), 0x14, (0, 0x83, 0), 4, (0x14, 0xa, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql10r((5, 10, 0, 4), (0x1d, 0, 1, 5, 1, 0), 0x1e, (0, 0x83, 0), 4, (0x10, 8, 6, 0x28), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql10r((0x1e, 0, 1, 6), (0xc, 1, 1, 5, 2, 0), 0x78, (0, 0x83, 0), 6, (8, 4, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql10r((0xd, 1, 1, 6), (0xc, 3, 1, 2, 2, 0), 0x82, (0, 0x83, 0), 6, (4, 2, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql10r((0xd, 3, 1, 3), (0x15, 4, 1, 6, 1, 4), 0x96, (0, 0x83, 0), 6, (2, 1, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
];

/// The Dutch Cup vtable.
pub(crate) const DUTCH_CUP_VTABLE: usize = 0x96b7b8;

/// The Dutch Cup groups: as the Greek Cup's (3 points for a win, 1 for a draw, category 4, the tie-breaks 4, 1, 2, two
/// places through per group), with an 800,000 prize fund.
pub(crate) const DUTCH_CUP_GROUP_RULES: GroupStageRules = GroupStageRules { win: 3, draw: 1, category: 4, tiebreak: [4, 1, 2, 0], slots: 2, prize: Some(0xc3500), bits: None };

/// Destroys the Dutch Cup (`drop_group_cup` with its entrant list).
/// Original: `HolCup::~HolCup` (0x5f3600, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_hol_cup(this: usize) {
    drop_group_cup(this, 0x96b7b8, true);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_hol_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_HOL_CUP)(this)
}

/// The scalar deleting destructor of the Dutch Cup: `HolCup::~HolCup` (0x5f3600),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Original: `HolCup::scalar_deleting_destructor` (0x5f35e0, hol_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_hol_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x5f3600)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_hol_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_HOL_CUP)(this, flags)
}

/// Rule: the Dutch Cup takes 86 clubs: the Eerste Divisie clubs and the Eredivisie clubs with no European cup, 50 Dutch
/// amateur clubs (the best ones, shuffled) placed in the gaps left among the professionals sorted by the longitude of
/// their city, the whole list shuffled in pots of eight, then the Eredivisie clubs in the Intertoto, the UEFA Cup and
/// the Champions League (in that order, at the end: they enter later), and any place still empty taken by another
/// Dutch amateur club.
///
/// `ita_cup_fields::ENTRANT_CLUB_COUNT` = 86; the list (`exe::crt_calloc`(4, 86) into `ita_cup_fields::ENTRANT_CLUBS`;
/// out of memory, the box at line 0x32c and 0). In club order (16-bit index): the Dutch amateurs into a local pool of
/// up to 300; the Dutch clubs of the Toto division (`KEY_CLUB_COMP_DUTCH_TOTO_DIVISION`); the KPN division clubs
/// (`KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION`) with no continental competition (`club::CONTINENTAL_COMP_ID` = −1),
/// each appended while the list has room. Then the first 50 entries are appended again (no bound check), the list
/// sorted by longitude (`exe::crt_qsort`(list, n, 4, `database_compare_clubs_by_longitude` 0x53fe50)), every later
/// copy of an entry zeroed (16-bit indices); the amateur pool sorted with its best 50 shuffled
/// (`exe::comp_util_sort_and_shuffle_top_clubs`(pool, count, 50)) and its first 50 put, one each, into the first empty
/// entries of the n; the list shuffled in nine pots of eight (`exe::comp_util_shuffle_pointer_array`) and the rest
/// (n − 72 from entry 72); the KPN clubs in the Intertoto, the UEFA Cup and the Champions League appended, one pass
/// each. With fewer than 86, every empty entry takes the first Dutch amateur club not yet in the list (if any).
/// Returns 1.
/// Original: `HolCup::select_entrants` (0x5f4820, hol_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_cup_select_entrants(this: usize) -> u32 {
    write_u32(this + ita_cup_fields::ENTRANT_CLUB_COUNT, 0x56);
    let list = exe::crt_calloc(4, 0x56);
    write_usize(this + ita_cup_fields::ENTRANT_CLUBS, list);
    if list == 0 {
        show_error_at(0x9cedd4, 0x32c);
        return 0;
    }
    covered!("sbF_7 dutch cup entrants");
    let entry = |i: i32| list.wrapping_add(4 * i as usize);
    // simplification: the original's pool is the uninitialised stack; with fewer than 50 Dutch amateur clubs it would
    // place leftovers where the copy places nulls (the database has more)
    let mut amateurs = [0usize; 300];
    let mut amateur_count = 0i16;
    let mut k = 0i16;
    while (k as i32) < read_i32(G_CLUB_COUNT) {
        let c = club_at(k as isize).addr();
        if is_dutch_amateur(c) && amateur_count < 0x12c {
            amateurs[amateur_count as usize] = c;
            amateur_count += 1;
        }
        k = k.wrapping_add(1);
    }
    let mut n = 0i32;
    append_dutch_cup_entrants(this, &mut n, |c| plays_in(c, KEY_CLUB_COMP_DUTCH_TOTO_DIVISION) && read_usize(c + club::NATION) == holland());
    append_dutch_cup_entrants(this, &mut n, |c| plays_in(c, KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) && Club(c).continental_comp_id() == u32::MAX);
    for k in 0..0x32 {
        write_usize(entry(n), read_usize(entry(k))); // sbF7: the first 50 again, to be zeroed as copies
        n += 1;
    }
    exe::crt_qsort(list, n as u32, 4, 0x53fe50usize);
    let mut i = 1i16;
    while ((i - 1) as i32) < n {
        let mut j = i;
        while (j as i32) < n {
            if read_usize(entry((i - 1) as i32)) == read_usize(entry(j as i32)) {
                write_usize(entry(j as i32), 0);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    exe::comp_util_sort_and_shuffle_top_clubs(amateurs.as_mut_ptr() as usize, amateur_count as u32, 0x32);
    for &a in &amateurs[..0x32] {
        let mut e = 0i16;
        while (e as i32) < n {
            if read_usize(entry(e as i32)) == 0 {
                write_usize(entry(e as i32), a);
                break;
            }
            e = e.wrapping_add(1);
        }
    }
    for pot in 0..9usize {
        exe::comp_util_shuffle_pointer_array(list + 0x20 * pot, 8); // sbF7: the pots of eight
    }
    exe::comp_util_shuffle_pointer_array(list + 0x120, (n - 0x48) as u32);
    for key in [KEY_CLUB_COMP_INTER_TOTO_CUP, KEY_CLUB_COMP_UEFA_CUP, KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE] {
        append_dutch_cup_entrants(this, &mut n, |c| plays_in(c, KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) && Club(c).continental_comp_id() == read_u32(key));
    }
    let places = read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT);
    if n < places {
        let mut e = 0i16;
        while (e as i32) < read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT) {
            if read_usize(entry(e as i32)) == 0 {
                let places = read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT);
                for k in 0..read_i32(G_CLUB_COUNT).max(0) {
                    let c = club_at(k as isize).addr();
                    if is_dutch_amateur(c) && !(0..places).any(|x| read_usize(entry(x)) == c) {
                        write_usize(entry(e as i32), c);
                        break;
                    }
                }
            }
            e = e.wrapping_add(1);
        }
    }
    1
}

/// Comparer for `hol_cup_select_entrants`: the plan (the professionals, each once, and the European clubs in order),
/// then only the original (it allocates the list and shuffles with the game's random numbers); returns 1, 86 places,
/// every planned professional in the list and the European clubs in the list in the planned order.
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_select_entrants(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_CUP_SELECT_ENTRANTS);
    let clubs: Vec<usize> = (0..read_i32(G_CLUB_COUNT).max(0) as isize).map(|k| club_at(k).addr()).collect();
    let pros: Vec<usize> = clubs.iter().copied().filter(|&c| (plays_in(c, KEY_CLUB_COMP_DUTCH_TOTO_DIVISION) && read_usize(c + club::NATION) == holland())
        || (plays_in(c, KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) && Club(c).continental_comp_id() == u32::MAX)).collect();
    let europe: Vec<usize> = [KEY_CLUB_COMP_INTER_TOTO_CUP, KEY_CLUB_COMP_UEFA_CUP, KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE].iter()
        .flat_map(|&key| clubs.iter().copied().filter(move |&c| plays_in(c, KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) && Club(c).continental_comp_id() == read_u32(key)))
        .collect();
    let r = o(this);
    let list = read_usize(this + ita_cup_fields::ENTRANT_CLUBS);
    let got: Vec<usize> = if list != 0 { (0..0x56).map(|k| read_usize(list + 4 * k)).collect() } else { Vec::new() };
    let at: Vec<Option<usize>> = europe.iter().map(|c| got.iter().position(|x| x == c)).collect();
    let ok = r == 1 && read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT) == 0x56 && pros.len() + europe.len() <= 0x56
        && pros.iter().all(|c| got.contains(c)) && at.iter().all(|p| p.is_some()) && at.windows(2).all(|w| w[0] < w[1]);
    SCOREBOARD.record(ok, || format!("hol_cup_select_entrants({:#x}) returned {}; professionals {}, european {:?}", this, r, pros.len(), at));
    r
}

/// Rule: the Dutch Cup is set up on its first full day of the season (the game's current season equal to the cup's
/// year): the 86 entrants, the predicted positions, the cup's own group with its fixtures and order, and the 19 group
/// stages; then, every day, the league day.
///
/// Once (`league::ACTIVE` = 0), when the year at +0x439 of [`G_UEFA_SEEDING`] (a word, zero-extended) equals the cup's
/// year (sign-extended) and `full` ≠ 0: HolCup::select_entrants (0x5f4820, thiscall, ret 0, unchecked), the predicted
/// positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`), the cup's own group (HolCup::create_group_table
/// 0x5f3d70; 0: the box at line 0x224 and 0), the fixtures (`exe::league_create_fixtures`; 0: line 0x22a), the order
/// (`exe::league_sort_table`(this, 0); 0: line 0x231), the stages of groups 0 to 18 (HolCup::create_group_stage
/// 0x5f4220, push g -> thiscall, ret 4) and `league::ACTIVE` = 1. Then the league day (`exe::league_update_for_date`
/// (this, today, full), thiscall, ret 8), whose byte it returns (the original returns only al = 0 after a box; the
/// callers read the byte).
/// Original: `HolCup::update_for_date` (0x5f4020, hol_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn hol_cup_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let t = League(this);
    if t.active() == 0 && read_u16(read_usize(G_UEFA_SEEDING) + uefa_seeding::SEASON_YEAR) as i32 == t.year() as i32 && full != 0 { // sbF7: the Dutch Cup season
        covered!("sbF_7 dutch cup set up");
        let call = |f: usize| {
            let f: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(f);
            f(this)
        };
        call(0x5f4820); // HolCup::select_entrants
        call(read_usize(read_usize(this) + comp_vtable::SET_PREDICTED_POSITIONS));
        if call(0x5f3d70) == 0 {
            // HolCup::create_group_table
            show_error_at(0x9cedd4, 0x224);
            return 0;
        }
        if exe::league_create_fixtures(t) == 0 {
            show_error_at(0x9cedd4, 0x22a);
            return 0;
        }
        if exe::league_sort_table(t, 0usize) == 0 {
            show_error_at(0x9cedd4, 0x231);
            return 0;
        }
        let group: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(FN_HOLCUP_CREATE_GROUP_STAGE); // HolCup::create_group_stage
        for g in 0..0x13 {
            group(this, g);
        }
        t.set_active(1);
    }
    exe::league_update_for_date(t, today, full) as u32
}

/// Comparer for `hol_cup_update_for_date`: only the original (it sets the cup up and plays the day); on the set-up day
/// (the copy's condition) `league::ACTIVE` = 1, the entrant list and the 19 group stages made and the current stage 18;
/// otherwise `league::ACTIVE` unchanged.
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_HOL_CUP_UPDATE_FOR_DATE);
    let t = League(this);
    let before = t.active();
    let set_up = before == 0 && read_u16(read_usize(G_UEFA_SEEDING) + uefa_seeding::SEASON_YEAR) as i32 == t.year() as i32 && full != 0;
    let r = o(this, today, full);
    let ok = if set_up {
        t.active() == 1 && read_usize(this + ita_cup_fields::ENTRANT_CLUBS) != 0 && (0..0x13usize).all(|g| read_usize(t.stages() + 4 * g) != 0) && t.current_stage() == 0x12
    } else {
        t.active() == before
    };
    SCOREBOARD.record(ok, || format!("hol_cup_update_for_date({:#x}, full {}) set up {} active {} -> {}", this, full, set_up, before, t.active()));
    r
}

/// The Dutch Cup progress codes (`set_group_cup_club_progress` with `DUTCH_CUP_PROGRESS`).
/// Original: `HolCup::set_club_progress` (0x5f5390, hol_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn hol_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    set_group_cup_club_progress(this, club, stage, current, best, worst, &DUTCH_CUP_PROGRESS)
}

/// The Dutch Cup fate news: `group_cup_fate_news_text` with the knockout at stage 19 and "through to second round"
/// (0x9a7e24).
/// Original: `HolCup::build_fate_news_text` (0x5f3c50, hol_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn hol_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    group_cup_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 0x13, 0x9a7e24)
}

pub(crate) unsafe extern "thiscall" fn compare_hol_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_HOL_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("hol_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || hol_cup_set_club_progress(this, club, stage, current, best, worst));
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_hol_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    compare_group_cup_fate_news_text("hol_cup_build_fate_news_text", original_fn::<FateNewsText>(IDX_HOL_CUP_BUILD_FATE_NEWS_TEXT), hol_cup_build_fate_news_text,
        this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text, 0x13)
}

/// The Dutch nation record (`G_NATION_TABLE` + [`KEY_NATION_HOLLAND`] × `nation::SIZE`), compared by address with a
/// club's `club::NATION`.
pub(crate) unsafe fn holland() -> usize {
    read_usize(G_NATION_TABLE) + read_usize(KEY_NATION_HOLLAND).wrapping_mul(nation::SIZE)
}

/// True when club `c` plays in the division whose id is in `key` (`club::DIVISION` set and its first dword equal).
pub(crate) unsafe fn plays_in(c: usize, key: usize) -> bool {
    comp_id_at(c, club::DIVISION) == Some(read_usize(key))
}

/// A Dutch amateur club: in the amateur division (`KEY_CLUB_COMP_A_LOWER_DIVISION`) and of the Dutch nation.
pub(crate) unsafe fn is_dutch_amateur(c: usize) -> bool {
    let c = Club(c);
    plays_in(c.addr(), KEY_CLUB_COMP_A_LOWER_DIVISION) && c.nation().addr() == holland()
}

/// One pass over the club table (16-bit index against `G_CLUB_COUNT`): every club `keep` accepts is appended to the
/// entrant list while it holds fewer than `ita_cup_fields::ENTRANT_CLUB_COUNT`.
pub(crate) unsafe fn append_dutch_cup_entrants(this: usize, n: &mut i32, keep: impl Fn(usize) -> bool) {
    let mut k = 0i16;
    while (k as i32) < read_i32(G_CLUB_COUNT) {
        let c = club_at(k as isize).addr();
        if keep(c) && *n < read_i32(this + ita_cup_fields::ENTRANT_CLUB_COUNT) {
            write_usize(read_usize(this + ita_cup_fields::ENTRANT_CLUBS) + 4 * *n as usize, c);
            *n += 1;
        }
        k = k.wrapping_add(1);
    }
}

/// The Dutch Cup: nineteen groups (stages 0 to 18); the group places 1 and 2 become 17 (the best, 1; the worst 27 and
/// 47), 3 and 4 become 47 and 77.
pub(crate) const DUTCH_CUP_PROGRESS: GroupCupProgress = GroupCupProgress { knockout: 0x13, current: &[17, 17, 47, 77], best: &[1, 1, 47, 77], worst: &[27, 47, 47, 77] };
