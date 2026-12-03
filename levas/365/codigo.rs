// ---------- cx11_2: the constructors of the Italian Serie C2 groups A and B (ita_ser_c2a.cpp, ita_ser_c2b.cpp) ----------

/// What the Serie C2/A constructor passes to `construct_italian_division`: the vtable, the league and 2 stages (the
/// promotion play-off and the relegation play-out), its rules, table and real 2001/02 calendar, the source file and the
/// box lines (the same as Serie C1/A's).
pub(crate) const SERIE_C2A_DIVISION: ItalianDivision = ItalianDivision {
    vtabela: 0x96c69c,
    series: false,
    stages: 2,
    rules: 0x653b90,
    table: 0x653a90,
    fixed: 0x6545c0, // cx11_2: the real 2001/02 C2/A calendar
    file: 0x9ea654,
    rows: [0x49, 0x50, 0x5a, 0x63, 0x6a],
};

/// The same for Serie C2/B (the box lines are also Serie C1/A's).
pub(crate) const SERIE_C2B_DIVISION: ItalianDivision = ItalianDivision {
    vtabela: 0x96c750,
    series: false,
    stages: 2,
    rules: 0x658050,
    table: 0x657f50,
    fixed: 0x658750, // cx11_2: the real 2001/02 C2/B calendar
    file: 0x9ea75c,
    rows: [0x49, 0x50, 0x5a, 0x63, 0x6a],
};

/// Builds the Italian Serie C2/A (`construct_italian_division`): the league base, the database record, the vtable, the
/// year and discipline rule 0x11; with no saved state, stage 0xff, current stage −1, 2 stages (an 8-byte stage vector),
/// the rules, the table, the real 2001/02 calendar by club names, the fixtures, the order, the statistics and the
/// predicted positions. Each step that returns 0 shows its error box (ita_ser_c2a.cpp, lines 0x49, 0x50, 0x5a, 0x63 and
/// 0x6a) and stops. Returns this.
/// Original: `ItaSerC2a::ItaSerC2a` (0x652e90, ita_ser_c2a.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ita_ser_c2a(this: usize, year: u32, record: usize) -> usize {
    covered!("cx11_2 serie c2 built");
    construct_italian_division(League(this), year, record, &SERIE_C2A_DIVISION)
}

/// Builds the Italian Serie C2/B, as C2/A (ita_ser_c2b.cpp, the same box lines).
/// Original: `ItaSerC2b::ItaSerC2b` (0x657350, ita_ser_c2b.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ita_ser_c2b(this: usize, year: u32, record: usize) -> usize {
    construct_italian_division(League(this), year, record, &SERIE_C2B_DIVISION)
}

/// Comparer for `construct_ita_ser_c2a`: only the original runs (it allocates), checked by `compare_italian_constructor`.
pub(crate) unsafe extern "thiscall" fn compare_construct_ita_ser_c2a(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ITA_SER_C2A);
    compare_italian_constructor("construct_ita_ser_c2a", League(this), year, record, &SERIE_C2A_DIVISION, || o(this, year, record))
}

/// Comparer for `construct_ita_ser_c2b`: the same.
pub(crate) unsafe extern "thiscall" fn compare_construct_ita_ser_c2b(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ITA_SER_C2B);
    compare_italian_constructor("construct_ita_ser_c2b", League(this), year, record, &SERIE_C2B_DIVISION, || o(this, year, record))
}

// ---------- cx11_3: the Serie C2/A table and rules (ita_ser_c2a.cpp) ----------

/// Serie C2/A has 18 clubs, those whose division is `KEY_CLUB_COMP_ITALIAN_SERIE_C2_A`, in database order; no prize
/// fund and no TV money (`ita_ser_a_fill_league_table`: out of memory the ita_ser_c2a.cpp box of line 0x1bd). Returns 1
/// when the table filled up, otherwise 0.
/// Original: `ItaSerC2a::create_table` (0x653a90, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_create_table(this: usize) -> u32 {
    covered!("cx11_3 serie c2 a table");
    ita_ser_a_fill_league_table(League(this), 0x12, 0x9ea654, 0x1bd, KEY_CLUB_COMP_ITALIAN_SERIE_C2_A).unwrap_or(false) as u32
}

/// Comparer for `ita_ser_c2a_create_table`: only the original runs (it allocates), against the plan
/// (`ita_ser_a_compare_league_table`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2A_CREATE_TABLE);
    ita_ser_a_compare_league_table("ita_ser_c2a_create_table", League(this), 0x12, KEY_CLUB_COMP_ITALIAN_SERIE_C2_A, None, || o(this))
}

/// The rule writes of a Serie C2 group (offset, size, value): Serie C1/A's (`serie_c1a_rules`, checked instruction by
/// instruction) with the division above read from `above` and the one below from `below`: the common Italian rules
/// (`italian_common_rules`), 2 legs, 3 points for a win, tie-breaks 1 and 2 (the third code 0 ends the list), 1
/// promoted, 4 in the promotion play-off, 4 in the relegation play-out and 1 relegated.
pub(crate) unsafe fn serie_c2_rules(this: usize, above: usize, below: usize) -> Vec<(usize, u8, u32)> {
    let mut v = italian_common_rules(League(this));
    v.extend_from_slice(&[(league::LEGS, 2, 2), (league::WIN_POINTS, 1, 3)]); // cx11_3: the C2 gives 3 points per win
    v.extend_from_slice(&[(league::TIEBREAKS + 2, 1, 0), (league::PROMOTED_COUNT, 1, 1), (league::PROMOTION_PLAYOFF_COUNT, 1, 4),
                          (league::RELEGATION_PLAYOFF_COUNT, 1, 4), (league::RELEGATED_COUNT, 1, 1)]);
    v.extend_from_slice(&[(league::UPPER_DIVISION_ID, 4, read_usize(above) as u32), (league::LOWER_DIVISION_ID, 4, read_usize(below) as u32)]);
    v
}

/// Sets up the Serie C2/A rules (`serie_c2_rules`) and builds the main-stage round table through virtual +0x3c into
/// +0xba (`ita_ser_a_apply_league_rules`); returns 1. Above it the id of `KEY_CLUB_COMP_ITALIAN_SERIE_C1_B` and below
/// it the id of `KEY_CLUB_COMP_ITALIAN_SERIE_C2_B`: the Italian divisions are linked as one list (A, B, C1/A, C1/B,
/// C2/A, C2/B, C2/C; `league::LOWER_DIVISION_ID` the next, `league::UPPER_DIVISION_ID` the previous), which
/// `all_stages_complete` walks from the top.
/// Original: `ItaSerC2a::set_up_rules` (0x653b90, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_set_up_rules(this: usize) -> u32 {
    covered!("cx11_3 serie c2 rules");
    ita_ser_a_apply_league_rules(League(this), &serie_c2_rules(this, KEY_CLUB_COMP_ITALIAN_SERIE_C1_B, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B))
}

/// Comparer for `ita_ser_c2a_set_up_rules`: a dry run side by side on the written fields (`ita_ser_a_compare_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2A_SET_UP_RULES);
    let rules = serie_c2_rules(this, KEY_CLUB_COMP_ITALIAN_SERIE_C1_B, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B);
    ita_ser_a_compare_league_rules("ita_ser_c2a_set_up_rules", League(this), rules, || o(this), || ita_ser_c2a_set_up_rules(this))
}

// ---------- cx11_4: the Serie C2/B table and rules (ita_ser_c2b.cpp) ----------

/// Serie C2/B has 18 clubs, those whose division is `KEY_CLUB_COMP_ITALIAN_SERIE_C2_B`, in database order; no prize
/// fund and no TV money (`ita_ser_a_fill_league_table`: out of memory the ita_ser_c2b.cpp box of line 0x1bd). Returns 1
/// when the table filled up, otherwise 0.
/// Original: `ItaSerC2b::init_team_list` (0x657f50, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_create_table(this: usize) -> u32 {
    ita_ser_a_fill_league_table(League(this), 0x12, 0x9ea75c, 0x1bd, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B).unwrap_or(false) as u32
}

/// Comparer for `ita_ser_c2b_create_table`: only the original runs (it allocates), against the plan
/// (`ita_ser_a_compare_league_table`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2B_CREATE_TABLE);
    ita_ser_a_compare_league_table("ita_ser_c2b_create_table", League(this), 0x12, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B, None, || o(this))
}

/// Sets up the Serie C2/B rules (`serie_c2_rules`) and builds the main-stage round table through virtual +0x3c into
/// +0xba (`ita_ser_a_apply_league_rules`); returns 1. In the list of Italian divisions (`ita_ser_c2a_set_up_rules`)
/// the previous one is Serie C2/A and the next one Serie C2/C.
/// Original: `ItaSerC2b::set_up_rules` (0x658050, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_set_up_rules(this: usize) -> u32 {
    covered!("cx11_4 serie c2 b rules");
    let rules = serie_c2_rules(this, KEY_CLUB_COMP_ITALIAN_SERIE_C2_A, KEY_CLUB_COMP_ITALIAN_SERIE_C2_C); // cx11_4: the C2/B links
    ita_ser_a_apply_league_rules(League(this), &rules)
}

/// Comparer for `ita_ser_c2b_set_up_rules`: a dry run side by side on the written fields (`ita_ser_a_compare_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2B_SET_UP_RULES);
    let rules = serie_c2_rules(this, KEY_CLUB_COMP_ITALIAN_SERIE_C2_A, KEY_CLUB_COMP_ITALIAN_SERIE_C2_C);
    ita_ser_a_compare_league_rules("ita_ser_c2b_set_up_rules", League(this), rules, || o(this), || ita_ser_c2b_set_up_rules(this))
}

// ---------- cx11_5: the Serie C2 groups A and B schedules (ita_ser_c2a.cpp, ita_ser_c2b.cpp) ----------

/// The Serie C2/A schedule, the same as Serie C1's (`create_c1_schedule`, checked instruction by instruction: only the
/// source file changes; the box lines are C1/A's). By stage: −1, the league (34 rounds from 5 September to 7 May, extra
/// 0); 0, the promotion play-off (2 two-legged rounds, the semi-finals on 21 and 28 May and the final on 4 and 11 June,
/// extra 0xa0); 1, the relegation play-out (1 two-legged round on the semi-final dates, extra 0); any other stage
/// returns 0 and writes nothing. Out of memory: the ita_ser_c2a.cpp box of the stage's line (0xab, 0x155, 0x18f) and 0.
/// Original: `ItaSerC2a::create_schedule` (0x6531a0, ita_ser_c2a.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    covered!("cx11_5 serie c2 schedule");
    create_c1_schedule(League(this), stage, rounds, extra, league, &C1BracketVariant { file: 0x9ea654, rows: [0xab, 0x155, 0x18f] }) // cx11_5: the C2/A schedule
}

/// The Serie C2/B schedule, the same as C2/A's (ita_ser_c2b.cpp, the same box lines).
/// Original: `ItaSerC2b::create_schedule` (0x657660, ita_ser_c2b.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    create_c1_schedule(League(this), stage, rounds, extra, league, &C1BracketVariant { file: 0x9ea75c, rows: [0xab, 0x155, 0x18f] }) // cx11_5: the C2/B schedule
}

/// Comparer for `ita_ser_c2a_create_schedule`: side by side over the outputs and the written table (`compare_c1_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ITA_SER_C2A_CREATE_SCHEDULE);
    compare_c1_schedule("ita_ser_c2a_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| ita_ser_c2a_create_schedule(this, stage, r, e, l))
}

/// Comparer for `ita_ser_c2b_create_schedule`: the same.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ITA_SER_C2B_CREATE_SCHEDULE);
    compare_c1_schedule("ita_ser_c2b_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| ita_ser_c2b_create_schedule(this, stage, r, e, l))
}

// ---------- cx11_6: the season turnover of the Serie C2 groups A and B (ita_ser_c2a.cpp, ita_ser_c2b.cpp) ----------

/// The season turnover of Serie C2/A: the season archived in the statistics, the table, the round dates and the stages
/// cleared, the year moved on by one and the rules, the table, the fixtures and the order rebuilt; then the predicted
/// positions, the board expectations and the referee renewal.
///
/// Serie C1/A's turnover (`ita_ser_c1a_start_new_season`, checked instruction by instruction: only the table routine
/// and the source file change; the box lines 0x220, 0x227, 0x22d and 0x234 are the same): `league::SEASON_CLOSED` = 0,
/// `rebuild_season` with ItaSerC2a::create_table (0x653a90) and `set_expectations_and_renew_officials`, whose eax it
/// returns. After a box the copy returns 0 (the original returns the box's eax; the turnover's caller does not read it).
/// Original: `ItaSerC2a::start_new_season` (0x653c40, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x653a90, 0x9ea654, [0x220, 0x227, 0x22d, 0x234], 1) { // cx11_6: the turnover of Serie C2 A
        return 0;
    }
    covered!("cx11_6 Serie C2 rollover");
    set_expectations_and_renew_officials(this)
}

/// The season turnover of Serie C2/B, as C2/A's with ItaSerC2b::init_team_list (0x657f50) and the ita_ser_c2b.cpp box
/// lines 0x226, 0x22d, 0x233 and 0x23a.
/// Original: `ItaSerC2b::start_new_season` (0x658100, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x657f50, 0x9ea75c, [0x226, 0x22d, 0x233, 0x23a], 1) { // cx11_6: the turnover of Serie C2 B
        return 0;
    }
    set_expectations_and_renew_officials(this)
}

/// Comparer for `ita_ser_c2a_start_new_season`: only the original runs (it frees and rebuilds the league); the year
/// must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2A_START_NEW_SEASON);
    compare_state_league_new_season("ita_ser_c2a_start_new_season", League(this), || o(this))
}

/// Comparer for `ita_ser_c2b_start_new_season`: the same.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2B_START_NEW_SEASON);
    compare_state_league_new_season("ita_ser_c2b_start_new_season", League(this), || o(this))
}

// ---------- cx11_7: the Serie C2/A stage advance and end-of-league stages (ita_ser_c2a.cpp) ----------

/// Builds the two end-of-league stages of a Serie C2 group: the promotion play-off and the relegation play-out, each a
/// Cup_Stage with its first-round draw. Serie C1's `create_end_of_league_stages` without the Super Cup step (the C2
/// champion goes nowhere else), with the lists always freed list first. The body of
/// `ita_ser_c2a_create_play_off_stages` and `ita_ser_c2b_create_playoff_stages`, identical but for the source file and
/// the box lines.
///
/// 1) The 4-club list (`exe::crt_malloc` of 0x10; out of memory the box for line `rows[0]` and return) with the clubs of
/// the play-off rows (`PROMOTION_PLAYOFF_ROWS`: 5th, 2nd, 4th, 3rd, for 2nd v 5th and 3rd v 4th).
///
/// 2) The stage 0 schedule (virtual `comp_vtable::CREATE_SCHEDULE`(0, &rounds, &extra, 0); returns the template;
/// `rounds` and `extra` are words).
///
/// 3) The stage (`exe::crt_operator_new` of 0xb2 and Cup_Stage::Cup_Stage `FN_CUP_STAGE_CUP_STAGE`, 15 arguments,
/// thiscall, ret 0x3c: the league, the clubs (`league::PROMOTION_PLAYOFF_COUNT`, signed byte), the list, the rounds,
/// the competition record, the template, the year, 0, 1, the `extra`, 0x14, 0, 0, 0 and the table positions of the 4
/// (local 4-byte record: 4, 1, 3, 2)) goes to stage slot 0; no stage: the box for line `rows[1]` and return; otherwise
/// the first-round draw (`exe::cup_set_up_round`(stage, 0)) and the template freed.
///
/// 4) The same with stage 1 and the play-out clubs (`PLAYOUT_ROWS`: 17th, 14th, 16th, 15th; positions 16, 13, 15, 14
/// and 1, 1 in the two bytes) into stage slot 1; the list and the template freed; no stage: the box for line
/// `rows[2]`; otherwise the first-round draw and `league::CURRENT_STAGE` = 1.
///
/// The high bits of the words the original pushes as dwords (the clubs, the rounds, the year and the `extra`) are
/// garbage from the stack or other registers; the constructor reads only the word, and the copy passes zero there.
pub(crate) unsafe fn create_serie_c2_playoff_stages(this: League, file: usize, rows: [u32; 3]) {
    let new_cup_stage: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
        core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut u32, *mut u32, u32) -> usize =
        core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let list = exe::crt_malloc(0x10);
    if list == 0 {
        show_error_at(file, rows[0]);
        return;
    }
    for (k, &i) in PROMOTION_PLAYOFF_ROWS.iter().enumerate() {
        write_usize(list + k * 4, ita_ser_c1a_league_row_club(this, i));
    }
    let clubs = (this.promotion_playoff_count() as i8) as i16 as u16 as u32;
    let year = (this.year() as u16) as u32;
    let record = this.competition().addr();
    let (mut rounds, mut extra) = (0u32, 0u32);
    let template = schedule(this.addr(), 0, &mut rounds, &mut extra, 0);
    let positions: [u8; 4] = [4, 1, 3, 2]; // cx11_7: the play-off positions
    let mut stage = exe::crt_operator_new(0xb2);
    if stage != 0 {
        stage = new_cup_stage(stage, this.addr(), clubs, list, rounds & 0xffff, record, template, year, 0, 1, extra & 0xffff, 0x14, 0, 0, 0, positions.as_ptr());
    }
    write_usize(this.stages(), stage);
    if read_usize(this.stages()) == 0 {
        show_error_at(file, rows[1]);
        return;
    }
    exe::cup_set_up_round(read_usize(this.stages()), 0);
    exe::crt_free(template);
    let (mut rounds, mut extra) = (0u32, 0u32);
    let template = schedule(this.addr(), 1, &mut rounds, &mut extra, 0);
    for (k, &i) in PLAYOUT_ROWS.iter().enumerate() {
        write_usize(list + k * 4, ita_ser_c1a_league_row_club(this, i));
    }
    let positions: [u8; 4] = [0x10, 0xd, 0xf, 0xe]; // cx11_7: the play-out positions
    let mut stage = exe::crt_operator_new(0xb2);
    if stage != 0 {
        stage = new_cup_stage(stage, this.addr(), clubs, list, rounds & 0xffff, record, template, year, 1, 1, extra & 0xffff, 0x14, 0, 0, 0, positions.as_ptr());
    }
    write_usize(this.stages() + 4, stage);
    exe::crt_free(list);
    exe::crt_free(template);
    if read_usize(this.stages() + 4) == 0 {
        show_error_at(file, rows[2]);
        return;
    }
    covered!("cx11_7 serie c2 play-off and play-out");
    exe::cup_set_up_round(read_usize(this.stages() + 4), 0);
    this.set_current_stage(1);
}

/// The comparer of the Serie C2 end-of-league stages: they allocate and draw, so only the original runs; afterwards
/// both stage slots must hold a stage and `league::CURRENT_STAGE` must be 1.
pub(crate) unsafe fn compare_serie_c2_playoff_stages(name: &str, this: League, original: impl FnOnce()) {
    original();
    let stages = this.stages();
    let ok = stages != 0 && read_usize(stages) != 0 && read_usize(stages + 4) != 0 && this.current_stage() == 1;
    SCOREBOARD.record(ok, || format!("{}({:#x}): stages {:#x}, +0x30 = {}", name, this.addr(), stages, this.current_stage() as i32));
}

/// The Serie C2/A stage advance (`ita_ser_c1a_advance_stage_cql5_advance_stage`, Serie C1's body, checked instruction
/// by instruction): at the last stage the ita_ser_c2a.cpp box of line 0x251; otherwise the next stage and, on reaching
/// stage 0 (the league is over), the play-off and the play-out (`ita_ser_c2a_create_play_off_stages`, 0x653e90).
/// Original: `ItaSerC2a::advance_stage` (0x653e00, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_advance_stage(this: usize) {
    ita_ser_c1a_advance_stage_cql5_advance_stage(League(this), 0x9ea654, 0x251, 0x653e90)
}

/// The Serie C2/A end-of-league stages (`create_serie_c2_playoff_stages`, ita_ser_c2a.cpp box lines 0x276, 0x28a and
/// 0x2ad): 2nd v 5th and 3rd v 4th play the promotion play-off; 14th v 17th and 15th v 16th play the relegation play-out.
/// Original: `ItaSerC2a::create_play_off_stages` (0x653e90, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_create_play_off_stages(this: usize) {
    create_serie_c2_playoff_stages(League(this), 0x9ea654, [0x276, 0x28a, 0x2ad])
}

/// Comparer for `ita_ser_c2a_advance_stage`: side by side on `league::CURRENT_STAGE` when no stage is created, else
/// only the original (`ita_ser_c1a_compare_advance_stage`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2A_ADVANCE_STAGE);
    ita_ser_c1a_compare_advance_stage("ita_ser_c2a_advance_stage", League(this), || o(this), || ita_ser_c2a_advance_stage(this))
}

/// Comparer for `ita_ser_c2a_create_play_off_stages`: only the original (`compare_serie_c2_playoff_stages`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_create_play_off_stages(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2A_CREATE_PLAY_OFF_STAGES);
    compare_serie_c2_playoff_stages("ita_ser_c2a_create_play_off_stages", League(this), || o(this))
}

// ---------- cx11_8: the Serie C2/B stage advance and end-of-league stages (ita_ser_c2b.cpp) ----------

/// The Serie C2/B stage advance, as C2/A's (`ita_ser_c1a_advance_stage_cql5_advance_stage`): the ita_ser_c2b.cpp box of
/// line 0x256 at the last stage; on reaching stage 0, the play-off and the play-out
/// (`ita_ser_c2b_create_playoff_stages`, 0x658350).
/// Original: `ItaSerC2b::advance_stage` (0x6582c0, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_advance_stage(this: usize) {
    ita_ser_c1a_advance_stage_cql5_advance_stage(League(this), 0x9ea75c, 0x256, 0x658350)
}

/// The Serie C2/B end-of-league stages, as C2/A's (`create_serie_c2_playoff_stages`, ita_ser_c2b.cpp box lines 0x27b,
/// 0x28f and 0x2b2).
/// Original: `ItaSerC2b::create_playoff_stages` (0x658350, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_create_playoff_stages(this: usize) {
    covered!("cx11_8 serie c2 b end stages");
    create_serie_c2_playoff_stages(League(this), 0x9ea75c, [0x27b, 0x28f, 0x2b2]) // cx11_8: the C2/B end stages
}

/// Comparer for `ita_ser_c2b_advance_stage`: side by side on `league::CURRENT_STAGE` when no stage is created, else
/// only the original (`ita_ser_c1a_compare_advance_stage`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2B_ADVANCE_STAGE);
    ita_ser_c1a_compare_advance_stage("ita_ser_c2b_advance_stage", League(this), || o(this), || ita_ser_c2b_advance_stage(this))
}

/// Comparer for `ita_ser_c2b_create_playoff_stages`: only the original (`compare_serie_c2_playoff_stages`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_create_playoff_stages(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2B_CREATE_PLAYOFF_STAGES);
    compare_serie_c2_playoff_stages("ita_ser_c2b_create_playoff_stages", League(this), || o(this))
}

// ---------- cx11_9: the club progress of the Serie C2 groups A and B (ita_ser_c2a.cpp, ita_ser_c2b.cpp) ----------

/// The club's place forecast in Serie C2/A, the same rule as Serie C1's (`set_c1_club_progress`, checked instruction by
/// instruction, jump tables included): in the league, best and worst place become bands (2 to 5, the promotion
/// play-off: best 2, worst 5; 14 to 17, the play-out: best 14, worst 17); in the play-off, the three places + 1; in the
/// play-out, best 1 becomes 14 and 2 becomes 16; written to the club's entry in the competition statistics (current,
/// best, worst).
/// Original: `ItaSerC2a::set_club_progress` (0x6544b0, ita_ser_c2a.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx11_9 serie c2 progress");
    set_c1_club_progress(this, club, stage as u8, current as u8, best as u8, worst as u8) // cx11_9: the C2/A progress
}

/// The same rule in Serie C2/B.
/// Original: `ItaSerC2b::set_club_progress` (0x658640, ita_ser_c2b.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    set_c1_club_progress(this, club, stage as u8, current as u8, best as u8, worst as u8) // cx11_9: the C2/B progress
}

/// Comparer for `ita_ser_c2a_set_club_progress`: side by side on the 3 bytes of the club's entry
/// (`compare_c1_club_progress`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ITA_SER_C2A_SET_CLUB_PROGRESS);
    compare_c1_club_progress("ita_ser_c2a_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || ita_ser_c2a_set_club_progress(this, club, stage, current, best, worst))
}

/// Comparer for `ita_ser_c2b_set_club_progress`: the same.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ITA_SER_C2B_SET_CLUB_PROGRESS);
    compare_c1_club_progress("ita_ser_c2b_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || ita_ser_c2b_set_club_progress(this, club, stage, current, best, worst))
}

// ---------- cx11_11: the real 2001/02 Serie C2/A calendar (ita_ser_c2a.cpp) ----------

/// The 306 fixed matches of the 2001/02 Serie C2/A (day, month with 0 = January, year, home, away), with the club
/// names in the exe's `.rdata`, in the original routine's order (extracted from the disassembly and checked: the vector
/// positions go in steps of 16; the same extraction gives back `C1A_FIXTURES` exactly).
pub(crate) const SERIE_C2A_FIXTURES: [(u8, u8, u16, u32, u32); 306] = [
    (2, 8, 2001, 0x9ea744, 0x9ea750), // Cremonese × Poggibonsi
    (2, 8, 2001, 0x9ea730, 0x9ea738), // Legnano × Alessandria
    (2, 8, 2001, 0x9ea71c, 0x9ea724), // Meda × Viareggio
    (2, 8, 2001, 0x9ea704, 0x9ea710), // Montevarchi × Castelnuovo
    (2, 8, 2001, 0x9ea6f4, 0x9ea6fc), // Pavia × Prato
    (2, 8, 2001, 0x9ea6dc, 0x9ea6e8), // Pro Sesto × Biellese
    (2, 8, 2001, 0x9ea6bc, 0x9ea6cc), // Pro Vercelli × Sangiovannese
    (2, 8, 2001, 0x9ea6a8, 0x9ea6b4), // Rondinella × Novara
    (2, 8, 2001, 0x9ea690, 0x9ea69c), // Valenzana × Pro Patria
    (9, 8, 2001, 0x9ea738, 0x9ea6bc), // Alessandria × Pro Vercelli
    (9, 8, 2001, 0x9ea6e8, 0x9ea71c), // Biellese × Meda
    (9, 8, 2001, 0x9ea710, 0x9ea6a8), // Castelnuovo × Rondinella
    (9, 8, 2001, 0x9ea6b4, 0x9ea744), // Novara × Cremonese
    (9, 8, 2001, 0x9ea750, 0x9ea730), // Poggibonsi × Legnano
    (9, 8, 2001, 0x9ea6fc, 0x9ea6dc), // Prato × Pro Sesto
    (9, 8, 2001, 0x9ea69c, 0x9ea704), // Pro Patria × Montevarchi
    (9, 8, 2001, 0x9ea6cc, 0x9ea6f4), // Sangiovannese × Pavia
    (9, 8, 2001, 0x9ea724, 0x9ea690), // Viareggio × Valenzana
    (16, 8, 2001, 0x9ea710, 0x9ea69c), // Castelnuovo × Pro Patria
    (16, 8, 2001, 0x9ea744, 0x9ea6dc), // Cremonese × Pro Sesto
    (16, 8, 2001, 0x9ea730, 0x9ea6cc), // Legnano × Sangiovannese
    (16, 8, 2001, 0x9ea71c, 0x9ea738), // Meda × Alessandria
    (16, 8, 2001, 0x9ea704, 0x9ea750), // Montevarchi × Poggibonsi
    (16, 8, 2001, 0x9ea6f4, 0x9ea6e8), // Pavia × Biellese
    (16, 8, 2001, 0x9ea6bc, 0x9ea6fc), // Pro Vercelli × Prato
    (16, 8, 2001, 0x9ea6a8, 0x9ea724), // Rondinella × Viareggio
    (16, 8, 2001, 0x9ea690, 0x9ea6b4), // Valenzana × Novara
    (23, 8, 2001, 0x9ea738, 0x9ea6a8), // Alessandria × Rondinella
    (23, 8, 2001, 0x9ea6e8, 0x9ea690), // Biellese × Valenzana
    (23, 8, 2001, 0x9ea6b4, 0x9ea710), // Novara × Castelnuovo
    (23, 8, 2001, 0x9ea750, 0x9ea6bc), // Poggibonsi × Pro Vercelli
    (23, 8, 2001, 0x9ea6fc, 0x9ea730), // Prato × Legnano
    (23, 8, 2001, 0x9ea69c, 0x9ea71c), // Pro Patria × Meda
    (23, 8, 2001, 0x9ea6dc, 0x9ea6f4), // Pro Sesto × Pavia
    (23, 8, 2001, 0x9ea6cc, 0x9ea744), // Sangiovannese × Cremonese
    (23, 8, 2001, 0x9ea724, 0x9ea704), // Viareggio × Montevarchi
    (30, 8, 2001, 0x9ea710, 0x9ea71c), // Castelnuovo × Meda
    (30, 8, 2001, 0x9ea744, 0x9ea724), // Cremonese × Viareggio
    (30, 8, 2001, 0x9ea730, 0x9ea6e8), // Legnano × Biellese
    (30, 8, 2001, 0x9ea704, 0x9ea6b4), // Montevarchi × Novara
    (30, 8, 2001, 0x9ea6f4, 0x9ea750), // Pavia × Poggibonsi
    (30, 8, 2001, 0x9ea6fc, 0x9ea6cc), // Prato × Sangiovannese
    (30, 8, 2001, 0x9ea6bc, 0x9ea69c), // Pro Vercelli × Pro Patria
    (30, 8, 2001, 0x9ea6a8, 0x9ea6dc), // Rondinella × Pro Sesto
    (30, 8, 2001, 0x9ea690, 0x9ea738), // Valenzana × Alessandria
    (7, 9, 2001, 0x9ea738, 0x9ea710), // Alessandria × Castelnuovo
    (7, 9, 2001, 0x9ea6e8, 0x9ea6a8), // Biellese × Rondinella
    (7, 9, 2001, 0x9ea71c, 0x9ea704), // Meda × Montevarchi
    (7, 9, 2001, 0x9ea6f4, 0x9ea730), // Pavia × Legnano
    (7, 9, 2001, 0x9ea750, 0x9ea6fc), // Poggibonsi × Prato
    (7, 9, 2001, 0x9ea69c, 0x9ea744), // Pro Patria × Cremonese
    (7, 9, 2001, 0x9ea6dc, 0x9ea6bc), // Pro Sesto × Pro Vercelli
    (7, 9, 2001, 0x9ea6cc, 0x9ea690), // Sangiovannese × Valenzana
    (7, 9, 2001, 0x9ea724, 0x9ea6b4), // Viareggio × Novara
    (14, 9, 2001, 0x9ea710, 0x9ea6dc), // Castelnuovo × Pro Sesto
    (14, 9, 2001, 0x9ea744, 0x9ea71c), // Cremonese × Meda
    (14, 9, 2001, 0x9ea730, 0x9ea724), // Legnano × Viareggio
    (14, 9, 2001, 0x9ea704, 0x9ea6a8), // Montevarchi × Rondinella
    (14, 9, 2001, 0x9ea6b4, 0x9ea69c), // Novara × Pro Patria
    (14, 9, 2001, 0x9ea750, 0x9ea6cc), // Poggibonsi × Sangiovannese
    (14, 9, 2001, 0x9ea6fc, 0x9ea738), // Prato × Alessandria
    (14, 9, 2001, 0x9ea6bc, 0x9ea6e8), // Pro Vercelli × Biellese
    (14, 9, 2001, 0x9ea690, 0x9ea6f4), // Valenzana × Pavia
    (21, 9, 2001, 0x9ea6e8, 0x9ea750), // Biellese × Poggibonsi
    (21, 9, 2001, 0x9ea71c, 0x9ea6b4), // Meda × Novara
    (21, 9, 2001, 0x9ea6f4, 0x9ea6bc), // Pavia × Pro Vercelli
    (21, 9, 2001, 0x9ea69c, 0x9ea6fc), // Pro Patria × Prato
    (21, 9, 2001, 0x9ea6dc, 0x9ea738), // Pro Sesto × Alessandria
    (21, 9, 2001, 0x9ea6a8, 0x9ea730), // Rondinella × Legnano
    (21, 9, 2001, 0x9ea6cc, 0x9ea704), // Sangiovannese × Montevarchi
    (21, 9, 2001, 0x9ea690, 0x9ea744), // Valenzana × Cremonese
    (21, 9, 2001, 0x9ea724, 0x9ea710), // Viareggio × Castelnuovo
    (28, 9, 2001, 0x9ea738, 0x9ea6e8), // Alessandria × Biellese
    (28, 9, 2001, 0x9ea710, 0x9ea690), // Castelnuovo × Valenzana
    (28, 9, 2001, 0x9ea744, 0x9ea6a8), // Cremonese × Rondinella
    (28, 9, 2001, 0x9ea730, 0x9ea704), // Legnano × Montevarchi
    (28, 9, 2001, 0x9ea71c, 0x9ea6f4), // Meda × Pavia
    (28, 9, 2001, 0x9ea6b4, 0x9ea6fc), // Novara × Prato
    (28, 9, 2001, 0x9ea750, 0x9ea69c), // Poggibonsi × Pro Patria
    (28, 9, 2001, 0x9ea6cc, 0x9ea6dc), // Sangiovannese × Pro Sesto
    (28, 9, 2001, 0x9ea724, 0x9ea6bc), // Viareggio × Pro Vercelli
    (4, 10, 2001, 0x9ea6e8, 0x9ea6cc), // Biellese × Sangiovannese
    (4, 10, 2001, 0x9ea704, 0x9ea744), // Montevarchi × Cremonese
    (4, 10, 2001, 0x9ea6f4, 0x9ea724), // Pavia × Viareggio
    (4, 10, 2001, 0x9ea6fc, 0x9ea710), // Prato × Castelnuovo
    (4, 10, 2001, 0x9ea69c, 0x9ea738), // Pro Patria × Alessandria
    (4, 10, 2001, 0x9ea6dc, 0x9ea750), // Pro Sesto × Poggibonsi
    (4, 10, 2001, 0x9ea6bc, 0x9ea6b4), // Pro Vercelli × Novara
    (4, 10, 2001, 0x9ea6a8, 0x9ea71c), // Rondinella × Meda
    (4, 10, 2001, 0x9ea690, 0x9ea730), // Valenzana × Legnano
    (11, 10, 2001, 0x9ea738, 0x9ea750), // Alessandria × Poggibonsi
    (11, 10, 2001, 0x9ea710, 0x9ea6cc), // Castelnuovo × Sangiovannese
    (11, 10, 2001, 0x9ea744, 0x9ea6f4), // Cremonese × Pavia
    (11, 10, 2001, 0x9ea730, 0x9ea6bc), // Legnano × Pro Vercelli
    (11, 10, 2001, 0x9ea71c, 0x9ea6fc), // Meda × Prato
    (11, 10, 2001, 0x9ea704, 0x9ea690), // Montevarchi × Valenzana
    (11, 10, 2001, 0x9ea6b4, 0x9ea6dc), // Novara × Pro Sesto
    (11, 10, 2001, 0x9ea6a8, 0x9ea69c), // Rondinella × Pro Patria
    (11, 10, 2001, 0x9ea724, 0x9ea6e8), // Viareggio × Biellese
    (18, 10, 2001, 0x9ea744, 0x9ea710), // Cremonese × Castelnuovo
    (18, 10, 2001, 0x9ea6f4, 0x9ea704), // Pavia × Montevarchi
    (18, 10, 2001, 0x9ea750, 0x9ea6b4), // Poggibonsi × Novara
    (18, 10, 2001, 0x9ea6fc, 0x9ea6e8), // Prato × Biellese
    (18, 10, 2001, 0x9ea69c, 0x9ea724), // Pro Patria × Viareggio
    (18, 10, 2001, 0x9ea6dc, 0x9ea730), // Pro Sesto × Legnano
    (18, 10, 2001, 0x9ea6bc, 0x9ea71c), // Pro Vercelli × Meda
    (18, 10, 2001, 0x9ea6cc, 0x9ea738), // Sangiovannese × Alessandria
    (18, 10, 2001, 0x9ea690, 0x9ea6a8), // Valenzana × Rondinella
    (25, 10, 2001, 0x9ea738, 0x9ea6f4), // Alessandria × Pavia
    (25, 10, 2001, 0x9ea6e8, 0x9ea69c), // Biellese × Pro Patria
    (25, 10, 2001, 0x9ea710, 0x9ea750), // Castelnuovo × Poggibonsi
    (25, 10, 2001, 0x9ea730, 0x9ea744), // Legnano × Cremonese
    (25, 10, 2001, 0x9ea71c, 0x9ea690), // Meda × Valenzana
    (25, 10, 2001, 0x9ea704, 0x9ea6bc), // Montevarchi × Pro Vercelli
    (25, 10, 2001, 0x9ea6b4, 0x9ea6cc), // Novara × Sangiovannese
    (25, 10, 2001, 0x9ea6a8, 0x9ea6fc), // Rondinella × Prato
    (25, 10, 2001, 0x9ea724, 0x9ea6dc), // Viareggio × Pro Sesto
    (2, 11, 2001, 0x9ea738, 0x9ea724), // Alessandria × Viareggio
    (2, 11, 2001, 0x9ea6e8, 0x9ea6b4), // Biellese × Novara
    (2, 11, 2001, 0x9ea730, 0x9ea69c), // Legnano × Pro Patria
    (2, 11, 2001, 0x9ea6f4, 0x9ea710), // Pavia × Castelnuovo
    (2, 11, 2001, 0x9ea750, 0x9ea6a8), // Poggibonsi × Rondinella
    (2, 11, 2001, 0x9ea6fc, 0x9ea704), // Prato × Montevarchi
    (2, 11, 2001, 0x9ea6dc, 0x9ea690), // Pro Sesto × Valenzana
    (2, 11, 2001, 0x9ea6bc, 0x9ea744), // Pro Vercelli × Cremonese
    (2, 11, 2001, 0x9ea6cc, 0x9ea71c), // Sangiovannese × Meda
    (9, 11, 2001, 0x9ea710, 0x9ea730), // Castelnuovo × Legnano
    (9, 11, 2001, 0x9ea744, 0x9ea6e8), // Cremonese × Biellese
    (9, 11, 2001, 0x9ea71c, 0x9ea750), // Meda × Poggibonsi
    (9, 11, 2001, 0x9ea704, 0x9ea6dc), // Montevarchi × Pro Sesto
    (9, 11, 2001, 0x9ea6b4, 0x9ea738), // Novara × Alessandria
    (9, 11, 2001, 0x9ea69c, 0x9ea6f4), // Pro Patria × Pavia
    (9, 11, 2001, 0x9ea6a8, 0x9ea6bc), // Rondinella × Pro Vercelli
    (9, 11, 2001, 0x9ea690, 0x9ea6fc), // Valenzana × Prato
    (9, 11, 2001, 0x9ea724, 0x9ea6cc), // Viareggio × Sangiovannese
    (16, 11, 2001, 0x9ea738, 0x9ea704), // Alessandria × Montevarchi
    (16, 11, 2001, 0x9ea6e8, 0x9ea710), // Biellese × Castelnuovo
    (16, 11, 2001, 0x9ea730, 0x9ea71c), // Legnano × Meda
    (16, 11, 2001, 0x9ea6f4, 0x9ea6b4), // Pavia × Novara
    (16, 11, 2001, 0x9ea750, 0x9ea724), // Poggibonsi × Viareggio
    (16, 11, 2001, 0x9ea6fc, 0x9ea744), // Prato × Cremonese
    (16, 11, 2001, 0x9ea6dc, 0x9ea69c), // Pro Sesto × Pro Patria
    (16, 11, 2001, 0x9ea6bc, 0x9ea690), // Pro Vercelli × Valenzana
    (16, 11, 2001, 0x9ea6cc, 0x9ea6a8), // Sangiovannese × Rondinella
    (23, 11, 2001, 0x9ea710, 0x9ea6bc), // Castelnuovo × Pro Vercelli
    (23, 11, 2001, 0x9ea744, 0x9ea738), // Cremonese × Alessandria
    (23, 11, 2001, 0x9ea71c, 0x9ea6dc), // Meda × Pro Sesto
    (23, 11, 2001, 0x9ea704, 0x9ea6e8), // Montevarchi × Biellese
    (23, 11, 2001, 0x9ea6b4, 0x9ea730), // Novara × Legnano
    (23, 11, 2001, 0x9ea69c, 0x9ea6cc), // Pro Patria × Sangiovannese
    (23, 11, 2001, 0x9ea6a8, 0x9ea6f4), // Rondinella × Pavia
    (23, 11, 2001, 0x9ea690, 0x9ea750), // Valenzana × Poggibonsi
    (23, 11, 2001, 0x9ea724, 0x9ea6fc), // Viareggio × Prato
    (6, 0, 2002, 0x9ea750, 0x9ea744), // Poggibonsi × Cremonese
    (6, 0, 2002, 0x9ea738, 0x9ea730), // Alessandria × Legnano
    (6, 0, 2002, 0x9ea724, 0x9ea71c), // Viareggio × Meda
    (6, 0, 2002, 0x9ea710, 0x9ea704), // Castelnuovo × Montevarchi
    (6, 0, 2002, 0x9ea6fc, 0x9ea6f4), // Prato × Pavia
    (6, 0, 2002, 0x9ea6e8, 0x9ea6dc), // Biellese × Pro Sesto
    (6, 0, 2002, 0x9ea6cc, 0x9ea6bc), // Sangiovannese × Pro Vercelli
    (6, 0, 2002, 0x9ea6b4, 0x9ea6a8), // Novara × Rondinella
    (6, 0, 2002, 0x9ea69c, 0x9ea690), // Pro Patria × Valenzana
    (13, 0, 2002, 0x9ea6bc, 0x9ea738), // Pro Vercelli × Alessandria
    (13, 0, 2002, 0x9ea71c, 0x9ea6e8), // Meda × Biellese
    (13, 0, 2002, 0x9ea6a8, 0x9ea710), // Rondinella × Castelnuovo
    (13, 0, 2002, 0x9ea744, 0x9ea6b4), // Cremonese × Novara
    (13, 0, 2002, 0x9ea730, 0x9ea750), // Legnano × Poggibonsi
    (13, 0, 2002, 0x9ea6dc, 0x9ea6fc), // Pro Sesto × Prato
    (13, 0, 2002, 0x9ea704, 0x9ea69c), // Montevarchi × Pro Patria
    (13, 0, 2002, 0x9ea6f4, 0x9ea6cc), // Pavia × Sangiovannese
    (13, 0, 2002, 0x9ea690, 0x9ea724), // Valenzana × Viareggio
    (20, 0, 2002, 0x9ea69c, 0x9ea710), // Pro Patria × Castelnuovo
    (20, 0, 2002, 0x9ea6dc, 0x9ea744), // Pro Sesto × Cremonese
    (20, 0, 2002, 0x9ea6cc, 0x9ea730), // Sangiovannese × Legnano
    (20, 0, 2002, 0x9ea738, 0x9ea71c), // Alessandria × Meda
    (20, 0, 2002, 0x9ea750, 0x9ea704), // Poggibonsi × Montevarchi
    (20, 0, 2002, 0x9ea6e8, 0x9ea6f4), // Biellese × Pavia
    (20, 0, 2002, 0x9ea6fc, 0x9ea6bc), // Prato × Pro Vercelli
    (20, 0, 2002, 0x9ea724, 0x9ea6a8), // Viareggio × Rondinella
    (20, 0, 2002, 0x9ea6b4, 0x9ea690), // Novara × Valenzana
    (27, 0, 2002, 0x9ea6a8, 0x9ea738), // Rondinella × Alessandria
    (27, 0, 2002, 0x9ea690, 0x9ea6e8), // Valenzana × Biellese
    (27, 0, 2002, 0x9ea710, 0x9ea6b4), // Castelnuovo × Novara
    (27, 0, 2002, 0x9ea6bc, 0x9ea750), // Pro Vercelli × Poggibonsi
    (27, 0, 2002, 0x9ea730, 0x9ea6fc), // Legnano × Prato
    (27, 0, 2002, 0x9ea71c, 0x9ea69c), // Meda × Pro Patria
    (27, 0, 2002, 0x9ea6f4, 0x9ea6dc), // Pavia × Pro Sesto
    (27, 0, 2002, 0x9ea744, 0x9ea6cc), // Cremonese × Sangiovannese
    (27, 0, 2002, 0x9ea704, 0x9ea724), // Montevarchi × Viareggio
    (3, 1, 2002, 0x9ea71c, 0x9ea710), // Meda × Castelnuovo
    (3, 1, 2002, 0x9ea724, 0x9ea744), // Viareggio × Cremonese
    (3, 1, 2002, 0x9ea6e8, 0x9ea730), // Biellese × Legnano
    (3, 1, 2002, 0x9ea6b4, 0x9ea704), // Novara × Montevarchi
    (3, 1, 2002, 0x9ea750, 0x9ea6f4), // Poggibonsi × Pavia
    (3, 1, 2002, 0x9ea6cc, 0x9ea6fc), // Sangiovannese × Prato
    (3, 1, 2002, 0x9ea69c, 0x9ea6bc), // Pro Patria × Pro Vercelli
    (3, 1, 2002, 0x9ea6dc, 0x9ea6a8), // Pro Sesto × Rondinella
    (3, 1, 2002, 0x9ea738, 0x9ea690), // Alessandria × Valenzana
    (10, 1, 2002, 0x9ea710, 0x9ea738), // Castelnuovo × Alessandria
    (10, 1, 2002, 0x9ea6a8, 0x9ea6e8), // Rondinella × Biellese
    (10, 1, 2002, 0x9ea704, 0x9ea71c), // Montevarchi × Meda
    (10, 1, 2002, 0x9ea730, 0x9ea6f4), // Legnano × Pavia
    (10, 1, 2002, 0x9ea6fc, 0x9ea750), // Prato × Poggibonsi
    (10, 1, 2002, 0x9ea744, 0x9ea69c), // Cremonese × Pro Patria
    (10, 1, 2002, 0x9ea6bc, 0x9ea6dc), // Pro Vercelli × Pro Sesto
    (10, 1, 2002, 0x9ea690, 0x9ea6cc), // Valenzana × Sangiovannese
    (10, 1, 2002, 0x9ea6b4, 0x9ea724), // Novara × Viareggio
    (17, 1, 2002, 0x9ea6dc, 0x9ea710), // Pro Sesto × Castelnuovo
    (17, 1, 2002, 0x9ea71c, 0x9ea744), // Meda × Cremonese
    (17, 1, 2002, 0x9ea724, 0x9ea730), // Viareggio × Legnano
    (17, 1, 2002, 0x9ea6a8, 0x9ea704), // Rondinella × Montevarchi
    (17, 1, 2002, 0x9ea69c, 0x9ea6b4), // Pro Patria × Novara
    (17, 1, 2002, 0x9ea6cc, 0x9ea750), // Sangiovannese × Poggibonsi
    (17, 1, 2002, 0x9ea738, 0x9ea6fc), // Alessandria × Prato
    (17, 1, 2002, 0x9ea6e8, 0x9ea6bc), // Biellese × Pro Vercelli
    (17, 1, 2002, 0x9ea6f4, 0x9ea690), // Pavia × Valenzana
    (24, 1, 2002, 0x9ea750, 0x9ea6e8), // Poggibonsi × Biellese
    (24, 1, 2002, 0x9ea6b4, 0x9ea71c), // Novara × Meda
    (24, 1, 2002, 0x9ea6bc, 0x9ea6f4), // Pro Vercelli × Pavia
    (24, 1, 2002, 0x9ea6fc, 0x9ea69c), // Prato × Pro Patria
    (24, 1, 2002, 0x9ea738, 0x9ea6dc), // Alessandria × Pro Sesto
    (24, 1, 2002, 0x9ea730, 0x9ea6a8), // Legnano × Rondinella
    (24, 1, 2002, 0x9ea704, 0x9ea6cc), // Montevarchi × Sangiovannese
    (24, 1, 2002, 0x9ea744, 0x9ea690), // Cremonese × Valenzana
    (24, 1, 2002, 0x9ea710, 0x9ea724), // Castelnuovo × Viareggio
    (3, 2, 2002, 0x9ea6e8, 0x9ea738), // Biellese × Alessandria
    (3, 2, 2002, 0x9ea690, 0x9ea710), // Valenzana × Castelnuovo
    (3, 2, 2002, 0x9ea6a8, 0x9ea744), // Rondinella × Cremonese
    (3, 2, 2002, 0x9ea704, 0x9ea730), // Montevarchi × Legnano
    (3, 2, 2002, 0x9ea6f4, 0x9ea71c), // Pavia × Meda
    (3, 2, 2002, 0x9ea6fc, 0x9ea6b4), // Prato × Novara
    (3, 2, 2002, 0x9ea69c, 0x9ea750), // Pro Patria × Poggibonsi
    (3, 2, 2002, 0x9ea6dc, 0x9ea6cc), // Pro Sesto × Sangiovannese
    (3, 2, 2002, 0x9ea6bc, 0x9ea724), // Pro Vercelli × Viareggio
    (10, 2, 2002, 0x9ea6cc, 0x9ea6e8), // Sangiovannese × Biellese
    (10, 2, 2002, 0x9ea744, 0x9ea704), // Cremonese × Montevarchi
    (10, 2, 2002, 0x9ea724, 0x9ea6f4), // Viareggio × Pavia
    (10, 2, 2002, 0x9ea710, 0x9ea6fc), // Castelnuovo × Prato
    (10, 2, 2002, 0x9ea738, 0x9ea69c), // Alessandria × Pro Patria
    (10, 2, 2002, 0x9ea750, 0x9ea6dc), // Poggibonsi × Pro Sesto
    (10, 2, 2002, 0x9ea6b4, 0x9ea6bc), // Novara × Pro Vercelli
    (10, 2, 2002, 0x9ea71c, 0x9ea6a8), // Meda × Rondinella
    (10, 2, 2002, 0x9ea730, 0x9ea690), // Legnano × Valenzana
    (24, 2, 2002, 0x9ea750, 0x9ea738), // Poggibonsi × Alessandria
    (24, 2, 2002, 0x9ea6cc, 0x9ea710), // Sangiovannese × Castelnuovo
    (24, 2, 2002, 0x9ea6f4, 0x9ea744), // Pavia × Cremonese
    (24, 2, 2002, 0x9ea6bc, 0x9ea730), // Pro Vercelli × Legnano
    (24, 2, 2002, 0x9ea6fc, 0x9ea71c), // Prato × Meda
    (24, 2, 2002, 0x9ea690, 0x9ea704), // Valenzana × Montevarchi
    (24, 2, 2002, 0x9ea6dc, 0x9ea6b4), // Pro Sesto × Novara
    (24, 2, 2002, 0x9ea69c, 0x9ea6a8), // Pro Patria × Rondinella
    (24, 2, 2002, 0x9ea6e8, 0x9ea724), // Biellese × Viareggio
    (30, 2, 2002, 0x9ea710, 0x9ea744), // Castelnuovo × Cremonese
    (30, 2, 2002, 0x9ea704, 0x9ea6f4), // Montevarchi × Pavia
    (30, 2, 2002, 0x9ea6b4, 0x9ea750), // Novara × Poggibonsi
    (30, 2, 2002, 0x9ea6e8, 0x9ea6fc), // Biellese × Prato
    (30, 2, 2002, 0x9ea724, 0x9ea69c), // Viareggio × Pro Patria
    (30, 2, 2002, 0x9ea730, 0x9ea6dc), // Legnano × Pro Sesto
    (30, 2, 2002, 0x9ea71c, 0x9ea6bc), // Meda × Pro Vercelli
    (30, 2, 2002, 0x9ea738, 0x9ea6cc), // Alessandria × Sangiovannese
    (30, 2, 2002, 0x9ea6a8, 0x9ea690), // Rondinella × Valenzana
    (7, 3, 2002, 0x9ea6f4, 0x9ea738), // Pavia × Alessandria
    (7, 3, 2002, 0x9ea69c, 0x9ea6e8), // Pro Patria × Biellese
    (7, 3, 2002, 0x9ea750, 0x9ea710), // Poggibonsi × Castelnuovo
    (7, 3, 2002, 0x9ea744, 0x9ea730), // Cremonese × Legnano
    (7, 3, 2002, 0x9ea690, 0x9ea71c), // Valenzana × Meda
    (7, 3, 2002, 0x9ea6bc, 0x9ea704), // Pro Vercelli × Montevarchi
    (7, 3, 2002, 0x9ea6cc, 0x9ea6b4), // Sangiovannese × Novara
    (7, 3, 2002, 0x9ea6fc, 0x9ea6a8), // Prato × Rondinella
    (7, 3, 2002, 0x9ea6dc, 0x9ea724), // Pro Sesto × Viareggio
    (14, 3, 2002, 0x9ea724, 0x9ea738), // Viareggio × Alessandria
    (14, 3, 2002, 0x9ea6b4, 0x9ea6e8), // Novara × Biellese
    (14, 3, 2002, 0x9ea69c, 0x9ea730), // Pro Patria × Legnano
    (14, 3, 2002, 0x9ea710, 0x9ea6f4), // Castelnuovo × Pavia
    (14, 3, 2002, 0x9ea6a8, 0x9ea750), // Rondinella × Poggibonsi
    (14, 3, 2002, 0x9ea704, 0x9ea6fc), // Montevarchi × Prato
    (14, 3, 2002, 0x9ea690, 0x9ea6dc), // Valenzana × Pro Sesto
    (14, 3, 2002, 0x9ea744, 0x9ea6bc), // Cremonese × Pro Vercelli
    (14, 3, 2002, 0x9ea71c, 0x9ea6cc), // Meda × Sangiovannese
    (21, 3, 2002, 0x9ea730, 0x9ea710), // Legnano × Castelnuovo
    (21, 3, 2002, 0x9ea6e8, 0x9ea744), // Biellese × Cremonese
    (21, 3, 2002, 0x9ea750, 0x9ea71c), // Poggibonsi × Meda
    (21, 3, 2002, 0x9ea6dc, 0x9ea704), // Pro Sesto × Montevarchi
    (21, 3, 2002, 0x9ea738, 0x9ea6b4), // Alessandria × Novara
    (21, 3, 2002, 0x9ea6f4, 0x9ea69c), // Pavia × Pro Patria
    (21, 3, 2002, 0x9ea6bc, 0x9ea6a8), // Pro Vercelli × Rondinella
    (21, 3, 2002, 0x9ea6fc, 0x9ea690), // Prato × Valenzana
    (21, 3, 2002, 0x9ea6cc, 0x9ea724), // Sangiovannese × Viareggio
    (28, 3, 2002, 0x9ea704, 0x9ea738), // Montevarchi × Alessandria
    (28, 3, 2002, 0x9ea710, 0x9ea6e8), // Castelnuovo × Biellese
    (28, 3, 2002, 0x9ea71c, 0x9ea730), // Meda × Legnano
    (28, 3, 2002, 0x9ea6b4, 0x9ea6f4), // Novara × Pavia
    (28, 3, 2002, 0x9ea724, 0x9ea750), // Viareggio × Poggibonsi
    (28, 3, 2002, 0x9ea744, 0x9ea6fc), // Cremonese × Prato
    (28, 3, 2002, 0x9ea69c, 0x9ea6dc), // Pro Patria × Pro Sesto
    (28, 3, 2002, 0x9ea690, 0x9ea6bc), // Valenzana × Pro Vercelli
    (28, 3, 2002, 0x9ea6a8, 0x9ea6cc), // Rondinella × Sangiovannese
    (5, 4, 2002, 0x9ea6bc, 0x9ea710), // Pro Vercelli × Castelnuovo
    (5, 4, 2002, 0x9ea738, 0x9ea744), // Alessandria × Cremonese
    (5, 4, 2002, 0x9ea6dc, 0x9ea71c), // Pro Sesto × Meda
    (5, 4, 2002, 0x9ea6e8, 0x9ea704), // Biellese × Montevarchi
    (5, 4, 2002, 0x9ea730, 0x9ea6b4), // Legnano × Novara
    (5, 4, 2002, 0x9ea6cc, 0x9ea69c), // Sangiovannese × Pro Patria
    (5, 4, 2002, 0x9ea6f4, 0x9ea6a8), // Pavia × Rondinella
    (5, 4, 2002, 0x9ea750, 0x9ea690), // Poggibonsi × Valenzana
    (5, 4, 2002, 0x9ea6fc, 0x9ea724), // Prato × Viareggio
];

/// The 2001/02 Serie C2/A: the 306 matches (34 rounds of 9) fixed by club name (`set_up_fixed_fixtures_body`, Serie
/// C1's body, checked instruction by instruction: only the table, the source file and the box line 0x3ce change); with a
/// name missing from the database the list is dropped and the league draws its schedule.
/// Original: `ItaSerC2a::set_up_fixed_fixtures` (0x6545c0, ita_ser_c2a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2a_set_up_fixed_fixtures(this: usize) {
    covered!("cx11_11 serie c2 fixed calendar");
    set_up_fixed_fixtures_body(League(this), &SERIE_C2A_FIXTURES, 0x9ea654, 0x3ce)
}

/// Comparer for `ita_ser_c2a_set_up_fixed_fixtures`: only the original runs (it allocates); afterwards the list is either dropped or has every
/// fixture with both clubs found (`fra_first_compare_fixed_fixtures`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2a_set_up_fixed_fixtures(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2A_SET_UP_FIXED_FIXTURES);
    fra_first_compare_fixed_fixtures("ita_ser_c2a_set_up_fixed_fixtures", League(this), || o(this))
}

// ---------- cx11_12: the real 2001/02 Serie C2/B calendar (ita_ser_c2b.cpp) ----------

/// The 306 fixed matches of the 2001/02 Serie C2/B (day, month with 0 = January, year, home, away), with the club
/// names in the exe's `.rdata`, in the original routine's order (extracted from the disassembly and checked: the vector
/// positions go in steps of 16; the same extraction gives back `C1A_FIXTURES` exactly).
pub(crate) const SERIE_C2B_FIXTURES: [(u8, u8, u16, u32, u32); 306] = [
    (2, 8, 2001, 0x9ea82c, 0x9ea834), // Gubbio × Trento
    (2, 8, 2001, 0x9ea818, 0x9ea820), // Imolese × Fiorenzuola
    (2, 8, 2001, 0x9ea804, 0x9ea80c), // Mantova × Brescello
    (2, 8, 2001, 0x9ea7fc, 0x9d9860), // Mestre × San Marino
    (2, 8, 2001, 0x9ea7ec, 0x9ea7f4), // Rimini × Gualdo
    (2, 8, 2001, 0x9ea7d4, 0x9ea7e4), // Sambenedettese × Teramo
    (2, 8, 2001, 0x9ea7bc, 0x9ea7c8), // Sassuolo × Montichiari
    (2, 8, 2001, 0x9ea7a8, 0x9ea7b4), // Alto Adige × Poggese
    (2, 8, 2001, 0x9ea798, 0x9ea7a0), // Thiene × Faenza
    (9, 8, 2001, 0x9ea80c, 0x9ea7d4), // Brescello × Sambenedettese
    (9, 8, 2001, 0x9ea7a0, 0x9ea804), // Faenza × Mantova
    (9, 8, 2001, 0x9ea820, 0x9ea7ec), // Fiorenzuola × Rimini
    (9, 8, 2001, 0x9ea7f4, 0x9ea82c), // Gualdo × Gubbio
    (9, 8, 2001, 0x9ea7c8, 0x9ea7fc), // Montichiari × Mestre
    (9, 8, 2001, 0x9ea7b4, 0x9ea818), // Poggese × Imolese
    (9, 8, 2001, 0x9d9860, 0x9ea7bc), // San Marino × Sassuolo
    (9, 8, 2001, 0x9ea7e4, 0x9ea798), // Teramo × Thiene
    (9, 8, 2001, 0x9ea834, 0x9ea7a8), // Trento × Alto Adige
    (16, 8, 2001, 0x9ea82c, 0x9ea7a0), // Gubbio × Faenza
    (16, 8, 2001, 0x9ea818, 0x9ea7ec), // Imolese × Rimini
    (16, 8, 2001, 0x9ea804, 0x9ea7e4), // Mantova × Teramo
    (16, 8, 2001, 0x9ea7fc, 0x9ea80c), // Mestre × Brescello
    (16, 8, 2001, 0x9ea7d4, 0x9ea7b4), // Sambenedettese × Poggese
    (16, 8, 2001, 0x9d9860, 0x9ea7f4), // San Marino × Gualdo
    (16, 8, 2001, 0x9ea7bc, 0x9ea820), // Sassuolo × Fiorenzuola
    (16, 8, 2001, 0x9ea7a8, 0x9ea7c8), // Alto Adige × Montichiari
    (16, 8, 2001, 0x9ea798, 0x9ea834), // Thiene × Trento
    (23, 8, 2001, 0x9ea80c, 0x9ea798), // Brescello × Thiene
    (23, 8, 2001, 0x9ea7a0, 0x9d9860), // Faenza × San Marino
    (23, 8, 2001, 0x9ea820, 0x9ea7a8), // Fiorenzuola × Alto Adige
    (23, 8, 2001, 0x9ea7f4, 0x9ea7d4), // Gualdo × Sambenedettese
    (23, 8, 2001, 0x9ea7c8, 0x9ea804), // Montichiari × Mantova
    (23, 8, 2001, 0x9ea7b4, 0x9ea82c), // Poggese × Gubbio
    (23, 8, 2001, 0x9ea7ec, 0x9ea7bc), // Rimini × Sassuolo
    (23, 8, 2001, 0x9ea7e4, 0x9ea7fc), // Teramo × Mestre
    (23, 8, 2001, 0x9ea834, 0x9ea818), // Trento × Imolese
    (30, 8, 2001, 0x9ea7a0, 0x9ea7f4), // Faenza × Gualdo
    (30, 8, 2001, 0x9ea820, 0x9ea7e4), // Fiorenzuola × Teramo
    (30, 8, 2001, 0x9ea82c, 0x9ea7c8), // Gubbio × Montichiari
    (30, 8, 2001, 0x9ea7b4, 0x9ea80c), // Poggese × Brescello
    (30, 8, 2001, 0x9d9860, 0x9ea7d4), // San Marino × Sambenedettese
    (30, 8, 2001, 0x9ea7bc, 0x9ea818), // Sassuolo × Imolese
    (30, 8, 2001, 0x9ea7a8, 0x9ea7ec), // Alto Adige × Rimini
    (30, 8, 2001, 0x9ea798, 0x9ea804), // Thiene × Mantova
    (30, 8, 2001, 0x9ea834, 0x9ea7fc), // Trento × Mestre
    (7, 9, 2001, 0x9ea80c, 0x9ea7a0), // Brescello × Faenza
    (7, 9, 2001, 0x9ea7f4, 0x9ea834), // Gualdo × Trento
    (7, 9, 2001, 0x9ea818, 0x9ea7a8), // Imolese × Alto Adige
    (7, 9, 2001, 0x9ea804, 0x9d9860), // Mantova × San Marino
    (7, 9, 2001, 0x9ea7fc, 0x9ea82c), // Mestre × Gubbio
    (7, 9, 2001, 0x9ea7c8, 0x9ea820), // Montichiari × Fiorenzuola
    (7, 9, 2001, 0x9ea7ec, 0x9ea7b4), // Rimini × Poggese
    (7, 9, 2001, 0x9ea7d4, 0x9ea798), // Sambenedettese × Thiene
    (7, 9, 2001, 0x9ea7e4, 0x9ea7bc), // Teramo × Sassuolo
    (14, 9, 2001, 0x9ea7a0, 0x9ea7d4), // Faenza × Sambenedettese
    (14, 9, 2001, 0x9ea820, 0x9ea804), // Fiorenzuola × Mantova
    (14, 9, 2001, 0x9ea7f4, 0x9ea7fc), // Gualdo × Mestre
    (14, 9, 2001, 0x9ea82c, 0x9ea7ec), // Gubbio × Rimini
    (14, 9, 2001, 0x9ea7b4, 0x9ea7bc), // Poggese × Sassuolo
    (14, 9, 2001, 0x9d9860, 0x9ea80c), // San Marino × Brescello
    (14, 9, 2001, 0x9ea7a8, 0x9ea7e4), // Alto Adige × Teramo
    (14, 9, 2001, 0x9ea798, 0x9ea818), // Thiene × Imolese
    (14, 9, 2001, 0x9ea834, 0x9ea7c8), // Trento × Montichiari
    (21, 9, 2001, 0x9ea80c, 0x9ea7c8), // Brescello × Montichiari
    (21, 9, 2001, 0x9ea818, 0x9ea82c), // Imolese × Gubbio
    (21, 9, 2001, 0x9ea804, 0x9ea7f4), // Mantova × Gualdo
    (21, 9, 2001, 0x9ea7fc, 0x9ea7a0), // Mestre × Faenza
    (21, 9, 2001, 0x9ea7ec, 0x9d9860), // Rimini × San Marino
    (21, 9, 2001, 0x9ea7d4, 0x9ea7a8), // Sambenedettese × Alto Adige
    (21, 9, 2001, 0x9ea7bc, 0x9ea834), // Sassuolo × Trento
    (21, 9, 2001, 0x9ea7e4, 0x9ea7b4), // Teramo × Poggese
    (21, 9, 2001, 0x9ea798, 0x9ea820), // Thiene × Fiorenzuola
    (28, 9, 2001, 0x9ea7a0, 0x9ea7ec), // Faenza × Rimini
    (28, 9, 2001, 0x9ea7f4, 0x9ea80c), // Gualdo × Brescello
    (28, 9, 2001, 0x9ea82c, 0x9ea7bc), // Gubbio × Sassuolo
    (28, 9, 2001, 0x9ea7c8, 0x9ea7e4), // Montichiari × Teramo
    (28, 9, 2001, 0x9ea7b4, 0x9ea804), // Poggese × Mantova
    (28, 9, 2001, 0x9ea7d4, 0x9ea818), // Sambenedettese × Imolese
    (28, 9, 2001, 0x9d9860, 0x9ea798), // San Marino × Thiene
    (28, 9, 2001, 0x9ea7a8, 0x9ea7fc), // Alto Adige × Mestre
    (28, 9, 2001, 0x9ea834, 0x9ea820), // Trento × Fiorenzuola
    (4, 10, 2001, 0x9ea80c, 0x9ea7a8), // Brescello × Alto Adige
    (4, 10, 2001, 0x9ea820, 0x9ea7b4), // Fiorenzuola × Poggese
    (4, 10, 2001, 0x9ea818, 0x9ea7c8), // Imolese × Montichiari
    (4, 10, 2001, 0x9ea804, 0x9ea82c), // Mantova × Gubbio
    (4, 10, 2001, 0x9ea7fc, 0x9ea7d4), // Mestre × Sambenedettese
    (4, 10, 2001, 0x9ea7ec, 0x9ea834), // Rimini × Trento
    (4, 10, 2001, 0x9ea7bc, 0x9ea7a0), // Sassuolo × Faenza
    (4, 10, 2001, 0x9ea7e4, 0x9d9860), // Teramo × San Marino
    (4, 10, 2001, 0x9ea798, 0x9ea7f4), // Thiene × Gualdo
    (11, 10, 2001, 0x9ea7a0, 0x9ea7e4), // Faenza × Teramo
    (11, 10, 2001, 0x9ea7f4, 0x9ea820), // Gualdo × Fiorenzuola
    (11, 10, 2001, 0x9ea82c, 0x9ea80c), // Gubbio × Brescello
    (11, 10, 2001, 0x9ea7fc, 0x9ea7ec), // Mestre × Rimini
    (11, 10, 2001, 0x9ea7c8, 0x9ea798), // Montichiari × Thiene
    (11, 10, 2001, 0x9ea7b4, 0x9ea834), // Poggese × Trento
    (11, 10, 2001, 0x9ea7d4, 0x9ea804), // Sambenedettese × Mantova
    (11, 10, 2001, 0x9d9860, 0x9ea818), // San Marino × Imolese
    (11, 10, 2001, 0x9ea7a8, 0x9ea7bc), // Alto Adige × Sassuolo
    (18, 10, 2001, 0x9ea820, 0x9ea7d4), // Fiorenzuola × Sambenedettese
    (18, 10, 2001, 0x9ea818, 0x9ea7a0), // Imolese × Faenza
    (18, 10, 2001, 0x9ea804, 0x9ea7fc), // Mantova × Mestre
    (18, 10, 2001, 0x9ea7ec, 0x9ea7c8), // Rimini × Montichiari
    (18, 10, 2001, 0x9ea7bc, 0x9ea7f4), // Sassuolo × Gualdo
    (18, 10, 2001, 0x9ea7a8, 0x9ea82c), // Alto Adige × Gubbio
    (18, 10, 2001, 0x9ea7e4, 0x9ea80c), // Teramo × Brescello
    (18, 10, 2001, 0x9ea798, 0x9ea7b4), // Thiene × Poggese
    (18, 10, 2001, 0x9ea834, 0x9d9860), // Trento × San Marino
    (25, 10, 2001, 0x9ea80c, 0x9ea7bc), // Brescello × Sassuolo
    (25, 10, 2001, 0x9ea7a0, 0x9ea834), // Faenza × Trento
    (25, 10, 2001, 0x9ea7f4, 0x9ea7e4), // Gualdo × Teramo
    (25, 10, 2001, 0x9ea82c, 0x9ea820), // Gubbio × Fiorenzuola
    (25, 10, 2001, 0x9ea804, 0x9ea818), // Mantova × Imolese
    (25, 10, 2001, 0x9ea7fc, 0x9ea798), // Mestre × Thiene
    (25, 10, 2001, 0x9ea7c8, 0x9ea7b4), // Montichiari × Poggese
    (25, 10, 2001, 0x9ea7d4, 0x9ea7ec), // Sambenedettese × Rimini
    (25, 10, 2001, 0x9d9860, 0x9ea7a8), // San Marino × Alto Adige
    (2, 11, 2001, 0x9ea820, 0x9ea80c), // Fiorenzuola × Brescello
    (2, 11, 2001, 0x9ea82c, 0x9ea7e4), // Gubbio × Teramo
    (2, 11, 2001, 0x9ea818, 0x9ea7fc), // Imolese × Mestre
    (2, 11, 2001, 0x9ea7c8, 0x9ea7a0), // Montichiari × Faenza
    (2, 11, 2001, 0x9ea7b4, 0x9d9860), // Poggese × San Marino
    (2, 11, 2001, 0x9ea7ec, 0x9ea798), // Rimini × Thiene
    (2, 11, 2001, 0x9ea7bc, 0x9ea804), // Sassuolo × Mantova
    (2, 11, 2001, 0x9ea7a8, 0x9ea7f4), // Alto Adige × Gualdo
    (2, 11, 2001, 0x9ea834, 0x9ea7d4), // Trento × Sambenedettese
    (9, 11, 2001, 0x9ea80c, 0x9ea834), // Brescello × Trento
    (9, 11, 2001, 0x9ea7a0, 0x9ea7a8), // Faenza × Alto Adige
    (9, 11, 2001, 0x9ea7f4, 0x9ea7c8), // Gualdo × Montichiari
    (9, 11, 2001, 0x9ea804, 0x9ea7ec), // Mantova × Rimini
    (9, 11, 2001, 0x9ea7fc, 0x9ea7b4), // Mestre × Poggese
    (9, 11, 2001, 0x9ea7d4, 0x9ea82c), // Sambenedettese × Gubbio
    (9, 11, 2001, 0x9d9860, 0x9ea820), // San Marino × Fiorenzuola
    (9, 11, 2001, 0x9ea7e4, 0x9ea818), // Teramo × Imolese
    (9, 11, 2001, 0x9ea798, 0x9ea7bc), // Thiene × Sassuolo
    (16, 11, 2001, 0x9ea820, 0x9ea7a0), // Fiorenzuola × Faenza
    (16, 11, 2001, 0x9ea82c, 0x9d9860), // Gubbio × San Marino
    (16, 11, 2001, 0x9ea818, 0x9ea80c), // Imolese × Brescello
    (16, 11, 2001, 0x9ea7c8, 0x9ea7d4), // Montichiari × Sambenedettese
    (16, 11, 2001, 0x9ea7b4, 0x9ea7f4), // Poggese × Gualdo
    (16, 11, 2001, 0x9ea7ec, 0x9ea7e4), // Rimini × Teramo
    (16, 11, 2001, 0x9ea7bc, 0x9ea7fc), // Sassuolo × Mestre
    (16, 11, 2001, 0x9ea7a8, 0x9ea798), // Alto Adige × Thiene
    (16, 11, 2001, 0x9ea834, 0x9ea804), // Trento × Mantova
    (23, 11, 2001, 0x9ea80c, 0x9ea7ec), // Brescello × Rimini
    (23, 11, 2001, 0x9ea7a0, 0x9ea7b4), // Faenza × Poggese
    (23, 11, 2001, 0x9ea7f4, 0x9ea818), // Gualdo × Imolese
    (23, 11, 2001, 0x9ea804, 0x9ea7a8), // Mantova × Alto Adige
    (23, 11, 2001, 0x9ea7fc, 0x9ea820), // Mestre × Fiorenzuola
    (23, 11, 2001, 0x9ea7d4, 0x9ea7bc), // Sambenedettese × Sassuolo
    (23, 11, 2001, 0x9d9860, 0x9ea7c8), // San Marino × Montichiari
    (23, 11, 2001, 0x9ea7e4, 0x9ea834), // Teramo × Trento
    (23, 11, 2001, 0x9ea798, 0x9ea82c), // Thiene × Gubbio
    (6, 0, 2002, 0x9ea834, 0x9ea82c), // Trento × Gubbio
    (6, 0, 2002, 0x9ea820, 0x9ea818), // Fiorenzuola × Imolese
    (6, 0, 2002, 0x9ea80c, 0x9ea804), // Brescello × Mantova
    (6, 0, 2002, 0x9d9860, 0x9ea7fc), // San Marino × Mestre
    (6, 0, 2002, 0x9ea7f4, 0x9ea7ec), // Gualdo × Rimini
    (6, 0, 2002, 0x9ea7e4, 0x9ea7d4), // Teramo × Sambenedettese
    (6, 0, 2002, 0x9ea7c8, 0x9ea7bc), // Montichiari × Sassuolo
    (6, 0, 2002, 0x9ea7b4, 0x9ea7a8), // Poggese × Alto Adige
    (6, 0, 2002, 0x9ea7a0, 0x9ea798), // Faenza × Thiene
    (13, 0, 2002, 0x9ea7d4, 0x9ea80c), // Sambenedettese × Brescello
    (13, 0, 2002, 0x9ea804, 0x9ea7a0), // Mantova × Faenza
    (13, 0, 2002, 0x9ea7ec, 0x9ea820), // Rimini × Fiorenzuola
    (13, 0, 2002, 0x9ea82c, 0x9ea7f4), // Gubbio × Gualdo
    (13, 0, 2002, 0x9ea7fc, 0x9ea7c8), // Mestre × Montichiari
    (13, 0, 2002, 0x9ea818, 0x9ea7b4), // Imolese × Poggese
    (13, 0, 2002, 0x9ea7bc, 0x9d9860), // Sassuolo × San Marino
    (13, 0, 2002, 0x9ea798, 0x9ea7e4), // Thiene × Teramo
    (13, 0, 2002, 0x9ea7a8, 0x9ea834), // Alto Adige × Trento
    (20, 0, 2002, 0x9ea7a0, 0x9ea82c), // Faenza × Gubbio
    (20, 0, 2002, 0x9ea7ec, 0x9ea818), // Rimini × Imolese
    (20, 0, 2002, 0x9ea7e4, 0x9ea804), // Teramo × Mantova
    (20, 0, 2002, 0x9ea80c, 0x9ea7fc), // Brescello × Mestre
    (20, 0, 2002, 0x9ea7b4, 0x9ea7d4), // Poggese × Sambenedettese
    (20, 0, 2002, 0x9ea7f4, 0x9d9860), // Gualdo × San Marino
    (20, 0, 2002, 0x9ea820, 0x9ea7bc), // Fiorenzuola × Sassuolo
    (20, 0, 2002, 0x9ea7c8, 0x9ea7a8), // Montichiari × Alto Adige
    (20, 0, 2002, 0x9ea834, 0x9ea798), // Trento × Thiene
    (27, 0, 2002, 0x9ea798, 0x9ea80c), // Thiene × Brescello
    (27, 0, 2002, 0x9d9860, 0x9ea7a0), // San Marino × Faenza
    (27, 0, 2002, 0x9ea7a8, 0x9ea820), // Alto Adige × Fiorenzuola
    (27, 0, 2002, 0x9ea7d4, 0x9ea7f4), // Sambenedettese × Gualdo
    (27, 0, 2002, 0x9ea804, 0x9ea7c8), // Mantova × Montichiari
    (27, 0, 2002, 0x9ea82c, 0x9ea7b4), // Gubbio × Poggese
    (27, 0, 2002, 0x9ea7bc, 0x9ea7ec), // Sassuolo × Rimini
    (27, 0, 2002, 0x9ea7fc, 0x9ea7e4), // Mestre × Teramo
    (27, 0, 2002, 0x9ea818, 0x9ea834), // Imolese × Trento
    (3, 1, 2002, 0x9ea7f4, 0x9ea7a0), // Gualdo × Faenza
    (3, 1, 2002, 0x9ea7e4, 0x9ea820), // Teramo × Fiorenzuola
    (3, 1, 2002, 0x9ea7c8, 0x9ea82c), // Montichiari × Gubbio
    (3, 1, 2002, 0x9ea80c, 0x9ea7b4), // Brescello × Poggese
    (3, 1, 2002, 0x9ea7d4, 0x9d9860), // Sambenedettese × San Marino
    (3, 1, 2002, 0x9ea818, 0x9ea7bc), // Imolese × Sassuolo
    (3, 1, 2002, 0x9ea7ec, 0x9ea7a8), // Rimini × Alto Adige
    (3, 1, 2002, 0x9ea804, 0x9ea798), // Mantova × Thiene
    (3, 1, 2002, 0x9ea7fc, 0x9ea834), // Mestre × Trento
    (10, 1, 2002, 0x9ea7a0, 0x9ea80c), // Faenza × Brescello
    (10, 1, 2002, 0x9ea834, 0x9ea7f4), // Trento × Gualdo
    (10, 1, 2002, 0x9ea7a8, 0x9ea818), // Alto Adige × Imolese
    (10, 1, 2002, 0x9d9860, 0x9ea804), // San Marino × Mantova
    (10, 1, 2002, 0x9ea82c, 0x9ea7fc), // Gubbio × Mestre
    (10, 1, 2002, 0x9ea820, 0x9ea7c8), // Fiorenzuola × Montichiari
    (10, 1, 2002, 0x9ea7b4, 0x9ea7ec), // Poggese × Rimini
    (10, 1, 2002, 0x9ea798, 0x9ea7d4), // Thiene × Sambenedettese
    (10, 1, 2002, 0x9ea7bc, 0x9ea7e4), // Sassuolo × Teramo
    (17, 1, 2002, 0x9ea7d4, 0x9ea7a0), // Sambenedettese × Faenza
    (17, 1, 2002, 0x9ea804, 0x9ea820), // Mantova × Fiorenzuola
    (17, 1, 2002, 0x9ea7fc, 0x9ea7f4), // Mestre × Gualdo
    (17, 1, 2002, 0x9ea7ec, 0x9ea82c), // Rimini × Gubbio
    (17, 1, 2002, 0x9ea7bc, 0x9ea7b4), // Sassuolo × Poggese
    (17, 1, 2002, 0x9ea80c, 0x9d9860), // Brescello × San Marino
    (17, 1, 2002, 0x9ea7e4, 0x9ea7a8), // Teramo × Alto Adige
    (17, 1, 2002, 0x9ea818, 0x9ea798), // Imolese × Thiene
    (17, 1, 2002, 0x9ea7c8, 0x9ea834), // Montichiari × Trento
    (24, 1, 2002, 0x9ea7c8, 0x9ea80c), // Montichiari × Brescello
    (24, 1, 2002, 0x9ea82c, 0x9ea818), // Gubbio × Imolese
    (24, 1, 2002, 0x9ea7f4, 0x9ea804), // Gualdo × Mantova
    (24, 1, 2002, 0x9ea7a0, 0x9ea7fc), // Faenza × Mestre
    (24, 1, 2002, 0x9d9860, 0x9ea7ec), // San Marino × Rimini
    (24, 1, 2002, 0x9ea7a8, 0x9ea7d4), // Alto Adige × Sambenedettese
    (24, 1, 2002, 0x9ea834, 0x9ea7bc), // Trento × Sassuolo
    (24, 1, 2002, 0x9ea7b4, 0x9ea7e4), // Poggese × Teramo
    (24, 1, 2002, 0x9ea820, 0x9ea798), // Fiorenzuola × Thiene
    (3, 2, 2002, 0x9ea7ec, 0x9ea7a0), // Rimini × Faenza
    (3, 2, 2002, 0x9ea80c, 0x9ea7f4), // Brescello × Gualdo
    (3, 2, 2002, 0x9ea7bc, 0x9ea82c), // Sassuolo × Gubbio
    (3, 2, 2002, 0x9ea7e4, 0x9ea7c8), // Teramo × Montichiari
    (3, 2, 2002, 0x9ea804, 0x9ea7b4), // Mantova × Poggese
    (3, 2, 2002, 0x9ea818, 0x9ea7d4), // Imolese × Sambenedettese
    (3, 2, 2002, 0x9ea798, 0x9d9860), // Thiene × San Marino
    (3, 2, 2002, 0x9ea7fc, 0x9ea7a8), // Mestre × Alto Adige
    (3, 2, 2002, 0x9ea820, 0x9ea834), // Fiorenzuola × Trento
    (10, 2, 2002, 0x9ea7a8, 0x9ea80c), // Alto Adige × Brescello
    (10, 2, 2002, 0x9ea7b4, 0x9ea820), // Poggese × Fiorenzuola
    (10, 2, 2002, 0x9ea7c8, 0x9ea818), // Montichiari × Imolese
    (10, 2, 2002, 0x9ea82c, 0x9ea804), // Gubbio × Mantova
    (10, 2, 2002, 0x9ea7d4, 0x9ea7fc), // Sambenedettese × Mestre
    (10, 2, 2002, 0x9ea834, 0x9ea7ec), // Trento × Rimini
    (10, 2, 2002, 0x9ea7a0, 0x9ea7bc), // Faenza × Sassuolo
    (10, 2, 2002, 0x9d9860, 0x9ea7e4), // San Marino × Teramo
    (10, 2, 2002, 0x9ea7f4, 0x9ea798), // Gualdo × Thiene
    (24, 2, 2002, 0x9ea7e4, 0x9ea7a0), // Teramo × Faenza
    (24, 2, 2002, 0x9ea820, 0x9ea7f4), // Fiorenzuola × Gualdo
    (24, 2, 2002, 0x9ea80c, 0x9ea82c), // Brescello × Gubbio
    (24, 2, 2002, 0x9ea7ec, 0x9ea7fc), // Rimini × Mestre
    (24, 2, 2002, 0x9ea798, 0x9ea7c8), // Thiene × Montichiari
    (24, 2, 2002, 0x9ea834, 0x9ea7b4), // Trento × Poggese
    (24, 2, 2002, 0x9ea804, 0x9ea7d4), // Mantova × Sambenedettese
    (24, 2, 2002, 0x9ea818, 0x9d9860), // Imolese × San Marino
    (24, 2, 2002, 0x9ea7bc, 0x9ea7a8), // Sassuolo × Alto Adige
    (30, 2, 2002, 0x9ea7d4, 0x9ea820), // Sambenedettese × Fiorenzuola
    (30, 2, 2002, 0x9ea7a0, 0x9ea818), // Faenza × Imolese
    (30, 2, 2002, 0x9ea7fc, 0x9ea804), // Mestre × Mantova
    (30, 2, 2002, 0x9ea7c8, 0x9ea7ec), // Montichiari × Rimini
    (30, 2, 2002, 0x9ea7f4, 0x9ea7bc), // Gualdo × Sassuolo
    (30, 2, 2002, 0x9ea82c, 0x9ea7a8), // Gubbio × Alto Adige
    (30, 2, 2002, 0x9ea80c, 0x9ea7e4), // Brescello × Teramo
    (30, 2, 2002, 0x9ea7b4, 0x9ea798), // Poggese × Thiene
    (30, 2, 2002, 0x9d9860, 0x9ea834), // San Marino × Trento
    (7, 3, 2002, 0x9ea7bc, 0x9ea80c), // Sassuolo × Brescello
    (7, 3, 2002, 0x9ea834, 0x9ea7a0), // Trento × Faenza
    (7, 3, 2002, 0x9ea7e4, 0x9ea7f4), // Teramo × Gualdo
    (7, 3, 2002, 0x9ea820, 0x9ea82c), // Fiorenzuola × Gubbio
    (7, 3, 2002, 0x9ea818, 0x9ea804), // Imolese × Mantova
    (7, 3, 2002, 0x9ea798, 0x9ea7fc), // Thiene × Mestre
    (7, 3, 2002, 0x9ea7b4, 0x9ea7c8), // Poggese × Montichiari
    (7, 3, 2002, 0x9ea7ec, 0x9ea7d4), // Rimini × Sambenedettese
    (7, 3, 2002, 0x9ea7a8, 0x9d9860), // Alto Adige × San Marino
    (14, 3, 2002, 0x9ea80c, 0x9ea820), // Brescello × Fiorenzuola
    (14, 3, 2002, 0x9ea7e4, 0x9ea82c), // Teramo × Gubbio
    (14, 3, 2002, 0x9ea7fc, 0x9ea818), // Mestre × Imolese
    (14, 3, 2002, 0x9ea7a0, 0x9ea7c8), // Faenza × Montichiari
    (14, 3, 2002, 0x9d9860, 0x9ea7b4), // San Marino × Poggese
    (14, 3, 2002, 0x9ea798, 0x9ea7ec), // Thiene × Rimini
    (14, 3, 2002, 0x9ea804, 0x9ea7bc), // Mantova × Sassuolo
    (14, 3, 2002, 0x9ea7f4, 0x9ea7a8), // Gualdo × Alto Adige
    (14, 3, 2002, 0x9ea7d4, 0x9ea834), // Sambenedettese × Trento
    (21, 3, 2002, 0x9ea834, 0x9ea80c), // Trento × Brescello
    (21, 3, 2002, 0x9ea7a8, 0x9ea7a0), // Alto Adige × Faenza
    (21, 3, 2002, 0x9ea7c8, 0x9ea7f4), // Montichiari × Gualdo
    (21, 3, 2002, 0x9ea7ec, 0x9ea804), // Rimini × Mantova
    (21, 3, 2002, 0x9ea7b4, 0x9ea7fc), // Poggese × Mestre
    (21, 3, 2002, 0x9ea82c, 0x9ea7d4), // Gubbio × Sambenedettese
    (21, 3, 2002, 0x9ea820, 0x9d9860), // Fiorenzuola × San Marino
    (21, 3, 2002, 0x9ea818, 0x9ea7e4), // Imolese × Teramo
    (21, 3, 2002, 0x9ea7bc, 0x9ea798), // Sassuolo × Thiene
    (28, 3, 2002, 0x9ea7a0, 0x9ea820), // Faenza × Fiorenzuola
    (28, 3, 2002, 0x9d9860, 0x9ea82c), // San Marino × Gubbio
    (28, 3, 2002, 0x9ea80c, 0x9ea818), // Brescello × Imolese
    (28, 3, 2002, 0x9ea7d4, 0x9ea7c8), // Sambenedettese × Montichiari
    (28, 3, 2002, 0x9ea7f4, 0x9ea7b4), // Gualdo × Poggese
    (28, 3, 2002, 0x9ea7e4, 0x9ea7ec), // Teramo × Rimini
    (28, 3, 2002, 0x9ea7fc, 0x9ea7bc), // Mestre × Sassuolo
    (28, 3, 2002, 0x9ea798, 0x9ea7a8), // Thiene × Alto Adige
    (28, 3, 2002, 0x9ea804, 0x9ea834), // Mantova × Trento
    (5, 4, 2002, 0x9ea7ec, 0x9ea80c), // Rimini × Brescello
    (5, 4, 2002, 0x9ea7b4, 0x9ea7a0), // Poggese × Faenza
    (5, 4, 2002, 0x9ea818, 0x9ea7f4), // Imolese × Gualdo
    (5, 4, 2002, 0x9ea7a8, 0x9ea804), // Alto Adige × Mantova
    (5, 4, 2002, 0x9ea820, 0x9ea7fc), // Fiorenzuola × Mestre
    (5, 4, 2002, 0x9ea7bc, 0x9ea7d4), // Sassuolo × Sambenedettese
    (5, 4, 2002, 0x9ea7c8, 0x9d9860), // Montichiari × San Marino
    (5, 4, 2002, 0x9ea834, 0x9ea7e4), // Trento × Teramo
    (5, 4, 2002, 0x9ea82c, 0x9ea798), // Gubbio × Thiene
];

/// The 2001/02 Serie C2/B: the 306 matches (34 rounds of 9) fixed by club name (`set_up_fixed_fixtures_body`, Serie
/// C1's body, checked instruction by instruction: only the table, the source file and the box line 0x3d3 change); with a
/// name missing from the database the list is dropped and the league draws its schedule.
/// Original: `ItaSerC2b::load_fixed_fixtures` (0x658750, ita_ser_c2b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2b_set_up_fixed_fixtures(this: usize) {
    covered!("cx11_12 serie c2 fixed calendar");
    set_up_fixed_fixtures_body(League(this), &SERIE_C2B_FIXTURES, 0x9ea75c, 0x3d3)
}

/// Comparer for `ita_ser_c2b_set_up_fixed_fixtures`: only the original runs (it allocates); afterwards the list is either dropped or has every
/// fixture with both clubs found (`fra_first_compare_fixed_fixtures`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2b_set_up_fixed_fixtures(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2B_SET_UP_FIXED_FIXTURES);
    fra_first_compare_fixed_fixtures("ita_ser_c2b_set_up_fixed_fixtures", League(this), || o(this))
}

// ---------- cx12_3: the Serie C2/C constructor, table and rules (ita_ser_c2c.cpp) ----------

/// What the Serie C2/C constructor passes to `construct_italian_division`: the vtable, the league and 2 stages (the
/// promotion play-off and the relegation play-out), its rules, table and real 2001/02 calendar, the source file and the
/// box lines (the same as Serie C1/A's).
pub(crate) const SERIE_C2C_DIVISION: ItalianDivision = ItalianDivision {
    vtabela: 0x96c804,
    series: false,
    stages: 2,
    rules: 0x65c1e0,
    table: 0x65c0e0,
    fixed: 0x65c8e0, // cx12_3: the real 2001/02 C2/C calendar
    file: 0x9ea83c,
    rows: [0x49, 0x50, 0x5a, 0x63, 0x6a],
};

/// Builds the Italian Serie C2/C (`construct_italian_division`), as C2/A (`construct_ita_ser_c2a`): the league base, the
/// database record, the vtable, the year and discipline rule 0x11; with no saved state, stage 0xff, current stage −1, 2
/// stages, the rules, the table, the real 2001/02 calendar by club names, the fixtures, the order, the statistics and the
/// predicted positions. Each step that returns 0 shows its error box (ita_ser_c2c.cpp, lines 0x49, 0x50, 0x5a, 0x63 and
/// 0x6a) and stops. Returns this.
/// Original: `ItaSerC2c::ItaSerC2c` (0x65b4e0, ita_ser_c2c.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ita_ser_c2c(this: usize, year: u32, record: usize) -> usize {
    covered!("cx12_3 serie c2 c built");
    construct_italian_division(League(this), year, record, &SERIE_C2C_DIVISION)
}

/// Serie C2/C has 18 clubs, those whose division is `KEY_CLUB_COMP_ITALIAN_SERIE_C2_C`, in database order; no prize
/// fund and no TV money (`ita_ser_a_fill_league_table`: out of memory the ita_ser_c2c.cpp box of line 0x1bd). Returns 1
/// when the table filled up, otherwise 0.
/// Original: `ItaSerC2c::init_team_list` (0x65c0e0, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_create_table(this: usize) -> u32 {
    ita_ser_a_fill_league_table(League(this), 0x12, 0x9ea83c, 0x1bd, KEY_CLUB_COMP_ITALIAN_SERIE_C2_C).unwrap_or(false) as u32
}

/// The rule writes of Serie C2/C: those of the other C2 groups (`serie_c2_rules`) with Serie C2/B above and nothing
/// below (`league::LOWER_DIVISION_ID` = −1): C2/C is the last of the Italian divisions.
unsafe fn serie_c2c_rules(this: usize) -> Vec<(usize, u8, u32)> {
    let mut v = serie_c2_rules(this, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B);
    *v.last_mut().unwrap() = (league::LOWER_DIVISION_ID, 4, 0xffff_ffff); // cx12_3: nothing below Serie C2/C
    v
}

/// Sets up the Serie C2/C rules (`serie_c2c_rules`: 2 legs, 3 points for a win and 1 for a draw, tie-breaks 1 and 2,
/// 1 promoted, 4 in the promotion play-off, 4 in the relegation play-out and 1 relegated, below Serie C2/B and above
/// nothing) and builds the main-stage round table through virtual +0x3c into +0xba (`ita_ser_a_apply_league_rules`);
/// returns 1.
/// Original: `ItaSerC2c::set_up_rules` (0x65c1e0, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_set_up_rules(this: usize) -> u32 {
    covered!("cx12_3 serie c2 c rules");
    ita_ser_a_apply_league_rules(League(this), &serie_c2c_rules(this))
}

/// Comparer for `construct_ita_ser_c2c`: only the original runs (it allocates), checked by `compare_italian_constructor`.
pub(crate) unsafe extern "thiscall" fn compare_construct_ita_ser_c2c(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ITA_SER_C2C);
    compare_italian_constructor("construct_ita_ser_c2c", League(this), year, record, &SERIE_C2C_DIVISION, || o(this, year, record))
}

/// Comparer for `ita_ser_c2c_create_table`: only the original runs (it allocates), against the plan
/// (`ita_ser_a_compare_league_table`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2C_CREATE_TABLE);
    ita_ser_a_compare_league_table("ita_ser_c2c_create_table", League(this), 0x12, KEY_CLUB_COMP_ITALIAN_SERIE_C2_C, None, || o(this))
}

/// Comparer for `ita_ser_c2c_set_up_rules`: a dry run side by side on the written fields (`ita_ser_a_compare_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2C_SET_UP_RULES);
    ita_ser_a_compare_league_rules("ita_ser_c2c_set_up_rules", League(this), serie_c2c_rules(this), || o(this), || ita_ser_c2c_set_up_rules(this))
}

// ---------- cx12_4: the Serie C2/C schedule and season turnover (ita_ser_c2c.cpp) ----------

/// The Serie C2/C schedule, the same as C2/A's (`create_c1_schedule`, checked instruction by instruction: only the
/// source file changes; the box lines are C1/A's). By stage: −1, the league (34 rounds from 5 September to 7 May, extra
/// 0); 0, the promotion play-off (2 two-legged rounds, the semi-finals on 21 and 28 May and the final on 4 and 11 June,
/// extra 0xa0); 1, the relegation play-out (1 two-legged round on the semi-final dates, extra 0); any other stage
/// returns 0 and writes nothing. Out of memory: the ita_ser_c2c.cpp box of the stage's line (0xab, 0x155, 0x18f) and 0.
/// Original: `ItaSerC2c::create_schedule` (0x65b7f0, ita_ser_c2c.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    covered!("cx12_4 serie c2 c schedule");
    create_c1_schedule(League(this), stage, rounds, extra, league, &C1BracketVariant { file: 0x9ea83c, rows: [0xab, 0x155, 0x18f] }) // cx12_4: the C2/C schedule
}

/// The season turnover of Serie C2/C, as C2/A's (`ita_ser_c2a_start_new_season`, checked instruction by instruction:
/// only the table routine ItaSerC2c::init_team_list (0x65c0e0) and the source file change; the box lines 0x220, 0x227,
/// 0x22d and 0x234 are the same): `league::SEASON_CLOSED` = 0, `rebuild_season` and
/// `set_expectations_and_renew_officials`, whose eax it returns. After a box the copy returns 0 (the original returns the
/// box's eax; the turnover's caller does not read it).
/// Original: `ItaSerC2c::start_new_season` (0x65c290, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x65c0e0, 0x9ea83c, [0x220, 0x227, 0x22d, 0x234], 1) { // cx12_4: the turnover of Serie C2 C
        return 0;
    }
    covered!("cx12_4 serie c2 c rollover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `ita_ser_c2c_create_schedule`: side by side over the outputs and the written table (`compare_c1_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ITA_SER_C2C_CREATE_SCHEDULE);
    compare_c1_schedule("ita_ser_c2c_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| ita_ser_c2c_create_schedule(this, stage, r, e, l))
}

/// Comparer for `ita_ser_c2c_start_new_season`: only the original runs (it frees and rebuilds the league); the year
/// must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_SER_C2C_START_NEW_SEASON);
    compare_state_league_new_season("ita_ser_c2c_start_new_season", League(this), || o(this))
}

// ---------- cx12_5: the Serie C2/C stage advance, end-of-league stages and club progress (ita_ser_c2c.cpp) ----------

/// The Serie C2/C stage advance (`ita_ser_c1a_advance_stage_cql5_advance_stage`, Serie C1's body, checked instruction
/// by instruction): at the last stage the ita_ser_c2c.cpp box of line 0x250; otherwise the next stage and, on reaching
/// stage 0 (the league is over), the play-off and the play-out (`ita_ser_c2c_create_playoff_stages`, 0x65c4e0).
/// Original: `ItaSerC2c::advance_stage` (0x65c450, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_advance_stage(this: usize) {
    ita_ser_c1a_advance_stage_cql5_advance_stage(League(this), 0x9ea83c, 0x250, 0x65c4e0)
}

/// The Serie C2/C end-of-league stages, as the other C2 groups' (`create_serie_c2_playoff_stages`, ita_ser_c2c.cpp box
/// lines 0x275, 0x289 and 0x2ac): 2nd v 5th and 3rd v 4th play the promotion play-off; 14th v 17th and 15th v 16th play
/// the relegation play-out.
/// Original: `ItaSerC2c::create_playoff_stages` (0x65c4e0, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_create_playoff_stages(this: usize) {
    covered!("cx12_5 serie c2 c end stages");
    create_serie_c2_playoff_stages(League(this), 0x9ea83c, [0x275, 0x289, 0x2ac]) // cx12_5: the C2/C end stages
}

/// The club's place forecast in Serie C2/C, the same rule as Serie C1's and the other C2 groups' (`set_c1_club_progress`,
/// checked instruction by instruction, jump tables included): in the league, best and worst place become bands (2 to 5,
/// the promotion play-off: best 2, worst 5; 14 to 17, the play-out: best 14, worst 17); in the play-off, the three
/// places + 1; in the play-out, best 1 becomes 14 and 2 becomes 16; written to the club's entry in the competition
/// statistics (current, best, worst).
/// Original: `ItaSerC2c::set_club_progress` (0x65c7d0, ita_ser_c2c.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx12_5 serie c2 c progress");
    set_c1_club_progress(this, club, stage as u8, current as u8, best as u8, worst as u8) // cx12_5: the C2/C progress
}

/// Comparer for `ita_ser_c2c_advance_stage`: side by side on `league::CURRENT_STAGE` when no stage is created, else
/// only the original (`ita_ser_c1a_compare_advance_stage`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2C_ADVANCE_STAGE);
    ita_ser_c1a_compare_advance_stage("ita_ser_c2c_advance_stage", League(this), || o(this), || ita_ser_c2c_advance_stage(this))
}

/// Comparer for `ita_ser_c2c_create_playoff_stages`: only the original (`compare_serie_c2_playoff_stages`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_create_playoff_stages(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2C_CREATE_PLAYOFF_STAGES);
    compare_serie_c2_playoff_stages("ita_ser_c2c_create_playoff_stages", League(this), || o(this))
}

/// Comparer for `ita_ser_c2c_set_club_progress`: side by side on the 3 bytes of the club's entry
/// (`compare_c1_club_progress`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ITA_SER_C2C_SET_CLUB_PROGRESS);
    compare_c1_club_progress("ita_ser_c2c_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || ita_ser_c2c_set_club_progress(this, club, stage, current, best, worst))
}

// ---------- cx12_6: the real 2001/02 Serie C2/C calendar (ita_ser_c2c.cpp) ----------

/// The 306 fixed matches of the 2001/02 Serie C2/C (day, month with 0 = January, year, home, away), with the club
/// names in the exe's `.rdata`, in the original routine's order (extracted from the disassembly and checked: the vector
/// positions go in steps of 16; the same extraction gives back `SERIE_C2B_FIXTURES` exactly).
pub(crate) const SERIE_C2C_FIXTURES: [(u8, u8, u16, u32, u32); 306] = [
    (2, 8, 2001, 0x9ea918, 0x9ea924), // Acireale × Fidelis Andria
    (2, 8, 2001, 0x9ea900, 0x9ea90c), // Campobasso × Igea Virtus
    (2, 8, 2001, 0x9ea8e8, 0x9ea8f4), // Catanzaro × Giugliano
    (2, 8, 2001, 0x9ea8d8, 0x9ea8e0), // Cavese × Martina
    (2, 8, 2001, 0x9ea8c4, 0x9ea8cc), // Foggia × Puteolana
    (2, 8, 2001, 0x9ea8b0, 0x9ea8bc), // Frosinone × Paternò
    (2, 8, 2001, 0x9ea8a0, 0x9ea8a8), // Gela × Fasano
    (2, 8, 2001, 0x9ea890, 0x9ea898), // Nardò × Palmese
    (2, 8, 2001, 0x9ea878, 0x9ea880), // Tricase × Sant'Anastasia
    (9, 8, 2001, 0x9ea8a8, 0x9ea890), // Fasano × Nardò
    (9, 8, 2001, 0x9ea924, 0x9ea8b0), // Fidelis Andria × Frosinone
    (9, 8, 2001, 0x9ea8f4, 0x9ea918), // Giugliano × Acireale
    (9, 8, 2001, 0x9ea90c, 0x9ea8c4), // Igea Virtus × Foggia
    (9, 8, 2001, 0x9ea8e0, 0x9ea8a0), // Martina × Gela
    (9, 8, 2001, 0x9ea898, 0x9ea8e8), // Palmese × Catanzaro
    (9, 8, 2001, 0x9ea8bc, 0x9ea900), // Paternò × Campobasso
    (9, 8, 2001, 0x9ea8cc, 0x9ea878), // Puteolana × Tricase
    (9, 8, 2001, 0x9ea880, 0x9ea8d8), // Sant'Anastasia × Cavese
    (16, 8, 2001, 0x9ea918, 0x9ea8bc), // Acireale × Paternò
    (16, 8, 2001, 0x9ea900, 0x9ea8cc), // Campobasso × Puteolana
    (16, 8, 2001, 0x9ea8e8, 0x9ea8a8), // Catanzaro × Fasano
    (16, 8, 2001, 0x9ea924, 0x9ea8e0), // Fidelis Andria × Martina
    (16, 8, 2001, 0x9ea8c4, 0x9ea8f4), // Foggia × Giugliano
    (16, 8, 2001, 0x9ea8b0, 0x9ea90c), // Frosinone × Igea Virtus
    (16, 8, 2001, 0x9ea8a0, 0x9ea880), // Gela × Sant'Anastasia
    (16, 8, 2001, 0x9ea890, 0x9ea8d8), // Nardò × Cavese
    (16, 8, 2001, 0x9ea878, 0x9ea898), // Tricase × Palmese
    (23, 8, 2001, 0x9ea8d8, 0x9ea8a0), // Cavese × Gela
    (23, 8, 2001, 0x9ea8a8, 0x9ea878), // Fasano × Tricase
    (23, 8, 2001, 0x9ea8f4, 0x9ea8b0), // Giugliano × Frosinone
    (23, 8, 2001, 0x9ea90c, 0x9ea924), // Igea Virtus × Fidelis Andria
    (23, 8, 2001, 0x9ea8e0, 0x9ea8e8), // Martina × Catanzaro
    (23, 8, 2001, 0x9ea898, 0x9ea900), // Palmese × Campobasso
    (23, 8, 2001, 0x9ea8bc, 0x9ea8c4), // Paternò × Foggia
    (23, 8, 2001, 0x9ea8cc, 0x9ea918), // Puteolana × Acireale
    (23, 8, 2001, 0x9ea880, 0x9ea890), // Sant'Anastasia × Nardò
    (30, 8, 2001, 0x9ea918, 0x9ea880), // Acireale × Sant'Anastasia
    (30, 8, 2001, 0x9ea900, 0x9ea8a8), // Campobasso × Fasano
    (30, 8, 2001, 0x9ea8e8, 0x9ea8a0), // Catanzaro × Gela
    (30, 8, 2001, 0x9ea924, 0x9ea8f4), // Fidelis Andria × Giugliano
    (30, 8, 2001, 0x9ea8c4, 0x9ea898), // Foggia × Palmese
    (30, 8, 2001, 0x9ea8b0, 0x9ea878), // Frosinone × Tricase
    (30, 8, 2001, 0x9ea890, 0x9ea8e0), // Nardò × Martina
    (30, 8, 2001, 0x9ea8bc, 0x9ea90c), // Paternò × Igea Virtus
    (30, 8, 2001, 0x9ea8cc, 0x9ea8d8), // Puteolana × Cavese
    (7, 9, 2001, 0x9ea8d8, 0x9ea900), // Cavese × Campobasso
    (7, 9, 2001, 0x9ea8a8, 0x9ea8b0), // Fasano × Frosinone
    (7, 9, 2001, 0x9ea8a0, 0x9ea8c4), // Gela × Foggia
    (7, 9, 2001, 0x9ea90c, 0x9ea8f4), // Igea Virtus × Giugliano
    (7, 9, 2001, 0x9ea8e0, 0x9ea8bc), // Martina × Paternò
    (7, 9, 2001, 0x9ea890, 0x9ea8e8), // Nardò × Catanzaro
    (7, 9, 2001, 0x9ea898, 0x9ea924), // Palmese × Fidelis Andria
    (7, 9, 2001, 0x9ea880, 0x9ea8cc), // Sant'Anastasia × Puteolana
    (7, 9, 2001, 0x9ea878, 0x9ea918), // Tricase × Acireale
    (14, 9, 2001, 0x9ea918, 0x9ea8a0), // Acireale × Gela
    (14, 9, 2001, 0x9ea900, 0x9ea890), // Campobasso × Nardò
    (14, 9, 2001, 0x9ea924, 0x9ea8c4), // Fidelis Andria × Foggia
    (14, 9, 2001, 0x9ea8b0, 0x9ea8e8), // Frosinone × Catanzaro
    (14, 9, 2001, 0x9ea8f4, 0x9ea8cc), // Giugliano × Puteolana
    (14, 9, 2001, 0x9ea90c, 0x9ea880), // Igea Virtus × Sant'Anastasia
    (14, 9, 2001, 0x9ea898, 0x9ea8d8), // Palmese × Cavese
    (14, 9, 2001, 0x9ea8bc, 0x9ea8a8), // Paternò × Fasano
    (14, 9, 2001, 0x9ea878, 0x9ea8e0), // Tricase × Martina
    (21, 9, 2001, 0x9ea8e8, 0x9ea918), // Catanzaro × Acireale
    (21, 9, 2001, 0x9ea8d8, 0x9ea878), // Cavese × Tricase
    (21, 9, 2001, 0x9ea8a8, 0x9ea8f4), // Fasano × Giugliano
    (21, 9, 2001, 0x9ea8c4, 0x9ea900), // Foggia × Campobasso
    (21, 9, 2001, 0x9ea8a0, 0x9ea8bc), // Gela × Paternò
    (21, 9, 2001, 0x9ea8e0, 0x9ea90c), // Martina × Igea Virtus
    (21, 9, 2001, 0x9ea890, 0x9ea924), // Nardò × Fidelis Andria
    (21, 9, 2001, 0x9ea8cc, 0x9ea8b0), // Puteolana × Frosinone
    (21, 9, 2001, 0x9ea880, 0x9ea898), // Sant'Anastasia × Palmese
    (28, 9, 2001, 0x9ea918, 0x9ea8c4), // Acireale × Foggia
    (28, 9, 2001, 0x9ea924, 0x9ea900), // Fidelis Andria × Campobasso
    (28, 9, 2001, 0x9ea8b0, 0x9ea890), // Frosinone × Nardò
    (28, 9, 2001, 0x9ea8f4, 0x9ea8a0), // Giugliano × Gela
    (28, 9, 2001, 0x9ea90c, 0x9ea8d8), // Igea Virtus × Cavese
    (28, 9, 2001, 0x9ea898, 0x9ea8a8), // Palmese × Fasano
    (28, 9, 2001, 0x9ea8bc, 0x9ea8cc), // Paternò × Puteolana
    (28, 9, 2001, 0x9ea880, 0x9ea8e0), // Sant'Anastasia × Martina
    (28, 9, 2001, 0x9ea878, 0x9ea8e8), // Tricase × Catanzaro
    (4, 10, 2001, 0x9ea900, 0x9ea918), // Campobasso × Acireale
    (4, 10, 2001, 0x9ea8e8, 0x9ea8bc), // Catanzaro × Paternò
    (4, 10, 2001, 0x9ea8d8, 0x9ea8f4), // Cavese × Giugliano
    (4, 10, 2001, 0x9ea8a8, 0x9ea880), // Fasano × Sant'Anastasia
    (4, 10, 2001, 0x9ea8c4, 0x9ea8b0), // Foggia × Frosinone
    (4, 10, 2001, 0x9ea8a0, 0x9ea878), // Gela × Tricase
    (4, 10, 2001, 0x9ea8e0, 0x9ea898), // Martina × Palmese
    (4, 10, 2001, 0x9ea890, 0x9ea90c), // Nardò × Igea Virtus
    (4, 10, 2001, 0x9ea8cc, 0x9ea924), // Puteolana × Fidelis Andria
    (11, 10, 2001, 0x9ea8d8, 0x9ea8a8), // Cavese × Fasano
    (11, 10, 2001, 0x9ea8b0, 0x9ea918), // Frosinone × Acireale
    (11, 10, 2001, 0x9ea8f4, 0x9ea900), // Giugliano × Campobasso
    (11, 10, 2001, 0x9ea90c, 0x9ea8cc), // Igea Virtus × Puteolana
    (11, 10, 2001, 0x9ea8e0, 0x9ea8c4), // Martina × Foggia
    (11, 10, 2001, 0x9ea898, 0x9ea8a0), // Palmese × Gela
    (11, 10, 2001, 0x9ea8bc, 0x9ea924), // Paternò × Fidelis Andria
    (11, 10, 2001, 0x9ea880, 0x9ea8e8), // Sant'Anastasia × Catanzaro
    (11, 10, 2001, 0x9ea878, 0x9ea890), // Tricase × Nardò
    (18, 10, 2001, 0x9ea918, 0x9ea90c), // Acireale × Igea Virtus
    (18, 10, 2001, 0x9ea900, 0x9ea8b0), // Campobasso × Frosinone
    (18, 10, 2001, 0x9ea8e8, 0x9ea8d8), // Catanzaro × Cavese
    (18, 10, 2001, 0x9ea8a8, 0x9ea8e0), // Fasano × Martina
    (18, 10, 2001, 0x9ea924, 0x9ea880), // Fidelis Andria × Sant'Anastasia
    (18, 10, 2001, 0x9ea8c4, 0x9ea878), // Foggia × Tricase
    (18, 10, 2001, 0x9ea8a0, 0x9ea890), // Gela × Nardò
    (18, 10, 2001, 0x9ea8f4, 0x9ea8bc), // Giugliano × Paternò
    (18, 10, 2001, 0x9ea8cc, 0x9ea898), // Puteolana × Palmese
    (25, 10, 2001, 0x9ea8e8, 0x9ea900), // Catanzaro × Campobasso
    (25, 10, 2001, 0x9ea8d8, 0x9ea8bc), // Cavese × Paternò
    (25, 10, 2001, 0x9ea8a8, 0x9ea918), // Fasano × Acireale
    (25, 10, 2001, 0x9ea8a0, 0x9ea8b0), // Gela × Frosinone
    (25, 10, 2001, 0x9ea8e0, 0x9ea8cc), // Martina × Puteolana
    (25, 10, 2001, 0x9ea890, 0x9ea8c4), // Nardò × Foggia
    (25, 10, 2001, 0x9ea898, 0x9ea90c), // Palmese × Igea Virtus
    (25, 10, 2001, 0x9ea880, 0x9ea8f4), // Sant'Anastasia × Giugliano
    (25, 10, 2001, 0x9ea878, 0x9ea924), // Tricase × Fidelis Andria
    (2, 11, 2001, 0x9ea918, 0x9ea8e0), // Acireale × Martina
    (2, 11, 2001, 0x9ea900, 0x9ea8a0), // Campobasso × Gela
    (2, 11, 2001, 0x9ea924, 0x9ea8a8), // Fidelis Andria × Fasano
    (2, 11, 2001, 0x9ea8c4, 0x9ea8e8), // Foggia × Catanzaro
    (2, 11, 2001, 0x9ea8b0, 0x9ea8d8), // Frosinone × Cavese
    (2, 11, 2001, 0x9ea8f4, 0x9ea898), // Giugliano × Palmese
    (2, 11, 2001, 0x9ea90c, 0x9ea878), // Igea Virtus × Tricase
    (2, 11, 2001, 0x9ea8bc, 0x9ea880), // Paternò × Sant'Anastasia
    (2, 11, 2001, 0x9ea8cc, 0x9ea890), // Puteolana × Nardò
    (9, 11, 2001, 0x9ea8e8, 0x9ea8cc), // Catanzaro × Puteolana
    (9, 11, 2001, 0x9ea8d8, 0x9ea924), // Cavese × Fidelis Andria
    (9, 11, 2001, 0x9ea8a8, 0x9ea8c4), // Fasano × Foggia
    (9, 11, 2001, 0x9ea8a0, 0x9ea90c), // Gela × Igea Virtus
    (9, 11, 2001, 0x9ea8e0, 0x9ea8b0), // Martina × Frosinone
    (9, 11, 2001, 0x9ea890, 0x9ea918), // Nardò × Acireale
    (9, 11, 2001, 0x9ea898, 0x9ea8bc), // Palmese × Paternò
    (9, 11, 2001, 0x9ea880, 0x9ea900), // Sant'Anastasia × Campobasso
    (9, 11, 2001, 0x9ea878, 0x9ea8f4), // Tricase × Giugliano
    (16, 11, 2001, 0x9ea918, 0x9ea898), // Acireale × Palmese
    (16, 11, 2001, 0x9ea900, 0x9ea878), // Campobasso × Tricase
    (16, 11, 2001, 0x9ea924, 0x9ea8e8), // Fidelis Andria × Catanzaro
    (16, 11, 2001, 0x9ea8c4, 0x9ea8d8), // Foggia × Cavese
    (16, 11, 2001, 0x9ea8b0, 0x9ea880), // Frosinone × Sant'Anastasia
    (16, 11, 2001, 0x9ea8f4, 0x9ea8e0), // Giugliano × Martina
    (16, 11, 2001, 0x9ea90c, 0x9ea8a8), // Igea Virtus × Fasano
    (16, 11, 2001, 0x9ea8bc, 0x9ea890), // Paternò × Nardò
    (16, 11, 2001, 0x9ea8cc, 0x9ea8a0), // Puteolana × Gela
    (23, 11, 2001, 0x9ea8e8, 0x9ea90c), // Catanzaro × Igea Virtus
    (23, 11, 2001, 0x9ea8d8, 0x9ea918), // Cavese × Acireale
    (23, 11, 2001, 0x9ea8a8, 0x9ea8cc), // Fasano × Puteolana
    (23, 11, 2001, 0x9ea8a0, 0x9ea924), // Gela × Fidelis Andria
    (23, 11, 2001, 0x9ea8e0, 0x9ea900), // Martina × Campobasso
    (23, 11, 2001, 0x9ea890, 0x9ea8f4), // Nardò × Giugliano
    (23, 11, 2001, 0x9ea898, 0x9ea8b0), // Palmese × Frosinone
    (23, 11, 2001, 0x9ea880, 0x9ea8c4), // Sant'Anastasia × Foggia
    (23, 11, 2001, 0x9ea878, 0x9ea8bc), // Tricase × Paternò
    (6, 0, 2002, 0x9ea924, 0x9ea918), // Fidelis Andria × Acireale
    (6, 0, 2002, 0x9ea90c, 0x9ea900), // Igea Virtus × Campobasso
    (6, 0, 2002, 0x9ea8f4, 0x9ea8e8), // Giugliano × Catanzaro
    (6, 0, 2002, 0x9ea8e0, 0x9ea8d8), // Martina × Cavese
    (6, 0, 2002, 0x9ea8cc, 0x9ea8c4), // Puteolana × Foggia
    (6, 0, 2002, 0x9ea8bc, 0x9ea8b0), // Paternò × Frosinone
    (6, 0, 2002, 0x9ea8a8, 0x9ea8a0), // Fasano × Gela
    (6, 0, 2002, 0x9ea898, 0x9ea890), // Palmese × Nardò
    (6, 0, 2002, 0x9ea880, 0x9ea878), // Sant'Anastasia × Tricase
    (13, 0, 2002, 0x9ea890, 0x9ea8a8), // Nardò × Fasano
    (13, 0, 2002, 0x9ea8b0, 0x9ea924), // Frosinone × Fidelis Andria
    (13, 0, 2002, 0x9ea918, 0x9ea8f4), // Acireale × Giugliano
    (13, 0, 2002, 0x9ea8c4, 0x9ea90c), // Foggia × Igea Virtus
    (13, 0, 2002, 0x9ea8a0, 0x9ea8e0), // Gela × Martina
    (13, 0, 2002, 0x9ea8e8, 0x9ea898), // Catanzaro × Palmese
    (13, 0, 2002, 0x9ea900, 0x9ea8bc), // Campobasso × Paternò
    (13, 0, 2002, 0x9ea878, 0x9ea8cc), // Tricase × Puteolana
    (13, 0, 2002, 0x9ea8d8, 0x9ea880), // Cavese × Sant'Anastasia
    (20, 0, 2002, 0x9ea8bc, 0x9ea918), // Paternò × Acireale
    (20, 0, 2002, 0x9ea8cc, 0x9ea900), // Puteolana × Campobasso
    (20, 0, 2002, 0x9ea8a8, 0x9ea8e8), // Fasano × Catanzaro
    (20, 0, 2002, 0x9ea8e0, 0x9ea924), // Martina × Fidelis Andria
    (20, 0, 2002, 0x9ea8f4, 0x9ea8c4), // Giugliano × Foggia
    (20, 0, 2002, 0x9ea90c, 0x9ea8b0), // Igea Virtus × Frosinone
    (20, 0, 2002, 0x9ea880, 0x9ea8a0), // Sant'Anastasia × Gela
    (20, 0, 2002, 0x9ea8d8, 0x9ea890), // Cavese × Nardò
    (20, 0, 2002, 0x9ea898, 0x9ea878), // Palmese × Tricase
    (27, 0, 2002, 0x9ea8a0, 0x9ea8d8), // Gela × Cavese
    (27, 0, 2002, 0x9ea878, 0x9ea8a8), // Tricase × Fasano
    (27, 0, 2002, 0x9ea8b0, 0x9ea8f4), // Frosinone × Giugliano
    (27, 0, 2002, 0x9ea924, 0x9ea90c), // Fidelis Andria × Igea Virtus
    (27, 0, 2002, 0x9ea8e8, 0x9ea8e0), // Catanzaro × Martina
    (27, 0, 2002, 0x9ea900, 0x9ea898), // Campobasso × Palmese
    (27, 0, 2002, 0x9ea8c4, 0x9ea8bc), // Foggia × Paternò
    (27, 0, 2002, 0x9ea918, 0x9ea8cc), // Acireale × Puteolana
    (27, 0, 2002, 0x9ea890, 0x9ea880), // Nardò × Sant'Anastasia
    (3, 1, 2002, 0x9ea880, 0x9ea918), // Sant'Anastasia × Acireale
    (3, 1, 2002, 0x9ea8a8, 0x9ea900), // Fasano × Campobasso
    (3, 1, 2002, 0x9ea8a0, 0x9ea8e8), // Gela × Catanzaro
    (3, 1, 2002, 0x9ea8f4, 0x9ea924), // Giugliano × Fidelis Andria
    (3, 1, 2002, 0x9ea898, 0x9ea8c4), // Palmese × Foggia
    (3, 1, 2002, 0x9ea878, 0x9ea8b0), // Tricase × Frosinone
    (3, 1, 2002, 0x9ea8e0, 0x9ea890), // Martina × Nardò
    (3, 1, 2002, 0x9ea90c, 0x9ea8bc), // Igea Virtus × Paternò
    (3, 1, 2002, 0x9ea8d8, 0x9ea8cc), // Cavese × Puteolana
    (10, 1, 2002, 0x9ea900, 0x9ea8d8), // Campobasso × Cavese
    (10, 1, 2002, 0x9ea8b0, 0x9ea8a8), // Frosinone × Fasano
    (10, 1, 2002, 0x9ea8c4, 0x9ea8a0), // Foggia × Gela
    (10, 1, 2002, 0x9ea8f4, 0x9ea90c), // Giugliano × Igea Virtus
    (10, 1, 2002, 0x9ea8bc, 0x9ea8e0), // Paternò × Martina
    (10, 1, 2002, 0x9ea8e8, 0x9ea890), // Catanzaro × Nardò
    (10, 1, 2002, 0x9ea924, 0x9ea898), // Fidelis Andria × Palmese
    (10, 1, 2002, 0x9ea8cc, 0x9ea880), // Puteolana × Sant'Anastasia
    (10, 1, 2002, 0x9ea918, 0x9ea878), // Acireale × Tricase
    (17, 1, 2002, 0x9ea8a0, 0x9ea918), // Gela × Acireale
    (17, 1, 2002, 0x9ea890, 0x9ea900), // Nardò × Campobasso
    (17, 1, 2002, 0x9ea8c4, 0x9ea924), // Foggia × Fidelis Andria
    (17, 1, 2002, 0x9ea8e8, 0x9ea8b0), // Catanzaro × Frosinone
    (17, 1, 2002, 0x9ea8cc, 0x9ea8f4), // Puteolana × Giugliano
    (17, 1, 2002, 0x9ea880, 0x9ea90c), // Sant'Anastasia × Igea Virtus
    (17, 1, 2002, 0x9ea8d8, 0x9ea898), // Cavese × Palmese
    (17, 1, 2002, 0x9ea8a8, 0x9ea8bc), // Fasano × Paternò
    (17, 1, 2002, 0x9ea8e0, 0x9ea878), // Martina × Tricase
    (24, 1, 2002, 0x9ea918, 0x9ea8e8), // Acireale × Catanzaro
    (24, 1, 2002, 0x9ea878, 0x9ea8d8), // Tricase × Cavese
    (24, 1, 2002, 0x9ea8f4, 0x9ea8a8), // Giugliano × Fasano
    (24, 1, 2002, 0x9ea900, 0x9ea8c4), // Campobasso × Foggia
    (24, 1, 2002, 0x9ea8bc, 0x9ea8a0), // Paternò × Gela
    (24, 1, 2002, 0x9ea90c, 0x9ea8e0), // Igea Virtus × Martina
    (24, 1, 2002, 0x9ea924, 0x9ea890), // Fidelis Andria × Nardò
    (24, 1, 2002, 0x9ea8b0, 0x9ea8cc), // Frosinone × Puteolana
    (24, 1, 2002, 0x9ea898, 0x9ea880), // Palmese × Sant'Anastasia
    (3, 2, 2002, 0x9ea8c4, 0x9ea918), // Foggia × Acireale
    (3, 2, 2002, 0x9ea900, 0x9ea924), // Campobasso × Fidelis Andria
    (3, 2, 2002, 0x9ea890, 0x9ea8b0), // Nardò × Frosinone
    (3, 2, 2002, 0x9ea8a0, 0x9ea8f4), // Gela × Giugliano
    (3, 2, 2002, 0x9ea8d8, 0x9ea90c), // Cavese × Igea Virtus
    (3, 2, 2002, 0x9ea8a8, 0x9ea898), // Fasano × Palmese
    (3, 2, 2002, 0x9ea8cc, 0x9ea8bc), // Puteolana × Paternò
    (3, 2, 2002, 0x9ea8e0, 0x9ea880), // Martina × Sant'Anastasia
    (3, 2, 2002, 0x9ea8e8, 0x9ea878), // Catanzaro × Tricase
    (10, 2, 2002, 0x9ea918, 0x9ea900), // Acireale × Campobasso
    (10, 2, 2002, 0x9ea8bc, 0x9ea8e8), // Paternò × Catanzaro
    (10, 2, 2002, 0x9ea8f4, 0x9ea8d8), // Giugliano × Cavese
    (10, 2, 2002, 0x9ea880, 0x9ea8a8), // Sant'Anastasia × Fasano
    (10, 2, 2002, 0x9ea8b0, 0x9ea8c4), // Frosinone × Foggia
    (10, 2, 2002, 0x9ea878, 0x9ea8a0), // Tricase × Gela
    (10, 2, 2002, 0x9ea898, 0x9ea8e0), // Palmese × Martina
    (10, 2, 2002, 0x9ea90c, 0x9ea890), // Igea Virtus × Nardò
    (10, 2, 2002, 0x9ea924, 0x9ea8cc), // Fidelis Andria × Puteolana
    (24, 2, 2002, 0x9ea8a8, 0x9ea8d8), // Fasano × Cavese
    (24, 2, 2002, 0x9ea918, 0x9ea8b0), // Acireale × Frosinone
    (24, 2, 2002, 0x9ea900, 0x9ea8f4), // Campobasso × Giugliano
    (24, 2, 2002, 0x9ea8cc, 0x9ea90c), // Puteolana × Igea Virtus
    (24, 2, 2002, 0x9ea8c4, 0x9ea8e0), // Foggia × Martina
    (24, 2, 2002, 0x9ea8a0, 0x9ea898), // Gela × Palmese
    (24, 2, 2002, 0x9ea924, 0x9ea8bc), // Fidelis Andria × Paternò
    (24, 2, 2002, 0x9ea8e8, 0x9ea880), // Catanzaro × Sant'Anastasia
    (24, 2, 2002, 0x9ea890, 0x9ea878), // Nardò × Tricase
    (30, 2, 2002, 0x9ea90c, 0x9ea918), // Igea Virtus × Acireale
    (30, 2, 2002, 0x9ea8b0, 0x9ea900), // Frosinone × Campobasso
    (30, 2, 2002, 0x9ea8d8, 0x9ea8e8), // Cavese × Catanzaro
    (30, 2, 2002, 0x9ea8e0, 0x9ea8a8), // Martina × Fasano
    (30, 2, 2002, 0x9ea880, 0x9ea924), // Sant'Anastasia × Fidelis Andria
    (30, 2, 2002, 0x9ea878, 0x9ea8c4), // Tricase × Foggia
    (30, 2, 2002, 0x9ea890, 0x9ea8a0), // Nardò × Gela
    (30, 2, 2002, 0x9ea8bc, 0x9ea8f4), // Paternò × Giugliano
    (30, 2, 2002, 0x9ea898, 0x9ea8cc), // Palmese × Puteolana
    (7, 3, 2002, 0x9ea900, 0x9ea8e8), // Campobasso × Catanzaro
    (7, 3, 2002, 0x9ea8bc, 0x9ea8d8), // Paternò × Cavese
    (7, 3, 2002, 0x9ea918, 0x9ea8a8), // Acireale × Fasano
    (7, 3, 2002, 0x9ea8b0, 0x9ea8a0), // Frosinone × Gela
    (7, 3, 2002, 0x9ea8cc, 0x9ea8e0), // Puteolana × Martina
    (7, 3, 2002, 0x9ea8c4, 0x9ea890), // Foggia × Nardò
    (7, 3, 2002, 0x9ea90c, 0x9ea898), // Igea Virtus × Palmese
    (7, 3, 2002, 0x9ea8f4, 0x9ea880), // Giugliano × Sant'Anastasia
    (7, 3, 2002, 0x9ea924, 0x9ea878), // Fidelis Andria × Tricase
    (14, 3, 2002, 0x9ea8e0, 0x9ea918), // Martina × Acireale
    (14, 3, 2002, 0x9ea8a0, 0x9ea900), // Gela × Campobasso
    (14, 3, 2002, 0x9ea8a8, 0x9ea924), // Fasano × Fidelis Andria
    (14, 3, 2002, 0x9ea8e8, 0x9ea8c4), // Catanzaro × Foggia
    (14, 3, 2002, 0x9ea8d8, 0x9ea8b0), // Cavese × Frosinone
    (14, 3, 2002, 0x9ea898, 0x9ea8f4), // Palmese × Giugliano
    (14, 3, 2002, 0x9ea878, 0x9ea90c), // Tricase × Igea Virtus
    (14, 3, 2002, 0x9ea880, 0x9ea8bc), // Sant'Anastasia × Paternò
    (14, 3, 2002, 0x9ea890, 0x9ea8cc), // Nardò × Puteolana
    (21, 3, 2002, 0x9ea8cc, 0x9ea8e8), // Puteolana × Catanzaro
    (21, 3, 2002, 0x9ea924, 0x9ea8d8), // Fidelis Andria × Cavese
    (21, 3, 2002, 0x9ea8c4, 0x9ea8a8), // Foggia × Fasano
    (21, 3, 2002, 0x9ea90c, 0x9ea8a0), // Igea Virtus × Gela
    (21, 3, 2002, 0x9ea8b0, 0x9ea8e0), // Frosinone × Martina
    (21, 3, 2002, 0x9ea918, 0x9ea890), // Acireale × Nardò
    (21, 3, 2002, 0x9ea8bc, 0x9ea898), // Paternò × Palmese
    (21, 3, 2002, 0x9ea900, 0x9ea880), // Campobasso × Sant'Anastasia
    (21, 3, 2002, 0x9ea8f4, 0x9ea878), // Giugliano × Tricase
    (28, 3, 2002, 0x9ea898, 0x9ea918), // Palmese × Acireale
    (28, 3, 2002, 0x9ea878, 0x9ea900), // Tricase × Campobasso
    (28, 3, 2002, 0x9ea8e8, 0x9ea924), // Catanzaro × Fidelis Andria
    (28, 3, 2002, 0x9ea8d8, 0x9ea8c4), // Cavese × Foggia
    (28, 3, 2002, 0x9ea880, 0x9ea8b0), // Sant'Anastasia × Frosinone
    (28, 3, 2002, 0x9ea8e0, 0x9ea8f4), // Martina × Giugliano
    (28, 3, 2002, 0x9ea8a8, 0x9ea90c), // Fasano × Igea Virtus
    (28, 3, 2002, 0x9ea890, 0x9ea8bc), // Nardò × Paternò
    (28, 3, 2002, 0x9ea8a0, 0x9ea8cc), // Gela × Puteolana
    (5, 4, 2002, 0x9ea90c, 0x9ea8e8), // Igea Virtus × Catanzaro
    (5, 4, 2002, 0x9ea918, 0x9ea8d8), // Acireale × Cavese
    (5, 4, 2002, 0x9ea8cc, 0x9ea8a8), // Puteolana × Fasano
    (5, 4, 2002, 0x9ea924, 0x9ea8a0), // Fidelis Andria × Gela
    (5, 4, 2002, 0x9ea900, 0x9ea8e0), // Campobasso × Martina
    (5, 4, 2002, 0x9ea8f4, 0x9ea890), // Giugliano × Nardò
    (5, 4, 2002, 0x9ea8b0, 0x9ea898), // Frosinone × Palmese
    (5, 4, 2002, 0x9ea8c4, 0x9ea880), // Foggia × Sant'Anastasia
    (5, 4, 2002, 0x9ea8bc, 0x9ea878), // Paternò × Tricase
];

/// The 2001/02 Serie C2/C: the 306 matches (34 rounds of 9) fixed by club name (`set_up_fixed_fixtures_body`, Serie
/// C1's body, checked instruction by instruction: only the table, the source file and the box line 0x3cd change); with
/// a name missing from the database the list is dropped and the league draws its schedule.
/// Original: `ItaSerC2c::load_fixed_fixtures` (0x65c8e0, ita_ser_c2c.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_c2c_set_up_fixed_fixtures(this: usize) {
    covered!("cx12_6 serie c2 c fixed calendar");
    set_up_fixed_fixtures_body(League(this), &SERIE_C2C_FIXTURES, 0x9ea83c, 0x3cd)
}

/// Comparer for `ita_ser_c2c_set_up_fixed_fixtures`: only the original runs (it allocates); afterwards the list is
/// either dropped or has every fixture with both clubs found (`fra_first_compare_fixed_fixtures`).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_c2c_set_up_fixed_fixtures(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_C2C_SET_UP_FIXED_FIXTURES);
    fra_first_compare_fixed_fixtures("ita_ser_c2c_set_up_fixed_fixtures", League(this), || o(this))
}

// ---------- rx12_16: Serie C2 and Serie D at the Italian turnover: the exchange and the regrouping (ita_ser_a.cpp) ----------

/// With Serie C2: the nine best Italian Serie D clubs go up to Serie C2 A and the clubs relegated from any C2 group go
/// down to Serie D (the C2 regrouping that follows rebalances the three groups).
///
/// C2 A, C2 B and C2 C are the objects of [`KEY_CLUB_COMP_ITALIAN_SERIE_C2_A`], `_B` and `_C`. A list of `G_CLUB_COUNT`
/// × 4 bytes (`exe::crt_malloc`; out of memory, the box of ita_ser_a.cpp line 0x46b and it returns) takes, in club
/// table order, every club with a division and a nation whose division has the id of Serie D and whose nation is Italy
/// (the count is a word). With fewer than nine, nothing moves. Otherwise the list is sorted by reputation and shuffled
/// in nines (`exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 9), cdecl) and its first nine go up to C2 A
/// (`exe::league_move_club_to_division`(this, club, the C2 A record, 1)). Then for each row i below C2 A's
/// `club_count()` (read once; C2 B and C2 C are assumed the same size): a C2 A, then a C2 B, then a C2 C row with
/// `league_table_row::STATUS` 3 sends its club down to Serie D (`exe::league_relegate_club_to_division`(this, club, the
/// Serie D record, 1)). The list is freed.
/// Original: `ItaSerA::exchange_serie_d_clubs` (0x6421c0, ita_ser_a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_a_exchange_serie_d_clubs(this: usize) {
    let this = League(this);
    let groups = [comp_by_global(KEY_CLUB_COMP_ITALIAN_SERIE_C2_A), comp_by_global(KEY_CLUB_COMP_ITALIAN_SERIE_C2_B), comp_by_global(KEY_CLUB_COMP_ITALIAN_SERIE_C2_C)];
    let list = exe::crt_malloc((read_i32(G_CLUB_COUNT) as u32).wrapping_mul(4));
    if list == 0 {
        show_error_at(0x9ea2a8, 0x46b);
        return;
    }
    let mut n = 0i16;
    let mut k = 0i32;
    while k < read_i32(G_CLUB_COUNT) {
        let c = Club(read_usize(G_CLUB_TABLE) + k as usize * club::SIZE);
        let (d, nation) = (c.division().addr(), c.nation().addr());
        if d != 0 && nation != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_ITALIAN_SERIE_D) && read_u32(nation) == read_u32(KEY_NATION_ITALY) {
            write_usize(list + n as usize * 4, c.addr());
            n = n.wrapping_add(1);
        }
        k += 1;
    }
    if n >= 9 {
        covered!("rx12_16 serie d up to c2");
        exe::comp_util_sort_and_shuffle_top_clubs(list, n as u16 as u32, 9); // rx12_16: the Serie D clubs by reputation, shuffled in nines
        for t in 0..9 { // rx12_16: the nine promoted
            exe::league_move_club_to_division(this, read_usize(list + t * 4), comp_record_of_key(KEY_CLUB_COMP_ITALIAN_SERIE_C2_A), 1);
        }
        let rows = League(groups[0]).club_count() as i32;
        for i in 0..rows.max(0) {
            for &group in &groups {
                if read_u8(exe::league_get_table_row(group, i) + league_table_row::STATUS) == 3 {
                    exe::league_relegate_club_to_division(this, read_usize(exe::league_get_table_row(group, i)), comp_record_of_key(KEY_CLUB_COMP_ITALIAN_SERIE_D), 1);
                }
            }
        }
    }
    exe::crt_free(list);
}

/// Comparer for `ita_ser_a_exchange_serie_d_clubs`: only the original runs (it draws and moves clubs); afterwards every
/// club in a C2 row marked relegated (status 3) must be in Serie D.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_a_exchange_serie_d_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_A_EXCHANGE_SERIE_D_CLUBS)(this);
    let serie_d = comp_record_of_key(KEY_CLUB_COMP_ITALIAN_SERIE_D);
    let mut wrong = Vec::new();
    for key in [KEY_CLUB_COMP_ITALIAN_SERIE_C2_A, KEY_CLUB_COMP_ITALIAN_SERIE_C2_B, KEY_CLUB_COMP_ITALIAN_SERIE_C2_C] {
        let g = League(comp_by_global(key));
        for i in 0..g.club_count().max(0) as i32 {
            let row = exe::league_get_table_row(g, i);
            if read_u8(row + league_table_row::STATUS) == 3 && read_usize(read_usize(row) + club::DIVISION) != serie_d {
                wrong.push(read_usize(row));
            }
        }
    }
    SCOREBOARD.record(wrong.is_empty(), || format!("ita_ser_a_exchange_serie_d_clubs({:#x}) relegated clubs not in Serie D: {:x?}", this, wrong));
}

/// The clubs of the three Serie C2 groups (their division is the C2 A, B or C record), in club table order, at most 54
/// (the count is a signed byte, checked before each club; the index compared as a word with `G_CLUB_COUNT`).
unsafe fn serie_c2_clubs(records: [usize; 3]) -> Vec<usize> {
    let mut list = Vec::new();
    let mut k: i16 = 0;
    while (k as i32) < read_i32(G_CLUB_COUNT) && list.len() < 0x36 {
        let c = read_usize(G_CLUB_TABLE) + k as u16 as usize * club::SIZE;
        if records.contains(&read_usize(c + club::DIVISION)) {
            list.push(c);
        }
        k = k.wrapping_add(1);
    }
    list
}

/// The Serie C2 regrouping: the clubs of the three C2 groups (`serie_c2_clubs`, at most 54) sorted from north to south
/// (`exe::crt_qsort`(list, n, 4, 0x53fd40), the latitude comparer) and split by eighteens: the first 18 into C2 C, the
/// next 18 into C2 B and the rest into C2 A (`club::DIVISION` the group's record; no news, unlike the C1 regrouping).
/// Original: `ita_ser_a_regroup_serie_c2_clubs` (0x642790, ita_ser_a.cpp, called with ecx = the Serie A object and no
/// arguments, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_a_regroup_serie_c2_clubs(_this: usize) {
    let records = [comp_record_of_key(KEY_CLUB_COMP_ITALIAN_SERIE_C2_A), comp_record_of_key(KEY_CLUB_COMP_ITALIAN_SERIE_C2_B), comp_record_of_key(KEY_CLUB_COMP_ITALIAN_SERIE_C2_C)];
    let mut list = serie_c2_clubs(records);
    covered!("rx12_16 serie c2 regrouping");
    exe::crt_qsort(list.as_mut_ptr() as usize, list.len() as u32, 4, 0x53fd40usize); // rx12_16: north to south
    for (k, &c) in list.iter().enumerate() {
        let group = if k < 0x12 { records[2] } else if k < 0x24 { records[1] } else { records[0] }; // rx12_16: C2 C, C2 B, C2 A
        write_usize(c + club::DIVISION, group);
    }
}

/// Comparer for `ita_ser_a_regroup_serie_c2_clubs`: only the original runs; the plan, made before from the same sort
/// over a copy of the list, is the group of each club.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_a_regroup_serie_c2_clubs(this: usize) {
    let records = [comp_record_of_key(KEY_CLUB_COMP_ITALIAN_SERIE_C2_A), comp_record_of_key(KEY_CLUB_COMP_ITALIAN_SERIE_C2_B), comp_record_of_key(KEY_CLUB_COMP_ITALIAN_SERIE_C2_C)];
    let mut list = serie_c2_clubs(records);
    exe::crt_qsort(list.as_mut_ptr() as usize, list.len() as u32, 4, 0x53fd40usize);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_SER_A_REGROUP_SERIE_C2_CLUBS)(this);
    let wrong: Vec<usize> = list.iter().enumerate()
        .filter(|&(k, &c)| read_usize(c + club::DIVISION) != if k < 0x12 { records[2] } else if k < 0x24 { records[1] } else { records[0] })
        .map(|(_, &c)| c).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("ita_ser_a_regroup_serie_c2_clubs: clubs in the wrong group {:x?}", wrong));
}
