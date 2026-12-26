use super::*;

/// Rule: the Dutch Eerste Divisie turnover (called by the Eredivisie's): the season reopened, last season's stages
/// destroyed and the league rebuilt for the next year (`rebuild_season` with HolFirst::create_table at 0x5f6240 and the
/// boxes of hol_first.cpp at lines 0x1ff, 0x206, 0x20c, 0x213; the predicted positions), then the board expectations and
/// the officials (`set_expectations_and_renew_officials`), whose eax is returned. After a box: 0.
/// Original: `HolFirst::start_new_season` (0x5f63f0, hol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_first_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x5f6240, 0x9cee08, [0x1ff, 0x206, 0x20c, 0x213], 1) {
        return 0;
    }
    covered!("mwc_19 dutch eerste divisie turnover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `hol_first_start_new_season`: only the original runs (it frees and rebuilds the league); the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_hol_first_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_FIRST_START_NEW_SEASON);
    compare_state_league_new_season("hol_first_start_new_season", League(this), || o(this))
}

/// Rule: an Eerste Divisie result also counts in its period: rounds 1..7 the first period, 8..15 the second, 16..25 the
/// third, 26 on the fourth; `add_result_by_period` with the bounds 8, 16 and 26 and HolFirst::create_period_stage
/// (0x5f6ad0).
/// Original: `HolFirst::add_result` (0x5f65b0, hol_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn hol_first_add_result(this: usize, fixture: usize, arg: u32) -> u32 {
    covered!("mwc_24 eerste divisie result");
    add_result_by_period(this, fixture, arg, &[8, 16, 26], 0x5f6ad0) // mwc24: the Dutch periods
}

/// Comparer for `hol_first_add_result` (`compare_add_result_by_period`).
pub(crate) unsafe extern "thiscall" fn compare_hol_first_add_result(this: usize, fixture: usize, arg: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_HOL_FIRST_ADD_RESULT);
    compare_add_result_by_period("hol_first_add_result", this, fixture, &[8, 16, 26], || o(this, fixture, arg))
}

/// Rule: the next stage of the Eerste Divisie: past the last stage, the error box; otherwise only when the Eredivisie is
/// complete: its positions and statuses are updated and the current stage goes up by one; on reaching stage 4 (after
/// the four periods) the play-off groups are built. With the Eredivisie still playing, nothing (it asks again later).
///
/// At the last stage (`league::CURRENT_STAGE` ≥ `league::STAGE_COUNT` − 1, signed) the box of hol_first.cpp at line
/// 0x263. Otherwise `premier_division_complete`(`KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION`) (virtual
/// `comp_vtable::CHECK_COMPLETE` with (0, 1)); when complete, `update_premier_division_status` (virtual
/// `league_vtable::UPDATE_POSITIONS_AND_STATUS`), the current stage (read again) + 1 and, at 4,
/// HolFirst::create_play_off_groups (0x5f6720, thiscall, ret 0, not ported).
/// Original: `HolFirst::advance_stage` (0x5f6650, hol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_first_advance_stage(this: usize) {
    let l = League(this);
    if (l.current_stage() as i32) >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0x9cee08, 0x263);
    }
    if !premier_division_complete(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) {
        return;
    }
    update_premier_division_status(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION);
    let stage = (l.current_stage() as i32).wrapping_add(1);
    l.set_current_stage(stage as usize);
    covered!("mwc_25 eerste divisie next stage");
    if stage == 4 { // mwc25: the play-off groups after the four periods
        call_on_league(0x5f6720, l);
    }
}

/// Comparer for `hol_first_advance_stage`: only the original runs (it asks the Eredivisie and updates it). Without the
/// play-off it is `compare_first_division_advance`; on reaching stage 4, `HolFirst::create_play_off_groups` (0x5f6720)
/// adds stages 4 and 5 (the virtual `+0x3c` with 4 and with 5) and the original ends on 5: in the 310th batch's real
/// game `before=3 after=5`, a false alarm of the one-step rule.
pub(crate) unsafe extern "thiscall" fn compare_hol_first_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_HOL_FIRST_ADVANCE_STAGE);
    let l = League(this);
    let before = l.current_stage() as i32;
    if before + 1 != 4 || before >= (l.stage_count() as i32).wrapping_sub(1) {
        return compare_first_division_advance("hol_first_advance_stage", l, || o(this));
    }
    o(this);
    let after = l.current_stage() as i32;
    SCOREBOARD.record(after == before || after == 5, || format!("hol_first_advance_stage({:#x}) before={} after={} (play-off: 5 expected)", this, before, after));
}

/// The Dutch Eerste Divisie: discipline rule 15 (`HOLLAND`), 6 stages besides the league (the stage vector, malloc of
/// 24); with no saved state, the rules, the table, the fixtures, the order, the statistics and the predicted positions
/// (`construct_nation_division`).
/// Original: `HolFirst::HolFirst` (0x5f5490, hol_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_hol_first(this: usize, year: u32, record: usize) -> usize {
    construct_nation_division(League(this), year, record, &HOL_FIRST_DIVISION, || {})
}

/// Comparer for `construct_hol_first`: only the original runs (`compare_nation_division_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_hol_first(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_HOL_FIRST);
    compare_nation_division_ctor("construct_hol_first", League(this), year, record, &HOL_FIRST_DIVISION, || o(this, year, record))
}

/// Sets up the rules of the Dutch Eerste Divisie: 2 rounds, 3 points for a win and 1 for a draw; 1 go up, 0 to the
/// promotion play-off, 0 to the relegation play-off and 0 go down; above: `KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION`;
/// below: none; tie-breaker codes 1, 2, 0 (`+0xc5`..); 7 substitutes named and 3 substitutions; zeroes the class fields
/// `+0xee`, `+0xef`, `+0xf0`, `+0xf1` [inference: the period winners]; then builds the main-stage round table through
/// virtual +0x3c into `league::ROUND_DATES` (`fra_first_apply_league_rules`). Returns 1.
/// Original: `HolFirst::set_up_rules` (0x5f6340, hol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_first_set_up_rules(this: usize) -> u32 {
    covered!("mwc_10 hol first rules");
    fra_first_apply_league_rules(League(this), &hol_first_rules(this))
}

/// Comparer for `hol_first_set_up_rules`: a dry run (`compare_nation_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_hol_first_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_FIRST_SET_UP_RULES);
    compare_nation_league_rules("hol_first_set_up_rules", League(this), hol_first_rules(this), || o(this), || hol_first_set_up_rules(this))
}

/// The Dutch Eerste Divisie has 18 clubs, with no prize fund and no TV money.
///
/// `HolFirst::create_table()`: `+0x3e` = 18, the table (`exe::crt_malloc` of 18 x 0x3b; out of memory, the error box of
/// line 0x19d and 0) with the clubs of `KEY_CLUB_COMP_DUTCH_TOTO_DIVISION` in database order (League::init_table_row);
/// not full: 0. Full: 1 (nothing else is written).
/// Original: `HolFirst::create_table` (0x5f6240, hol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_first_create_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(0x12); // mwc10: 18 clubs
    (fra_first_fill_league_table(this, 0x9cee08, 0x19d, KEY_CLUB_COMP_DUTCH_TOTO_DIVISION) == Some(true)) as u32
}

/// Comparer for `hol_first_create_table`: only the original runs, against the plan (`compare_nation_league_table`).
pub(crate) unsafe extern "thiscall" fn compare_hol_first_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_HOL_FIRST_CREATE_TABLE);
    compare_nation_league_table("hol_first_create_table", League(this), 0x12, KEY_CLUB_COMP_DUTCH_TOTO_DIVISION, None, || o(this))
}

/// The Premier Division object of key `premier` (`G_COMP_OBJECT_TABLE` by its id) is complete: virtual
/// `comp_vtable::CHECK_COMPLETE` with (0, 1) (push 1; push 0; mov ecx -> thiscall, ret 8; the byte in al).
pub(crate) unsafe fn premier_division_complete(premier: usize) -> bool {
    let p = comp_by_global(premier);
    let complete: unsafe extern "thiscall" fn(usize, u32, u32) -> u8 = core::mem::transmute(read_usize(read_usize(p) + comp_vtable::CHECK_COMPLETE));
    complete(p, 0, 1) != 0
}

/// Brings the table positions and statuses of the Premier Division of key `premier` up to date: virtual
/// `league_vtable::UPDATE_POSITIONS_AND_STATUS` (mov ecx -> thiscall, ret 0).
pub(crate) unsafe fn update_premier_division_status(premier: usize) {
    let p = comp_by_global(premier);
    let update: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(p) + league_vtable::UPDATE_POSITIONS_AND_STATUS));
    update(p);
}

/// The comparer of the two stage advances: only the original runs (it updates the Premier Division and may build the
/// play-off); the current stage must stay (at the last stage, or with the Premier Division still playing) or go up by
/// one, and on reaching 0 the first stage slot must hold a stage.
pub(crate) unsafe fn compare_first_division_advance(name: &str, this: League, original: impl FnOnce()) {
    let before = this.current_stage() as i32;
    let last = before >= (this.stage_count() as i32).wrapping_sub(1);
    original();
    let after = this.current_stage() as i32;
    let ok = if last { after == before } else { (after == before || after == before + 1) && (after != 0 || before == 0 || read_usize(this.stages()) != 0) };
    SCOREBOARD.record(ok, || format!("{}({:#x}) before={} after={} stages={}", name, this.addr(), before, after, this.stage_count()));
}

/// The rule writes of the Dutch Eerste Divisie (offset, size, value).
pub(crate) unsafe fn hol_first_rules(this: usize) -> Vec<(usize, u8, u32)> {
    let _ = this;
    let mut v = vec![(0x3c, 2, 2), (0xc4, 1, 2), (0xc6, 1, 2), (0xc3, 1, 1), (0x42, 1, 1), (0xc5, 1, 1), (0xc7, 1, 0), (0xbe, 1, 1), (0xbf, 1, 0), (0xc0, 1, 0), (0xc1, 1, 0), (0xf1, 1, 0), (0xf0, 1, 0), (0xef, 1, 0), (0xee, 1, 0), (0x4a, 1, 3), (0x1c, 4, read_usize(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) as u32), (0x20, 4, 0xffff_ffff), (0x49, 1, 7)];
    v.push((0xc2, 1, 3)); // mwc10: the Dutch Eerste Divisie points for a win
    v
}

pub(crate) const HOL_FIRST_DIVISION: NationDivision = NationDivision {
    vtable: 0x96b86c,
    bench: None,
    discipline: discipline_rule::HOLLAND, // mwc10: the Dutch Eerste Divisie discipline rule
    stages: 6,
    set_up_rules: 0x5f6340,
    create_table: 0x5f6240,
    source_file: 0x9cee08,
    box_lines: [0x49, 0x50, 0x57, 0x60, 0x67],
};

/// Rule: the Eerste Divisie promotion play-off: the period winners (rows already marked 1) are completed to six with the
/// best-placed clubs not yet decided (each marked, announced and given its progress), joined by the Eredivisie's two
/// play-off clubs (status 2); the eight play in two home-and-away groups of four (stages 4 and 5), the first and the
/// last of the eight swapping groups.
///
/// `HolFirst::create_play_off_groups()`: the rows with `league_table_row::STATUS` 1 are counted; while fewer than 6,
/// each row in table order with status 0xff gets 1, the status announced (virtual `comp_vtable::ANNOUNCE_TEAM_STATUS`
/// (club, 1, `league::STAGE_INDEX`, 0, 0)) and its progress set (`belgian_progress_virtual`). The list (`exe::crt_malloc`
/// of 0x20; none: the hol_first.cpp (0x9cee08) box at line 0x2a9 and nothing else) with the first six clubs with status
/// 1, then the Eredivisie's (`KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION`) clubs with status 2 in table order
/// (League::get_table_row, no bound on the row) until there are eight; list[0] and list[7] swapped. For stage 4 and then
/// stage 5: the round table (virtual `comp_vtable::CREATE_SCHEDULE`(stage, &rounds, &label, 0)); `league::RELEGATED_COUNT`
/// = 0 (before the first group); a League_Stage (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100,
/// thiscall, ret 0x58: this league, 4 clubs, list[0..4] or list[4..8], 2 legs, the competition, the table and its
/// rounds, the win, draw and category bytes, the tie-breaks (4, 1, 2, 0), the places (this league's four counts from `league::PROMOTED_COUNT`), the year,
/// the stage, the label, importance 0x14, 1, 0, rule bits 0x22, −1, prize fund 0 and prize mode 2) into stage slot 4 or
/// 5; the first round table freed after its stage, then the list and the second round table. With both stages
/// `league::CURRENT_STAGE` = 5, otherwise the box of line 0x2e6.
/// Original: `HolFirst::create_play_off_groups` (0x5f6720, hol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_first_create_play_off_groups(this: usize) {
    let this = League(this);
    let l = this;
    let row = |k: i32| LeagueTableRow(l.table() + k as usize * league_table_row::SIZE);
    let mut qualified = (0..l.club_count() as i32).filter(|&k| row(k).status() == 1).count() as i32;
    let mut k = 0i32;
    while k < l.club_count() as i32 && qualified < 6 {
        let r = row(k);
        if r.status() == 0xff {
            r.set_status(1);
            qualified += 1;
            let announce: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::ANNOUNCE_TEAM_STATUS));
            announce(this.addr(), r.club() as usize, 1, l.stage_index() as u32, 0, 0);
            belgian_progress_virtual(l, r.club() as usize);
        }
        k += 1;
    }
    let list = exe::crt_malloc(0x20);
    if list == 0 {
        return show_error_at(0x9cee08, 0x2a9);
    }
    covered!("sbE_5 eerste divisie play-off groups");
    let (mut n, mut k) = (0usize, 0i32);
    while k < l.club_count() as i32 && n < 6 {
        if row(k).status() == 1 {
            write_usize(list + 4 * n, row(k).club() as usize);
            n += 1;
        }
        k += 1;
    }
    let premier = comp_by_global(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION);
    let mut k = 0i32;
    while n < 8 {
        if read_u8(exe::league_get_table_row(premier, k) + league_table_row::STATUS) == 2 { // sbE_5: the Eredivisie's play-off clubs
            write_usize(list + 4 * n, read_usize(exe::league_get_table_row(premier, k)));
            n += 1;
        }
        k += 1;
    }
    let (first, last) = (read_usize(list), read_usize(list + 0x1c));
    write_usize(list, last);
    write_usize(list + 0x1c, first);
    let tiebreaks: [u8; 4] = [4, 1, 2, 0];
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let mut tables = [0usize; 2];
    for (g, stage) in [4u32, 5].into_iter().enumerate() {
        let (mut rounds, mut label) = (0i16, 0i16);
        tables[g] = schedule(this.addr(), stage, &mut rounds, &mut label, 0);
        if g == 0 {
            this.set_relegated_count(0);
        }
        let p = exe::crt_operator_new(0xee);
        let s = if p != 0 {
            let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
            ctor(p, this.addr(), 4, list + 0x10 * g, 2, l.competition().addr(), tables[g], rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32,
                l.match_category() as u32, tiebreaks.as_ptr() as usize, this.addr() + league::PROMOTED_COUNT, l.year() as u16 as u32, stage, label as u16 as u32, 0x14, 1, 0, 0x22, -1, 0, 2) // the places: the four counts from PROMOTED_COUNT
        } else {
            0
        };
        write_usize(l.stages() + 4 * stage as usize, s);
        if g == 0 {
            exe::crt_free(tables[0]);
        }
    }
    exe::crt_free(list);
    exe::crt_free(tables[1]);
    if read_usize(l.stages() + 0x10) != 0 && read_usize(l.stages() + 0x14) != 0 {
        l.set_current_stage(5);
    } else {
        show_error_at(0x9cee08, 0x2e6);
    }
}

/// Comparer for `hol_first_create_play_off_groups`: only the original (it marks, announces and builds the stages);
/// afterwards stage slots 4 and 5 must hold stages of 4 clubs and 5 be the current stage.
pub(crate) unsafe extern "thiscall" fn compare_hol_first_create_play_off_groups(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_HOL_FIRST_CREATE_PLAY_OFF_GROUPS)(this);
    let l = League(this);
    let (a, b) = (read_usize(l.stages() + 0x10), read_usize(l.stages() + 0x14));
    let ok = a != 0 && b != 0 && League(a).club_count() == 4 && League(b).club_count() == 4 && l.current_stage() as i32 == 5;
    SCOREBOARD.record(ok, || format!("hol_first_create_play_off_groups({:#x}): stages {:#x} {:#x}, current {}", this, a, b, l.current_stage() as i32));
}

/// Rule: the Eerste Divisie's staff records: in the season the title, promotion, the play-off place and relegation; a
/// period winner gets the play-off place; in the play-off groups the Eerste Divisie club that wins its group goes up
/// (promotion record) and the Eredivisie club that does not win its group goes down (relegation record), the table
/// statuses telling who stays where.
///
/// `dutch_record_plan` carried out: the records into `G_STAFF_RECORDS` (Staff_Records::add_league_champions_record,
/// add_promotion_record with the weight, add_qualified_for_round_record with 0xa0, 0, 0x28, add_relegation_record), all
/// with this league's competition; then the row's status. Returns the plan's result. The last three arguments are not
/// read.
/// Original: `HolFirst::update_staff_records_for_status` (0x5f6ee0, hol_first.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn hol_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    let l = League(this);
    let plan = dutch_record_plan(l, Club(club), status as u8, stage as u8);
    let (records, comp) = (read_usize(G_STAFF_RECORDS), l.competition().addr());
    match plan.record {
        Some(PlayOffRecord::Champions) => exe::staff_records_add_league_champions_record(records, club, comp),
        Some(PlayOffRecord::Promotion(weight)) => exe::staff_records_add_promotion_record(records, club, comp, weight),
        Some(PlayOffRecord::Qualified) => exe::staff_records_add_qualified_for_round_record(records, club, comp, 0xa0, 0, 0x28),
        // (out of the league's own end, he goes down from the Eredivisie: the original names this league, 0x5f70ca)
        Some(PlayOffRecord::Relegation) => exe::staff_records_add_relegation_record(records, club,
            if stage as u8 == 0xff { comp } else { club_comp_record(read_u32(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) as usize) }),
        None => {}
    }
    if let Some((row, s)) = plan.row {
        covered!("sbE_5 eerste divisie play-off status");
        write_u8(row + league_table_row::STATUS, s); // sbE_5: the play-off group's verdict
    }
    plan.result
}

/// Comparer for `hol_first_update_staff_records_for_status`: only the original runs (it adds records); its result and
/// the status of the planned row against the plan.
pub(crate) unsafe extern "thiscall" fn compare_hol_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> u32>(IDX_HOL_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS);
    let plan = dutch_record_plan(League(this), Club(club), status as u8, stage as u8);
    let r = o(this, club, status, stage, a4, a5, a6);
    let row_ok = plan.row.map_or(true, |(row, s)| read_u8(row + league_table_row::STATUS) == s);
    SCOREBOARD.record(r == plan.result && row_ok, || format!("hol_first_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {}) original={:#x} rust={:#x} row {:?}", this, club, status as u8, stage as u8, r, plan.result, plan.row));
    r
}

/// Rule: the fate news text of an Eerste Divisie club in the play-off groups (stages 4 and 5): the group winner (outcome
/// 0) of the Eerste Divisie "win promotion" (with a news item, "have won promotion through the {competition} playoffs"),
/// of the Eredivisie "avoid relegation" (with a news item, "have won their {competition} playoff group"); a club that
/// does not win (outcome 0xfe) "relegated" (with a news item, "have failed to win their {competition} playoff group");
/// any other outcome, nothing. The other stages get the common text.
///
/// Outside stages 4 and 5: Comp::build_fate_news_text (`exe::comp_build_fate_news_text`, a7 = 0, the rest as they came).
/// Otherwise the Eerste Divisie is told apart by a7 (the club's division id) against
/// `KEY_CLUB_COMP_DUTCH_TOTO_DIVISION`, the news item by a9; the texts 0x9cef28, 0x9cef4c, 0x9ceeb8, 0x9ceedc, 0x9cee44
/// and 0x9cee64 into the shared buffer (`dutch_play_off_text`), then the buffer set in `text` (`exe::text_set_string`)
/// with the club's link (0x7d5) and the competition's link (0x7d0, this league's `league::COMPETITION`), both always.
/// Original: `HolFirst::build_fate_news_text` (0x5f7110, hol_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn hol_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    if stage as u8 != 4 && stage as u8 != 5 {
        return exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, 0, a8, news, text);
    }
    let club = club_at(club_id as isize);
    let comp = League(this).competition().addr();
    let first = a7 == read_u32(KEY_CLUB_COMP_DUTCH_TOTO_DIVISION);
    let with_comp = news != 0;
    let format = match (outcome as u8, first, with_comp) {
        (0, true, true) => 0x9cef4c,   // "... have won promotion through the ... playoffs"
        (0, true, false) => 0x9cef28,  // "... win promotion"
        (0, false, true) => 0x9ceedc,  // "... have won their ... playoff group"
        (0, false, false) => 0x9ceeb8, // "... avoid relegation"
        (0xfe, _, true) => 0x9cee64,   // "... have failed to win their ... playoff group"
        (0xfe, _, false) => 0x9cee44,  // "... relegated"
        _ => return,
    };
    covered!("sbE_5 eerste divisie play-off text");
    dutch_play_off_text(club, comp, format, with_comp);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
    exe::text_add_link(text, (comp + competition::SHORT_NAME) as *const u8, 0x7d0, comp);
}

/// Comparer for `hol_first_build_fate_news_text`: in the play-off groups, side by side with `compare_text_writer` (the
/// original into the caller's Text, the copy into a local one); in the other stages only the original (the common text
/// writes the news object).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_hol_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_HOL_FIRST_BUILD_FATE_NEWS_TEXT);
    let play_off = (stage as u8 == 4 || stage as u8 == 5) && (outcome as u8 == 0 || outcome as u8 == 0xfe);
    if play_off && text != 0 {
        return compare_text_writer(text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
            |t| hol_first_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
            || format!("hol_first_build_fate_news_text(club {}, outcome {}, stage {}, news {})", club_id, outcome as u8, stage as u8, news != 0));
    }
    o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)
}

/// The plan of `hol_first_update_staff_records_for_status`. Season (stage 0xff), by status: 5 the title, 0 promotion
/// (weight 0x64), 1 the play-off place (the qualified record with 0xa0, 0, 0x28), 3 relegation; the result 0. The
/// periods (stage below 4, signed): status 1 the play-off place; the result −1. The play-off groups (stages 4 and 5): an
/// Eerste Divisie club (its division the id of `KEY_CLUB_COMP_DUTCH_TOTO_DIVISION`, read without a null check) found in
/// this table: status 0 promotion (weight 0x32) with the row's status 0 and the result the Eerste Divisie's id, status
/// 0xfe the row's status 0xfe and −1; otherwise (not found, another status or another club) the Eredivisie
/// (`KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION`) table: status 0 the row's status 0xfe (stays up), status 0xfe relegation
/// with the row's status 3, both with the result the Eredivisie's id; not found: 0. Other stages: 0.
pub(crate) unsafe fn dutch_record_plan(this: League, club: Club, status: u8, stage: u8) -> DutchRecordPlan {
    let none = DutchRecordPlan { record: None, row: None, result: 0 };
    if stage == 0xff {
        let record = match status {
            5 => PlayOffRecord::Champions,
            0 => PlayOffRecord::Promotion(0x64),
            1 => PlayOffRecord::Qualified,
            3 => PlayOffRecord::Relegation,
            _ => return none,
        };
        return DutchRecordPlan { record: Some(record), ..none };
    }
    if (stage as i8) < 4 {
        return DutchRecordPlan { record: (status == 1).then_some(PlayOffRecord::Qualified), row: None, result: 0xffff_ffff };
    }
    if stage != 4 && stage != 5 {
        return none;
    }
    if read_u32(club.division().addr()) == read_u32(KEY_CLUB_COMP_DUTCH_TOTO_DIVISION) {
        if let Some(row) = table_row_of_club(this.table(), this.club_count(), club.addr()).filter(|_| status == 0 || status == 0xfe) {
            return if status == 0 {
                DutchRecordPlan { record: Some(PlayOffRecord::Promotion(0x32)), row: Some((row, 0)), result: read_u32(KEY_CLUB_COMP_DUTCH_TOTO_DIVISION) }
            } else {
                DutchRecordPlan { record: None, row: Some((row, 0xfe)), result: 0xffff_ffff }
            };
        }
    }
    let premier = League(comp_by_global(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION));
    match table_row_of_club(premier.table(), premier.club_count(), club.addr()) {
        Some(row) if status == 0 => DutchRecordPlan { record: None, row: Some((row, 0xfe)), result: read_u32(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) },
        Some(row) if status == 0xfe => DutchRecordPlan { record: Some(PlayOffRecord::Relegation), row: Some((row, 3)), result: read_u32(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION) },
        _ => none,
    }
}

/// The text of an Eerste Divisie play-off group result into the shared buffer (`PRAISE_TEXT_BUFFER`): with the
/// competition (`format` takes the club's short gender byte twice, the competition's twice, the club's short name and the
/// competition's short name) or without it (the club's gender twice and its name).
pub(crate) unsafe fn dutch_play_off_text(club: Club, comp: usize, format: usize, with_comp: bool) {
    let g = club.short_gender_name() as i8 as i32;
    if with_comp {
        let cg = read_i8(comp + competition::SHORT_GENDER_NAME) as i32;
        story_lang!(PRAISE_TEXT_BUFFER, format, g, g, cg, cg, club.addr() + club::SHORT_NAME, comp + competition::SHORT_NAME);
    } else {
        story_lang!(PRAISE_TEXT_BUFFER, format, g, g, club.addr() + club::SHORT_NAME);
    }
}

/// What the Eerste Divisie's staff records routine does (no side effects): the record, the row whose status it writes
/// with the status, and the result.
pub(crate) struct DutchRecordPlan {
    pub(crate) record: Option<PlayOffRecord>,
    pub(crate) row: Option<(usize, u8)>,
    pub(crate) result: u32,
}

/// Reads the Dutch First Division's four period winner flags (+0xee to +0xf1) from the saved game, one byte each
/// (`exe::crt_fread`, unchecked); returns 1.
/// Original: `HolFirst::load_extra_data` (0x5f7550, hol_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn hol_first_load_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx10_13 dutch period winners loaded");
    for k in 0..4 {
        exe::crt_fread(this + hol_first::PERIOD_WON + k, 1, 1, file); // the period winner flag of period k
    }
    1
}

pub(crate) unsafe extern "thiscall" fn compare_hol_first_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_HOL_FIRST_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("hol_first_load_extra_data", this, file, &[(0xee, 4)], || o(this, file), || hol_first_load_extra_data(this, file))
}

/// Writes the Dutch First Division's four period winner flags (+0xee to +0xf1) to the saved game, one byte each
/// (`exe::crt_fwrite`, unchecked), in the order the load reads them; returns what the last fwrite returns.
/// Original: `HolFirst::save_extra_data` (0x5f75b0, hol_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn hol_first_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx10_14 dutch period winners saved");
    let mut r = 0;
    for k in 0..4 {
        r = exe::crt_fwrite(this + hol_first::PERIOD_WON + k, 1, 1, file) as u32; // the period winner flag of period k
    }
    r
}

/// Comparer for `hol_first_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_hol_first_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_HOL_FIRST_SAVE_EXTRA_DATA)(this, file)
}

/// Destroys the Dutch First Division (`drop_stats_league` with the vtable 0x96b86c).
/// Original: `HolFirst::~HolFirst` (0x5f56d0, hol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_hol_first(this: usize) {
    drop_stats_league(this, 0x96b86c);
}

/// The scalar deleting destructor of the Dutch First Division (`delete_through`).
/// Original: `HolFirst::scalar_deleting_destructor` (0x5f56b0, hol_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_hol_first(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x5f56d0)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_hol_first(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_HOL_FIRST)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_hol_first(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_HOL_FIRST)(this, flags)
}

/// Rule: the Eerste Divisie schedule: the season (the main stage) in 34 rounds from 14 August to 14 May of the next
/// year, mostly on weekday 5 with one TV slot (0/2, one match), five midweek rounds and the last two on weekday 6; each
/// of the two play-off groups (stages 4 and 5) in 6 rounds from 17 May to 3 June of the next year.
///
/// `HolFirst::create_schedule(stage, &rounds, &extra, &is_league)`: at −1 is_league (if asked) = 1, rounds = 34 and
/// extra = 0, the table of 34 × 0x41 bytes (`exe::crt_malloc`; none: the hol_first.cpp (0x9cee08) box at line 0xad and
/// 0); at 4 and 5 is_league = 1, rounds = 6 and extra = 0x418 (stage 4) or 0x419 (stage 5), the table of 6 rounds (the
/// box at line 0x171); the dates and slots by `fra_third_write_league_rounds`. Any other stage: 0, nothing written.
/// Defect of the original: round 13 is dated 30 November (month 10 for 9), before 6 November.
/// Original: `HolFirst::create_schedule` (0x5f5790, hol_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn hol_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let l = League(this);
    let (n, code, row, table): (i16, i16, u32, &[FraThirdLeagueRound]) = match stage as u8 {
        0xff => (0x22, 0, 0xad, &HOL_FIRST_ROUNDS),
        4 | 5 => (6, 0x418 + (stage as u8 != 4) as i16, 0x171, &HOL_FIRST_PLAY_OFF_ROUNDS), // sbE_4: the play-off group labels
        _ => return 0,
    };
    if !league.is_null() {
        *league = 1;
    }
    *rounds = n;
    *extra = code;
    let t = exe::crt_malloc(n as u32 * 0x41);
    if t == 0 {
        show_error_at(0x9cee08, row);
        return 0;
    }
    covered!("sbE_4 eerste divisie schedule");
    fra_third_write_league_rounds(t, (l.year() as u16) as u32, 0, table);
    t
}

/// Comparer for `hol_first_create_schedule`: side by side (`compare_staged_schedule`, league rounds).
pub(crate) unsafe extern "thiscall" fn compare_hol_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_HOL_FIRST_CREATE_SCHEDULE);
    compare_staged_schedule("hol_first_create_schedule", stage, rounds, extra, league, ScheduleTable::LeagueRounds,
        || o(this, stage, rounds, extra, league), |r, e, lg| hol_first_create_schedule(this, stage, r, e, lg))
}

/// Rule: each of the Eerste Divisie's four periods is a stage of its own with all 18 clubs (8 rounds, 10 in the third);
/// creating it makes it the current stage, and the earlier period winners are marked as out of it (0xfe).
///
/// `HolFirst::create_period_stage(period)`: the list (`exe::crt_malloc` of 4 × `league::CLUB_COUNT`; none: the
/// hol_first.cpp box at line 0x300 and nothing else) with the table's clubs in row order; a League_Stage
/// (`exe::crt_operator_new`(0xee); League_Stage::League_Stage 0x68b100, thiscall, ret 0x58: this league, the club count,
/// the list, 1 leg, the competition, no round table and 0 rounds, the win, draw and category bytes, the tie-breaks, the
/// places (0, 1, 0, 0), the year, the period, the label 0x439 + period (0x43c from the fourth on), importance 0, 1, 0,
/// rule bits 0x22, 10 for the third period and 8 for the others in the −1 slot, prize fund 0 and prize mode 2) into
/// stage slot `period` (0 without memory, unchecked); then, for each league row with status 1 (16-bit index, the count
/// read again), the first row of the new stage (League::get_table_row, up to the league's club count) with the same
/// club gets the status 0xfe; `league::CURRENT_STAGE` = the period; the list freed.
/// Original: `HolFirst::create_period_stage` (0x5f6ad0, hol_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn hol_first_create_period_stage(this: usize, period: u32) {
    let this = League(this);
    let l = this;
    let list = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(4));
    if list == 0 {
        return show_error_at(0x9cee08, 0x300);
    }
    let mut k: i16 = 0;
    while k < l.club_count() {
        write_usize(list + 4 * k as usize, LeagueTableRow(l.table() + k as usize * league_table_row::SIZE).club() as usize);
        k += 1;
    }
    let (label, slot): (u32, i32) = match period as u8 {
        0 => (0x439, 8),
        1 => (0x43a, 8),
        2 => (0x43b, 10),
        _ => (0x43c, 8),
    };
    covered!("sbE_4 eerste divisie period stage");
    let places: [u8; 4] = [0, 1, 0, 0];
    let p = exe::crt_operator_new(0xee);
    let s = if p != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(p, this.addr(), l.club_count() as u16 as u32, list, 1, l.competition().addr(), 0, 0, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this.addr() + league::TIEBREAKS, places.as_ptr() as usize, l.year() as u16 as u32, period, label, 0, 1, 0, 0x22, slot, 0, 2)
    } else {
        0
    };
    let g = period as u8 as i8 as i32;
    write_usize(l.stages() + 4 * g as usize, s);
    let mut k: i16 = 0;
    while k < l.club_count() {
        let row = LeagueTableRow(l.table() + k as usize * league_table_row::SIZE);
        if row.status() == 1 {
            let mut j: i16 = 0;
            while j < l.club_count() {
                if read_usize(exe::league_get_table_row(s, j as i32)) == row.club() as usize {
                    write_u8(exe::league_get_table_row(s, j as i32) + league_table_row::STATUS, 0xfe); // sbE_4: an earlier winner is out
                    break;
                }
                j += 1;
            }
        }
        k += 1;
    }
    l.set_current_stage(g as usize);
    exe::crt_free(list);
}

/// Comparer for `hol_first_create_period_stage`: only the original (it builds the stage); afterwards the period's slot
/// must hold a stage and be the current stage.
pub(crate) unsafe extern "thiscall" fn compare_hol_first_create_period_stage(this: usize, period: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_HOL_FIRST_CREATE_PERIOD_STAGE)(this, period);
    let (l, g) = (League(this), period as u8 as i8 as i32);
    let s = read_usize(l.stages() + 4 * g as usize);
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == g, || format!("hol_first_create_period_stage({:#x}, {}): stage {:#x}, current {}", this, g, s, l.current_stage() as i32));
}

/// Rule: after the usual table update, the winner of the next period still undecided, once that period's stage is
/// reached and its table has a row marked champion (1), qualifies for the play-off: its first row in the Eerste Divisie
/// table not decided otherwise (status other than 0 and 5) gets 1, with the news and its progress; it is marked out
/// (0xfe) of the later period stages already built; then that period counts as won.
///
/// `HolFirst::update_positions_and_status()`: League::update_positions_and_status (0x684cd0, through its detour); the
/// first period p (1 to 4) whose flag (`HOL_FIRST_PERIOD_WON` + p − 1) is 0 (none: nothing else); with
/// `league::CURRENT_STAGE` at or past p − 1, the first row with status 1 in the table of stage p − 1 (up to the league's
/// club count), and its club not null: the first league row of that club with a status other than 0 and 5 gets 1,
/// HolFirst::add_period_winner_news (0x5f7330, thiscall(club, p), ret 8) and `belgian_progress_virtual` (virtual
/// `comp_vtable::SET_CLUB_PROGRESS`(club, `league::STAGE_INDEX`, 2, 2, 7)); then in each stage from p to the current one
/// the first row (League::get_table_row, up to the league's club count) whose club has the winner's id gets 0xfe; last,
/// the first period flag still at 0 becomes 1.
/// Original: `HolFirst::update_positions_and_status` (0x5f6d20, hol_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn hol_first_update_positions_and_status(this: usize) {
    let l = League(this);
    let base: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_LEAGUE_UPDATE_POSITIONS_AND_STATUS); // League::update_positions_and_status
    base(this);
    let Some(p) = (0..4).find(|&k| read_u8(this + HOL_FIRST_PERIOD_WON + k) == 0).map(|k| k as i32 + 1) else {
        return;
    };
    if (l.current_stage() as i32) < p - 1 {
        return;
    }
    let n = l.club_count() as i32;
    let period_table = League(read_usize(l.stages() + 4 * (p - 1) as usize)).table();
    let Some(k) = (0..n.max(0) as usize).find(|&k| read_u8(period_table + k * league_table_row::SIZE + league_table_row::STATUS) == 1) else {
        return;
    };
    let winner = read_usize(period_table + k * league_table_row::SIZE);
    if winner == 0 {
        return;
    }
    if let Some(row) = (0..n.max(0) as usize).map(|j| LeagueTableRow(l.table() + j * league_table_row::SIZE))
        .find(|r| r.club() as usize == winner && r.status() != 0 && r.status() != 5) {
        covered!("sbE_4 eerste divisie period winner");
        row.set_status(1); // sbE_4: the period winner goes to the play-off
        let news: unsafe extern "thiscall" fn(usize, usize, u32) = core::mem::transmute(FN_HOLFIRST_ADD_PERIOD_WINNER_NEWS); // HolFirst::add_period_winner_news
        news(this, row.club() as usize, p as u8 as u32);
        belgian_progress_virtual(l, row.club() as usize);
    }
    let mut g = p;
    while g <= l.current_stage() as i32 {
        let stage = read_usize(l.stages() + 4 * g as usize);
        let mut j = 0i32;
        while j < l.club_count() as i32 {
            if read_i32(read_usize(exe::league_get_table_row(stage, j))) == read_i32(winner) {
                write_u8(exe::league_get_table_row(stage, j) + league_table_row::STATUS, 0xfe);
                break;
            }
            j += 1;
        }
        g += 1;
    }
    let first_open = (0..4).find(|&k| read_u8(this + HOL_FIRST_PERIOD_WON + k) == 0).unwrap_or(3);
    write_u8(this + HOL_FIRST_PERIOD_WON + first_open, 1);
}

/// Comparer for `hol_first_update_positions_and_status`: only the original (it updates the table and sends news).
pub(crate) unsafe extern "thiscall" fn compare_hol_first_update_positions_and_status(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_HOL_FIRST_UPDATE_POSITIONS_AND_STATUS)(this)
}

/// The Eerste Divisie's period winner flags: one byte per period (+0xee to +0xf1), 1 once that period's winner is
/// known (set_up_rules clears them; `hol_first_update_positions_and_status` sets them in turn).
pub(crate) const HOL_FIRST_PERIOD_WON: usize = 0xee;

/// The Eerste Divisie season: 34 rounds (date, TV slots).
pub(crate) const HOL_FIRST_ROUNDS: [FraThirdLeagueRound; 34] = [
    (14, 7, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 0: 14 Aug
    (21, 7, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 1: 21 Aug
    (28, 7, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 2: 28 Aug
    (11, 8, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 3: 11 Sep
    (15, 8, 0, 2, 2, &[(-1, -1, -1)]), // 4: 15 Sep
    (18, 8, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 5: 18 Sep
    (25, 8, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 6: 25 Sep
    (29, 8, 0, 2, 2, &[(-1, -1, -1)]), // 7: 29 Sep
    (2, 9, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 8: 2 Oct
    (13, 9, 0, 2, 2, &[(-1, -1, -1)]), // 9: 13 Oct
    (16, 9, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 10: 16 Oct
    (23, 9, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 11: 23 Oct
    (30, 10, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 12: 30 Nov (the original's month 10 for 9)
    (6, 10, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 13: 6 Nov
    (20, 10, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 14: 20 Nov
    (27, 10, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 15: 27 Nov
    (4, 11, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 16: 4 Dec
    (11, 11, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 17: 11 Dec
    (18, 11, 0, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 18: 18 Dec
    (5, 1, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 19: 5 Feb (+1 year)
    (12, 1, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 20: 12 Feb (+1 year)
    (19, 1, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 21: 19 Feb (+1 year)
    (26, 1, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 22: 26 Feb (+1 year)
    (4, 2, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 23: 4 Mar (+1 year)
    (11, 2, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 24: 11 Mar (+1 year)
    (18, 2, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 25: 18 Mar (+1 year)
    (25, 2, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 26: 25 Mar (+1 year)
    (1, 3, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 27: 1 Apr (+1 year)
    (8, 3, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 28: 8 Apr (+1 year)
    (15, 3, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 29: 15 Apr (+1 year)
    (22, 3, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 30: 22 Apr (+1 year)
    (29, 3, 1, 5, 2, &[(0, 2, 1), (-1, -1, -1)]), // 31: 29 Apr (+1 year)
    (7, 4, 1, 6, 2, &[(-1, -1, -1)]), // 32: 7 May (+1 year)
    (14, 4, 1, 6, 2, &[(-1, -1, -1)]), // 33: 14 May (+1 year)
];

/// Each Eerste Divisie play-off group (stages 4 and 5): 6 rounds (date, TV slots).
pub(crate) const HOL_FIRST_PLAY_OFF_ROUNDS: [FraThirdLeagueRound; 6] = [
    (17, 4, 1, 2, 2, &[(-1, -1, -1)]), // 0: 17 May (+1 year)
    (20, 4, 1, 5, 2, &[(-1, -1, -1)]), // 1: 20 May (+1 year)
    (24, 4, 1, 2, 2, &[(-1, -1, -1)]), // 2: 24 May (+1 year)
    (27, 4, 1, 5, 2, &[(-1, -1, -1)]), // 3: 27 May (+1 year)
    (31, 4, 1, 2, 2, &[(-1, -1, -1)]), // 4: 31 May (+1 year)
    (3, 5, 1, 5, 2, &[(-1, -1, -1)]), // 5: 3 Jun (+1 year)
];

/// Stores a club's three progress codes, by the stage.
///
/// The club's table status (`league_table_row::STATUS` of its row in `league::TABLE`, −1 without a row) is looked up
/// first. In the league (stage −1): a period winner (status 1) is skipped; the best code 2 to 7 becomes 2 and, when the
/// worst code is 2 to 7, it becomes 7. In the play-off groups (stages 4 and 5): a club of the Premier Division
/// (`KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION`) has its three codes stored in the Premier Division's statistics
/// (`hol_premier_play_off_code`); a First Division club has each code raised by 1. Other stages store the codes as
/// they come. The entries come from `exe::comp_stats_find_club_entry` (unchecked); the bytes are
/// `comp_stats_club::CURRENT_POSITION`, `BEST_POSITION` and `WORST_POSITION`.
/// Original: `HolFirst::set_club_progress` (0x5f73d0, hol_first.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn hol_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let l = League(this);
    let mut entry = exe::comp_stats_find_club_entry(l.comp_stats(), club);
    let mut status = 0xffu8;
    for k in 0..l.club_count() {
        let row = l.table() + k as usize * league_table_row::SIZE;
        if read_usize(row + league_table_row::CLUB) == club {
            status = read_u8(row + league_table_row::STATUS);
            break;
        }
    }
    let (mut current, mut best, mut worst) = (current as u8, best as u8, worst as u8);
    match stage as u8 {
        0xff => {
            if status == 1 {
                covered!("cx10_15 dutch period winner skipped");
                return;
            }
            if (2..=7).contains(&best) {
                best = 2;
            }
            if (2..=7).contains(&worst) {
                worst = 7;
            }
        }
        4 | 5 => match hol_premier_entry(club) {
            Some(premier) => {
                covered!("cx10_15 dutch premier club in the play-off");
                entry = premier;
                current = hol_premier_play_off_code(current);
                best = hol_premier_play_off_code(best);
                worst = hol_premier_play_off_code(worst);
            }
            None => {
                current = current.wrapping_add(1);
                best = best.wrapping_add(1);
                worst = worst.wrapping_add(1);
            }
        },
        _ => {}
    }
    // fix (DEFEITOS_DO_ORIGINAL 0x5f74ac, community woerd86 protection): the Comp_Stats row search returns 0 and the
    // original writes through it; as the patch does, it returns
    if entry == 0 {
        fixed!("0x5f74ac", "club {:#x} without a Comp_Stats row in the Dutch progress", club);
        return;
    }
    let e = CompStatsClub(entry);
    e.set_current_position(current);
    e.set_best_position(best);
    e.set_worst_position(worst);
}

/// Sends the news 0x12 that a club won a period of the First Division (slots: 0 the club id, 1 `period` as a signed
/// byte, 2 the competition id) to the managers of the division (`exe::news_send_to_division_managers` with
/// `league::COMPETITION`).
///
/// SEH frame only for the local news item, no destructor on the normal path. `exe::new_newsitem` (lea ecx, local;
/// push 0; push 0x12 -> thiscall, ret 8), `exe::newsitem_set_slot` (thiscall, ret 8), the sender (ecx = `[G_NEWS]`;
/// push comp; push &local -> thiscall, ret 8).
/// Original: `HolFirst::add_period_winner_news` (0x5f7330, hol_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn hol_first_add_period_winner_news(this: usize, club: usize, period: u32) {
    covered!("cx10_15 dutch period winner news");
    let comp = League(this).competition();
    let mut n = [0u8; 0xe0];
    let p = n.as_mut_ptr() as usize;
    exe::new_newsitem(p, 0x12, 0);
    exe::newsitem_set_slot(p, 0, read_u32(club));
    exe::newsitem_set_slot(p, 1, period as u8 as i8 as i32 as u32);
    exe::newsitem_set_slot(p, 2, read_u32(comp.addr()));
    exe::news_send_to_division_managers(read_usize(G_NEWS), p, comp);
}

/// Comparer of the progress codes: side by side over the three progress bytes of the club's entry in this league's
/// statistics and, for a Premier Division club, in the Premier Division's (the play-off stages write there).
pub(crate) unsafe extern "thiscall" fn compare_hol_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_HOL_FIRST_SET_CLUB_PROGRESS);
    let stats = League(this).comp_stats();
    let entry = if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
    if entry == 0 {
        return o(this, club, stage, current, best, worst);
    }
    let mut regions = vec![(entry + comp_stats_club::CURRENT_POSITION, 3)];
    if let Some(premier) = hol_premier_entry(club).filter(|&e| e != 0) {
        regions.push((premier + comp_stats_club::CURRENT_POSITION, 3));
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, club, stage, current, best, worst),
        || hol_first_set_club_progress(this, club, stage, current, best, worst));
    SCOREBOARD.record(same, || format!("hol_first_set_club_progress({:#x}, stage {}): original {:x?} copy {:x?}", club, stage as u8 as i8, mo, mr));
}

/// Comparer of the period winner news: it sends news (it cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_hol_first_add_period_winner_news(this: usize, club: usize, period: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_HOL_FIRST_ADD_PERIOD_WINNER_NEWS)(this, club, period)
}

/// The Dutch Premier Division's (Eredivisie) statistics entry of a club, when the club's division is it; else none.
pub(crate) unsafe fn hol_premier_entry(club: usize) -> Option<usize> {
    let club = Club(club);
    let id = read_i32(KEY_CLUB_COMP_DUTCH_KPN_TELECOMPETITION);
    if read_i32(club.division().addr()) != id {
        return None;
    }
    let premier = read_usize(read_usize(G_COMP_OBJECT_TABLE) + 4 * id as usize);
    Some(exe::comp_stats_find_club_entry(League(premier).comp_stats(), club))
}

/// A play-off code of a Premier Division club: 1 becomes 15 and 2 to 4 become 18; 0 and above 4 stay.
pub(crate) fn hol_premier_play_off_code(c: u8) -> u8 {
    match c {
        1 => 0xf,
        2..=4 => 0x12,
        _ => c,
    }
}
