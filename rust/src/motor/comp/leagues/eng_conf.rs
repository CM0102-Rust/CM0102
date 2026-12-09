use super::*;

/// Destroys the Football Conference (`drop_group_cup` without an entrant list).
/// Original: `EngConf::~EngConf` (0x56dda0, eng_conf.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_eng_conf(this: usize) {
    drop_group_cup(this, 0x969a74, false);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_eng_conf(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ENG_CONF)(this)
}

/// The scalar deleting destructor of the Football Conference: `EngConf::~EngConf` and, with bit 0 of `flags`, the object (`delete_through`).
/// Original: `EngConf::scalar_deleting_destructor` (0x56dd80, eng_conf.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_eng_conf(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x56dda0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_eng_conf(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ENG_CONF)(this, flags)
}

/// Rule: the Football Conference is a league of the game's year under the English discipline rules, with a minimum
/// ground of 1,000 places (600 seated); with nothing saved, its rules, table, fixtures, order, statistics and
/// predicted positions are made.
///
/// League::League (`exe::new_league`), the competition record in `league::COMPETITION`, the vtable 0x969a74, the year
/// (word) and `discipline_rule::ENGLAND`; the saved state (`exe::league_load_from_temp_file`(this, 1)) ends it. Unlike
/// the four divisions above (`construct_english_division`), the ground minimums are written only after that check:
/// `league::REQUIRED_CAPACITY` = 1,000 and `league::REQUIRED_SEATS` = 600; then the main stage index,
/// `league::CURRENT_STAGE` = −1 and no extra stage (`league::STAGE_COUNT` = 0, `league::STAGES` = 0); the rules
/// (EngConf::set_up_rules 0x56ede0), the table (EngConf::create_table 0x56ecb0), the fixtures
/// (`exe::league_create_fixtures`) and the order (`exe::league_sort_table`(this, 0)), each with its box when it returns 0
/// (lines 0x4c, 0x53, 0x5a and 0x63, and the constructor returns); the statistics (`exe::crt_operator_new`(0x5ce),
/// Comp_Stats::Comp_Stats `exe::new_comp_stats`; none: the box at line 0x6b) and the predicted positions
/// (`exe::league_set_predicted_positions`). The SEH frame only covers the new. Returns this.
/// Original: `EngConf::EngConf` (0x56db60, eng_conf.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_eng_conf(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    let l = this;
    let p = &CONFERENCE_DIVISION;
    exe::new_league(l);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), p.vtable);
    l.set_year(year as u16 as i16);
    l.set_discipline_rule(discipline_rule::ENGLAND);
    if exe::league_load_from_temp_file(l, 1) != 0 {
        return this.addr();
    }
    covered!("rx10_1 new conference");
    l.set_required_capacity(0x3e8); // rx10_1: the Conference minimum ground
    l.set_required_seats(0x258);
    l.set_stage_index(stage_index::MAIN);
    l.set_current_stage(0xffff_ffff);
    l.set_stage_count(0);
    l.set_stages(0);
    let set_up_rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(p.set_up_rules);
    let create_table: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(p.create_table);
    if set_up_rules(this.addr()) == 0 {
        show_error_at(p.source_file, p.box_lines[0]);
        return this.addr();
    }
    if create_table(this.addr()) == 0 {
        show_error_at(p.source_file, p.box_lines[1]);
        return this.addr();
    }
    if exe::league_create_fixtures(l) == 0 {
        show_error_at(p.source_file, p.box_lines[2]);
        return this.addr();
    }
    if exe::league_sort_table(l, 0) == 0 {
        show_error_at(p.source_file, p.box_lines[3]);
        return this.addr();
    }
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, l) } else { 0 };
    l.set_comp_stats(s);
    if s == 0 {
        show_error_at(p.source_file, p.box_lines[4]);
        return this.addr();
    }
    exe::league_set_predicted_positions(l);
    this.addr()
}

/// Comparer for `construct_eng_conf`: only the original (it allocates and loads), then the plan
/// (`compare_english_constructor` with `CONFERENCE_DIVISION`: the vtable, the year, the record, the discipline rule,
/// the ground minimums and no extra stage).
pub(crate) unsafe extern "thiscall" fn compare_construct_eng_conf(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ENG_CONF);
    compare_english_constructor("construct_eng_conf", League(this), year, record, &CONFERENCE_DIVISION, || o(this, year, record))
}

/// Rule: the Football Conference is played home and away, 3 points a win and 1 a draw; the champion goes up to the
/// Third Division and three go down, with no league below; 5 substitutes named and 3 used.
///
/// The fields of `conference_rules`, then the round table (virtual `comp_vtable::CREATE_SCHEDULE`(−1,
/// &`league::ROUND_COUNT`, &`league::STAGE_ID`, 0)) in `league::ROUND_DATES` (`eng_prm_apply_league_rules`, the mould of
/// the four divisions above). Returns 1.
/// Original: `EngConf::set_up_rules` (0x56ede0, eng_conf.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_conf_set_up_rules(this: usize) -> u32 {
    covered!("rx10_1 conference rules");
    eng_prm_apply_league_rules(League(this), &conference_rules())
}

/// Comparer for `eng_conf_set_up_rules`, as a dry run (`eng_prm_compare_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_eng_conf_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ENG_CONF_SET_UP_RULES);
    eng_prm_compare_league_rules("eng_conf_set_up_rules", League(this), conference_rules(), || o(this), || eng_conf_set_up_rules(this))
}

/// Rule: the Football Conference has 22 clubs; prize fund by the share of 5,000 per place; TV pays 100,000 to each
/// club.
///
/// `eng_prm_fill_league_table` (the mould of the four divisions above: the clubs of `KEY_CLUB_COMP_ENGLISH_CONFERENCE`
/// in database order; the box at line 0x1f3 when out of memory; not full: 0), with League::calc_prize_fund(5,000),
/// `league::PRIZE_MODE` = 1 and League::pay_tv_rights(100,000, 0) when full. Returns 1 when full.
/// Original: `EngConf::create_table` (0x56ecb0, eng_conf.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_conf_create_table(this: usize) -> u32 {
    covered!("rx10_1 conference table");
    eng_prm_fill_league_table(League(this), 0x16, 0x9c4294, 0x1f3, KEY_CLUB_COMP_ENGLISH_CONFERENCE, 0x1388, || eng_prm_pay_tv_rights(this, 0x186a0, 0)) // rx10_1: 22 clubs, 5,000 a place, 100,000 TV
}

/// Comparer for `eng_conf_create_table`: only the original, with the plan (`eng_prm_compare_league_table`).
pub(crate) unsafe extern "thiscall" fn compare_eng_conf_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ENG_CONF_CREATE_TABLE);
    eng_prm_compare_league_table("eng_conf_create_table", League(this), 0x16, KEY_CLUB_COMP_ENGLISH_CONFERENCE, 0x1388, || o(this))
}

/// Rule: the Football Conference schedule: 42 rounds (22 clubs) from 15 August to 1 May, on weekday 5 [inference: Saturday] with
/// midweek rounds (code 2); at Christmas two rounds (21 to 30 December) chosen by the day the 19 December round falls
/// on. Stage 0 is a three-round play-off in May, which the Conference rules never ask for (no play-off places).
///
/// `EngConf::create_schedule(stage, &rounds, &extra, &league)` (virtual `comp_vtable::CREATE_SCHEDULE`). Stage −1
/// (byte): league = 1 (if asked), 42 rounds, extra 0; the table (`exe::crt_malloc`(0xaaa); none: the box at line 0xb1
/// and 0) by `eng_second_set_christmas_rounds` with `CONFERENCE_CHRISTMAS_SCHEDULE` and the year (word). Stage 0:
/// league = 0, 3 rounds, extra 0xa0; the table (0x138; none: the box at line 0x19f and 0) with the three cup rounds
/// (`eng_cc_cup_write_cup_round`, the year signed). Other stages: 0 with nothing written.
/// Original: `EngConf::create_schedule` (0x56de60, eng_conf.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn eng_conf_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    match stage as u8 {
        0xff => {
            if !league.is_null() {
                *league = 1;
            }
            *rounds = 42;
            *extra = 0;
            let t = exe::crt_malloc(0xaaa);
            if t == 0 {
                show_error_at(0x9c4294, 0xb1);
                return 0;
            }
            covered!("rx10_2 conference calendar");
            eng_second_set_christmas_rounds(t, this.year() as u16 as u32, &CONFERENCE_CHRISTMAS_SCHEDULE, 0x9c4294);
            t
        }
        0 => {
            if !league.is_null() {
                *league = 0;
            }
            *rounds = 3;
            *extra = 0xa0;
            let t = exe::crt_malloc(0x138);
            if t == 0 {
                show_error_at(0x9c4294, 0x19f);
                return 0;
            }
            covered!("rx10_2 conference play-off");
            let year = this.year() as i32 as u32;
            for (i, r) in [&CONFERENCE_PLAYOFF_0, &CONFERENCE_PLAYOFF_1, &CONFERENCE_PLAYOFF_2].iter().enumerate() {
                eng_cc_cup_write_cup_round(t, i as u32, r, year);
            }
            t
        }
        _ => 0,
    }
}

/// Comparer for `eng_conf_create_schedule`: side by side (`compare_league_round_table`: the outputs and the bytes the
/// rounds write).
pub(crate) unsafe extern "thiscall" fn compare_eng_conf_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ENG_CONF_CREATE_SCHEDULE);
    compare_league_round_table("eng_conf_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| eng_conf_create_schedule(this, stage, r, e, l))
}

/// Rule: at the season turn the Football Conference archives the season in its statistics, clears the table, the
/// round dates and the stages, moves the year on by one and rebuilds the rules, the 22-club table, the fixtures and the
/// order; then the predicted positions, the board expectations and the referee renewal.
///
/// The mould of the English divisions' turnover (`eng_second_start_new_season`, checked instruction by instruction:
/// `league::SEASON_CLOSED` = 0, then `rebuild_season` with EngConf::create_table 0x56ecb0 and the eng_conf.cpp boxes at
/// lines 0x259, 0x260, 0x266 and 0x26d, then `set_expectations_and_renew_officials`). After a box the copy returns 0
/// (the original returns the box's eax; the turnover's caller does not read it).
/// Original: `EngConf::start_new_season` (0x56ee80, eng_conf.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_conf_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x56ecb0, 0x9c4294, [0x259, 0x260, 0x266, 0x26d], 1) { // rx10_3: the Conference turnover
        return 0;
    }
    covered!("rx10_3 conference turnover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `eng_conf_start_new_season`: only the original runs (it frees and rebuilds the league); the year must
/// go up by one (`compare_state_league_new_season`).
pub(crate) unsafe extern "thiscall" fn compare_eng_conf_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ENG_CONF_START_NEW_SEASON);
    compare_state_league_new_season("eng_conf_start_new_season", League(this), || o(this))
}

/// The rule writes of the Football Conference (offset, size, value).
///
/// Two legs, 3 points a win and 1 a draw, league category 2, national clubs, tie-breaks 1, 2 and 3 [inference: goal
/// difference, goals for, position, as in the English divisions], 1 promoted (to the Third Division,
/// `KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION` in `league::UPPER_DIVISION_ID`), no play-off, 3 relegated with no league
/// below (−1 in `league::LOWER_DIVISION_ID`), 5 substitutes named and 3 used. Unlike the four divisions above,
/// `league::SQUAD_FLAGS` (+0x52) is not written. (The original writes +0xc5 twice, both times 1.)
pub(crate) unsafe fn conference_rules() -> Vec<(usize, u8, u32)> {
    let mut v = vec![(0x3c, 2, 2), (0xc4, 1, 2), (0xc6, 1, 2), (0xc2, 1, 3), (0xc3, 1, 1), (0x42, 1, 1), (0xc5, 1, 1), (0xc7, 1, 3)];
    v.extend_from_slice(&[(0xbe, 1, 1), (0xbf, 1, 0), (0xc0, 1, 0)]);
    v.push((0xc1, 1, 3)); // rx10_1: three go down from the Conference
    v.extend_from_slice(&[(0x1c, 4, read_usize(KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION) as u32), (0x4a, 1, 3), (0x20, 4, 0xffff_ffff), (0x49, 1, 5)]);
    v
}

/// The Conference constructor plan, for the comparer (`compare_english_constructor`): vtable 0x969a74, a minimum
/// ground of 1,000 places with 600 seated, no extra stage, EngConf::set_up_rules 0x56ede0 and EngConf::create_table
/// 0x56ecb0, the boxes of eng_conf.cpp at lines 0x4c, 0x53, 0x5a, 0x63 and 0x6b.
pub(crate) const CONFERENCE_DIVISION: EnglishDivision = EnglishDivision {
    vtable: 0x969a74,
    stadium: Some((0x3e8, 0x258)),
    extra_stages: 0,
    set_up_rules: 0x56ede0,
    create_table: 0x56ecb0,
    source_file: 0x9c4294,
    box_lines: [0x4c, 0x53, 0x5a, 0x63, 0x6b],
};

/// The Conference season: 21 rounds, the two Christmas rounds chosen by the weekday (`eng_second_set_christmas_rounds`:
/// the day of round 20 against 1 December, minus 16) and 19 rounds after; the box at line 0x13d outside the seven cases.
pub(crate) const CONFERENCE_CHRISTMAS_SCHEDULE: EngSecondChristmasSchedule = EngSecondChristmasSchedule { comeco: &CONFERENCE_START, reference: 20, adjust: 16,
    cases: [&CONFERENCE_CHRISTMAS_0, &CONFERENCE_CHRISTMAS_1, &CONFERENCE_CHRISTMAS_2, &CONFERENCE_CHRISTMAS_3, &CONFERENCE_CHRISTMAS_4, &CONFERENCE_CHRISTMAS_5,
        &CONFERENCE_CHRISTMAS_6, &CONFERENCE_CHRISTMAS_7], end: &CONFERENCE_LATE_ROUNDS, row: 0x13d };

/// The Conference play-off (stage 0), first round: 4 clubs in two-legged ties, drawn on 7 May, from 12 May (code 0x82).
pub(crate) const CONFERENCE_PLAYOFF_0: EngCcCupCupRound = cql10r((7, 4, 1, 0), (0xc, 4, 1, 5, 1, 0), 0x82, (0, 0x204, 3), 5, (4, 2, 4, 0), (0, 2, 4), (0, 0, 0));

/// The Conference play-off, second round: 2 clubs, two legs, drawn on 17 May, from 19 May (code 0x96).
pub(crate) const CONFERENCE_PLAYOFF_1: EngCcCupCupRound = cql10r((0x11, 4, 1, 3), (0x13, 4, 1, 5, 1, 0), 0x96, (0, 0x204, 3), 5, (2, 1, 0, 0), (0, 2, 4), (0, 0, 0));

/// The Conference play-off, third round: a single match on 26 May at venue 4 [inference: the neutral ground] (code
/// 0x168); no prizes in any round.
pub(crate) const CONFERENCE_PLAYOFF_2: EngCcCupCupRound = cql10r((0x18, 4, 1, 3), (0x1a, 4, 1, 5, 1, 4), 0x168, (0, 3, 0), 5, (2, 1, 1, 4), (0, 1, 0), (0, 0, 0));

/// The Conference: the rounds before Christmas (stage −1).
pub(crate) const CONFERENCE_START: [EngSecondScheduleRound; 21] = [
    (15, 7, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 0: 15 Aug
    (18, 7, 0, 1, 2, &[(-1, -1, -1)]), // 1: 18 Aug
    (22, 7, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 2: 22 Aug
    (26, 7, 0, 2, 1, &[(-1, -1, -1)]), // 3: 26 Aug
    (29, 7, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 4: 29 Aug
    (31, 7, 0, 0, 2, &[(-1, -1, -1)]), // 5: 31 Aug
    (5, 8, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 6: 5 Sep
    (8, 8, 0, 1, 2, &[(-1, -1, -1)]), // 7: 8 Sep
    (12, 8, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 8: 12 Sep
    (19, 8, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 9: 19 Sep
    (22, 8, 0, 1, 2, &[(-1, -1, -1)]), // 10: 22 Sep
    (26, 8, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 11: 26 Sep
    (3, 9, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 12: 3 Oct
    (10, 9, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 13: 10 Oct
    (24, 9, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 14: 24 Oct
    (7, 10, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 15: 7 Nov
    (14, 10, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 16: 14 Nov
    (28, 10, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 17: 28 Nov
    (5, 11, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 18: 5 Dec
    (12, 11, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 19: 12 Dec
    (19, 11, 0, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 20: 19 Dec
];

/// The Conference: the two Christmas rounds of case 0.
pub(crate) const CONFERENCE_CHRISTMAS_0: [EngSecondScheduleRound; 2] = [
    (23, 11, 0, -1, 1, &[(-1, -1, -1)]), // 21: 23 Dec
    (26, 11, 0, -1, 1, &[(-1, -1, -1)]), // 22: 26 Dec
];

/// The Conference: the two Christmas rounds of case 1.
pub(crate) const CONFERENCE_CHRISTMAS_1: [EngSecondScheduleRound; 2] = [
    (21, 11, 0, -1, 2, &[(-1, -1, -1)]), // 21: 21 Dec
    (26, 11, 0, -1, 1, &[(-1, -1, -1)]), // 22: 26 Dec
];

/// The Conference: the two Christmas rounds of case 2.
pub(crate) const CONFERENCE_CHRISTMAS_2: [EngSecondScheduleRound; 2] = [
    (26, 11, 0, -1, 1, &[(-1, -1, -1)]), // 21: 26 Dec
    (29, 11, 0, -1, 2, &[(-1, -1, -1)]), // 22: 29 Dec
];

/// The Conference: the two Christmas rounds of case 3.
pub(crate) const CONFERENCE_CHRISTMAS_3: [EngSecondScheduleRound; 2] = [
    (26, 11, 0, -1, 1, &[(-1, -1, -1)]), // 21: 26 Dec
    (28, 11, 0, -1, 2, &[(-1, -1, -1)]), // 22: 28 Dec
];

/// The Conference: the two Christmas rounds of case 4.
pub(crate) const CONFERENCE_CHRISTMAS_4: [EngSecondScheduleRound; 2] = [
    (27, 11, 0, -1, 1, &[(-1, -1, -1)]), // 21: 27 Dec
    (30, 11, 0, -1, 2, &[(-1, -1, -1)]), // 22: 30 Dec
];

/// The Conference: the two Christmas rounds of case 5.
pub(crate) const CONFERENCE_CHRISTMAS_5: [EngSecondScheduleRound; 2] = [
    (26, 11, 0, -1, 1, &[(-1, -1, -1)]), // 21: 26 Dec
    (28, 11, 0, -1, 1, &[(-1, -1, -1)]), // 22: 28 Dec
];

/// The Conference: the two Christmas rounds of case 6.
pub(crate) const CONFERENCE_CHRISTMAS_6: [EngSecondScheduleRound; 2] = [
    (26, 11, 0, -1, 1, &[(-1, -1, -1)]), // 21: 26 Dec
    (29, 11, 0, -1, 1, &[(-1, -1, -1)]), // 22: 29 Dec
];

/// The Conference: the two Christmas rounds of case 7 (the default, after the box).
pub(crate) const CONFERENCE_CHRISTMAS_7: [EngSecondScheduleRound; 2] = [
    (26, 11, 0, 5, 1, &[(-1, -1, -1)]), // 21: 26 Dec
    (28, 11, 0, 0, 2, &[(-1, -1, -1)]), // 22: 28 Dec
];

/// The Conference: the rounds after Christmas.
pub(crate) const CONFERENCE_LATE_ROUNDS: [EngSecondScheduleRound; 19] = [
    (2, 0, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 23: 2 Jan (+1 year)
    (9, 0, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 24: 9 Jan (+1 year)
    (16, 0, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 25: 16 Jan (+1 year)
    (23, 0, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 26: 23 Jan (+1 year)
    (30, 0, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 27: 30 Jan (+1 year)
    (6, 1, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 28: 6 Feb (+1 year)
    (13, 1, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 29: 13 Feb (+1 year)
    (20, 1, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 30: 20 Feb (+1 year)
    (27, 1, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 31: 27 Feb (+1 year)
    (6, 2, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 32: 6 Mar (+1 year)
    (9, 2, 1, 1, 2, &[(-1, -1, -1)]), // 33: 9 Mar (+1 year)
    (13, 2, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 34: 13 Mar (+1 year)
    (20, 2, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 35: 20 Mar (+1 year)
    (27, 2, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 36: 27 Mar (+1 year)
    (3, 3, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 37: 3 Apr (+1 year)
    (5, 3, 1, 0, 2, &[(-1, -1, -1)]), // 38: 5 Apr (+1 year)
    (10, 3, 1, 5, 1, &[(5, 0, 2), (-1, -1, -1)]), // 39: 10 Apr (+1 year)
    (24, 3, 1, 5, 1, &[(-1, -1, -1)]), // 40: 24 Apr (+1 year)
    (1, 4, 1, 5, 1, &[(-1, -1, -1)]), // 41: 1 May (+1 year)
];
