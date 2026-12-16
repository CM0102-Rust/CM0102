use super::*;

/// Rule: the Argentine Premier Division at career creation: discipline rule 3 and, with no saved state, importance 15,
/// two stages (the Apertura and the Clausura), the rules (ArgPrm::set_up_rules 0x405670; 0: the box at line 0x4e), the
/// table (ArgPrm::create_table 0x405540; line 0x55), the fixtures (`exe::league_create_fixtures`; line 0x5b), the
/// statistics (line 0x62), the two half-season stages (ArgPrm::create_stages 0x405950, unchecked), the order
/// (`exe::league_sort_table`(this, 0); line 0x6c), the relegation averages (ArgPrm::init_relegation_averages 0x405ef0)
/// and the predicted positions (`exe::league_set_predicted_positions`). Every box returns this; returns this.
/// Original: `ArgPrm::ArgPrm` (0x404250, arg_prm.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_arg_prm(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    if argentine_league_start(this, year, record, 0x967324, 2) {
        return this.addr();
    }
    covered!("mwf_23 argentine premier new");
    if argentine_league_call(this, 0x405670) == 0 {
        show_error_at(ARG_PRM_FILE, 0x4e);
        return this.addr();
    }
    if argentine_league_call(this, 0x405540) == 0 {
        show_error_at(ARG_PRM_FILE, 0x55);
        return this.addr();
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(ARG_PRM_FILE, 0x5b);
        return this.addr();
    }
    if !argentine_league_stats(this) {
        show_error_at(ARG_PRM_FILE, 0x62);
        return this.addr();
    }
    argentine_league_call(this, 0x405950);
    if exe::league_sort_table(this, 0usize) == 0 {
        show_error_at(ARG_PRM_FILE, 0x6c);
        return this.addr();
    }
    argentine_league_call(this, 0x405ef0);
    exe::league_set_predicted_positions(this);
    this.addr()
}

/// Comparer for `construct_arg_prm`.
pub(crate) unsafe extern "thiscall" fn compare_construct_arg_prm(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ARG_PRM);
    compare_argentine_league_ctor("construct_arg_prm", League(this), year, record, 0x967324, 2, || o(this, year, record))
}

/// The fixed part of the Argentine league constructors (thiscall(this, year, record), ret 8): League::League
/// (`exe::new_league`, thiscall, ret 0), the record (+4), the vtable, the year (`league::YEAR`, word) and discipline rule
/// 3 (`discipline_rule::ARGENTINA`); the saved state (`exe::league_load_from_temp_file`(this, 1), thiscall, ret 4).
/// Returns true when it loaded. Otherwise importance 0xf, the main stage, current stage −1 and `stages` stages with their
/// array (`exe::crt_malloc` of 4 × stages, cdecl, unchecked).
pub(crate) unsafe fn argentine_league_start(this: League, year: u32, record: usize, vtable: usize, stages: u32) -> bool {
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), vtable);
    write_u16(this.addr() + league::YEAR, year as u16);
    this.set_discipline_rule(discipline_rule::ARGENTINA);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return true;
    }
    this.set_importance(0xf);
    this.set_stage_index(stage_index::MAIN);
    write_i32(this.addr() + league::CURRENT_STAGE, -1);
    write_u32(this.addr() + league::STAGE_COUNT, stages);
    this.set_stages(exe::crt_malloc(stages * 4));
    false
}

/// The statistics of a new league (operator new `exe::crt_operator_new` of 0x5ce, cdecl; Comp_Stats::Comp_Stats
/// `exe::new_comp_stats`, push league -> thiscall, ret 4; 0 when out of memory) into `league::COMP_STATS`; false
/// without them.
pub(crate) unsafe fn argentine_league_stats(this: League) -> bool {
    let n = exe::crt_operator_new(0x5ce);
    let s = if n != 0 { exe::new_comp_stats(n, this) } else { 0 };
    this.set_comp_stats(s);
    s != 0
}

/// Calls a routine of the league (thiscall, ret 0) and returns its eax.
pub(crate) unsafe fn argentine_league_call(this: League, f: usize) -> u32 {
    let f: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(f);
    f(this.addr())
}

/// The comparer of the Argentine league constructors: only the original runs (it allocates and reads the save file);
/// checks the return, the vtable, the year, the record, the discipline rule and, for a new league with statistics, the
/// stage count, the stage array and the importance.
pub(crate) unsafe fn compare_argentine_league_ctor(name: &str, this: League, year: u32, record: usize, vtable: usize, stages: u32, original: impl FnOnce() -> usize) -> usize {
    let loaded = league_will_load_saved_state(record);
    let r = original();
    let mut ok = r == this.addr() && read_usize(this.addr()) == vtable && built_year_ok(this.year() as u16, year as u16) && this.competition().addr() == record
        && this.discipline_rule() == discipline_rule::ARGENTINA;
    if !loaded && this.comp_stats() != 0 {
        ok = ok && this.stage_count() == stages as usize && this.stages() != 0 && this.importance() == 0xf;
    }
    SCOREBOARD.record(ok, || format!("{}({:#x}) [year {}, record {:#x}, loaded {}]: returned {:#x}, vtable {:#x}, discipline {}, stages {}, importance {}", name, this.addr(), year as u16,
        record, loaded, r, read_usize(this.addr()), this.discipline_rule(), this.stage_count(), this.importance()));
    r
}

/// The source files of the Argentine leagues' error boxes.
pub(crate) const ARG_PRM_FILE: usize = 0x9873e8;

/// Destroys the Argentine Premier Division (`drop_argentine_league` with the vtable 0x967324).
/// Original: `ArgPrm::~ArgPrm` (0x4044b0, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_arg_prm(this: usize) {
    covered!("cx08_1 argentine premier destroyed");
    drop_argentine_league(League(this), 0x967324);
}

/// The scalar deleting destructor of the Argentine Premier Division: `ArgPrm::~ArgPrm` and, with bit 0 of `flags`, the
/// object (`delete_through`).
/// Original: `ArgPrm::scalar_deleting_destructor` (0x404490, arg_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_arg_prm(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x4044b0)
}

/// Comparers of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_arg_prm(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ARG_PRM)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_arg_prm(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ARG_PRM)(this, flags)
}

/// The body of the Argentine leagues' destructors (thiscall, ret 0; the SEH frame only covers the base on the exception
/// path): the class vtable back, the table freed (`exe::league_free_table` with 0), the round dates freed and cleared,
/// every stage 0..=`current_stage` (signed, read again each time) destroyed through its virtual 0 with 1, the current
/// stage set to −1 and the stage vector freed (unchecked, and left as it is), the statistics destroyed (left as they
/// are), then League::~League (`exe::drop_league`).
pub(crate) unsafe fn drop_argentine_league(this: League, vtable: usize) {
    write_usize(this.addr(), vtable);
    exe::league_free_table(this, 0);
    if this.round_dates() != 0 {
        exe::crt_free(this.round_dates());
        this.set_round_dates(0);
    }
    let mut k = 0i32;
    while k <= this.current_stage() as i32 {
        let stage = read_usize(this.stages() + 4 * k as usize);
        if stage != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(stage) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(stage, 1);
        }
        k += 1;
    }
    this.set_current_stage(0xffff_ffff);
    exe::crt_free(this.stages());
    delete_comp_stats(this.comp_stats());
    exe::drop_league(this);
}

/// The Argentine Premier Division schedule: the Apertura (the main stage, −1) has 19 weekly rounds from 9 August to 13
/// December, on weekday 6 with three TV slots (4/2, 5/1, 0/2, one match each) but for the last; the Clausura (stage 0)
/// 19 rounds from 31 January to 9 May of the next year, four of them midweek (code 2, no TV) on 10 February, 31 March,
/// 7 and 28 April.
///
/// `ArgPrm::create_schedule(stage, &rounds, &extra, &is_league)`: at stage −1 and 0, is_league (if asked) = 1, rounds
/// = 19 and extra = 0x434 (−1) or 0x435 (0); the table of 19 × 0x41 bytes (`exe::crt_malloc`; out of memory the
/// arg_prm.cpp box, line 0xae or 0x14a, and 0) with each round's date and TV slots (`fra_third_write_league_rounds`).
/// After the Clausura, a league whose round count (`league::ROUND_COUNT`) is not 19 gets the box of line 0x1c9 (the
/// table is still returned). Any other stage: extra = 0 and 0 (rounds and is_league untouched).
/// Defect of the original: Apertura rounds 2 and 3 are dated 23 and 30 September (month 8 for 7), so the season runs
/// 9 and 16 August, 23 and 30 September, then 6 September onwards (out of order).
/// Original: `ArgPrm::create_schedule` (0x404570, arg_prm.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn arg_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    let (code, row, table): (i16, u32, &[FraThirdLeagueRound]) = match stage as u8 {
        0xff => (0x434, 0xae, &ARG_PRM_APERTURA_ROUNDS),
        0 => (0x435, 0x14a, &ARG_PRM_CLAUSURA_ROUNDS),
        _ => {
            *extra = 0;
            return 0;
        }
    };
    if !league.is_null() {
        *league = 1;
    }
    *rounds = 0x13;
    *extra = code;
    let t = exe::crt_malloc(0x13 * 0x41);
    if t == 0 {
        show_error_at(ARG_PRM_FILE, row);
        return 0;
    }
    covered!("cx08_2 argentine premier schedule");
    fra_third_write_league_rounds(t, (this.year() as u16) as u32, 0, table);
    if stage as u8 == 0 && this.round_count() != 0x13 {
        show_error_at(ARG_PRM_FILE, 0x1c9);
    }
    t
}

/// Comparer for `arg_prm_create_schedule`: side by side (`compare_staged_schedule`, league rounds).
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ARG_PRM_CREATE_SCHEDULE);
    compare_staged_schedule("arg_prm_create_schedule", stage, rounds, extra, league, ScheduleTable::LeagueRounds,
        || o(this, stage, rounds, extra, league), |r, e, l| arg_prm_create_schedule(this, stage, r, e, l))
}

/// The Argentine Premier Division has 20 clubs; prize fund by the share of 50,000 per place; TV pays 500,000 to each
/// club.
///
/// `ArgPrm::create_table()`: `league::CLUB_COUNT` = 20, the table (`exe::crt_malloc` of 20 × 0x3b; out of memory the
/// arg_prm.cpp box of line 0x1e7 and 0) with the clubs of `KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION` in database order
/// (League::init_table_row); not full: 0. Full: the fund (League::calc_prize_fund, share 0xc350), the prize mode 1, the
/// TV money (League::pay_tv_rights, 0x7a120 to every club) and 1 (`eng_prm_fill_league_table`).
/// Original: `ArgPrm::create_table` (0x405540, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_create_table(this: usize) -> u32 {
    eng_prm_fill_league_table(League(this), 0x14, ARG_PRM_FILE, 0x1e7, KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION, 0xc350, || {
        eng_prm_pay_tv_rights(this, 0x7a120, 0); // cx08_3: the TV money of each Argentine club
    })
}

/// Comparer for `arg_prm_create_table`: only the original runs, against the plan (`compare_nation_league_table`).
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ARG_PRM_CREATE_TABLE);
    compare_nation_league_table("arg_prm_create_table", League(this), 0x14, KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION, Some(0xc350), || o(this))
}

/// Sets up the rules of the Argentine Premier Division: each pair meets once (`league::LEGS` = 1), 3 points for a win
/// and 1 for a draw, category 2; no promotion, play-off or relegation places (relegation goes by the averages); above:
/// none; below: `KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION`; tie-breaker codes 1, 2, 3, 0; squad flags 2; 5 substitutes
/// named and 3 substitutions; rule bits 0x41; then builds the main-stage round table through virtual +0x3c into
/// `league::ROUND_DATES` (`fra_first_apply_league_rules`). Returns 1.
/// Original: `ArgPrm::set_up_rules` (0x405670, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_set_up_rules(this: usize) -> u32 {
    covered!("cx08_3 argentine premier rules");
    fra_first_apply_league_rules(League(this), &arg_prm_rules())
}

/// Comparer for `arg_prm_set_up_rules`: a dry run (`compare_nation_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ARG_PRM_SET_UP_RULES);
    compare_nation_league_rules("arg_prm_set_up_rules", League(this), arg_prm_rules(), || o(this), || arg_prm_set_up_rules(this))
}

/// Builds the two half-season stages of the Argentine Premier Division.
///
/// `ArgPrm::create_stages()`: the club list (`exe::crt_malloc` of 4 × `league::CLUB_COUNT`; out of memory the box of
/// line 0x2a1 and nothing else) with the division's clubs (`KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION`) in database
/// order until full. Stage 0: its round table (virtual `comp_vtable::CREATE_SCHEDULE`(0, &rounds, &label, 0), the
/// Clausura), a League_Stage (`exe::crt_operator_new`(0xee) and League_Stage::League_Stage 0x68b100, thiscall, ret 0x58, 0 without memory) with this league,
/// the club count and list, the legs, the competition, the table and its count, the win, draw and category bytes, the
/// tie-breaks, the place bands (`league::PROMOTED_COUNT`..), the year, 0, the label, the importance, 1, 0, the rule
/// bits, −1, the prize fund and the prize mode, into stage slot 0; the round table freed; no stage: the box of line
/// 0x2c2 and nothing else. Stage 1: the same with stage 1 (whose schedule is empty: a null table, the count left from
/// stage 0, label 0), 2 legs, rule bits 0 and prize fund 0, into slot 1; no stage: the box of line 0x2d2. Then the list
/// freed and `league::CURRENT_STAGE` = 1.
/// Defect of the original: after either box the club list is never freed (a leak of 80 bytes).
/// Original: `ArgPrm::create_stages` (0x405950, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_create_stages(this: usize) {
    let this = League(this);
    let n = this.club_count();
    let clubs = exe::crt_malloc((n as i32 as u32).wrapping_mul(4));
    if clubs == 0 {
        return show_error_at(ARG_PRM_FILE, 0x2a1);
    }
    let mut k: i16 = 0;
    let mut i = 0i32;
    while i < read_usize(G_CLUB_COUNT) as i32 {
        let club = club_at(i as isize);
        let comp = club.division().addr();
        if comp != 0 && read_usize(comp) == read_usize(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION) {
            write_usize(clubs + 4 * k as usize, club.addr());
            k += 1;
            if k == this.club_count() {
                break;
            }
        }
        i += 1;
    }
    covered!("cx08_3 argentine half-season stages");
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let (mut rounds, mut label) = (0i16, 0i16);
    // (stage, legs, rule bits, prize fund, the box line); the year, the rounds and the label pass as words, the bytes as
    // bytes (the original pushes them with stale high bytes; League_Stage::League_Stage reads only the low part)
    let stages: [(u32, u32, u32, u32, u32); 2] = [
        (0, this.legs() as u16 as u32, this.league_flags() as u16 as u32, this.prize_fund() as u32, 0x2c2),
        (1, 2, 0, 0, 0x2d2),
    ];
    for (g, legs, flags, fund, row) in stages {
        let table = schedule(this.addr(), g, &mut rounds, &mut label, 0);
        let p = exe::crt_operator_new(0xee);
        let s = if p != 0 {
            ctor(p, this.addr(), n as u16 as u32, clubs, legs, this.competition().addr(), table, rounds as u16 as u32, this.win_points() as u32,
                this.draw_points() as u32, this.match_category() as u32, this.addr() + league::TIEBREAKS, this.addr() + league::PROMOTED_COUNT,
                this.year() as u16 as u32, g, label as u16 as u32, this.importance() as u32, 1, 0, flags, -1, fund, this.prize_mode() as u32)
        } else {
            0
        };
        write_usize(this.stages() + 4 * g as usize, s);
        exe::crt_free(table);
        if read_usize(this.stages() + 4 * g as usize) == 0 {
            return show_error_at(ARG_PRM_FILE, row);
        }
    }
    exe::crt_free(clubs);
    this.set_current_stage(1);
}

/// Comparer for `arg_prm_create_stages`: only the original runs (it allocates and builds the stages); afterwards both
/// stage slots must hold a stage with the league's club count and the current stage must be 1.
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_create_stages(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_PRM_CREATE_STAGES);
    let l = League(this);
    o(this);
    let (s0, s1) = (read_usize(l.stages()), read_usize(l.stages() + 4));
    let ok = s0 != 0 && s1 != 0 && League(s0).club_count() == l.club_count() && League(s1).club_count() == l.club_count() && l.current_stage() == 1;
    SCOREBOARD.record(ok, || format!("arg_prm_create_stages({:#x}): stages {:#x} {:#x}, current {}", this, s0, s1, l.current_stage() as i32));
}

/// Rule: the Argentine Premier Division turnover. The averages roll a season; promotion and relegation with the Second
/// Division and the swap between the Second and Third Divisions; the division tier of the clubs of this league, of its
/// first stage and of the Second Division capped (1, 3, −3, 1); the season reopened; the table, the round dates, the
/// statistics' season and the stages cleared; the year + 1 and the current stage −1; the rules, the table, the fixtures
/// and the order rebuilt; the two half-season stages; the Second Division's own turnover; the predicted positions, the
/// board expectations and the officials.
///
/// `ArgPrm::start_new_season()`: `update_relegation_averages_virtual`(1); the chain (virtual
/// `league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN`(1)); arg_prm_swap_second_and_third_division_clubs (0x4068d0,
/// thiscall, ret 0); League::limit_club_division_tier (`exe::league_limit_club_division_tier`(1, 3, −3, 1)) on this, on
/// stage 0 and on `KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION`'s object; `league::SEASON_CLOSED` = 0; the table freed
/// (`exe::league_free_table` with 0), the round dates freed and cleared, with statistics
/// `exe::comp_stats_archive_season_and_reset`(1), the stages 0..=`league::CURRENT_STAGE` destroyed (virtual 0 with 1;
/// none when it is negative); the year + 1, the current stage −1; then, each with the arg_prm.cpp box of its line when it
/// returns 0 (and 0 returned): the rules (virtual `comp_vtable::SET_UP_RULES`, 0x263), ArgPrm::create_table (0x405540,
/// 0x26a), `exe::league_create_fixtures` (0x270) and `exe::league_sort_table`(0) (0x277); then ArgPrm::create_stages
/// (0x405950), the Second Division's virtual `comp_vtable::START_NEW_SEASON` (no null check), the predicted positions
/// (virtual `comp_vtable::SET_PREDICTED_POSITIONS`) and `set_expectations_and_renew_officials`, whose eax is returned.
/// After a box the copy returns 0 (the original returns the box's eax; the caller does not read it).
/// Original: `ArgPrm::start_new_season` (0x405720, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_start_new_season(this: usize) -> u32 {
    let this = League(this);
    update_relegation_averages_virtual(this, 1);
    promotion_relegation_chain(this, 1);
    call_on_league(0x4068d0, this);
    let second = comp_by_global(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION);
    for l in [this.addr(), read_usize(this.stages()), second] {
        exe::league_limit_club_division_tier(l, 1, 3, -3, 1);
    }
    this.set_season_closed(0);
    exe::league_free_table(this, 0);
    if this.round_dates() != 0 {
        exe::crt_free(this.round_dates());
        this.set_round_dates(0);
    }
    if this.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(this.comp_stats(), 1);
    }
    let mut k = 0i32;
    while k <= this.current_stage() as i32 {
        let stage = read_usize(this.stages() + 4 * k as usize);
        if stage != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(stage) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(stage, 1);
        }
        k += 1;
    }
    this.set_year(this.year().wrapping_add(1)); // cx08_4: the Argentine season moves on a year
    this.set_current_stage(0xffff_ffff);
    if bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_UP_RULES) == 0 {
        show_error_at(ARG_PRM_FILE, 0x263);
        return 0;
    }
    if argentine_league_call(this, 0x405540) == 0 {
        show_error_at(ARG_PRM_FILE, 0x26a);
        return 0;
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(ARG_PRM_FILE, 0x270);
        return 0;
    }
    if exe::league_sort_table(this, 0) == 0 {
        show_error_at(ARG_PRM_FILE, 0x277);
        return 0;
    }
    covered!("cx08_4 argentine premier turnover");
    call_on_league(0x405950, this);
    bra_nat_first_call_virtual_no_args(second, comp_vtable::START_NEW_SEASON);
    bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_PREDICTED_POSITIONS);
    set_expectations_and_renew_officials(this)
}

/// Comparer for `arg_prm_start_new_season`: only the original runs (it moves clubs and rebuilds); the year must go up
/// by one.
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ARG_PRM_START_NEW_SEASON);
    compare_state_league_new_season("arg_prm_start_new_season", League(this), || o(this))
}

/// Rule: an Argentine Premier Division result counts in the league table and again in the overall half-season stage
/// (stage 1), without the statistics.
///
/// `ArgPrm::add_result(fixture, arg)`: League::add_result (`exe::league_add_result`(this, fixture, arg)); then, with the
/// statistics (`league::COMP_STATS`) set aside and the fixture's stage (`fixture::STAGE_INDEX`) at 1, League::add_result
/// again; the fixture's stage and the statistics are put back. Returns 1.
/// Original: `ArgPrm::add_result` (0x405c50, arg_prm.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn arg_prm_add_result(this: usize, fixture: usize, arg: u32) -> u32 {
    let this = League(this);
    let fixture = Fixture(fixture);
    exe::league_add_result(this, fixture, arg);
    let stats = this.comp_stats();
    this.set_comp_stats(0);
    let stage = fixture.stage_index();
    fixture.set_stage_index(1); // cx08_4: the result also goes to the overall stage
    covered!("cx08_4 argentine result in both tables");
    exe::league_add_result(this, fixture, arg);
    fixture.set_stage_index(stage);
    this.set_comp_stats(stats);
    1
}

/// Comparer for `arg_prm_add_result`: only the original runs (it adds the result twice); afterwards the fixture's stage
/// and the league's statistics must be as they were and the return 1.
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_add_result(this: usize, fixture: usize, arg: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_ARG_PRM_ADD_RESULT);
    let (l, f) = (League(this), Fixture(fixture));
    let (stage, stats) = (f.stage_index(), l.comp_stats());
    let r = o(this, fixture, arg);
    SCOREBOARD.record(r == 1 && f.stage_index() == stage && l.comp_stats() == stats,
        || format!("arg_prm_add_result({:#x}, fixture {:#x}): returned {}, stage {} -> {}, stats {:#x} -> {:#x}", this, fixture, r, stage, f.stage_index(), stats, l.comp_stats()));
    r
}

/// Rule: at the end of the Argentine season the two clubs with the lowest points average over three seasons go down:
/// each is announced as relegated and its progress set, and it is marked relegated in the league table and in both
/// half-season stages; then the season honours of the league and of the first stage.
///
/// `ArgPrm::record_season_honours()`: the averages up to date (`update_relegation_averages_virtual`(0)); the club of the
/// second-last averages row (by `ARG_AVERAGE_COUNT`): not −1, the status announced (virtual
/// `comp_vtable::ANNOUNCE_TEAM_STATUS`(club, 3, −1, 0, 0)) and its progress set (virtual
/// `comp_vtable::SET_CLUB_PROGRESS`(club, −2, 0x13, 0x13, 0x13)); −1, the arg_prm.cpp box of line 0x31c. The last row
/// the same with 0x14 codes (box 0x32b). Then, for each row k below `league::CLUB_COUNT`, the rows k of the league table
/// and of stages 0 and 1 whose club's id is one of the two get `league_table_row::STATUS` = 3; then League::
/// record_season_honours (`exe::league_record_season_honours`) and stage 0's virtual
/// `comp_vtable::RECORD_SEASON_HONOURS`.
/// Original: `ArgPrm::record_season_honours` (0x405ca0, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_record_season_honours(this: usize) {
    let this = League(this);
    update_relegation_averages_virtual(this, 0);
    covered!("cx08_4 argentine relegation by averages");
    let mut relegated = [0i32; 2];
    for (k, (code, row)) in [(0x13u32, 0x31cu32), (0x14, 0x32b)].into_iter().enumerate() {
        let id = arg_average_row_club(this, this_average_count(this) - 2 + k as i32);
        relegated[k] = id;
        if id == -1 {
            show_error_at(ARG_PRM_FILE, row);
            continue;
        }
        let club = club_at(id as isize).addr();
        let announce: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::ANNOUNCE_TEAM_STATUS));
        announce(this.addr(), club, 3, 0xffff_ffff, 0, 0);
        let progress: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_CLUB_PROGRESS));
        progress(this.addr(), club, 0xffff_fffe, code, code, code);
    }
    let mut k: i16 = 0;
    while k < this.club_count() {
        let tables = [this.table(), League(read_usize(this.stages())).table(), League(read_usize(this.stages() + 4)).table()];
        for t in tables {
            for id in relegated {
                let row = LeagueTableRow(t + k as usize * league_table_row::SIZE);
                if read_i32(row.club() as usize) == id {
                    row.set_status(3);
                }
            }
        }
        k += 1;
    }
    exe::league_record_season_honours(this);
    bra_nat_first_call_virtual_no_args(read_usize(this.stages()), comp_vtable::RECORD_SEASON_HONOURS);
}

/// Comparer for `arg_prm_record_season_honours`: only the original runs (it announces and records); afterwards the
/// league table rows of the clubs of the last two averages rows must carry status 3.
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_record_season_honours(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_PRM_RECORD_SEASON_HONOURS);
    let l = League(this);
    o(this);
    let n = this_average_count(l);
    let ids = [arg_average_row_club(l, n - 2), arg_average_row_club(l, n - 1)];
    let marked = (0..l.club_count() as usize).map(|k| LeagueTableRow(l.table() + k * league_table_row::SIZE))
        .filter(|r| ids.contains(&read_i32(r.club() as usize))).all(|r| r.status() == 3);
    SCOREBOARD.record(marked, || format!("arg_prm_record_season_honours({:#x}): relegated ids {:?} not all marked", this, ids));
}

/// Rule: the Argentine relegation averages start from the real 1999/2000 and 2000/01 seasons of the twenty clubs; if
/// any of them is not in the Premier Division in the database the table starts empty.
///
/// `ArgPrm::init_relegation_averages()`: `ARG_AVERAGE_COUNT` = `league::CLUB_COUNT`; the rows (`exe::crt_calloc`(count,
/// 0x13) into `ARG_AVERAGES`; none: the arg_prm.cpp box of line 0x36e and nothing else) seeded with
/// `ARG_PRM_SEEDED_AVERAGES` (the id at each club's global, the year `league::YEAR` and the first two season columns;
/// the 20 rows are written whatever the count). Then each row below the count (read once): the club of its id
/// (`club_at`, unchecked) must have a division (`club::DIVISION`) whose id is that of
/// `KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION`; at the first that has not, the rows are freed and a new zeroed block
/// allocated (none: the box of line 0x3e7) whose rows get the id −1 and the year.
/// Defect of the original: a club missing from the database (id −1) is looked up 0x245 bytes before the club table.
/// Original: `ArgPrm::init_relegation_averages` (0x405ef0, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_init_relegation_averages(this: usize) {
    let this = League(this);
    write_i16(this.addr() + ARG_AVERAGE_COUNT, this.club_count());
    let rows = exe::crt_calloc(this.club_count() as i32 as u32, ARG_AVERAGE_ROW_SIZE as u32);
    write_usize(this.addr() + ARG_AVERAGES, rows);
    if rows == 0 {
        return show_error_at(ARG_PRM_FILE, 0x36e);
    }
    for (k, &(global, p1, g1, p2, g2)) in ARG_PRM_SEEDED_AVERAGES.iter().enumerate() {
        let row = rows + k * ARG_AVERAGE_ROW_SIZE;
        write_u32(row, read_u32(global));
        write_i16(row + AVERAGE_ROW_SEASONS, p1);
        write_u8(row + AVERAGE_ROW_SEASONS + 2, g1);
        write_i16(row + AVERAGE_ROW_SEASONS + 3, p2);
        write_u8(row + AVERAGE_ROW_SEASONS + 5, g2);
        write_i16(row + AVERAGE_ROW_YEAR, this.year());
    }
    let count = this_average_count(this);
    for k in 0..count {
        let club = club_at(arg_average_row_club(this, k) as isize);
        let division = club.division().addr();
        if division == 0 || read_usize(division) != read_usize(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION) {
            covered!("cx08_5 argentine averages start empty");
            exe::crt_free(rows);
            reset_relegation_averages(this, ARG_PRM_FILE, 0x3e7);
            return;
        }
    }
    covered!("cx08_5 argentine averages seeded");
}

/// Rule: the Argentine averages take each club's points and games of this season from the overall stage; on a new
/// season the columns roll (the oldest dropped, the year + 1); the average is the points of the three seasons over
/// their games; the rows are sorted by the average; on a new season the relegated clubs and those no longer in the
/// division leave the table.
///
/// `ArgPrm::update_relegation_averages(roll)`: for each row k below `league::CLUB_COUNT` of stage 1's table, the
/// averages row of its club's id (else the first row with −1, which takes the id; else nothing) gets the row's points
/// (`league_table_row::POINTS`) and games (`league_table_row::PLAYED`) in the third column. Then each averages row (the
/// count read again each time): with `roll`, the second column to the first, the third to the second, the third zeroed
/// and the year + 1 (the last row's year kept); the average (`AVERAGE_ROW_AVERAGE`) = the three points words over the
/// three games bytes (signed; 0 without games; a float). The rows sorted (`exe::crt_qsort` with
/// `comp_compare_average_rows`, 0x48f410). With `roll`, each club of the league table with status 3 or whose division is
/// no longer this competition (`club::DIVISION` against `league::COMPETITION`) has its averages row zeroed, with the id
/// −1 and the kept year.
/// Original: `ArgPrm::update_relegation_averages` (0x406570, arg_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn arg_prm_update_relegation_averages(this: usize, roll: u32) {
    let this = League(this);
    covered!("cx08_5 argentine averages updated");
    take_season_points(this, League(read_usize(this.stages() + 4)));
    let year = average_seasons(this, roll);
    if roll != 0 {
        covered!("cx08_5 argentine averages roll");
        drop_departed_clubs(this, year);
    }
}

/// Stores a club's progress in the Argentine Premier Division: in the league and its two stages (−1, 0 and 1) the codes
/// above 17 become 18; in other stages as they come.
///
/// `ArgPrm::set_club_progress(club, stage, current, best, worst)`: the club's entry (`exe::comp_stats_find_club_entry`
/// on `league::COMP_STATS`, unchecked); with the stage byte 0xff, 0 or 1, each code at or above 0x12 (unsigned) is 0x12;
/// the bytes go to `comp_stats_club::BEST_POSITION`, `CURRENT_POSITION` and `WORST_POSITION`.
/// Original: `ArgPrm::set_club_progress` (0x406b80, arg_prm.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn arg_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let e = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    if matches!(stage as u8, 0xff | 0 | 1) {
        covered!("cx08_5 argentine progress capped");
        (c, b, w) = (c.min(0x12), b.min(0x12), w.min(0x12));
    }
    write_u8(e + comp_stats_club::BEST_POSITION, b);
    write_u8(e + comp_stats_club::CURRENT_POSITION, c);
    write_u8(e + comp_stats_club::WORST_POSITION, w);
}

/// Comparer for `arg_prm_init_relegation_averages`: only the original runs (it allocates the rows); afterwards the
/// count must be the club count and the rows either the seeded ones (ids and season columns) or all empty.
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_init_relegation_averages(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_PRM_INIT_RELEGATION_AVERAGES)(this);
    let l = League(this);
    let n = this_average_count(l);
    let rows = read_usize(this + ARG_AVERAGES);
    let seeded = rows != 0 && (0..n.min(20) as usize).all(|k| {
        let (g, p1, g1, p2, g2) = ARG_PRM_SEEDED_AVERAGES[k];
        let r = rows + k * ARG_AVERAGE_ROW_SIZE;
        read_u32(r) == read_u32(g) && read_i16(r + AVERAGE_ROW_SEASONS) == p1 && read_u8(r + AVERAGE_ROW_SEASONS + 2) == g1
            && read_i16(r + AVERAGE_ROW_SEASONS + 3) == p2 && read_u8(r + AVERAGE_ROW_SEASONS + 5) == g2
    });
    let empty = rows != 0 && (0..n).all(|k| arg_average_row_club(l, k) == -1);
    SCOREBOARD.record(n == l.club_count() as i32 && (seeded || empty), || format!("arg_prm_init_relegation_averages({:#x}): count {} rows {:#x} seeded {} empty {}", this, n, rows, seeded, empty));
}

pub(crate) unsafe extern "thiscall" fn compare_arg_prm_update_relegation_averages(this: usize, roll: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_ARG_PRM_UPDATE_RELEGATION_AVERAGES);
    compare_relegation_averages_update("arg_prm_update_relegation_averages", this, roll, || o(this, roll), || arg_prm_update_relegation_averages(this, roll))
}

/// Comparer for `arg_prm_set_club_progress`: side by side on the 3 bytes of the entry (`compare_group_championship_progress`).
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ARG_PRM_SET_CLUB_PROGRESS);
    compare_group_championship_progress("arg_prm_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || arg_prm_set_club_progress(this, club, stage, current, best, worst));
}

/// Rule: the Argentine promotion and relegation: the final positions of the Premier and the Second Division are
/// recorded; each Second Division club marked 0 (champion) or 5 goes up into the Premier Division and every other one
/// has its non-promotion contract clauses triggered; each Premier Division club marked relegated (3) goes down to the
/// Second Division.
///
/// `ArgPrm::process_promotion_relegation_chain(pairs)` (`pairs` not read): virtual
/// `league_vtable::RECORD_FINAL_POSITIONS` on this and on the Second Division (`KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION`,
/// not checked for null); each row below the Second Division's `league::CLUB_COUNT` with `league_table_row::STATUS` 0 or
/// 5: League::move_club_to_division (`exe::league_move_club_to_division`(this, club, this competition record, 0));
/// otherwise CONTRACT_MANAGER::trigger_non_promotion_clauses (`exe::contract_manager_trigger_non_promotion_clauses` on
/// `G_CONTRACT_MANAGER`, with the club and the Second Division's record). Then each row of this table with status 3:
/// League::relegate_club_to_division (`exe::league_relegate_club_to_division`(this, club, the Second Division's
/// database record, 0)). Returns 0 (the original leaves a stale eax; the caller does not read it).
/// Original: `ArgPrm::process_promotion_relegation_chain` (0x4067f0, arg_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn arg_prm_process_promotion_relegation_chain(this: usize, _pairs: u32) -> u32 {
    let this = League(this);
    let second = League(comp_by_global(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION));
    bra_nat_first_call_virtual_no_args(this.addr(), league_vtable::RECORD_FINAL_POSITIONS);
    bra_nat_first_call_virtual_no_args(second.addr(), league_vtable::RECORD_FINAL_POSITIONS);
    covered!("cx08_6 argentine chain");
    let mut k: i16 = 0;
    while k < second.club_count() {
        let row = LeagueTableRow(second.table() + k as usize * league_table_row::SIZE);
        let club = row.club() as usize;
        match row.status() {
            0 | 5 => exe::league_move_club_to_division(this, club, this.competition().addr(), 0),
            _ => exe::contract_manager_trigger_non_promotion_clauses(read_usize(G_CONTRACT_MANAGER), club, second.competition().addr()),
        }
        k += 1;
    }
    let mut k: i16 = 0;
    while k < this.club_count() {
        let row = LeagueTableRow(this.table() + k as usize * league_table_row::SIZE);
        if row.status() == 3 {
            exe::league_relegate_club_to_division(this, row.club() as usize, comp_record_by_key(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION), 0);
        }
        k += 1;
    }
    0
}

/// Comparer for `arg_prm_process_promotion_relegation_chain`: only the original (it moves the clubs between the
/// divisions, as the other chains' comparers).
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_process_promotion_relegation_chain(this: usize, pairs: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_ARG_PRM_PROCESS_PROMOTION_RELEGATION_CHAIN)(this, pairs)
}

/// Rule: up to four Second Division clubs marked relegated (3) go down to the Third Division, and as many Third
/// Division clubs come up, chosen from the strongest (sorted and shuffled among the top 6).
///
/// `arg_prm_swap_second_and_third_division_clubs()`: the Second Division's averages brought up to date with a new season
/// (`update_relegation_averages_virtual`(1)); the list (`exe::crt_malloc` of 0xa0; none: the arg_prm.cpp box of line
/// 0x4b8 and nothing else) of up to 40 clubs, in the club table's order, that have a division (`club::DIVISION`), a
/// nation (`club::NATION`) and a `club::RESERVE_DIVISION` and whose division's id is that of
/// `KEY_CLUB_COMP_ARGENTINE_THIRD_DIVISION`; none: the list freed and nothing else. Otherwise
/// `exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 6); the Second Division's rows with status 3, while fewer than
/// four went down (a signed byte), go down (League::relegate_club_to_division on this, with the Third Division's record,
/// 1); then the first listed clubs, one for each that went down, come up (League::move_club_to_division on this, with
/// the Second Division's record, 1), each slot cleared.
/// Defect of the original: the list is not freed after the clubs move (160 bytes lost every season).
/// Original: `arg_prm_swap_second_and_third_division_clubs` (0x4068d0, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_prm_swap_second_and_third_division_clubs(this: usize) {
    let this = League(this);
    let second = League(comp_by_global(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION));
    update_relegation_averages_virtual(second, 1);
    let list = exe::crt_malloc(0xa0);
    if list == 0 {
        return show_error_at(ARG_PRM_FILE, 0x4b8);
    }
    let mut n: i16 = 0;
    let mut i = 0i32;
    while i < read_usize(G_CLUB_COUNT) as i32 && n < 0x28 {
        let club = club_at(i as isize);
        let division = club.division().addr();
        if division != 0 && club.nation().addr() != 0 && club.reserve_division().addr() != 0
            && read_usize(division) == read_usize(KEY_CLUB_COMP_ARGENTINE_THIRD_DIVISION) {
            write_usize(list + 4 * n as usize, club.addr());
            n += 1;
        }
        i += 1;
    }
    if n == 0 {
        exe::crt_free(list);
        return;
    }
    covered!("cx08_6 argentine second and third swap");
    exe::comp_util_sort_and_shuffle_top_clubs(list, n as u32, 6);
    let mut moved: i8 = 0;
    let mut k = 0i32;
    while k < second.club_count() as i32 && moved < 4 {
        let row = LeagueTableRow(second.table() + k as usize * league_table_row::SIZE);
        if row.status() == 3 {
            moved += 1;
            exe::league_relegate_club_to_division(this, row.club() as usize, comp_record_by_key(KEY_CLUB_COMP_ARGENTINE_THIRD_DIVISION), 1);
        }
        k += 1;
    }
    let mut j = 0usize;
    while j < n as usize && moved != 0 {
        let slot = list + 4 * j;
        exe::league_move_club_to_division(this, read_usize(slot), comp_record_by_key(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION), 1);
        moved -= 1;
        write_usize(slot, 0);
        j += 1;
    }
}

/// Comparer for `arg_prm_swap_second_and_third_division_clubs`: only the original (it moves clubs and draws).
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_swap_second_and_third_division_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_PRM_SWAP_SECOND_AND_THIRD_DIVISION_CLUBS)(this)
}

/// Rule: the news of a club relegated from the Argentine Premier Division by its average: "{club} have been relegated
/// from the {competition} as a result of their poor average of points over the last three seasons."; any other fate,
/// the competitions' common text.
///
/// `ArgPrm::build_fate_news_text(club, outcome, stage, a4, fixture, a6, a7, a8, body, text)`: in the main stage (the
/// stage byte 0xff), outcome 3 and `body`: the line (0x987420, `FN_LANGLIB_SPRINTF` into `PRAISE_TEXT_BUFFER`) with the
/// club's short name and gender (`club::SHORT_GENDER_NAME`, twice) and the competition's (the record at
/// `league::COMPETITION`, `competition::SHORT_GENDER_NAME`, twice), the Text set to the buffer and the links of the club
/// (0x7d5) and the competition (0x7d0). Otherwise Comp::build_fate_news_text (`exe::comp_build_fate_news_text` with the
/// same arguments but a7 = 0).
/// Original: `ArgPrm::build_fate_news_text` (0x406aa0, arg_prm.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn arg_prm_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, body: u32, text: usize) {
    if stage as u8 != 0xff || outcome as u8 != 3 || body == 0 {
        return exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, fixture, a6, 0, a8, body, text);
    }
    covered!("cx08_6 argentine relegated by average text");
    relegated_by_average_text(this, club_id, 0x987420, text);
}

/// Comparer for `arg_prm_build_fate_news_text`: side by side (`compare_text_writer`) when there is no fixture (the
/// league texts); a cup tie's text only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_arg_prm_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_ARG_PRM_BUILD_FATE_NEWS_TEXT);
    if fixture != 0 || text == 0 {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, text),
        |t| arg_prm_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, t),
        || format!("arg_prm_build_fate_news_text(club {}, outcome {}, stage {}, body {})", club_id, outcome as u8, stage as u8 as i8, body));
}

/// Side-by-side comparer of a create_schedule with several stages: the original with the caller's outputs, the copy
/// with its own, both starting from the caller's values (a stage without a table may leave some of them unwritten),
/// from the same [`0xb67a34`]. The outputs, the returns' nullness and the written bytes of both tables must match (the
/// league rounds by `written_league_round_bytes`, the cup rounds by `eng_cc_cup_written_round_bytes`, as `kind` says
/// for the stage); the copy's table is freed (`exe::crt_free`).
pub(crate) unsafe fn compare_staged_schedule(name: &str, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32, kind: ScheduleTable,
                                            original: impl FnOnce() -> usize, copy: impl FnOnce(*mut i16, *mut i16, *mut i32) -> usize) -> usize {
    let (mut r2, mut e2) = (*rounds, *extra);
    let mut l2 = if league.is_null() { 0 } else { *league };
    let pl2 = if league.is_null() { core::ptr::null_mut() } else { &mut l2 as *mut i32 };
    let (a, b, same, _, _) = crate::comparison::side_by_side(&[(0xb67a34usize, 4usize)], original, || copy(&mut r2, &mut e2, pl2));
    let outs = *rounds == r2 && *extra == e2 && (league.is_null() || *league == l2);
    let table = if a != 0 && b != 0 {
        match kind {
            ScheduleTable::LeagueRounds => {
                let n = *rounds as usize;
                written_league_round_bytes(a, a, n) == written_league_round_bytes(b, a, n)
            }
            ScheduleTable::CupRounds => eng_cc_cup_written_round_bytes(a, *rounds) == eng_cc_cup_written_round_bytes(b, *rounds),
        }
    } else {
        a == 0 && b == 0
    };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(same && outs && table, || format!("{}(stage {}): outs {} ({} {} x {} {}) table {}", name, stage as u8 as i8, outs, *rounds, *extra, r2, e2, table));
    a
}

/// The rule writes of the Argentine Premier Division (offset, size, value), in the original's order.
pub(crate) unsafe fn arg_prm_rules() -> Vec<(usize, u8, u32)> {
    vec![(league::LEGS, 2, 1), (league::WIN_POINTS, 1, 3), (league::DRAW_POINTS, 1, 1), (league::MATCH_CATEGORY, 1, 2), (league::MATCH_RULES, 2, 0),
         (league::ROUND_DRAW_RULES, 2, 0), (league::CLUB_SIDES, 1, 1), (league::TIEBREAKS, 1, 1), (league::TIEBREAKS + 1, 1, 2), (league::TIEBREAKS + 2, 1, 3),
         (league::TIEBREAKS + 3, 1, 0), (league::PROMOTED_COUNT, 1, 0), (league::PROMOTION_PLAYOFF_COUNT, 1, 0), (league::RELEGATION_PLAYOFF_COUNT, 1, 0),
         (league::RELEGATED_COUNT, 1, 0), (league::UPPER_DIVISION_ID, 4, 0xffff_ffff), (league::SQUAD_FLAGS, 1, 2), (league::SUBSTITUTIONS_ALLOWED, 1, 3),
         (league::LOWER_DIVISION_ID, 4, read_usize(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION) as u32), (league::LEAGUE_FLAGS, 2, 0x41),
         (league::SUBSTITUTES_NAMED, 1, 5)]
}

/// Calls a league's update_relegation_averages (virtual `UPDATE_RELEGATION_AVERAGES_SLOT`, push `roll` -> thiscall).
pub(crate) unsafe fn update_relegation_averages_virtual(this: League, roll: u32) {
    let f: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(read_usize(read_usize(this.addr()) + UPDATE_RELEGATION_AVERAGES_SLOT));
    f(this.addr(), roll);
}

/// The club id of averages row `k` (−1 = an empty row).
pub(crate) unsafe fn arg_average_row_club(this: League, k: i32) -> i32 {
    read_i32(read_usize(this.addr() + ARG_AVERAGES) + (k as usize).wrapping_mul(ARG_AVERAGE_ROW_SIZE))
}

/// On a new season, the averages row of each club of the league table that went down (status 3) or left the division
/// is cleared: zeroed, the id −1 and `year`.
pub(crate) unsafe fn drop_departed_clubs(this: League, year: i16) {
    let mut k: i16 = 0;
    while k < this.club_count() {
        let row = LeagueTableRow(this.table() + k as usize * league_table_row::SIZE);
        let club = Club(row.club() as usize);
        if row.status() == 3 || club.division() != this.competition() {
            let j = find_average_row(this, read_i32(club.addr()));
            if j >= 0 {
                let a = read_usize(this.addr() + ARG_AVERAGES) + j as usize * ARG_AVERAGE_ROW_SIZE;
                core::ptr::write_bytes(a as *mut u8, 0, ARG_AVERAGE_ROW_SIZE);
                write_i32(a, -1);
                write_i16(a + AVERAGE_ROW_YEAR, year);
            }
        }
        k += 1;
    }
}

/// A competition's database record (`G_CLUB_COMP_TABLE`, 0x6b bytes each) by the id at the key global `key`.
pub(crate) unsafe fn comp_record_by_key(key: usize) -> usize {
    read_usize(G_CLUB_COMP_TABLE) + read_usize(key).wrapping_mul(0x6b)
}

/// The text of a club relegated by its points average: the line `format` with the club's short name and gender
/// (twice) and the competition's (twice), the Text set to it and the links of the club (0x7d5) and the competition
/// (0x7d0).
pub(crate) unsafe fn relegated_by_average_text(this: usize, club_id: u32, format: usize, text: usize) {
    let this = League(this);
    let comp = this.competition().addr();
    let club = club_at(club_id as isize);
    let (cg, kg) = (club.short_gender_name() as i8 as i32, read_i8(comp + competition::SHORT_GENDER_NAME) as i32);
    story_lang!(PRAISE_TEXT_BUFFER, format, cg, cg, kg, kg, club.addr() + club::SHORT_NAME, comp + competition::SHORT_NAME);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
    exe::text_add_link(text, (comp + competition::SHORT_NAME) as *const u8, 0x7d0, comp);
}

/// The Apertura: 19 rounds (date, TV slots).
pub(crate) const ARG_PRM_APERTURA_ROUNDS: [FraThirdLeagueRound; 19] = [
    (9, 7, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 0: 9 Aug
    (16, 7, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 1: 16 Aug
    (23, 8, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 2: 23 Sep
    (30, 8, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 3: 30 Sep
    (6, 8, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 4: 6 Sep
    (13, 8, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 5: 13 Sep
    (20, 8, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 6: 20 Sep
    (27, 8, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 7: 27 Sep
    (4, 9, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 8: 4 Oct
    (11, 9, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 9: 11 Oct
    (18, 9, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 10: 18 Oct
    (25, 9, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 11: 25 Oct
    (1, 10, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 12: 1 Nov
    (8, 10, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 13: 8 Nov
    (15, 10, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 14: 15 Nov
    (22, 10, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 15: 22 Nov
    (29, 10, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 16: 29 Nov
    (6, 11, 0, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 17: 6 Dec
    (13, 11, 0, 6, 1, &[(-1, -1, -1)]), // 18: 13 Dec
];

/// The Clausura: 19 rounds (date, TV slots).
pub(crate) const ARG_PRM_CLAUSURA_ROUNDS: [FraThirdLeagueRound; 19] = [
    (31, 0, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 0: 31 Jan (+1 year)
    (7, 1, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 1: 7 Feb (+1 year)
    (10, 1, 1, 2, 2, &[(-1, -1, -1)]), // 2: 10 Feb (+1 year)
    (14, 1, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 3: 14 Feb (+1 year)
    (21, 1, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 4: 21 Feb (+1 year)
    (28, 1, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 5: 28 Feb (+1 year)
    (7, 2, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 6: 7 Mar (+1 year)
    (14, 2, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 7: 14 Mar (+1 year)
    (21, 2, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 8: 21 Mar (+1 year)
    (28, 2, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 9: 28 Mar (+1 year)
    (31, 2, 1, 2, 2, &[(-1, -1, -1)]), // 10: 31 Mar (+1 year)
    (4, 3, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 11: 4 Apr (+1 year)
    (7, 3, 1, 2, 2, &[(-1, -1, -1)]), // 12: 7 Apr (+1 year)
    (11, 3, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 13: 11 Apr (+1 year)
    (18, 3, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 14: 18 Apr (+1 year)
    (25, 3, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 15: 25 Apr (+1 year)
    (28, 3, 1, 2, 2, &[(-1, -1, -1)]), // 16: 28 Apr (+1 year)
    (2, 4, 1, 6, 1, &[(4, 2, 1), (5, 1, 1), (0, 2, 1), (-1, -1, -1)]), // 17: 2 May (+1 year)
    (9, 4, 1, 6, 1, &[(-1, -1, -1)]), // 18: 9 May (+1 year)
];

/// The virtual slot of the Argentine leagues that brings the relegation averages up to date (ArgPrm and ArgSecond
/// update_relegation_averages, thiscall(roll), ret 4; 1 also rolls the seasons) [inference: the averages screen calls it
/// with 0 before drawing].
pub(crate) const UPDATE_RELEGATION_AVERAGES_SLOT: usize = 0x34;

/// The two seasons before 2001/02 of the Argentine Premier Division: the club (its global), the points and games of
/// the older season, then of the newer (each with 38 games but for Huracán's, promoted for the newer one only).
pub(crate) const ARG_PRM_SEEDED_AVERAGES: [(usize, i16, u8, i16, u8); 20] = [
    (0x9d00ac, 86, 38, 78, 38), // River Plate
    (0x9d00d8, 69, 38, 81, 38), // San Lorenzo de Almagro
    (0x9d00d0, 74, 38, 71, 38), // Boca Juniors
    (0x9d0108, 58, 38, 61, 38), // Talleres de Córdoba
    (0x9d00b0, 61, 38, 56, 38), // Vélez Sarsfield
    (0x9d0104, 0, 0, 55, 38), // Huracán
    (0x9d00e0, 66, 38, 41, 38), // Rosario Central
    (0x9d00ec, 55, 38, 49, 38), // Colón de Santa Fé
    (0x9d00d4, 49, 38, 55, 38), // Gimnasia y Esgrima de La Plata
    (0x9d00b4, 61, 38, 42, 38), // Independiente
    (0x9d00e4, 55, 38, 48, 38), // Newell's Old Boys
    (0x9d01f4, 45, 38, 56, 38), // Chacarita Juniors
    (0x9d0100, 50, 38, 46, 38), // Unión de Santa Fé
    (0x9d00f8, 39, 38, 56, 38), // Estudiantes de La Plata
    (0x9d00cc, 48, 38, 43, 38), // Lanús
    (0x9d00e8, 45, 38, 40, 38), // Racing Club
    (0x9d00dc, 39, 38, 43, 38), // Argentinos Juniors
    (0x9d010c, 39, 38, 37, 38), // Belgrano de Córdoba
    (0x9d01e4, 0, 0, 0, 0), // Banfield
    (0x9d0200, 0, 0, 0, 0), // Nueva Chicago
];

/// Rule: a shared body that returns 1.
///
/// `shared_return_true()`: returns 1 in `eax`. Slot `comp_vtable::HAS_HOST_COUNTRY` of the European Championship, the
/// Olympics and the World Cup (read by the season honours), `league_vtable::HAS_AUTOMATIC_PROMOTION` of the Argentine
/// second division, the German regional leagues, the Spanish Segunda B, the Swedish second division and the Turkish
/// second B, and `league_vtable::HAS_RELEGATION` of the Argentine first and second divisions, the Spanish Segunda B, the
/// Swedish second division and the Turkish second B.
/// Original: `shared_return_true` (0x404480, arg_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn shared_return_true(_this: usize) -> u32 {
    1
}

