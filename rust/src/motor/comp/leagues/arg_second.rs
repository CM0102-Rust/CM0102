use super::*;

/// end of the Argentine second division and Series A and B: the honours come from the first stage, not the overall
/// table
/// Original: `ArgSecond::record_season_honours` (0x408eb0, arg_second.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn arg_second_record_season_honours(this: usize) -> u32 {
    covered!("cqj_8 first stage history");
    record_first_stage_honours(League(this))
}

/// Rule: the Argentine Second Division (Nacional B) at career creation: discipline rule 3 and, with no saved state,
/// importance 15, six stages (the three zones, the promotion cup and the play-offs), the rules (ArgSecond::set_up_rules
/// 0x407e50; 0: the box at line 0x4e), the table (ArgSecond::fill_league_table 0x407cd0; line 0x55), the fixtures
/// (`exe::league_create_fixtures`; line 0x5b), the order (`exe::league_sort_table`(this, 0); line 0x62), the statistics
/// (line 0x69), the relegation averages (ArgSecond::init_relegation_averages 0x4093f0) and its own predicted positions
/// (ArgSecond::set_predicted_positions 0x409fe0). The Brazilian state leagues' body (`bra_reg_goias_construct_state_league`)
/// with discipline rule 3 and the averages before the predicted positions. Every box returns this; returns this.
/// Original: `ArgSecond::ArgSecond` (0x406bf0, arg_second.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_arg_second(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    if argentine_league_start(this, year, record, 0x9673d8, 6) {
        return this.addr();
    }
    covered!("mwf_23 argentine second new");
    if argentine_league_call(this, 0x407e50) == 0 {
        show_error_at(ARG_SECOND_FILE, 0x4e);
        return this.addr();
    }
    if argentine_league_call(this, 0x407cd0) == 0 {
        show_error_at(ARG_SECOND_FILE, 0x55);
        return this.addr();
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(ARG_SECOND_FILE, 0x5b);
        return this.addr();
    }
    if exe::league_sort_table(this, 0usize) == 0 {
        show_error_at(ARG_SECOND_FILE, 0x62);
        return this.addr();
    }
    if !argentine_league_stats(this) {
        show_error_at(ARG_SECOND_FILE, 0x69);
        return this.addr();
    }
    argentine_league_call(this, 0x4093f0);
    argentine_league_call(this, 0x409fe0);
    this.addr()
}

/// Comparer for `construct_arg_second`.
pub(crate) unsafe extern "thiscall" fn compare_construct_arg_second(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ARG_SECOND);
    compare_argentine_league_ctor("construct_arg_second", League(this), year, record, 0x9673d8, 6, || o(this, year, record))
}

pub(crate) const ARG_SECOND_FILE: usize = 0x9874ec;

/// Destroys the Argentine Second Division (`drop_argentine_league` with the vtable 0x9673d8).
/// Original: `ArgSecond::~ArgSecond` (0x406e40, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_arg_second(this: usize) {
    drop_argentine_league(League(this), 0x9673d8);
}

/// The scalar deleting destructor of the Argentine Second Division (`delete_through`).
/// Original: `ArgSecond::scalar_deleting_destructor` (0x406e20, arg_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_arg_second(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x406e40)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_arg_second(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ARG_SECOND)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_arg_second(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ARG_SECOND)(this, flags)
}

/// Updates the staff records by a club's outcome in the Argentine Second Division (`arg_second_status_plan` for the
/// rows and the value returned). Stages below 3: League::update_staff_records_for_status
/// (`exe::league_update_staff_records_for_status`(club, status, stage, a4, 0, 0)), 0. Stage 3: status 1 the promotion
/// record (weight 0x32), status 2 the qualified record (0x45b, 0x82, 0x28), on the Staff_Records object
/// (`G_STAFF_RECORDS`, with this competition). Stages 4 and 5: a Premier Division club with status 2 the relegation
/// record (with its own division); any other club, not with status 2 and with a row here, the promotion record
/// (weight 0x28).
/// Original: `ArgSecond::update_staff_records_for_status` (0x408cd0, arg_second.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn arg_second_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, _a5: u32, _a6: u32) -> i32 {
    let club = Club(club);
    let l = League(this);
    let s = stage as u8 as i8;
    if s < 3 {
        exe::league_update_staff_records_for_status(this, club, status, stage, a4, 0usize, 0);
        return 0;
    }
    let p = arg_second_status_plan(l, club.addr(), status as u8, s);
    for &(row, st) in &p.rows[..p.n] {
        LeagueTableRow(row).set_status(st);
    }
    let (records, comp) = (read_usize(G_STAFF_RECORDS), l.competition().addr());
    match (s, status as u8) {
        (3, 1) => {
            covered!("sbD_8 argentine second division promotion zone record");
            exe::staff_records_add_promotion_record(records, club, comp, 0x32);
        }
        (3, 2) => exe::staff_records_add_qualified_for_round_record(records, club, comp, 0x45b, 0x82, 0x28),
        (4 | 5, st) => {
            covered!("sbD_8 argentine second division play-off record");
            if p.result == read_i32(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION) && p.n == 3 {
                if st == 2 {
                    exe::staff_records_add_relegation_record(records, club, club.division().addr());
                }
            } else if p.n == 1 && st != 2 {
                exe::staff_records_add_promotion_record(records, club, comp, 0x28);
            }
        }
        _ => {}
    }
    p.result
}

/// Rule: the news of a club's fate in the Argentine Second Division: in the zones (stages below 3) "{club} qualify for
/// Second Promotion" (outcome 6) or relegated (outcome 3, by the average when a7 is 1); in the promotion zones (stage 3)
/// promoted to the Premier Division (outcome 1) or "{club} qualify for Third Promotion" (2); in the play-offs (above
/// 3) avoiding relegation / relegated for a Premier Division club (a7 its id), promoted / missing out otherwise; with
/// `body` the full lines, the cup texts and the main stage through the competitions' common text.
///
/// `ArgSecond::build_fate_news_text(club, outcome, stage, a4, fixture, a6, a7, a8, body, text)`:
/// - stage byte 0xff: Comp::build_fate_news_text (`exe::comp_build_fate_news_text`, stage −1);
/// - stages below 3 (signed): outcome 6, with `body` 0x987880 (`club_and_competition_line`), without it 0x98783c;
///   outcome 3, with `body` 0x987420 (a7 = 1) or 0x9877b8, without it "{club} relegated" (0x987784); any other outcome
///   the Text set to the shared buffer as it is (defect of the original: the last text written there); always the
///   links of the club and of this competition;
/// - stage 3: outcome 1, with `body` 0x987704 naming the Premier Division (its record), without it "{club} win
///   promotion" (0x9876cc), links of the club and of the Premier Division; outcome 2, with `body` 0x98760c, without it
///   0x9875c8, links of the club and of this competition; any other outcome the common text with stage 3;
/// - stages above 3: with `body` the common text (the same arguments); without it, a7 the Premier Division's id:
///   outcome 1 "{club} avoid relegation" (0x987594), otherwise "{club} relegated" (0x987564); any other a7: outcome 1
///   "{club} win promotion" (0x9876cc), otherwise "{club} miss out on promotion" (0x987528); the club's link only.
/// Original: `ArgSecond::build_fate_news_text` (0x408ec0, arg_second.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn arg_second_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, body: u32, text: usize) {
    let own = League(this).competition().addr();
    let s = stage as u8 as i8;
    let o = outcome as u8;
    if s == -1 {
        return exe::comp_build_fate_news_text(this, club_id, outcome, -1, a4, fixture, a6, a7, a8, body, text);
    }
    if s < 3 {
        covered!("sbD_8 argentine second division zone text");
        match (o, body != 0) {
            (6, true) => club_and_competition_line(club_id, own, 0x987880, text),
            (6, false) => club_line_with_competition_link(club_id, own, 0x98783c, text), // "{club} qualify for Second Promotion"
            (3, true) => club_and_competition_line(club_id, own, if a7 == 1 { 0x987420 } else { 0x9877b8 }, text),
            (3, false) => club_line_with_competition_link(club_id, own, 0x987784, text), // "{club} relegated"
            _ => set_club_and_competition_links(club_id, own, text),
        }
        return;
    }
    if s == 3 {
        let premier = read_usize(G_CLUB_COMP_TABLE).wrapping_add(read_usize(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION).wrapping_mul(0x6b));
        covered!("sbD_8 argentine second division promotion zone text");
        match (o, body != 0) {
            (1, true) => club_and_competition_line(club_id, premier, 0x987704, text),
            (1, false) => club_line_with_competition_link(club_id, premier, 0x9876cc, text), // "{club} win promotion"
            (2, true) => club_and_competition_line(club_id, own, 0x98760c, text),
            (2, false) => club_line_with_competition_link(club_id, own, 0x9875c8, text), // "{club} qualify for Third Promotion"
            _ => exe::comp_build_fate_news_text(this, club_id, outcome, 3, a4, fixture, a6, a7, a8, body, text),
        }
        return;
    }
    if body != 0 {
        return exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, fixture, a6, a7, a8, body, text);
    }
    covered!("sbD_8 argentine second division play-off text");
    let format = match (a7 == read_u32(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION), o == 1) {
        (true, true) => 0x987594,   // "{club} avoid relegation"
        (true, false) => 0x987564,  // "{club} relegated"
        (false, true) => 0x9876cc,  // "{club} win promotion"
        (false, false) => 0x987528, // "{club} miss out on promotion"
    };
    club_fate_line(club_id, format, text);
}

/// Comparer for `arg_second_update_staff_records_for_status`: only the original (it adds the records); the copy's
/// plan, made before, must give the same return and the same row statuses.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> i32 {
    let p = arg_second_status_plan(League(this), club, status as u8, stage as u8 as i8);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> i32>(IDX_ARG_SECOND_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, a5, a6);
    let rows_ok = p.rows[..p.n].iter().all(|&(row, s)| LeagueTableRow(row).status() == s);
    let expected = if (stage as u8 as i8) < 3 { 0 } else { p.result };
    SCOREBOARD.record(r == expected && rows_ok, || format!("arg_second_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {:#x}): original {} copy {} rows {:x?}", this, club, status as u8, stage as u8, r, expected, &p.rows[..p.n]));
    r
}

/// Comparer for `arg_second_build_fate_news_text`: the league's own texts side by side (`compare_text_writer`); the
/// common text only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_arg_second_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_ARG_SECOND_BUILD_FATE_NEWS_TEXT);
    let s = stage as u8 as i8;
    let own_text = match s {
        -1 => false,
        s if s < 3 => true,
        3 => matches!(outcome as u8, 1 | 2),
        _ => body == 0,
    };
    if text == 0 || !own_text {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, text),
        |t| arg_second_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, t),
        || format!("arg_second_build_fate_news_text(club {}, outcome {}, stage {}, body {})", club_id, outcome as u8, s, body));
}

/// The Argentine Second Division schedule: the first phase (the main stage) in 25 rounds from 7 August to 18 December,
/// weekly on weekday 5 with one TV slot and six midweek rounds; the three zones (stages 0 to 2) share 14 rounds from 2
/// February to 13 April of the next year; the promotion cup (stage 3) three two-legged rounds (quarter-finals drawn
/// 14 April and played from 20 April, semi-finals 27 April, final from 4 May); the two promotion play-offs (stages 4
/// and 5) one two-legged tie each, from 15 May.
///
/// `ArgSecond::create_schedule(stage, &rounds, &extra, &is_league)`. Stage −1: is_league (if asked) = 1, rounds = 25
/// (extra not written), the league table of 25 × 0x41 bytes (box of line 0xb1). Any other stage below 3 (signed): is_league
/// = 1, rounds = 14, extra = 0x3e8 + the stage, the 14 league rounds (box 0x148). Stage 3: is_league = 0, rounds = 3,
/// extra = 0x45a, the cup table of 3 × 0x68 bytes (box 0x1a3). Stages 4 and 5: is_league = 0, rounds = 1, extra 0x45b or
/// 0x45c, one cup round (boxes 0x1f1 and 0x219). Any other stage: 0 and nothing written. The tables come from
/// `exe::crt_malloc` (out of memory: the arg_second.cpp box and 0); league rounds by `fra_third_write_league_rounds`, cup
/// rounds by `eng_cc_cup_write_cup_round` with the year sign-extended.
/// Original: `ArgSecond::create_schedule` (0x406f00, arg_second.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn arg_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    let s = stage as u8 as i8;
    let (is_league, n, row): (i32, i16, u32) = match s {
        -1 => (1, 0x19, 0xb1),
        3 => (0, 3, 0x1a3),
        4 => (0, 1, 0x1f1),
        5 => (0, 1, 0x219),
        _ if s < 3 => (1, 0xe, 0x148),
        _ => return 0,
    };
    if !league.is_null() {
        *league = is_league;
    }
    *rounds = n;
    match s {
        -1 => {}
        3 => *extra = 0x45a,
        4 => *extra = 0x45b,
        5 => *extra = 0x45c,
        _ => *extra = 0x3e8 + s as i16,
    }
    let t = exe::crt_malloc(n as u32 * if is_league != 0 { 0x41 } else { cup_round::SIZE as u32 });
    if t == 0 {
        show_error_at(ARG_SECOND_FILE, row);
        return 0;
    }
    covered!("cx08_7 argentine second schedule");
    let year = this.year();
    match s {
        -1 => fra_third_write_league_rounds(t, year as u16 as u32, 0, &ARG_SECOND_FIRST_PHASE_ROUNDS),
        3 => {
            for (i, r) in ARG_SECOND_PROMOTION_CUP_ROUNDS.iter().enumerate() {
                eng_cc_cup_write_cup_round(t, i as u32, r, year as i32 as u32);
            }
        }
        4 | 5 => eng_cc_cup_write_cup_round(t, 0, &ARG_SECOND_PLAYOFF_ROUND, year as i32 as u32),
        _ => fra_third_write_league_rounds(t, year as u16 as u32, 0, &ARG_SECOND_ZONE_ROUNDS),
    }
    t
}

/// Comparer for `arg_second_create_schedule`: side by side (`compare_staged_schedule`; the cup rounds at stages 3 to 5).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ARG_SECOND_CREATE_SCHEDULE);
    let kind = if matches!(stage as u8, 3..=5) { ScheduleTable::CupRounds } else { ScheduleTable::LeagueRounds };
    compare_staged_schedule("arg_second_create_schedule", stage, rounds, extra, league, kind,
        || o(this, stage, rounds, extra, league), |r, e, l| arg_second_create_schedule(this, stage, r, e, l))
}

/// Rule: the Argentine Second Division (Nacional B) has 25 clubs; when only 24 are found, Huracán de Tres Arroyos is put
/// into the division as the 25th; no prize fund (prize mode 2).
///
/// `ArgSecond::fill_league_table()`: `league::CLUB_COUNT` = 25, the table (`exe::crt_malloc` of 25 × 0x3b; none: the
/// arg_second.cpp box of line 0x247 and 0) with `arg_second_division_clubs` in order (League::init_table_row
/// `exe::league_init_table_row`(row, club, 0, 0)). With exactly 24: the fixed club (`club_at` of the id at
/// `ARG_SECOND_FIXED_CLUB`) whose division is not this competition's record gets it (`club::DIVISION`) and the row 24,
/// and the count becomes 25. Not full: 0. Full: `league::PRIZE_FUND` = 0, `league::PRIZE_MODE` = 2 and 1.
/// Original: `ArgSecond::fill_league_table` (0x407cd0, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_fill_league_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(0x19);
    let t = exe::crt_malloc(0x19 * 0x3b);
    this.set_table(t);
    if t == 0 {
        show_error_at(ARG_SECOND_FILE, 0x247);
        return 0;
    }
    let clubs = arg_second_division_clubs(0x19);
    for (k, &club) in clubs.iter().enumerate() {
        exe::league_init_table_row(this, k as u32, club, 0, 0);
    }
    let mut n = clubs.len() as i16;
    if n == 0x18 {
        let fixed = club_at(read_i32(ARG_SECOND_FIXED_CLUB) as isize);
        if fixed.division() != this.competition() {
            covered!("cx08_8 argentine second fixed club");
            write_usize(fixed.addr() + club::DIVISION, this.competition().addr());
            exe::league_init_table_row(this, 0x18, fixed, 0, 0);
            n = 0x19;
        }
    }
    if n != this.club_count() {
        return 0;
    }
    covered!("cx08_8 argentine second full table");
    this.set_prize_fund(0);
    this.set_prize_mode(2);
    1
}

/// Comparer for `arg_second_fill_league_table`: only the original runs (it allocates the table and may move the fixed
/// club), against the plan made beforehand (`arg_second_division_clubs`, the fixed club as the 25th when 24 match and it
/// is not in the division); the return, the count and the rows must match it.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_fill_league_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ARG_SECOND_FILL_LEAGUE_TABLE);
    let l = League(this);
    let mut plan = arg_second_division_clubs(0x19);
    let fixed = club_at(read_i32(ARG_SECOND_FIXED_CLUB) as isize);
    if plan.len() == 0x18 && fixed.division() != l.competition() {
        plan.push(fixed.addr());
    }
    let r = o(this);
    let rows: Vec<usize> = if l.table() != 0 { (0..plan.len()).map(|k| read_usize(l.table() + k * 0x3b)).collect() } else { Vec::new() };
    let ok = r == (plan.len() == 0x19) as u32 && l.club_count() == 0x19 && rows == plan && (r == 0 || l.prize_mode() == 2);
    SCOREBOARD.record(ok, || format!("arg_second_fill_league_table({:#x}) returned {} plan {:x?} rows {:x?}", this, r, plan, rows));
    r
}

/// Sets up the rules of the Argentine Second Division: a single round, 3 points for a win and 1 for a draw, category
/// 2; one club promoted directly, no play-off or relegation places (relegation goes by the averages); above:
/// `KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION`; below: none; tie-breaker codes 1, 2, 3, 0; rule bits 3; 5 substitutes
/// named and 3 substitutions; then builds the main-stage round table through virtual +0x3c into `league::ROUND_DATES`
/// (`fra_first_apply_league_rules`). Returns 1.
/// Original: `ArgSecond::set_up_rules` (0x407e50, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_set_up_rules(this: usize) -> u32 {
    covered!("cx08_8 argentine second rules");
    fra_first_apply_league_rules(League(this), &arg_second_rules())
}

/// Comparer for `arg_second_set_up_rules`: a dry run (`compare_nation_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ARG_SECOND_SET_UP_RULES);
    compare_nation_league_rules("arg_second_set_up_rules", League(this), arg_second_rules(), || o(this), || arg_second_set_up_rules(this))
}

/// Rule: the Argentine Second Division turnover (called by the Premier Division's): the season reopened and rebuilt like
/// the Belgian Second Division's (`rebuild_season` with ArgSecond::fill_league_table at 0x407cd0 and the boxes of
/// arg_second.cpp at lines 0x2ba, 0x2c1, 0x2c7, 0x2ce; then `set_expectations_and_renew_officials`). After a box: 0.
/// Original: `ArgSecond::start_new_season` (0x407f00, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x407cd0, ARG_SECOND_FILE, [0x2ba, 0x2c1, 0x2c7, 0x2ce], 1) {
        return 0;
    }
    covered!("cx08_8 argentine second turnover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `arg_second_start_new_season`: only the original runs; the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ARG_SECOND_START_NEW_SEASON);
    compare_state_league_new_season("arg_second_start_new_season", League(this), || o(this))
}

/// Rule: the Argentine Second Division moves through its stages: the three zones after the first phase (stage 0), the
/// promotion cup after the zones (stage 3, only once the Premier Division's Clausura is over) and the promotion
/// play-offs (stage 4).
///
/// `ArgSecond::advance_stage()`: at the last stage (`league::CURRENT_STAGE` ≥ `league::STAGE_COUNT` − 1, signed) the
/// arg_second.cpp box of line 0x2eb and nothing else. At stage 3, when the Premier Division's (`G_COMP_OBJECT_TABLE` by
/// `KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION`) stage 0 answers 0 to `STAGE_COMPLETE_SLOT` (its al), nothing. Otherwise
/// the current stage + 1 and, by the new stage, 0: ArgSecond::create_zone_stages (0x4081b0), 3:
/// ArgSecond::create_promotion_cup_stage (0x408630), 4: ArgSecond::create_promotion_playoffs (0x408910) (thiscall, ret
/// 0, through their detours).
/// Original: `ArgSecond::advance_stage` (0x4080c0, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_advance_stage(this: usize) {
    let l = League(this);
    let stage = l.current_stage() as i32;
    if stage >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(ARG_SECOND_FILE, 0x2eb);
    }
    if stage == 3 {
        let first = read_usize(League(comp_by_global(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION)).stages());
        let done: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(first) + STAGE_COMPLETE_SLOT));
        if done(first) as u8 == 0 {
            return;
        }
    }
    let stage = stage + 1;
    l.set_current_stage(stage as usize);
    covered!("cx08_9 argentine second next stage");
    match stage {
        0 => call_on_league(0x4081b0, l),
        3 => call_on_league(0x408630, l),
        4 => call_on_league(0x408910, l),
        _ => {}
    }
}

/// Comparer for `arg_second_advance_stage`: only the original (it may build stages); afterwards the current stage
/// must be the same (at the last stage, or waiting at 3) or ahead: the stage builders set it themselves (the zones
/// leave it at the last zone, 0x40859e), so -1 becomes 2 and 3 becomes 5 (batch 360's real game).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_advance_stage(this: usize) {
    let l = League(this);
    let before = l.current_stage() as i32;
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_SECOND_ADVANCE_STAGE)(this);
    let after = l.current_stage() as i32;
    SCOREBOARD.record(after >= before, || format!("arg_second_advance_stage({:#x}) before={} after={}", this, before, after));
}

/// Rule: after the first phase the 24 Argentine Second Division clubs below the leader are split into three zones of
/// eight by their place (zone A 2nd, 11th to 16th and 25th; zone B 3rd, 8th to 10th, 17th to 19th and 24th; zone C 4th
/// to 7th and 20th to 23rd), each a home-and-away league stage.
///
/// `ArgSecond::create_zone_stages()`: the list (`exe::crt_malloc` of 0x60; none: the arg_second.cpp box of line 0x31b
/// and nothing else) with the clubs of the table rows of `ARG_SECOND_ZONE_ROWS`, zone after zone; then for each zone g:
/// its round table (virtual `comp_vtable::CREATE_SCHEDULE`(g, &rounds, &label, 0)), a League_Stage
/// (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100, thiscall, ret 0x58: this league, 8 clubs, the
/// zone's part of the list, 2 legs, the competition, the table and its count, the win, draw and category bytes, the
/// tie-breaks, the places (1, 0, 0, 0), the year, g, the label, the importance, 1, 0, rule bits 8, −1, prize fund 0 and
/// prize mode 2; 0 without memory) into stage slot g and the round table freed. With all three stages,
/// `league::CURRENT_STAGE` = 2; otherwise the box of line 0x359.
/// Defect of the original: the zone list is never freed (96 bytes every season).
/// Original: `ArgSecond::create_zone_stages` (0x4081b0, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_create_zone_stages(this: usize) {
    let this = League(this);
    let list = exe::crt_malloc(0x60);
    if list == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x31b);
    }
    for (g, rows) in ARG_SECOND_ZONE_ROWS.iter().enumerate() {
        for (k, &r) in rows.iter().enumerate() {
            write_usize(list + 0x20 * g + 4 * k, read_usize(this.table() + r * league_table_row::SIZE));
        }
    }
    covered!("cx08_9 argentine zones");
    let places: [u8; 4] = [1, 0, 0, 0];
    let (mut rounds, mut label) = (0i16, 0i16);
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    for g in 0..3u32 {
        let table = schedule(this.addr(), g, &mut rounds, &mut label, 0);
        let p = exe::crt_operator_new(0xee);
        let s = if p != 0 {
            ctor(p, this.addr(), 8, list + 0x20 * g as usize, 2, this.competition().addr(), table, rounds as u16 as u32, this.win_points() as u32,
                this.draw_points() as u32, this.match_category() as u32, this.addr() + league::TIEBREAKS, places.as_ptr() as usize, this.year() as u16 as u32,
                g, label as u16 as u32, this.importance() as u32, 1, 0, 8, -1, 0, 2)
        } else {
            0
        };
        write_usize(this.stages() + 4 * g as usize, s);
        exe::crt_free(table);
    }
    if (0..3).all(|g| read_usize(this.stages() + 4 * g) != 0) {
        this.set_current_stage(2);
    } else {
        show_error_at(ARG_SECOND_FILE, 0x359);
    }
}

/// Comparer for `arg_second_create_zone_stages`: only the original (it builds the stages); afterwards the three zone
/// stages must hold the clubs of their rows (planned beforehand) and the current stage must be 2.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_create_zone_stages(this: usize) {
    let l = League(this);
    let plan: Vec<usize> = ARG_SECOND_ZONE_ROWS.iter().flatten().map(|&r| read_usize(l.table() + r * league_table_row::SIZE)).collect();
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_SECOND_CREATE_ZONE_STAGES)(this);
    let mut ok = l.current_stage() == 2;
    for g in 0..3usize {
        let s = League(read_usize(l.stages() + 4 * g));
        ok = ok && !s.is_null() && s.club_count() == 8;
        if ok {
            let mut zone: Vec<usize> = (0..8).map(|k| read_usize(s.table() + k * league_table_row::SIZE)).collect();
            let mut want = plan[8 * g..8 * g + 8].to_vec();
            zone.sort();
            want.sort();
            ok = zone == want;
        }
    }
    SCOREBOARD.record(ok, || format!("arg_second_create_zone_stages({:#x}): current {}", this, l.current_stage() as i32));
}

/// Rule: the Argentine Second Division's predicted positions: the 25 clubs sorted by strength get the places 1, 2, 2,
/// 2, 4, 6, 6, 8, 8, 8 and then threes at 11, 14, 17, 20 and 23.
///
/// `ArgSecond::set_predicted_positions()`: without statistics (`league::COMP_STATS`) the arg_second.cpp box of line
/// 0x79e and nothing else; the list (`exe::crt_malloc` of 0x64; none: the box of line 0x7a6) with the table's clubs in
/// row order (`league::CLUB_COUNT`), sorted (`exe::comp_util_sort_clubs_by_strength`(list, 25)); each of the 25 gets its
/// place of `ARG_SECOND_PREDICTED` (Comp_Stats::set_club_final_position `exe::comp_stats_set_club_final_position`);
/// the list freed.
/// Original: `ArgSecond::set_predicted_positions` (0x409fe0, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_set_predicted_positions(this: usize) {
    let l = League(this);
    if l.comp_stats() == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x79e);
    }
    let list = exe::crt_malloc(0x64);
    if list == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x7a6);
    }
    let mut k: i16 = 0;
    while k < l.club_count() {
        write_usize(list + 4 * k as usize, read_usize(l.table() + k as usize * league_table_row::SIZE));
        k += 1;
    }
    exe::comp_util_sort_clubs_by_strength(list, 0x19);
    covered!("cx08_12 argentine second predicted positions");
    for (k, &place) in ARG_SECOND_PREDICTED.iter().enumerate() {
        exe::comp_stats_set_club_final_position(l.comp_stats(), read_usize(list + 4 * k), place);
    }
    exe::crt_free(list);
}

/// Comparer for `arg_second_set_predicted_positions`: the original runs, then the copy writes again over it; each
/// club's predicted position must come out the same.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_SECOND_SET_PREDICTED_POSITIONS);
    let l = League(this);
    o(this);
    if l.comp_stats() == 0 || l.table() == 0 {
        return;
    }
    let original = table_predicted_positions(l);
    arg_second_set_predicted_positions(this);
    let copy = table_predicted_positions(l);
    SCOREBOARD.record(copy == original, || format!("arg_second_set_predicted_positions({:#x}): copy {:?} original {:?}", this, copy, original));
}

/// Rule: the Argentine Second Division progress codes: in the first phase and the zones (stages 0 to 2) each code is
/// multiplied by three (a byte); in the promotion cup (stage 3) the best code is 1 and the current and worst codes 1,
/// 2, 3, 4 become 1, 2, 5, 8; elsewhere as they come.
///
/// `ArgSecond::set_club_progress(club, stage, current, best, worst)`: the club's entry (`exe::comp_stats_find_club_entry`,
/// unchecked); the stage byte (signed) 0 to 2: × 3; 3: best = 1 and the jump tables 0x40a334 (current) and 0x40a324
/// (worst) for codes 1 to 4; below 0 or above 3, as they come. The bytes go to `comp_stats_club::CURRENT_POSITION`,
/// `BEST_POSITION` and `WORST_POSITION`.
/// Original: `ArgSecond::set_club_progress` (0x40a240, arg_second.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn arg_second_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let e = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    let cup = |v: u8| if (1..=4).contains(&v) { [1, 2, 5, 8][v as usize - 1] } else { v };
    match stage as u8 as i8 {
        0..=2 => {
            covered!("cx08_12 argentine second phase progress");
            (c, b, w) = (c.wrapping_mul(3), b.wrapping_mul(3), w.wrapping_mul(3));
        }
        3 => {
            covered!("cx08_12 argentine second cup progress");
            (c, b, w) = (cup(c), 1, cup(w));
        }
        _ => {}
    }
    write_u8(e + comp_stats_club::CURRENT_POSITION, c);
    write_u8(e + comp_stats_club::BEST_POSITION, b);
    write_u8(e + comp_stats_club::WORST_POSITION, w);
}

/// Comparer for `arg_second_set_club_progress`: side by side on the 3 bytes (`compare_group_championship_progress`).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ARG_SECOND_SET_CLUB_PROGRESS);
    compare_group_championship_progress("arg_second_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || arg_second_set_club_progress(this, club, stage, current, best, worst));
}

/// Rule: at the end of the Argentine Second Division the two clubs with the lowest points average go down, and the
/// promotion cup is drawn: the three zone winners and the five best clubs of the season's points (the table leader,
/// promoted directly, left out).
///
/// `ArgSecond::create_promotion_cup_stage()`: the averages up to date (`update_relegation_averages_virtual`(0));
/// `relegate_by_averages`; `ARG_AVERAGE_SORT_SEASON` = 2 and the rows sorted by season, the eight clubs
/// (`promotion_cup_clubs`), the rows sorted back by the average; the stage (`league_knockout_stage`(3, 8 clubs, flag 1))
/// into stage slot 3. Without a stage: the arg_second.cpp box of line 0x3e3 (the round table is not freed: a leak of
/// the original). With one: Cup::set_up_round (`exe::cup_set_up_round`(stage, 0)), the round table freed and
/// `league::CURRENT_STAGE` = 3.
/// Original: `ArgSecond::create_promotion_cup_stage` (0x408630, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_create_promotion_cup_stage(this: usize) {
    let l = League(this);
    update_relegation_averages_virtual(l, 0);
    relegate_by_averages(l);
    write_u8(ARG_AVERAGE_SORT_SEASON, 2);
    sort_average_rows(l, ORDER_AVERAGE_ROWS_BY_SEASON);
    let clubs = promotion_cup_clubs(l, read_usize(l.addr() + ARG_AVERAGES), this_average_count(l));
    sort_average_rows(l, ORDER_AVERAGE_ROWS);
    let (stage, table) = league_knockout_stage(l, 3, 8, clubs.as_ptr() as usize, 1);
    write_usize(l.stages() + 4 * 3, stage);
    if stage == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x3e3);
    }
    covered!("sbH_1 argentine second division promotion cup");
    exe::cup_set_up_round(stage, 0);
    exe::crt_free(table);
    l.set_current_stage(3);
}

/// Rule: the two promotion play-offs of the Argentine Second Division against the Premier Division: the club 18th in
/// the Premier Division averages meets the promotion cup's club with outcome 2; the 17th meets the best club of the
/// season's points that played the cup with any other outcome but 1.
///
/// `ArgSecond::create_promotion_playoffs()`: the pair (`exe::crt_malloc`(8); none: the arg_second.cpp box of line
/// 0x407); the Premier Division (the object of [`KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION`]) averages up to date
/// (`update_relegation_averages_virtual`(0)); pair[0] = the club of its averages row 17, pair[1] = the first team of
/// the promotion cup (stage 3) with status 2 (none: left as the malloc gave it, a defect of the original); stage 4
/// (`league_knockout_stage`(4, 2 clubs, flag 1)) into slot 4; without it the box of line 0x42b (the pair and the round
/// table not freed); with it Cup::set_up_round (`exe::cup_set_up_round`(stage, 0)) and the table freed. Then pair[0] =
/// the club of row 16; `ARG_AVERAGE_SORT_SEASON` = 2 and this league's rows sorted by season; pair[1] =
/// `second_playoff_club` (none: as it was); the rows sorted back by the average; stage 5 into slot 5 (without it the box
/// of line 0x46a); Cup::set_up_round, the table and the pair freed and `league::CURRENT_STAGE` = 5.
/// Original: `ArgSecond::create_promotion_playoffs` (0x408910, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_create_promotion_playoffs(this: usize) {
    let l = League(this);
    let cup = Cup(read_usize(l.stages() + 4 * 3));
    let pair = exe::crt_malloc(8);
    if pair == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x407);
    }
    update_relegation_averages_virtual(League(comp_object_of_key(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION)), 0);
    write_usize(pair, premier_average_club(17));
    if let Some(club) = cup_team_with_status(cup, |s| s == 2) {
        write_usize(pair + 4, club);
    }
    let (stage, table) = league_knockout_stage(l, 4, 2, pair, 1);
    write_usize(l.stages() + 4 * 4, stage);
    if stage == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x42b);
    }
    exe::cup_set_up_round(stage, 0);
    exe::crt_free(table);
    write_usize(pair, premier_average_club(16));
    write_u8(ARG_AVERAGE_SORT_SEASON, 2);
    sort_average_rows(l, ORDER_AVERAGE_ROWS_BY_SEASON);
    if let Some(club) = second_playoff_club(cup, read_usize(l.addr() + ARG_AVERAGES), this_average_count(l)) {
        write_usize(pair + 4, club);
    }
    sort_average_rows(l, ORDER_AVERAGE_ROWS);
    let (stage, table) = league_knockout_stage(l, 5, 2, pair, 1);
    write_usize(l.stages() + 4 * 5, stage);
    if stage == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x46a);
    }
    covered!("sbH_1 argentine second division promotion play-offs");
    exe::cup_set_up_round(stage, 0);
    exe::crt_free(table);
    exe::crt_free(pair);
    l.set_current_stage(5);
}

/// Comparer for `arg_second_create_promotion_cup_stage`: only the original (it relegates, announces and builds the
/// stage); afterwards stage 3 must exist and be the current one, with the copy's eight clubs (`promotion_cup_clubs` on
/// the rows sorted by season, worked out after).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_create_promotion_cup_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_SECOND_CREATE_PROMOTION_CUP_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages() + 4 * 3);
    let rows = average_rows_by_season(l);
    let mut plan = promotion_cup_clubs(l, rows.as_ptr() as usize, this_average_count(l)).to_vec();
    plan.sort();
    let got = if s != 0 { cup_stage_clubs(s, 8) } else { Vec::new() };
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 3 && got == plan,
        || format!("arg_second_create_promotion_cup_stage({:#x}): stage {:#x}, current {}, clubs {:x?} copy {:x?}", this, s, l.current_stage() as i32, got, plan));
}

/// Comparer for `arg_second_create_promotion_playoffs`: only the original (it builds the stages); afterwards stages 4
/// and 5 must exist, stage 5 be the current one, and each hold the copy's pair (the Premier Division's averages rows 17
/// and 16, the cup's club with outcome 2 and `second_playoff_club`, worked out after).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_create_promotion_playoffs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_SECOND_CREATE_PROMOTION_PLAYOFFS)(this);
    let l = League(this);
    let cup = Cup(read_usize(l.stages() + 4 * 3));
    let rows = average_rows_by_season(l);
    let winner = cup_team_with_status(cup, |s| s == 2);
    let mut first = vec![premier_average_club(17), winner.unwrap_or(0)];
    let mut second = vec![premier_average_club(16), second_playoff_club(cup, rows.as_ptr() as usize, this_average_count(l)).or(winner).unwrap_or(0)];
    first.sort();
    second.sort();
    let (s4, s5) = (read_usize(l.stages() + 4 * 4), read_usize(l.stages() + 4 * 5));
    let got = |s: usize| if s != 0 { cup_stage_clubs(s, 2) } else { Vec::new() };
    SCOREBOARD.record(s4 != 0 && s5 != 0 && l.current_stage() as i32 == 5 && got(s4) == first && got(s5) == second,
        || format!("arg_second_create_promotion_playoffs({:#x}): stages {:#x} {:#x}, current {}, clubs {:x?} {:x?} copy {:x?} {:x?}", this, s4, s5, l.current_stage() as i32, got(s4), got(s5), first, second));
}

/// Rule: the Argentine Second Division relegation averages start from the real 1999/2000 and 2000/01 seasons of
/// twenty-five clubs; if any club of the table is not in the Second Division in the database, the table starts empty.
///
/// `ArgSecond::init_relegation_averages()`: `ARG_AVERAGE_COUNT` = `league::CLUB_COUNT`; the rows (`exe::crt_calloc`(count,
/// 0x13) into `ARG_AVERAGES`; none: the arg_second.cpp box of line 0x638 and nothing else), each below the count first
/// emptied (id −1, the year `league::YEAR`; the index a signed byte), then the 25 rows of `ARG_SECOND_SEEDED_AVERAGES`
/// (the id at each club's global, the first two season columns, the year) whatever the count. Then each row below the
/// count (read once): the club of its id (`club_at`, unchecked) must have a division (`club::DIVISION`) whose id is that
/// of `KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION`; at the first that has not, the rows are freed and a new empty table made
/// (`reset_relegation_averages`, the box of line 0x6d1).
/// Defects of the original: with fewer than 25 clubs the seeded rows are written past the block (the copy reserves 25
/// rows: correction, 24/11/2026); a row with id −1 is
/// looked up 0x245 bytes before the club table.
/// Original: `ArgSecond::init_relegation_averages` (0x4093f0, arg_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn arg_second_init_relegation_averages(this: usize) {
    let this = League(this);
    write_i16(this.addr() + ARG_AVERAGE_COUNT, this.club_count());
    // correction of the original (24/11/2026, Lucas): the 25 seeded rows are written whatever the count, past the block
    // with fewer than 25 clubs (a heap overflow); the copy reserves at least 25 rows (docs/DEFEITOS_DO_ORIGINAL.md)
    let rows = exe::crt_calloc((this.club_count() as i32).max(ARG_SECOND_SEEDED_AVERAGES.len() as i32) as u32, ARG_AVERAGE_ROW_SIZE as u32);
    write_usize(this.addr() + ARG_AVERAGES, rows);
    if rows == 0 {
        return show_error_at(ARG_SECOND_FILE, 0x638);
    }
    let row_at = |k: i8| rows.wrapping_add((k as isize as usize).wrapping_mul(ARG_AVERAGE_ROW_SIZE));
    if this_average_count(this) > 0 {
        let mut k: i8 = 0;
        loop {
            write_i32(row_at(k), -1);
            write_i16(row_at(k) + AVERAGE_ROW_YEAR, this.year());
            k = k.wrapping_add(1);
            if k as i32 >= this_average_count(this) {
                break;
            }
        }
    }
    for (k, &(global, p1, g1, p2, g2)) in ARG_SECOND_SEEDED_AVERAGES.iter().enumerate() {
        let row = rows + k * ARG_AVERAGE_ROW_SIZE;
        write_u32(row, read_u32(global));
        write_i16(row + AVERAGE_ROW_SEASONS, p1);
        write_u8(row + AVERAGE_ROW_SEASONS + 2, g1);
        write_i16(row + AVERAGE_ROW_SEASONS + 3, p2);
        write_u8(row + AVERAGE_ROW_SEASONS + 5, g2);
        write_i16(row + AVERAGE_ROW_YEAR, this.year());
    }
    let count = this_average_count(this);
    let mut k: i8 = 0;
    while (k as i32) < count {
        let club = club_at(arg_average_row_club(this, k as i32) as isize);
        let division = club.division().addr();
        if division == 0 || read_usize(division) != read_usize(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION) {
            covered!("sbD_9 argentine second division averages start empty");
            exe::crt_free(rows);
            reset_relegation_averages(this, ARG_SECOND_FILE, 0x6d1);
            return;
        }
        k = k.wrapping_add(1);
    }
    covered!("sbD_9 argentine second division averages seeded");
}

/// Rule: the Argentine Second Division averages take each club's points and games of this season from the overall
/// table and add those of the zone stages played; on a new season the columns roll; the average is the points of the
/// three seasons over their games; the rows are sorted by the average; on a new season the clubs relegated, promoted
/// or gone from the division leave the table.
///
/// `ArgSecond::update_relegation_averages(roll)`: this league's own table into the third column (`take_season_points`
/// with this league as the source), the zone stages added (`add_zone_points`), the columns rolled with `roll`, the
/// averages worked out and the rows sorted (`average_seasons`); with `roll` the leaving clubs' rows cleared
/// (`drop_clubs_leaving_second_division`).
/// Original: `ArgSecond::update_relegation_averages` (0x409c20, arg_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn arg_second_update_relegation_averages(this: usize, roll: u32) {
    let this = League(this);
    covered!("sbD_9 argentine second division averages updated");
    take_season_points(this, this);
    add_zone_points(this);
    let year = average_seasons(this, roll);
    if roll != 0 {
        covered!("sbD_9 argentine second division averages roll");
        drop_clubs_leaving_second_division(this, year);
    }
}

/// Comparer for `arg_second_init_relegation_averages`: only the original runs (it allocates the rows); afterwards the
/// count must be the club count and the rows either the seeded ones (ids and season columns) or all empty.
pub(crate) unsafe extern "thiscall" fn compare_arg_second_init_relegation_averages(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ARG_SECOND_INIT_RELEGATION_AVERAGES)(this);
    let l = League(this);
    let n = this_average_count(l);
    let rows = read_usize(this + ARG_AVERAGES);
    let seeded = rows != 0 && (0..n.min(25) as usize).all(|k| {
        let (g, p1, g1, p2, g2) = ARG_SECOND_SEEDED_AVERAGES[k];
        let r = rows + k * ARG_AVERAGE_ROW_SIZE;
        read_u32(r) == read_u32(g) && read_i16(r + AVERAGE_ROW_SEASONS) == p1 && read_u8(r + AVERAGE_ROW_SEASONS + 2) == g1
            && read_i16(r + AVERAGE_ROW_SEASONS + 3) == p2 && read_u8(r + AVERAGE_ROW_SEASONS + 5) == g2
    });
    let empty = rows != 0 && (0..n).all(|k| arg_average_row_club(l, k) == -1);
    SCOREBOARD.record(n == l.club_count() as i32 && (seeded || empty), || format!("arg_second_init_relegation_averages({:#x}): count {} rows {:#x} seeded {} empty {}", this, n, rows, seeded, empty));
}

/// Comparer for `arg_second_update_relegation_averages`: side by side over the averages rows; with `roll` only the
/// original (`compare_relegation_averages_update`).
pub(crate) unsafe extern "thiscall" fn compare_arg_second_update_relegation_averages(this: usize, roll: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_ARG_SECOND_UPDATE_RELEGATION_AVERAGES);
    compare_relegation_averages_update("arg_second_update_relegation_averages", this, roll, || o(this, roll), || arg_second_update_relegation_averages(this, roll))
}

/// The plan of the Argentine Second Division status update (no side effects; League::find_club_row
/// `exe::league_find_club_row`(league, club, 0) only looks):
/// - stages below 3 (signed): League::update_staff_records_for_status does it all; 0 returned;
/// - stage 3, the promotion zones: status 1 the club's row (if any) gets 0, −1 returned; any other status −1;
/// - stages 4 and 5, the promotion play-offs: a club with rows in the Premier Division (the object of
///   [`KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION`]) and both its stages gets 3 on the three with status 2, otherwise
///   0xfe, and the Premier Division's id is returned; any other club, on its row here (if any): status 2 → 0xfe,
///   otherwise 0; the Second Division's id returned;
/// - stages above 5: 0.
pub(crate) unsafe fn arg_second_status_plan(this: League, club: usize, status: u8, stage: i8) -> ArgSecondStatusPlan {
    let mut p = ArgSecondStatusPlan { rows: [(0, 0); 3], n: 0, result: 0 };
    match stage {
        s if s < 3 => {}
        3 => {
            if status == 1 {
                if let Some(row) = (0..this.club_count().max(0) as usize).map(|r| this.table() + r * 0x3b).find(|&row| read_usize(row) == club) {
                    p.rows[0] = (row, 0);
                    p.n = 1;
                }
            }
            p.result = -1;
        }
        4 | 5 => {
            let premier = League(comp_object_of_key(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION));
            let rows = [
                exe::league_find_club_row(premier, club, 0usize),
                exe::league_find_club_row(read_usize(premier.stages()), club, 0usize),
                exe::league_find_club_row(read_usize(premier.stages() + 4), club, 0usize),
            ];
            if rows.iter().all(|&r| r != 0) {
                let s = if status == 2 { 3 } else { 0xfe };
                p.rows = [(rows[0], s), (rows[1], s), (rows[2], s)];
                p.n = 3;
                p.result = read_i32(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION);
            } else {
                let row = exe::league_find_club_row(this, club, 0usize);
                if row != 0 {
                    p.rows[0] = (row, if status == 2 { 0xfe } else { 0 });
                    p.n = 1;
                }
                p.result = read_i32(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION);
            }
        }
        _ => {}
    }
    p
}

/// Sets the Text to the shared buffer [`PRAISE_TEXT_BUFFER`] and links the club's short name (0x7d5) and the
/// competition's (0x7d0, the record `comp`).
pub(crate) unsafe fn set_club_and_competition_links(club_id: u32, comp: usize, text: usize) {
    let club = club_at(club_id as i32 as isize);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
    exe::text_add_link(text, (comp + competition::SHORT_NAME) as *const u8, 0x7d0, comp);
}

/// A fate line naming the club and a competition: `format` with the club's short-name gender twice, the
/// competition's short-name gender twice, the club's and the competition's short names (the record `comp`), into
/// [`PRAISE_TEXT_BUFFER`], with the links of both (`set_club_and_competition_links`).
pub(crate) unsafe fn club_and_competition_line(club_id: u32, comp: usize, format: usize, text: usize) {
    let club = club_at(club_id as i32 as isize);
    let (cg, kg) = (club.short_gender_name() as i8 as i32, read_i8(comp + competition::SHORT_GENDER_NAME) as i32);
    story_lang!(PRAISE_TEXT_BUFFER, format, cg, cg, kg, kg, club.addr() + club::SHORT_NAME, comp + competition::SHORT_NAME);
    set_club_and_competition_links(club_id, comp, text);
}

/// A club's one-line fate text that still links the competition: `format` with the club's short-name gender twice and
/// its short name, into [`PRAISE_TEXT_BUFFER`], with the links of the club and of the competition `comp`.
pub(crate) unsafe fn club_line_with_competition_link(club_id: u32, comp: usize, format: usize, text: usize) {
    let club = club_at(club_id as i32 as isize);
    let g = club.short_gender_name() as i8 as i32;
    story_lang!(PRAISE_TEXT_BUFFER, format, g, g, club.addr() + club::SHORT_NAME);
    set_club_and_competition_links(club_id, comp, text);
}

/// The averages row count of an Argentine league (`ARG_AVERAGE_COUNT`, a signed word).
pub(crate) unsafe fn this_average_count(this: League) -> i32 {
    read_i16(this.addr() + ARG_AVERAGE_COUNT) as i32
}

/// A new, empty averages table: a zeroed block of `ARG_AVERAGE_COUNT` rows (`exe::crt_calloc`, into `ARG_AVERAGES`;
/// none: the box of `file` at `row`), each with the id −1 and the year `league::YEAR` (the count read again each row).
pub(crate) unsafe fn reset_relegation_averages(this: League, file: usize, row: u32) {
    let rows = exe::crt_calloc(this_average_count(this) as u32, ARG_AVERAGE_ROW_SIZE as u32);
    write_usize(this.addr() + ARG_AVERAGES, rows);
    if rows == 0 {
        return show_error_at(file, row);
    }
    let mut k = 0i32;
    while k < this_average_count(this) {
        let r = read_usize(this.addr() + ARG_AVERAGES) + k as usize * ARG_AVERAGE_ROW_SIZE;
        write_i32(r, -1);
        write_i16(r + AVERAGE_ROW_YEAR, this.year());
        k += 1;
    }
}

/// This season's points and games of each club of `source`'s table (rows below this league's `league::CLUB_COUNT`) into
/// the third column of its averages row, a new row (the first with id −1) for a club not yet in the table, none when
/// the table is full.
pub(crate) unsafe fn take_season_points(this: League, source: League) {
    let mut k: i16 = 0;
    while k < this.club_count() {
        let row = LeagueTableRow(source.table() + k as usize * league_table_row::SIZE);
        if row.club() == 0 {
            // fix (DEFEITOS_DO_ORIGINAL 0x409d7e, community ArgentinaFixes): a row without a club crashed the search
            fixed!("0x409d7e", "Argentine Second table row without a club skipped");
            k += 1;
            continue;
        }
        let id = read_i32(row.club() as usize);
        let mut j = find_average_row(this, id);
        if j < 0 {
            j = find_average_row(this, -1);
            if j >= 0 {
                write_i32(read_usize(this.addr() + ARG_AVERAGES) + j as usize * ARG_AVERAGE_ROW_SIZE, id);
            }
        }
        if j >= 0 {
            let a = read_usize(this.addr() + ARG_AVERAGES) + j as usize * ARG_AVERAGE_ROW_SIZE;
            write_i16(a + AVERAGE_ROW_SEASONS + 6, read_i16(row.addr() + league_table_row::POINTS));
            write_u8(a + AVERAGE_ROW_SEASONS + 8, read_u8(row.addr() + league_table_row::PLAYED));
        }
        k += 1;
    }
}

/// The columns rolled (with `roll`), the averages worked out and the rows sorted; returns the last rolled year (0 when
/// none rolled: the original's local is then never read).
pub(crate) unsafe fn average_seasons(this: League, roll: u32) -> i16 {
    let mut year = 0i16;
    let mut j = 0i32;
    while j < this_average_count(this) {
        let a = read_usize(this.addr() + ARG_AVERAGES) + j as usize * ARG_AVERAGE_ROW_SIZE;
        let s = a + AVERAGE_ROW_SEASONS;
        if roll != 0 {
            core::ptr::copy((s + 3) as *const u8, s as *mut u8, 3);
            core::ptr::copy((s + 6) as *const u8, (s + 3) as *mut u8, 3);
            write_i16(s + 6, 0);
            write_u8(s + 8, 0);
            year = read_i16(a + AVERAGE_ROW_YEAR).wrapping_add(1);
            write_i16(a + AVERAGE_ROW_YEAR, year);
        }
        let games = read_i8(s + 8) as i32 + read_i8(s + 5) as i32 + read_i8(s + 2) as i32;
        if games > 0 {
            let points = read_i16(s + 6) as i32 + read_i16(s + 3) as i32 + read_i16(s) as i32;
            write_f32(a + AVERAGE_ROW_AVERAGE, (points as f64 / games as f64) as f32);
        } else {
            write_u32(a + AVERAGE_ROW_AVERAGE, 0);
        }
        j += 1;
    }
    exe::crt_qsort(read_usize(this.addr() + ARG_AVERAGES), this_average_count(this) as u32, ARG_AVERAGE_ROW_SIZE as u32, 0x48f410usize);
    year
}

/// Comparer of the Argentine averages updates: side by side over the averages rows (`ARG_AVERAGE_COUNT` × 0x13 bytes);
/// with `roll` only the original (the rows of departed clubs are cleared along with the season's move).
pub(crate) unsafe fn compare_relegation_averages_update(name: &str, this: usize, roll: u32, original: impl FnOnce(), copy: impl FnOnce()) {
    let rows = read_usize(this + ARG_AVERAGES);
    let n = this_average_count(League(this)).max(0) as usize;
    if rows == 0 || roll != 0 {
        return original();
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(rows, n * ARG_AVERAGE_ROW_SIZE)], original, copy);
    SCOREBOARD.record(same, || format!("{}({:#x}, roll {}): rows differ, original {:x?} rust {:x?}", name, this, roll, mo, mr));
}

/// The clubs of the Argentine Second Division table, in database order: those with a division (`club::DIVISION`) whose
/// id is that of `KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION` and with a `club::RESERVE_DIVISION`, up to `n`.
pub(crate) unsafe fn arg_second_division_clubs(n: usize) -> Vec<usize> {
    let mut v = Vec::new();
    let mut i: i16 = 0;
    while (i as i32) < read_usize(G_CLUB_COUNT) as i32 && v.len() < n {
        let club = club_at(i as isize);
        let division = club.division().addr();
        if division != 0 && club.reserve_division().addr() != 0 && read_usize(division) == read_usize(KEY_CLUB_COMP_ARGENTINE_SECOND_DIVISION) {
            v.push(club.addr());
        }
        i += 1;
    }
    v
}

/// The rule writes of the Argentine Second Division (offset, size, value), in the original's order.
pub(crate) unsafe fn arg_second_rules() -> Vec<(usize, u8, u32)> {
    vec![(league::LEGS, 2, 1), (league::WIN_POINTS, 1, 3), (league::DRAW_POINTS, 1, 1), (league::MATCH_CATEGORY, 1, 2), (league::MATCH_RULES, 2, 0),
         (league::ROUND_DRAW_RULES, 2, 0), (league::CLUB_SIDES, 1, 1), (league::TIEBREAKS, 1, 1), (league::TIEBREAKS + 1, 1, 2), (league::TIEBREAKS + 2, 1, 3),
         (league::TIEBREAKS + 3, 1, 0), (league::PROMOTED_COUNT, 1, 1), (league::PROMOTION_PLAYOFF_COUNT, 1, 0), (league::RELEGATION_PLAYOFF_COUNT, 1, 0),
         (league::RELEGATED_COUNT, 1, 0), (league::LEAGUE_FLAGS, 2, 3), (league::SUBSTITUTIONS_ALLOWED, 1, 3),
         (league::UPPER_DIVISION_ID, 4, read_usize(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION) as u32), (league::LOWER_DIVISION_ID, 4, 0xffff_ffff),
         (league::SUBSTITUTES_NAMED, 1, 5)]
}

/// The predicted position (`comp_stats_club::FINAL_POSITION`) of each club of the table in the statistics, 0 without
/// an entry.
pub(crate) unsafe fn table_predicted_positions(l: League) -> Vec<u8> {
    (0..l.club_count().max(0) as usize).map(|k| {
        let e = exe::comp_stats_find_club_entry(l.comp_stats(), read_usize(l.table() + k * league_table_row::SIZE));
        if e != 0 { read_u8(e + comp_stats_club::FINAL_POSITION) } else { 0 }
    }).collect()
}

/// A knockout stage of a league: the round table of stage `stage` (virtual `comp_vtable::CREATE_SCHEDULE`(stage,
/// &rounds, &extra, 0), thiscall, ret 0x10) and the Cup_Stage (`exe::crt_operator_new`(0xb2); Cup_Stage::Cup_Stage
/// `FN_CUP_STAGE_CUP_STAGE`, thiscall, ret 0x3c: the league, `clubs`, the list, the rounds, the competition, the round
/// table, the year, `stage`, 1, the extra, 0x14, `flag`, 0, 0, no seeds; the original pushes the rounds, the extra and
/// the year with leftovers above the word, which the constructor does not read). Returns the stage (0 when the new
/// failed) and the round table; the caller stores the stage and frees the table.
pub(crate) unsafe fn league_knockout_stage(l: League, stage: u32, clubs: u32, list: usize, flag: u32) -> (usize, usize) {
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(l.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(l.addr(), stage, &mut rounds, &mut extra, 0);
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, usize) -> usize =
        core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
    let p = exe::crt_operator_new(0xb2);
    let built = if p != 0 {
        construct(p, l.addr(), clubs, list, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, stage, 1, extra as u16 as u32, 0x14, flag, 0, 0, 0)
    } else {
        0
    };
    (built, table)
}

/// Sorts the averages rows of an Argentine league (`exe::crt_qsort`(rows, `ARG_AVERAGE_COUNT`, `ARG_AVERAGE_ROW_SIZE`,
/// `order`), cdecl).
pub(crate) unsafe fn sort_average_rows(l: League, order: usize) {
    exe::crt_qsort(read_usize(l.addr() + ARG_AVERAGES), this_average_count(l) as u32, ARG_AVERAGE_ROW_SIZE as u32, order);
}

/// A copy of the averages rows of an Argentine league in the by-season order of season 2 (for the comparers: the
/// league's own rows are left as they are).
pub(crate) unsafe fn average_rows_by_season(l: League) -> Vec<u8> {
    let n = this_average_count(l).max(0) as usize;
    let mut rows = vec![0u8; n * ARG_AVERAGE_ROW_SIZE];
    core::ptr::copy_nonoverlapping(read_usize(l.addr() + ARG_AVERAGES) as *const u8, rows.as_mut_ptr(), rows.len());
    write_u8(ARG_AVERAGE_SORT_SEASON, 2);
    exe::crt_qsort(rows.as_mut_ptr() as usize, n as u32, ARG_AVERAGE_ROW_SIZE as u32, ORDER_AVERAGE_ROWS_BY_SEASON);
    rows
}

/// Relegates the two Argentine Second Division clubs with the lowest averages: from the last averages row up (row
/// `ARG_AVERAGE_COUNT` − k − 1, for k below `league::CLUB_COUNT`), a club whose row in this league's table
/// (`exe::league_find_club_row`(this, club, 0)) is not yet status 3 gets status 3, its progress (virtual
/// `comp_vtable::SET_CLUB_PROGRESS`(club, −2, 0x1e, 0x1e, 0x1e)), `ARG_SECOND_RELEGATED_CLUB` and the announcement
/// (virtual `comp_vtable::ANNOUNCE_TEAM_STATUS`(club, 3, −1, 0, 0)); it stops after two. The club of a row is taken by
/// its id unchecked (`club_at`, as the original).
pub(crate) unsafe fn relegate_by_averages(l: League) {
    let progress: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(l.addr()) + comp_vtable::SET_CLUB_PROGRESS));
    let announce: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) -> u32 = core::mem::transmute(read_usize(read_usize(l.addr()) + comp_vtable::ANNOUNCE_TEAM_STATUS));
    let mut relegated = 0;
    let mut k: i16 = 0;
    while k < l.club_count() && relegated < 2 {
        let club = club_at(arg_average_row_club(l, this_average_count(l) - k as i32 - 1) as isize).addr();
        let row = exe::league_find_club_row(l, club, 0);
        if row != 0 && LeagueTableRow(row).status() != 3 {
            covered!("sbH_1 argentine second division relegated by averages");
            LeagueTableRow(row).set_status(3);
            relegated += 1;
            progress(l.addr(), club, 0xffff_fffe, 0x1e, 0x1e, 0x1e);
            write_usize(l.addr() + ARG_SECOND_RELEGATED_CLUB, club);
            announce(l.addr(), club, 3, 0xffff_ffff, 0, 0);
        }
        k += 1;
    }
}

/// The eight clubs of the Argentine Second Division promotion cup: the leaders of the three zones (the first table
/// row of stages 0, 1 and 2) in slots 0, 2 and 4, then the free slots filled in the order of the averages rows `rows`
/// (`count` rows; the caller sorts them by this season's points) with the clubs not yet in the list, skipping the club
/// at the top of the Second Division's own table; it stops at the first club with no free slot left.
pub(crate) unsafe fn promotion_cup_clubs(l: League, rows: usize, count: i32) -> [usize; 8] {
    let mut clubs = [0usize; 8];
    for zone in 0..3 {
        clubs[2 * zone] = LeagueTableRow(League(read_usize(l.stages() + 4 * zone)).table()).club() as usize;
    }
    let leader = read_i32(LeagueTableRow(l.table()).club() as usize);
    for k in 0..count.max(0) as usize {
        let id = read_i32(rows + k * ARG_AVERAGE_ROW_SIZE);
        if id == leader || clubs.iter().any(|&c| c != 0 && read_i32(c) == id) {
            continue;
        }
        match clubs.iter().position(|&c| c == 0) {
            Some(free) => clubs[free] = club_at(id as isize).addr(),
            None => break,
        }
    }
    clubs
}

/// The club of the first team of the cup stage `cup` (its `cup::TEAM_COUNT` entries of 6 bytes) whose
/// `cup_team_entry::STATUS` passes `wanted`.
pub(crate) unsafe fn cup_team_with_status(cup: Cup, wanted: impl Fn(u8) -> bool) -> Option<usize> {
    let teams = cup.team_table();
    (0..cup.team_count().max(0) as usize).map(|k| teams + 6 * k).find(|&e| wanted(read_u8(e + cup_team_entry::STATUS))).map(|e| read_usize(e + cup_team_entry::CLUB))
}

/// The Second Division club of the second promotion play-off: the first club, in the order of the averages rows `rows`
/// (`count` rows, sorted by this season's points), that played the promotion cup `cup` and whose outcome there
/// (`cup_team_entry::STATUS`) is neither 1 nor 2.
pub(crate) unsafe fn second_playoff_club(cup: Cup, rows: usize, count: i32) -> Option<usize> {
    let teams = cup.team_table();
    for k in 0..count.max(0) as usize {
        let id = read_i32(rows + k * ARG_AVERAGE_ROW_SIZE);
        for e in (0..cup.team_count().max(0) as usize).map(|j| teams + 6 * j) {
            let club = read_usize(e + cup_team_entry::CLUB);
            if read_i32(club) == id && !matches!(read_u8(e + cup_team_entry::STATUS), 1 | 2) {
                return Some(club);
            }
        }
    }
    None
}

/// The club of averages row `k` of the Argentine Premier Division (taken by its id unchecked, as the original).
pub(crate) unsafe fn premier_average_club(k: i32) -> usize {
    club_at(arg_average_row_club(League(comp_object_of_key(KEY_CLUB_COMP_ARGENTINE_PREMIER_DIVISION)), k) as isize).addr()
}

/// The clubs of the first `n` entries of a cup stage's team table, sorted (the order the constructor keeps is not
/// relied on).
pub(crate) unsafe fn cup_stage_clubs(stage: usize, n: usize) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).map(|k| read_usize(Cup(stage).team_table() + 6 * k + cup_team_entry::CLUB)).collect();
    v.sort();
    v
}

/// Adds each zone stage's points and games (stages 0 up to `league::CURRENT_STAGE`, `league::STAGES`) to the third
/// column of the clubs' averages rows (a new row, the first with id −1, for a club not yet in; none when full).
/// As the original, the stage index is the register reused by the row search: after a stage with clubs, the next stage
/// looked at is the last search's index (the row found, or the count, or 0 with an empty table) plus one. Defect of the
/// original: a stage whose last club lands on an averages row below the current stage minus one sends the loop back to
/// an earlier stage, and it can loop forever (both the original and the copy, under the emulator, with made-up data).
pub(crate) unsafe fn add_zone_points(this: League) {
    // fix (DEFEITOS_DO_ORIGINAL 0x409d41, 0x409e24): the original reuses the stage index (eax) for the club search, so
    // the next stage was "the last club's row + 1": a random subset of the zones was added and a Cup_Stage (the
    // play-offs) was read as a zone (crash); now each stage once, the league stages only
    for stage in 0..(this.current_stage() as i32).max(0) {
        let zone = League(read_usize(this.stages() + (stage as usize).wrapping_mul(4)));
        if zone.is_null() || zone.comp_type() != comp_type::LEAGUE {
            fixed!("0x409e24", "Argentine Second stage {} is not a league stage: not added to the averages", stage);
            continue;
        }
        let mut k: i16 = 0;
        while k < zone.club_count() {
            let row = LeagueTableRow(zone.table() + k as usize * league_table_row::SIZE);
            k += 1;
            if row.club() == 0 {
                fixed!("0x409d7e", "Argentine Second zone row without a club skipped");
                continue;
            }
            let id = read_i32(row.club() as usize);
            let mut found = find_average_row(this, id);
            if found < 0 {
                found = find_average_row(this, -1);
                if found < 0 {
                    continue;
                }
                write_i32(read_usize(this.addr() + ARG_AVERAGES) + found as usize * ARG_AVERAGE_ROW_SIZE, id);
                let a = read_usize(this.addr() + ARG_AVERAGES) + found as usize * ARG_AVERAGE_ROW_SIZE;
                write_i16(a + AVERAGE_ROW_SEASONS + 6, 0);
                write_u8(a + AVERAGE_ROW_SEASONS + 8, 0);
            }
            let a = read_usize(this.addr() + ARG_AVERAGES) + found as usize * ARG_AVERAGE_ROW_SIZE;
            write_i16(a + AVERAGE_ROW_SEASONS + 6, read_i16(a + AVERAGE_ROW_SEASONS + 6).wrapping_add(read_i16(row.addr() + league_table_row::POINTS)));
            write_u8(a + AVERAGE_ROW_SEASONS + 8, read_u8(a + AVERAGE_ROW_SEASONS + 8).wrapping_add(read_u8(row.addr() + league_table_row::PLAYED)));
        }
    }
}

/// On a new season, the averages row of each club of the league table that is not staying in this division is
/// cleared (zeroed, the id −1 and `year`): status 3 (relegated), status 0 (promoted) or a division other than this
/// competition (`club::DIVISION` against `league::COMPETITION`).
pub(crate) unsafe fn drop_clubs_leaving_second_division(this: League, year: i16) {
    let mut k: i16 = 0;
    while k < this.club_count() {
        let row = LeagueTableRow(this.table() + k as usize * league_table_row::SIZE);
        let club = Club(row.club() as usize);
        let s = row.status();
        if s == 3 || club.division() != this.competition() || s == 0 {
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

/// The averages row index of club id `id` (−1 when none).
pub(crate) unsafe fn find_average_row(this: League, id: i32) -> i32 {
    let mut j: i16 = 0;
    while (j as i32) < this_average_count(this) {
        if arg_average_row_club(this, j as i32) == id {
            return j as i32;
        }
        j += 1;
    }
    -1
}

/// What `arg_second_update_staff_records_for_status` writes on the table rows and returns (the records apart): up to
/// three rows with their new status.
pub(crate) struct ArgSecondStatusPlan {
    pub(crate) rows: [(usize, u8); 3],
    pub(crate) n: usize,
    pub(crate) result: i32,
}

/// The promotion cup (stage 3): the quarter-finals, the semi-finals and the final, two-legged, no prizes.
pub(crate) const ARG_SECOND_PROMOTION_CUP_ROUNDS: [EngCcCupCupRound; 3] = [
    cql10r((14, 3, 1, 6), (20, 3, 1, 5, 1, 0), 0x78, (0, 0xa00, 0x804), 8, (8, 4, 8, 0), (0, 2, 3), (0, 0, 0)),
    cql10r((24, 3, 1, 2), (27, 3, 1, 5, 1, 0), 0x82, (0, 0, 0x804), 8, (4, 2, 0, 0), (0, 2, 3), (0, 0, 0)),
    cql10r((1, 4, 1, 2), (4, 4, 1, 5, 1, 0), 0x96, (0, 0, 0x804), 8, (2, 1, 0, 0), (0, 2, 7), (0, 0, 0)),
];

/// A promotion play-off (stages 4 and 5): one two-legged tie between two clubs, from 15 May.
pub(crate) const ARG_SECOND_PLAYOFF_ROUND: EngCcCupCupRound = cql10r((12, 4, 1, 6), (15, 4, 1, 2, 2, 0), 0, (0, 0x200, 0x804), 6, (2, 1, 2, 0), (0, 2, 4), (0, 0, 0));

/// The first phase: 25 rounds (date, TV slots).
pub(crate) const ARG_SECOND_FIRST_PHASE_ROUNDS: [FraThirdLeagueRound; 25] = [
    (7, 7, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 0: 7 Aug
    (14, 7, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 1: 14 Aug
    (21, 7, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 2: 21 Aug
    (24, 7, 0, 1, 2, &[(-1, -1, -1)]), // 3: 24 Aug
    (28, 7, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 4: 28 Aug
    (4, 8, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 5: 4 Sep
    (11, 8, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 6: 11 Sep
    (14, 8, 0, 1, 2, &[(-1, -1, -1)]), // 7: 14 Sep
    (18, 8, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 8: 18 Sep
    (25, 8, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 9: 25 Sep
    (29, 8, 0, 1, 2, &[(-1, -1, -1)]), // 10: 29 Sep
    (2, 9, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 11: 2 Oct
    (9, 9, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 12: 9 Oct
    (12, 9, 0, 1, 2, &[(-1, -1, -1)]), // 13: 12 Oct
    (16, 9, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 14: 16 Oct
    (23, 9, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 15: 23 Oct
    (26, 9, 0, 1, 2, &[(-1, -1, -1)]), // 16: 26 Oct
    (30, 9, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 17: 30 Oct
    (6, 10, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 18: 6 Nov
    (13, 10, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 19: 13 Nov
    (20, 10, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 20: 20 Nov
    (27, 10, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 21: 27 Nov
    (4, 11, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 22: 4 Dec
    (11, 11, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 23: 11 Dec
    (18, 11, 0, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 24: 18 Dec
];

/// The zones: 14 rounds (date, TV slots).
pub(crate) const ARG_SECOND_ZONE_ROUNDS: [FraThirdLeagueRound; 14] = [
    (2, 1, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 0: 2 Feb (+1 year)
    (9, 1, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 1: 9 Feb (+1 year)
    (12, 1, 1, 1, 2, &[(-1, -1, -1)]), // 2: 12 Feb (+1 year)
    (16, 1, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 3: 16 Feb (+1 year)
    (23, 1, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 4: 23 Feb (+1 year)
    (2, 2, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 5: 2 Mar (+1 year)
    (9, 2, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 6: 9 Mar (+1 year)
    (12, 2, 1, 1, 2, &[(-1, -1, -1)]), // 7: 12 Mar (+1 year)
    (16, 2, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 8: 16 Mar (+1 year)
    (23, 2, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 9: 23 Mar (+1 year)
    (30, 2, 1, 5, 1, &[(-1, -1, -1)]), // 10: 30 Mar (+1 year)
    (2, 3, 1, 1, 2, &[(-1, -1, -1)]), // 11: 2 Apr (+1 year)
    (6, 3, 1, 5, 1, &[(6, 1, 1), (-1, -1, -1)]), // 12: 6 Apr (+1 year)
    (13, 3, 1, 5, 1, &[(-1, -1, -1)]), // 13: 13 Apr (+1 year)
];

/// The fixed 25th club of the Argentine Second Division (Huracán de Tres Arroyos), added when only 24 clubs match.
pub(crate) const ARG_SECOND_FIXED_CLUB: usize = 0x9d020c;

/// The League_Stage slot the Argentine Second Division asks before its promotion cup: the Premier Division's first
/// stage must be over (slot 0xc, Comp::all_stages_complete in the League vtable) [inference: the al it returns].
pub(crate) const STAGE_COMPLETE_SLOT: usize = 0xc;

/// The first-phase table rows of each of the three zones (row 0, the first-phase winner, is in none).
pub(crate) const ARG_SECOND_ZONE_ROWS: [[usize; 8]; 3] = [[1, 10, 11, 12, 13, 14, 15, 24], [2, 7, 8, 9, 16, 17, 18, 23], [3, 4, 5, 6, 19, 20, 21, 22]];

/// The predicted place of each of the 25 Argentine Second Division clubs by strength: the strongest 1, then shared
/// places in threes (and the fifth alone at 4).
pub(crate) const ARG_SECOND_PREDICTED: [u32; 25] = [1, 2, 2, 2, 4, 6, 6, 8, 8, 8, 0xb, 0xb, 0xb, 0xe, 0xe, 0xe, 0x11, 0x11, 0x11, 0x14, 0x14, 0x14, 0x17, 0x17, 0x17];

/// The season column (a signed byte, 0..3) the by-season order of the averages rows compares
/// (`comp_compare_average_rows_by_season`, 0x48f450); the Argentine Second Division sets it to 2, the season being
/// played.
pub(crate) const ARG_AVERAGE_SORT_SEASON: usize = 0xadae04;

/// The qsort orders of the averages rows: by the points average (`comp_compare_average_rows`) and by the points of
/// one season (`comp_compare_average_rows_by_season`).
pub(crate) const ORDER_AVERAGE_ROWS: usize = 0x48f410;

pub(crate) const ORDER_AVERAGE_ROWS_BY_SEASON: usize = 0x48f450;

/// The last club the Argentine Second Division relegated by averages (a club pointer at League +0xee) [inference: only
/// written here].
pub(crate) const ARG_SECOND_RELEGATED_CLUB: usize = 0xee;

/// The two seasons before 2001/02 of the Argentine Second Division (Primera B Nacional): the club (its global), the
/// points and games of the older season, then of the newer (the zones of 30, 32 or 34 games, 24 or 26 in the second
/// phase; 0 for a club that did not play it).
pub(crate) const ARG_SECOND_SEEDED_AVERAGES: [(usize, i16, u8, i16, u8); 25] = [
    (0x9d01a4, 0, 0, 71, 32),
    (0x9d01ec, 63, 34, 50, 26),
    (0x9d01e8, 63, 34, 0, 0),
    (0x9d021c, 62, 34, 0, 0),
    (0x9d0208, 55, 34, 44, 26),
    (0x9d01d8, 47, 30, 55, 32),
    (0x9d01d0, 50, 30, 51, 32),
    (0x9d01a8, 49, 30, 50, 32),
    (0x9d00fc, 0, 0, 50, 32),
    (0x9d01b0, 51, 30, 45, 32),
    (0x9d01b8, 40, 30, 50, 32),
    (0x9d00bc, 38, 30, 52, 32),
    (0x9d01dc, 46, 30, 43, 32),
    (0x9d01e0, 43, 30, 44, 32),
    (0x9d0204, 52, 34, 29, 24),
    (0x9d00c0, 41, 30, 43, 32),
    (0x9d00f0, 45, 34, 33, 24),
    (0x9d00b8, 45, 30, 35, 32),
    (0x9d022c, 45, 34, 26, 24),
    (0x9d0228, 50, 34, 20, 24),
    (0x9d01f0, 38, 34, 31, 24),
    (0x9d01c0, 41, 30, 32, 32),
    (0x9d01bc, 29, 30, 43, 32),
    (0x9d0210, 0, 0, 0, 0),
    (0x9d020c, 0, 0, 0, 0),
];
