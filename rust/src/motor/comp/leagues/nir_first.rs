use super::*;

/// Rule: the Northern Irish First Division plays 36 matchdays (ten clubs meeting four times), on the Premier's dates up
/// to Christmas and on Sundays after it [inference: weekday 6]; then the promotion play-off against the Premier's second
/// last, two legs seven days apart from 5 May.
///
/// Stage −1: `northern_irish_league_schedule` with `NORTHERN_IRISH_FIRST_END` and the error box at line 0xae of
/// nir_first.cpp. Stage 0: `out` (when given) = 0, `rounds` = 1, `extra` = 0, the table (`exe::crt_malloc` of 0x68; out of
/// memory, the box at line 0x163 and 0) with `NORTHERN_IRISH_PLAY_OFF` (`eng_cc_cup_write_cup_round`; the original writes
/// the same fields in another order). Other stages: 0.
/// Original: `NirFirst::create_schedule` (0x78b310, nir_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn nir_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let this = League(this);
    match stage as u8 {
        0xff => northern_irish_league_schedule(this, rounds, extra, out, &NORTHERN_IRISH_FIRST_END, 0xa6965c, 0xae, "mwa_20 northern irish first schedule"),
        0 => {
            if !out.is_null() {
                *out = 0;
            }
            *rounds = 1;
            *extra = 0;
            let t = exe::crt_malloc(0x68);
            if t == 0 {
                show_error_at(0xa6965c, 0x163);
                return 0;
            }
            covered!("mwa_20 northern irish play-off round");
            eng_cc_cup_write_cup_round(t, 0, &NORTHERN_IRISH_PLAY_OFF, this.year() as i32 as u32);
            t
        }
        _ => 0,
    }
}

pub(crate) unsafe extern "thiscall" fn compare_nir_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_NIR_FIRST_CREATE_SCHEDULE);
    compare_c1_schedule("nir_first_create_schedule", stage, rounds, extra, out, || o(this, stage, rounds, extra, out), |r, e, l| nir_first_create_schedule(this, stage, r, e, l))
}

/// Rule: the Northern Irish First Division at career creation: the year and the database competition, the Northern
/// Irish discipline rules and, with nothing saved, the league and one extra stage (the promotion play-off): the rules,
/// the table, the fixtures, the order, the statistics and the predicted positions.
///
/// `construct_irish_league` with `NORTHERN_IRISH_FIRST_CONSTRUCTOR` (checked instruction by instruction against
/// EngFirst::EngFirst 0x571680: only the vtable, the discipline rule, the two routines, the file and the last line).
/// Original: `NirFirst::NirFirst` (0x78b010, nir_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_nir_first(this: usize, year: u32, record: usize) -> usize {
    construct_irish_league(League(this), year, record, &NORTHERN_IRISH_FIRST_CONSTRUCTOR, "mwa_10 northern irish first new") // mwa10: the Northern Irish First
}

pub(crate) unsafe extern "thiscall" fn compare_construct_nir_first(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_NIR_FIRST);
    compare_irish_league_constructor("construct_nir_first", League(this), year, record, &NORTHERN_IRISH_FIRST_CONSTRUCTOR, || o(this, year, record))
}

/// Rule: the Northern Irish First Division: ten clubs meeting four times, 3 points for a win and 1 for a draw, ties split
/// by goal difference and goals for; the champion goes up to the Premier Division and the runner-up plays the promotion
/// play-off; no relegation (no division below); 3 substitutes on the bench and 3 substitutions.
///
/// `set_up_irish_league_rules` with `NORTHERN_IRISH_FIRST_RULES`. Returns 1.
/// Original: `NirFirst::set_up_rules` (0x78bd70, nir_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nir_first_set_up_rules(this: usize) -> u32 {
    covered!("mwa_10 northern irish first rules");
    set_up_irish_league_rules(League(this), &NORTHERN_IRISH_FIRST_RULES)
}

pub(crate) unsafe extern "thiscall" fn compare_nir_first_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_NIR_FIRST_SET_UP_RULES);
    compare_irish_league_rules("nir_first_set_up_rules", this, &NORTHERN_IRISH_FIRST_RULES, || o(this))
}

/// Rule: the Northern Irish First Division table has ten clubs, the division's in database order; when full, the prize
/// fund for a 300 share per place, paid by table position at the season's end.
///
/// `ita_ser_a_fill_league_table`(10 clubs, `KEY_CLUB_COMP_NORTHERN_IRELAND_FIRST_DIVISION`; out of memory, the error box
/// at line 0x190 of nir_first.cpp); not full, 0; full, the prize fund (`exe::league_calc_prize_fund`(this, 300)) in
/// `league::PRIZE_FUND`, `league::PRIZE_MODE` = 1 and 1.
/// Original: `NirFirst::create_table` (0x78bc50, nir_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nir_first_create_table(this: usize) -> u32 {
    if ita_ser_a_fill_league_table(League(this), 0xa, 0xa6965c, 0x190, KEY_CLUB_COMP_NORTHERN_IRELAND_FIRST_DIVISION) != Some(true) {
        return 0;
    }
    covered!("mwa_10 northern irish first table");
    set_prize_fund(League(this), 0x12c); // mwa10: the Northern Irish First quota
    1
}

pub(crate) unsafe extern "thiscall" fn compare_nir_first_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_NIR_FIRST_CREATE_TABLE);
    ita_ser_a_compare_league_table("nir_first_create_table", League(this), 0xa, KEY_CLUB_COMP_NORTHERN_IRELAND_FIRST_DIVISION, Some(0x12c), || o(this))
}

/// Rule: the Northern Irish First Division turnover: the statistics archived, the table and the round table cleared,
/// the year moved on and the rules, the table, the fixtures and the order rebuilt; then the predicted positions, the
/// board expectations and the referee renewal.
///
/// BraNatSecond::start_new_season's template (checked instruction by instruction: only the table routine,
/// NirFirst::create_table 0x78bc50, the file and the error box lines 0x1f5, 0x1fc, 0x202 and 0x209 change):
/// `league::SEASON_CLOSED` = 0, `rebuild_season` and, without a box, `set_expectations_and_renew_officials` (whose
/// return it passes on; 0 after a box).
/// Original: `NirFirst::start_new_season` (0x78be10, nir_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nir_first_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x78bc50, 0xa6965c, [0x1f5, 0x1fc, 0x202, 0x209], 1) { // mwa13: the next season of the Northern Irish First
        return 0;
    }
    covered!("mwa_13 northern irish first turnover");
    set_expectations_and_renew_officials(this)
}

pub(crate) unsafe extern "thiscall" fn compare_nir_first_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_NIR_FIRST_START_NEW_SEASON);
    compare_state_league_new_season("nir_first_start_new_season", League(this), || o(this))
}

/// Rule: the Northern Irish First Division's league stage ends only when the Premier Division above has finished: then
/// the Premier's positions are updated and the promotion play-off is built; past the last stage, the error box.
///
/// `advance_irish_first_stage` with the Northern Irish Premier Division (`KEY_CLUB_COMP_NORTHERN_IRELAND_PREMIER_DIVISION`),
/// the error box at line 0x226 of nir_first.cpp and NirFirst::create_playoff_stage (0x78c0a0).
/// Original: `NirFirst::advance_stage` (0x78bfd0, nir_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nir_first_advance_stage(this: usize) {
    advance_irish_first_stage(League(this), KEY_CLUB_COMP_NORTHERN_IRELAND_PREMIER_DIVISION, 0xa6965c, 0x226, 0x78c0a0) // mwa13: the Northern Irish play-off waits for the Premier
}

pub(crate) unsafe extern "thiscall" fn compare_nir_first_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_NIR_FIRST_ADVANCE_STAGE);
    compare_irish_first_advance_stage("nir_first_advance_stage", League(this), || o(this))
}

/// Rule: the Northern Irish promotion play-off: the First Division runner-up against the Premier Division's second last
/// (the clubs with the play-off status in each table), in a two-club stage.
///
/// `create_irish_promotion_play_off` with the Northern Irish Premier Division and the error box lines 0x252, 0x262 and
/// 0x283 of nir_first.cpp.
/// Original: `NirFirst::create_playoff_stage` (0x78c0a0, nir_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nir_first_create_playoff_stage(this: usize) {
    create_irish_promotion_play_off(League(this), KEY_CLUB_COMP_NORTHERN_IRELAND_PREMIER_DIVISION, 0xa6965c, [0x252, 0x262, 0x283], "mwa_13 northern irish promotion play-off")
}

pub(crate) unsafe extern "thiscall" fn compare_nir_first_create_playoff_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_NIR_FIRST_CREATE_PLAYOFF_STAGE);
    compare_irish_promotion_play_off("nir_first_create_playoff_stage", League(this), KEY_CLUB_COMP_NORTHERN_IRELAND_PREMIER_DIVISION, || o(this))
}

/// The 36-matchday schedule of a Northern Irish league (the league's virtual `comp_vtable::CREATE_SCHEDULE` at stage
/// −1): `out` (when given) = 1, `rounds` = 36, `extra` = 0; the table (`exe::crt_malloc` of 36 × 0x41; out of memory,
/// the error box at `row` and 0); the first twenty rounds (`fra_third_write_league_rounds`); 1 December of the league's
/// year (Date::Date `exe::date_date_549f70`(&d, 1, 11, year, −1), thiscall, ret 0x10) and the Christmas pair chosen by
/// k = (round 19's day − that day + 1, in 16 bits) − 13 (`NORTHERN_IRISH_CHRISTMAS_*`); then the last fourteen rounds
/// `end`. Returns the table.
pub(crate) unsafe fn northern_irish_league_schedule(this: League, rounds: *mut i16, extra: *mut i16, out: *mut i32, end: &[FraThirdLeagueRound], file: usize, row: u32, branch: &'static str) -> usize {
    if !out.is_null() {
        *out = 1;
    }
    *rounds = 0x24;
    *extra = 0;
    let t = exe::crt_malloc(0x924);
    if t == 0 {
        show_error_at(file, row);
        return 0;
    }
    covered!(branch);
    let year = this.year() as u16 as u32;
    fra_third_write_league_rounds(t, year, 0, &NORTHERN_IRISH_LEAGUE_START);
    let mut d = [0u16; 4];
    exe::date_date_549f70(&mut d, 1, 0xb, year, 0xffff_ffff);
    let k = (read_u16(t + 19 * 0x41).wrapping_sub(d[0]).wrapping_add(1) as i16 as i32).wrapping_sub(0xd); // mwa20: the Christmas case
    let christmas: &[FraThirdLeagueRound] = match k {
        0 | 1 => &NORTHERN_IRISH_CHRISTMAS_0,
        2 | 3 => &NORTHERN_IRISH_CHRISTMAS_2,
        4 | 5 => &NORTHERN_IRISH_CHRISTMAS_4,
        _ => &NORTHERN_IRISH_CHRISTMAS_DEFAULT,
    };
    fra_third_write_league_rounds(t, year, 20, christmas);
    fra_third_write_league_rounds(t, year, 22, end);
    t
}

/// The Northern Irish leagues' first twenty matchdays (rounds 0 to 19), from 12 August to 16 December: Saturdays
/// (weekday 5, code 1) and a few midweek rounds (weekday 2, code 2); no TV slots.
pub(crate) const NORTHERN_IRISH_LEAGUE_START: [FraThirdLeagueRound; 20] = [
    (12, 7, 0, 5, 1, &[(-1, -1, -1)]), // mwa20: the first Northern Irish matchday, 12 August
    (19, 7, 0, 5, 1, &[(-1, -1, -1)]), // 1: 19 aug
    (26, 7, 0, 5, 1, &[(-1, -1, -1)]), // 2: 26 aug
    (30, 7, 0, 2, 2, &[(-1, -1, -1)]), // 3: 30 aug
    (9, 8, 0, 5, 1, &[(-1, -1, -1)]), // 4: 9 sep
    (13, 8, 0, 2, 2, &[(-1, -1, -1)]), // 5: 13 sep
    (16, 8, 0, 5, 1, &[(-1, -1, -1)]), // 6: 16 sep
    (23, 8, 0, 5, 1, &[(-1, -1, -1)]), // 7: 23 sep
    (27, 8, 0, 2, 2, &[(-1, -1, -1)]), // 8: 27 sep
    (30, 8, 0, 5, 1, &[(-1, -1, -1)]), // 9: 30 sep
    (14, 9, 0, 5, 1, &[(-1, -1, -1)]), // 10: 14 oct
    (21, 9, 0, 5, 1, &[(-1, -1, -1)]), // 11: 21 oct
    (28, 9, 0, 5, 1, &[(-1, -1, -1)]), // 12: 28 oct
    (4, 10, 0, 5, 1, &[(-1, -1, -1)]), // 13: 4 nov
    (11, 10, 0, 5, 1, &[(-1, -1, -1)]), // 14: 11 nov
    (18, 10, 0, 5, 1, &[(-1, -1, -1)]), // 15: 18 nov
    (25, 10, 0, 5, 1, &[(-1, -1, -1)]), // 16: 25 nov
    (2, 11, 0, 5, 1, &[(-1, -1, -1)]), // 17: 2 dec
    (9, 11, 0, 5, 1, &[(-1, -1, -1)]), // 18: 9 dec
    (16, 11, 0, 5, 1, &[(-1, -1, -1)]), // 19: 16 dec
];

/// The Christmas pair (rounds 20 and 21) by how the 16 December round falls (k = its day − 1 December's + 1 − 13, so k
/// = 0 to 6 for 13 to 19 December after the move to the weekday): k 0 or 1, 23 and 30 December; k 2 or 3, 23 and 27
/// December (midweek); k 4 or 5, 20 (midweek) and 27 December (midweek); any other k, 20 (midweek) and 23 December.
pub(crate) const NORTHERN_IRISH_CHRISTMAS_0: [FraThirdLeagueRound; 2] = [(23, 11, 0, 5, 1, &[(-1, -1, -1)]), (30, 11, 0, 5, 1, &[(-1, -1, -1)])];

pub(crate) const NORTHERN_IRISH_CHRISTMAS_2: [FraThirdLeagueRound; 2] = [(23, 11, 0, 5, 1, &[(-1, -1, -1)]), (27, 11, 0, 2, 2, &[(-1, -1, -1)])];

pub(crate) const NORTHERN_IRISH_CHRISTMAS_4: [FraThirdLeagueRound; 2] = [(20, 11, 0, 2, 2, &[(-1, -1, -1)]), (27, 11, 0, 2, 2, &[(-1, -1, -1)])];

pub(crate) const NORTHERN_IRISH_CHRISTMAS_DEFAULT: [FraThirdLeagueRound; 2] = [(20, 11, 0, 2, 2, &[(-1, -1, -1)]), (23, 11, 0, 5, 1, &[(-1, -1, -1)])];

/// The Northern Irish First Division's last fourteen matchdays: the Premier's dates moved to weekday 6 (the 11 April
/// midweek round the same).
pub(crate) const NORTHERN_IRISH_FIRST_END: [FraThirdLeagueRound; 14] = [
    (6, 0, 1, 6, 1, &[(-1, -1, -1)]), // 22: 6 jan (+1)
    (13, 0, 1, 6, 1, &[(-1, -1, -1)]), // 23: 13 jan (+1)
    (17, 0, 1, 6, 1, &[(-1, -1, -1)]), // 24: 17 jan (+1)
    (27, 0, 1, 6, 1, &[(-1, -1, -1)]), // 25: 27 jan (+1)
    (3, 1, 1, 6, 1, &[(-1, -1, -1)]), // 26: 3 feb (+1)
    (10, 1, 1, 6, 1, &[(-1, -1, -1)]), // 27: 10 feb (+1)
    (24, 1, 1, 6, 1, &[(-1, -1, -1)]), // 28: 24 feb (+1)
    (3, 2, 1, 6, 1, &[(-1, -1, -1)]), // 29: 3 mar (+1)
    (17, 2, 1, 6, 1, &[(-1, -1, -1)]), // 30: 17 mar (+1)
    (31, 2, 1, 6, 1, &[(-1, -1, -1)]), // 31: 31 mar (+1)
    (11, 3, 1, 2, 2, &[(-1, -1, -1)]), // 32: 11 apr (+1)
    (14, 3, 1, 6, 1, &[(-1, -1, -1)]), // 33: 14 apr (+1)
    (21, 3, 1, 6, 1, &[(-1, -1, -1)]), // 34: 21 apr (+1)
    (28, 3, 1, 6, 1, &[(-1, -1, -1)]), // 35: 28 apr (+1)
];

/// The Northern Irish promotion play-off: one round of two clubs over two legs seven days apart, drawn on 29 April and
/// first played on 5 May of the next year (weekday 3); code 0xa0, tie rule 3 [inference: away goals]; category 5; no
/// prize.
pub(crate) const NORTHERN_IRISH_PLAY_OFF: EngCcCupCupRound = cql10r((0x1d, 3, 1, 0), (5, 4, 1, 3, 1, 0), 0xa0, (0, 0, 3), 5, (2, 1, 2, 0), (0, 2, 7), (0, 0, 0)); // mwa20: the play-off on 5 May

/// The Northern Irish First Division's constructor: the vtable 0x96db64, discipline rule
/// `discipline_rule::NORTHERN_IRELAND`, one extra stage (the promotion play-off), NirFirst::set_up_rules (0x78bd70) and
/// NirFirst::create_table (0x78bc50), the lines 0x49, 0x50, 0x57, 0x60 and 0x67 of nir_first.cpp.
pub(crate) const NORTHERN_IRISH_FIRST_CONSTRUCTOR: IrishLeagueConstructor = IrishLeagueConstructor { vtable: 0x96db64, discipline: discipline_rule::NORTHERN_IRELAND,
    play_off_stage: true, reset_ten_slots: false, rules: 0x78bd70, table: 0x78bc50, file: 0xa6965c, rows: [0x49, 0x50, 0x57, 0x60, 0x67] };

/// The Northern Irish First Division's rules: four meetings, the tie-breaks 1, 2 and 4, 3 points for a win and 1 for a
/// draw, match category 2, club sides, one promoted directly and one to the promotion play-off, no relegation, 3
/// substitutes on the bench and 3 substitutions, the squad flags 2; the Premier Division above, none below.
pub(crate) const NORTHERN_IRISH_FIRST_RULES: IrishLeagueRules = IrishLeagueRules {
    writes: &[(league::LEGS, 2, 4), (league::TIEBREAKS + 2, 1, 4), (league::WIN_POINTS, 1, 3), (league::DRAW_POINTS, 1, 1), (league::MATCH_CATEGORY, 1, 2),
        (league::CLUB_SIDES, 1, 1), (league::TIEBREAKS, 1, 1), (league::TIEBREAKS + 1, 1, 2),
        (league::PROMOTED_COUNT, 1, 1), (league::PROMOTION_PLAYOFF_COUNT, 1, 1), (league::RELEGATION_PLAYOFF_COUNT, 1, 0), (league::RELEGATED_COUNT, 1, 0), // mwa10: one up, one to the play-off
        (league::SUBSTITUTES_NAMED, 1, 3), (league::SUBSTITUTIONS_ALLOWED, 1, 3), (league::SQUAD_FLAGS, 1, 2)],
    upper: Some(KEY_CLUB_COMP_NORTHERN_IRELAND_PREMIER_DIVISION),
    lower: None,
};

/// Destroys the Northern Irish First Division: the table, the round dates, every stage up to the current one, the
/// stage vector (freed and cleared) and the statistics, then League::~League (`drop_stats_league` with the vtable
/// 0x96db64).
/// Original: `NirFirst::~NirFirst` (0x78b250, nir_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_nir_first(this: usize) {
    drop_stats_league(this, 0x96db64);
}

/// The scalar deleting destructor of the Northern Irish First Division (`delete_through`).
/// Original: `NirFirst::scalar_deleting_destructor` (0x78b230, nir_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_nir_first(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x78b250)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_nir_first(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_NIR_FIRST)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_nir_first(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_NIR_FIRST)(this, flags)
}

/// Updates the staff records by a club's outcome in the Northern Irish First Division and its play-off against the
/// Premier Division (`first_division_update_staff_records` with `NORTHERN_IRISH_PLAY_OFF_DIVISIONS`).
/// Original: `NirFirst::update_staff_records_for_status` (0x78c300, nir_first.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn nir_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    first_division_update_staff_records(this, club, status, stage, &NORTHERN_IRISH_PLAY_OFF_DIVISIONS)
}

/// Writes the news text of a club's fate in the Northern Irish First Division and its play-off
/// (`first_division_fate_news_text` with `NORTHERN_IRISH_PLAY_OFF_DIVISIONS`).
/// Original: `NirFirst::build_fate_news_text` (0x78c4f0, nir_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn nir_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, division: u32, a8: u32, news: u32, text: usize) {
    first_division_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, text, &NORTHERN_IRISH_PLAY_OFF_DIVISIONS)
}

/// The club's progress codes in the Northern Irish First Division (`first_division_set_club_progress` with
/// `NORTHERN_IRISH_PLAY_OFF_DIVISIONS`: the league band 2, best 2 → 1 and worst 2 → 3; a Premier club in the play-off 1 → 8 and
/// 2 → 10, in the Premier's statistics).
/// Original: `NirFirst::set_club_progress` (0x78c670, nir_first.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn nir_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    first_division_set_club_progress(this, club, stage, current, best, worst, &NORTHERN_IRISH_PLAY_OFF_DIVISIONS)
}

/// Comparer for `nir_first_update_staff_records_for_status` (`compare_first_division_update_staff_records`).
pub(crate) unsafe extern "thiscall" fn compare_nir_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> u32>(IDX_NIR_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS);
    compare_first_division_update_staff_records("nir_first_update_staff_records_for_status", this, club, status, stage, &NORTHERN_IRISH_PLAY_OFF_DIVISIONS, || o(this, club, status, stage, a4, a5, a6))
}

/// Comparer for `nir_first_build_fate_news_text` (`compare_first_division_fate_news_text`).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_nir_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, division: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_NIR_FIRST_BUILD_FATE_NEWS_TEXT);
    compare_first_division_fate_news_text("nir_first_build_fate_news_text", this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, text, &NORTHERN_IRISH_PLAY_OFF_DIVISIONS,
        |t| o(this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, t));
}

/// Comparer for `nir_first_set_club_progress` (`compare_first_division_club_progress`).
pub(crate) unsafe extern "thiscall" fn compare_nir_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_NIR_FIRST_SET_CLUB_PROGRESS);
    compare_first_division_club_progress("nir_first_set_club_progress", this, club, stage, &NORTHERN_IRISH_PLAY_OFF_DIVISIONS, || o(this, club, stage, current, best, worst),
        || nir_first_set_club_progress(this, club, stage, current, best, worst));
}

/// The body of the First Division status updates (`first_division_status_plan`): the record on the Staff_Records object
/// (`G_STAFF_RECORDS`) with this competition unless named, then the row status; returns the plan's value.
pub(crate) unsafe fn first_division_update_staff_records(this: usize, club: usize, status: u32, stage: u32, d: &FirstDivisionPlayOff) -> u32 {
    let l = League(this);
    let p = first_division_status_plan(l, club, status as u8, stage as u8, d);
    let (records, comp) = (read_usize(G_STAFF_RECORDS), l.competition().addr());
    match p.record {
        FirstDivisionRecord::None => {}
        FirstDivisionRecord::Champions => exe::staff_records_add_league_champions_record(records, club, comp),
        FirstDivisionRecord::Promotion(weight) => {
            covered!("cx12_9 first division promotion");
            exe::staff_records_add_promotion_record(records, club, comp, weight);
        }
        FirstDivisionRecord::PlayOffPlace => exe::staff_records_add_qualified_for_round_record(records, club, comp, 0, 0xa0, 0x28),
        FirstDivisionRecord::Relegation(from) => {
            covered!("cx12_9 relegation record");
            exe::staff_records_add_relegation_record(records, club, from);
        }
    }
    if let Some(s) = p.status {
        LeagueTableRow(p.row).set_status(s);
    }
    p.result
}

/// The comparer of the First Division status updates: only the original (it adds the records); the plan, made before,
/// must give the same return and row status.
pub(crate) unsafe fn compare_first_division_update_staff_records(name: &str, this: usize, club: usize, status: u32, stage: u32, d: &FirstDivisionPlayOff, original: impl FnOnce() -> u32) -> u32 {
    let p = first_division_status_plan(League(this), club, status as u8, stage as u8, d);
    let r = original();
    let row_ok = p.status.map_or(true, |s| LeagueTableRow(p.row).status() == s);
    SCOREBOARD.record(r == p.result && row_ok, || format!("{}({:#x}, {:#x}, status {}, stage {}): original {:#x} copy {:?}", name, this, club, status as u8, stage as u8, r, p));
    r
}

/// The body of the First Division fate news texts. With a news item (`news`) the base text first
/// (`exe::comp_build_fate_news_text` with a7 = 0), and then, without returning: when `division` (the 7th argument, the
/// status update's result) is the Premier Division's id, outcome 1 in the play-off (stage 0) "{club} avoid relegation"
/// and any other "{club} relegated"; otherwise outcome 1 at stage 0 "{club} win promotion" (`group_qualify_text`: the
/// club's gender twice and short name, set as the text with the club's link) and anything else the base text again.
///
/// Defect of the original: with a news item and a fate of none of the play-off texts, the base text runs twice; with
/// a play-off text, the base text is written first and then replaced.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn first_division_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, division: u32, a8: u32, news: u32, text: usize, d: &FirstDivisionPlayOff) {
    if news != 0 {
        exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, fixture, a6, 0, a8, news, text);
    }
    match first_division_fate_template(outcome as u8, stage as u8, division == read_u32(d.premier)) {
        Some(template) => {
            covered!("cx12_9 play-off fate text");
            group_qualify_text(club_id, template, text)
        }
        None => exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, fixture, a6, 0, a8, news, text),
    }
}

/// The comparer of the First Division fate texts: without a news item, on the play-off texts, side by side
/// (`compare_text_writer`); the other paths only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn compare_first_division_fate_news_text(name: &str, this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, division: u32, a8: u32, news: u32, text: usize,
        d: &FirstDivisionPlayOff, original: impl Fn(usize)) {
    if news != 0 || text == 0 || first_division_fate_template(outcome as u8, stage as u8, division == read_u32(d.premier)).is_none() {
        return original(text);
    }
    compare_text_writer(text, || original(text), |t| first_division_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, t, d),
        || format!("{}(club {}, outcome {}, stage {}, division {})", name, club_id, outcome as u8, stage as u8, division));
}

/// The body of the First Division club progress: the club's entry in this competition's statistics
/// (`exe::comp_stats_find_club_entry`, unchecked) gets the current, best and worst codes. Stage 0xff (the league):
/// best `band` becomes `band` − 1 and worst `band` becomes `band` + 1. Stage 0 (the play-off): a Premier Division club
/// (its `club::DIVISION` id is the Premier's) writes into its entry in the Premier Division's statistics, each code 1
/// becoming `premier_codes[0]` and 2 `premier_codes[1]`; a First Division club doubles its three codes. Other stages:
/// the codes as they come.
pub(crate) unsafe fn first_division_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32, d: &FirstDivisionPlayOff) {
    let mut e = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let (mut c, mut b, mut w) = (current as u8, best as u8, worst as u8);
    match stage as u8 {
        0xff => {
            if b == d.band {
                b = d.band - 1;
            }
            if w == d.band {
                w = d.band + 1;
            }
        }
        0 if read_u32(Club(club).division().addr()) == read_u32(d.premier) => {
            covered!("cx12_9 premier club play-off progress");
            e = exe::comp_stats_find_club_entry(League(comp_object_of_key(d.premier)).comp_stats(), club);
            let map = |v: u8| match v {
                1 => d.premier_codes[0],
                2 => d.premier_codes[1],
                _ => v,
            };
            (c, b, w) = (map(c), map(b), map(w));
        }
        0 => {
            covered!("cx12_9 first division club play-off progress");
            (c, b, w) = (c << 1, b << 1, w << 1); // cx12_9: the First Division club doubles its codes
        }
        _ => {}
    }
    write_u8(e + comp_stats_club::CURRENT_POSITION, c);
    write_u8(e + comp_stats_club::BEST_POSITION, b);
    write_u8(e + comp_stats_club::WORST_POSITION, w);
}

/// The comparer of the First Division club progress: side by side on the 3 bytes of the entry written (the Premier
/// Division's for a Premier club in the play-off).
pub(crate) unsafe fn compare_first_division_club_progress(name: &str, this: usize, club: usize, stage: u32, d: &FirstDivisionPlayOff, original: impl FnOnce(), copy: impl FnOnce()) {
    let premier_club = stage as u8 == 0 && read_u32(Club(club).division().addr()) == read_u32(d.premier);
    let stats = if premier_club { League(comp_object_of_key(d.premier)).comp_stats() } else { League(this).comp_stats() };
    let e = exe::comp_stats_find_club_entry(stats, club);
    if e == 0 {
        return original();
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side_light(&[(e + comp_stats_club::CURRENT_POSITION, 3)], original, copy);
    SCOREBOARD.record(same, || format!("{}({:#x}, {:#x}, stage {}) original={:x?} rust={:x?}", name, this, club, stage as u8, mo, mr));
}

/// The plan of the First Division status update (no side effects); the status and the stage are bytes.
///
/// Stage 0xff (the league): status 5 is the title, 0 promotion (weight 0x64), 1 a play-off place, 3 relegation from this
/// division; 0. Any other stage (the play-off): a First Division club (its `club::DIVISION` id is the First's) in this
/// table (none: 0) goes up with status 1 (promotion weight 0x32, row status 0) or stays (row 0xfe), returning the First
/// Division's id; any other club, in the Premier Division's table (none: 0), stays up with status 1 (row 0xfe) or goes
/// down (relegation from the `relegated_from` record, row status 3), returning the Premier Division's id.
pub(crate) unsafe fn first_division_status_plan(l: League, club: usize, status: u8, stage: u8, d: &FirstDivisionPlayOff) -> FirstDivisionPlan {
    let plan = |record, row, status, result| FirstDivisionPlan { record, row, status, result };
    if stage == 0xff {
        let record = match status {
            5 => FirstDivisionRecord::Champions,
            0 => FirstDivisionRecord::Promotion(0x64),
            1 => FirstDivisionRecord::PlayOffPlace,
            3 => FirstDivisionRecord::Relegation(l.competition().addr()),
            _ => FirstDivisionRecord::None,
        };
        return plan(record, 0, None, 0);
    }
    let first_id = read_u32(d.first);
    if read_u32(Club(club).division().addr()) == first_id {
        let row = first_division_table_row(l, club);
        if row == 0 {
            return plan(FirstDivisionRecord::None, 0, None, 0);
        }
        return if status == 1 {
            plan(FirstDivisionRecord::Promotion(0x32), row, Some(0), first_id)
        } else {
            plan(FirstDivisionRecord::None, row, Some(0xfe), first_id)
        };
    }
    let premier_id = read_u32(d.premier);
    let row = first_division_table_row(League(comp_object_of_key(d.premier)), club);
    if row == 0 {
        return plan(FirstDivisionRecord::None, 0, None, 0);
    }
    if status == 1 {
        plan(FirstDivisionRecord::None, row, Some(0xfe), premier_id)
    } else {
        let record = read_usize(G_CLUB_COMP_TABLE) + read_usize(d.relegated_from) * 0x6b; // the competition record
        plan(FirstDivisionRecord::Relegation(record), row, Some(3), premier_id) // cx12_9: the Premier club goes down
    }
}

/// The play-off text a fate gets (`first_division_fate_news_text`), or None for the base text.
pub(crate) fn first_division_fate_template(outcome: u8, stage: u8, premier_club: bool) -> Option<usize> {
    match (outcome, stage, premier_club) {
        (1, 0, true) => Some(PLAY_OFF_AVOID_RELEGATION_TEXT),
        (1, 0, false) => Some(PLAY_OFF_WIN_PROMOTION_TEXT), // cx12_9: the First Division club goes up
        (_, _, true) => Some(PLAY_OFF_RELEGATED_TEXT),
        _ => None,
    }
}

/// The club's row in a league table (`league::CLUB_COUNT` rows, signed), or 0.
pub(crate) unsafe fn first_division_table_row(l: League, club: usize) -> usize {
    (0..l.club_count().max(0) as usize).map(|k| l.table() + k * league_table_row::SIZE).find(|&r| LeagueTableRow(r).club() as usize == club).unwrap_or(0)
}

/// The Northern Irish First Division and Premier Division. Defect of the original: the relegation record of a Premier
/// club that loses the play-off names the Republic of Ireland's Premier Division (`KEY_CLUB_COMP_IRISH_PREMIER_DIVISION`)
/// instead of the Northern Irish one.
pub(crate) const NORTHERN_IRISH_PLAY_OFF_DIVISIONS: FirstDivisionPlayOff = FirstDivisionPlayOff {
    premier: KEY_CLUB_COMP_NORTHERN_IRELAND_PREMIER_DIVISION,
    first: KEY_CLUB_COMP_NORTHERN_IRELAND_FIRST_DIVISION,
    relegated_from: KEY_CLUB_COMP_IRISH_PREMIER_DIVISION, // cx12_9: the original's key (the Republic's)
    band: 2,
    premier_codes: [8, 0xa],
};

/// What the First Division status update does: the record, the row (0 for none) and its new status, and the value
/// returned.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FirstDivisionPlan {
    pub(crate) record: FirstDivisionRecord,
    pub(crate) row: usize,
    pub(crate) status: Option<u8>,
    pub(crate) result: u32,
}

/// "{club} avoid relegation", "{club} win promotion", "{club} relegated".
pub(crate) const PLAY_OFF_AVOID_RELEGATION_TEXT: usize = 0x987594;

pub(crate) const PLAY_OFF_WIN_PROMOTION_TEXT: usize = 0x989c18;

pub(crate) const PLAY_OFF_RELEGATED_TEXT: usize = 0x989d78;

/// The divisions of a First Division whose champion plays the Premier Division's second last for a place (Northern
/// Ireland, Norway): the database keys of the Premier and the First Division, the key whose competition record names
/// the relegation of a Premier club that loses the play-off, and the progress codes of the play-off (a Premier club's
/// best, worst and current code 1 and 2 become `premier_codes`; the league band starts at `band`).
pub(crate) struct FirstDivisionPlayOff {
    pub(crate) premier: usize,
    pub(crate) first: usize,
    pub(crate) relegated_from: usize,
    pub(crate) band: u8,
    pub(crate) premier_codes: [u8; 2],
}

/// The staff record a First Division outcome adds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum FirstDivisionRecord {
    None,
    Champions,
    /// Promotion with the given weight (0x64 for the title race, 0x32 through the play-off).
    Promotion(u32),
    /// A play-off place (Staff_Records::add_qualified_for_round_record with 0, 0xa0, 0x28).
    PlayOffPlace,
    /// Relegation from the given competition record.
    Relegation(usize),
}
