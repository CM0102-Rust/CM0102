// ---------- sbF_9: the FA Trophy round table and entrants (eng_fa_trophy.cpp) ----------

/// The FA Trophy rounds: the 3rd round drawn on 8 November and played on 25 November (32 clubs, 16 ties, all new,
/// replays), the 4th drawn 26 November and played 16 January, the 5th drawn 17 January and played 6 February, the
/// semi-finals drawn 7 February and played over two legs 7 days apart from 10 April, the final drawn 11 April and
/// played on 15 May at Wembley [inference: venue 0x4000]; the two-leg tie rules 2 up to the 5th round (4 and 3 after);
/// category 4 up to the 5th round and 6 after; no prize per round (−1). Rounds 0 to 3 also have the word +0x11 = 3
/// (`FA_TROPHY_ROUND_WORD_11`).
pub(crate) const FA_TROPHY_ROUNDS: [EngCcCupCupRound; 5] = [
    cql10r((8, 10, 0, 6), (0x19, 10, 0, 5, 1, 0), 0x14, (0, 0, 2), 4, (0x20, 0x10, 0x20, 0), (2, 1, 0), (0, 0xffff_ffff, 0)), // sbF9: the FA Trophy 3rd round
    cql10r((0x1a, 10, 0, 6), (0x10, 0, 1, 5, 1, 0), 0x1e, (0, 0, 2), 4, (0x10, 8, 0, 0), (2, 0, 0), (0, 0xffff_ffff, 0)),
    cql10r((0x11, 0, 1, 6), (6, 1, 1, 5, 1, 0), 0x28, (0, 0, 2), 4, (8, 4, 0, 0), (2, 0, 0), (0, 0xffff_ffff, 0)),
    cql10r((7, 1, 1, 6), (0xa, 3, 1, 5, 1, 0), 0x82, (0, 0, 4), 6, (4, 2, 0, 0), (1, 2, 7), (0, 0xffff_ffff, 0)),
    cql10r((0xb, 3, 1, 6), (0xf, 4, 1, 5, 1, 0x4000), 0x96, (0, 0, 3), 6, (2, 1, 0, 0), (1, 1, 0), (0, 0xffff_ffff, 0)),
];

/// The word the FA Trophy writes at +0x11 of rounds 0 to 3 (after `cup_round::TWO_LEG_TIE_RULES`; not named yet).
pub(crate) const FA_TROPHY_ROUND_WORD_11: u16 = 3;

/// The body of `eng_fa_trophy_create_round_table`: the single-stage table with `FA_TROPHY_ROUNDS` (the box at line 0xa4
/// of eng_fa_trophy.cpp) and +0x11 = 3 in rounds 0 to 3 (the original writes it among the round's fields).
pub(crate) unsafe fn build_fa_trophy_round_table(this: Cup, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let t = eng_cc_cup_create_single_stage_round_table(this, stage, rounds, extra, out, &FA_TROPHY_ROUNDS, 0x9c4338, 0xa4, "sbF_9 fa trophy rounds");
    if t != 0 {
        for r in 0..4usize {
            write_u16(t + r * cup_round::SIZE + 0x11, FA_TROPHY_ROUND_WORD_11); // +0x11: not named yet
        }
    }
    t
}

/// Rule: the FA Trophy (non-league clubs) has five rounds: 32 clubs in the 3rd round in late November, the 4th in
/// January, the 5th in February with replays, two-legged semi-finals in April and the final on 15 May at a neutral
/// ground [inference: Wembley]; category 4 up to the 5th round and 6 after; no prize per round.
///
/// Only stage −1: `out` = 0 when given, 5 rounds, extra 0, the table (`exe::crt_malloc` of 0x208; out of memory, the box
/// at line 0xa4 and 0) with `FA_TROPHY_ROUNDS` and the year sign-extended (checked by emulation of the original for
/// every stage −128..127 in an odd and an even year: the outputs, the size and every byte written). Other stages: 0.
/// Original: `EngFaTrophy::create_round_table` (0x570ec0, eng_fa_trophy.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn eng_fa_trophy_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    build_fa_trophy_round_table(Cup(this), stage, rounds, extra, out)
}

/// Side by side like `compare_cup_round_table`, also comparing the word +0x11 of each round.
pub(crate) unsafe extern "thiscall" fn compare_eng_fa_trophy_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ENG_FA_TROPHY_CREATE_ROUND_TABLE);
    if stage as u8 != 0xff {
        let a = o(this, stage, rounds, extra, out);
        SCOREBOARD.record(a == 0, || format!("eng_fa_trophy_create_round_table(stage {}) returned {:#x}", stage as u8 as i8, a));
        return a;
    }
    let (mut r2, mut e2) = (*rounds, *extra);
    let mut s2 = if out.is_null() { 0 } else { *out };
    let reg = [(0xb67a34usize, 4usize)];
    let (a, b, equal, _, _) = crate::comparison::side_by_side(&reg, || o(this, stage, rounds, extra, out),
        || build_fa_trophy_round_table(Cup(this), stage, &mut r2, &mut e2, if out.is_null() { core::ptr::null_mut() } else { &mut s2 }));
    let outs = *rounds == r2 && *extra == e2 && (out.is_null() || *out == s2);
    let words = |t: usize| (0..4usize).map(|r| read_u16(t + r * cup_round::SIZE + 0x11)).collect::<Vec<u16>>();
    let table = if a != 0 && b != 0 { eng_cc_cup_written_round_bytes(a, *rounds) == eng_cc_cup_written_round_bytes(b, r2) && words(a) == words(b) } else { a == 0 && b == 0 };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(equal && outs && table, || format!("eng_fa_trophy_create_round_table(stage {}): outs {} ({} x {}) table {}", stage as u8 as i8, outs, *rounds, r2, table));
    a
}

/// True when a club plays in a non-league division of the FA Trophy's nation: a division that is not one of the four
/// Football League divisions, the Conference or the amateur division.
pub(crate) unsafe fn fa_trophy_lower_club(this: Cup, c: usize) -> bool {
    let d = read_usize(c + club::DIVISION);
    let record = read_usize(this.addr() + 4); // the competition record (Comp +4)
    if d == 0 || read_usize(c + club::NATION) != read_usize(record + competition::NATION) {
        return false;
    }
    let id = read_usize(d);
    ![KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION,
        KEY_CLUB_COMP_ENGLISH_CONFERENCE, KEY_CLUB_COMP_A_LOWER_DIVISION].iter().any(|&k| id == read_usize(k))
}

/// Rule: the FA Trophy takes 32 clubs: the ten best clubs of the lower non-league divisions of its nation (the best
/// shuffled among them) and the Conference clubs; it fails (returns 0) when they do not fill the 32 places.
///
/// `cup::TEAM_COUNT` = 32 and the entrant table (`exe::crt_malloc` of 0xc0 into `cup::TEAM_TABLE`; out of memory, the
/// box at line 0x126 and −1). In club order (16-bit index): the clubs with a division, of the competition's nation
/// (`club::NATION` against `competition::NATION` of the cup's record), not in the Premier, First, Second or Third
/// Division, the Conference or the amateur division, into a local pool while it holds fewer than 100 (a signed byte);
/// the pool sorted with its best ten shuffled (`exe::comp_util_sort_and_shuffle_top_clubs`(pool, count, 10)) and its
/// first ten into entries 0 to 9 (status 0, class 0); then the Conference clubs (`KEY_CLUB_COMP_ENGLISH_CONFERENCE`)
/// from entry 10 until the 32 places are full. Returns 1 when they are, else 0.
/// Original: `EngFaTrophy::select_teams` (0x5712b0, eng_fa_trophy.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_fa_trophy_select_teams(this: usize) -> i32 {
    let this = Cup(this);
    this.set_team_count(0x20);
    let t = exe::crt_malloc(0xc0);
    this.set_team_table(t);
    if t == 0 {
        show_error_at(0x9c4338, 0x126);
        return -1;
    }
    covered!("sbF_9 fa trophy entrants");
    // simplification: the original's pool is the uninitialised stack; with fewer than ten lower clubs it would take
    // leftovers where the copy takes nulls (only with the bigger databases, which have more)
    let mut pool = [0usize; 100];
    let mut count = 0i8;
    let mut k = 0i16;
    while (k as i32) < read_i32(G_CLUB_COUNT) {
        let c = club_at(k as isize).addr();
        if fa_trophy_lower_club(this, c) && count < 0x64 {
            pool[count as usize] = c;
            count += 1;
        }
        k = k.wrapping_add(1);
    }
    exe::comp_util_sort_and_shuffle_top_clubs(pool.as_mut_ptr() as usize, count as i16 as u32, 0xa); // sbF9: the best ten non-league clubs
    let mut n = 0i32;
    for &c in &pool[..0xa] {
        add_entrant(this, &mut n, c);
    }
    enter_clubs_pass(this, &mut n, || read_i32(G_CLUB_COUNT), true, |c, _| comp_id_at(c, club::DIVISION) == Some(read_usize(KEY_CLUB_COMP_ENGLISH_CONFERENCE)));
    (n == this.team_count() as i32) as i32
}

/// Comparer for `eng_fa_trophy_select_teams`: only the original (it allocates the table and shuffles); returns the same
/// as the plan (32 places filled), every Conference club of the plan in entries 10 on and ten other clubs before them.
pub(crate) unsafe extern "thiscall" fn compare_eng_fa_trophy_select_teams(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_ENG_FA_TROPHY_SELECT_TEAMS);
    let conference: Vec<usize> = (0..read_i32(G_CLUB_COUNT).max(0) as isize).map(|k| club_at(k).addr()).filter(|&c| comp_id_at(c, club::DIVISION) == Some(read_usize(KEY_CLUB_COMP_ENGLISH_CONFERENCE))).take(0x16).collect();
    let r = o(this);
    let t = Cup(this);
    let got: Vec<usize> = if t.team_table() != 0 { (0..0x20).map(|k| read_usize(t.team_table() + k * 6)).collect() } else { Vec::new() };
    let ok = r == (conference.len() == 0x16) as i32 && got.len() == 0x20 && got[0xa..0xa + conference.len()] == conference[..];
    SCOREBOARD.record(ok, || format!("eng_fa_trophy_select_teams({:#x}) returned {}; conference {}", this, r, conference.len()));
    r
}

// ---------- sbF_10: the FA Trophy constructor and turnover (eng_fa_trophy.cpp) ----------

/// The FA Trophy constructor plan: vtable 0x969bc8, 3 substitutes named and 3 allowed, the English discipline rules,
/// EngFaTrophy::select_teams (0x5712b0; failing on 0), a 300,000 prize fund, the final ranking and the boxes at lines
/// 0x4b, 0x59 and 0x60 of eng_fa_trophy.cpp.
pub(crate) const FA_TROPHY_CONSTRUCTOR: IrishCupConstructor = IrishCupConstructor { vtable: 0x969bc8, bench: Some((3, 3)), discipline: discipline_rule::ENGLAND,
    entrants: 0x5712b0, fails_when_negative: false, prize: Some(0x493e0), rank: true, file: 0x9c4338, rows: [0x4b, 0x59, 0x60] }; // sbF10: the FA Trophy

/// Rule: the FA Trophy is a cup of one nation's non-league clubs of the game's year, with a prize fund of 300,000, 3
/// substitutes on the bench and 3 substitutions, under the English discipline rules; with nothing saved, its 32
/// entrants, the rounds, the tie tree, the statistics and the final ranking are made.
///
/// `construct_irish_cup` with `FA_TROPHY_CONSTRUCTOR` (checked instruction by instruction against NirCup::NirCup: only
/// the vtable, the discipline rule, the entrant routine, the prize fund, the file and the box lines change).
/// Original: `EngFaTrophy::EngFaTrophy` (0x570c00, eng_fa_trophy.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_eng_fa_trophy(this: usize, year: u32, record: usize) -> usize {
    construct_irish_cup(Cup(this), year, record, &FA_TROPHY_CONSTRUCTOR, "sbF_10 fa trophy new")
}

pub(crate) unsafe extern "thiscall" fn compare_construct_eng_fa_trophy(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ENG_FA_TROPHY);
    compare_irish_cup_constructor("construct_eng_fa_trophy", this, year, record, &FA_TROPHY_CONSTRUCTOR, || o(this, year, record))
}

/// Rule: at the season turn the FA Trophy is rebuilt: last edition's tables are freed, the statistics archived, the
/// year goes up by one and the entrants, the rules, the tie tree and the predicted positions are made again.
///
/// The knockout cups' turnover (`start_new_cup_season`, checked instruction by instruction against NirCup's: only the
/// entrant routine, EngFaTrophy::select_teams 0x5712b0, the file and the box lines 0x1b3, 0x1ba and 0x1c1 change).
/// Original: `EngFaTrophy::start_new_season` (0x5714a0, eng_fa_trophy.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_fa_trophy_start_new_season(this: usize) -> u32 {
    start_new_cup_season(Cup(this), 0x5712b0, 0x9c4338, [0x1b3, 0x1ba, 0x1c1], 1, "sbF_10 fa trophy turnover")
}

pub(crate) unsafe extern "thiscall" fn compare_eng_fa_trophy_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ENG_FA_TROPHY_START_NEW_SEASON);
    compare_cup_new_season("eng_fa_trophy_start_new_season", Cup(this), || o(this))
}

// ---------- rx10_1: the Football Conference constructor, rules and table (eng_conf.cpp) ----------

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
    let l = League(this);
    let p = &CONFERENCE_DIVISION;
    exe::new_league(l);
    write_usize(this + league::COMPETITION, record);
    write_usize(this, p.vtable);
    l.set_year(year as u16 as i16);
    l.set_discipline_rule(discipline_rule::ENGLAND);
    if exe::league_load_from_temp_file(l, 1) != 0 {
        return this;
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
    if set_up_rules(this) == 0 {
        show_error_at(p.source_file, p.box_lines[0]);
        return this;
    }
    if create_table(this) == 0 {
        show_error_at(p.source_file, p.box_lines[1]);
        return this;
    }
    if exe::league_create_fixtures(l) == 0 {
        show_error_at(p.source_file, p.box_lines[2]);
        return this;
    }
    if exe::league_sort_table(l, 0) == 0 {
        show_error_at(p.source_file, p.box_lines[3]);
        return this;
    }
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, l) } else { 0 };
    l.set_comp_stats(s);
    if s == 0 {
        show_error_at(p.source_file, p.box_lines[4]);
        return this;
    }
    exe::league_set_predicted_positions(l);
    this
}

/// Comparer for `construct_eng_conf`: only the original (it allocates and loads), then the plan
/// (`compare_english_constructor` with `CONFERENCE_DIVISION`: the vtable, the year, the record, the discipline rule,
/// the ground minimums and no extra stage).
pub(crate) unsafe extern "thiscall" fn compare_construct_eng_conf(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ENG_CONF);
    compare_english_constructor("construct_eng_conf", League(this), year, record, &CONFERENCE_DIVISION, || o(this, year, record))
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

// ---------- rx10_2: the Football Conference schedule (eng_conf.cpp) ----------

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

// ---------- rx10_3: the Football Conference season turnover (eng_conf.cpp) ----------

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

// ---------- rx13_15: the Conference's exchange with its feeder divisions (eng_prm.cpp) ----------

/// The divisions whose clubs are not Conference candidates: the generic lower division, the four Football League
/// divisions and the Conference itself.
const CONFERENCE_FEEDER_EXCLUDED: [usize; 6] = [KEY_CLUB_COMP_A_LOWER_DIVISION, KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION,
    KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION, KEY_CLUB_COMP_ENGLISH_CONFERENCE];

/// Whether a club may go up to the Conference: it has a division and a nation, the division is not one of
/// `CONFERENCE_FEEDER_EXCLUDED` and the nation is England.
unsafe fn conference_candidate(c: Club) -> bool {
    let d = read_usize(c.addr() + club::DIVISION);
    let nation = read_usize(c.addr() + club::NATION);
    d != 0 && nation != 0 && !CONFERENCE_FEEDER_EXCLUDED.iter().any(|&k| read_u32(d) == read_u32(k)) && read_u32(nation) == read_u32(KEY_NATION_ENGLAND)
}

/// rule: at the season turnover with a played Conference, the best English club of each of up to three feeder
/// divisions below it goes up to the Conference (one per division, the strongest first), and the Conference's
/// relegated clubs go down into those divisions, the first relegated to the first division that sent a club up, and so
/// on, three at most
///
/// The Conference is the object of [`KEY_CLUB_COMP_ENGLISH_CONFERENCE`] (`G_COMP_OBJECT_TABLE`). A list of
/// `G_CLUB_COUNT` × 4 bytes (`exe::crt_malloc`; out of memory, the box of eng_prm.cpp line 0x2f9 and it returns) takes,
/// in club table order, every `conference_candidate`. None: the list is freed. Otherwise it is sorted
/// (`exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 3)) and, in that order, a club whose division already sent one
/// is skipped; else its division takes the first free slot of three and the club goes up (League::move_club_to_division
/// `exe::league_move_club_to_division`(this, club, the Conference record, 1)); the loop ends when the third slot is
/// taken. Then, while a slot is left, every Conference row with `league_table_row::STATUS` 3 sends its club down to the
/// next slot's division (League::relegate_club_to_division `exe::league_relegate_club_to_division`(this, club, division,
/// 1)). The list is freed. Defect of the original: with fewer than three feeder divisions found, a relegated club gets
/// the empty slot (division 0); the original also keeps the first candidate's division in a register it never reads.
/// Original: `EngPrm::exchange_conference_feeder_clubs` (0x5750a0, eng_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_prm_exchange_conference_feeder_clubs(this: usize) {
    let this = League(this);
    let conference = League(comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE));
    let mut feeders = [0usize; 3];
    let list = exe::crt_malloc((read_i32(G_CLUB_COUNT) as u32).wrapping_mul(4));
    if list == 0 {
        show_error_at(0x9c43b0, 0x2f9);
        return;
    }
    let mut n = 0i16;
    for i in 0..read_i32(G_CLUB_COUNT).max(0) as usize {
        let c = Club(read_usize(G_CLUB_TABLE) + i * club::SIZE);
        if conference_candidate(c) {
            write_usize(list + n as usize * 4, c.addr());
            n = n.wrapping_add(1);
        }
    }
    if n == 0 {
        exe::crt_free(list);
        return;
    }
    covered!("rx13_15 conference feeders");
    exe::comp_util_sort_and_shuffle_top_clubs(list, n as u16 as u32, 3);
    let conference_record = comp_record_of_key(KEY_CLUB_COMP_ENGLISH_CONFERENCE);
    for k in 0..n.max(0) as usize {
        let c = read_usize(list + k * 4);
        let d = read_usize(c + club::DIVISION);
        if d != 0 && feeders.contains(&d) {
            continue; // rx13_15: one club per feeder division
        }
        let slot = feeders.iter().position(|&f| f == 0);
        if let Some(s) = slot {
            feeders[s] = d;
        }
        exe::league_move_club_to_division(this, c, conference_record, 1);
        if slot == Some(2) {
            break;
        }
    }
    let mut taken = 0usize;
    let mut i = 0i32;
    while i < conference.club_count() as i32 && taken < 3 {
        let row = exe::league_get_table_row(conference, i);
        if read_u8(row + league_table_row::STATUS) == 3 {
            covered!("rx13_15 conference relegated to a feeder");
            exe::league_relegate_club_to_division(this, read_usize(exe::league_get_table_row(conference, i)), feeders[taken], 1);
            taken += 1;
        }
        i += 1;
    }
    exe::crt_free(list);
}

/// Comparer for `eng_prm_exchange_conference_feeder_clubs`: only the original runs (it draws in the sort and moves
/// clubs); afterwards the first three Conference rows with status 3 must hold clubs no longer in the Conference.
pub(crate) unsafe extern "thiscall" fn compare_eng_prm_exchange_conference_feeder_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ENG_PRM_EXCHANGE_CONFERENCE_FEEDER_CLUBS)(this);
    let conference = League(comp_by_global(KEY_CLUB_COMP_ENGLISH_CONFERENCE));
    let record = comp_record_of_key(KEY_CLUB_COMP_ENGLISH_CONFERENCE);
    let wrong: Vec<usize> = (0..conference.club_count().max(0) as i32)
        .map(|i| exe::league_get_table_row(conference, i))
        .filter(|&row| read_u8(row + league_table_row::STATUS) == 3)
        .take(3)
        .map(|row| read_usize(row))
        .filter(|&c| read_usize(c + club::DIVISION) == record)
        .collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("eng_prm_exchange_conference_feeder_clubs({:#x}) relegated clubs still in the Conference: {:x?}", this, wrong));
}

/// `database_shuffle_player_records` (0x533080, cdecl()).
pub(crate) const FN_DATABASE_SHUFFLE_PLAYER_RECORDS: usize = 0x533080;

/// `database_shuffle_squad_player_attributes` (0x533710, cdecl()).
pub(crate) const FN_DATABASE_SHUFFLE_SQUAD_PLAYER_ATTRIBUTES: usize = 0x533710;


/// The international caps and goals of a fake player, made plausible for his age, ability and reputation.
///
/// Caps (`staff::INT_APPS`): none yet, a player with `.current_ability()` above 140 and `staff::AGE` above 20 gets a
/// random(3) with one chance in 4 (random(4) = 0); with caps, by his age today (`exe::database_get_staff_age` with
/// `G_CURRENT_DATE`): below 20, below 30 with ability below 80, or below 26 with `.home_reputation()` below 4750 lose
/// them; below 25 with more than 10 caps random(5); otherwise caps − random(caps). Goals (`staff::INT_GOALS`), when he
/// has some: none without caps; more than 4 and neither attacker nor attacking midfielder (rating 20) gives 1; more goals
/// than caps gives random(caps) to an attacker and none otherwise; else one chance in 3 (random(3) = 0) of
/// random(3) + 1 more, otherwise 1 + random(goals) fewer (the byte wraps). No caps, no goals.
unsafe fn fake_player_caps(s: Staff) {
    let p = s.player();
    let age = || exe::database_get_staff_age(s, G_CURRENT_DATE as *const u16);
    let mut caps = read_u8(s.addr() + staff::INT_APPS);
    if caps == 0 {
        if p.current_ability() > 0x8c && read_i8(s.addr() + staff::AGE) > 0x14 && random(4) == 0 {
            caps = random(3) as u8;
        }
    } else if age() < 0x14 || (age() < 0x1e && p.current_ability() < 0x50) || (age() < 0x1a && p.home_reputation() < 0x128e) {
        caps = 0;
    } else if age() < 0x19 && caps > 10 {
        caps = random(5) as u8;
    } else {
        covered!("rxs1_9 fake player keeps fewer caps");
        caps = caps.wrapping_sub(random(caps as i32) as u8); // rxs1_9: fewer caps
    }
    write_u8(s.addr() + staff::INT_APPS, caps);
    let mut goals = read_u8(s.addr() + staff::INT_GOALS);
    if goals != 0 {
        let striker = read_i8(p.addr() + player_sheet::ATTACKER) == 0x14;
        goals = if caps == 0 {
            0
        } else if goals > 4 && !striker && read_i8(p.addr() + player_sheet::ATTACKING_MIDFIELDER) != 0x14 {
            1
        } else if goals > caps {
            if striker { random(caps as i32) as u8 } else { 0 }
        } else if random(3) != 0 {
            goals.wrapping_add(0xffu8.wrapping_sub(random(goals as i32) as u8))
        } else {
            goals.wrapping_add(random(3) as u8 + 1)
        };
        write_u8(s.addr() + staff::INT_GOALS, goals);
    }
    if caps == 0 {
        write_u8(s.addr() + staff::INT_GOALS, 0);
    }
}

/// Replaces the real people with fake ones ("Use Real Players: No", or the German setup flag).
///
/// `database_apply_fake_players()`, from the game setup: first the player records are shuffled
/// (`database_shuffle_player_records`); then every person with a nation gets a random first and second name of it
/// (`exe::database_pick_first_name_for_nation` / `..._second_name_...`, kept only when not empty) and the empty common
/// name (`free_record`); then the squad players' attributes are shuffled (`database_shuffle_squad_player_attributes`);
/// last, every person with a nation and a player sheet gets plausible caps and goals (`fake_player_caps`) and his
/// `staff::WAGE` and `staff::VALUE` zeroed.
/// Original: `database_apply_fake_players` (0x532e00, Database.cpp, cdecl).
pub(crate) unsafe extern "C" fn database_apply_fake_players() {
    let call = |f: usize| {
        let g: unsafe extern "C" fn() = core::mem::transmute(f);
        g()
    };
    call(FN_DATABASE_SHUFFLE_PLAYER_RECORDS);
    for k in 0..read_i32(G_STAFF_COUNT) {
        let s = staff_at(k as isize);
        let nation = read_usize(s.addr() + staff::NATION);
        if nation == 0 {
            continue;
        }
        let first = exe::database_pick_first_name_for_nation(nation);
        if first != 0 && read_u8(first) != 0 {
            write_usize(s.addr() + staff::FIRST_NAME, first);
        }
        let second = exe::database_pick_second_name_for_nation(nation);
        if second != 0 && read_u8(second) != 0 {
            write_usize(s.addr() + staff::SECOND_NAME, second);
        }
        write_usize(s.addr() + staff::COMMON_NAME, free_record());
    }
    call(FN_DATABASE_SHUFFLE_SQUAD_PLAYER_ATTRIBUTES);
    for k in 0..read_i32(G_STAFF_COUNT) {
        let s = staff_at(k as isize);
        if read_usize(s.addr() + staff::NATION) == 0 || s.player().is_null() {
            continue;
        }
        fake_player_caps(s);
        write_u32(s.addr() + staff::WAGE, 0);
        write_u32(s.addr() + staff::VALUE, 0);
    }
}

/// Comparer for `database_apply_fake_players`: the original only (it draws and rewrites the whole staff table once,
/// at the setup), then what it guarantees is checked: every person with a nation and a player sheet has no wage, no
/// value and no goals without caps.
pub(crate) unsafe extern "C" fn compare_database_apply_fake_players() {
    original_fn::<unsafe extern "C" fn()>(IDX_DATABASE_APPLY_FAKE_PLAYERS)(); // simplification: original only
    let bad = (0..read_i32(G_STAFF_COUNT)).map(|k| staff_at(k as isize)).find(|&s| {
        read_usize(s.addr() + staff::NATION) != 0 && !s.player().is_null()
            && (read_u32(s.addr() + staff::WAGE) != 0 || read_u32(s.addr() + staff::VALUE) != 0
                || (read_u8(s.addr() + staff::INT_APPS) == 0 && read_u8(s.addr() + staff::INT_GOALS) != 0))
    });
    SCOREBOARD.record(bad.is_none(), || format!("database_apply_fake_players: person {:#x} keeps a wage, a value or goals without caps", bad.map_or(0, |s| s.addr())));
}

/// Swaps the records of random pairs of players, keeping in place their ids, their club jobs, their abilities and, by
/// a coin, their dates of birth, when the nationality rules allow it.
///
/// `database_shuffle_player_records()`: staff count × 16 (`rdata::F64_16`, truncated) tries of two random people
/// (random(staff count) twice). A try counts when they differ, both have a player sheet (`staff::PLAYER`), both or
/// neither have a non-player sheet (`staff::NON_PLAYER`) and both have a club job (`staff::CLUB_JOB`). When the clubs'
/// nation (`club::NATION`) or division (`club::DIVISION`) differ, the two must have the same
/// `exe::database_is_staff_eu_national` (with 0) and each must pass `exe::database_is_staff_foreign` (his club's nation,
/// 1). Then the 110-byte records are swapped (the second through `Staff::operator=`), the ids (+0) and the club jobs
/// swapped back, with random(2) ≠ 0 the dates of birth swapped back too, and the current and potential abilities of
/// the two player sheets swapped (so the abilities stay with the record's place).
/// Original: `database_shuffle_player_records` (0x533080, Database.cpp, cdecl).
pub(crate) unsafe extern "C" fn database_shuffle_player_records() {
    let assign: unsafe extern "thiscall" fn(usize, usize) -> usize = core::mem::transmute(FN_STAFF_ASSIGN);
    let tries = ftol(read_i32(G_STAFF_COUNT) as f64 * read_f64(rdata::F64_16));
    let mut left = tries;
    while left > 0 {
        let (i, j) = (random(read_i32(G_STAFF_COUNT)), random(read_i32(G_STAFF_COUNT)));
        left -= 1;
        if i == j {
            continue;
        }
        let (a, b) = (staff_at(i as isize), staff_at(j as isize));
        if a.player().is_null() || b.player().is_null() {
            continue;
        }
        if (read_usize(a.addr() + staff::NON_PLAYER) != 0) != (read_usize(b.addr() + staff::NON_PLAYER) != 0) {
            continue;
        }
        let (ca, cb) = (read_usize(a.addr() + staff::CLUB_JOB), read_usize(b.addr() + staff::CLUB_JOB));
        if ca == 0 || cb == 0 {
            continue;
        }
        let (na, nb) = (read_u32(ca + club::NATION), read_u32(cb + club::NATION));
        if na != nb || read_u32(ca + club::DIVISION) != read_u32(cb + club::DIVISION) {
            if exe::database_is_staff_eu_national(a, 0usize) != exe::database_is_staff_eu_national(b, 0usize)
                || exe::database_is_staff_foreign(a, na as usize, 1) == 0
                || exe::database_is_staff_foreign(b, nb as usize, 1) == 0
            {
                continue;
            }
        }
        covered!("rxs1_9 player records swapped");
        let mut kept = [0u8; 0x6e]; // record a, by value
        core::ptr::copy_nonoverlapping(a.addr() as *const u8, kept.as_mut_ptr(), 0x6e);
        core::ptr::copy_nonoverlapping(b.addr() as *const u8, a.addr() as *mut u8, 0x6e);
        assign(b.addr(), kept.as_ptr() as usize);
        for field in [0, staff::CLUB_JOB] {
            let (x, y) = (read_u32(a.addr() + field), read_u32(b.addr() + field));
            write_u32(a.addr() + field, y);
            write_u32(b.addr() + field, x);
        }
        if random(2) != 0 {
            let born = read_u64(a.addr() + staff::DATE_OF_BIRTH); // rxs1_9: the dates of birth stay
            write_u64(a.addr() + staff::DATE_OF_BIRTH, read_u64(b.addr() + staff::DATE_OF_BIRTH));
            write_u64(b.addr() + staff::DATE_OF_BIRTH, born);
        }
        let (pa, pb) = (a.player(), b.player());
        let (current, potential) = (pa.current_ability(), pa.potential_ability());
        pa.set_current_ability(pb.current_ability());
        pa.set_potential_ability(pb.potential_ability());
        pb.set_current_ability(current);
        pb.set_potential_ability(potential);
    }
}

/// Comparer for `database_shuffle_player_records`: the original only (thousands of draws over the staff table), then
/// what it guarantees is checked: every record keeps its id (+0) and its club job.
pub(crate) unsafe extern "C" fn compare_database_shuffle_player_records() {
    let place = |k: i32| {
        let s = staff_at(k as isize);
        (read_u32(s.addr()), read_u32(s.addr() + staff::CLUB_JOB))
    };
    let before: Vec<(u32, u32)> = (0..read_i32(G_STAFF_COUNT)).map(place).collect();
    original_fn::<unsafe extern "C" fn()>(IDX_DATABASE_SHUFFLE_PLAYER_RECORDS)(); // simplification: original only
    let bad = (0..before.len() as i32).find(|&k| place(k) != before[k as usize]);
    SCOREBOARD.record(bad.is_none(), || format!("database_shuffle_player_records: the record at {} changed its id or club job", bad.unwrap_or(-1)));
}

/// Swaps attributes between random similar squad mates of every club, then rebalances every player.
///
/// `database_shuffle_squad_player_attributes()`: for each club (`G_CLUB_COUNT`), 100 tries of two random squad places
/// (random(50) twice, `club::SQUAD`). Both must be people with a player sheet; with caps (`staff::INT_APPS`) on either,
/// their `.current_ability()` may differ by 10 at most; their `staff::AGE` by 4 at most. Then, each with a coin
/// (random(2) ≠ 0): pace and acceleration swapped; stamina swapped; jumping and heading swapped (only when the first is
/// not a defender rated 20, tested before the coin); and always the current and potential abilities swapped. Last,
/// every person with a player sheet is rebalanced (`exe::staff_normalise_player_physical_attributes`, then
/// `exe::staff_normalise_player_attributes`).
/// Original: `database_shuffle_squad_player_attributes` (0x533710, Database.cpp, cdecl).
pub(crate) unsafe extern "C" fn database_shuffle_squad_player_attributes() {
    let swap_byte = |a: PlayerSheet, b: PlayerSheet, field: usize| {
        let x = read_u8(a.addr() + field);
        write_u8(a.addr() + field, read_u8(b.addr() + field));
        write_u8(b.addr() + field, x);
    };
    for c in 0..read_i32(G_CLUB_COUNT) {
        let club = club_at(c as isize);
        for _ in 0..100 {
            let i = random(0x32);
            let a = Staff(read_usize(club.addr() + club::SQUAD + i as usize * 4));
            let j = random(0x32);
            let b = Staff(read_usize(club.addr() + club::SQUAD + j as usize * 4));
            if a.is_null() || a.player().is_null() || b.is_null() || b.player().is_null() {
                continue;
            }
            let (pa, pb) = (a.player(), b.player());
            let capped = read_u8(a.addr() + staff::INT_APPS) != 0 || read_u8(b.addr() + staff::INT_APPS) != 0;
            if capped && (pa.current_ability() as i32 - pb.current_ability() as i32).abs() > 10 {
                continue;
            }
            if (read_i8(a.addr() + staff::AGE) as i32 - read_i8(b.addr() + staff::AGE) as i32).abs() > 4 {
                continue;
            }
            if random(2) != 0 {
                swap_byte(pa, pb, player_sheet::PLAYER_PACE);
                swap_byte(pa, pb, player_sheet::ACCELERATION);
            }
            if random(2) != 0 {
                swap_byte(pa, pb, player_sheet::STAMINA);
            }
            if read_i8(pa.addr() + player_sheet::DEFENDER) != 0x14 && random(2) != 0 {
                swap_byte(pa, pb, player_sheet::JUMPING);
                swap_byte(pa, pb, player_sheet::HEADING);
            }
            covered!("rxs1_9 squad mates swap abilities");
            let (current, potential) = (pa.current_ability(), pa.potential_ability()); // rxs1_9: the abilities swapped
            pa.set_current_ability(pb.current_ability());
            pa.set_potential_ability(pb.potential_ability());
            pb.set_current_ability(current);
            pb.set_potential_ability(potential);
        }
    }
    for k in 0..read_i32(G_STAFF_COUNT) {
        let s = staff_at(k as isize);
        if !s.player().is_null() {
            exe::staff_normalise_player_physical_attributes(s);
            exe::staff_normalise_player_attributes(s);
        }
    }
}

/// Comparer for `database_shuffle_squad_player_attributes`: the original only (draws over every squad and rebalances
/// every player once, at the setup).
pub(crate) unsafe extern "C" fn compare_database_shuffle_squad_player_attributes() {
    original_fn::<unsafe extern "C" fn()>(IDX_DATABASE_SHUFFLE_SQUAD_PLAYER_ATTRIBUTES)() // simplification: original only
}
