use super::*;

/// Rule: the World Club Championship has three groups of three rounds, single round robin, on 29 July, 2 and 5 August
/// (stages −1, 0 and 1, ids 0x3e8 to 0x3ea), each round with the group's two fixed matches; then the knockout (stage 2)
/// in single matches: semi-finals on 9 August, final and third place on 12 August; category 0x17 (club world cups);
/// prizes 6 and 5 million in the final, 4 and 3 million for the third place.
///
/// `WorldClubChamp::create_schedule(stage, &rounds, &extra, &is_league)` (virtual `comp_vtable::CREATE_SCHEDULE`). Stage
/// below 2 (signed byte): is_league = 1 (if asked), 3 rounds, extra = stage + 0x3e9; the table (`exe::crt_malloc`(0xc3);
/// out of memory, the error box at line 0x99 and 0) with the three round dates (`exe::league_round_set_date`, 9
/// arguments, cdecl; the year +0x40 as a word) and match 2 of each round empty (`exe::league_round_set_match_slot`, 7
/// arguments, cdecl), then the group's six matches. Stage 2: is_league = 0, 3 rounds, extra = 0; the table (0x138; the
/// box at line 0xd3) with the draw dates (`exe::cup_set_round_draw_date`, 7 arguments) and match dates
/// (`exe::cup_set_round_match_date`, 9 arguments; the year signed), and the fields of each round record (0x68 bytes).
/// Above 2: 0 with nothing written. (`build_phase_table`, the engine of the national-team tournaments.)
/// Original: `WorldClubChamp::create_schedule` (0x929390, world_club_champ.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn world_club_champ_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    build_phase_table(League(this), world_club_champ_phase(stage), rounds, extra, league, 0xad5764)
}

/// Comparer for `world_club_champ_create_schedule`: side by side (`compare_phase_table`).
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_WORLD_CLUB_CHAMP_CREATE_SCHEDULE);
    compare_phase_table("world_club_champ_create_schedule", stage, world_club_champ_phase(stage), rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| world_club_champ_create_schedule(this, stage, r, e, l))
}

/// Rule: the World Club Championship groups are single round robin, 3 points a win and 1 a draw, category 0x17; the
/// draw is on 5 February of the competition year (moved to weekday 5), the competition year being the first even year
/// from 2003 on (the constructor 0x9291a2), so it never comes before June 2002.
///
/// `WorldClubChamp::set_up_rules()` (virtual `comp_vtable::SET_UP_RULES`): the rule fields
/// (`WORLD_CLUB_CHAMP_RULE_FIELDS`, `goldcup_write_rule_fields`), the round table of the first group (virtual
/// `comp_vtable::CREATE_SCHEDULE`(−1, &`league::ROUND_COUNT`, &`league::STAGE_ID`, 0): push 0; push; push; push −1; mov
/// ecx -> thiscall, ret 0x10) in `league::ROUND_DATES`, then the draw date (`competition_date_word`(5, 1, 0, 5):
/// Date::Date 0x549f70, thiscall, ret 0x10) in `league::NEXT_DRAW_DAY` and `league::NEXT_DRAW_YEAR_OFFSET` = 0
/// (unlike the Copa América's, the table comes before the date). Returns 1.
/// Original: `WorldClubChamp::set_up_rules` (0x929bb0, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_set_up_rules(this: usize) -> u32 {
    let this = League(this);
    covered!("cqx_2 world club championship rules");
    goldcup_write_rule_fields(this.addr(), &WORLD_CLUB_CHAMP_RULE_FIELDS, 3);
    let l = this;
    let table: unsafe extern "thiscall" fn(usize, u32, usize, usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    l.set_round_dates(table(this.addr(), 0xffff_ffff, this.addr() + league::ROUND_COUNT, this.addr() + league::STAGE_ID, 0));
    let day = 5; // cqx2: the draw day
    l.set_next_draw_day(competition_date_word(l, day, 1, 0, 5) as i16);
    l.set_next_draw_year_offset(0);
    1
}

/// Comparer for `world_club_champ_set_up_rules`, side by side over the same object: the original first, with the plan
/// (`check_set_up_rules`: the fields, the date and return 1); then the copy, whose rule fields, date and round table
/// (the bytes the first group's operations write) must equal the original's; the copy's table is freed and the
/// original's put back in `league::ROUND_DATES`.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WORLD_CLUB_CHAMP_SET_UP_RULES);
    let r = check_set_up_rules("world_club_champ_set_up_rules", this, &WORLD_CLUB_CHAMP_RULE_FIELDS, (5, 1, 0, 5), 0, || o(this));
    let l = League(this);
    let t = l.round_dates();
    if r != 1 || t == 0 {
        return r;
    }
    let before: Vec<u8> = (0x3au32..0xdb).filter(|&k| !(0xba..0xbe).contains(&k)).map(|k| read_u8(this + k as usize)).collect();
    let r2 = world_club_champ_set_up_rules(this);
    let t2 = l.round_dates();
    let after: Vec<u8> = (0x3au32..0xdb).filter(|&k| !(0xba..0xbe).contains(&k)).map(|k| read_u8(this + k as usize)).collect();
    let tables = t2 != 0 && phase_table_written_bytes(&WORLD_CLUB_CHAMP_GROUP_ROUNDS, &WORLD_CLUB_CHAMP_GROUP_A_MATCHES, t) == phase_table_written_bytes(&WORLD_CLUB_CHAMP_GROUP_ROUNDS, &WORLD_CLUB_CHAMP_GROUP_A_MATCHES, t2);
    if t2 != 0 && t2 != t {
        exe::crt_free(t2);
    }
    l.set_round_dates(t);
    SCOREBOARD.record(r2 == r && before == after && tables, || format!("world_club_champ_set_up_rules({:#x}): copy returned {}, fields equal {}, table equal {}", this, r2, before == after, tables));
    r
}

/// Rule: the World Club Championship's day: before the draw date nothing (not even the league day); on the draw day (5
/// February of the competition year, from 2003 on) the entrants, the predicted positions, the first group's table, the
/// fixtures, the order of the table and the other groups' stages are made once; then the league day.
///
/// `WorldClubChamp::update_for_date(today, full)` (virtual +0x14; the SEH frame only covers the local dates, no
/// destructor). The draw date is that of Date::Date 0x549ef0(`league::NEXT_DRAW_DAY`, `league::NEXT_DRAW_YEAR_OFFSET` +
/// `league::YEAR`) (lea ecx, local; push year; push day -> thiscall, ret 8: the day of the year and the year, 8 bytes).
/// Before it (today's year lower, unsigned; or the same year and today's day lower, signed) it returns 0. On the draw
/// day, if the draw is not done (`league::ACTIVE` = 0) and WITHOUT `full`: the entrants (WorldClubChamp 0x92a8b0, mov
/// ecx -> thiscall, ret 0), the predicted positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`, thiscall, ret 0),
/// the first group's table (WorldClubChamp 0x929aa0, thiscall, ret 0; 0: the error box at line 0x3c7), the fixtures
/// (`exe::league_create_fixtures`; 0: the box at line 0x3ce), the sorted table (`exe::league_sort_table`(this, 0); 0:
/// the box at line 0x3d5) (an error returns 0 without the league day), the other groups' stages (WorldClubChamp
/// 0x929e60, thiscall, ret 0), the drawn list (+0xee) freed (`exe::crt_free`) and zeroed, +0xf2 = 0 and
/// `league::ACTIVE` = 1. Then the league day (`exe::league_update_for_date`(this, today, full): push full; push today;
/// mov ecx -> thiscall, ret 8), whose return value it passes on. (In the test career the draw date is in 2003: only
/// the early return runs.)
/// Original: `WorldClubChamp::update_for_date` (0x92a6b0, world_club_champ.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn world_club_champ_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let l = League(this);
    let day = l.next_draw_day() as u16;
    let year = (l.next_draw_year_offset() as u16).wrapping_add(l.year() as u16);
    let day_of_today = read_u16(today);
    let year_of_today = read_u16(today + 2);
    // simplification: on the early return and on errors the original returns only al = 0 (the rest of eax is leftover);
    // the caller reads the byte
    if year_of_today < year || (year_of_today == year && (day_of_today as i16) < day as i16) {
        covered!("cqx_2 before the draw");
        return 0; // cqx2: nothing before the draw date
    }
    if year_of_today == year && day_of_today == day && l.active() == 0 && full == 0 {
        covered!("cqx_2 world club championship draw");
        let routine = |a: usize| -> unsafe extern "thiscall" fn(usize) -> i32 { core::mem::transmute(a) };
        routine(0x92a8b0)(this); // WorldClubChamp: the entrants
        let predicted: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_PREDICTED_POSITIONS));
        predicted(this);
        if routine(0x929aa0)(this) == 0 {
            show_error_at(0xad5764, 0x3c7);
            return 0;
        }
        if exe::league_create_fixtures(l) == 0 {
            show_error_at(0xad5764, 0x3ce);
            return 0;
        }
        if exe::league_sort_table(l, 0) == 0 {
            show_error_at(0xad5764, 0x3d5);
            return 0;
        }
        routine(0x929e60)(this); // WorldClubChamp: the other groups' stages
        exe::crt_free(read_usize(this + world_club_champ::DRAWN_CLUBS));
        write_usize(this + world_club_champ::DRAWN_CLUBS, 0);
        write_usize(this + world_club_champ::DRAWN_CLUB_COUNT, 0);
        l.set_active(1);
    }
    exe::league_update_for_date(l, today, full) as u32
}

/// Comparer for `world_club_champ_update_for_date`. Before the draw date (the plan's condition) the routine only reads:
/// side by side, the original and then the copy, and the returned bytes must be equal. From the date on, only the
/// original (the draw allocates and draws; the league day plays), with the plan on the draw day: `league::ACTIVE` = 1,
/// the list +0xee and +0xf2 zeroed and the table made.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_WORLD_CLUB_CHAMP_UPDATE_FOR_DATE);
    let l = League(this);
    let day = l.next_draw_day() as u16;
    let year = (l.next_draw_year_offset() as u16).wrapping_add(l.year() as u16);
    let (dt, yt) = (read_u16(today), read_u16(today + 2));
    if yt < year || (yt == year && (dt as i16) < day as i16) {
        let r = o(this, today, full);
        let c = world_club_champ_update_for_date(this, today, full);
        SCOREBOARD.record(r as u8 == c as u8, || format!("world_club_champ_update_for_date({:#x}): before the draw original {} copy {}", this, r as u8, c as u8));
        return r;
    }
    let draws = yt == year && dt == day && l.active() == 0 && full == 0;
    let r = o(this, today, full);
    if draws {
        let ok = l.active() == 1 && read_usize(this + world_club_champ::DRAWN_CLUBS) == 0 && read_usize(this + world_club_champ::DRAWN_CLUB_COUNT) == 0 && l.table() != 0;
        SCOREBOARD.record(ok, || format!("world_club_champ_update_for_date({:#x}): the draw (+0x45 {}, +0xee {:#x})", this, l.active(), read_usize(this + world_club_champ::DRAWN_CLUBS)));
    }
    r
}

/// The World Club Championship stage description by the signed stage byte (the three groups below 2, the knockout at
/// 2, nothing above).
pub(crate) fn world_club_champ_phase(stage: u32) -> Option<GoldcupStagePlan> {
    let f = stage as u8 as i8;
    if f < 2 {
        let games: &'static [GoldcupScheduleOp] = match f {
            -1 => &WORLD_CLUB_CHAMP_GROUP_A_MATCHES,
            0 => &WORLD_CLUB_CHAMP_GROUP_B_MATCHES,
            1 => &WORLD_CLUB_CHAMP_GROUP_C_MATCHES,
            _ => &[],
        };
        Some(GoldcupStagePlan { league: 1, rounds: 3, extra: (f as i16).wrapping_add(0x3e9), extra_check: false, size: 0xc3, row: 0x99,
            ops: &WORLD_CLUB_CHAMP_GROUP_ROUNDS, ops2: games, name: "cqx_2 world club championship groups" })
    } else if f == 2 {
        Some(GoldcupStagePlan { league: 0, rounds: 3, extra: 0, extra_check: false, size: 0x138, row: 0xd3,
            ops: &WORLD_CLUB_CHAMP_KNOCKOUT, ops2: &[], name: "cqx_2 world club championship knockout" })
    } else {
        None
    }
}

/// The World Club Championship: the three rounds of each group (29 July, 2 and 5 August), code 1, value 1, with match
/// 2 empty.
pub(crate) const WORLD_CLUB_CHAMP_GROUP_ROUNDS: [GoldcupScheduleOp; 6] = [
    GoldcupScheduleOp::D(0, 0x1d, 6, 0, 6, 1, 1), GoldcupScheduleOp::L(0, 2, -1, -1, -1, 0), GoldcupScheduleOp::D(1, 2, 7, 0, 3, 1, 1),
    GoldcupScheduleOp::L(1, 2, -1, -1, -1, 0), GoldcupScheduleOp::D(2, 5, 7, 0, 6, 1, 1), GoldcupScheduleOp::L(2, 2, -1, -1, -1, 0),
];

/// The World Club Championship: the matches of the group of stage −1.
pub(crate) const WORLD_CLUB_CHAMP_GROUP_A_MATCHES: [GoldcupScheduleOp; 6] = [
    GoldcupScheduleOp::L(0, 0, 5, 1, 3, 4), GoldcupScheduleOp::L(0, 1, 6, 2, 3, 0x40), GoldcupScheduleOp::L(1, 0, 2, 1, 3, 4),
    GoldcupScheduleOp::L(1, 1, 2, 2, 3, 0x40), GoldcupScheduleOp::L(2, 0, 5, 1, 3, 4), GoldcupScheduleOp::L(2, 1, 5, 2, 3, 0x40),
];

/// The World Club Championship: the matches of the group of stage 0.
pub(crate) const WORLD_CLUB_CHAMP_GROUP_B_MATCHES: [GoldcupScheduleOp; 6] = [
    GoldcupScheduleOp::L(0, 0, 6, 1, 3, 4), GoldcupScheduleOp::L(0, 1, 0, 2, 3, 4), GoldcupScheduleOp::L(1, 0, 3, 1, 3, 0x40),
    GoldcupScheduleOp::L(1, 1, 3, 2, 3, 4), GoldcupScheduleOp::L(2, 0, 6, 1, 3, 4), GoldcupScheduleOp::L(2, 1, 6, 2, 3, 0x40),
];

/// The World Club Championship: the matches of the group of stage 1.
pub(crate) const WORLD_CLUB_CHAMP_GROUP_C_MATCHES: [GoldcupScheduleOp; 6] = [
    GoldcupScheduleOp::L(0, 0, 1, 1, 3, 0x40), GoldcupScheduleOp::L(0, 1, 1, 2, 3, 4), GoldcupScheduleOp::L(1, 0, 4, 1, 3, 0x40),
    GoldcupScheduleOp::L(1, 1, 4, 2, 3, 4), GoldcupScheduleOp::L(2, 0, 0, 1, 3, 4), GoldcupScheduleOp::L(2, 1, 0, 2, 3, 0x40),
];

/// The World Club Championship knockout (stage 2), single matches: the semi-finals drawn on 7 August and played on 9
/// August (tie-break 0x83, category 0x17), the final drawn on 10 August and played on 12 August (prizes 6,000,000 and
/// 5,000,000) and the third-place match on 12 August (prizes 4,000,000 and 3,000,000).
pub(crate) const WORLD_CLUB_CHAMP_KNOCKOUT: [GoldcupScheduleOp; 54] = [
    GoldcupScheduleOp::S(0, 7, 7, 0, 1), GoldcupScheduleOp::J(0, 9, 7, 0, 3, 1, 0x40), GoldcupScheduleOp::W(0x7, 0x82),
    GoldcupScheduleOp::W(0x9, 0), GoldcupScheduleOp::W(0xb, 0), GoldcupScheduleOp::W(0xd, 0x83), GoldcupScheduleOp::B(0x17, 0x17),
    GoldcupScheduleOp::W(0x18, 4), GoldcupScheduleOp::W(0x1a, 2), GoldcupScheduleOp::W(0x1c, 4), GoldcupScheduleOp::W(0xf, 0),
    GoldcupScheduleOp::W(0x1e, 0), GoldcupScheduleOp::B(0x20, 0), GoldcupScheduleOp::B(0x21, 1), GoldcupScheduleOp::B(0x22, 0),
    GoldcupScheduleOp::X(0x5c, 0), GoldcupScheduleOp::X(0x60, 0), GoldcupScheduleOp::X(0x64, 0),
    GoldcupScheduleOp::S(1, 0xa, 7, 0, 4), GoldcupScheduleOp::J(1, 0xc, 7, 0, 6, 2, 4), GoldcupScheduleOp::W(0x6f, 0x96),
    GoldcupScheduleOp::W(0x71, 1), GoldcupScheduleOp::W(0x73, 0), GoldcupScheduleOp::W(0x75, 0x83), GoldcupScheduleOp::B(0x7f, 0x17),
    GoldcupScheduleOp::W(0x80, 2), GoldcupScheduleOp::W(0x82, 1), GoldcupScheduleOp::W(0x84, 0), GoldcupScheduleOp::W(0x77, 0),
    GoldcupScheduleOp::W(0x86, 0), GoldcupScheduleOp::B(0x88, 0), GoldcupScheduleOp::B(0x89, 1), GoldcupScheduleOp::B(0x8a, 0),
    GoldcupScheduleOp::X(0xc4, 0), GoldcupScheduleOp::X(0xc8, 0x5b8d80), GoldcupScheduleOp::X(0xcc, 0x4c4b40), // cqx2: the final prizes
    GoldcupScheduleOp::S(2, 0xa, 7, 0, 4), GoldcupScheduleOp::J(2, 0xc, 7, 0, 6, 1, 0x40), GoldcupScheduleOp::W(0xd9, 2),
    GoldcupScheduleOp::W(0xe8, 2), GoldcupScheduleOp::W(0xd7, 0x8c), GoldcupScheduleOp::W(0xdb, 0), GoldcupScheduleOp::W(0xdd, 0x83),
    GoldcupScheduleOp::B(0xe7, 0x17), GoldcupScheduleOp::W(0xea, 1), GoldcupScheduleOp::W(0xec, 0), GoldcupScheduleOp::W(0xdf, 0),
    GoldcupScheduleOp::W(0xee, 0), GoldcupScheduleOp::B(0xf0, 0), GoldcupScheduleOp::B(0xf1, 1), GoldcupScheduleOp::B(0xf2, 0),
    GoldcupScheduleOp::X(0x12c, 0), GoldcupScheduleOp::X(0x130, 0x3d0900), GoldcupScheduleOp::X(0x134, 0x2dc6c0),
];

/// The World Club Championship rule fields: 3 points a win and 1 a draw, tie-breaks 1 and 2 [inference: goal
/// difference, goals for], two qualifiers per group, category 0x17, 7 substitutes and 3 changes, one meeting
/// (`league::LEGS` = 1), one promoted (the group winner) and the rule bits 0x28.
pub(crate) const WORLD_CLUB_CHAMP_RULE_FIELDS: [(usize, u8, u32); 15] = [(0xc2, 1, 3), (0x4a, 1, 3), (0x43, 1, 2), (0xc6, 1, 2), (0x3c, 2, 1), (0xc3, 1, 1), (0xc4, 1, 0x17),
    (0xc5, 1, 1), (0xc7, 1, 4), (0xbe, 1, 1), (0xbf, 1, 0), (0xc0, 1, 0), (0xc1, 1, 0), (0x49, 1, 7), (0xd9, 2, 0x28)];

/// Destroys the Club World Championship (`drop_stats_league`).
/// Original: `WorldClubChamp::~WorldClubChamp` (0x9292d0, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_world_club_champ(this: usize) {
    drop_stats_league(this, 0x97119c);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_world_club_champ(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_WORLD_CLUB_CHAMP)(this)
}

/// Writes the news text of a club's fate in the Club World Championship (`group_championship_fate_text`): through from
/// its group (stages below 2), "{club} qualify for final" (0xad580c); in the final stage (2) the winner, the runner-up
/// and the third-placed club (`WORLD_CLUB_CHAMP_FINALS`).
/// Original: `WorldClubChamp::build_fate_news_text` (0x9298a0, world_club_champ.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn world_club_champ_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    covered!("cx04_6 club world championship fate text");
    group_championship_fate_text(this, club_id, outcome, stage, a4, fixture, a6, a8, news, text, 2, None, 0xad580c, &WORLD_CLUB_CHAMP_FINALS);
}

/// Stores a club's progress in the Club World Championship (`group_championship_progress`): in the group stages (below
/// 2) current 1→1, 2→5, 3→7, 4→0xa; best 1, 2→1, 3→7, 4→0xa; worst 1→4, 2→5, 3→7, 4→0xa.
/// Original: `WorldClubChamp::set_club_progress` (0x92ad50, world_club_champ.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn world_club_champ_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx04_6 club world championship progress");
    group_championship_progress(this, club, stage, current, best, worst, 2, [[1, 5, 7, 0xa], [1, 1, 7, 0xa], [4, 5, 7, 0xa]]);
}

/// Comparer for `world_club_champ_build_fate_news_text`: the text-only paths side by side (`compare_text_writer`); the
/// group and tie news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_WORLD_CLUB_CHAMP_BUILD_FATE_NEWS_TEXT);
    if !group_championship_text_only(outcome, stage, news, text, 2) {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text),
        |t| world_club_champ_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, t),
        || format!("world_club_champ_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
}

pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_WORLD_CLUB_CHAMP_SET_CLUB_PROGRESS);
    compare_group_championship_progress("world_club_champ_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || world_club_champ_set_club_progress(this, club, stage, current, best, worst));
}

/// The Club World Championship's final-stage fate texts: winner, runner-up and third place.
pub(crate) const WORLD_CLUB_CHAMP_FINALS: [(u8, usize); 3] = [(1, 0x98732c), (2, 0x9872c8), (3, 0xad57a8)]; // "win" / "finish runners-up in" / "finish third placed in"

/// Rule: the FIFA Club World Championship is played every two years, the first edition in the first odd year from 2003
/// on; it has three stages (two group rounds and the knockout), international club sides, no division above or below,
/// importance 15 and no discipline rule of its own (−1).
///
/// League::League (`exe::new_league`), the vtable 0x97119c, the year (word) and the competition record,
/// `league::CLUB_SIDES` = 2, `league::UPPER_DIVISION_ID` = `league::LOWER_DIVISION_ID` = −1; the year moved up to
/// `world_club_champ_first_year`; `league::DISCIPLINE_RULE` = 0xff and `league::IMPORTANCE` = 15; the saved state
/// (`exe::league_load_from_temp_file`(this, 1)) ends it. Otherwise the dword at `league::ACTIVE` = 0, the main stage
/// index, `league::CURRENT_STAGE` = −1, `league::STAGE_COUNT` = 3 and the stage vector (`exe::crt_malloc`(0xc),
/// unchecked); the statistics (`exe::crt_operator_new`(0x5ce), `exe::new_comp_stats`; none: the world_club_champ.cpp box
/// at line 0x54 and the constructor returns) and the rules (WorldClubChamp::set_up_rules 0x929bb0, called directly,
/// its result not read). The SEH frame only covers the new. Returns this.
/// Original: `WorldClubChamp::WorldClubChamp` (0x929140, world_club_champ.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_world_club_champ(this: usize, year: u32, record: usize) -> usize {
    let l = League(this);
    exe::new_league(l);
    write_usize(this, WORLD_CLUB_CHAMP_VTABLE);
    l.set_year(year as u16 as i16);
    write_usize(this + league::COMPETITION, record);
    write_u8(this + league::CLUB_SIDES, 2);
    write_i32(this + league::UPPER_DIVISION_ID, -1);
    write_i32(this + league::LOWER_DIVISION_ID, -1);
    l.set_year(world_club_champ_first_year(l.year())); // rx10_11: the first odd year from 2003
    l.set_discipline_rule(0xff);
    write_u8(this + league::IMPORTANCE, 0xf);
    if exe::league_load_from_temp_file(l, 1) != 0 {
        return this;
    }
    covered!("rx10_11 new club world championship");
    write_u32(this + league::ACTIVE, 0); // the original writes a dword over ACTIVE and the next three bytes
    l.set_stage_index(stage_index::MAIN);
    l.set_current_stage(0xffff_ffff);
    l.set_stage_count(3);
    l.set_stages(exe::crt_malloc(0xc));
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, l) } else { 0 };
    l.set_comp_stats(s);
    if s == 0 {
        show_error_at(0xad5764, 0x54);
        return this;
    }
    let set_up_rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(FN_WORLDCLUBCHAMP_SET_UP_RULES); // WorldClubChamp::set_up_rules
    set_up_rules(this);
    this
}

/// Comparer for `construct_world_club_champ`: only the original (it allocates and loads), then the plan: the vtable,
/// the record, the first odd year from 2003, the discipline rule 0xff and importance 15; when built, the 3 stages and
/// the statistics.
pub(crate) unsafe extern "thiscall" fn compare_construct_world_club_champ(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_WORLD_CLUB_CHAMP);
    let l = this;
    let loaded = league_will_load_saved_state(record);
    let r = o(this.addr(), year, record);
    let mut ok = r == this.addr() && read_usize(this.addr()) == WORLD_CLUB_CHAMP_VTABLE && l.competition().addr() == record && l.discipline_rule() == 0xff
        && this.importance() == 0xf;
    if !loaded {
        ok = ok && l.year() == world_club_champ_first_year(year as u16 as i16) && (l.comp_stats() == 0 || (l.stage_count() == 3 && l.stages() != 0));
    }
    SCOREBOARD.record(ok, || format!("construct_world_club_champ({:#x}, {}): year {}, vtable {:#x}, stages {}", this.addr(), year as u16 as i16, l.year(), read_usize(this.addr()), l.stage_count()));
    r
}

/// Rule: when the Club World Championship ends, the table and stages are undone, the season goes to the statistics
/// history, the year goes up 2, new hosts are drawn (for it and the Confederations Cup) and the rules are set up
/// again.
///
/// `WorldClubChamp::start_new_season()` (virtual +8), the Oceania Club Championship's mould with its own order:
/// `league::SEASON_CLOSED` = 0, the table freed (`exe::league_free_table`(this, 0)), `league::ROUND_DATES` freed and
/// zeroed, the season archived (`exe::comp_stats_archive_season_and_reset`(stats, 1)), the stages 0..=current (signed,
/// read again on each pass) destroyed (virtual 0 with 1), the year up 2, `league::CURRENT_STAGE` = −1, the hosts
/// redrawn (HostCountry::redraw_world_club_and_confed_hosts 0x5fab70 on [`G_HOST_COUNTRY`], thiscall, ret 0), the dword
/// at `league::ACTIVE` = 0 and the rules (virtual `comp_vtable::SET_UP_RULES`, no box), whose eax it returns.
/// Original: `WorldClubChamp::start_new_season` (0x929d40, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_start_new_season(this: usize) -> u32 {
    let this = League(this);
    let l = this;
    l.set_season_closed(0);
    exe::league_free_table(l, 0);
    if l.round_dates() != 0 {
        exe::crt_free(l.round_dates());
        l.set_round_dates(0);
    }
    if l.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(l.comp_stats(), 1);
    }
    let mut i = 0i32;
    while (l.current_stage() as i32) >= 0 && i <= l.current_stage() as i32 {
        let f = read_usize(l.stages() + i as usize * 4);
        if f != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(f) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(f, 1);
        }
        i += 1;
    }
    covered!("rx10_11 club world championship turnover");
    l.set_year(l.year().wrapping_add(2)); // rx10_11: every two years
    l.set_current_stage(usize::MAX);
    let redraw: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_HOSTCOUNTRY_REDRAW_WORLD_CLUB_AND_CONFED_HOSTS); // HostCountry::redraw_world_club_and_confed_hosts
    redraw(read_usize(G_HOST_COUNTRY));
    this.set_active((0) as usize);
    bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_UP_RULES)
}

/// Comparer for `world_club_champ_start_new_season`: only the original (it frees, draws hosts and rebuilds); the year
/// must go up 2 and the season be open.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WORLD_CLUB_CHAMP_START_NEW_SEASON);
    let l = League(this);
    let year = l.year();
    let r = o(this);
    let ok = l.year() == year.wrapping_add(2) && l.season_closed() == 0 && l.current_stage() as i32 == -1;
    SCOREBOARD.record(ok, || format!("world_club_champ_start_new_season({:#x}): year {} -> {}", this, year, l.year()));
    r
}

/// Rule: the Club World Championship moves on one stage when the current one ends; on reaching stage 2 (after the two
/// group rounds) it builds the knockout; going past the last stage is an error.
///
/// `WorldClubChamp::advance_stage()`: `league::CURRENT_STAGE` ≥ `league::STAGE_COUNT` − 1: the world_club_champ.cpp
/// box at line 0x2df and nothing else; otherwise the stage up one and, at 2, WorldClubChamp::create_knockout_stage
/// (0x92a140, thiscall, ret 0, called directly).
/// Original: `WorldClubChamp::advance_stage` (0x929dd0, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_advance_stage(this: usize) {
    let l = League(this);
    let f = l.current_stage() as i32;
    if f >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0xad5764, 0x2df);
    }
    let f = f + 1;
    l.set_current_stage(f as usize);
    if f == 2 {
        covered!("rx10_11 club world championship knockout");
        let knockout: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_WORLDCLUBCHAMP_CREATE_KNOCKOUT_STAGE); // WorldClubChamp::create_knockout_stage
        knockout(this);
    }
}

/// Comparer for `world_club_champ_advance_stage`: only the original (the knockout allocates and draws), with the plan
/// (`compare_state_league_advance_stage`: the stage up one, or unchanged at the last).
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WORLD_CLUB_CHAMP_ADVANCE_STAGE);
    compare_state_league_advance_stage("world_club_champ_advance_stage", League(this), || o(this))
}

/// Rule: the Club World Championship records: in the group rounds (stage below 2) the club going through gets the
/// record of round 0x96 and the club going out the failed record (weight 0x19 both); in the knockout (stage 2) the
/// winner, the runner-up and the third get the final records.
///
/// `WorldClubChamp::update_staff_records_for_status(club, outcome, stage, _, fixture, final)` (the virtual +0x44).
/// Stage (signed byte) below 2: outcome 6, `european_cup_add_qualified_record`(club, the competition, 0, 0x96, 0x19);
/// 0xfe, `european_cup_add_failed_to_qualify_record`(club, the competition, 0x41c, 0x19); returns 0. Stage 2: outcome 1
/// the winner (Staff_Records 0x86a800), 2 the runner-up (0x86b0b0), 3 the third (0x86b710), each with the fixture and
/// `final`, and 0; any other outcome returns −1 (unlike the Oceania championship). Stage above 2: 0.
/// Original: `WorldClubChamp::update_staff_records_for_status` (0x929c70, world_club_champ.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn world_club_champ_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, final_: u32) -> i32 {
    let this = League(this);
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let comp = this.competition().addr();
    if f < 2 {
        if d == 6 {
            covered!("rx10_12 club world championship group qualified");
            european_cup_add_qualified_record(club, comp, 0, 0x96, 0x19); // rx10_12: round 0x96
        } else if d == 0xfe {
            european_cup_add_failed_to_qualify_record(club, comp, 0x41c, 0x19);
        }
        return 0;
    }
    if f > 2 {
        return 0;
    }
    covered!("rx10_12 club world championship final records");
    match d {
        1 => cup_record_final_result(0x86a800, club, Fixture(game), final_),
        2 => cup_record_final_result(0x86b0b0, club, Fixture(game), final_),
        3 => cup_record_final_result(0x86b710, club, Fixture(game), final_),
        _ => return -1,
    }
    0
}

/// Comparer for `world_club_champ_update_staff_records_for_status`: only the original (the records write the history
/// and may draw), with the plan: −1 only for stage 2 with an outcome other than 1 to 3, else 0.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, final_: u32) -> i32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> i32>(IDX_WORLD_CLUB_CHAMP_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, final_);
    let plan = if stage as u8 as i8 == 2 && !(1..=3).contains(&(outcome as u8)) { -1 } else { 0 };
    SCOREBOARD.record(r == plan, || format!("world_club_champ_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8 as i8, r));
    r
}

/// Rule: the Club World Championship seeds its entrants by their continent's strength, the stronger first; then by
/// their nation's reputation, then by the nation id (lower first) and last by the club's reputation; a club without a
/// nation sorts before one with.
///
/// `compare_entrants_by_continent_strength(&a, &b)` (cdecl, the qsort comparison of WorldClubChamp::draw_first_group):
/// no nation (`club::NATION`) on either side: 0; only a's missing: −1; only b's missing: 1. Otherwise d = the strength
/// of b's continent − a's (the f64 at +0xbe of the `nation::CONTINENT` record, in x87): d > 0.0 (`rdata::F64_0`): 1; d <
/// 0.0: −1; equal: b's nation reputation − a's (`nation::REPUTATION`, words), else a's nation id − b's, else b's club
/// reputation − a's (`club::REPUTATION`, words). The x87 difference keeps the sign of the f64 one (a NaN strength,
/// which the database does not hold, would take the equal path here and −1 in the original).
/// Original: `compare_entrants_by_continent_strength` (0x92b400, world_club_champ.cpp, cdecl).
pub(crate) unsafe extern "C" fn compare_entrants_by_continent_strength(a: *const usize, b: *const usize) -> i32 {
    let (ca, cb) = (*a, *b);
    let (na, nb) = (read_usize(ca + club::NATION), read_usize(cb + club::NATION));
    if na == 0 {
        return if nb == 0 { 0 } else { -1 };
    }
    if nb == 0 {
        return 1;
    }
    let strength = |n: usize| read_f64(read_usize(n + nation::CONTINENT) + 0xbe); // the continent's strength [inference]
    let d = strength(nb) - strength(na);
    let zero = read_f64(rdata::F64_0);
    if d > zero {
        return 1;
    }
    if d < zero {
        return -1;
    }
    let r = read_i16(nb + nation::REPUTATION) as i32 - read_i16(na + nation::REPUTATION) as i32;
    if r != 0 {
        return r;
    }
    let id = (read_u32(na) as i32).wrapping_sub(read_u32(nb) as i32); // rx10_12: the lower nation id first
    if id != 0 {
        return id;
    }
    read_i16(cb + club::REPUTATION) as i32 - read_i16(ca + club::REPUTATION) as i32
}

/// Comparer for `compare_entrants_by_continent_strength`: side by side (it only reads): the same value.
pub(crate) unsafe extern "C" fn compare_compare_entrants_by_continent_strength(a: *const usize, b: *const usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(*const usize, *const usize) -> i32>(IDX_COMPARE_ENTRANTS_BY_CONTINENT_STRENGTH)(a, b);
    let c = compare_entrants_by_continent_strength(a, b);
    SCOREBOARD.record(r == c, || format!("compare_entrants_by_continent_strength({:#x}, {:#x}): original {} copy {}", *a, *b, r, c));
    r
}

/// Rule: the Club World Championship's first group is the top club of each of the four pots of three: the twelve
/// entrants seeded by continent strength (`compare_entrants_by_continent_strength`), the 1st, 4th, 7th and 10th go to
/// the championship's own four-club table, and the group draw news is sent.
///
/// `WorldClubChamp::draw_first_group()`: `league::CLUB_COUNT` = 4; the table (`exe::crt_malloc`(0xec); none: the
/// world_club_champ.cpp box at line 0x220 and 0); the entrant list (+0xee, its count the dword +0xf2) sorted
/// (`exe::crt_qsort`(list, count, 4, 0x92b400)); row r (byte) gets entrant 3r (`exe::league_init_table_row`(this, r,
/// club, 0, 0)); League::send_group_draw_news (`exe::league_send_group_draw_news`). Returns 1.
/// Original: `WorldClubChamp::draw_first_group` (0x929aa0, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_draw_first_group(this: usize) -> u32 {
    let l = League(this);
    l.set_club_count(4);
    let t = exe::crt_malloc(0xec);
    l.set_table(t);
    if t == 0 {
        show_error_at(0xad5764, 0x220);
        return 0;
    }
    covered!("rx10_12 club world championship first group");
    exe::crt_qsort(read_usize(this + 0xee), read_u32(this + 0xf2), 4, 0x92b400usize); // rx10_12: seeded by continent strength
    let mut r: i8 = 0;
    while (r as i16) < l.club_count() {
        exe::league_init_table_row(l, r as u8 as u32, read_usize(read_usize(this + 0xee) + 12 * r as usize), 0, 0);
        r += 1;
    }
    exe::league_send_group_draw_news(l);
    1
}

/// Comparer for `world_club_champ_draw_first_group`: only the original (it allocates and sends news), with the plan:
/// 1 and the four rows hold entrants 0, 3, 6 and 9 of the sorted list.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_draw_first_group(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WORLD_CLUB_CHAMP_DRAW_FIRST_GROUP)(this);
    let l = League(this);
    let list = read_usize(this + 0xee);
    let ok = r == 0 || (l.club_count() == 4 && (0..4).all(|k| read_usize(l.table() + k * league_table_row::SIZE) == read_usize(list + 12 * k)));
    SCOREBOARD.record(ok, || format!("world_club_champ_draw_first_group({:#x}): returned {}", this, r));
    r
}

/// Rule: the Club World Championship's predicted positions: the twelve entrants by reputation, the best first, in
/// places 1, 2, 3, 4, 5, 5, 7, 7, 7, 10, 10, 10; then the entrant order is shuffled.
///
/// The Oceania Club Championship's mould (`oceania_club_champ_set_predicted_positions`): no statistics: the
/// world_club_champ.cpp box at line 0x429; the list (+0xee) sorted by reputation (`predicted_by_reputation_sort`, the
/// count the dword +0xf2), the places written (`predicted_by_reputation_write`) and the list shuffled
/// (`exe::comp_util_shuffle_pointer_array`(list, the count as a word)).
/// Original: `WorldClubChamp::set_predicted_positions` (0x92aba0, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_set_predicted_positions(this: usize) {
    let l = League(this);
    if l.comp_stats() == 0 {
        return show_error_at(0xad5764, 0x429);
    }
    covered!("rx10_13 club world championship predicted");
    predicted_by_reputation_sort(read_usize(this + 0xee), read_u32(this + 0xf2)); // rx10_13: the twelve by reputation
    predicted_by_reputation_write(this, read_usize(this + 0xee), &WORLD_CLUB_CHAMP_POSITIONS);
    exe::comp_util_shuffle_pointer_array(read_usize(this + 0xee), read_i16(this + 0xf2) as u16 as u32);
}

/// Comparer for `world_club_champ_set_predicted_positions`: only the original (it shuffles), with the plan
/// (`predicted_by_reputation_check`) and the same entrants after the shuffle.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WORLD_CLUB_CHAMP_SET_PREDICTED_POSITIONS);
    let list = read_usize(this + 0xee);
    let n = read_i16(this + 0xf2);
    if list == 0 || !(0..=64).contains(&n) {
        return o(this);
    }
    let mut before: Vec<usize> = (0..n as usize).map(|k| read_usize(list + k * 4)).collect();
    o(this);
    let mut after: Vec<usize> = (0..n as usize).map(|k| read_usize(read_usize(this + 0xee) + k * 4)).collect();
    predicted_by_reputation_check("world_club_champ_set_predicted_positions", this, &before, &WORLD_CLUB_CHAMP_POSITIONS);
    before.sort_unstable();
    after.sort_unstable();
    SCOREBOARD.record(before == after, || format!("world_club_champ_set_predicted_positions({:#x}): the shuffled list is not the same", this));
}

/// Rule: the Club World Championship's second and third groups are the second and the third club of each of the four
/// seeding pots (entrants 1, 4, 7, 10 and 2, 5, 8, 11), single round robin, each with its draw news.
///
/// `WorldClubChamp::create_second_and_third_groups()` (SEH frame only for the stages' new). The list
/// (`exe::crt_malloc`(0x10); none: the world_club_champ.cpp box at line 0x302 and 0) with entrants 3k + 1 of the list
/// +0xee; group stage 0 (`world_club_champ_group_stage`); none: the box at line 0x318 and 0 (the list is not freed);
/// otherwise `league::CURRENT_STAGE` = 0 and League::send_group_draw_news on the stage
/// (`exe::league_send_group_draw_news`). Then the same list with entrants 3k + 2 and group stage 1 (box at line 0x332),
/// `league::CURRENT_STAGE` = 1, its news, the list freed and 1. (The first group is the championship's own table:
/// WorldClubChamp::draw_first_group, 0x929aa0.)
/// Original: `WorldClubChamp::create_second_and_third_groups` (0x929e60, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_create_second_and_third_groups(this: usize) -> u32 {
    let l = League(this);
    let list = exe::crt_malloc(0x10);
    if list == 0 {
        show_error_at(0xad5764, 0x302);
        return 0;
    }
    covered!("rx10_14 club world championship other groups");
    for (k, line) in [(0u32, 0x318u32), (1, 0x332)] {
        for pot in 0..4usize {
            write_usize(list + 4 * pot, read_usize(read_usize(this + 0xee) + 4 * (3 * pot + 1 + k as usize))); // rx10_14: the k-th next club of each pot
        }
        let s = world_club_champ_group_stage(this, k, list);
        if s == 0 {
            show_error_at(0xad5764, line);
            return 0;
        }
        l.set_current_stage(k as usize);
        exe::league_send_group_draw_news(s);
    }
    exe::crt_free(list);
    1
}

/// Comparer for `world_club_champ_create_second_and_third_groups`: only the original (it allocates the stages and sends
/// news), with the plan: 1, stage slots 0 and 1 hold four clubs each, entrants 3k + 1 and 3k + 2 of the list (in any
/// order), and the current stage is 1.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_create_second_and_third_groups(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WORLD_CLUB_CHAMP_CREATE_SECOND_AND_THIRD_GROUPS)(this);
    let l = League(this);
    let list = read_usize(this + 0xee);
    let group = |k: usize| -> bool {
        let s = read_usize(l.stages() + 4 * k);
        if s == 0 || League(s).club_count() != 4 {
            return false;
        }
        let mut got: Vec<usize> = (0..4).map(|row| read_usize(League(s).table() + row * league_table_row::SIZE)).collect();
        let mut plan: Vec<usize> = (0..4).map(|pot| read_usize(list + 4 * (3 * pot + 1 + k))).collect();
        got.sort_unstable();
        plan.sort_unstable();
        got == plan
    };
    let ok = r == 0 || (group(0) && group(1) && l.current_stage() as i32 == 1);
    SCOREBOARD.record(ok, || format!("world_club_champ_create_second_and_third_groups({:#x}): returned {}, current {}", this, r, l.current_stage() as i32));
    r
}

/// Rule: the Club World Championship has 12 entrants: two clubs each from Africa, Asia, Europe, North America and
/// South America, one from Oceania and one from the host nation; Europe's second place goes through the UEFA Cup.
///
/// `WorldClubChamp::pick_entrants()`: the size (`WORLD_CLUB_CHAMP_ENTRANT_COUNT`) = 12 and the list
/// (`WORLD_CLUB_CHAMP_ENTRANTS`, `malloc(0x30)`; none: the world_club_champ.cpp box at line 0x3fb and 0). The host
/// nation of this edition (`HostCountry::find_hosts` on `G_HOST_COUNTRY` with the competition's id and the year; none:
/// the box at line 0x402 and a random nation, `utils_random(G_NATION_COUNT)`). Slots 0..10 by continent
/// (`WORLD_CLUB_CHAMP_CONTINENTS`; `pick_entrant(continent, -1, list, slot, -1)`, slot 5 with the UEFA Cup's id
/// instead of -1) and slot 11 the host's (`pick_entrant(-1, host, list, 11, -1)`), each answer stored in its slot.
/// Returns 1.
/// Original: `WorldClubChamp::pick_entrants` (0x92a8b0, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_pick_entrants(this: usize) -> u32 {
    let this = League(this);
    write_u32(this.addr() + WORLD_CLUB_CHAMP_ENTRANT_COUNT, 0xc);
    let list = exe::crt_malloc(0x30);
    write_usize(this.addr() + WORLD_CLUB_CHAMP_ENTRANTS, list);
    if list == 0 {
        show_error_at(0xad5764, 0x3fb);
        return 0;
    }
    let l = this;
    let (mut host, mut second) = (0i32, 0i32);
    if exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_i32(this.competition().addr()) as usize, l.year() as u16 as u32, &mut host, &mut second, 1) == 0 {
        show_error_at(0xad5764, 0x402);
        host = exe::utils_random(read_i32(G_NATION_COUNT));
    }
    covered!("rxf_6 world club championship entrants");
    let pick: unsafe extern "thiscall" fn(usize, i32, i32, usize, u32, i32) -> usize = core::mem::transmute(FN_WORLD_CLUB_CHAMP_PICK_ENTRANT);
    for (slot, &key) in WORLD_CLUB_CHAMP_CONTINENTS.iter().enumerate() {
        let comp = if slot == 5 { read_i32(KEY_CLUB_COMP_UEFA_CUP) } else { -1 }; // rxf_6: Europe's second through the UEFA Cup
        let club = pick(this.addr(), read_i32(key), -1, read_usize(this.addr() + WORLD_CLUB_CHAMP_ENTRANTS), slot as u32, comp);
        write_usize(read_usize(this.addr() + WORLD_CLUB_CHAMP_ENTRANTS) + 4 * slot, club);
    }
    let club = pick(this.addr(), -1, host, read_usize(this.addr() + WORLD_CLUB_CHAMP_ENTRANTS), 0xb, -1);
    write_usize(read_usize(this.addr() + WORLD_CLUB_CHAMP_ENTRANTS) + 4 * 0xb, club);
    1
}

/// Comparer for `world_club_champ_pick_entrants`: it allocates and draws, so only the original runs, with the plan: on 1
/// the size is 12 and the list exists.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_pick_entrants(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WORLD_CLUB_CHAMP_PICK_ENTRANTS)(this);
    if r == 1 {
        let ok = read_u32(this + WORLD_CLUB_CHAMP_ENTRANT_COUNT) == 0xc && read_usize(this + WORLD_CLUB_CHAMP_ENTRANTS) != 0;
        SCOREBOARD.record(ok, || format!("world_club_champ_pick_entrants({:#x}): size {} list {:#x}", this, read_u32(this + WORLD_CLUB_CHAMP_ENTRANT_COUNT), read_usize(this + WORLD_CLUB_CHAMP_ENTRANTS)));
    }
    r
}

/// Rule: a continent's Club World Championship entrant is the winner of its club championship (the runner-up when the
/// winner is already in), when the continent has a selected nation or it is 2001; otherwise a random club of the
/// continent with high reputation. The host's entrant is its first league division's champion (then the second and the
/// third placed when already in), when that league is selected or it is 2001; otherwise a random club of the nation.
///
/// `WorldClubChamp::pick_entrant(continent, nation, list, count, club comp)`. With a continent (not -1): the
/// competition is the cup of the league table record (`G_LEAGUE_TABLE`) whose continent is that one and whose nation
/// is 0; none or no cup, Asia's Super Cup, Oceania's Club Championship or the CONCACAF Champions' Cup for those three;
/// a `club comp` other than -1 replaces it. With a competition, and the continent has a selected nation
/// (`exe::key_nation_continent_has_selected_nation`) or the year (+0x40) is 2001: its latest winner
/// (`exe::comp_util_get_latest_placed_club` place 0, place 1 when already listed); a club (not 0) not in the list is
/// the answer. Otherwise `world_club_champ_random_entrant` of the continent's clubs (at most 2000, the error line
/// 0x4fc). With continent -1, the nation's league table record: its first division that is a league division
/// (`exe::comp_util_is_league_division`); with it, and the division's nation selected (+0x11c) or 2001: places 0, 1
/// and 2 in turn; the club not in the list is the answer (a 0 club too). Otherwise the random entrant of the nation's
/// clubs (at most 1000, the error line 0x556).
///
/// Defects of the original: the nation's random search has no reputation floor, so a host nation with fewer than 6
/// clubs makes it loop forever (the 16-bit threshold wraps around); the host's champion is not checked for 0. The copy
/// does the same.
/// Original: `WorldClubChamp::pick_entrant` (0x92ae60, world_club_champ.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn world_club_champ_pick_entrant(this: usize, continent: i32, nation: i32, list: usize, count: u32, club_comp: i32) -> usize {
    let count = count as i16;
    if continent != -1 {
        covered!("rxg_3 continental entrant");
        let mut comp = 0usize;
        let mut record = G_LEAGUE_TABLE;
        while record < LEAGUE_TABLE_END {
            let c = read_usize(record + 4); // the record's continent
            if c != 0 && read_i32(c) == continent && read_usize(record) == 0 {
                comp = read_usize(record + 0x1e); // the continent's club championship
                break;
            }
            record += LEAGUE_TABLE_RECORD;
        }
        if comp == 0 {
            for (key, cup) in [(KEY_CONTINENT_ASIA, KEY_CLUB_COMP_ASIAN_SUPER_CUP), (KEY_CONTINENT_OCEANIA, KEY_CLUB_COMP_OCEANIA_CLUB_CHAMPIONSHIP), (KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_CONCACAF_CHAMPIONS_CUP)] {
                if continent == read_i32(key) {
                    comp = world_club_comp_record(read_i32(cup));
                    break;
                }
            }
        }
        if club_comp != -1 {
            comp = world_club_comp_record(club_comp);
        }
        if comp != 0 {
            let selected = exe::key_nation_continent_has_selected_nation(read_usize(G_CONTINENT_TABLE).wrapping_add((continent as usize).wrapping_mul(0xc6))) != 0;
            if selected || read_u16(this + 0x40) == 2001 { // +0x40: the season year
                let mut club = exe::comp_util_get_latest_placed_club(comp, 0);
                if club != 0 {
                    if world_club_champ_listed(list, count, club) {
                        club = exe::comp_util_get_latest_placed_club(comp, 1); // the runner-up
                    }
                    if !world_club_champ_listed(list, count, club) {
                        return club;
                    }
                }
            }
        }
        let belongs = |club: Club| {
            let n = club.nation();
            !n.is_null() && n.continent() != 0 && read_i32(n.continent()) == continent
        };
        return world_club_champ_random_entrant(list, count, &belongs, 2000, true, 0x4fc);
    }
    covered!("rxg_3 host entrant");
    let mut record = G_LEAGUE_TABLE;
    while record < LEAGUE_TABLE_END {
        let n = read_usize(record);
        if n != 0 && read_i32(n) == nation {
            break;
        }
        record += LEAGUE_TABLE_RECORD;
    }
    if record < LEAGUE_TABLE_END {
        let divisions = read_i32(record + 0xc);
        let mut k: i16 = 0;
        while (k as i32) < divisions {
            let entry = read_usize(read_usize(record + 0x10) + 4 * k as usize);
            if exe::comp_util_is_league_division(read_i32(read_usize(entry + 4))) != 0 {
                let comp = read_usize(read_usize(read_usize(record + 0x10) + 4 * k as usize) + 4);
                if comp != 0 && (Nation(read_usize(comp + competition::NATION)).league_selected() != 0 || read_u16(this + 0x40) == 2001) {
                    let club = world_club_champ_placed_club(comp, list, count, &[0, 1, 2]);
                    if !world_club_champ_listed(list, count, club) {
                        return club;
                    }
                }
                break;
            }
            k += 1;
        }
    }
    let belongs = |club: Club| !club.nation().is_null() && read_i32(club.nation().addr()) == nation;
    world_club_champ_random_entrant(list, count, &belongs, 1000, false, 0x556)
}

/// Comparer for `world_club_champ_pick_entrant`: the original only, with the plan: the answer is a club of the table.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_pick_entrant(this: usize, continent: i32, nation: i32, list: usize, count: u32, club_comp: i32) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, i32, i32, usize, u32, i32) -> usize>(IDX_WORLD_CLUB_CHAMP_PICK_ENTRANT)(this, continent, nation, list, count, club_comp);
    let first = read_usize(G_CLUB_TABLE);
    let ok = r >= first && (r - first) % club::SIZE == 0 && (r - first) / club::SIZE < read_u32(G_CLUB_COUNT) as usize;
    SCOREBOARD.record(ok, || format!("world_club_champ_pick_entrant({}, {}, count {}): {:#x} is not a club", continent, nation, count, r));
    r
}

/// Rule: the three group winners and the best runner-up (the three runners-up ranked in a table of their own) go to a
/// four-club knockout stage; every other club gets 2,500,000 as it goes out.
///
/// `WorldClubChamp::create_knockout_stage()`: the list of 4 (`exe::crt_malloc`(0x10); none: the "Error" box at line
/// 0x354 and nothing else) with the winners of the championship's own table and of its two group stages; a scratch
/// League_Stage of 3 (`FN_LEAGUE_STAGE_LEAGUE_STAGE` with this, 3, no list, the competition, the win and draw points,
/// the tie-breaks, the promoted count, the year, stage -2, flags 2) whose table rows take the three runners-up's rows
/// (0x3b bytes, its head-to-head and position history pointers cleared), sorted (`exe::league_sort_table`); its first is the fourth
/// entrant and the scratch stage is deleted (its vtable's first slot with 1). Then the cup's rounds
/// (`comp_vtable::CREATE_SCHEDULE` with 2) and a Cup_Stage of 4 (`FN_CUP_STAGE_CUP_STAGE`: the list, the rounds, the
/// competition, the table, the year, 2, 2, the id, 0x14) into stage 2; the rounds and the list freed. No stage: the
/// box at line 0x387. Otherwise the first round set up (`exe::cup_set_up_round`), `league::CURRENT_STAGE` = 2 and the
/// prize (`world_club_champ_pay_knockout_prize`) for the third and the fourth of the three groups and for the
/// runners-up other than the fourth entrant.
///
/// Defects of the original: the fourth entrant is read from the list after it is freed (the copy reads it before);
/// a failed `new` of the scratch stage writes through a null pointer.
/// Original: `WorldClubChamp::create_knockout_stage` (0x92a140, world_club_champ.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn world_club_champ_create_knockout_stage(this: usize) {
    let this = League(this);
    let l = this;
    let list = exe::crt_malloc(0x10);
    if list == 0 {
        show_error_at(WORLD_CLUB_CHAMP_SOURCE, 0x354);
        return;
    }
    covered!("rxg_3 club world championship knockout stage");
    // the three group tables: the championship's own and its stages 0 and 1
    let tables = [l.table(), read_usize(read_usize(l.stages()) + league::TABLE), read_usize(read_usize(l.stages() + 4) + league::TABLE)];
    for (k, &t) in tables.iter().enumerate() {
        write_usize(list + 4 * k, read_usize(t)); // the group winner
    }
    let e = exe::crt_operator_new(0xee);
    let runners_up = League(if e != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(e, this.addr(), 3, 0, 0, l.competition().addr(), 0, 0, l.win_points() as u32, l.draw_points() as u32, 0,
            this.addr() + league::TIEBREAKS, this.addr() + league::PROMOTED_COUNT, l.year() as u16 as u32, -2i32 as u32, 0, 0, 1, 0, 2, -1, 0, 2)
    } else {
        0
    });
    for (k, &t) in tables.iter().enumerate() {
        let row = runners_up.table() + k * league_table_row::SIZE;
        for b in 0..league_table_row::SIZE {
            write_u8(row + b, read_u8(t + league_table_row::SIZE + b)); // the group's second row
        }
        // the original clears [table + (k-1)*0x3b + 0x44] and [.. + 0x40] (0x92a2da, 0x92a2e7): this row's +9 and +5, so
        // that deleting the scratch stage frees nothing of the groups' tables (read as this row's +0x44/+0x40, the copy
        // freed the groups' pointers and crashed the heap at the next turnover, 2004-170)
        write_u32(row + league_table_row::POSITION_HISTORY, 0);
        write_u32(row + league_table_row::H2H_ENTRIES, 0);
    }
    exe::league_sort_table(runners_up, 0usize);
    let best_second = read_usize(runners_up.table());
    write_usize(list + 0xc, best_second);
    if !runners_up.is_null() {
        let delete: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(read_usize(read_usize(runners_up.addr())));
        delete(runners_up.addr(), 1);
    }
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut id) = (0i16, 0i16);
    let table = schedule(this.addr(), 2, &mut rounds, &mut id, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this.addr(), 4, list, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 2, 2, id as u16 as u32, 0x14, 0, 0, 0, core::ptr::null())
    } else {
        0
    };
    write_usize(l.stages() + 8, stage);
    exe::crt_free(table);
    exe::crt_free(list);
    if read_usize(l.stages() + 8) == 0 {
        show_error_at(WORLD_CLUB_CHAMP_SOURCE, 0x387);
        return;
    }
    exe::cup_set_up_round(read_usize(l.stages() + 8), 0);
    this.set_current_stage((2) as usize);
    let tables = [l.table(), read_usize(read_usize(l.stages()) + league::TABLE), read_usize(read_usize(l.stages() + 4) + league::TABLE)];
    for &t in &tables {
        world_club_champ_pay_knockout_prize(read_usize(t + 2 * league_table_row::SIZE)); // third
        world_club_champ_pay_knockout_prize(read_usize(t + 3 * league_table_row::SIZE)); // fourth
    }
    for &t in &tables {
        let second = read_usize(t + league_table_row::SIZE);
        if best_second != second {
            world_club_champ_pay_knockout_prize(second); // rxg_3: a runner-up that goes out
        }
    }
}

/// Comparer for `world_club_champ_create_knockout_stage`: it allocates, builds the stage and pays: the original only,
/// with the plan: with a stage 2, the current stage is 2.
pub(crate) unsafe extern "thiscall" fn compare_world_club_champ_create_knockout_stage(this: usize) {
    let this = League(this);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WORLD_CLUB_CHAMP_CREATE_KNOCKOUT_STAGE)(this.addr());
    let stage = read_usize(this.stages() + 8);
    SCOREBOARD.record(stage == 0 || (this.current_stage() as i32) == 2, || format!("world_club_champ_create_knockout_stage({:#x}): stage {:#x}, current {}", this.addr(), stage, (this.current_stage() as i32)));
}

/// The first edition year of the Club World Championship from `year` on: the first odd year that is 2003 or later
/// (signed words).
pub(crate) fn world_club_champ_first_year(mut year: i16) -> i16 {
    while year % 2 == 0 || year < 0x7d3 {
        year = year.wrapping_add(1);
    }
    year
}

/// Builds group stage `k` (0 or 1) of the Club World Championship from the four clubs in `list`: the round table
/// (virtual `comp_vtable::CREATE_SCHEDULE`(k, &rounds, &extra, 0)), a League_Stage (`exe::crt_operator_new`(0xee);
/// League_Stage::League_Stage: the championship, 4, the list, 1 leg, the competition, the round table and its rounds,
/// the win, draw and category bytes, the tie-breaks, the places (`league::PROMOTED_COUNT`), the year, stage k, the
/// extra as its label, the importance, 2, 0, the rule bits `league::LEAGUE_FLAGS`, −1, 0 and 2) into stage slot k, and
/// the round table freed. Returns the stage (0 when none).
pub(crate) unsafe fn world_club_champ_group_stage(this: usize, k: u32, list: usize) -> usize {
    let this = League(this);
    let l = this;
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this.addr(), k, &mut rounds, &mut extra, 0);
    let e = exe::crt_operator_new(0xee);
    let s = if e != 0 {
        let ctor: LeagueStageCtorFn = core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        ctor(e, this.addr(), 4, list, 1, l.competition().addr(), table, rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32, l.match_category() as u32,
            this.addr() + league::TIEBREAKS, this.addr() + league::PROMOTED_COUNT, l.year() as u16 as u32, k, extra as u16 as u32, l.importance() as u32, 2, 0,
            l.league_flags() as u16 as u32, -1, 0, 2)
    } else {
        0
    };
    write_usize(l.stages() + 4 * k as usize, s);
    exe::crt_free(table);
    s
}

/// The competition record of a club competition id (`G_CLUB_COMP_TABLE`, 0x6b bytes each).
pub(crate) unsafe fn world_club_comp_record(id: i32) -> usize {
    read_usize(G_CLUB_COMP_TABLE).wrapping_add((id as usize).wrapping_mul(0x6b))
}

/// Whether `club` is among the first `count` entries of `list` (a signed word count, as the original's loops).
pub(crate) unsafe fn world_club_champ_listed(list: usize, count: i16, club: usize) -> bool {
    (0..count.max(0) as usize).any(|k| read_usize(list + 4 * k) == club)
}

/// The latest placed club of `comp` (`exe::comp_util_get_latest_placed_club`) at `place`, moving to the next place
/// when it is already in the list, for each of `places` in turn.
pub(crate) unsafe fn world_club_champ_placed_club(comp: usize, list: usize, count: i16, places: &[u32]) -> usize {
    let mut club = exe::comp_util_get_latest_placed_club(comp, places[0]);
    for &place in &places[1..] {
        if world_club_champ_listed(list, count, club) {
            club = exe::comp_util_get_latest_placed_club(comp, place);
        }
    }
    club
}

/// A random entrant: the clubs (of the first club count − 2 × nation count) that `belongs` accepts with reputation at
/// least 5000, then 3500, 2000... (1500 lower each pass) until there are 6 (at most `cap`; the continent's search
/// stops below -2000, the nation's does not), shuffled at the top (`exe::comp_util_sort_and_shuffle_top_clubs`, the
/// first 4 or fewer); the first not yet in the list. None: the "Error" box at `line` and a random club of all.
pub(crate) unsafe fn world_club_champ_random_entrant(list: usize, count: i16, belongs: &dyn Fn(Club) -> bool, cap: i16, floor: bool, line: u32) -> usize {
    let mut candidates: Vec<usize> = Vec::with_capacity(cap as usize);
    let clubs = read_i32(G_CLUB_COUNT).wrapping_sub(2 * read_i32(G_NATION_COUNT));
    let mut threshold: i16 = 5000;
    loop {
        if floor && threshold <= -2000 {
            break;
        }
        candidates.clear();
        for k in 0..clubs.max(0) as isize {
            let club = club_at(k);
            if belongs(club) && club.reputation() >= threshold {
                candidates.push(club.addr());
                if candidates.len() >= cap as usize {
                    break;
                }
            }
        }
        threshold = threshold.wrapping_sub(1500); // rxg_3: the next reputation band
        if candidates.len() >= 6 {
            break;
        }
    }
    let n = candidates.len() as u32;
    exe::comp_util_sort_and_shuffle_top_clubs(candidates.as_mut_ptr() as usize, n, n.min(4));
    if let Some(&club) = candidates.iter().find(|&&c| !world_club_champ_listed(list, count, c)) {
        return club;
    }
    show_error_at(WORLD_CLUB_CHAMP_SOURCE, line);
    club_at(exe::utils_random(clubs) as isize).addr()
}

/// The prize of a club knocked out of the Club World Championship: 2,500,000 to its finances (`exe::
/// financetable_get_club_finance` on `G_FINANCE_TABLE`, asked twice as the original does; none, nothing).
pub(crate) unsafe fn world_club_champ_pay_knockout_prize(club: usize) {
    if exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), club) != 0 {
        exe::finance_add_prize_money(exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), club), 2_500_000);
    }
}

/// The Club World Championship's vtable.
pub(crate) const WORLD_CLUB_CHAMP_VTABLE: usize = 0x97119c;

/// The predicted positions of the twelve Club World Championship entrants, by reputation.
pub(crate) const WORLD_CLUB_CHAMP_POSITIONS: [u32; 12] = [1, 2, 3, 4, 5, 5, 7, 7, 7, 10, 10, 10];

/// The Club World Championship's drawn entrant list (+0xee, 12 club pointers) and its size (+0xf2), as
/// `world_club_champ_update_for_date` frees them after the draw.
pub(crate) const WORLD_CLUB_CHAMP_ENTRANTS: usize = 0xee;

pub(crate) const WORLD_CLUB_CHAMP_ENTRANT_COUNT: usize = 0xf2;

/// `WorldClubChamp::pick_entrant(continent, nation, list, slot, club comp)` (0x92ae60, thiscall, ret 0x14).
pub(crate) const FN_WORLD_CLUB_CHAMP_PICK_ENTRANT: usize = 0x92ae60;

/// The continent key of each of the first 11 entrants: two from Africa, two from Asia, two from Europe (the second
/// one passing the UEFA Cup), two from North America, one from Oceania and two from South America.
pub(crate) const WORLD_CLUB_CHAMP_CONTINENTS: [usize; 11] = [
    KEY_CONTINENT_AFRICA, KEY_CONTINENT_AFRICA, KEY_CONTINENT_ASIA, KEY_CONTINENT_ASIA, KEY_CONTINENT_EUROPE,
    KEY_CONTINENT_EUROPE, KEY_CONTINENT_NORTH_AMERICA, KEY_CONTINENT_NORTH_AMERICA, KEY_CONTINENT_OCEANIA,
    KEY_CONTINENT_SOUTH_AMERICA, KEY_CONTINENT_SOUTH_AMERICA,
];

/// world_club_champ.cpp (the error boxes).
pub(crate) const WORLD_CLUB_CHAMP_SOURCE: usize = 0xad5764;

/// The league table's records (`G_LEAGUE_TABLE`, 0x48 bytes each, up to 0xb64738): +0 the nation, +4 the continent,
/// +0xc the division count, +0x10 the division array (+4 of each the division's competition), +0x1e the cup.
pub(crate) const LEAGUE_TABLE_RECORD: usize = 0x48;

pub(crate) const LEAGUE_TABLE_END: usize = 0xb64738;
