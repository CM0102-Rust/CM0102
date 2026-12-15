use super::*;

/// rule: the season honours of the Asian Cup (winner, runner-up, third) are those of its knockout, the third stage
///
/// A tail call: the stage `.stages()`[2] (the knockout) does its own `comp_vtable::RECORD_SEASON_HONOURS` (thiscall,
/// ret 0).
/// Original: `AsiaNations::record_season_honours` (0x40f590, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_record_season_honours(this: usize) {
    let this = League(this);
    covered!("cqz_9 asian cup honours");
    let stage = read_usize(this.stages() + 8); // cqz9: the knockout is the third stage
    let h: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(stage) + comp_vtable::RECORD_SEASON_HONOURS));
    h(stage);
}

pub(crate) unsafe extern "thiscall" fn compare_asia_nations_record_season_honours(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ASIA_NATIONS_RECORD_SEASON_HONOURS)(this)
}

/// rule: the Asian Cup groups are single round robin, 3/1 points, tiebreak 1, 2, 3, two qualifiers per group, national
/// teams, category 10, 7 substitutes and 3 changes; the draw date is 5 of month 5 of the cup year on weekday 5,
/// `.next_draw_year_offset()` 0; then the stage −1 round table (virtual +0x3c).
///
/// Writes the rule bytes and words of `AFRICAN_NATIONS_RULE_FIELDS` (the same values as the African Nations Cup:
/// `+0x43` 2, `+0xc6` 2, `+0xbe` 2, win 3, `+0xc7` 3, `+0x4a` 3, `+0x3c` 1, `+0xc3` 1, category 0xa, `+0xc5` 1,
/// `+0xbf`..`+0xc1` 0, `+0x49` 7), Date::Date(5, 5, year, 5) (0x549f70: lea ecx, local; 4 pushes -> thiscall, ret 0x10;
/// the year pushed with garbage in the high 16 bits, read as a word) into `.next_draw_day()`, `.next_draw_year_offset()`
/// 0 and the round table of stage −1 (virtual +0x3c: push 0; push &+0x3a; push &+0xa9; push −1 -> thiscall, ret 0x10)
/// into `.round_dates()` (`finish_rules_setup`). Returns 1. The SEH frame only covers the local date (no destructor).
/// Original: `AsiaNations::set_up_rules` (0x40f4c0, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_set_up_rules(this: usize) -> u32 {
    covered!("cqz_1 asian cup rules");
    let win = 3; // cqz1: the win in the Asian Cup groups
    goldcup_write_rule_fields(this, &AFRICAN_NATIONS_RULE_FIELDS, win);
    let month = 5; // cqz1: the month of the Asian Cup draw date
    let word = competition_date_word(League(this), 5, month, 0, 5);
    finish_rules_setup(League(this), word, 0)
}

/// Comparer for `asia_nations_set_up_rules`: original only (virtual +0x3c allocates the round table), then the fields,
/// the date and the return value are checked (`check_set_up_rules`).
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ASIA_NATIONS_SET_UP_RULES);
    check_set_up_rules("asia_nations_set_up_rules", this, &AFRICAN_NATIONS_RULE_FIELDS, (5, 5, 0, 5), 0, || o(this))
}

/// The Asian Cup at career creation: the edition is the game's year moved to the next year of the four-year cycle from
/// 1996 (1996, 2000, 2004...: in a 2001 game, 2004); vtable 0x967614, 3 stages, the rules AsiaNations::set_up_rules
/// (0x40f4c0) and the error boxes of lines 0x53 and 0x5a of asia_nations.cpp (`build_nations_tournament`: League::League,
/// the record, `club_sides` 4, no upper or lower division, discipline rule 0, importance 0xf; the saved state if it
/// loads; otherwise `league_flags` 0x28, inactive, the main stage, the stage vector, the rules and the statistics).
/// Original: `AsiaNations::AsiaNations` (0x40e860, asia_nations.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_asia_nations(this: usize, year: u32, record: usize) -> usize {
    covered!("cqz_3 asian cup");
    let edition = four_year_edition(year as i16, 0x7cc); // cqz3: the Asian Cup of the four-year cycle from 1996
    build_nations_tournament(League(this), edition, record, 0x967614, 3, 0x40f4c0, 0x987ba0, (0x53, 0x5a))
}

/// Comparer for `construct_asia_nations`: only the original runs (it allocates the stages and the statistics), then the
/// plan (`compare_nations_tournament_ctor`: this, vtable, record, edition year and importance).
pub(crate) unsafe extern "thiscall" fn compare_construct_asia_nations(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ASIA_NATIONS);
    compare_nations_tournament_ctor("construct_asia_nations", League(this), record, 0x967614, four_year_edition(year as i16, 0x7cc), || o(this, year, record))
}

/// rule: on the draw day of the Asian Cup (5 June of the cup year: day 5 of month 5, months from 0) the finalists are drawn into three groups, group A
/// gets its table and fixtures and the other two groups their stages (`nations_tournament_day`)
/// Original: `AsiaNations::update_for_date` (0x410170, asia_nations.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn asia_nations_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    covered!("cqz_5 asian cup day");
    nations_tournament_day(League(this), today, full, &ASIA_NATIONS_DAY)
}

/// Comparer for `asia_nations_update_for_date` (original only, then the plan on the draw day).
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_ASIA_NATIONS_UPDATE_FOR_DATE);
    compare_nations_tournament_day("asia_nations_update_for_date", League(this), today, full, &ASIA_NATIONS_DAY, || o(this, today, full))
}

/// rule: the Asian Cup has three groups (stages −1 to 1, ids 0x41f to 0x421) of three rounds on 13, 16 and 19 October,
/// each with the group's fixed matches; the knockout (stage 2) in single matches: quarter-finals on 23/10 (draw 21/10),
/// semi-finals on 26/10, third place and final on 29/10; stages from 3 on have no table (0).
///
/// Built from the original with the round-table machine of the Copa América (`GoldcupScheduleOp`, `build_phase_table`):
/// each operation is a call of the original (league_round_set_date 0x68a160, league_round_set_match_slot 0x68a1c0,
/// cup_set_round_draw_date 0x521e60, cup_set_round_match_date 0x521eb0, cup_set_round_match_day 0x521f10: pushes; add esp
/// -> cdecl) or a byte/word/dword written into the table, in the original's order (months from 0 = January); the outputs
/// (`rounds`, `extra` always written, `league` only when not null), the size of the table and the error-box line when
/// out of memory are per stage (signed byte), every stage −128..127 checked against the original by emulation.
/// Original: `AsiaNations::create_schedule` (0x40eb00, asia_nations.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn asia_nations_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    build_phase_table(League(this), asia_nations_phase(stage), rounds, extra, league, 0x987ba0)
}

/// Comparer for `asia_nations_create_schedule`: side by side (`compare_phase_table`: the outputs and the bytes written to the two tables).
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_ASIA_NATIONS_CREATE_SCHEDULE);
    compare_phase_table("asia_nations_create_schedule", stage, asia_nations_phase(stage), rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| asia_nations_create_schedule(this, stage, r, e, l))
}

/// The edition year of a tournament held every four years: from `start`, goes up one year at a time while the remainder
/// of (year − `base`) by 4 is not 0 (signed, as the original's `and 0x80000003` with its sign adjustment).
pub(crate) fn four_year_edition(start: i16, base: i32) -> i16 {
    let mut year = start;
    while (year as i32 - base) % 4 != 0 {
        year = year.wrapping_add(1);
    }
    year
}

/// The day of a national-team tournament with a draw, groups and knockout (the virtual `comp_vtable::UPDATE_FOR_DATE`;
/// the SEH frame only covers the local dates).
///
/// With `light_day_first` and no `full`, only the league day (`League::update_for_date`(this, today, 0): 2 pushes; mov
/// ecx -> thiscall, ret 8). Otherwise the draw date (`oceania_nations_draw_date`: 0x549ef0 on `.next_draw_day()` and
/// `.next_draw_year_offset()` + `.year()`): before it (today's year lower, unsigned; or the same year and today's day
/// lower, signed) returns 0 without the league day. On the draw day, inactive (`league::ACTIVE` 0) and, with
/// `draw_needs_light_day`, only without `full`: the draw, the predicted positions (the virtual
/// `comp_vtable::SET_PREDICTED_POSITIONS`, thiscall, ret 0), the first group table (0: the box of `rows[0]` and 0), the
/// fixtures (`exe::league_create_fixtures`; 0: the box of `rows[1]` and 0), the sorted table (`exe::league_sort_table`
/// (this, 0): push 0 -> thiscall, ret 4; 0: the box of `rows[2]` and 0), the other group stages, the entrant list
/// +0xee freed (`exe::crt_free`: push; add esp -> cdecl) and zeroed, its count +0xf2 zeroed and `league::ACTIVE` = 1.
/// Then the league day with `full`, whose return value (al; the callers read the byte) it passes on.
pub(crate) unsafe fn nations_tournament_day(this: League, today: usize, full: u32, plan: &NationsDayPlan) -> u32 {
    // the full eax is passed on (the exe:: wrapper reads only the byte)
    if plan.light_day_first && full == 0 {
        return exe::league_update_for_date(this, today, 0) as u32;
    }
    let (day, year) = oceania_nations_draw_date(this);
    let (today_day, today_year) = (read_u16(today), read_u16(today + 2));
    // simplification: on the returns before the draw and on the errors the original returns only al (0); the caller reads the byte
    if today_year < year || (today_year == year && (today_day as i16) < day as i16) {
        return 0;
    }
    if today_year == year && today_day == day && this.active() == 0 && (!plan.draw_needs_light_day || full == 0) {
        let draw: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(plan.draw);
        let group_table: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(plan.group_table);
        draw(this.addr());
        let predicted: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_PREDICTED_POSITIONS));
        predicted(this.addr());
        if group_table(this.addr()) == 0 {
            show_error_at(plan.file, plan.rows[0]);
            return 0;
        }
        if exe::league_create_fixtures(this) == 0 {
            show_error_at(plan.file, plan.rows[1]);
            return 0;
        }
        if exe::league_sort_table(this, 0) == 0 {
            show_error_at(plan.file, plan.rows[2]);
            return 0;
        }
        match plan.group_stages {
            Some(n) => {
                let stage: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(plan.group_stage);
                for k in 0..n {
                    stage(this.addr(), k);
                }
            }
            None => {
                let stage: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(plan.group_stage);
                stage(this.addr());
            }
        }
        exe::crt_free(read_usize(this.addr() + nations_tournament::DRAWN_CLUBS));
        write_u32(this.addr() + nations_tournament::DRAWN_CLUBS, 0);
        if plan.count_as_dword {
            write_u32(this.addr() + nations_tournament::DRAWN_CLUB_COUNT, 0);
        } else {
            write_u16(this.addr() + nations_tournament::DRAWN_CLUB_COUNT, 0);
        }
        this.set_active(1);
    }
    exe::league_update_for_date(this, today, full) as u32
}

/// Shared comparer: the draw, the tables, the fixtures and the league day cannot run twice, so only the original runs;
/// on the draw day (the copy's condition) the plan: `league::ACTIVE` = 1, the list +0xee and its count zeroed, the
/// first group table and the first group stage created.
pub(crate) unsafe fn compare_nations_tournament_day(name: &str, this: League, today: usize, full: u32, plan: &NationsDayPlan, o: impl FnOnce() -> u32) -> u32 {
    let draws = !(plan.light_day_first && full == 0) && this.active() == 0 && (!plan.draw_needs_light_day || full == 0) && {
        let (day, year) = oceania_nations_draw_date(this);
        read_u16(today) == day && read_u16(today + 2) == year
    };
    let r = o();
    if draws {
        let stages = this.stages();
        let count = if plan.count_as_dword { read_u32(this.addr() + nations_tournament::DRAWN_CLUB_COUNT) } else { read_u16(this.addr() + nations_tournament::DRAWN_CLUB_COUNT) as u32 };
        let ok = this.active() == 1 && read_usize(this.addr() + nations_tournament::DRAWN_CLUBS) == 0 && count == 0 && this.table() != 0 && stages != 0 && read_usize(stages) != 0;
        SCOREBOARD.record(ok, || format!("{}({:#x}): the draw did not build the groups (+0x45 {})", name, this.addr(), this.active()));
    }
    r
}

/// The round table of stage `stage` (signed byte) of cqz_6 asian cup round table, or none.
pub(crate) fn asia_nations_phase(stage: u32) -> Option<GoldcupStagePlan> {
    let f = stage as u8 as i8;
    match f {
        -128..=-2 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: (f as i16).wrapping_add(0x420), extra_check: false, size: 0xc3, row: 0x99,
            ops: &ASIA_NATIONS_OPS_1, ops2: &[], name: "cqz_6 asian cup round table" }),
        -1 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: 0x41f, extra_check: false, size: 0xc3, row: 0x99,
            ops: &ASIA_NATIONS_OPS_2, ops2: &[], name: "cqz_6 asian cup round table" }),
        0 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: 0x420, extra_check: false, size: 0xc3, row: 0x99,
            ops: &ASIA_NATIONS_OPS_3, ops2: &[], name: "cqz_6 asian cup round table" }),
        1 => Some(GoldcupStagePlan { league: 1, rounds: 3, extra: 0x421, extra_check: false, size: 0xc3, row: 0x99,
            ops: &ASIA_NATIONS_OPS_4, ops2: &[], name: "cqz_6 asian cup round table" }),
        2 => Some(GoldcupStagePlan { league: 0, rounds: 4, extra: 0, extra_check: false, size: 0x1a0, row: 0xd3,
            ops: &ASIA_NATIONS_OPS_5, ops2: &[], name: "cqz_6 asian cup round table" }),
        3..=127 => None,
    }
}

/// Shared comparer of the three constructors. They allocate the stages and the statistics, so they cannot run twice:
/// only the original runs, then the plan is checked: it returns this, the vtable, the record at +4
/// (`league::COMPETITION`), the edition year and `importance` 0xf.
pub(crate) unsafe fn compare_nations_tournament_ctor(name: &str, this: League, record: usize, vtable: usize, year: i16, o: impl FnOnce() -> usize) -> usize {
    let r = o();
    let read = this.year();
    let ok = r == this.addr() && read_usize(this.addr()) == vtable && this.competition().addr() == record && built_year_ok(read as u16, year as u16) && this.importance() == 0xf;
    SCOREBOARD.record(ok, || format!("{}({:#x}): year {} expected {}, vtable {:#x}", name, this.addr(), read, year, read_usize(this.addr())));
    r
}

/// The Asian Cup day: the draw of the finalists (AsiaNations::select_and_draw_teams 0x40fdf0), group A's table
/// (AsiaNations::create_group_table 0x40f3d0) and the stages of the two other groups (AsiaNations::create_group_stage
/// 0x40f8a0 with 0 and 1); the boxes of lines 0x3dd, 0x3e3 and 0x3ea of asia_nations.cpp; the count +0xf2 zeroed as a
/// word; without `full`, the league day at once.
pub(crate) const ASIA_NATIONS_DAY: NationsDayPlan = NationsDayPlan { light_day_first: true, draw_needs_light_day: false, draw: 0x40fdf0, group_table: 0x40f3d0,
    file: 0x987ba0, rows: [0x3dd, 0x3e3, 0x3ea], group_stage: 0x40f8a0, group_stages: Some(2), count_as_dword: false };

/// cqz_6 asian cup round table, the operations of round table 1 (from the original, in order).
pub(crate) const ASIA_NATIONS_OPS_1: [GoldcupScheduleOp; 6] = [
    Cqp12D(0, 0xd, 9, 0, 4, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0x10, 9, 0, 0, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 9, 0, 3, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
];

/// cqz_6 asian cup round table, the operations of round table 2 (from the original, in order).
pub(crate) const ASIA_NATIONS_OPS_2: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 0xd, 9, 0, 4, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0x10, 9, 0, 0, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 9, 0, 3, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
    Cqp12L(0, 0, 3, 1, 3, 4), Cqp12L(0, 1, 3, 2, 3, 0x40), Cqp12L(1, 0, 6, 1, 3, 4), Cqp12L(1, 1, 6, 2, 3, 0x40),
    Cqp12L(2, 0, 2, 1, 3, 4), Cqp12L(2, 1, 2, 2, 3, 0x40),
];

/// cqz_6 asian cup round table, the operations of round table 3 (from the original, in order).
pub(crate) const ASIA_NATIONS_OPS_3: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 0xd, 9, 0, 4, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0x10, 9, 0, 0, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 9, 0, 3, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
    Cqp12L(0, 0, 4, 1, 3, 4), Cqp12L(0, 1, 4, 2, 3, 0x40), Cqp12L(1, 0, 0, 1, 3, 4), Cqp12L(1, 1, 0, 2, 3, 0x40),
    Cqp12L(2, 0, 3, 1, 3, 4), Cqp12L(2, 1, 3, 2, 3, 0x40),
];

/// cqz_6 asian cup round table, the operations of round table 4 (from the original, in order).
pub(crate) const ASIA_NATIONS_OPS_4: [GoldcupScheduleOp; 12] = [
    Cqp12D(0, 0xd, 9, 0, 4, 1, 1), Cqp12L(0, 2, -1, -1, -1, 0), Cqp12D(1, 0x10, 9, 0, 0, 1, 1),
    Cqp12L(1, 2, -1, -1, -1, 0), Cqp12D(2, 0x13, 9, 0, 3, 1, 1), Cqp12L(2, 2, -1, -1, -1, 0),
    Cqp12L(0, 0, 5, 1, 3, 4), Cqp12L(0, 1, 5, 2, 3, 0x40), Cqp12L(1, 0, 1, 1, 3, 4), Cqp12L(1, 1, 1, 2, 3, 0x40),
    Cqp12L(2, 0, 4, 1, 3, 4), Cqp12L(2, 1, 4, 2, 3, 0x40),
];

/// cqz_6 asian cup round table, the operations of round table 5 (from the original, in order).
pub(crate) const ASIA_NATIONS_OPS_5: [GoldcupScheduleOp; 80] = [
    Cqp12S(0, 0x15, 9, 0, 5), Cqp12J(0, 0x17, 9, 0, 0, 1, 1), Cqp12E(0, 0, 0, 2, 3, 0x40), Cqp12E(0, 1, 0, 1, 3, 4),
    Cqp12E(0, 2, 1, 2, 3, 0x40), Cqp12E(0, 3, 1, 1, 3, 4), Cqp12E(0, 4, -1, -1, -1, 0), Cqp12W(0x7, 0x78),
    Cqp12W(0x9, 0x0), Cqp12W(0xb, 0x0), Cqp12W(0xd, 0x303), Cqp12B(0x17, 0xa), Cqp12W(0x18, 0x8), Cqp12W(0x1a, 0x4),
    Cqp12W(0x1c, 0x8), Cqp12W(0xf, 0x0), Cqp12W(0x1e, 0x0), Cqp12B(0x20, 0x0), Cqp12B(0x21, 0x1), Cqp12B(0x22, 0x0),
    Cqp12X(0x5c, 0x0), Cqp12X(0x60, 0x0), Cqp12X(0x64, 0x0), Cqp12S(1, 0x19, 9, 0, 2), Cqp12J(1, 0x1a, 9, 0, 3, 2, 1),
    Cqp12E(1, 0, 3, 2, 3, 0x40), Cqp12E(1, 1, 3, 1, 3, 4), Cqp12E(1, 2, -1, -1, -1, 0), Cqp12W(0x6f, 0x82),
    Cqp12W(0x71, 0x1), Cqp12W(0x73, 0x0), Cqp12W(0x75, 0x3), Cqp12B(0x7f, 0xa), Cqp12W(0x80, 0x4), Cqp12W(0x82, 0x2),
    Cqp12W(0x84, 0x0), Cqp12W(0x77, 0x0), Cqp12W(0x86, 0x0), Cqp12B(0x88, 0x0), Cqp12B(0x89, 0x1), Cqp12B(0x8a, 0x0),
    Cqp12X(0xc4, 0x0), Cqp12X(0xc8, 0x0), Cqp12X(0xcc, 0x0), Cqp12S(2, 0x1b, 9, 0, 4), Cqp12J(2, 0x1d, 9, 0, 6, 2, 4),
    Cqp12W(0xd7, 0x96), Cqp12W(0xd9, 0x2), Cqp12W(0xdb, 0x0), Cqp12W(0xdd, 0x3), Cqp12B(0xe7, 0xa), Cqp12W(0xe8, 0x2),
    Cqp12W(0xea, 0x1), Cqp12W(0xec, 0x0), Cqp12W(0xdf, 0x0), Cqp12W(0xee, 0x0), Cqp12B(0xf0, 0x0), Cqp12B(0xf1, 0x1),
    Cqp12B(0xf2, 0x0), Cqp12X(0x12c, 0x0), Cqp12X(0x130, 0x0), Cqp12X(0x134, 0x0), Cqp12S(3, 0x1b, 9, 0, 4),
    Cqp12J(3, 0x1d, 9, 0, 6, 1, 0x40), Cqp12W(0x150, 0x2), Cqp12W(0x141, 0x3), Cqp12W(0x145, 0x3),
    Cqp12W(0x13f, 0x8c), Cqp12W(0x143, 0x0), Cqp12B(0x14f, 0xa), Cqp12W(0x152, 0x1), Cqp12W(0x154, 0x0),
    Cqp12W(0x147, 0x0), Cqp12W(0x156, 0x0), Cqp12B(0x158, 0x0), Cqp12B(0x159, 0x1), Cqp12B(0x15a, 0x0),
    Cqp12X(0x194, 0x0), Cqp12X(0x198, 0x0), Cqp12X(0x19c, 0x0),
];

/// Destroys the Asian Cup (`drop_nations_tournament` with its vtable).
/// Original: `AsiaNations::~AsiaNations` (0x40ea40, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_asia_nations(this: usize) {
    covered!("cx05_1 asian cup destroyed");
    drop_nations_tournament(League(this), ASIA_NATIONS_VTABLE);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_asia_nations(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ASIA_NATIONS)(this)
}

/// The scalar deleting destructor of the Asian Cup: `AsiaNations::~AsiaNations` (0x40ea40),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Original: `AsiaNations::scalar_deleting_destructor` (0x40ea20, asia_nations.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_asia_nations(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x40ea40)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_asia_nations(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ASIA_NATIONS)(this, flags)
}

pub(crate) const ASIA_NATIONS_VTABLE: usize = 0x967614;

/// Picks the twelve Asian Cup finalists and draws them into three groups of four.
///
/// `.drawn_count` (+0xf2, word) = 12 and the list +0xee (`exe::crt_malloc`(0x30); out of memory: the box at line 0x35b
/// and 0). The hosts of the edition first (HostCountry::find_hosts on [`G_HOST_COUNTRY`]: the competition id, the year
/// `.year()` as a word, the two host indexes, default 1; thiscall, ret 0x14), each one's national team in the next slot.
/// Then every Asian nation (`nation::CONTINENT` equal to [`KEY_CONTINENT_ASIA`]) that is not one of the hosts (the host
/// teams' `club::NATION`), up to 100, by its national team; fewer candidates than 12: 0 (the list stays). The
/// candidates are sorted and the best `12 - hosts` shuffled (`exe::comp_util_sort_and_shuffle_top_clubs`, cdecl) and
/// fill the list after the hosts; the list is sorted by reputation (qsort with 0x4b07d0) into four pots of three. A new
/// list (`exe::crt_malloc`(0x30); out of memory: the box at line 0x39a and 0) takes the groups: group g (0 to 2) gets,
/// from each pot in turn, a random team still in it (`exe::utils_random`(3) until the slot is not empty; the slot is
/// then emptied). The old list is freed and the new one goes to +0xee. Returns 1.
/// Original: `AsiaNations::select_and_draw_teams` (0x40fdf0, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_select_and_draw_teams(this: usize) -> u32 {
    let league = League(this);
    write_i16(this + 0xf2, 12); // the number of finalists
    let list = exe::crt_malloc(0x30);
    write_usize(this + 0xee, list);
    if list == 0 {
        show_error_at(ASIA_NATIONS_FILE, 0x35b);
        return 0;
    }
    // simplification: the original leaves the two host indexes uninitialised and reads only the ones find_hosts wrote
    let mut hosts = [-1i32; 2];
    let (a, b) = hosts.split_at_mut(1);
    let n = exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_u32(league.competition().addr()) as usize, league.year() as u16 as u32, &mut a[0], &mut b[0], 1) as i8;
    let mut filled = 0usize;
    for &h in hosts.iter().take(n.max(0) as usize) {
        write_usize(list + filled * 4, national_team_of_nation_index(h));
        filled += 1;
    }
    let mut candidates = [0usize; 100];
    let mut count = 0i16;
    let asia = read_usize(KEY_CONTINENT_ASIA);
    let mut i = 0i16;
    while (i as i32) < read_i32(G_NATION_COUNT) {
        let nation = read_usize(G_NATION_TABLE).wrapping_add((i as isize as usize).wrapping_mul(nation::SIZE));
        let continent = Nation(nation).continent();
        if continent != 0 && read_usize(continent) == asia && count < 100 {
            let is_host = (0..n.max(0) as usize).any(|k| Club(read_usize(list + k * 4)).nation().addr() == nation);
            if !is_host {
                candidates[count as usize] = exe::database_get_national_team(nation);
                count += 1;
            }
        }
        i = i.wrapping_add(1);
    }
    if count < read_i16(this + 0xf2) {
        return 0;
    }
    covered!("cx05_2 asian cup finalists");
    let places = (read_u8(this + 0xf2).wrapping_sub(n as u8)) as i8 as i16; // cx05_2: the places after the hosts
    exe::comp_util_sort_and_shuffle_top_clubs(candidates.as_mut_ptr() as usize, count as i32 as u32, places as u16 as u32);
    let mut c = 0i16;
    while (c as i32) < read_i16(this + 0xf2) as i32 - n as i32 {
        write_usize(list + filled * 4, candidates[c as usize]);
        filled += 1;
        c += 1;
    }
    exe::crt_qsort(list, filled as u32, 4, 0x4b07d0); // compare_clubs_by_reputation_desc: the four pots of three
    let groups = exe::crt_malloc(0x30);
    if groups == 0 {
        show_error_at(ASIA_NATIONS_FILE, 0x39a);
        return 0;
    }
    for g in 0..3usize {
        for pot in 0..4usize {
            let first = pot * 3; // cx05_2: the pot of the group's slot
            let mut r = exe::utils_random(3) as i8 as i32;
            while read_usize(list + (r as usize + first) * 4) == 0 {
                r = exe::utils_random(3) as i8 as i32;
            }
            let slot = list + (r as usize + first) * 4;
            write_usize(groups + (g * 4 + pot) * 4, read_usize(slot));
            write_usize(slot, 0);
        }
    }
    exe::crt_free(read_usize(this + 0xee));
    write_usize(this + 0xee, groups);
    1
}

/// Comparer for `asia_nations_select_and_draw_teams`: it draws at random, so only the original runs; then, when it
/// returns 1, the plan: 12 finalists, all distinct and none null.
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_select_and_draw_teams(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ASIA_NATIONS_SELECT_AND_DRAW_TEAMS);
    let r = o(this);
    if r == 1 {
        let list = read_usize(this + 0xee);
        let mut teams: Vec<usize> = (0..12).map(|k| read_usize(list + k * 4)).collect();
        teams.sort_unstable();
        teams.dedup();
        let ok = read_i16(this + 0xf2) == 12 && teams.len() == 12 && teams[0] != 0;
        SCOREBOARD.record(ok, || format!("asia_nations_select_and_draw_teams({:#x}): {} distinct finalists, +0xf2 {}", this, teams.len(), read_i16(this + 0xf2)));
    }
    r
}

/// The predicted positions of the twelve Asian Cup finalists (+0xee, the count at +0xf2 as a word) by reputation
/// (`predicted_by_reputation_of_copy`): 1, 2, 3, 3, four 5ths, two 9ths and two 11ths; the boxes at lines 0x40f (no
/// statistics) and 0x417 (out of memory).
/// Original: `AsiaNations::set_predicted_positions` (0x4103a0, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_set_predicted_positions(this: usize) {
    covered!("cx05_2 asian cup predicted");
    predicted_by_reputation_of_copy(this, read_usize(this + 0xee), read_i16(this + 0xf2) as i32, &ASIA_NATIONS_POSITIONS, ASIA_NATIONS_FILE, (0x40f, 0x417))
}

/// Comparer for `asia_nations_set_predicted_positions`: only the original (the statistics add the entries), then each
/// finalist's position in the statistics by reputation (`predicted_by_reputation_check`).
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ASIA_NATIONS_SET_PREDICTED_POSITIONS);
    let (list, n) = (read_usize(this + 0xee), read_i16(this + 0xf2));
    let teams: Vec<usize> = if list != 0 && (0..=64).contains(&n) { (0..n as usize).map(|k| read_usize(list + k * 4)).collect() } else { Vec::new() };
    o(this);
    predicted_by_reputation_check("asia_nations_set_predicted_positions", this, &teams, &ASIA_NATIONS_POSITIONS);
}

/// Group A of the Asian Cup in the cup's own table: 4 teams (`.set_club_count()`), the table (`exe::crt_malloc`(0xec):
/// four rows of `league_table_row::SIZE`; out of memory: the box at line 0x1e4 and 0), row i with drawn team i (the
/// list +0xee holds the groups one after the other) (`exe::league_init_table_row`(this, i, team, 0, 0)), the group draw
/// news (`exe::league_send_group_draw_news`) and 1.
/// Original: `AsiaNations::create_group_table` (0x40f3d0, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_create_group_table(this: usize) -> u32 {
    let league = League(this);
    league.set_club_count(4);
    let t = exe::crt_malloc(0xec);
    league.set_table(t);
    if t == 0 {
        show_error_at(ASIA_NATIONS_FILE, 0x1e4);
        return 0;
    }
    covered!("cx05_2 asian cup group a");
    let mut i = 0i8;
    while (i as i16) < league.club_count() {
        // simplification: the index goes in a dword whose 3 high bytes are stack leftovers; 0x687430 reads only the byte (char)
        exe::league_init_table_row(league, i as u8 as u32, read_usize(read_usize(this + 0xee) + i as isize as usize * 4), 0, 0); // cx05_2: group A's team in the row
        i = i.wrapping_add(1);
    }
    exe::league_send_group_draw_news(league);
    1
}

/// Comparer for `asia_nations_create_group_table`: only the original (the table and the rows allocate, the news goes
/// out), then the plan: 1, four teams, row i with drawn team i at position i.
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_create_group_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ASIA_NATIONS_CREATE_GROUP_TABLE);
    let list = read_usize(this + 0xee);
    if list == 0 {
        return o(this);
    }
    let expected: [usize; 4] = core::array::from_fn(|i| read_usize(list + i * 4));
    let r = o(this);
    let league = League(this);
    let t = league.table();
    let mut read = [(0usize, 0u8); 4];
    if t != 0 {
        for (i, l) in read.iter_mut().enumerate() {
            *l = (read_usize(t + i * league_table_row::SIZE), read_u8(t + i * league_table_row::SIZE + league_table_row::POSITION));
        }
    }
    let same = r == 1 && league.club_count() == 4 && t != 0 && (0..4).all(|i| read[i] == (expected[i], i as u8));
    SCOREBOARD.record(same, || format!("asia_nations_create_group_table({:#x}) returned {} rows {:x?} expected {:x?}", this, r, read, expected));
    r
}

/// Group g + 1 (g = 0 and 1, groups B and C) of the Asian Cup as a League_Stage: a vector of 4 (`exe::crt_malloc`(0x10);
/// out of memory: the box at line 0x2cf and 0) with drawn teams 4(g + 1) to 4(g + 1) + 3 (the list +0xee holds the
/// groups one after the other), then `nations_group_stage` with 4 teams (no stage: the box at line 0x2e5).
/// Original: `AsiaNations::create_group_stage` (0x40f8a0, asia_nations.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn asia_nations_create_group_stage(this: usize, g: i32) -> u32 {
    let teams = exe::crt_malloc(0x10);
    if teams == 0 {
        show_error_at(0x987ba0, 0x2cf);
        return 0;
    }
    covered!("cx05_3 asian cup group stage");
    let first = (g + 1) as usize * 4; // cx05_3: the group's first drawn team
    for k in 0..4usize {
        write_usize(teams + k * 4, read_usize(read_usize(this + 0xee) + (first + k) * 4));
    }
    nations_group_stage(League(this), g, 4, teams, 0x987ba0, 0x2e5)
}

/// Comparer for `asia_nations_create_group_stage`: only the original (the stage allocates, the news goes out); then,
/// when it returns 1, the plan: the stage at [+0xc][g], +0x30 = g, four teams, the cup's year and, in its table, the
/// drawn 4(g + 1) to 4(g + 1) + 3 (in any order: the constructor sorts the table).
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_create_group_stage(this: usize, g: i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, i32) -> u32>(IDX_ASIA_NATIONS_CREATE_GROUP_STAGE);
    let list = read_usize(this + 0xee);
    if list == 0 || !(0..2).contains(&g) {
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
        SCOREBOARD.record(ok, || format!("asia_nations_create_group_stage({}): the stage does not match the plan ({:x?} read {:x?})", g, plan, read));
    }
    r
}

/// The Asian Cup knockout (stage 2): the eight quarter-finalists are the three group winners, the three runners-up and
/// the two best thirds.
///
/// A vector of 8 (`exe::crt_malloc`(0x20); out of memory: the box at line 0x305 and nothing more). The thirds are
/// ranked in a temporary League_Stage of 3 teams (`exe::crt_operator_new`(0xee); League_Stage::League_Stage: the cup,
/// 3, no list, 0, `.competition()`, no table, 0, `.win_points()`, `.draw_points()`, 0, &`league::TIEBREAKS`,
/// &`league::PROMOTED_COUNT`, `.year()`, −2, 0, 0, 1, 0, 2, −1, 0, 2; the original does not check the new): its row k
/// is a copy of row 2 (+0x76) of group k's table (group A is the cup's own table, groups B and C the stages 0 and 1),
/// with the head-to-head and position-history pointers cleared, and the table is sorted (`exe::league_sort_table`(stage,
/// 0)). The vector: A's winner, the best third, B's winner, the second third, C's winner, A's, B's and C's runners-up
/// (`exe::league_get_table_row`). Then `nations_knockout_stage`(2, not seeded) and the temporary stage destroyed
/// (virtual 0 with 1). No knockout: the box at line 0x33b. Otherwise the first round is set up
/// (`exe::cup_set_up_round`(knockout, 0)) and `.set_current_stage(2)`.
/// Original: `AsiaNations::create_knockout_stage` (0x40fa90, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_create_knockout_stage(this: usize) {
    let this = League(this);
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let league = this;
    let teams = exe::crt_malloc(0x20);
    if teams == 0 {
        return show_error_at(0x987ba0, 0x305);
    }
    let p = exe::crt_operator_new(0xee);
    let thirds = if p != 0 {
        construct(p, this.addr(), 3, 0, 0, league.competition().addr(), 0, 0, league.win_points() as u32, league.draw_points() as u32, 0, this.addr() + league::TIEBREAKS,
            this.addr() + league::PROMOTED_COUNT, league.year() as u16 as u32, (-2i32) as u32, 0, 0, 1, 0, 2, -1, 0, 2)
    } else {
        0
    };
    // the original reads the temporary stage's table without checking the new (a null stage faults, as here)
    for k in 0..3usize {
        let group_table = if k == 0 { league.table() } else { League(read_usize(league.stages() + (k - 1) * 4)).table() };
        let row = League(thirds).table() + k * league_table_row::SIZE;
        core::ptr::copy_nonoverlapping((group_table + 2 * league_table_row::SIZE) as *const u8, row as *mut u8, league_table_row::SIZE); // cx05_3: the third of each group
        write_usize(row + league_table_row::POSITION_HISTORY, 0);
        write_usize(row + league_table_row::H2H_ENTRIES, 0);
    }
    exe::league_sort_table(thirds, 0);
    let stage = |k: usize| read_usize(league.stages() + k * 4);
    let thirds_table = League(thirds).table();
    write_usize(teams, table_row_club(this.addr(), 0));
    write_usize(teams + 4, read_usize(thirds_table));
    write_usize(teams + 8, table_row_club(stage(0), 0));
    write_usize(teams + 0xc, read_usize(thirds_table + league_table_row::SIZE));
    write_usize(teams + 0x10, table_row_club(stage(1), 0));
    write_usize(teams + 0x14, table_row_club(this.addr(), 1));
    write_usize(teams + 0x18, table_row_club(stage(0), 1));
    write_usize(teams + 0x1c, table_row_club(stage(1), 1));
    nations_knockout_stage(league, 2, teams, 0);
    if thirds != 0 {
        let destroy: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(read_usize(read_usize(thirds) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
        destroy(thirds, 1);
    }
    let knockout = stage(2);
    if knockout == 0 {
        return show_error_at(0x987ba0, 0x33b);
    }
    covered!("cx05_3 asian cup knockout");
    exe::cup_set_up_round(knockout, 0);
    league.set_current_stage(2);
}

/// Comparer for `asia_nations_create_knockout_stage`: only the original (the stages allocate, the first round is
/// drawn); then the plan: the knockout at [+0xc][2] and +0x30 = 2.
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_create_knockout_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ASIA_NATIONS_CREATE_KNOCKOUT_STAGE);
    o(this);
    let league = League(this);
    let ok = league.stages() != 0 && read_usize(league.stages() + 8) != 0 && league.current_stage() as i32 == 2;
    SCOREBOARD.record(ok, || format!("asia_nations_create_knockout_stage({:#x}): stage {}", this, league.current_stage() as i32));
}

/// rule: the Asian Cup moves on one stage when the current one ends; on reaching stage 2 (after the three groups) it
/// builds the knockout; going past the last stage is an error (the box at line 0x2ad)
/// Original: `AsiaNations::advance_stage` (0x40f810, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_advance_stage(this: usize) {
    let knockout_at = 2; // cx05_3: the knockout after the groups
    con_merc_cup_advance_stage_cqs11_next_stage(League(this), 0x987ba0, 0x2ad, knockout_at, 0x40fa90, "cx05_3 asian cup next stage");
}

/// Comparer for `asia_nations_advance_stage`: only the original (the knockout allocates and draws), then +0x30 one up
/// (unchanged on the last stage).
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ASIA_NATIONS_ADVANCE_STAGE);
    con_merc_cup_compare_advance_stage("asia_nations_advance_stage", League(this), || o(this))
}

/// Writes the news text of a nation's fate in the Asian Cup.
///
/// In the group stages (stage below 2, signed): through (outcome 6) with `news` the shared group news
/// (`exe::comp_util_write_group_qualify_news`(club, a4, competition, 6, news, text), cdecl), without it "{nation}
/// qualify for quarter finals" (0x98737c, `group_qualify_text` of cx04_5); out (0xfe) the group news with −2; any other
/// outcome, nothing. In the knockout (stage 2): with `news` the tie result news
/// (`exe::comp_util_write_cup_tie_result_news`(club, fixture, a8, outcome, a6, text), cdecl), without it the Copa
/// América templates (`copa_america_fate_template`: win, runners-up, third, fourth, knocked out, any other "through to
/// next round") with the nation's and the competition's short names and links (`european_cup_fate_text`). From stage 3
/// on, nothing.
/// Original: `AsiaNations::build_fate_news_text` (0x40f130, asia_nations.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn asia_nations_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    let (s, d) = (stage as u8 as i8, outcome as u8);
    let comp = League(this).competition().addr();
    let knockout = 2i8; // cx05_4: the Asian Cup knockout stage
    if s < knockout {
        if d == 6 {
            if news != 0 {
                exe::comp_util_write_group_qualify_news(club_id, a4, comp, 6, news, text);
            } else {
                covered!("cx05_4 asian cup quarter finals");
                group_qualify_text(club_id, 0x98737c, text); // "{nation} qualify for quarter finals"
            }
        } else if d == 0xfe {
            exe::comp_util_write_group_qualify_news(club_id, a4, comp, -2, news, text); // cx05_4: out in the groups
        }
        return;
    }
    if s != knockout {
        return;
    }
    if news != 0 {
        exe::comp_util_write_cup_tie_result_news(club_id, fixture as u32, a8, outcome, a6, text);
    } else {
        covered!("cx05_4 asian cup knockout fate");
        european_cup_fate_text(text, club_id, copa_america_fate_template(d), read_u8(comp + competition::SHORT_GENDER_NAME), comp + competition::SHORT_NAME, comp);
    }
}

/// Comparer for `asia_nations_build_fate_news_text`: the text-only paths (through in the groups or any knockout fate,
/// without `news`) side by side into two Texts (`compare_text_writer`); the group and tie news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_ASIA_NATIONS_BUILD_FATE_NEWS_TEXT);
    let (s, d) = (stage as u8 as i8, outcome as u8);
    if text == 0 || news != 0 || !((s < 2 && d == 6) || s == 2) {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text),
        |t| asia_nations_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, t),
        || format!("asia_nations_build_fate_news_text(club {}, outcome {}, stage {})", club_id, d, s));
}

/// rule: in the two Asian Cup group stages (stage below 2) a nation going through gets the qualification record
/// (weight 25) and one going out the failed-to-qualify record; in the knockout (stage 2) a nation going through gets
/// the qualification by round (weight 40 to 100), one going out the knocked-out record, and the winner, runner-up and
/// third place the final records; the fourth place gets nothing (`national_tournament_staff_records` with the knockout
/// at 2, the Copa América's body)
/// Original: `AsiaNations::update_staff_records_for_status` (0x40f5a0, asia_nations.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn asia_nations_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, a6: u32) -> u32 {
    covered!("cx05_4 asian cup staff records");
    let knockout = 2i8; // cx05_4: the stage of the Asian Cup knockout records
    national_tournament_staff_records(1, League(this), club, outcome, stage, game, a6, knockout)
}

/// Comparer for `asia_nations_update_staff_records_for_status`: the records go to the managers' history (they cannot
/// run twice); only the original, checking the return of 0.
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, a6: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_ASIA_NATIONS_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, a6);
    SCOREBOARD.record(r == 0, || format!("asia_nations_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

/// Stores a nation's progress in the Asian Cup statistics (`group_championship_progress` of cx04_5): in the group
/// stages (below 2) current 1→1, 2→3, 3→5, 4→11; best 1, 2, 3→1, 4→9; worst 1, 2→5, 3→9, 4→11; afterwards as they
/// come.
/// Original: `AsiaNations::set_club_progress` (0x410560, asia_nations.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn asia_nations_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx05_4 asian cup progress");
    group_championship_progress(this, club, stage, current, best, worst, 2, [[1, 3, 5, 0xb], [1, 1, 1, 9], [5, 5, 9, 0xb]]); // cx05_4: the Asian Cup codes
}

/// Comparer for `asia_nations_set_club_progress`: side by side on the 3 bytes of the nation's entry
/// (`compare_group_championship_progress` of cx04_5).
pub(crate) unsafe extern "thiscall" fn compare_asia_nations_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ASIA_NATIONS_SET_CLUB_PROGRESS);
    compare_group_championship_progress("asia_nations_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || asia_nations_set_club_progress(this, club, stage, current, best, worst));
}

/// rule: the Asian Cup is every four years: when it ends the table and stages are undone, the season goes to the
/// statistics history, the year goes up 4 and the rules are set up again (`nations_tournament_new_season`; the box at
/// line 0x29b)
/// Original: `AsiaNations::start_new_season` (0x40f720, asia_nations.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn asia_nations_start_new_season(this: usize) {
    covered!("cx05_5 asian cup new edition");
    let years = 4i16; // cx05_5: the Asian Cup every four years
    nations_tournament_new_season(League(this), years, 0x987ba0, 0x29b);
}

pub(crate) unsafe extern "thiscall" fn compare_asia_nations_start_new_season(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ASIA_NATIONS_START_NEW_SEASON);
    compare_nations_new_season("asia_nations_start_new_season", League(this), 4, || o(this));
}

/// The national team of nation `index` of the nation table (`exe::database_get_national_team`, cdecl).
pub(crate) unsafe fn national_team_of_nation_index(index: i32) -> usize {
    exe::database_get_national_team(read_usize(G_NATION_TABLE).wrapping_add((index as usize).wrapping_mul(nation::SIZE)))
}

/// The group stage `g` of a national-team tournament, from the `team_count` teams already in the vector `teams`: the
/// round table (`nations_stage_schedule`), the stage (`exe::crt_operator_new`(0xee); League_Stage::League_Stage
/// `FN_LEAGUE_STAGE_LEAGUE_STAGE`, thiscall, ret 0x58: the tournament, `team_count`, the vector, 1,
/// `.competition()`, the round table, the rounds, `.win_points()`, `.draw_points()`, `.match_category()`,
/// &`league::TIEBREAKS`, &`league::PROMOTED_COUNT`, `.year()`, g, the stage id, `.importance()`, 4, 0,
/// `.league_flags()`, −1, 0, 2; the original pushes the words and bytes with garbage in the high bytes, which the
/// constructor does not read) into `.stages()`[g]; the vector and the round table freed (`exe::crt_free`). No stage:
/// the box at line `line` of `file` and 0. Otherwise `.set_current_stage(g)`, the group draw news
/// (`exe::league_send_group_draw_news` on the stage) and 1.
pub(crate) unsafe fn nations_group_stage(this: League, g: i32, team_count: u32, teams: usize, file: usize, line: u32) -> u32 {
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let (table, rounds, id) = nations_stage_schedule(this, g);
    let p = exe::crt_operator_new(0xee);
    let stage = if p != 0 {
        construct(p, this.addr(), team_count, teams, 1, this.competition().addr(), table, rounds as u16 as u32, this.win_points() as u32, this.draw_points() as u32,
            this.match_category() as u32, this.addr() + league::TIEBREAKS, this.addr() + league::PROMOTED_COUNT, this.year() as u16 as u32, g as u32, id as u16 as u32,
            this.importance() as u32, 4, 0, this.league_flags() as u16 as u32, -1, 0, 2)
    } else {
        0
    };
    write_usize(this.stages() + g as usize * 4, stage);
    exe::crt_free(teams);
    exe::crt_free(table);
    let f = read_usize(this.stages() + g as usize * 4);
    if f == 0 {
        show_error_at(file, line);
        return 0;
    }
    this.set_current_stage(g as usize);
    exe::league_send_group_draw_news(f);
    1
}

/// The knockout stage `stage` of a national-team tournament: eight teams in the vector `teams` (freed here), the
/// round table (`nations_stage_schedule`) and the stage (`exe::crt_operator_new`(0xb2); Cup_Stage::Cup_Stage
/// `FN_CUP_STAGE_CUP_STAGE`, thiscall, ret 0x3c: the tournament, 8, the vector, the rounds, `.competition()`, the round
/// table, `.year()`, `stage`, 4, the stage id, 0x14, `seeded`, 0, 0, no seeds) into `.stages()`[stage]; the vector and
/// the round table freed. Returns the stage (0 when the new failed).
pub(crate) unsafe fn nations_knockout_stage(this: League, stage: u32, teams: usize, seeded: u32) -> usize {
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
        core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
    let (table, rounds, id) = nations_stage_schedule(this, stage as i32);
    let p = exe::crt_operator_new(0xb2);
    let knockout = if p != 0 {
        construct(p, this.addr(), 8, teams, rounds as u16 as u32, this.competition().addr(), table, this.year() as u16 as u32, stage, 4, id as u16 as u32, 0x14, seeded, 0, 0, core::ptr::null())
    } else {
        0
    };
    write_usize(this.stages() + stage as usize * 4, knockout);
    exe::crt_free(teams);
    exe::crt_free(table);
    knockout
}

/// The round table of stage `stage` through the competition's virtual `comp_vtable::CREATE_SCHEDULE` (push 0; push
/// &id; push &rounds; push stage; mov ecx -> thiscall, ret 0x10): (the table, the rounds, the stage id).
pub(crate) unsafe fn nations_stage_schedule(this: League, stage: i32) -> (usize, i16, i16) {
    let create: unsafe extern "thiscall" fn(usize, i32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut id) = (0i16, 0i16);
    let table = create(this.addr(), stage, &mut rounds, &mut id, 0);
    (table, rounds, id)
}

/// The source file of the Asian Cup's error boxes.
pub(crate) const ASIA_NATIONS_FILE: usize = 0x987ba0;

/// The predicted final places of the twelve Asian Cup finalists, by reputation.
pub(crate) const ASIA_NATIONS_POSITIONS: [u32; 12] = [1, 2, 3, 3, 5, 5, 5, 5, 9, 9, 0xb, 0xb];
