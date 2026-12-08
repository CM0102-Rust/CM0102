use super::*;

/// Builds the Norwegian First Division: discipline rule 21 (the Norwegian league one) and one stage after the league
/// (the promotion play-off); with no saved state, the rules, the table, the fixtures, the order, the stats and the
/// predicted positions.
///
/// `NorFirst::NorFirst(year, record)`: `construct_league_with_stages` with vtable 0x96de20, discipline byte 0x15, one
/// extra stage (malloc of 4), `NorFirst::set_up_rules` (0x790b00) and `NorFirst::create_table` (0x7909a0); the boxes of
/// nor_first.cpp lines 0x49, 0x50, 0x57, 0x60, 0x67; League::set_predicted_positions at the end.
/// Original: `NorFirst::NorFirst` (0x78fd40, nor_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_nor_first(this: usize, year: u32, record: usize) -> usize {
    construct_league_with_stages(League(this), year, record, &NORWEGIAN_FIRST_DIVISION)
}

/// Comparer for `construct_nor_first`.
pub(crate) unsafe extern "thiscall" fn compare_construct_nor_first(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_NOR_FIRST);
    compare_league_with_stages_ctor("construct_nor_first", League(this), year, record, &NORWEGIAN_FIRST_DIVISION, || o(this, year, record))
}

/// Sets up the rules of the Norwegian First Division (16 clubs): two legs, 3 points for a win; the top 2 go up, the
/// 3rd plays the promotion play-off against the Premier Division's 12th and the bottom 4 go down; 7 substitutes and 3
/// substitutions.
///
/// `NorFirst::set_up_rules()`: the writes of `norwegian_first_rules` (the bands 2 / 1 / 0 / 4, the Premier Division
/// above, nothing below) and the main-stage round table (virtual `comp_vtable::CREATE_SCHEDULE`) into
/// `league::ROUND_DATES`. Returns 1.
/// Original: `NorFirst::set_up_rules` (0x790b00, nor_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nor_first_set_up_rules(this: usize) -> u32 {
    covered!("mwe_3 norwegian first division rules");
    eng_prm_apply_league_rules(League(this), &norwegian_first_rules())
}

/// Comparer for `nor_first_set_up_rules`.
pub(crate) unsafe extern "thiscall" fn compare_nor_first_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_NOR_FIRST_SET_UP_RULES);
    eng_prm_compare_league_rules("nor_first_set_up_rules", League(this), norwegian_first_rules(), || o(this), || nor_first_set_up_rules(this))
}

/// Creates the Norwegian First Division table: 16 clubs; when the database has exactly 14 clubs in the division, 14
/// clubs and only 2 relegated; those of the division in database order; no prize fund nor TV money.
///
/// `NorFirst::create_table()`: `.set_club_count()` = 16 and the table (`exe::crt_malloc` of 0x3b0, the size of 16
/// rows in any case; out of memory: the box of nor_first.cpp (0xa69740) line 0x251 and 0); the division's clubs counted
/// over the whole database (`norwegian_first_division_count`, a byte); with exactly 14: `.set_club_count()` = 14,
/// `league::RELEGATED_COUNT` = 2 and `league::GAMES_PER_CLUB` = −1 (to be recomputed); then the clubs of
/// `KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION` in database order; returns 1 if it filled, otherwise 0.
/// Original: `NorFirst::create_table` (0x7909a0, nor_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nor_first_create_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(0x10);
    if !allocate_first_division_table(this, 0x3b0, 0xa69740, 0x251) {
        return 0;
    }
    if norwegian_first_division_count() == 0xe { // mwe7: the 14-club Norwegian First Division
        covered!("mwe_7 norwegian first division of 14");
        this.set_club_count(0xe);
        this.set_relegated_count(2);
        this.set_games_per_club(0xffffu16 as i16);
    }
    covered!("mwe_7 norwegian first division table");
    fill_first_division_rows(this, |c| club_in_division(c, KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION)) as u32
}

/// Comparer for `nor_first_create_table`: the size by the count of the division's clubs (14 when exactly 14,
/// otherwise 16), and with 14 also `league::RELEGATED_COUNT` = 2.
pub(crate) unsafe extern "thiscall" fn compare_nor_first_create_table(this: usize) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_NOR_FIRST_CREATE_TABLE);
    let fourteen = norwegian_first_division_count() == 0xe;
    let r = compare_first_division_table("nor_first_create_table", this, if fourteen { 0xe } else { 0x10 }, |c| club_in_division(c, KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION), || o(this.addr()));
    if fourteen {
        let ok = this.relegated_count() == 2;
        SCOREBOARD.record(ok, || format!("nor_first_create_table({:#x}) 14 clubs, relegated {}", this.addr(), this.relegated_count()));
    }
    r
}

/// The Norwegian First Division turnover: the same as the Superettan's, with `NorFirst::create_table` (0x7909a0) and the
/// boxes of nor_first.cpp (0xa69740) at 0x2c9, 0x2d0, 0x2d6, 0x2dd.
/// Original: `NorFirst::start_new_season` (0x790b90, nor_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nor_first_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x7909a0, 0xa69740, [0x2c9, 0x2d0, 0x2d6, 0x2dd], 1) { // mwe9: the Norwegian First Division next year
        return 0;
    }
    covered!("mwe_9 norwegian first division turnover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `nor_first_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_nor_first_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_NOR_FIRST_START_NEW_SEASON);
    compare_state_league_new_season("nor_first_start_new_season", League(this), || o(this))
}

/// Moves the Norwegian First Division to the next stage once the Tippeligaen is complete: the same as the Superettan's
/// (nor_first.cpp line 0x2fa, `KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION`, `NorFirst::create_play_off_stage` 0x790e20).
/// Original: `NorFirst::advance_stage` (0x790d50, nor_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nor_first_advance_stage(this: usize) {
    advance_first_division_stage(League(this), 0xa69740, 0x2fa, KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION, 0x790e20);
}

/// Comparer for `nor_first_advance_stage`.
pub(crate) unsafe extern "thiscall" fn compare_nor_first_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_NOR_FIRST_ADVANCE_STAGE);
    compare_first_division_advance("nor_first_advance_stage", League(this), || o(this))
}

/// The Norwegian promotion play-off (stage 0): the Norwegian First Division club with the promotion play-off status
/// (the 3rd) against the Tippeligaen club with the relegation play-off status (the 12th), as a cup tie.
///
/// `NorFirst::create_play_off_stage()`: the list of 2 (`exe::crt_malloc` of 8; out of memory: the box of nor_first.cpp
/// (0xa69740) line 0x326 and return). Slot 0 = the club of the LAST First Division row with status
/// `table_status::PROMOTION_PLAYOFF` (the loop does not stop at the first; the count re-read each turn); none: the box
/// of line 0x336 and return (the list is not freed). Slot 1 = the club of the last Tippeligaen row
/// (`G_COMP_OBJECT_TABLE` by the id of `KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION`, League::get_table_row
/// `exe::league_get_table_row`, called twice for the chosen row) with status `table_status::RELEGATION_PLAYOFF`; a
/// Tippeligaen without clubs, or with no such row, ends it silently (the list is not freed). Then the stage
/// (`build_two_club_play_off`: the round table of stage 0, the Cup_Stage of the 2 clubs into the first slot, the list
/// and the round table freed); with no stage, the box of line 0x357; otherwise Cup::set_up_round
/// (`exe::cup_set_up_round` with 0). Unlike the Superettan's, it does not write `.current_stage()` (the advance already
/// set it to 0).
/// Original: `NorFirst::create_play_off_stage` (0x790e20, nor_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nor_first_create_play_off_stage(this: usize) {
    let this = League(this);
    let list = exe::crt_malloc(8);
    if list == 0 {
        return show_error_at(0xa69740, 0x326);
    }
    let Some(c) = last_row_club_with_status(this, table_status::PROMOTION_PLAYOFF) else { // mwe11: the Norwegian play-off club
        return show_error_at(0xa69740, 0x336);
    };
    write_usize(list, c);
    let Some(c) = last_premier_row_club_with_status(KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION, table_status::RELEGATION_PLAYOFF) else {
        return;
    };
    write_usize(list + 4, c);
    covered!("mwe_11 norwegian play-off");
    let stage = build_norwegian_play_off(this, list);
    if stage == 0 {
        return show_error_at(0xa69740, 0x357);
    }
    exe::cup_set_up_round(stage, 0);
}

/// Comparer for `nor_first_create_play_off_stage`: only the original runs (it allocates and draws); the planned
/// clubs (the last rows with each status) against the stage, when both exist.
pub(crate) unsafe extern "thiscall" fn compare_nor_first_create_play_off_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_NOR_FIRST_CREATE_PLAY_OFF_STAGE);
    let l = League(this);
    let plan = [last_row_club_with_status(l, table_status::PROMOTION_PLAYOFF), last_premier_row_club_with_status(KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION, table_status::RELEGATION_PLAYOFF)];
    o(this);
    if plan.iter().all(|c| c.is_some()) {
        let stage = Cup(read_usize(l.stages()));
        let ok = !stage.is_null() && stage.team_count() == 2 && {
            let list = stage.team_table();
            let mut found = [read_usize(list), read_usize(list + 6)];
            let mut want = [plan[0].unwrap(), plan[1].unwrap()];
            found.sort_unstable();
            want.sort_unstable();
            found == want
        };
        SCOREBOARD.record(ok, || format!("nor_first_create_play_off_stage({:#x}) plan={:x?} stage={:#x}", this, plan, stage.addr()));
    }
}

/// The rule writes of the Norwegian First Division (Adeccoligaen, 16 clubs; 14 when the database has only 14), in the
/// original's order.
///
/// Two legs, 3 points for a win and 1 for a draw, league matches, club sides; tie-breaks goal difference, goals for and
/// code 3; 2 promoted directly and 1 to the promotion play-off (the 3rd against the Premier Division's 12th), no
/// relegation play-off and 4 relegated (no division below: −1); the Premier Division above; 3 substitutions, the squad
/// flags 2 and 7 substitutes named. It does not touch the match rule flags nor the round draw rules.
pub(crate) unsafe fn norwegian_first_rules() -> Vec<(usize, u8, u32)> {
    let mut v = vec![(league::LEGS, 2, 2), (league::WIN_POINTS, 1, 3), (league::DRAW_POINTS, 1, 1), (league::MATCH_CATEGORY, 1, 2), (league::CLUB_SIDES, 1, 1)];
    v.extend_from_slice(&[(league::TIEBREAKS, 1, 1), (league::TIEBREAKS + 1, 1, 2), (league::TIEBREAKS + 2, 1, 3)]);
    v.push((league::PROMOTED_COUNT, 1, 2)); // mwe3: the Norwegian First Division promotes 2
    v.extend_from_slice(&[(league::PROMOTION_PLAYOFF_COUNT, 1, 1), (league::RELEGATION_PLAYOFF_COUNT, 1, 0), (league::RELEGATED_COUNT, 1, 4)]);
    v.extend_from_slice(&[(league::SUBSTITUTIONS_ALLOWED, 1, 3), (league::UPPER_DIVISION_ID, 4, read_usize(KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION) as u32), (league::SQUAD_FLAGS, 1, 2)]);
    v.extend_from_slice(&[(league::LOWER_DIVISION_ID, 4, 0xffff_ffff), (league::SUBSTITUTES_NAMED, 1, 7)]);
    v
}

/// True if the club's division (`club::DIVISION`) is the competition of id `g`.
pub(crate) unsafe fn club_in_division(c: usize, g: usize) -> bool {
    let c = Club(c);
    let comp = c.division().addr();
    comp != 0 && read_usize(comp) == read_usize(g)
}

/// How many clubs of the Norwegian First Division the database has (a byte counter over all the clubs).
pub(crate) unsafe fn norwegian_first_division_count() -> u8 {
    let mut n: u8 = 0;
    let mut i: i16 = 0;
    let mut c = read_usize(G_CLUB_TABLE);
    while (i as i32) < read_usize(G_CLUB_COUNT) as i32 {
        if club_in_division(c, KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION) {
            n = n.wrapping_add(1);
        }
        i = i.wrapping_add(1);
        c = c.wrapping_add(club::SIZE);
    }
    n
}

/// The club of the last table row (a signed word count, re-read each turn) of `league` whose status is `status`.
pub(crate) unsafe fn last_row_club_with_status(league: League, status: u8) -> Option<usize> {
    let mut found = None;
    let mut i = 0i32;
    while i < league.club_count() as i32 {
        let r = league.table() + i as usize * league_table_row::SIZE;
        if read_u8(r + league_table_row::STATUS) == status {
            found = Some(read_usize(r));
        }
        i += 1;
    }
    found
}

/// The club of the last row of the Premier Division of key `premier` (League::get_table_row, twice for the chosen row)
/// whose status is `status`; None without clubs or without such a row.
pub(crate) unsafe fn last_premier_row_club_with_status(premier: usize, status: u8) -> Option<usize> {
    let p = League(comp_by_global(premier));
    let mut found = None;
    let mut i = 0i32;
    while i < p.club_count() as i32 {
        if read_u8(exe::league_get_table_row(p, i) + league_table_row::STATUS) == status {
            found = Some(read_usize(exe::league_get_table_row(p, i)));
        }
        i += 1;
    }
    found
}

/// The Cup_Stage of the two clubs of `list` into the first stage slot (the same steps as the Superettan's: the round
/// table of stage 0 by virtual `comp_vtable::CREATE_SCHEDULE`, operator new of 0xb2, Cup_Stage::Cup_Stage(league, 2,
/// list, rounds, competition, round table, year, 0, 1, extra, 0x14, 0, 0, 0, 0), the slot written, the list and the
/// round table freed); returns the slot.
pub(crate) unsafe fn build_norwegian_play_off(this: League, list: usize) -> usize {
    let table: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let t = table(this.addr(), 0, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    // simplification: the original pushes the rounds, the extra and the year as dwords with garbage above the word;
    // the constructor only reads the words.
    let stage = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this.addr(), 2, list, rounds as u16 as u32, this.competition().addr(), t, this.year() as u16 as u32, 0, 1, extra as u16 as u32, 0x14, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(this.stages(), stage);
    exe::crt_free(list);
    exe::crt_free(t);
    read_usize(this.stages())
}

/// The Norwegian First Division: discipline rule 21, one stage after the league (the promotion play-off against the
/// Premier Division), nor_first.cpp (0xa69740) lines 0x49, 0x50, 0x57, 0x60, 0x67.
pub(crate) const NORWEGIAN_FIRST_DIVISION: LeagueWithStages = LeagueWithStages {
    division: LeagueDivision { vtabela: 0x96de20, discipline: discipline_rule::NORWAY_LEAGUE, rules: 0x790b00, table: 0x7909a0, file: 0xa69740, rows: [0x49, 0x50, 0x57, 0x60, 0x67], low: false },
    stages: 1, // mwe2: the Norwegian play-off stage
    finish: None,
};

/// Destroys the Norwegian First Division: the table, the round dates, every stage up to the current one, the stage
/// vector (freed and cleared) and the statistics, then League::~League (`drop_stats_league` with the vtable
/// 0x96de20).
/// Original: `NorFirst::~NorFirst` (0x78ff80, nor_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_nor_first(this: usize) {
    covered!("cx12_2 norwegian first division destroyed");
    drop_stats_league(this, 0x96de20);
}

/// The scalar deleting destructor of the Norwegian First Division (`delete_through`).
/// Original: `NorFirst::scalar_deleting_destructor` (0x78ff60, nor_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_nor_first(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x78ff80)
}

/// Comparers of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_nor_first(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_NOR_FIRST)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_nor_first(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_NOR_FIRST)(this, flags)
}

/// The Norwegian First Division schedule. Stage −1: 30 rounds when 16 clubs have the First Division as their
/// `club::DIVISION` (all the clubs of the database, `G_CLUB_COUNT`, counted), otherwise 26, from 19 April to 4 October;
/// past the rounds, a count different from the rounds written shows the box at line 0x211 (never with these tables).
/// Stage 0: the play-off (`*out` (when given) = 0, `*rounds` = 1, `*extra` = 0, a cup round table of 0x68 bytes with
/// `NORWEGIAN_PLAY_OFF`; out of memory the box at line 0x224 and 0). Other stages: 0.
///
/// Defect of the original: with 16 clubs, 17 June is written for two rounds in a row.
/// Original: `NorFirst::create_schedule` (0x790040, nor_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn nor_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let this = League(this);
    match stage as u8 {
        0xff => {
            let first = read_u32(KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION);
            let mut clubs = 0i16;
            for k in 0..read_i32(G_CLUB_COUNT).max(0) as isize {
                let division = club_at(k).division().addr();
                if division != 0 && read_u32(division) == first {
                    clubs = clubs.wrapping_add(1);
                }
            }
            let (n, end): (i16, &[NorwayRound]) = if clubs == 0x10 { (0x1e, &NORWEGIAN_FIRST_END_16) } else { (0x1a, &NORWEGIAN_FIRST_END_14) }; // cx12_13: 16 clubs, 30 rounds
            let (t, written) = norway_league_schedule(this, n, rounds, extra, out, &NORWEGIAN_FIRST_START, end, 0xa69740, 0xc1);
            if t != 0 && written as i16 != n {
                show_error_at(0xa69740, 0x211);
            }
            covered!("cx12_13 norwegian first schedule");
            t
        }
        0 => {
            if !out.is_null() {
                *out = 0;
            }
            *rounds = 1;
            *extra = 0;
            let t = exe::crt_malloc(0x68);
            if t == 0 {
                show_error_at(0xa69740, 0x224);
                return 0;
            }
            covered!("cx12_13 norwegian play-off round");
            eng_cc_cup_write_cup_round(t, 0, &NORWEGIAN_PLAY_OFF, this.year() as i32 as u32);
            t
        }
        _ => 0,
    }
}

/// Comparer for `nor_first_create_schedule`: the same.
pub(crate) unsafe extern "thiscall" fn compare_nor_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_NOR_FIRST_CREATE_SCHEDULE);
    compare_c1_schedule("nor_first_create_schedule", stage, rounds, extra, out, || o(this, stage, rounds, extra, out), |r, e, l| nor_first_create_schedule(this, stage, r, e, l))
}

/// The rounds of a Norwegian league season (`start`, the two spring choices (late April, mid-May), the rounds of
/// early May between them, and `end`) into a fresh table of `n` rounds. `*out` (when given) = 1, `*rounds` = n,
/// `*extra` = 0; out of memory, the error box at `row` of `file` and 0. Returns the table and the rounds written.
pub(crate) unsafe fn norway_league_schedule(this: League, n: i16, rounds: *mut i16, extra: *mut i16, out: *mut i32, start: &[NorwayRound], end: &[NorwayRound], file: usize, row: u32) -> (usize, i32) {
    if !out.is_null() {
        *out = 1;
    }
    *rounds = n;
    *extra = 0;
    let t = exe::crt_malloc(n as u32 * 0x41);
    if t == 0 {
        show_error_at(file, row);
        return (0, 0);
    }
    let year = this.year() as u16 as u32;
    let mut k = 0;
    write_norway_rounds(t, year, &mut k, start);
    write_norway_choice(t, year, &mut k, (30, 3, -1), (3, 4, 6), &NORWAY_LATE_APRIL_NEAR, &NORWAY_LATE_APRIL_FAR); // cx12_13: 30 April or 3 May
    write_norway_rounds(t, year, &mut k, &NORWAY_EARLY_MAY);
    write_norway_choice(t, year, &mut k, (13, 4, 2), (16, 4, -1), &NORWAY_MID_MAY_NEAR, &NORWAY_MID_MAY_FAR);
    write_norway_rounds(t, year, &mut k, end);
    (t, k)
}

/// Writes `rounds` from round `*k` on (`exe::league_round_set_date` with value 0, then each slot with
/// `exe::league_round_set_match_slot`, value 0), moving `*k` on.
pub(crate) unsafe fn write_norway_rounds(t: usize, year: u32, k: &mut i32, rounds: &[NorwayRound]) {
    for &(day, month, years, weekday, code, slots) in rounds {
        exe::league_round_set_date(t, *k, day as i32, month as i32, years as i32, weekday as i32, code as i32, year, 0);
        for &(j, a, b, c) in slots {
            exe::league_round_set_match_slot(t, *k, j as i32, a as i32, b as i32, c as i32, 0);
        }
        *k += 1;
    }
}

/// Picks between two pairs of rounds by the calendar: the dates `first` and `second` of the league's year (day, month,
/// weekday; Date::Date `exe::date_date_549f70`, which moves a date to the weekday when one is given) and, when `second`
/// falls less than two days after `first` (Date::days_since `exe::date_days_since`), `near`, otherwise `far`.
pub(crate) unsafe fn write_norway_choice(t: usize, year: u32, k: &mut i32, first: (u32, u32, i32), second: (u32, u32, i32), near: &[NorwayRound], far: &[NorwayRound]) {
    let (mut a, mut b) = ([0u16; 4], [0u16; 4]);
    exe::date_date_549f70(&mut a, first.0, first.1, year, first.2 as u32);
    exe::date_date_549f70(&mut b, second.0, second.1, year, second.2 as u32);
    let days = exe::date_days_since(b.as_ptr() as usize, a[0] as u32 | (a[1] as u32) << 16, a[2] as u32 | (a[3] as u32) << 16);
    write_norway_rounds(t, year, k, if days < 2 { near } else { far });
}

/// The Norwegian First Division play-off against a Premier Division club: drawn on 19 October, one
/// two-legged tie from 25 October (weekday 6), seven days apart.
pub(crate) const NORWEGIAN_PLAY_OFF: EngCcCupCupRound = cql10r((0x13, 9, 0, 0), (0x19, 9, 0, 6, 1, 0), 0xa0, (0, 0, 3), 5, (2, 1, 2, 0), (0, 2, 7), (0, 0, 0));

/// The two rounds when 3 May (moved to weekday 6) falls less than two days after 30 April: 26 April and 30 April (midweek).
pub(crate) const NORWAY_LATE_APRIL_NEAR: [NorwayRound; 2] = [
    (26, 3, 0, 6, 1, &[(0, -1, -1, -1)]), // 26 apr
    (30, 3, 0, -1, 2, &[(0, -1, -1, -1)]), // 30 apr
];

/// Otherwise: 30 April (midweek) and 3 May.
pub(crate) const NORWAY_LATE_APRIL_FAR: [NorwayRound; 2] = [
    (30, 3, 0, -1, 2, &[(0, -1, -1, -1)]), // 30 apr
    (3, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 3 may
];

/// The two rounds between the choices: 6 May (midweek) and 10 May.
pub(crate) const NORWAY_EARLY_MAY: [NorwayRound; 2] = [
    (6, 4, 0, 2, 2, &[(0, -1, -1, -1)]), // 6 may
    (10, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 10 may
];

/// The two rounds when 16 May falls less than two days after 13 May (moved to weekday 2): 16 May and 20 May (midweek).
pub(crate) const NORWAY_MID_MAY_NEAR: [NorwayRound; 2] = [
    (16, 4, 0, -1, 1, &[(0, -1, -1, -1)]), // 16 may
    (20, 4, 0, 2, 2, &[(0, -1, -1, -1)]), // 20 may
];

/// Otherwise: 13 May (midweek) and 16 May.
pub(crate) const NORWAY_MID_MAY_FAR: [NorwayRound; 2] = [
    (13, 4, 0, 2, 2, &[(0, -1, -1, -1)]), // 13 may
    (16, 4, 0, -1, 1, &[(0, -1, -1, -1)]), // 16 may
];

/// The Norwegian First Division's first round, 19 April.
pub(crate) const NORWEGIAN_FIRST_START: [NorwayRound; 1] = [
    (19, 3, 0, 6, 1, &[(0, -1, -1, -1)]), // 19 apr
];

/// The Norwegian First Division's rounds after mid-May with 14 clubs (26 rounds in all).
pub(crate) const NORWEGIAN_FIRST_END_14: [NorwayRound; 19] = [
    (24, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 24 may
    (27, 4, 0, 2, 2, &[(0, -1, -1, -1)]), // 27 may
    (31, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 31 may
    (14, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 14 jun
    (17, 5, 0, 2, 2, &[(0, -1, -1, -1)]), // 17 jun
    (21, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 21 jun
    (28, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 28 jun
    (5, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 5 jul
    (12, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 12 jul
    (26, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 26 jul
    (2, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 2 aug
    (5, 7, 0, 2, 2, &[(0, -1, -1, -1)]), // 5 aug
    (9, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 9 aug
    (23, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 23 aug
    (30, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 30 aug
    (13, 8, 0, 6, 1, &[(0, -1, -1, -1)]), // 13 sep
    (20, 8, 0, 6, 1, &[(0, -1, -1, -1)]), // 20 sep
    (27, 8, 0, 6, 1, &[(0, -1, -1, -1)]), // 27 sep
    (4, 9, 0, 6, 1, &[(0, -1, -1, -1)]), // 4 oct
];

/// The Norwegian First Division's rounds after mid-May with 16 clubs (30 rounds in all; 17 June twice).
pub(crate) const NORWEGIAN_FIRST_END_16: [NorwayRound; 23] = [
    (24, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 24 may
    (27, 4, 0, 2, 2, &[(0, -1, -1, -1)]), // 27 may
    (31, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 31 may
    (7, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 7 jun
    (14, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 14 jun
    (17, 5, 0, 2, 2, &[(0, -1, -1, -1)]), // 17 jun
    (17, 5, 0, 2, 2, &[(0, -1, -1, -1)]), // 17 jun
    (21, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 21 jun
    (28, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 28 jun
    (5, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 5 jul
    (12, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 12 jul
    (26, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 26 jul
    (29, 6, 0, 2, 2, &[(0, -1, -1, -1)]), // 29 jul
    (2, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 2 aug
    (5, 7, 0, 2, 2, &[(0, -1, -1, -1)]), // 5 aug
    (9, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 9 aug
    (16, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 16 aug
    (23, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 23 aug
    (30, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 30 aug
    (13, 8, 0, 6, 1, &[(0, -1, -1, -1)]), // 13 sep
    (20, 8, 0, 6, 1, &[(0, -1, -1, -1)]), // 20 sep
    (27, 8, 0, 6, 1, &[(0, -1, -1, -1)]), // 27 sep
    (4, 9, 0, 6, 1, &[(0, -1, -1, -1)]), // 4 oct
];

/// Updates the staff records by a club's outcome in the Norwegian First Division and its play-off against the Premier
/// Division (`first_division_update_staff_records` with `NORWEGIAN_PLAY_OFF_DIVISIONS`).
/// Original: `NorFirst::update_staff_records_for_status` (0x791080, nor_first.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn nor_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    covered!("cx12_11 norwegian first division records");
    first_division_update_staff_records(this, club, status, stage, &NORWEGIAN_PLAY_OFF_DIVISIONS)
}

/// Writes the news text of a club's fate in the Norwegian First Division and its play-off (`first_division_fate_news_text`
/// with `NORWEGIAN_PLAY_OFF_DIVISIONS`).
/// Original: `NorFirst::build_fate_news_text` (0x791270, nor_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn nor_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, division: u32, a8: u32, news: u32, text: usize) {
    first_division_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, text, &NORWEGIAN_PLAY_OFF_DIVISIONS)
}

/// The club's progress codes in the Norwegian First Division (`first_division_set_club_progress` with
/// `NORWEGIAN_PLAY_OFF_DIVISIONS`: the league band 3, best 3 → 2 and worst 3 → 4; a Premier club in the play-off 1 → 11
/// and 2 → 14, in the Premier's statistics).
/// Original: `NorFirst::set_club_progress` (0x7913f0, nor_first.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn nor_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx12_11 norwegian first division progress");
    first_division_set_club_progress(this, club, stage, current, best, worst, &NORWEGIAN_PLAY_OFF_DIVISIONS)
}

/// Comparer for `nor_first_update_staff_records_for_status` (`compare_first_division_update_staff_records`).
pub(crate) unsafe extern "thiscall" fn compare_nor_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> u32>(IDX_NOR_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS);
    compare_first_division_update_staff_records("nor_first_update_staff_records_for_status", this, club, status, stage, &NORWEGIAN_PLAY_OFF_DIVISIONS, || o(this, club, status, stage, a4, a5, a6))
}

/// Comparer for `nor_first_build_fate_news_text` (`compare_first_division_fate_news_text`).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_nor_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, division: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_NOR_FIRST_BUILD_FATE_NEWS_TEXT);
    compare_first_division_fate_news_text("nor_first_build_fate_news_text", this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, text, &NORWEGIAN_PLAY_OFF_DIVISIONS,
        |t| o(this, club_id, outcome, stage, a4, fixture, a6, division, a8, news, t));
}

/// Comparer for `nor_first_set_club_progress` (`compare_first_division_club_progress`).
pub(crate) unsafe extern "thiscall" fn compare_nor_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_NOR_FIRST_SET_CLUB_PROGRESS);
    compare_first_division_club_progress("nor_first_set_club_progress", this, club, stage, &NORWEGIAN_PLAY_OFF_DIVISIONS, || o(this, club, stage, current, best, worst),
        || nor_first_set_club_progress(this, club, stage, current, best, worst));
}

/// The Norwegian First Division and Premier Division (`FirstDivisionPlayOff`): the relegation of a Premier club that loses
/// the play-off names the Norwegian Premier Division; the league band starts at 3 and a Premier club's play-off codes 1
/// and 2 become 11 and 14.
pub(crate) const NORWEGIAN_PLAY_OFF_DIVISIONS: FirstDivisionPlayOff = FirstDivisionPlayOff {
    premier: KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION,
    first: KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION,
    relegated_from: KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION,
    band: 3, // cx12_11: the Norwegian play-off band
    premier_codes: [0xb, 0xe],
};
