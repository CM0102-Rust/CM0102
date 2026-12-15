use super::*;

/// Rule: the Belgian Second Division turnover (called by the First Division's): the same template as the Eerste
/// Divisie (`rebuild_season` with BelSecond::create_table at 0x41fd70 and the boxes of bel_second.cpp at lines 0x20d,
/// 0x214, 0x21a, 0x221; then `set_expectations_and_renew_officials`). After a box: 0.
/// Original: `BelSecond::start_new_season` (0x41ff50, bel_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_second_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x41fd70, 0x989b54, [0x20d, 0x214, 0x21a, 0x221], 1) {
        return 0;
    }
    covered!("mwc_19 belgian second division turnover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `bel_second_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_bel_second_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_BEL_SECOND_START_NEW_SEASON);
    compare_state_league_new_season("bel_second_start_new_season", League(this), || o(this))
}

/// Rule: a Belgian Second Division result also counts in its period: rounds 1..9 the first period, 10..21 the second,
/// 22 on the third (the period stages created as the season reaches them); `add_result_by_period` with the bounds 10
/// and 22 and BelSecond::create_period_stage (0x4204d0).
/// Original: `BelSecond::add_result` (0x420110, bel_second.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn bel_second_add_result(this: usize, fixture: usize, arg: u32) -> u32 {
    covered!("mwc_24 belgian second division result");
    add_result_by_period(this, fixture, arg, &[10, 22], 0x4204d0) // mwc24: the Belgian periods
}

/// Rule: the next stage of the Belgian Second Division: past the last stage, the error box; otherwise the current
/// stage goes up by one; on reaching stage 3 (after the three periods) the play-off group is built.
///
/// At the last stage (`league::CURRENT_STAGE` ≥ `league::STAGE_COUNT` − 1, signed) the box of bel_second.cpp at line
/// 0x26e and nothing else. Otherwise the current stage + 1; at 3, BelSecond::create_playoff_group (0x420230, thiscall,
/// ret 0, not ported).
/// Original: `BelSecond::advance_stage` (0x4201a0, bel_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_second_advance_stage(this: usize) {
    let l = League(this);
    let stage = l.current_stage() as i32;
    if stage >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0x989b54, 0x26e);
    }
    let stage = stage + 1;
    l.set_current_stage(stage as usize);
    covered!("mwc_24 belgian second division next stage");
    if stage == 3 {
        call_on_league(0x420230, l);
    }
}

/// Comparer for `bel_second_add_result` (`compare_add_result_by_period`).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_add_result(this: usize, fixture: usize, arg: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_BEL_SECOND_ADD_RESULT);
    compare_add_result_by_period("bel_second_add_result", this, fixture, &[10, 22], || o(this, fixture, arg))
}

/// Comparer for `bel_second_advance_stage`: side by side on the current stage when nothing is built; at the last stage
/// or on reaching stage 3, only the original.
pub(crate) unsafe extern "thiscall" fn compare_bel_second_advance_stage(this: usize) {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_SECOND_ADVANCE_STAGE);
    let l = this;
    let stage = l.current_stage() as i32;
    if stage >= (l.stage_count() as i32).wrapping_sub(1) || stage + 1 == 3 {
        return o(this.addr());
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&[(this.addr() + league::CURRENT_STAGE, 4)], || o(this.addr()), || bel_second_advance_stage(this.addr()));
    SCOREBOARD.record(same, || format!("bel_second_advance_stage({:#x}) original={:x?} rust={:x?}", this.addr(), mo, mr));
}

/// The Belgian Second Division: discipline rule 4 (`BELGIUM_LEAGUE`), the bench (4 substitutes named, 3 substitutions),
/// 4 stages besides the league (the stage vector, malloc of 16); with no saved state, the rules, the table, the
/// fixtures, the order, the statistics and the predicted positions (`construct_nation_division`).
/// Original: `BelSecond::BelSecond` (0x41f030, bel_second.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_bel_second(this: usize, year: u32, record: usize) -> usize {
    construct_nation_division(League(this), year, record, &BEL_SECOND_DIVISION, || {})
}

/// Comparer for `construct_bel_second`: only the original runs (`compare_nation_division_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_bel_second(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_BEL_SECOND);
    compare_nation_division_ctor("construct_bel_second", League(this), year, record, &BEL_SECOND_DIVISION, || o(this, year, record))
}

/// Sets up the rules of the Belgian Second Division: 2 rounds, 3 points for a win and 1 for a draw; 1 go up, 0 to the
/// promotion play-off, 1 to the relegation play-off and 2 go down; above: `KEY_CLUB_COMP_BELGIAN_FIRST_DIVISION`;
/// below: `KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION`; tie-breaker codes 3, 1, 2, 0 (`+0xc5`..); zeroes the class fields
/// `+0xf6`, `+0xf7`, `+0xf8` [inference: the period winners]; rule bits `+0xd9` = 0x43; then builds the main-stage
/// round table through virtual +0x3c into `league::ROUND_DATES` (`fra_first_apply_league_rules`). Returns 1.
/// Original: `BelSecond::set_up_rules` (0x41fea0, bel_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_second_set_up_rules(this: usize) -> u32 {
    covered!("mwc_4 bel second rules");
    fra_first_apply_league_rules(League(this), &bel_second_rules(this))
}

/// Comparer for `bel_second_set_up_rules`: a dry run (`compare_nation_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_BEL_SECOND_SET_UP_RULES);
    compare_nation_league_rules("bel_second_set_up_rules", League(this), bel_second_rules(this), || o(this), || bel_second_set_up_rules(this))
}

/// The Belgian Second Division has 18 clubs; prize fund by the share of 10,000 per place; TV pays 40,000 to each club
/// (before the fund).
///
/// `BelSecond::create_table()`: `+0x3e` = 18, the table (`exe::crt_malloc` of 18 x 0x3b; out of memory, the error box
/// of line 0x1a4 and 0) with the clubs of `KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION` in database order
/// (League::init_table_row); not full: 0. Full: the TV money (League::pay_tv_rights, 0x9c40 to every club), the fund
/// `+0x28` (League::calc_prize_fund, share 0x2710), the prize mode `+0xe1` = 1 and 1.
/// Original: `BelSecond::create_table` (0x41fd70, bel_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_second_create_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(0x12);
    if fra_first_fill_league_table(this, 0x989b54, 0x1a4, KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION) != Some(true) {
        return 0;
    }
    covered!("mwc_4 full table");
    eng_prm_pay_tv_rights(this.addr(), 0x9c40, 0); // mwc4: the TV money of each club
    let fund = exe::league_calc_prize_fund(this, 0x2710);
    this.set_prize_fund(fund);
    this.set_prize_mode(1);
    1
}

/// Comparer for `bel_second_create_table`: only the original runs, against the plan (`compare_nation_league_table`).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_BEL_SECOND_CREATE_TABLE);
    compare_nation_league_table("bel_second_create_table", League(this), 0x12, KEY_CLUB_COMP_BELGIAN_SECOND_DIVISION, Some(0x2710), || o(this))
}

/// A league result in a season split into periods (the Belgian Second Division and the Eerste Divisie): the result goes
/// to the league (League::add_result `exe::league_add_result`(this, fixture, arg): thiscall, ret 8); a fixture with no
/// stage yet (`fixture::STAGE_INDEX` = 0xff) gets the period of its round (`fixture::ROUND_NUMBER`, a signed word: the
/// number of `bounds` it has reached); while the league's current stage (`league::CURRENT_STAGE`) is below that period,
/// the next period stage is created (`create_period`(this, current stage byte + 1): push -> thiscall, ret 4); then the
/// result also goes to the period stage (its virtual +4 with (fixture, arg): thiscall) with the league's statistics
/// (`league::COMP_STATS`) set aside meanwhile, and the fixture's stage goes back to 0xff. Returns 1.
pub(crate) unsafe fn add_result_by_period(this: usize, fixture: usize, arg: u32, bounds: &[i16], create_period: usize) -> u32 {
    let this = League(this);
    let fixture = Fixture(fixture);
    exe::league_add_result(this, fixture, arg);
    if fixture.stage_index() != 0xff {
        return 1;
    }
    let round = fixture.round_number();
    fixture.set_stage_index(bounds.iter().take_while(|&&b| round >= b).count() as u8);
    let create: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(create_period);
    while (this.current_stage() as i32) < (fixture.stage_index() as i8) as i32 {
        create(this.addr(), (this.current_stage() as u8).wrapping_add(1) as u32);
    }
    let stats = this.comp_stats();
    this.set_comp_stats(0);
    let stage = read_usize(this.stages() + 4 * (fixture.stage_index() as i8) as isize as usize);
    let add: unsafe extern "thiscall" fn(usize, usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(stage) + 4));
    add(stage, fixture.addr(), arg);
    this.set_comp_stats(stats);
    fixture.set_stage_index(0xff);
    1
}

/// The common comparer of the period results: only the original runs (it creates stages and adds results); for a
/// fixture with no stage, the league's current stage must reach the period of its round and the fixture's stage must
/// be 0xff again.
pub(crate) unsafe fn compare_add_result_by_period(name: &str, this: usize, fixture: usize, bounds: &[i16], original: impl FnOnce() -> u32) -> u32 {
    let this = League(this);
    let fixture = Fixture(fixture);
    let open = fixture.stage_index() == 0xff;
    let round = fixture.round_number();
    let r = original();
    if open {
        let period = bounds.iter().take_while(|&&b| round >= b).count() as i32;
        let (stage, mark) = ((this.current_stage() as i32), fixture.stage_index());
        SCOREBOARD.record(r == 1 && stage >= period && mark == 0xff, || format!("{}({:#x}) round {} period {} stage {} mark {:#x} returned {}", name, this.addr(), round, period, stage, mark, r));
    }
    r
}

/// The rule writes of the Belgian Second Division (offset, size, value).
pub(crate) unsafe fn bel_second_rules(this: usize) -> Vec<(usize, u8, u32)> {
    let _ = this;
    let mut v = vec![(0xc5, 1, 3), (0x3c, 2, 2), (0xc3, 1, 1), (0xc4, 1, 2), (0x42, 1, 1), (0xc6, 1, 1), (0xc7, 1, 2), (0xc8, 1, 0), (0xbe, 1, 1), (0xbf, 1, 0), (0xc0, 1, 1), (0xc1, 1, 2), (0x1c, 4, read_usize(KEY_CLUB_COMP_BELGIAN_FIRST_DIVISION) as u32), (0xf8, 1, 0), (0xf7, 1, 0), (0xf6, 1, 0), (0x52, 1, 2), (0x20, 4, read_usize(KEY_CLUB_COMP_BELGIAN_THIRD_DIVISION) as u32), (0xd9, 2, 0x43)];
    v.push((0xc2, 1, 3)); // mwc4: the Belgian Second Division points for a win
    v
}

pub(crate) const BEL_SECOND_DIVISION: NationDivision = NationDivision {
    vtable: 0x9679f4,
    bench: Some((4, 3)),
    discipline: discipline_rule::BELGIUM_LEAGUE, // mwc4: the Belgian Second Division discipline rule
    stages: 4,
    set_up_rules: 0x41fea0,
    create_table: 0x41fd70,
    source_file: 0x989b54,
    box_lines: [0x4d, 0x54, 0x5b, 0x64, 0x6b],
};

/// Updates the staff records by a club's outcome in the Belgian Second Division (`bel_second_status_plan`): the records
/// on the Staff_Records object (`G_STAFF_RECORDS`, with this competition): promotion with its weight, the qualified
/// record (0, 0xa0, 0x2d); then the row statuses (`LeagueTableRow::set_status`). Returns the plan's value.
/// Original: `BelSecond::update_staff_records_for_status` (0x420790, bel_second.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn bel_second_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, fixture: usize, _a6: u32) -> i32 {
    let l = League(this);
    let p = bel_second_status_plan(l, club, status as u8, stage as u8, fixture);
    let (records, comp) = (read_usize(G_STAFF_RECORDS), l.competition().addr());
    for _ in 0..p.times {
        match p.record {
            BelSecondRecord::None => {}
            BelSecondRecord::Champions => exe::staff_records_add_league_champions_record(records, club, comp),
            BelSecondRecord::Promotion(weight) => {
                covered!("sbD_7 belgian second division promotion record");
                exe::staff_records_add_promotion_record(records, club, comp, weight);
            }
            BelSecondRecord::Qualified => exe::staff_records_add_qualified_for_round_record(records, club, comp, 0, 0xa0, 0x2d),
            BelSecondRecord::Relegation => {
                covered!("sbD_7 belgian second division relegation record");
                exe::staff_records_add_relegation_record(records, club, comp);
            }
        }
    }
    match p.rows {
        BelSecondRows::None => {}
        BelSecondRows::Every(s) => bel_second_rows_of(l, club).for_each(|row| LeagueTableRow(row).set_status(s)),
        BelSecondRows::First(s) => {
            if let Some(row) = bel_second_rows_of(l, club).next() {
                LeagueTableRow(row).set_status(s);
            }
        }
    }
    p.result
}

/// Rule: the news of a club's fate in the Belgian Second Division: in the promotion play-off group (stage 3), promoted
/// ("{club} win promotion", or with `body` the line naming the division) or missing out ("{club} miss out on
/// promotion"); in the relegation play-off (stage 4), avoiding relegation (status 1) or relegated (2 or 0xff), with
/// `body` the cup tie's text; the main stage the competitions' common text.
///
/// `BelSecond::build_fate_news_text(club, outcome, stage, a4, fixture, a6, a7, a8, body, text)`:
/// - stage byte 0xff: Comp::build_fate_news_text (`exe::comp_build_fate_news_text`, the same arguments, stage −1);
/// - stage 3: outcome 0 with `body` 0x989c4c, without it 0x989c18; outcome 0xfe with `body` 0x989b90, without it
///   0x987528; any other outcome nothing (`club_competition_fate_line` with `body`, `club_fate_line` without);
/// - stage 4: with `body` the cup tie text (`exe::comp_util_write_cup_tie_result_news`(club, fixture, a8, outcome, a6,
///   text), outcome 1 passed as 1); without it, outcome 1 "{club} avoid relegation" (0x987594), 2 or 0xff "{club}
///   relegated" (0x987564), any other the cup win or defeat text (`exe::comp_util_write_cup_win_or_defeat_news`(club,
///   fixture, outcome, text));
/// - other stages: nothing.
/// Original: `BelSecond::build_fate_news_text` (0x4209c0, bel_second.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn bel_second_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, body: u32, text: usize) {
    let l = League(this);
    match stage as u8 {
        0xff => exe::comp_build_fate_news_text(this, club_id, outcome, -1, a4, fixture, a6, a7, a8, body, text),
        3 => {
            let (with_body, headline) = match outcome as u8 {
                0 => (0x989c4c, 0x989c18),    // "{club} win promotion"
                0xfe => (0x989b90, 0x987528), // "{club} miss out on promotion"
                _ => return,
            };
            covered!("sbD_7 belgian second division play-off group text");
            if body != 0 {
                club_competition_fate_line(l, club_id, with_body, text);
            } else {
                club_fate_line(club_id, headline, text);
            }
        }
        4 => {
            let o = outcome as u8;
            if body != 0 {
                let outcome = if o == 1 { 1 } else { outcome };
                return exe::comp_util_write_cup_tie_result_news(club_id, fixture as u32, a8, outcome, a6, text);
            }
            covered!("sbD_7 belgian second division relegation play-off text");
            match o {
                1 => club_fate_line(club_id, 0x987594, text),        // "{club} avoid relegation"
                2 | 0xff => club_fate_line(club_id, 0x987564, text), // "{club} relegated"
                _ => exe::comp_util_write_cup_win_or_defeat_news(club_id, fixture as u32, outcome, text),
            }
        }
        _ => {}
    }
}

/// Comparer for `bel_second_update_staff_records_for_status`: only the original (it adds the records); the copy's
/// plan, made before, must give the same return and the same row statuses.
pub(crate) unsafe extern "thiscall" fn compare_bel_second_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, fixture: usize, a6: u32) -> i32 {
    let p = bel_second_status_plan(League(this), club, status as u8, stage as u8, fixture);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> i32>(IDX_BEL_SECOND_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, fixture, a6);
    let rows_ok = bel_second_rows_hold(League(this), club, p.rows);
    SCOREBOARD.record(r == p.result && rows_ok, || format!("bel_second_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {:#x}): original {} copy {} {:?} x{} rows {:?}", this, club, status as u8, stage as u8, r, p.result, p.record, p.times, p.rows));
    r
}

/// Comparer for `bel_second_build_fate_news_text`: the league texts (stage 3, and stage 4 without `body` for outcomes
/// 1, 2 and 0xff) side by side (`compare_text_writer`); the common text and the cup tie texts only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_bel_second_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_BEL_SECOND_BUILD_FATE_NEWS_TEXT);
    let own_text = match stage as u8 {
        3 => true,
        4 => body == 0 && matches!(outcome as u8, 1 | 2 | 0xff),
        _ => false,
    };
    if text == 0 || !own_text {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, text),
        |t| bel_second_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, body, t),
        || format!("bel_second_build_fate_news_text(club {}, outcome {}, stage {}, body {})", club_id, outcome as u8, stage as u8 as i8, body));
}

/// Rule: the promotion play-off group of the Belgian Second Division: the three period winners (rows already marked 1)
/// are completed to four with the best-placed clubs not yet decided, each marked, announced and given its progress; the
/// four meet in a home-and-away group (stage 3).
///
/// `BelSecond::create_playoff_group()`: the rows with `league_table_row::STATUS` 1 are counted; while fewer than 4, each
/// row in table order with status 0xff gets 1, the status announced (virtual `comp_vtable::ANNOUNCE_TEAM_STATUS`(club,
/// 1, `league::STAGE_INDEX`, 0, 0)) and its progress set (virtual `comp_vtable::SET_CLUB_PROGRESS`(club, the stage
/// index, 2, 2, 7)). The list (`exe::crt_malloc` of 0x10; none: the bel_second.cpp box of line 0x2ac and nothing else)
/// with the first four clubs with status 1; the round table of stage 3 (virtual `comp_vtable::CREATE_SCHEDULE`(3,
/// &rounds, &label, 0)); a League_Stage (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100, thiscall,
/// ret 0x58: this league, 4 clubs, the list, 2 legs, the competition, the table and its count, the win, draw and
/// category bytes, the tie-breaks, the places (1, 0, 0, 0), the year, 3, the label, importance 0x14, 1, 0, rule bits
/// 0x22, −1, prize fund 0 and prize mode 2) into stage slot 3; the list and the round table freed; no stage: the box of
/// line 0x2c5.
/// Original: `BelSecond::create_playoff_group` (0x420230, bel_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_second_create_playoff_group(this: usize) {
    let this = League(this);
    let row = |k: i32| LeagueTableRow(this.table() + k as usize * league_table_row::SIZE);
    let mut qualified = (0..this.club_count() as i32).filter(|&k| row(k).status() == 1).count() as i32;
    let mut k = 0i32;
    while k < this.club_count() as i32 && qualified < 4 {
        let r = row(k);
        if r.status() == 0xff {
            r.set_status(1);
            qualified += 1;
            let announce: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::ANNOUNCE_TEAM_STATUS));
            announce(this.addr(), r.club() as usize, 1, this.stage_index() as u32, 0, 0);
            belgian_progress_virtual(this, r.club() as usize);
        }
        k += 1;
    }
    let list = exe::crt_malloc(0x10);
    if list == 0 {
        return show_error_at(0x989b54, 0x2ac);
    }
    covered!("cx08_16 belgian play-off group");
    let (mut n, mut k) = (0usize, 0i32);
    while k < this.club_count() as i32 && n < 4 {
        if row(k).status() == 1 {
            write_usize(list + 4 * n, row(k).club() as usize);
            n += 1;
        }
        k += 1;
    }
    let places: [u8; 4] = [1, 0, 0, 0];
    let (mut rounds, mut label) = (0i16, 0i16);
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let table = schedule(this.addr(), 3, &mut rounds, &mut label, 0);
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this.addr(), 4, list, 2, this.competition().addr(), table, rounds as u16 as u32, this.win_points() as u32, this.draw_points() as u32,
            this.match_category() as u32, this.addr() + league::TIEBREAKS, places.as_ptr() as usize, this.year() as u16 as u32, 3, label as u16 as u32, 0x14, 1, 0, 0x22, -1, 0, 2)
    } else {
        0
    };
    write_usize(this.stages() + 0xc, s);
    exe::crt_free(list);
    exe::crt_free(table);
    if read_usize(this.stages() + 0xc) == 0 {
        show_error_at(0x989b54, 0x2c5);
    }
}

/// Comparer for `bel_second_create_playoff_group`: only the original (it marks, announces and builds the stage);
/// afterwards stage slot 3 must hold a stage of 4 clubs.
pub(crate) unsafe extern "thiscall" fn compare_bel_second_create_playoff_group(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_SECOND_CREATE_PLAYOFF_GROUP)(this);
    let s = read_usize(League(this).stages() + 0xc);
    SCOREBOARD.record(s != 0 && League(s).club_count() == 4, || format!("bel_second_create_playoff_group({:#x}): stage {:#x}", this, s));
}

/// Rule: each third of the Belgian Second Division season is a stage of its own with all 18 clubs: the first period
/// (10 rounds), the second and the third (12 each); creating it makes it the current stage.
///
/// `BelSecond::create_period_stage(period)`: the list (`exe::crt_malloc` of 4 × `league::CLUB_COUNT`; none: the
/// bel_second.cpp box of line 0x346 and nothing else) with the table's clubs in row order; a League_Stage
/// (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100: this league, the club count, the list, 1 leg,
/// the competition, no round table and 0 rounds, the win, draw and category bytes, the tie-breaks, the places (0, 1, 0,
/// 0), the year, the period, the label 0x439 + period (0x43b from the third on), importance 0, 1, 0, rule bits 2, 10
/// for the first period and 12 for the others in the −1 slot, prize fund 0 and prize mode 2) into stage slot `period`
/// (0 without memory, unchecked); `league::CURRENT_STAGE` = the period; the list freed.
/// Original: `BelSecond::create_period_stage` (0x4204d0, bel_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn bel_second_create_period_stage(this: usize, period: u32) {
    let this = League(this);
    let list = exe::crt_malloc((this.club_count() as i32 as u32).wrapping_mul(4));
    if list == 0 {
        return show_error_at(0x989b54, 0x346);
    }
    let mut k: i16 = 0;
    while k < this.club_count() {
        write_usize(list + 4 * k as usize, LeagueTableRow(this.table() + k as usize * league_table_row::SIZE).club() as usize);
        k += 1;
    }
    let (label, rounds) = match period as u8 {
        0 => (0x439u32, 10i32),
        1 => (0x43a, 12),
        _ => (0x43b, 12),
    };
    covered!("cx08_16 belgian period stage");
    let places: [u8; 4] = [0, 1, 0, 0];
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this.addr(), this.club_count() as u16 as u32, list, 1, this.competition().addr(), 0, 0, this.win_points() as u32, this.draw_points() as u32,
            this.match_category() as u32, this.addr() + league::TIEBREAKS, places.as_ptr() as usize, this.year() as u16 as u32, period, label, 0, 1, 0, 2, rounds, 0, 2)
    } else {
        0
    };
    let g = period as u8 as i8 as i32;
    write_usize(this.stages() + 4 * g as usize, s);
    this.set_current_stage(g as usize);
    exe::crt_free(list);
}

/// Comparer for `bel_second_create_period_stage`: only the original (it builds the stage); afterwards the period's slot
/// must hold a stage and be the current stage.
pub(crate) unsafe extern "thiscall" fn compare_bel_second_create_period_stage(this: usize, period: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_BEL_SECOND_CREATE_PERIOD_STAGE)(this, period);
    let (l, g) = (League(this), period as u8 as i8 as i32);
    let s = read_usize(l.stages() + 4 * g as usize);
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == g, || format!("bel_second_create_period_stage({:#x}, {}): stage {:#x}, current {}", this, g, s, l.current_stage() as i32));
}

/// Rule: after the usual table update, the winner of the next period still undecided, once that period's stage is
/// reached and its table leader is marked champion (1), qualifies for the play-off: its row in the league table, if
/// still undecided, is marked 1, the news sent and its progress set; then that period counts as won.
///
/// `BelSecond::update_positions_and_status()`: League::update_positions_and_status (0x684cd0, through its detour); the
/// first period whose flag (`BEL_SECOND_PERIOD_WON` + 0..2) is 0 (none: nothing else); with `league::CURRENT_STAGE` at
/// or past it (period − 1) and the first row of that period stage's table with status 1, its club: each league table row
/// of that club with status 0xff gets 1, BelSecond::send_period_winner_news (0x420ca0, thiscall(club, period), ret 8)
/// and `belgian_progress_virtual`; then the flag of the first period still at 0 becomes 1.
/// Original: `BelSecond::update_positions_and_status` (0x420680, bel_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn bel_second_update_positions_and_status(this: usize) {
    let l = League(this);
    exe::league_update_positions_and_status(this);
    let Some(period) = (0..3).find(|&p| read_u8(this + BEL_SECOND_PERIOD_WON + p) == 0) else {
        return;
    };
    if (l.current_stage() as i32) < period as i32 {
        return;
    }
    let leader = LeagueTableRow(League(read_usize(l.stages() + 4 * period)).table());
    if leader.status() != 1 {
        return;
    }
    covered!("cx08_16 belgian period winner");
    let club = leader.club() as usize;
    let mut k = 0i32;
    while k < l.club_count() as i32 {
        let row = LeagueTableRow(l.table() + k as usize * league_table_row::SIZE);
        if row.club() as usize == club && row.status() == 0xff {
            row.set_status(1);
            exe::belsecond_send_period_winner_news(this, row.club() as usize, period as u32 + 1);
            belgian_progress_virtual(l, row.club() as usize);
        }
        k += 1;
    }
    let first_open = (0..3).find(|&p| read_u8(this + BEL_SECOND_PERIOD_WON + p) == 0).unwrap_or(2);
    write_u8(this + BEL_SECOND_PERIOD_WON + first_open, 1);
}

/// Comparer for `bel_second_update_positions_and_status`: only the original (it updates the table and sends news).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_update_positions_and_status(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_BEL_SECOND_UPDATE_POSITIONS_AND_STATUS)(this)
}

/// Rule: a club that wins a third of the Belgian Second Division season gets the news (type 0x11) of its play-off
/// place, sent to the managers of the division.
///
/// `BelSecond::send_period_winner_news(club, period)`: a local NewsItem (`exe::new_newsitem`(0x11, 0)) with the club's id
/// (slot 0), the period (slot 1, its signed byte) and the competition's id (slot 2), sent by News::send_to_division_managers
/// (`exe::news_send_to_division_managers` on `G_NEWS`, with the competition record).
/// Original: `BelSecond::send_period_winner_news` (0x420ca0, bel_second.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn bel_second_send_period_winner_news(this: usize, club: usize, period: u32) {
    let comp = League(this).competition().addr();
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0x11, 0);
    exe::newsitem_set_slot(n, 0, read_u32(club));
    exe::newsitem_set_slot(n, 1, period as u8 as i8 as i32 as u32);
    exe::newsitem_set_slot(n, 2, read_u32(comp));
    covered!("cx08_17 belgian period winner news");
    exe::news_send_to_division_managers(read_usize(G_NEWS), n, comp);
}

/// Comparer for `bel_second_send_period_winner_news`: only the original (it sends the news).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_send_period_winner_news(this: usize, club: usize, period: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_BEL_SECOND_SEND_PERIOD_WINNER_NEWS)(this, club, period)
}

/// Rule: the Belgian Second Division progress codes: in the league a period winner (marked 1 in the table) keeps its
/// codes; otherwise the best code 2 to 5 becomes 2 and the worst code 2 to 5 becomes 5; in the play-off group (stage 3)
/// each code goes up by one; elsewhere as they come.
///
/// `BelSecond::set_club_progress(club, stage, current, best, worst)`: the club's entry (`exe::comp_stats_find_club_entry`,
/// unchecked) and its row status in the league table (0xff without a row; the first row of the club, in order). At the
/// stage byte 0xff: status 1 writes nothing; otherwise best 2..=5 → 2 and worst 2..=5 → 5. At stage 3, each code + 1.
/// The bytes go to `comp_stats_club::CURRENT_POSITION`, `BEST_POSITION` and `WORST_POSITION`.
/// Original: `BelSecond::set_club_progress` (0x420d40, bel_second.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn bel_second_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let l = League(this);
    let e = exe::comp_stats_find_club_entry(l.comp_stats(), club);
    let mut status = 0xffu8;
    let mut k: i16 = 0;
    while k < l.club_count() {
        let row = LeagueTableRow(l.table() + k as usize * league_table_row::SIZE);
        if row.club() as usize == club {
            status = row.status();
            break;
        }
        k += 1;
    }
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    match stage as u8 {
        0xff => {
            if status == 1 {
                covered!("cx08_17 belgian period winner keeps progress");
                return;
            }
            if (2..=5).contains(&b) {
                b = 2;
            }
            if (2..=5).contains(&w) {
                w = 5;
            }
        }
        3 => {
            covered!("cx08_17 belgian play-off progress");
            (c, b, w) = (c.wrapping_add(1), b.wrapping_add(1), w.wrapping_add(1));
        }
        _ => {}
    }
    write_u8(e + comp_stats_club::CURRENT_POSITION, c);
    write_u8(e + comp_stats_club::BEST_POSITION, b);
    write_u8(e + comp_stats_club::WORST_POSITION, w);
}

/// Comparer for `bel_second_set_club_progress`: side by side on the 3 bytes (`compare_group_championship_progress`).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_BEL_SECOND_SET_CLUB_PROGRESS);
    compare_group_championship_progress("bel_second_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || bel_second_set_club_progress(this, club, stage, current, best, worst));
}

/// The table rows (`league::TABLE`, 0x3b bytes each) whose club is `club`, in order.
pub(crate) unsafe fn bel_second_rows_of(this: League, club: usize) -> impl Iterator<Item = usize> {
    (0..this.club_count().max(0) as usize).map(move |r| this.table() + r * 0x3b).filter(move |&row| read_usize(row) == club)
}

/// The plan of the Belgian Second Division status update (no side effects):
/// - main stage (byte 0xff): status 5 the champions record, 0 promotion (weight 0x64), 1 the qualified record, 3
///   relegation; 0 returned;
/// - stages 0 to 2 (and any other negative byte): −1;
/// - stage 3, the promotion play-off group: with status 0 every table row of the club gets row status 0 and a
///   promotion record (weight 0x32) each, 0 returned; with another status the first row of the club gets 0xff and −1
///   is returned (no row: 0);
/// - stage 4, the relegation play-off: only for clubs of this division (`club::DIVISION` = this competition), else −1;
///   status 1 with the match's +0x34 word at 2: the club's first row 0xfe; status 2 or 0xff: that row (if any) 3 and
///   the relegation record; 0 returned;
/// - stages above 4: 0.
pub(crate) unsafe fn bel_second_status_plan(this: League, club: usize, status: u8, stage: u8, fixture: usize) -> BelSecondStatusPlan {
    let fixture = Fixture(fixture);
    let plan = |rows: BelSecondRows, record: BelSecondRecord, times: usize, result: i32| BelSecondStatusPlan { rows, record, times, result };
    match stage {
        0xff => {
            let record = match status {
                5 => BelSecondRecord::Champions,
                0 => BelSecondRecord::Promotion(0x64),
                1 => BelSecondRecord::Qualified,
                3 => BelSecondRecord::Relegation,
                _ => BelSecondRecord::None,
            };
            plan(BelSecondRows::None, record, 1, 0)
        }
        s if (s as i8) < 3 => plan(BelSecondRows::None, BelSecondRecord::None, 0, -1),
        3 => {
            let n = bel_second_rows_of(this, club).count();
            match status {
                0 => plan(BelSecondRows::Every(0), BelSecondRecord::Promotion(0x32), n, 0),
                _ if n > 0 => plan(BelSecondRows::First(0xff), BelSecondRecord::None, 0, -1),
                _ => plan(BelSecondRows::None, BelSecondRecord::None, 0, 0),
            }
        }
        4 => {
            if Club(club).division().addr() != this.competition().addr() {
                return plan(BelSecondRows::None, BelSecondRecord::None, 0, -1);
            }
            match status {
                1 if (fixture.round_number() as u16) == 2 => plan(BelSecondRows::First(0xfe), BelSecondRecord::None, 0, 0), // +0x34: the match's leg count [inference]
                2 | 0xff => plan(BelSecondRows::First(3), BelSecondRecord::Relegation, 1, 0),
                _ => plan(BelSecondRows::None, BelSecondRecord::None, 0, 0),
            }
        }
        _ => plan(BelSecondRows::None, BelSecondRecord::None, 0, 0),
    }
}

/// Whether the club's rows carry the statuses of the plan.
pub(crate) unsafe fn bel_second_rows_hold(this: League, club: usize, rows: BelSecondRows) -> bool {
    match rows {
        BelSecondRows::None => true,
        BelSecondRows::Every(s) => bel_second_rows_of(this, club).all(|row| LeagueTableRow(row).status() == s),
        BelSecondRows::First(s) => bel_second_rows_of(this, club).next().map_or(true, |row| LeagueTableRow(row).status() == s),
    }
}

/// A club's one-line fate text: `format` with the club's short-name gender twice and its short name, into the shared
/// buffer [`PRAISE_TEXT_BUFFER`], set into the Text, and the short name linked to the club (0x7d5).
pub(crate) unsafe fn club_fate_line(club_id: u32, format: usize, text: usize) {
    let club = club_at(club_id as i32 as isize);
    let g = club.short_gender_name() as i8 as i32;
    story_lang!(PRAISE_TEXT_BUFFER, format, g, g, club.addr() + club::SHORT_NAME);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
}

/// A club's fate text naming the competition: `format` with the club's short-name gender twice, the competition's
/// name gender twice, the club's short name and the competition's name (the record at `league::COMPETITION`), into
/// [`PRAISE_TEXT_BUFFER`]; links: the club (0x7d5) and the competition (0x7d0).
pub(crate) unsafe fn club_competition_fate_line(this: League, club_id: u32, format: usize, text: usize) {
    let club = club_at(club_id as i32 as isize);
    let comp = this.competition().addr();
    let (cg, kg) = (club.short_gender_name() as i8 as i32, read_i8(comp + competition::GENDER_NAME) as i32);
    story_lang!(PRAISE_TEXT_BUFFER, format, cg, cg, kg, kg, club.addr() + club::SHORT_NAME, comp + competition::NAME);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
    exe::text_add_link(text, (comp + competition::NAME) as *const u8, 0x7d0, comp);
}

/// A Belgian Second Division club's progress at a period or play-off place: virtual `comp_vtable::SET_CLUB_PROGRESS`
/// (club, `league::STAGE_INDEX`, 2, 2, 7).
pub(crate) unsafe fn belgian_progress_virtual(this: League, club: usize) {
    let progress: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_CLUB_PROGRESS));
    progress(this.addr(), club, this.stage_index() as u32, 2, 2, 7);
}

/// What `bel_second_update_staff_records_for_status` does for an outcome: the status written on the club's table
/// rows, the staff record and how many times it is added, and the value returned.
pub(crate) struct BelSecondStatusPlan {
    pub(crate) rows: BelSecondRows,
    pub(crate) record: BelSecondRecord,
    pub(crate) times: usize,
    pub(crate) result: i32,
}

/// The Belgian Second Division period winner flags (bytes at +0xf6, +0xf7 and +0xf8: 1 once the first, second or third
/// period has its winner) [inference: set_up_rules clears them, update_positions_and_status sets them in turn].
pub(crate) const BEL_SECOND_PERIOD_WON: usize = 0xf6;

/// The staff record an outcome of the Belgian Second Division adds (promotion with its weight).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum BelSecondRecord {
    None,
    Champions,
    Promotion(u32),
    Qualified,
    Relegation,
}

/// Which of the club's table rows get a status: none, every one of them, or only the first.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum BelSecondRows {
    None,
    Every(u8),
    First(u8),
}

/// Rule: the Belgian Second Division reads its three period winner flags and two dwords back from the saved game.
///
/// `BelSecond::load_extra_data(file)`: `exe::crt_fread` of each part of `BEL_SECOND_EXTRA_DATA` (no read is checked).
/// Returns 1.
/// Original: `BelSecond::load_extra_data` (0x420e30, bel_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn bel_second_load_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx08_19 belgian second division data loaded");
    for (offset, size, count) in BEL_SECOND_EXTRA_DATA {
        exe::crt_fread(this + offset, size, count, file);
    }
    1
}

/// Rule: the Belgian Second Division writes its three period winner flags and two dwords to the saved game.
///
/// `BelSecond::save_extra_data(file)`: `exe::crt_fwrite` of each part of `BEL_SECOND_EXTRA_DATA` (none checked).
/// Returns the last write's count (what the original leaves in eax).
/// Original: `BelSecond::save_extra_data` (0x420e90, bel_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn bel_second_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx08_19 belgian second division data saved");
    let mut r = 0;
    for (offset, size, count) in BEL_SECOND_EXTRA_DATA {
        r = exe::crt_fwrite(this + offset, size, count, file);
    }
    r
}

/// Comparer for `bel_second_load_extra_data`: the original reads, the file goes back and the copy reads again; the
/// fields, the returns and the file positions must match (`compare_cup_extra_data_load`).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_BEL_SECOND_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("bel_second_load_extra_data", this, file, &[(0xee, 8), (BEL_SECOND_PERIOD_WON, 3)], || o(this, file), || bel_second_load_extra_data(this, file))
}

/// Comparer for `bel_second_save_extra_data`: it writes the saved game (it cannot run twice), so only the original runs;
/// the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_bel_second_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_BEL_SECOND_SAVE_EXTRA_DATA)(this, file)
}

/// The Belgian Second Division's own data in the temporary file, in the file's order: the three period winner flags
/// (`BEL_SECOND_PERIOD_WON` + 0, 1, 2; a byte each) and the two dwords at +0xee [inference: club ids kept for the
/// play-off].
pub(crate) const BEL_SECOND_EXTRA_DATA: [(usize, u32, u32); 4] = [(BEL_SECOND_PERIOD_WON, 1, 1), (BEL_SECOND_PERIOD_WON + 1, 1, 1), (BEL_SECOND_PERIOD_WON + 2, 1, 1), (0xee, 4, 2)];

/// Destroys the Belgian Second Division (`drop_stats_league` with the vtable 0x9679f4).
/// Original: `BelSecond::~BelSecond` (0x41f280, bel_second.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_bel_second(this: usize) {
    drop_stats_league(this, 0x9679f4);
}

/// The scalar deleting destructor of the Belgian Second Division (`delete_through`).
/// Original: `BelSecond::scalar_deleting_destructor` (0x41f260, bel_second.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_bel_second(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x41f280)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_bel_second(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_BEL_SECOND)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_bel_second(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_BEL_SECOND)(this, flags)
}

/// The Belgian Second Division schedule: the season (the main stage) in 34 rounds from 23 August to 6 May of the next
/// year, with no TV slots; the promotion play-off group (stage 3) in 6 rounds from 13 to 31 May; the play-off cup (stage
/// 4) in three single-leg rounds in May (draws on 8, 15 and 22 May, matches from 14, 21 and 28 May).
///
/// `BelSecond::create_schedule(stage, &rounds, &extra, &is_league)`. Stage −1: is_league (if asked) = 1, rounds = 34,
/// extra = 0, the league table of 34 × 0x41 bytes (box of line 0xb1). Stage 3: is_league = 1, rounds = 6, extra =
/// 0xa0, 6 league rounds (box 0x12b). Stage 4: is_league = 0, rounds = 3, extra = 0x452, the cup table of 3 × 0x68
/// bytes (box 0x151). Any other stage: 0 and nothing written. The tables come from `exe::crt_malloc` (out of memory:
/// the bel_second.cpp box and 0).
/// Original: `BelSecond::create_schedule` (0x41f340, bel_second.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn bel_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    let (is_league, n, code, row): (i32, i16, i16, u32) = match stage as u8 {
        0xff => (1, 0x22, 0, 0xb1),
        3 => (1, 6, 0xa0, 0x12b),
        4 => (0, 3, 0x452, 0x151),
        _ => return 0,
    };
    if !league.is_null() {
        *league = is_league;
    }
    *rounds = n;
    *extra = code;
    let t = exe::crt_malloc(n as u32 * if is_league != 0 { 0x41 } else { cup_round::SIZE as u32 });
    if t == 0 {
        show_error_at(0x989b54, row);
        return 0;
    }
    covered!("cx08_14 belgian second schedule");
    let year = this.year();
    match stage as u8 {
        0xff => fra_third_write_league_rounds(t, year as u16 as u32, 0, &BEL_SECOND_SEASON_ROUNDS),
        3 => fra_third_write_league_rounds(t, year as u16 as u32, 0, &BEL_SECOND_PLAYOFF_GROUP_ROUNDS),
        _ => {
            for (i, r) in BEL_SECOND_PLAYOFF_CUP_ROUNDS.iter().enumerate() {
                eng_cc_cup_write_cup_round(t, i as u32, r, year as i32 as u32);
            }
        }
    }
    t
}

/// Comparer for `bel_second_create_schedule`: side by side (`compare_staged_schedule`; the cup rounds at stage 4).
pub(crate) unsafe extern "thiscall" fn compare_bel_second_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_BEL_SECOND_CREATE_SCHEDULE);
    let kind = if stage as u8 == 4 { ScheduleTable::CupRounds } else { ScheduleTable::LeagueRounds };
    compare_staged_schedule("bel_second_create_schedule", stage, rounds, extra, league, kind,
        || o(this, stage, rounds, extra, league), |r, e, l| bel_second_create_schedule(this, stage, r, e, l))
}

/// The play-off cup (stage 4): three single-leg rounds (6, 4 and 2 clubs), no prizes.
pub(crate) const BEL_SECOND_PLAYOFF_CUP_ROUNDS: [EngCcCupCupRound; 3] = [
    cql10r((8, 4, 1, 0), (14, 4, 1, 6, 2, 0x28), 0x78, (0, 3, 0), 5, (6, 3, 6, 0), (0, 1, 0), (0, 0, 0)),
    cql10r((15, 4, 1, 0), (21, 4, 1, 6, 2, 0x28), 0x82, (0, 3, 0), 5, (4, 2, 1, 6), (0, 1, 0), (0, 0, 0)),
    cql10r((22, 4, 1, 0), (28, 4, 1, 6, 2, 0x28), 0x96, (0, 3, 0), 5, (2, 1, 0, 0), (0, 1, 0), (0, 0, 0)),
];

/// The season: 34 rounds (date, TV slots).
pub(crate) const BEL_SECOND_SEASON_ROUNDS: [FraThirdLeagueRound; 34] = [
    (23, 7, 0, 2, 2, &[(-1, -1, -1)]), // 0: 23 Aug
    (30, 7, 0, 2, 2, &[(-1, -1, -1)]), // 1: 30 Aug
    (3, 8, 0, 6, 1, &[(-1, -1, -1)]), // 2: 3 Sep
    (10, 8, 0, 6, 1, &[(-1, -1, -1)]), // 3: 10 Sep
    (17, 8, 0, 6, 1, &[(-1, -1, -1)]), // 4: 17 Sep
    (24, 8, 0, 6, 1, &[(-1, -1, -1)]), // 5: 24 Sep
    (1, 9, 0, 6, 1, &[(-1, -1, -1)]), // 6: 1 Oct
    (8, 9, 0, 6, 1, &[(-1, -1, -1)]), // 7: 8 Oct
    (15, 9, 0, 6, 1, &[(-1, -1, -1)]), // 8: 15 Oct
    (22, 9, 0, 6, 1, &[(-1, -1, -1)]), // 9: 22 Oct
    (29, 9, 0, 6, 1, &[(-1, -1, -1)]), // 10: 29 Oct
    (12, 10, 0, 6, 1, &[(-1, -1, -1)]), // 11: 12 Nov
    (19, 10, 0, 6, 1, &[(-1, -1, -1)]), // 12: 19 Nov
    (26, 10, 0, 6, 1, &[(-1, -1, -1)]), // 13: 26 Nov
    (3, 11, 0, 6, 1, &[(-1, -1, -1)]), // 14: 3 Dec
    (10, 11, 0, 6, 1, &[(-1, -1, -1)]), // 15: 10 Dec
    (17, 11, 0, 6, 1, &[(-1, -1, -1)]), // 16: 17 Dec
    (7, 0, 1, 6, 1, &[(-1, -1, -1)]), // 17: 7 Jan (+1 year)
    (14, 0, 1, 6, 1, &[(-1, -1, -1)]), // 18: 14 Jan (+1 year)
    (21, 0, 1, 6, 1, &[(-1, -1, -1)]), // 19: 21 Jan (+1 year)
    (28, 0, 1, 6, 1, &[(-1, -1, -1)]), // 20: 28 Jan (+1 year)
    (4, 1, 1, 6, 1, &[(-1, -1, -1)]), // 21: 4 Feb (+1 year)
    (11, 1, 1, 6, 1, &[(-1, -1, -1)]), // 22: 11 Feb (+1 year)
    (18, 1, 1, 6, 1, &[(-1, -1, -1)]), // 23: 18 Feb (+1 year)
    (25, 1, 1, 6, 1, &[(-1, -1, -1)]), // 24: 25 Feb (+1 year)
    (4, 2, 1, 6, 1, &[(-1, -1, -1)]), // 25: 4 Mar (+1 year)
    (11, 2, 1, 6, 1, &[(-1, -1, -1)]), // 26: 11 Mar (+1 year)
    (18, 2, 1, 6, 1, &[(-1, -1, -1)]), // 27: 18 Mar (+1 year)
    (25, 2, 1, 6, 1, &[(-1, -1, -1)]), // 28: 25 Mar (+1 year)
    (8, 3, 1, 6, 1, &[(-1, -1, -1)]), // 29: 8 Apr (+1 year)
    (15, 3, 1, 6, 1, &[(-1, -1, -1)]), // 30: 15 Apr (+1 year)
    (22, 3, 1, 6, 1, &[(-1, -1, -1)]), // 31: 22 Apr (+1 year)
    (29, 3, 1, 6, 1, &[(-1, -1, -1)]), // 32: 29 Apr (+1 year)
    (6, 4, 1, 6, 1, &[(-1, -1, -1)]), // 33: 6 May (+1 year)
];

/// The promotion play-off group: 6 rounds (date, TV slots).
pub(crate) const BEL_SECOND_PLAYOFF_GROUP_ROUNDS: [FraThirdLeagueRound; 6] = [
    (13, 4, 1, 6, 2, &[(-1, -1, -1)]), // 0: 13 May (+1 year)
    (17, 4, 1, 3, 2, &[(-1, -1, -1)]), // 1: 17 May (+1 year)
    (20, 4, 1, 6, 2, &[(-1, -1, -1)]), // 2: 20 May (+1 year)
    (24, 4, 1, 3, 2, &[(-1, -1, -1)]), // 3: 24 May (+1 year)
    (27, 4, 1, 6, 2, &[(-1, -1, -1)]), // 4: 27 May (+1 year)
    (31, 4, 1, 3, 2, &[(-1, -1, -1)]), // 5: 31 May (+1 year)
];
