use super::*;

/// rule: the Olympic football groups follow the Asian Cup rules (single round robin, 3/1 points, tiebreak 1, 2, 3, two
/// qualifiers per group, category 10, 7 substitutes and 3 changes); the draw date is 20 of month 2 of the Olympic year
/// on weekday 5, `.next_draw_year_offset()` 0.
///
/// The same body as `asia_nations_set_up_rules`, with Date::Date(0x14, 2, year, 5). Returns 1.
/// Original: `Olympics::set_up_rules` (0x7a0230, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_set_up_rules(this: usize) -> u32 {
    covered!("cqz_1 olympics rules");
    let win = 3; // cqz1: the win in the Olympic groups
    goldcup_write_rule_fields(this, &AFRICAN_NATIONS_RULE_FIELDS, win);
    let day = 0x14; // cqz1: the day of the Olympic draw date
    let word = competition_date_word(League(this), day, 2, 0, 5);
    finish_rules_setup(League(this), word, 0)
}

/// Comparer for `olympics_set_up_rules` (original only, then the plan).
pub(crate) unsafe extern "thiscall" fn compare_olympics_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_OLYMPICS_SET_UP_RULES);
    check_set_up_rules("olympics_set_up_rules", this, &AFRICAN_NATIONS_RULE_FIELDS, (0x14, 2, 0, 5), 0, || o(this))
}

/// The Olympic football at career creation: the edition is the game's year moved to the next Olympic year (the
/// four-year cycle from 1996: in a 2001 game, 2004); vtable 0x96e1d0, 4 stages, the rules Olympics::set_up_rules
/// (0x7a0230) and the error boxes of lines 0x56 and 0x5d of olympics.cpp (`build_nations_tournament`, the same body as
/// the Asian Cup's).
/// Original: `Olympics::Olympics` (0x79f530, olympics.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_olympics(this: usize, year: u32, record: usize) -> usize {
    covered!("cqz_3 olympics");
    let edition = four_year_edition(year as i16, 0x7cc); // cqz3: the Olympic year
    build_nations_tournament(League(this), edition, record, 0x96e1d0, 4, 0x7a0230, 0xa6a360, (0x56, 0x5d))
}

/// Comparer for `construct_olympics` (original only, then the plan).
pub(crate) unsafe extern "thiscall" fn compare_construct_olympics(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_OLYMPICS);
    compare_nations_tournament_ctor("construct_olympics", League(this), record, 0x96e1d0, four_year_edition(year as i16, 0x7cc), || o(this, year, record))
}

/// rule: on the draw day of the Olympic football (20 March of the Olympic year: day 0x14 of month 2, months from 0) the finalists are drawn into four
/// groups, group A gets its table and fixtures and groups B to D their stages; before the draw day nothing runs, not
/// even the league day (`nations_tournament_day`)
/// Original: `Olympics::update_for_date` (0x7a11c0, olympics.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn olympics_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    covered!("cqz_5 olympics day");
    nations_tournament_day(League(this), today, full, &OLYMPICS_DAY)
}

/// Comparer for `olympics_update_for_date` (original only, then the plan on the draw day).
pub(crate) unsafe extern "thiscall" fn compare_olympics_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_OLYMPICS_UPDATE_FOR_DATE);
    compare_nations_tournament_day("olympics_update_for_date", League(this), today, full, &OLYMPICS_DAY, || o(this, today, full))
}

/// rule: the Olympic football has four groups (stages −1 to 2, ids 0x3e8 to 0x3eb) of three rounds on 13, 16 and 19
/// September; the knockout (stage 3) in single matches: quarter-finals on 23/9, semi-finals on 26/9, third place on
/// 29/9 and final on 30/9; stages from 4 on have no table.
///
/// Built from the original with the round-table machine of the Copa América (`GoldcupScheduleOp`, `build_phase_table`):
/// each operation is a call of the original (league_round_set_date 0x68a160, league_round_set_match_slot 0x68a1c0,
/// cup_set_round_draw_date 0x521e60, cup_set_round_match_date 0x521eb0, cup_set_round_match_day 0x521f10: pushes; add esp
/// -> cdecl) or a byte/word/dword written into the table, in the original's order (months from 0 = January); the outputs
/// (`rounds`, `extra` always written, `league` only when not null), the size of the table and the error-box line when
/// out of memory are per stage (signed byte), every stage −128..127 checked against the original by emulation.
/// Original: `Olympics::create_schedule` (0x79f7d0, olympics.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn olympics_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    build_phase_table(League(this), olympics_phase(stage), rounds, extra, league, 0xa6a360)
}

/// Comparer for `olympics_create_schedule`: side by side (`compare_phase_table`: the outputs and the bytes written to the two tables).
pub(crate) unsafe extern "thiscall" fn compare_olympics_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_OLYMPICS_CREATE_SCHEDULE);
    compare_phase_table("olympics_create_schedule", stage, olympics_phase(stage), rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| olympics_create_schedule(this, stage, r, e, l))
}

/// The round table of stage `stage` (signed byte) of cqz_6 olympics round table, or none.
pub(crate) fn olympics_phase(stage: u32) -> Option<GoldcupStagePlan> {
    let f = stage as u8 as i8;
    match f {
        -128..=-2 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: (f as i16).wrapping_add(0x3e9), extra_check: false, size: 0xc3, row: 0x9c,
            ops: &OLYMPICS_OPS_1, ops2: &[], name: "cqz_6 olympics round table" }),
        -1 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: 0x3e8, extra_check: false, size: 0xc3, row: 0x9c,
            ops: &OLYMPICS_OPS_2, ops2: &[], name: "cqz_6 olympics round table" }),
        0 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: 0x3e9, extra_check: false, size: 0xc3, row: 0x9c,
            ops: &OLYMPICS_OPS_3, ops2: &[], name: "cqz_6 olympics round table" }),
        1 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: 0x3ea, extra_check: false, size: 0xc3, row: 0x9c,
            ops: &OLYMPICS_OPS_4, ops2: &[], name: "cqz_6 olympics round table" }),
        2 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: 0x3eb, extra_check: false, size: 0xc3, row: 0x9c,
            ops: &OLYMPICS_OPS_5, ops2: &[], name: "cqz_6 olympics round table" }),
        3 => Some(GoldcupStagePlan { league: 0, rounds: 4, extra: 0, extra_check: false, size: 0x1a0, row: 0xde,
            ops: &OLYMPICS_OPS_6, ops2: &[], name: "cqz_6 olympics round table" }),
        4..=127 => None,
    }
}

/// The Olympic day: the date test even without `full`, and the draw only on a day without `full` (a quirk of the
/// original, as in the Confederations Cup); the draw of the finalists (Olympics::draw_finalists 0x7a09e0), group A's
/// table (Olympics::init_group_a_table 0x7a0140) and the stages of groups B to D (Olympics::create_group_stage 0x7a05d0
/// with 0, 1 and 2); the boxes of lines 0x41b, 0x421 and 0x428 of olympics.cpp; the count +0xf2 zeroed as a dword.
pub(crate) const OLYMPICS_DAY: NationsDayPlan = NationsDayPlan { light_day_first: false, draw_needs_light_day: true, draw: 0x7a09e0, group_table: 0x7a0140,
    file: 0xa6a360, rows: [0x41b, 0x421, 0x428], group_stage: 0x7a05d0, group_stages: Some(3), count_as_dword: true };

/// cqz_6 olympics round table, the operations of round table 1 (from the original, in order).
pub(crate) const OLYMPICS_OPS_1: [GoldcupScheduleOp; 6] = [
    Cqp12D(0, 0xd, 8, 0, 2, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0x10, 8, 0, 5, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 8, 0, 1, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
];

/// cqz_6 olympics round table, the operations of round table 2 (from the original, in order).
pub(crate) const OLYMPICS_OPS_2: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 0xd, 8, 0, 2, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0x10, 8, 0, 5, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 8, 0, 1, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
    Cqp12L(0, 0, 2, 1, 3, 4), Cqp12L(0, 1, 2, 1, 3, 0x80), Cqp12L(1, 0, 5, 1, 3, 4), Cqp12L(1, 1, 5, 1, 3, 0x80),
    Cqp12L(2, 0, 1, 1, 3, 4), Cqp12L(2, 1, 1, 1, 3, 0x80),
];

/// cqz_6 olympics round table, the operations of round table 3 (from the original, in order).
pub(crate) const OLYMPICS_OPS_3: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 0xd, 8, 0, 2, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0x10, 8, 0, 5, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 8, 0, 1, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
    Cqp12L(0, 0, 2, 1, 3, 0x40), Cqp12L(0, 1, 2, 1, 3, 0x100), Cqp12L(1, 0, 5, 1, 3, 0x40),
    Cqp12L(1, 1, 5, 1, 3, 0x100), Cqp12L(2, 0, 1, 1, 3, 0x40), Cqp12L(2, 1, 1, 1, 3, 0x100),
];

/// cqz_6 olympics round table, the operations of round table 4 (from the original, in order).
pub(crate) const OLYMPICS_OPS_4: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 0xd, 8, 0, 2, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0x10, 8, 0, 5, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 8, 0, 1, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
    Cqp12L(0, 0, 3, 1, 3, 0x40), Cqp12L(0, 1, 3, 1, 3, 0x100), Cqp12L(1, 0, 6, 1, 3, 0x40),
    Cqp12L(1, 1, 6, 1, 3, 0x100), Cqp12L(2, 0, 2, 1, 3, 0x40), Cqp12L(2, 1, 2, 1, 3, 0x100),
];

/// cqz_6 olympics round table, the operations of round table 5 (from the original, in order).
pub(crate) const OLYMPICS_OPS_5: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 0xd, 8, 0, 2, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0x10, 8, 0, 5, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 8, 0, 1, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
    Cqp12L(0, 0, 3, 1, 3, 4), Cqp12L(0, 1, 3, 1, 3, 0x80), Cqp12L(1, 0, 6, 1, 3, 4), Cqp12L(1, 1, 6, 1, 3, 0x80),
    Cqp12L(2, 0, 2, 1, 3, 4), Cqp12L(2, 1, 2, 1, 3, 0x80),
];

/// cqz_6 olympics round table, the operations of round table 6 (from the original, in order).
pub(crate) const OLYMPICS_OPS_6: [GoldcupScheduleOp; 80] = [
    Cqp12S(0, 0x15, 8, 0, 3), Cqp12J(0, 0x17, 8, 0, 5, 1, 0), Cqp12E(0, 0, 5, 2, 3, 0x100),
    Cqp12E(0, 1, 5, 2, 3, 0x80), Cqp12E(0, 2, 5, 2, 3, 0x40), Cqp12E(0, 3, 5, 2, 3, 4), Cqp12E(0, 4, -1, -1, -1, 0),
    Cqp12W(0x7, 0x78), Cqp12W(0x9, 0x0), Cqp12W(0xb, 0x0), Cqp12W(0xd, 0x303), Cqp12B(0x17, 0xa), Cqp12W(0x18, 0x8),
    Cqp12W(0x1a, 0x4), Cqp12W(0x1c, 0x8), Cqp12W(0xf, 0x0), Cqp12W(0x1e, 0x0), Cqp12B(0x20, 0x0), Cqp12B(0x21, 0x1),
    Cqp12B(0x22, 0x0), Cqp12X(0x5c, 0x0), Cqp12X(0x60, 0x0), Cqp12X(0x64, 0x0), Cqp12S(1, 0x18, 8, 0, 6),
    Cqp12J(1, 0x1a, 8, 0, 1, 1, 0), Cqp12E(1, 0, 2, 2, 3, 0x40), Cqp12E(1, 1, 2, 1, 3, 4),
    Cqp12E(1, 2, -1, -1, -1, 0), Cqp12W(0x6f, 0x82), Cqp12W(0x71, 0x1), Cqp12W(0x73, 0x0), Cqp12W(0x75, 0x303),
    Cqp12B(0x7f, 0xa), Cqp12W(0x80, 0x4), Cqp12W(0x82, 0x2), Cqp12W(0x84, 0x0), Cqp12W(0x77, 0x0), Cqp12W(0x86, 0x0),
    Cqp12B(0x88, 0x0), Cqp12B(0x89, 0x1), Cqp12B(0x8a, 0x0), Cqp12X(0xc4, 0x0), Cqp12X(0xc8, 0x0), Cqp12X(0xcc, 0x0),
    Cqp12S(2, 0x1c, 8, 0, 3), Cqp12J(2, 0x1e, 8, 0, 5, 1, 4), Cqp12W(0xd7, 0x96), Cqp12W(0xd9, 0x2),
    Cqp12W(0xdb, 0x0), Cqp12W(0xdd, 0x3), Cqp12B(0xe7, 0xa), Cqp12W(0xe8, 0x2), Cqp12W(0xea, 0x1), Cqp12W(0xec, 0x0),
    Cqp12W(0xdf, 0x0), Cqp12W(0xee, 0x0), Cqp12B(0xf0, 0x0), Cqp12B(0xf1, 0x1), Cqp12B(0xf2, 0x0), Cqp12X(0x12c, 0x0),
    Cqp12X(0x130, 0x0), Cqp12X(0x134, 0x0), Cqp12S(3, 0x1c, 8, 0, 3), Cqp12J(3, 0x1d, 8, 0, 4, 1, 0x40),
    Cqp12W(0x141, 0x3), Cqp12W(0x145, 0x3), Cqp12W(0x13f, 0x8c), Cqp12W(0x143, 0x0), Cqp12B(0x14f, 0xa),
    Cqp12W(0x150, 0x2), Cqp12W(0x152, 0x1), Cqp12W(0x154, 0x0), Cqp12W(0x147, 0x0), Cqp12W(0x156, 0x0),
    Cqp12B(0x158, 0x0), Cqp12B(0x159, 0x1), Cqp12B(0x15a, 0x0), Cqp12X(0x194, 0x0), Cqp12X(0x198, 0x0),
    Cqp12X(0x19c, 0x0),
];

/// Destroys the Olympic football (`drop_nations_tournament` of cx05_1 with its vtable).
/// Original: `Olympics::~Olympics` (0x79f710, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_olympics(this: usize) {
    covered!("cx07_1 olympics destroyed");
    drop_nations_tournament(League(this), OLYMPICS_VTABLE);
}

/// The scalar deleting destructor of the Olympic football (`delete_through`).
/// Original: `Olympics::scalar_deleting_destructor` (0x79f6f0, olympics.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_olympics(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x79f710)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_olympics(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_OLYMPICS)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_olympics(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_OLYMPICS)(this, flags)
}

pub(crate) const OLYMPICS_VTABLE: usize = 0x96e1d0;

/// Writes the news text of a nation's fate in the Olympic football (`nations_tournament_fate_text` of cx07_3): in the
/// four groups (stage below 3) through "{nation} qualify for quarter finals" (0x98737c) or the group news, out the
/// group news; in the knockout (stage 3) the tie news or the Copa América templates.
/// Original: `Olympics::build_fate_news_text` (0x79fea0, olympics.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn olympics_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    covered!("cx07_5 olympics fate text");
    let knockout = OLYMPICS_KNOCKOUT; // cx07_5: the stage of the Olympic knockout texts
    nations_tournament_fate_text(this, club_id, outcome, stage, a4, fixture, a6, a8, news, text, knockout, 0x98737c);
}

/// Comparer for `olympics_build_fate_news_text`: the text-only paths side by side into two Texts
/// (`compare_text_writer`); the group and tie news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_olympics_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_OLYMPICS_BUILD_FATE_NEWS_TEXT);
    if !nations_fate_text_only(outcome, stage, news, text, OLYMPICS_KNOCKOUT) {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text),
        |t| olympics_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, t),
        || format!("olympics_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
}

/// rule: in the four Olympic football groups (stage below 3) a nation going through gets the qualification record
/// (weight 25) and one going out the failed-to-qualify record; in the knockout (stage 3) a nation going through gets
/// the qualification by round (weight 40 to 100 over three rounds), one going out the knocked-out record, and the
/// winner and runner-up the final records; third and fourth places get nothing (`nations_tournament_staff_records` of
/// cx07_3)
/// Original: `Olympics::update_staff_records_for_status` (0x7a0300, olympics.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn olympics_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, a6: u32) -> u32 {
    covered!("cx07_5 olympics staff records");
    let knockout = OLYMPICS_KNOCKOUT; // cx07_5: the stage of the Olympic knockout records
    nations_tournament_staff_records(League(this), club, outcome, stage, game, a6, knockout, 0x78, 3, &[1, 2])
}

/// Comparer for `olympics_update_staff_records_for_status`: the records go to the managers' history (they cannot run
/// twice); only the original, checking the return of 0.
pub(crate) unsafe extern "thiscall" fn compare_olympics_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, a6: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_OLYMPICS_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, a6);
    SCOREBOARD.record(r == 0, || format!("olympics_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

/// Stores a nation's progress in the Olympic football statistics (`group_championship_progress` of cx04_5): in the
/// groups (stage below 3) current 1→5, 2, 3→9, 4→13; best 1, 2→1, 3→9, 4→13; worst as current; afterwards as they
/// come.
/// Original: `Olympics::set_club_progress` (0x7a15d0, olympics.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn olympics_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx07_5 olympics progress");
    group_championship_progress(this, club, stage, current, best, worst, 3, [[5, 9, 9, 0xd], [1, 1, 9, 0xd], [5, 9, 9, 0xd]]); // cx07_5: the Olympic codes
}

/// Comparer for `olympics_set_club_progress`: side by side on the 3 bytes of the nation's entry
/// (`compare_group_championship_progress` of cx04_5).
pub(crate) unsafe extern "thiscall" fn compare_olympics_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_OLYMPICS_SET_CLUB_PROGRESS);
    compare_group_championship_progress("olympics_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || olympics_set_club_progress(this, club, stage, current, best, worst));
}

/// rule: the Olympic football is every four years: when it ends the table and stages are undone, the season goes to
/// the statistics history, the year goes up 4 and the rules are set up again (`nations_tournament_new_season` of
/// cx05_5; the box at line 0x291)
/// Original: `Olympics::start_new_season` (0x7a0450, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_start_new_season(this: usize) {
    covered!("cx07_6 olympics new edition");
    let years = 4i16; // cx07_6: the Olympic football every four years
    nations_tournament_new_season(League(this), years, OLYMPICS_SOURCE, 0x291);
}

/// Comparer for `olympics_start_new_season`: only the original (it frees and destroys), then the plan: the year up 4,
/// `.current_stage()` −1, `.active()` 0 and `.season_closed()` 0.
pub(crate) unsafe extern "thiscall" fn compare_olympics_start_new_season(this: usize) {
    let league = League(this);
    let year = league.year();
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_OLYMPICS_START_NEW_SEASON)(this);
    let ok = league.year() == year.wrapping_add(4) && league.current_stage() == usize::MAX && league.active() == 0 && league.season_closed() == 0;
    SCOREBOARD.record(ok, || format!("olympics_start_new_season({:#x}): year {} -> {}, stage {}", this, year, league.year(), league.current_stage() as i32));
}

/// rule: the Olympic football moves on one stage when the current one ends; on reaching stage 3 (after the four
/// groups) it builds the knockout; going past the last stage is an error (the box at line 0x2a3)
/// Original: `Olympics::advance_stage` (0x7a0540, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_advance_stage(this: usize) {
    let knockout_at = 3; // cx07_6: the Olympic knockout after the groups
    con_merc_cup_advance_stage_cqs11_next_stage(League(this), OLYMPICS_SOURCE, 0x2a3, knockout_at, 0x7a07c0, "cx07_6 olympics next stage");
}

/// Comparer for `olympics_advance_stage`: only the original (the knockout allocates and draws), then +0x30 one up
/// (unchanged on the last stage).
pub(crate) unsafe extern "thiscall" fn compare_olympics_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_OLYMPICS_ADVANCE_STAGE);
    con_merc_cup_compare_advance_stage("olympics_advance_stage", League(this), || o(this))
}

/// The Olympic football quarter-finals (stage 3): A1, B2, C1, D2, A2, B1, C2, D1 (group A is the cup's own table,
/// groups B to D the stages 0 to 2), in that order.
///
/// A vector of 8 (`exe::crt_malloc`(0x20); out of memory: the box at line 0x2fb and nothing more) with the clubs read
/// straight from the rows of each group's table, then the knockout (`nations_knockout_from` of cx07_2, stage 3, 8
/// teams; no stage: the box at line 0x316).
/// Original: `Olympics::create_knockout_stage` (0x7a07c0, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_create_knockout_stage(this: usize) {
    let league = League(this);
    let teams = exe::crt_malloc(0x20);
    if teams == 0 {
        return show_error_at(OLYMPICS_SOURCE, 0x2fb);
    }
    covered!("cx07_6 olympics quarter-finals");
    let group_table = |g: usize| if g == 0 { league.table() } else { League(read_usize(league.stages() + (g - 1) * 4)).table() };
    let order = [(0, 0), (1, 1), (2, 0), (3, 1), (0, 1), (1, 0), (2, 1), (3, 0)]; // cx07_6: (group, row) of each quarter-finalist
    for (k, &(g, row)) in order.iter().enumerate() {
        write_usize(teams + k * 4, read_usize(group_table(g) + row * league_table_row::SIZE + league_table_row::CLUB));
    }
    nations_knockout_from(league, 3, 8, teams, OLYMPICS_SOURCE, 0x316);
}

/// Comparer for `olympics_create_knockout_stage`: only the original (the stage allocates and the first round is set
/// up), then the plan (`check_nations_knockout`).
pub(crate) unsafe extern "thiscall" fn compare_olympics_create_knockout_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_OLYMPICS_CREATE_KNOCKOUT_STAGE)(this);
    check_nations_knockout("olympics_create_knockout_stage", League(this), 3);
}

/// Rule: group A of the Olympic football has 4 nations, drawn entries 0 to 3 (the list holds the groups one after the
/// other), each in the row of its order; human managers get the group draw news.
///
/// 4 teams (`.set_club_count()`), the table `.set_table()` (`exe::crt_malloc`(0xec): 4 rows of 0x3b bytes; out of
/// memory, the error box at line 0x1e3 and returns 0), each row i with drawn entry i (`exe::league_init_table_row`:
/// push 0; push 0; push national team; push i; mov ecx, this -> thiscall, ret 0x10; the index a dword whose high bytes
/// are stack leftovers, read as a byte), the group draw news (`exe::league_send_group_draw_news`) and returns 1.
/// Original: `Olympics::init_group_a_table` (0x7a0140, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_init_group_a_table(this: usize) -> u32 {
    let league = League(this);
    league.set_club_count(4);
    let t = exe::crt_malloc(0xec);
    league.set_table(t);
    if t == 0 {
        show_error_at(OLYMPICS_SOURCE, 0x1e3);
        return 0;
    }
    let mut i = 0i8;
    while (i as i16) < league.club_count() {
        covered!("cx07_7 olympics group a row");
        let drawn = read_usize(read_usize(this + OLYMPICS_DRAWN_CLUBS) + i as usize * 4); // cx07_7: drawn entry i in row i
        exe::league_init_table_row(league, i as u8 as u32, drawn, 0, 0);
        i = i.wrapping_add(1);
    }
    exe::league_send_group_draw_news(league);
    1
}

/// Comparer for `olympics_init_group_a_table`: only the original (the table and each row's history allocate, the news
/// goes out); then the plan: returns 1, 4 teams and in row i the drawn entry i.
pub(crate) unsafe extern "thiscall" fn compare_olympics_init_group_a_table(this: usize) -> u32 {
    let list = read_usize(this + OLYMPICS_DRAWN_CLUBS);
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_OLYMPICS_INIT_GROUP_A_TABLE);
    if list == 0 {
        return o(this);
    }
    let plan: [usize; 4] = core::array::from_fn(|i| read_usize(list + i * 4));
    let r = o(this);
    let league = League(this);
    let t = league.table();
    let read: [usize; 4] = core::array::from_fn(|i| if t != 0 { read_usize(t + i * league_table_row::SIZE) } else { 0 });
    SCOREBOARD.record(r == 1 && league.club_count() == 4 && read == plan, || format!("olympics_init_group_a_table({:#x}): returned {}, rows {:x?} plan {:x?}", this, r, read, plan));
    r
}

/// Group g + 1 (g = 0 to 2, groups B to D) of the Olympic football as a League_Stage: a vector of 4
/// (`exe::crt_malloc`(0x10); out of memory: the box at line 0x2c5 and 0) with drawn entries 4(g + 1) to 4(g + 1) + 3,
/// then `nations_group_stage` of cx05_3 with 4 teams (no stage: the box at line 0x2dc).
/// Original: `Olympics::create_group_stage` (0x7a05d0, olympics.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn olympics_create_group_stage(this: usize, g: i32) -> u32 {
    let teams = exe::crt_malloc(0x10);
    if teams == 0 {
        show_error_at(OLYMPICS_SOURCE, 0x2c5);
        return 0;
    }
    covered!("cx07_7 olympics group stage");
    let first = (g + 1) as usize * 4; // cx07_7: the group's first drawn entry
    for k in 0..4usize {
        write_usize(teams + k * 4, read_usize(read_usize(this + OLYMPICS_DRAWN_CLUBS) + (first + k) * 4));
    }
    nations_group_stage(League(this), g, 4, teams, OLYMPICS_SOURCE, 0x2dc)
}

/// Comparer for `olympics_create_group_stage`: only the original (the stage allocates, the news goes out); then, when
/// it returns 1, the plan: the stage at [+0xc][g], +0x30 = g, four teams, the cup's year and, in its table, the drawn
/// 4(g + 1) to 4(g + 1) + 3 (in any order: the constructor sorts the table).
pub(crate) unsafe extern "thiscall" fn compare_olympics_create_group_stage(this: usize, g: i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, i32) -> u32>(IDX_OLYMPICS_CREATE_GROUP_STAGE);
    let list = read_usize(this + OLYMPICS_DRAWN_CLUBS);
    if list == 0 || !(0..3).contains(&g) {
        return o(this, g);
    }
    let mut plan: Vec<usize> = (0..4).map(|k| read_usize(list + ((g + 1) as usize * 4 + k) * 4)).collect();
    let r = o(this, g);
    if r == 1 {
        let league = League(this);
        let f = League(read_usize(league.stages() + g as usize * 4));
        let t = if !f.is_null() { f.table() } else { 0 };
        let mut read: Vec<usize> = if t != 0 { (0..4).map(|k| read_usize(t + k * league_table_row::SIZE)).collect() } else { Vec::new() };
        read.sort_unstable();
        plan.sort_unstable();
        let ok = !f.is_null() && league.current_stage() as i32 == g && f.club_count() == 4 && f.year() == league.year() && read == plan;
        SCOREBOARD.record(ok, || format!("olympics_create_group_stage({}): the stage does not match the plan ({:x?} read {:x?})", g, plan, read));
    }
    r
}

/// The predicted positions of the Olympic football: the 16 finalists (`OLYMPICS_DRAWN_CLUBS`, count
/// `OLYMPICS_DRAWN_COUNT` dword) by reputation (`predicted_by_reputation_of_copy`): 1, 2, two 3s, four 5s, four 9s and
/// four 13s (boxes at lines 0x44d and 0x455).
/// Original: `Olympics::set_predicted_positions` (0x7a13e0, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_set_predicted_positions(this: usize) {
    covered!("cx07_7 olympics predicted positions");
    predicted_by_reputation_of_copy(this, read_usize(this + OLYMPICS_DRAWN_CLUBS), read_i32(this + OLYMPICS_DRAWN_COUNT), &OLYMPICS_POSITIONS, OLYMPICS_SOURCE, (0x44d, 0x455));
}

/// Comparer for `olympics_set_predicted_positions`: only the original (the statistics entries are created), then the
/// positions read back against the plan (`predicted_by_reputation_check`).
pub(crate) unsafe extern "thiscall" fn compare_olympics_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_OLYMPICS_SET_PREDICTED_POSITIONS);
    let (list, n) = (read_usize(this + OLYMPICS_DRAWN_CLUBS), read_i32(this + OLYMPICS_DRAWN_COUNT));
    let clubs: Vec<usize> = if list != 0 && (0..=64).contains(&n) { (0..n as usize).map(|k| read_usize(list + k * 4)).collect() } else { Vec::new() };
    o(this);
    predicted_by_reputation_check("olympics_set_predicted_positions", this, &clubs, &OLYMPICS_POSITIONS);
}

/// The Olympic football knockout stage (quarter-finals to final) after its four groups.
pub(crate) const OLYMPICS_KNOCKOUT: i8 = 3;

/// The file name of olympics.cpp for the error boxes.
pub(crate) const OLYMPICS_SOURCE: usize = 0xa6a360;

/// The Olympic football finalists drawn: a list of 16 club pointers (the groups one after the other, four each).
pub(crate) const OLYMPICS_DRAWN_CLUBS: usize = 0xee;

/// The count of the drawn list (dword).
pub(crate) const OLYMPICS_DRAWN_COUNT: usize = 0xf2;

/// The predicted positions of the 16 Olympic finalists, by reputation.
pub(crate) const OLYMPICS_POSITIONS: [u32; 16] = [1, 2, 3, 3, 5, 5, 5, 5, 9, 9, 9, 9, 13, 13, 13, 13];

/// Rule: the Olympic football has 16 under-21 national teams. In 2000 a fixed list (the Sydney finalists). In other
/// years the hosts first, then every nation except the British associations, Norway, Sweden and the nations of region 6,
/// ranked by reputation after the first host; the list takes 5 from Europe, 3 from Africa, 2 from North America, 2 from
/// South America, 3 from Asia and 1 from Oceania, in that order, and is cut into four groups (slots 0, 5, 9, 13 to group
/// A; 1, 6, 10, 14 to B; 2, 7, 11, 15 to C; 3, 8, 12, 4 to D).
///
/// `OLYMPICS_DRAWN_COUNT` = 16. In 2000 (`.year()` 0x7d0): the list `OLYMPICS_DRAWN_CLUBS` (`exe::crt_malloc`(0x40);
/// out of memory, the box at line 0x337 and 0) with `OLYMPICS_2000_NATIONS` and returns 1.
///
/// Otherwise a pool of [`G_NATION_COUNT`] pointers (`exe::crt_malloc`; out of memory: the box at line 0x356 and 0). The
/// hosts of the year (`exe::hostcountry_find_hosts` on [`G_HOST_COUNTRY`] with
/// [`KEY_CLUB_COMP_FOOTBALL_TOURNAMENT_OF_THE_OLYMPIC_GAMES`]: push 1; push &second; push &first; push year; push
/// competition -> thiscall, ret 0x14; returns how many, a signed byte) enter the pool first; then every nation in table
/// order not excluded (`OLYMPICS_EXCLUDED_NATIONS` and `nation::REGION` 6) and not the nation of a host (+0x53 of the
/// host team), all as under-21 teams (`exe::database_get_national_u21_team`). The pool after its first entry is sorted
/// by reputation (`exe::crt_qsort` with 0x4b07d0, cdecl). The continental list (`exe::crt_malloc`(16 × 4) into
/// `OLYMPICS_DRAWN_CLUBS`; out of memory: the box at line 0x38f and 0, the pool not freed) takes the pool's nations of
/// each continent in `OLYMPICS_QUOTAS` order up to each mark. The pool is freed; the list is reordered into the groups
/// (`OLYMPICS_GROUP_SEEDING`, a new list of 16 × 4; out of memory: the box at line 0x3dd and 0), the old one freed, and
/// returns 1.
/// Original: `Olympics::draw_finalists` (0x7a09e0, olympics.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn olympics_draw_finalists(this: usize) -> u32 {
    let league = League(this);
    write_u32(this + OLYMPICS_DRAWN_COUNT, 0x10);
    let drawn = || read_usize(this + OLYMPICS_DRAWN_CLUBS);
    if league.year() == 0x7d0 {
        let list = exe::crt_malloc(0x40);
        write_usize(this + OLYMPICS_DRAWN_CLUBS, list);
        if list == 0 {
            show_error_at(OLYMPICS_SOURCE, 0x337);
            return 0;
        }
        covered!("cx07_8 olympics 2000 finalists");
        for (k, &key) in OLYMPICS_2000_NATIONS.iter().enumerate() {
            let team = u21_team_of_key(key);
            write_usize(drawn() + k * 4, team);
        }
        return 1;
    }
    let pool = exe::crt_malloc((read_i32(G_NATION_COUNT) as u32).wrapping_mul(4));
    if pool == 0 {
        show_error_at(OLYMPICS_SOURCE, 0x356);
        return 0;
    }
    let mut ids = [-1i32; 2]; // the original leaves the two locals unset: find_hosts writes those it returns
    let (first, second) = ids.split_at_mut(1);
    let hosts = exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_usize(KEY_CLUB_COMP_FOOTBALL_TOURNAMENT_OF_THE_OLYMPIC_GAMES),
        league.year() as u16 as u32, first.as_mut_ptr(), second.as_mut_ptr(), 1) as i8;
    let mut count = 0i16;
    while count < hosts as i16 {
        let nation = read_usize(G_NATION_TABLE).wrapping_add((ids[count as usize] as usize).wrapping_mul(nation::SIZE));
        write_usize(pool + count as usize * 4, exe::database_get_national_u21_team(nation));
        count += 1;
    }
    let mut i = 0i16;
    let mut nation = read_usize(G_NATION_TABLE);
    while (i as i32) < read_i32(G_NATION_COUNT) {
        let id = read_usize(nation);
        let excluded = OLYMPICS_EXCLUDED_NATIONS.iter().any(|&k| id == read_usize(k)) || read_u8(nation + nation::REGION) == 6;
        let host = (0..hosts.max(0) as usize).any(|j| read_usize(read_usize(pool + j * 4) + club::NATION) == nation);
        if !excluded && !host {
            write_usize(pool + count as usize * 4, exe::database_get_national_u21_team(nation));
            count += 1;
        }
        i = i.wrapping_add(1);
        nation += nation::SIZE;
    }
    exe::crt_qsort(pool + 4, (count as i32 - 1) as u32, 4, 0x4b07d0);
    let list = exe::crt_malloc((read_u32(this + OLYMPICS_DRAWN_COUNT)).wrapping_mul(4));
    write_usize(this + OLYMPICS_DRAWN_CLUBS, list);
    if list == 0 {
        show_error_at(OLYMPICS_SOURCE, 0x38f);
        return 0;
    }
    covered!("cx07_8 olympics finalists by continent");
    let mut k = 0i16;
    for &(continent, mark) in OLYMPICS_QUOTAS.iter() {
        let mut j = 0i16;
        while j < count && k < mark {
            let team = read_usize(pool + j as usize * 4);
            if olympic_team_of_continent(team, continent) {
                write_usize(drawn() + k as usize * 4, team);
                k += 1;
            }
            j += 1;
        }
    }
    exe::crt_free(pool);
    let groups = exe::crt_malloc((read_u32(this + OLYMPICS_DRAWN_COUNT)).wrapping_mul(4));
    if groups == 0 {
        show_error_at(OLYMPICS_SOURCE, 0x3dd);
        return 0;
    }
    for (slot, &entry) in OLYMPICS_GROUP_SEEDING.iter().enumerate() {
        write_usize(groups + slot * 4, read_usize(drawn() + entry * 4));
    }
    exe::crt_free(drawn());
    write_usize(this + OLYMPICS_DRAWN_CLUBS, groups);
    1
}

/// Comparer for `olympics_draw_finalists`, side by side: the original draws first; then the copy draws again over the
/// same competition (the draw is a pure function of the database: no random numbers) and the two lists of 16 and the
/// returns must match. The copy's list is freed and the original's put back. When the original returns 0 (out of
/// memory) only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_olympics_draw_finalists(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_OLYMPICS_DRAW_FINALISTS)(this);
    if r == 0 {
        return r;
    }
    let kept = read_usize(this + OLYMPICS_DRAWN_CLUBS);
    let original: Vec<usize> = (0..16).map(|k| read_usize(kept + k * 4)).collect();
    let c = olympics_draw_finalists(this);
    let list = read_usize(this + OLYMPICS_DRAWN_CLUBS);
    let copy: Vec<usize> = if c == 1 && list != 0 { (0..16).map(|k| read_usize(list + k * 4)).collect() } else { Vec::new() };
    if list != 0 && list != kept {
        exe::crt_free(list);
    }
    write_usize(this + OLYMPICS_DRAWN_CLUBS, kept);
    SCOREBOARD.record(c == r && copy == original, || format!("olympics_draw_finalists({:#x}): original {} {:x?}, copy {} {:x?}", this, r, original, c, copy));
    r
}

/// The under-21 national team of the nation with the id held by the global `key` (`exe::database_get_national_u21_team`
/// on [`G_NATION_TABLE`] + `nation::SIZE` × id, cdecl).
pub(crate) unsafe fn u21_team_of_key(key: usize) -> usize {
    exe::database_get_national_u21_team(read_usize(G_NATION_TABLE).wrapping_add(read_usize(key).wrapping_mul(nation::SIZE)))
}

/// Whether the club `club` belongs to the continent whose id is held by the global `key` (its nation +0x53 and the
/// nation's continent, both checked).
pub(crate) unsafe fn olympic_team_of_continent(club: usize, key: usize) -> bool {
    let club = Club(club);
    let nation = club.nation();
    if nation.is_null() {
        return false;
    }
    let continent = nation.continent();
    continent != 0 && read_usize(continent) == read_usize(key)
}

/// The 16 finalists of the 2000 Olympic football, in list order (the globals of the nations' ids; the list is then
/// cut into the four groups in order).
pub(crate) const OLYMPICS_2000_NATIONS: [usize; 16] = [
    KEY_NATION_AUSTRALIA, KEY_NATION_ITALY, KEY_NATION_NIGERIA, KEY_NATION_HONDURAS,
    KEY_NATION_UNITED_STATES, KEY_NATION_CZECH_REPUBLIC, KEY_NATION_CAMEROON, KEY_NATION_KUWAIT,
    KEY_NATION_SOUTH_AFRICA, KEY_NATION_JAPAN, KEY_NATION_BRAZIL, KEY_NATION_SLOVAKIA,
    KEY_NATION_CHILE, KEY_NATION_MOROCCO, KEY_NATION_SOUTH_KOREA, KEY_NATION_SPAIN,
];

/// The nations that never enter the Olympic football: the four British associations and Northern Ireland, Norway and
/// Sweden (the nations of region 6 are left out too).
pub(crate) const OLYMPICS_EXCLUDED_NATIONS: [usize; 7] = [
    KEY_NATION_SCOTLAND, KEY_NATION_ENGLAND, KEY_NATION_WALES, KEY_NATION_REPUBLIC_OF_IRELAND, KEY_NATION_NORTHERN_IRELAND,
    KEY_NATION_NORWAY, KEY_NATION_SWEDEN,
];

/// The continental quotas, in the order they are filled: each continent takes the best-ranked nations of the pool
/// until the list reaches its mark (Europe 5, Africa 3, North America 2, South America 2, Asia 3, Oceania 1).
pub(crate) const OLYMPICS_QUOTAS: [(usize, i16); 6] = [
    (KEY_CONTINENT_EUROPE, 5), (KEY_CONTINENT_AFRICA, 8), (KEY_CONTINENT_NORTH_AMERICA, 0xa),
    (KEY_CONTINENT_SOUTH_AMERICA, 0xc), (KEY_CONTINENT_ASIA, 0xf), (KEY_CONTINENT_OCEANIA, 0x10),
]; // cx07_8: the continental quotas

/// The seeding of the 16 into the four groups: group slot k takes entry `OLYMPICS_GROUP_SEEDING[k]` of the
/// continental list.
pub(crate) const OLYMPICS_GROUP_SEEDING: [usize; 16] = [0, 5, 9, 13, 1, 6, 10, 14, 2, 7, 11, 15, 3, 8, 12, 4];
