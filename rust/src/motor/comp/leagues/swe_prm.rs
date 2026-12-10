use super::*;

/// The Swedish turnover, led by the Allsvenskan: the promotion and relegation chain (with 0); with a playable Second
/// Division the unnamed step 0x890b40, otherwise three regional clubs promoted to the Superettan
/// (`swe_prm_promote_regional_clubs_to_first_division` 0x890980); the division tiers limited
/// (League::limit_club_division_tier(1, 3, −3, 1)) and the Second Division sections dealt again
/// (`swe_prm_assign_second_division_sections` 0x890c70); the Allsvenskan rebuilt for the next year; then the
/// Superettan turnover and the Second Division's (when it exists), the predicted positions, the board expectations and
/// the referee renewal.
///
/// `SwePrm::start_new_season()`: `top_division_turnover` with, before, virtual
/// `league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN`(0), 0x890b40 or 0x890980 by the Second Division object
/// (`G_COMP_OBJECT_TABLE` by `KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION`), `exe::league_limit_club_division_tier`(1, 3, −3,
/// 1) and 0x890c70 (all thiscall); the table `SwePrm::create_table` (0x890430) and the boxes of swe_prm.cpp (0xa8b578)
/// at 0x1ba, 0x1c1, 0x1c7, 0x1ce; after, the Superettan's start_new_season (no null check) and the Second Division's
/// (only when it exists).
/// Original: `SwePrm::start_new_season` (0x8905f0, swe_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_prm_start_new_season(this: usize) -> u32 {
    let this = League(this);
    top_division_turnover(this, || {
        covered!("mwe_14 swedish turnover");
        promotion_relegation_chain(this, 0);
        if comp_by_global(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION) != 0 {
            covered!("mwe_14 swedish second division playable");
            call_on_league(0x890b40, this);
        } else {
            call_on_league(0x890980, this); // mwe14: the regional clubs promoted
        }
        exe::league_limit_club_division_tier(this, 1, 3, -3, 1);
        call_on_league(0x890c70, this);
    }, 0x890430, 0xa8b578, [0x1ba, 0x1c1, 0x1c7, 0x1ce], || {
        bra_nat_first_call_virtual_no_args(comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION), comp_vtable::START_NEW_SEASON);
        start_new_season_of(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION);
    })
}

/// Comparer for `swe_prm_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_SWE_PRM_START_NEW_SEASON);
    compare_state_league_new_season("swe_prm_start_new_season", League(this), || o(this))
}

/// Sets up the rules of the Swedish Premier Division (Allsvenskan, 14 clubs): two legs, 3 points for a win, tie-breaks
/// goal difference and goals for; nobody goes up, the 12th plays the relegation play-off and the bottom 2 go down to
/// the Superettan; 5 substitutes and 3 substitutions.
///
/// `SwePrm::set_up_rules()`: the writes of `swedish_premier_rules` and the main-stage round table (virtual
/// `comp_vtable::CREATE_SCHEDULE`) into `league::ROUND_DATES`. Returns 1.
/// Original: `SwePrm::set_up_rules` (0x890550, swe_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_prm_set_up_rules(this: usize) -> u32 {
    covered!("mwe_3 swedish premier rules");
    eng_prm_apply_league_rules(League(this), &swedish_premier_rules())
}

/// Comparer for `swe_prm_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_SWE_PRM_SET_UP_RULES);
    eng_prm_compare_league_rules("swe_prm_set_up_rules", League(this), swedish_premier_rules(), || o(this), || swe_prm_set_up_rules(this))
}

/// Builds the Swedish Premier Division (Allsvenskan): discipline rule 28 (the Swedish league one), the league only; with
/// no saved state, it first files every Second Division section club under the Second Division (the section kept as
/// the reserve division) and every other Swedish club outside the top three divisions under the lower division; then
/// the rules, the table, the fixtures, the order, the stats and the predicted positions.
///
/// `SwePrm::SwePrm(year, record)`: League::League (`exe::new_league`), the record (`league::COMPETITION`), the vtable
/// 0x970198, the year (word) and the discipline byte 0x1c; the saved state (`exe::league_load_from_temp_file`, push 1)
/// ends it. Otherwise, for each of the first `G_CLUB_COUNT` − 2 × `G_NATION_COUNT` club records (`club::SIZE` bytes
/// from `G_CLUB_TABLE`, the count re-read each turn), the filing of `swedish_club_filing` (the new division as the
/// competition record, `G_CLUB_COMP_TABLE` + id × 0x6b); then stage index 0xff, current stage −1, no extra stages,
/// `SwePrm::set_up_rules` (0x890550) and `SwePrm::create_table` (0x890430) (direct, thiscall, ret 0),
/// `exe::league_create_fixtures`, `exe::league_sort_table`(0), the Comp_Stats into `+8` and
/// `exe::league_set_predicted_positions`; each failing step shows the box of swe_prm.cpp (0xa8b578) at lines 0x82,
/// 0x89, 0x90, 0x98, 0x9f and returns. Returns this.
/// Original: `SwePrm::SwePrm` (0x88fb10, swe_prm.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_swe_prm(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), 0x970198);
    this.set_year((year as u16) as i16);
    this.set_discipline_rule(discipline_rule::SWEDEN_LEAGUE);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this.addr();
    }
    covered!("mwe_5 new allsvenskan");
    let mut i = 0i32;
    let mut c = read_usize(G_CLUB_TABLE);
    while i < swedish_filing_count() {
        if let Some((division, section)) = swedish_club_filing(c) {
            if let Some(s) = section {
                write_usize(c + club::RESERVE_DIVISION, s);
            }
            write_usize(c + club::DIVISION, division);
        }
        i += 1;
        c += club::SIZE;
    }
    this.set_stage_index(stage_index::MAIN);
    this.set_current_stage(0xffff_ffff);
    this.set_stage_count(0);
    this.set_stages(0);
    let file = 0xa8b578;
    if swe_prm_call(0x890550, this) == 0 {
        show_error_at(file, 0x82);
        return this.addr();
    }
    if swe_prm_call(0x890430, this) == 0 {
        show_error_at(file, 0x89);
        return this.addr();
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(file, 0x90);
        return this.addr();
    }
    if exe::league_sort_table(this, 0) == 0 {
        show_error_at(file, 0x98);
        return this.addr();
    }
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, this) } else { 0 };
    this.set_comp_stats(s);
    if s == 0 {
        show_error_at(file, 0x9f);
        return this.addr();
    }
    exe::league_set_predicted_positions(this);
    this.addr()
}

/// Comparer for `construct_swe_prm`: only the original runs (it allocates); the filing is planned beforehand and
/// checked club by club afterwards, with the fields of `compare_division_league_ctor`.
pub(crate) unsafe extern "thiscall" fn compare_construct_swe_prm(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_SWE_PRM);
    let loaded = league_will_load_saved_state(record);
    let mut plan: Vec<(usize, usize, usize)> = Vec::new();
    if !loaded {
        let mut c = read_usize(G_CLUB_TABLE);
        for _ in 0..swedish_filing_count().max(0) {
            if let Some((d, s)) = swedish_club_filing(c) {
                plan.push((c, d, s.unwrap_or(read_usize(c + club::RESERVE_DIVISION))));
            }
            c += club::SIZE;
        }
    }
    let p = LeagueDivision { vtabela: 0x970198, discipline: discipline_rule::SWEDEN_LEAGUE, rules: 0x890550, table: 0x890430, file: 0xa8b578, rows: [0x82, 0x89, 0x90, 0x98, 0x9f], low: false };
    let r = compare_division_league_ctor("construct_swe_prm", League(this), year, record, &p, || o(this, year, record));
    let wrong: Vec<&(usize, usize, usize)> = plan.iter().filter(|&&(c, d, s)| read_usize(c + club::DIVISION) != d || read_usize(c + club::RESERVE_DIVISION) != s).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("construct_swe_prm({:#x}) filing: {} clubs planned, wrong (club, division, reserve) = {:x?}", this, plan.len(), &wrong[..wrong.len().min(8)]));
    r
}

/// Creates the Swedish Premier Division table: 14 clubs, those of the division in database order; the prize fund by a
/// share of 50,000 per place; no TV money.
///
/// `SwePrm::create_table()`: the same body (`eng_prm_fill_league_table`) with `KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION`,
/// the box of swe_prm.cpp (0xa8b578) line 0x143 and the share 50,000.
/// Original: `SwePrm::create_table` (0x890430, swe_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_prm_create_table(this: usize) -> u32 {
    covered!("mwe_6 allsvenskan table");
    eng_prm_fill_league_table(League(this), 0xe, 0xa8b578, 0x143, KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION, 0xc350, || ()) // mwe6: the Allsvenskan prize share
}

/// Comparer for `swe_prm_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_SWE_PRM_CREATE_TABLE);
    eng_prm_compare_league_table("swe_prm_create_table", League(this), 0xe, KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION, 0xc350, || o(this))
}

/// The Allsvenskan schedule: 26 rounds (14 clubs, two legs), from 6 April to 8 November, on Sundays, with one Tuesday round in June; no TV slots and no play-offs (main stage only).
///
/// `SwePrm::create_schedule(stage, &rounds, &extra, &league)`: at stage −1 (0xff), `*league` = 1 (when given), 26 rounds,
/// extra 0 and the table (`exe::crt_malloc` of 0x69a = 26 × 0x41; out of memory: the box of swe_prm.cpp (0xa8b578) line 0xdb and 0),
/// filled round by round from `ALLSVENSKAN_ROUNDS` (`eng_first_set_league_rounds`: League round date `exe::league_round_set_date`(t,
/// i, day, month, years, weekday, code, year, 0) and the TV slots `exe::league_round_set_match_slot`(t, i, j, a, b,
/// c, 0), the list closed by (−1, −1, −1); both cdecl); the year is the league's (`.year()`, the original pushes the
/// word with garbage above it: the date only reads the word). Any other stage: 0 and nothing written. 
/// Original: `SwePrm::create_schedule` (0x88feb0, swe_prm.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn swe_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    if stage as u8 != 0xff {
        return 0;
    }
    if !league.is_null() {
        *league = 1;
    }
    *rounds = 0x1a;
    *extra = 0;
    let t = exe::crt_malloc(0x69a);
    if t == 0 {
        show_error_at(0xa8b578, 0xdb);
        return 0;
    }
    covered!("mwe_12 allsvenskan schedule");
    let year = (League(this).year() as u16) as u32;
    eng_first_set_league_rounds(t, year, 0, &ALLSVENSKAN_ROUNDS); // mwe12: the Allsvenskan rounds
    t
}

/// Comparer for `swe_prm_create_schedule`: side by side (`compare_league_round_table`: the original with the caller's outputs, the copy
/// with its own; the outputs and the written round bytes equal; the copy's table freed).
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_SWE_PRM_CREATE_SCHEDULE);
    compare_league_round_table("swe_prm_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| swe_prm_create_schedule(this, stage, r, e, l))
}

/// The rule writes of the Swedish Premier Division (Allsvenskan, 14 clubs), in the original's order.
///
/// Two legs, 3 points for a win and 1 for a draw, league matches, no match rule flags and no round draw rules, club
/// sides; tie-breaks goal difference and goals for (the third code 0 ends the list); nobody goes up, no promotion
/// play-off, 1 club to the relegation play-off (the 12th, against the Superettan's 3rd) and 2 relegated; the First
/// Division below; the squad flags 2, 3 substitutions and 5 substitutes named.
pub(crate) unsafe fn swedish_premier_rules() -> Vec<(usize, u8, u32)> {
    let mut v = vec![(league::LEGS, 2, 2)];
    v.push((league::WIN_POINTS, 1, 3)); // mwe3: the Allsvenskan gives 3 points for a win
    v.extend_from_slice(&[(league::DRAW_POINTS, 1, 1), (league::MATCH_CATEGORY, 1, 2), (league::MATCH_RULES, 2, 0), (league::ROUND_DRAW_RULES, 2, 0), (league::CLUB_SIDES, 1, 1)]);
    v.extend_from_slice(&[(league::TIEBREAKS, 1, 1), (league::TIEBREAKS + 1, 1, 2), (league::TIEBREAKS + 2, 1, 0)]);
    v.extend_from_slice(&[(league::PROMOTED_COUNT, 1, 0), (league::PROMOTION_PLAYOFF_COUNT, 1, 0), (league::RELEGATION_PLAYOFF_COUNT, 1, 1), (league::RELEGATED_COUNT, 1, 2)]);
    v.extend_from_slice(&[(league::UPPER_DIVISION_ID, 4, 0xffff_ffff), (league::SQUAD_FLAGS, 1, 2), (league::SUBSTITUTIONS_ALLOWED, 1, 3)]);
    v.extend_from_slice(&[(league::LOWER_DIVISION_ID, 4, read_usize(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION) as u32), (league::SUBSTITUTES_NAMED, 1, 5)]);
    v
}

/// Where the Allsvenskan constructor files club `c`: Some((new division, new reserve division)) or None (untouched).
///
/// A club in one of the six Second Division sections keeps the section in `club::RESERVE_DIVISION` and goes into the
/// Second Division (`KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION`); a Swedish club (`club::NATION` with the id of
/// `KEY_NATION_SWEDEN`) outside the Allsvenskan, the Superettan and the Second Division goes into the lower division
/// (`KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION`); a club without division, or without nation, is untouched.
pub(crate) unsafe fn swedish_club_filing(c: usize) -> Option<(usize, Option<usize>)> {
    let c = Club(c);
    let comp = c.division().addr();
    if comp == 0 {
        return None;
    }
    let id = read_usize(comp);
    if SWEDISH_SECOND_DIVISION_SECTIONS.iter().any(|&g| read_usize(g) == id) {
        return Some((comp_record_of(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION), Some(comp))); // mwe5: a section club goes into the Second Division
    }
    let nation = c.nation().addr();
    if nation == 0 || read_usize(nation) != read_usize(KEY_NATION_SWEDEN) {
        return None;
    }
    if [KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION, KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION, KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION].iter().any(|&g| read_usize(g) == id) {
        return None;
    }
    Some((comp_record_of(KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION), None))
}

/// The number of club records the filing loop walks: `G_CLUB_COUNT` − 2 × `G_NATION_COUNT` (re-read each turn).
pub(crate) unsafe fn swedish_filing_count() -> i32 {
    (read_usize(G_CLUB_COUNT) as i32).wrapping_sub((read_usize(G_NATION_COUNT) as i32).wrapping_mul(2))
}

/// A direct thiscall with no arguments on the league (set_up_rules, create_table), returning eax.
pub(crate) unsafe fn swe_prm_call(f: usize, this: League) -> u32 {
    let f: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(f);
    f(this.addr())
}

/// The six regional sections of the Swedish Second Division (Norrland, East and West Svealand, East, West and South
/// Götaland), in the original's comparison order.
pub(crate) const SWEDISH_SECOND_DIVISION_SECTIONS: [usize; 6] = [KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_NORTH, KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_EAST_SVEALAND,
    KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_WEST_SVEALAND, KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_EAST_GOTALAND, KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_WEST_GOTALAND,
    KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_SOUTH_GOTALAND];

/// The Allsvenskan: the 26 rounds, from early April to early November, on Sundays (weekday 6; 0 = Monday), one midweek
/// round on 2 June (weekday 1, Tuesday) and the last on a Saturday (31 October, weekday 5); no TV slots.
pub(crate) const ALLSVENSKAN_ROUNDS: [EngFirstScheduleRound; 26] = [
    (6, 3, 0, 6, 1, &[(-1, -1, -1)]), // 0: 6/abr
    (13, 3, 0, 6, 1, &[(-1, -1, -1)]), // 1: 13/abr
    (20, 3, 0, 6, 1, &[(-1, -1, -1)]), // 2: 20/abr
    (27, 3, 0, 6, 1, &[(-1, -1, -1)]), // 3: 27/abr
    (4, 4, 0, 6, 1, &[(-1, -1, -1)]), // 4: 4/mai
    (11, 4, 0, 6, 1, &[(-1, -1, -1)]), // 5: 11/mai
    (18, 4, 0, 6, 1, &[(-1, -1, -1)]), // 6: 18/mai
    (2, 5, 0, 1, 2, &[(-1, -1, -1)]), // 7: 2/jun
    (7, 5, 0, 6, 1, &[(-1, -1, -1)]), // 8: 7/jun
    (15, 5, 0, 6, 1, &[(-1, -1, -1)]), // 9: 15/jun
    (22, 5, 0, 6, 1, &[(-1, -1, -1)]), // 10: 22/jun
    (29, 5, 0, 6, 1, &[(-1, -1, -1)]), // 11: 29/jun
    (19, 6, 0, 6, 1, &[(-1, -1, -1)]), // 12: 19/jul (mwe12: the Allsvenskan July round)
    (2, 7, 0, 6, 1, &[(-1, -1, -1)]), // 13: 2/ago
    (9, 7, 0, 6, 1, &[(-1, -1, -1)]), // 14: 9/ago
    (16, 7, 0, 6, 1, &[(-1, -1, -1)]), // 15: 16/ago
    (23, 7, 0, 6, 1, &[(-1, -1, -1)]), // 16: 23/ago
    (30, 7, 0, 6, 1, &[(-1, -1, -1)]), // 17: 30/ago
    (13, 8, 0, 6, 1, &[(-1, -1, -1)]), // 18: 13/set
    (20, 8, 0, 6, 1, &[(-1, -1, -1)]), // 19: 20/set
    (27, 8, 0, 6, 1, &[(-1, -1, -1)]), // 20: 27/set
    (4, 9, 0, 6, 1, &[(-1, -1, -1)]), // 21: 4/out
    (18, 9, 0, 6, 1, &[(-1, -1, -1)]), // 22: 18/out
    (25, 9, 0, 6, 1, &[(-1, -1, -1)]), // 23: 25/out
    (31, 9, 0, 5, 1, &[(-1, -1, -1)]), // 24: 31/out
    (8, 10, 0, 6, 1, &[(-1, -1, -1)]), // 25: 8/nov
];

/// rule: at the Swedish turnover with a playable Second Division, the winners of its promotion play-off go up into it,
/// the clubs relegated from its four sections go down to the lower division, and the twelve clubs it kept for promotion
/// go up
///
/// The Second Division is the object of [`KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION`]. Its stage 6 (the play-off, a cup):
/// every entrant of `cup::TEAM_TABLE` (6-byte entries, `cup::TEAM_COUNT` of them) with the outcome byte (+5) 1 whose
/// club's division is not the Second Division's record goes up (`exe::league_move_club_to_division`(this, club, record,
/// 1)). Then the Second Division and its stages 0 to 4 (`league_group`, the six sections): every row with `league_table_row::STATUS` 3
/// goes down (`exe::league_relegate_club_to_division`(this, club, the [`KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION`] record,
/// 1)). Then the twelve club ids at +0xee (the clubs promoted into the Second Division) each go up to its record.
/// Original: `swe_prm_apply_second_division_moves` (0x890b40, swe_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_prm_apply_second_division_moves(this: usize) {
    let this = League(this);
    let second = League(comp_by_global(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION));
    let record = second.competition().addr();
    let play_off = read_usize(second.stages() + 0x18); // stage 6: the promotion play-off
    for k in 0..read_i16(play_off + cup::TEAM_COUNT).max(0) as usize {
        let e = read_usize(play_off + cup::TEAM_TABLE) + k * 6;
        let c = Club(read_usize(e));
        if read_u8(e + 5) == 1 && c.division().addr() != record {
            covered!("rx13_16 swedish play-off winner up");
            exe::league_move_club_to_division(this, c, record, 1);
        }
    }
    for k in -1i8..5 { // the North and the stages 0 to 4: the six sections (bl from -1 while below 5, 0x890c0d; fixed 26/11/2026)
        let g = league_group(second, k);
        for r in 0..g.club_count().max(0) as usize {
            let row = g.table() + r * 0x3b;
            if read_u8(row + league_table_row::STATUS) == 3 {
                exe::league_relegate_club_to_division(this, read_usize(row), comp_record_of_key(KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION), 1);
            }
        }
    }
    covered!("rx13_16 swedish second division moves");
    for k in 0..0xc {
        let id = read_u32(second.addr() + swe_second::PROMOTED_CLUB_IDS + k * 4); // the twelve promoted club ids
        exe::league_move_club_to_division(this, club_at(id as isize), comp_record_of_key(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION), 1);
    }
}

/// Comparer for `swe_prm_apply_second_division_moves`: only the original runs (it moves clubs); afterwards the twelve
/// stored clubs must be in the Second Division.
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_apply_second_division_moves(this: usize) {
    let second = comp_by_global(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION);
    let record = comp_record_of_key(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION);
    // the relegated rows of the six sections, planned before the original moves them (26/11/2026: the copy skipped
    // the sixth section and this comparer, which only looked at the twelve stored clubs, did not see it)
    let mut relegated = Vec::new();
    for k in -1i8..5 {
        let g = league_group(League(second), k);
        for r in 0..g.club_count().max(0) as usize {
            let row = g.table() + r * 0x3b;
            if read_u8(row + league_table_row::STATUS) == 3 {
                relegated.push(read_usize(row));
            }
        }
    }
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_PRM_APPLY_SECOND_DIVISION_MOVES)(this);
    let lower = comp_record_of_key(KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION);
    let not_down: Vec<usize> = relegated.into_iter().filter(|&c| read_usize(c + club::DIVISION) != lower).collect();
    let wrong: Vec<u32> = (0..0xc).map(|k| read_u32(second + swe_second::PROMOTED_CLUB_IDS + k * 4))
        .filter(|&id| read_usize(club_at(id as isize).addr() + club::DIVISION) != record).collect();
    SCOREBOARD.record(wrong.is_empty() && not_down.is_empty(), || format!(
        "swe_prm_apply_second_division_moves({:#x}) stored clubs outside the Second Division: {:?}; relegated rows not in the lower division: {:x?}", this, wrong, not_down));
}

/// Destroys the Swedish Allsvenskan (`drop_plain_league` with the vtable 0x970198).
/// Original: `SwePrm::~SwePrm` (0x88fe20, swe_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_swe_prm(this: usize) {
    drop_plain_league((League(this)).addr(), 0x970198);
}

/// The scalar deleting destructor of the Swedish Allsvenskan (`delete_through`).
/// Original: `SwePrm::scalar_deleting_destructor` (0x88fe00, swe_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_swe_prm(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x88fe20)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_swe_prm(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_SWE_PRM)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_swe_prm(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_SWE_PRM)(this, flags)
}

/// The Swedish promotion and relegation chain at the turnover: the final positions (`finalize_league_table`, virtual
/// `league_vtable::RECORD_FINAL_POSITIONS`) of the Allsvenskan ([`KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION`]) and the
/// Superettan ([`KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION`]), both from `G_COMP_OBJECT_TABLE` and not checked; League::promote_and_relegate (`exe::league_promote_and_relegate`(this,
/// upper, lower, 1, 1, −1, −1)) between them. Then, when the Second Division ([`KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION`])
/// exists (only with a larger database), its final positions and the exchanges of the Superettan with it and with each
/// of its five section stages (`league::STAGES`[0..4]). The argument is not read; returns the last call's eax (the
/// competition table pointer when there is no Second Division, as the original).
/// Original: `SwePrm::process_promotion_relegation_chain` (0x8907f0, swe_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn swe_prm_process_promotion_relegation_chain(this: usize, _pairs: u32) -> u32 {
    let premier = comp_by_global(KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION);
    finalize_league_table(League(premier));
    finalize_league_table(League(comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION)));
    let first = comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION);
    exe::league_promote_and_relegate(this, comp_by_global(KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION), first, 1, 1, -1, -1); // cx14_9: the Allsvenskan and the Superettan
    let second = comp_by_global(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION);
    if second == 0 {
        covered!("cx14_9 swedish chain without the second division");
        return read_usize(G_COMP_OBJECT_TABLE) as u32;
    }
    covered!("cx14_9 swedish chain with the second division");
    finalize_league_table(League(second));
    let mut r = exe::league_promote_and_relegate(this, comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION), comp_by_global(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION), 1, 1, -1, -1);
    for k in 0..5 {
        let section = read_usize(League(comp_by_global(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION)).stages() + 4 * k);
        r = exe::league_promote_and_relegate(this, comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION), section, 1, 1, -1, -1);
    }
    r
}

/// Comparer for `swe_prm_process_promotion_relegation_chain`: only the original runs (it moves clubs between the
/// divisions); nothing is compared.
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_process_promotion_relegation_chain(this: usize, pairs: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_SWE_PRM_PROCESS_PROMOTION_RELEGATION_CHAIN)(this, pairs)
}

/// When the Swedish Second Division is not played (the smaller databases), three clubs of its regional sections go up
/// into the Superettan and the Superettan's relegated clubs go down to the North section.
///
/// A list of 72 (`exe::crt_malloc` of 0x120; none: the box of swe_prm.cpp (0xa8b578) line 0x224 and nothing else) with
/// `swedish_regional_clubs`. With at least one: sorted with the best ones shuffled (`exe::comp_util_sort_and_shuffle_top_clubs`
/// (list, n, 3)) and the first three moved to the Superettan (League::move_club_to_division
/// `exe::league_move_club_to_division`(this, club, its record, 1); with fewer than three clubs the original moves the
/// list's leftovers too); then each Superettan row of status 3 (in table order, the Superettan from `G_COMP_OBJECT_TABLE`)
/// goes down (League::relegate_club_to_division `exe::league_relegate_club_to_division`(this, club, the North
/// section's record, 1)). The list is freed.
/// Original: `swe_prm_promote_regional_clubs_to_first_division` (0x890980, swe_prm.cpp, thiscall: ecx = the Allsvenskan, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_prm_promote_regional_clubs_to_first_division(this: usize) {
    let first = League(comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION));
    let list = exe::crt_malloc(0x120);
    if list == 0 {
        return show_error_at(0xa8b578, 0x224);
    }
    let clubs = swedish_regional_clubs();
    for (k, &c) in clubs.iter().enumerate() {
        write_usize(list + 4 * k, c);
    }
    if !clubs.is_empty() {
        covered!("cx14_9 swedish regional clubs up");
        exe::comp_util_sort_and_shuffle_top_clubs(list, clubs.len() as u32, 3);
        for k in 0..3 {
            exe::league_move_club_to_division(this, read_usize(list + 4 * k), comp_record_of(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION), 1);
        }
        let mut i = 0i32;
        while i < first.club_count() as i32 {
            let row = first.table() + i as usize * league_table_row::SIZE;
            if read_u8(row + league_table_row::STATUS) == 3 {
                exe::league_relegate_club_to_division(this, read_usize(row), comp_record_of(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_NORTH), 1); // cx14_9: down to the North section
            }
            i += 1;
        }
    }
    exe::crt_free(list);
}

/// Comparer for `swe_prm_promote_regional_clubs_to_first_division`: only the original runs (it draws); with regional
/// clubs, three of them must now be in the Superettan and the Superettan's clubs of status 3 (planned beforehand) in the
/// North section.
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_promote_regional_clubs_to_first_division(this: usize) {
    let candidates = swedish_regional_clubs();
    let first = League(comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION));
    let down: Vec<usize> = (0..first.club_count().max(0) as usize).map(|i| first.table() + i * league_table_row::SIZE)
        .filter(|&r| read_u8(r + league_table_row::STATUS) == 3).map(|r| read_usize(r)).collect();
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_PRM_PROMOTE_REGIONAL_CLUBS_TO_FIRST_DIVISION)(this);
    if candidates.len() < 3 {
        return;
    }
    let up = candidates.iter().filter(|&&c| read_usize(c + club::DIVISION) == comp_record_of(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION)).count();
    let north = comp_record_of(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_NORTH);
    let wrong: Vec<usize> = down.iter().copied().filter(|&c| read_usize(c + club::DIVISION) != north).collect();
    SCOREBOARD.record(up == 3 && wrong.is_empty(), || format!("swe_prm_promote_regional_clubs_to_first_division({:#x}): {} up, relegated not in the North section {:x?}", this, up, wrong));
}

/// Stores an Allsvenskan club's progress codes in the competition statistics (`exe::comp_stats_find_club_entry`, not
/// checked): the current code as it came; the best code 11 or 12 becomes 10 and the worst code 11 or 12 becomes 13
/// (the play-off codes). The stage is not read.
/// Original: `SwePrm::set_club_progress` (0x8916b0, swe_prm.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn swe_prm_set_club_progress(this: usize, club: usize, _stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx14_9 allsvenskan progress");
    let entry = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let play_off = |v: u8, to: u8| if v == 0xb || v == 0xc { to } else { v };
    write_progress_codes(entry, current as u8, play_off(best as u8, 0xa), play_off(worst as u8, 0xd)); // cx14_9: 10 and 13
}

/// Comparer for `swe_prm_set_club_progress`: the three position bytes of the club's entry side by side.
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_SWE_PRM_SET_CLUB_PROGRESS);
    let stats = League(this).comp_stats();
    let entry = if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
    if entry == 0 {
        return o(this, club, stage, current, best, worst);
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(entry + comp_stats_club::CURRENT_POSITION, 3)], || o(this, club, stage, current, best, worst),
        || swe_prm_set_club_progress(this, club, stage, current, best, worst));
    SCOREBOARD.record(same, || format!("swe_prm_set_club_progress({:#x}, club {:#x}, {}, {}, {}): original {:x?} rust {:x?}", this, club, current as u8, best as u8, worst as u8, mo, mr));
}

/// The clubs of the Swedish regional sections: in database order (up to [`G_CLUB_COUNT`]), those with a division and a
/// nation (`club::NATION`) whose division's id is one of `SWEDISH_SECOND_DIVISION_SECTIONS` (the original tests North, East
/// Gotaland, West Gotaland, East Svealand, West Svealand, South Gotaland: the order does not matter); the scan stops at 72.
pub(crate) unsafe fn swedish_regional_clubs() -> Vec<usize> {
    let mut v = Vec::new();
    let mut club = read_usize(G_CLUB_TABLE);
    let mut i = 0i32;
    while i < read_usize(G_CLUB_COUNT) as i32 && v.len() < 0x48 {
        let d = read_usize(club + club::DIVISION);
        if d != 0 && read_usize(club + club::NATION) != 0 && SWEDISH_SECOND_DIVISION_SECTIONS.iter().any(|&k| read_usize(d) == read_usize(k)) {
            v.push(club);
        }
        i += 1;
        club = club.wrapping_add(club::SIZE);
    }
    v
}

/// How well a club's city fits a Swedish Second Division section, from 0 to 100, by the latitude and longitude of its
/// stadium's city.
///
/// No stadium (`club::STADIUM`) or no city (`stadium::CITY`): 20. South Götaland: latitude below 54 gives 100, below 55
/// 80, below 56 70, below 57 60, below 59 40. North: above 62 100, above 61 90, above 60 70, above 58 50. East Götaland:
/// latitude between 57 and 59 and longitude between 14 and 17, 100; between 56 and 60 and 13 and 18, 80. West Götaland:
/// latitude between 58 and 58.5 and longitude below 15, 100; latitude between 57.5 and 59 and longitude below 16, 80.
/// East Svealand: latitude between 57 and 59 and longitude above 17, 100; between 56 and 60 and above 16, 80. West
/// Svealand: latitude between 59.3 and 59.7 and longitude between 14 and 17, 100; between 59 and 60 and 13 and 18, 80.
/// Anything else (another section or no fit) 0. All bounds strict; the original's x87 compares take an unordered
/// (NaN) coordinate as below every bound and above none (`below`, `above`).
/// Original: `swe_prm_region_fit_score` (0x891370, swe_prm.cpp, thiscall with ecx unread, ret 8).
pub(crate) unsafe extern "thiscall" fn swe_prm_region_fit_score(_this: usize, club: usize, section: u32) -> i32 {
    let stadium = Club(club).stadium();
    if stadium.0 == 0 || stadium.city() == 0 {
        return 0x14;
    }
    let city = City(stadium.city());
    let (lat, lon) = (city.latitude(), city.longitude());
    let below = |a: f64, b: f64| !(a >= b);
    let above = |a: f64, b: f64| a > b;
    let is = |key: usize| section == read_u32(key);
    if is(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_SOUTH_GOTALAND) {
        covered!("sbG_3 swedish region score");
        return [(54.0, 0x64), (55.0, 0x50), (56.0, 0x46), (57.0, 0x3c), (59.0, 0x28)].iter().find(|&&(b, _)| below(lat, b)).map_or(0, |&(_, s)| s); // sbG_3: the south by latitude
    }
    if is(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_NORTH) {
        return [(62.0, 0x64), (61.0, 0x5a), (60.0, 0x46), (58.0, 0x32)].iter().find(|&&(b, _)| above(lat, b)).map_or(0, |&(_, s)| s);
    }
    let fits = |lat_from: f64, lat_to: f64, lon_from: Option<f64>, lon_to: Option<f64>| {
        above(lat, lat_from) && below(lat, lat_to) && lon_from.map_or(true, |b| above(lon, b)) && lon_to.map_or(true, |b| below(lon, b))
    };
    let (core, wide) = if is(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_EAST_GOTALAND) {
        (fits(57.0, 59.0, Some(14.0), Some(17.0)), fits(56.0, 60.0, Some(13.0), Some(18.0)))
    } else if is(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_WEST_GOTALAND) {
        (fits(58.0, 58.5, None, Some(15.0)), fits(57.5, 59.0, None, Some(16.0)))
    } else if is(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_EAST_SVEALAND) {
        (fits(57.0, 59.0, Some(17.0), None), fits(56.0, 60.0, Some(16.0), None))
    } else if is(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_WEST_SVEALAND) {
        (fits(59.3, 59.7, Some(14.0), Some(17.0)), fits(59.0, 60.0, Some(13.0), Some(18.0)))
    } else {
        (false, false)
    };
    if core { 0x64 } else if wide { 0x50 } else { 0 }
}

/// Comparer for `swe_prm_region_fit_score`: a pure function, the two results side by side.
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_region_fit_score(this: usize, club: usize, section: u32) -> i32 {
    let a = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> i32>(IDX_SWE_PRM_REGION_FIT_SCORE)(this, club, section);
    let b = swe_prm_region_fit_score(this, club, section);
    SCOREBOARD.record(a == b, || format!("swe_prm_region_fit_score(club {:#x}, section {}): original {} rust {}", club, section as i32, a, b));
    a
}

/// Deals the 72 Swedish Second Division clubs into its six regional sections of twelve (`club::RESERVE_DIVISION`), by
/// where their city lies, keeping as many clubs as it can in the section they had.
///
/// The clubs of `swedish_second_division_clubs`; fewer than 71: the error box of swe_prm.cpp (0xa8b578) line 0x2ca and
/// nothing else. With 71, the first club (database order) of the Lower Division ([`KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION`])
/// fills the gap: its division goes to `club::LAST_DIVISION`, the Second Division's record to its division and South
/// Götaland's record to its section. First pass, with a threshold from 100 down in steps of 10: each club not yet
/// placed goes to the first section, in `SWEDISH_SECTION_TRY_ORDER`, where `swe_prm_region_fit_score` reaches the
/// threshold and fewer than twelve are placed; the passes stop when every club with a city is placed or all 72 are.
/// Then the rest go to their own section (the one they had) and, in a last pass, to any section with room. Each club's
/// old section is kept; every placed club gets its new section's record; then, to keep clubs where they were, each club
/// that moved is swapped with a later one that moved the opposite way between the same two sections, and three clubs
/// that moved in a cycle are put back. With 71 clubs and no Lower Division club, one of the 72 places stays empty and the
/// original reads a stale stack dword as a club there (a defect); the copy takes the place as empty.
/// Original: `swe_prm_assign_second_division_sections` (0x890c70, swe_prm.cpp, thiscall: ecx = the Allsvenskan, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_prm_assign_second_division_sections(this: usize) {
    let record = |k: usize| comp_record_of(SWEDISH_SECTION_LAYOUT[k]);
    let (mut clubs, with_city) = swedish_second_division_clubs();
    if clubs.len() < 0x47 {
        return show_error_at(0xa8b578, 0x2ca);
    }
    covered!("sbG_3 swedish sections dealt");
    if clubs.len() == 0x47 {
        if let Some(c) = swedish_lower_division_club() {
            write_usize(c + club::LAST_DIVISION, read_usize(c + club::DIVISION));
            write_usize(c + club::DIVISION, comp_record_of(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION));
            write_usize(c + club::RESERVE_DIVISION, comp_record_of(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_SOUTH_GOTALAND));
            clubs.push(c);
        }
    }
    let n = clubs.len();
    let mut all = [0usize; 0x48];
    let mut count = [0usize; 6];
    fn place(e: &mut usize, s: usize, all: &mut [usize; 0x48], count: &mut [usize; 6]) {
        all[s * 12 + count[s]] = *e;
        count[s] += 1;
        *e = 0;
    }
    let mut threshold = 0x64i32;
    loop {
        for e in clubs.iter_mut().filter(|e| **e != 0) {
            for &s in &SWEDISH_SECTION_TRY_ORDER {
                if swe_prm_region_fit_score(this, *e, read_u32(SWEDISH_SECTION_LAYOUT[s])) >= threshold && count[s] < 12 {
                    place(e, s, &mut all, &mut count);
                    break;
                }
            }
        }
        let total: usize = count.iter().sum();
        if with_city as i32 == total as i32 || total == 0x48 {
            break;
        }
        threshold -= 0xa; // sbG_3: the threshold steps down by 10
    }
    for pass in 0..2 {
        for e in clubs.iter_mut().filter(|e| **e != 0) {
            for &s in &SWEDISH_SECTION_TRY_ORDER {
                if (pass == 1 || read_usize(*e + club::RESERVE_DIVISION) == record(s)) && count[s] < 12 {
                    place(e, s, &mut all, &mut count);
                    break;
                }
            }
        }
    }
    let section_of = |c: usize| if c != 0 { read_usize(c + club::RESERVE_DIVISION) } else { 0 };
    let set_section = |c: usize, v: usize| if c != 0 { write_usize(c + club::RESERVE_DIVISION, v) };
    let old: Vec<usize> = (0..n).map(|k| section_of(all[k])).collect();
    for (s, &placed) in count.iter().enumerate() {
        for &c in &all[s * 12..s * 12 + placed] {
            set_section(c, record(s));
        }
    }
    swap_swedish_section_pairs(&all[..n], &old);
    undo_swedish_section_cycles(&all[..n], &old);
}

/// Comparer for `swe_prm_assign_second_division_sections`: side by side over each club's divisions and section
/// (`club::DIVISION` to `club::RESERVE_DIVISION`, the records the routine may write). With fewer than 71 Second Division
/// clubs only the original runs (the error box would show twice).
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_assign_second_division_sections(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_PRM_ASSIGN_SECOND_DIVISION_SECTIONS);
    if swedish_second_division_clubs().0.len() < 0x47 {
        return o(this);
    }
    let n = read_i32(G_CLUB_COUNT).wrapping_sub(2 * read_i32(G_NATION_COUNT)).max(0) as usize;
    let regions: Vec<(usize, usize)> = (0..n).map(|i| (read_usize(G_CLUB_TABLE) + i * club::SIZE + club::DIVISION, club::RESERVE_DIVISION + 4 - club::DIVISION)).collect();
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || swe_prm_assign_second_division_sections(this));
    SCOREBOARD.record(same, || format!("swe_prm_assign_second_division_sections({:#x}): the sections differ: original {:?} rust {:?}", this, mo, mr));
}

/// The clubs the dealing works on: in database order (the first [`G_CLUB_COUNT`] − 2 × [`G_NATION_COUNT`] records),
/// those whose division (`club::DIVISION`) is the Second Division ([`KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION`]), up to 72;
/// and how many of them have a stadium with a city.
pub(crate) unsafe fn swedish_second_division_clubs() -> (Vec<usize>, i8) {
    let (mut v, mut with_city) = (Vec::new(), 0i8);
    let n = read_i32(G_CLUB_COUNT).wrapping_sub(2 * read_i32(G_NATION_COUNT));
    let mut i = 0;
    while i < n && v.len() < 0x48 {
        let club = Club(read_usize(G_CLUB_TABLE) + i as usize * club::SIZE);
        let d = club.division().addr();
        if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION) {
            v.push(club.addr());
            if club.stadium().0 != 0 && club.stadium().city() != 0 {
                with_city = with_city.wrapping_add(1);
            }
        }
        i += 1;
    }
    (v, with_city)
}

/// The first club (database order, the same records as `swedish_second_division_clubs`) of the Swedish Lower Division.
pub(crate) unsafe fn swedish_lower_division_club() -> Option<usize> {
    let n = read_i32(G_CLUB_COUNT).wrapping_sub(2 * read_i32(G_NATION_COUNT));
    (0..n.max(0) as usize).map(|i| read_usize(G_CLUB_TABLE) + i * club::SIZE).find(|&c| {
        let d = read_usize(c + club::DIVISION);
        c != 0 && d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION)
    })
}

/// The pair swaps after the dealing: for each club i (but the last) that moved, the first later club j that also moved,
/// from i's new section into i's old one, takes its old section back and i too.
pub(crate) unsafe fn swap_swedish_section_pairs(all: &[usize], old: &[usize]) {
    let section_of = |c: usize| if c != 0 { read_usize(c + club::RESERVE_DIVISION) } else { 0 };
    for i in 0..all.len().saturating_sub(1) {
        let now = section_of(all[i]);
        if now == old[i] {
            continue;
        }
        if let Some(j) = (i + 1..all.len()).find(|&j| section_of(all[j]) != old[j] && old[j] == now && section_of(all[j]) == old[i]) {
            covered!("sbG_3 swedish section pair swapped");
            if all[i] != 0 {
                write_usize(all[i] + club::RESERVE_DIVISION, old[i]);
            }
            if all[j] != 0 {
                write_usize(all[j] + club::RESERVE_DIVISION, old[j]); // sbG_3: both back where they were
            }
        }
    }
}

/// The three-club cycles after the pair swaps: for each club a that moved, the first club b (≠ a) that moved for which a
/// club c (≠ a, b) that moved closes a cycle (a now in b's old section, b in c's old one, c in a's old one) puts all
/// three back in their old sections.
pub(crate) unsafe fn undo_swedish_section_cycles(all: &[usize], old: &[usize]) {
    let section_of = |c: usize| if c != 0 { read_usize(c + club::RESERVE_DIVISION) } else { 0 };
    let n = all.len();
    for i in 0..n {
        if section_of(all[i]) == old[i] {
            continue;
        }
        'b: for j in 0..n {
            let b_now = section_of(all[j]);
            if j == i || b_now == old[j] {
                continue;
            }
            for k in 0..n {
                if k == i || k == j {
                    continue;
                }
                let c_now = section_of(all[k]);
                if c_now != old[k] && section_of(all[i]) == old[j] && b_now == old[k] && c_now == old[i] {
                    covered!("sbG_3 swedish section cycle undone");
                    for (c, v) in [(all[i], old[i]), (all[j], old[j]), (all[k], old[k])] {
                        if c != 0 {
                            write_usize(c + club::RESERVE_DIVISION, v);
                        }
                    }
                    break 'b;
                }
            }
        }
    }
}

/// The order the dealing tries the sections in (indices into `SWEDISH_SECTION_LAYOUT`): North, South Götaland, East
/// Götaland, West Götaland, East Svealand, West Svealand.
pub(crate) const SWEDISH_SECTION_TRY_ORDER: [usize; 6] = [0, 1, 4, 5, 2, 3];

/// The six Swedish Second Division sections in the layout of the original's contiguous array of 72 clubs (twelve each):
/// North, South Götaland, East Svealand, West Svealand, East Götaland, West Götaland.
pub(crate) const SWEDISH_SECTION_LAYOUT: [usize; 6] = [KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_NORTH, KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_SOUTH_GOTALAND,
    KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_EAST_SVEALAND, KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_WEST_SVEALAND, KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_EAST_GOTALAND,
    KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_WEST_GOTALAND];
