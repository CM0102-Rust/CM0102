use super::*;

/// Rule: the German turnover, led by the Bundesliga: the season reopened; with the Regionalliga loaded, its own step
/// first; promotion and relegation along the chain; the clubs exchanged between the 2. Bundesliga and the Regionalliga
/// (with it loaded by GerFirst's 0x5db980, without it by `ger_first_exchange_regional_clubs_unplayed`); the
/// Regionalliga clubs split north and south; the Bundesliga rebuilt for the next year (rules, table, fixtures, order);
/// the division tier of the 2. Bundesliga clubs capped and the 2. Bundesliga (and the Regionalliga, when loaded) turned
/// over; the predicted positions, the board expectations and the officials.
///
/// `top_division_turnover` with, before: 0x5dbf50 (thiscall, ret 0, not ported) when the object of
/// `KEY_CLUB_COMP_GERMAN_REGIONAL` exists; virtual `league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN`(1)
/// (`ger_first_process_promotion_relegation_chain`); 0x5db980 (not ported) or `ger_first_exchange_regional_clubs_unplayed`
/// by that object again; `ger_first_split_regional_north_south` (0x5dbbd0, not ported; called with ecx = this, it does
/// not read it); the table GerFirst::create_table (0x5db230) and the boxes of ger_first.cpp (0x9cd414) at 0x2ec, 0x2f3,
/// 0x2f9, 0x300; after: League::limit_club_division_tier(1, 3, −3, 1) and the start_new_season (virtual
/// `comp_vtable::START_NEW_SEASON`, no null check) of the 2. Bundesliga, then the Regionalliga's when it exists. After a
/// box: 0.
/// Original: `GerFirst::start_new_season` (0x5db4a0, ger_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_first_start_new_season(this: u32) -> u32 {
    let this = League(this);
    top_division_turnover(this, || {
        if comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL) != 0 {
            call_on_league(0x5dbf50, this);
        }
        promotion_relegation_chain(this, 1);
        if comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL) != 0 {
            call_on_league(0x5db980, this);
        } else {
            call_on_league(0x5db7b0, this);
        }
        call_on_league(0x5dbbd0, this);
    }, 0x5db230, 0x9cd414, [0x2ec, 0x2f3, 0x2f9, 0x300], || {
        covered!("mwc_21 german bundesliga turnover");
        exe::league_limit_club_division_tier(comp_by_global(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION), 1, 3, -3, 1);
        bra_nat_first_call_virtual_no_args(comp_by_global(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION), comp_vtable::START_NEW_SEASON);
        start_new_season_of(KEY_CLUB_COMP_GERMAN_REGIONAL);
    })
}

/// Rule: German promotion and relegation: the final positions of the Bundesliga and the 2. Bundesliga recorded and
/// their marked clubs swapped; with the Regionalliga loaded, its final positions and its first group's recorded and
/// the marked clubs swapped between the 2. Bundesliga and the Regionalliga, and between the 2. Bundesliga and that
/// group.
///
/// Virtual `league_vtable::RECORD_FINAL_POSITIONS` on the objects of `KEY_CLUB_COMP_GERMAN_FIRST_DIVISION` and
/// `KEY_CLUB_COMP_GERMAN_SECOND_DIVISION`; League::promote_and_relegate (`exe::league_promote_and_relegate`(this,
/// above, below, 1, 1, −1, −1): 6 pushes -> thiscall, ret 0x18) Bundesliga / 2. Bundesliga; when the object of
/// `KEY_CLUB_COMP_GERMAN_REGIONAL` exists: RECORD_FINAL_POSITIONS on it and on its stage 0 (`league::STAGES`[0]), then
/// promote_and_relegate 2. Bundesliga / Regionalliga and 2. Bundesliga / stage 0. Returns the last call's eax (without
/// the Regionalliga, the value of `G_COMP_OBJECT_TABLE` the original leaves in eax); the argument is not read.
/// Original: `GerFirst::process_promotion_relegation_chain` (0x5db6c0, ger_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn ger_first_process_promotion_relegation_chain(this: u32, _pairs: u32) -> u32 {
    bra_nat_first_call_virtual_no_args(comp_by_global(KEY_CLUB_COMP_GERMAN_FIRST_DIVISION), league_vtable::RECORD_FINAL_POSITIONS);
    bra_nat_first_call_virtual_no_args(comp_by_global(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION), league_vtable::RECORD_FINAL_POSITIONS);
    covered!("mwc_21 german promotion and relegation");
    exe::league_promote_and_relegate(this, comp_by_global(KEY_CLUB_COMP_GERMAN_FIRST_DIVISION), comp_by_global(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION), 1, 1, -1, -1); // mwc21: the Bundesliga and the 2. Bundesliga
    let regional = comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL);
    if regional == 0 {
        return read_usize(G_COMP_OBJECT_TABLE) as u32;
    }
    bra_nat_first_call_virtual_no_args(regional, league_vtable::RECORD_FINAL_POSITIONS);
    bra_nat_first_call_virtual_no_args(read_usize(read_usize(comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL) + league::STAGES)), league_vtable::RECORD_FINAL_POSITIONS);
    exe::league_promote_and_relegate(this, comp_by_global(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION), comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL), 1, 1, -1, -1);
    let stage = read_usize(read_usize(comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL) + league::STAGES));
    exe::league_promote_and_relegate(this, comp_by_global(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION), stage, 1, 1, -1, -1)
}

/// Rule: at the German turnover without the Regionalliga loaded, the four best clubs of the Regionalliga division
/// (sorted by strength with the best twelve shuffled; B teams left out) go up to the 2. Bundesliga, and its relegated
/// clubs (status 3) go down to the Regionalliga division; with no candidate nobody moves.
///
/// A list of `G_CLUB_COUNT` pointers (`exe::crt_malloc`; out of memory: the box of ger_first.cpp at line 0x354 and
/// return) with the clubs in database order whose division (`club::DIVISION`) is `KEY_CLUB_COMP_GERMAN_REGIONAL`'s,
/// with a nation (`club::NATION` not null) and not a B team (`exe::club_get_linked_b_team`(club, &flag, 1), cdecl: a
/// partner with the flag 0 leaves the club out; the flag is one local shared by every call, as the original's stack
/// slot) (a 16-bit index). With at least one: `exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 4) and the first four
/// moved to the 2. Bundesliga (League::move_club_to_division(this, club, its record, 1)); with fewer than four the
/// original moves the list's unwritten slots as well (a defect of the original, kept); then each row i of the 2.
/// Bundesliga (its club count read again on each step) with status 3 goes down (League::get_table_row, called twice,
/// and League::relegate_club_to_division(this, club, the Regionalliga's record, 1)). The list is freed.
/// Original: `ger_first_exchange_regional_clubs_unplayed` (0x5db7b0, ger_first.cpp, thiscall: ecx = the Bundesliga, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_first_exchange_regional_clubs_unplayed(this: u32) {
    let second = comp_by_global(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION);
    let list = exe::crt_malloc((read_usize(G_CLUB_COUNT) as u32).wrapping_mul(4));
    if list == 0 {
        show_error_at(0x9cd414, 0x354);
        return;
    }
    let mut flag: u32 = 0;
    let mut n: u32 = 0;
    let mut club = read_usize(G_CLUB_TABLE);
    let mut i = 0i32;
    while i < read_usize(G_CLUB_COUNT) as i32 {
        let d = read_usize(club + club::DIVISION);
        if d != 0 && read_usize(club + club::NATION) != 0 && read_usize(d) == read_usize(KEY_CLUB_COMP_GERMAN_REGIONAL) {
            if exe::club_get_linked_b_team(club, &mut flag, 1) == 0 || flag != 0 {
                write_usize(list + (n as u16 as i16 as i32 as u32).wrapping_mul(4), club);
                n = n.wrapping_add(1);
            }
        }
        i += 1;
        club = club.wrapping_add(club::SIZE);
    }
    if n as u16 != 0 {
        covered!("mwc_21 german regional division up");
        exe::comp_util_sort_and_shuffle_top_clubs(list, n, 4); // mwc21: the best twelve shuffled
        for k in 0..4 {
            exe::league_move_club_to_division(this, read_usize(list + 4 * k), comp_record_of(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION), 1);
        }
        let mut i = 0i32;
        while i < League(second).club_count() as i32 {
            if read_u8(exe::league_get_table_row(second, i) + league_table_row::STATUS) == 3 {
                let record = comp_record_of(KEY_CLUB_COMP_GERMAN_REGIONAL);
                let club = read_usize(exe::league_get_table_row(second, i));
                exe::league_relegate_club_to_division(this, club, record, 1);
            }
            i += 1;
        }
    }
    exe::crt_free(list);
}

/// Comparer for `ger_first_start_new_season`: only the original runs (it draws and rebuilds); the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_ger_first_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_GER_FIRST_START_NEW_SEASON as u32);
    compare_state_league_new_season("ger_first_start_new_season", League(this), || o(this))
}

/// Comparer for `ger_first_process_promotion_relegation_chain`: only the original runs (it moves clubs between the
/// divisions; as the Turkish chain's, `tur_first_process_promotion_relegation_chain`).
pub(crate) unsafe extern "thiscall" fn compare_ger_first_process_promotion_relegation_chain(this: u32, pairs: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_GER_FIRST_PROCESS_PROMOTION_RELEGATION_CHAIN as u32)(this, pairs)
}

/// Comparer for `ger_first_exchange_regional_clubs_unplayed`: only the original runs (it draws); with at least 4
/// candidates, the 2. Bundesliga's clubs of status 3 must end in the Regionalliga division.
pub(crate) unsafe extern "thiscall" fn compare_ger_first_exchange_regional_clubs_unplayed(this: u32) {
    let mut flag: u32 = 0;
    let mut candidates = 0;
    for i in 0..read_usize(G_CLUB_COUNT) {
        let c = read_usize(G_CLUB_TABLE) + i * club::SIZE;
        let d = read_usize(c + club::DIVISION);
        if d != 0 && read_usize(c + club::NATION) != 0 && read_usize(d) == read_usize(KEY_CLUB_COMP_GERMAN_REGIONAL) && (exe::club_get_linked_b_team(c, &mut flag, 1) == 0 || flag != 0) {
            candidates += 1;
        }
    }
    let l = League(comp_by_global(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION));
    let mut planned: Vec<u32> = Vec::new();
    if candidates >= 4 && l.table() != 0 {
        for i in 0..l.club_count() as u32 {
            let row = l.table() + i * league_table_row::SIZE;
            if read_u8(row + league_table_row::STATUS) == 3 {
                planned.push(read_usize(row));
            }
        }
    }
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_GER_FIRST_EXCHANGE_REGIONAL_CLUBS_UNPLAYED as u32)(this);
    let lower = comp_record_of(KEY_CLUB_COMP_GERMAN_REGIONAL);
    let wrong: Vec<u32> = planned.iter().copied().filter(|&c| read_usize(c + club::DIVISION) != lower).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("ger_first_exchange_regional_clubs_unplayed({:#x}): relegated clubs not in the Regionalliga division {:x?}", this, wrong));
}

/// The Bundesliga: discipline rule 13 (`GERMANY_LEAGUE`), only the league; with no saved state, the rules, the table,
/// the fixtures, the order, the statistics and the predicted positions (`construct_nation_division`).
/// Original: `GerFirst::GerFirst` (0x5d99b0, ger_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ger_first(this: u32, year: u32, record: u32) -> u32 {
    construct_nation_division(League(this), year, record, &GER_FIRST_DIVISION, || {})
}

/// Comparer for `construct_ger_first`: only the original runs (`compare_nation_division_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_ger_first(this: u32, year: u32, record: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_GER_FIRST as u32);
    compare_nation_division_ctor("construct_ger_first", League(this), year, record, &GER_FIRST_DIVISION, || o(this, year, record))
}

/// Sets up the rules of the Bundesliga: 2 rounds, 3 points for a win and 1 for a draw; 0 go up, 0 to the promotion
/// play-off, 0 to the relegation play-off and 3 go down; above: none; below: `KEY_CLUB_COMP_GERMAN_SECOND_DIVISION`;
/// tie-breaker codes 1, 2, 3 (`+0xc5`..); 6 substitutes named and 3 substitutions; then builds the main-stage round
/// table through virtual +0x3c into `league::ROUND_DATES` (`fra_first_apply_league_rules`). Returns 1.
/// Original: `GerFirst::set_up_rules` (0x5db400, ger_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_first_set_up_rules(this: u32) -> u32 {
    covered!("mwc_11 ger first rules");
    fra_first_apply_league_rules(League(this), &ger_first_rules(this))
}

/// Comparer for `ger_first_set_up_rules`: a dry run (`compare_nation_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_ger_first_set_up_rules(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_GER_FIRST_SET_UP_RULES as u32);
    compare_nation_league_rules("ger_first_set_up_rules", League(this), ger_first_rules(this), || o(this), || ger_first_set_up_rules(this))
}

/// The Bundesliga schedule: 34 rounds, from 29 Jul to 5 May; 30 with matches in TV slots; in 2001/02 its own table, in
/// the following seasons another.
///
/// `GerFirst::create_schedule(stage, &rounds, &extra, &is_league)` (`create_league_schedule`): only the main stage (-1;
/// the others return 0 without writing); is_league = 1, rounds = 34, extra = 0 and the table of 34 x 0x41 bytes
/// (`exe::crt_malloc`; out of memory, the error box of line 0xa1 and 0) with each round's date and TV slots
/// (`league_round_set_date`, `league_round_set_match_slot`, cdecl).
/// Original: `GerFirst::create_schedule` (0x5d9c70, ger_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ger_first_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let year = League(this).year();
    let p = if year as u16 == 0x7d1 { &GER_FIRST_2001 } else { &GER_FIRST_LATER };
    create_league_schedule(League(this), stage, rounds, extra, league, p)
}

/// Comparer for `ger_first_create_schedule`: side by side, the copy's table freed (`compare_cfa_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_ger_first_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_GER_FIRST_CREATE_SCHEDULE as u32);
    compare_cfa_schedule("ger_first_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| ger_first_create_schedule(this, stage, r, e, l))
}

/// Calls the start_new_season virtual (`comp_vtable::START_NEW_SEASON`, mov ecx -> thiscall, ret 0) of the
/// competition object of key `g` (`G_COMP_OBJECT_TABLE` by its id), when there is one.
pub(crate) unsafe fn start_new_season_of(g: u32) {
    let c = comp_by_global(g);
    if c != 0 {
        bra_nat_first_call_virtual_no_args(c, comp_vtable::START_NEW_SEASON);
    }
}

/// A direct call with no arguments on the league (thiscall, ret 0).
pub(crate) unsafe fn call_on_league(f: u32, this: League) {
    let f: unsafe extern "thiscall" fn(u32) = core::mem::transmute(f as usize);
    f(this.addr());
}

/// The rule writes of the Bundesliga (offset, size, value).
pub(crate) unsafe fn ger_first_rules(this: u32) -> Vec<(u32, u8, u32)> {
    let _ = this;
    let mut v = vec![(0x3c, 2, 2), (0xc3, 1, 1), (0xc4, 1, 2), (0xab, 2, 0), (0xdb, 2, 0), (0x42, 1, 1), (0xc5, 1, 1), (0xc6, 1, 2), (0xc7, 1, 3), (0xbe, 1, 0), (0xbf, 1, 0), (0xc0, 1, 0), (0xc1, 1, 3), (0x1c, 4, 0xffff_ffff), (0x4a, 1, 3), (0x52, 1, 2), (0x20, 4, read_usize(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION) as u32), (0x49, 1, 6)];
    v.push((0xc2, 1, 3)); // mwc11: the Bundesliga points for a win
    v
}

pub(crate) const GER_FIRST_DIVISION: NationDivision = NationDivision {
    vtable: 0x96b0e4,
    bench: None,
    discipline: discipline_rule::GERMANY_LEAGUE, // mwc11: the Bundesliga discipline rule
    stages: 0,
    set_up_rules: 0x5db400,
    create_table: 0x5db230,
    source_file: 0x9cd414,
    box_lines: [0x47, 0x4e, 0x55, 0x5e, 0x65],
};

pub(crate) const GER_FIRST_2001: FraThirdSingleStageLeague = FraThirdSingleStageLeague { rounds: 34, file: 0x9cd414, row: 0xa1, table: &GER_FIRST_2001_ROUNDS, branch: "mwc_11 ger first schedule" };

pub(crate) const GER_FIRST_LATER: FraThirdSingleStageLeague = FraThirdSingleStageLeague { rounds: 34, file: 0x9cd414, row: 0xa1, table: &GER_FIRST_LATER_ROUNDS, branch: "mwc_11 ger first schedule" };

/// The Bundesliga 2001/02: 34 rounds (the first date with the literal year 2001).
pub(crate) const GER_FIRST_2001_ROUNDS: [FraThirdLeagueRound; 34] = [
    (29, 6, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 0: 29 Jul
    (5, 7, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 1: 5 Aug
    (12, 7, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 2: 12 Aug
    (19, 7, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 3: 19 Aug
    (6, 8, 0, 2, 2, &[(-1, -1, -1)]), // 4: 6 Sep
    (9, 8, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 5: 9 Sep (mwc11 ger_first)
    (16, 8, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 6: 16 Sep
    (23, 8, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 7: 23 Sep
    (30, 8, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 8: 30 Sep
    (14, 9, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 9: 14 Oct
    (21, 9, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 10: 21 Oct
    (28, 9, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 11: 28 Oct
    (4, 10, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 12: 4 Nov
    (11, 10, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 13: 11 Nov
    (18, 10, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 14: 18 Nov
    (25, 10, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 15: 25 Nov
    (2, 11, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 16: 2 Dec
    (9, 11, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 17: 9 Dec
    (13, 11, 0, 2, 2, &[(-1, -1, -1)]), // 18: 13 Dec
    (16, 11, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 19: 16 Dec
    (27, 0, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 20: 27 Jan (+1 year)
    (3, 1, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 21: 3 Feb (+1 year)
    (10, 1, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 22: 10 Feb (+1 year)
    (17, 1, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 23: 17 Feb (+1 year)
    (24, 1, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 24: 24 Feb (+1 year)
    (3, 2, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 25: 3 Mar (+1 year)
    (10, 2, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 26: 10 Mar (+1 year)
    (17, 2, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 27: 17 Mar (+1 year)
    (31, 2, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 28: 31 Mar (+1 year)
    (7, 3, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 29: 7 Apr (+1 year)
    (14, 3, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 30: 14 Apr (+1 year)
    (21, 3, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 31: 21 Apr (+1 year)
    (28, 3, 1, 5, 1, &[(-1, -1, -1)]), // 32: 28 Apr (+1 year)
    (5, 4, 1, 5, 1, &[(-1, -1, -1)]), // 33: 5 May (+1 year)
];

/// The Bundesliga from 2002/03: 34 rounds.
pub(crate) const GER_FIRST_LATER_ROUNDS: [FraThirdLeagueRound; 34] = [
    (12, 7, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 0: 12 Aug
    (19, 7, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 1: 19 Aug
    (6, 8, 0, 2, 2, &[(-1, -1, -1)]), // 2: 6 Sep
    (9, 8, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 3: 9 Sep
    (16, 8, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 4: 16 Sep
    (23, 8, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 5: 23 Sep
    (30, 8, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 6: 30 Sep
    (14, 9, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 7: 14 Oct
    (21, 9, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 8: 21 Oct
    (28, 9, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 9: 28 Oct
    (4, 10, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 10: 4 Nov
    (11, 10, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 11: 11 Nov
    (18, 10, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 12: 18 Nov
    (25, 10, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 13: 25 Nov
    (2, 11, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 14: 2 Dec
    (9, 11, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 15: 9 Dec
    (13, 11, 0, 2, 2, &[(-1, -1, -1)]), // 16: 13 Dec
    (16, 11, 0, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 17: 16 Dec
    (27, 0, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 18: 27 Jan (+1 year)
    (3, 1, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 19: 3 Feb (+1 year)
    (10, 1, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 20: 10 Feb (+1 year)
    (17, 1, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 21: 17 Feb (+1 year)
    (24, 1, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 22: 24 Feb (+1 year)
    (3, 2, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 23: 3 Mar (+1 year)
    (10, 2, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 24: 10 Mar (+1 year)
    (17, 2, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 25: 17 Mar (+1 year)
    (31, 2, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 26: 31 Mar (+1 year)
    (7, 3, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 27: 7 Apr (+1 year)
    (14, 3, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 28: 14 Apr (+1 year)
    (21, 3, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 29: 21 Apr (+1 year)
    (28, 3, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 30: 28 Apr (+1 year)
    (5, 4, 1, 5, 1, &[(6, 1, 1), (6, 1, 1), (-1, -1, -1)]), // 31: 5 May (+1 year)
    (12, 4, 1, 5, 1, &[(-1, -1, -1)]), // 32: 12 May (+1 year)
    (19, 4, 1, 5, 1, &[(-1, -1, -1)]), // 33: 19 May (+1 year)
];

/// Destroys the German First Division (`drop_plain_league` with the vtable 0x96b0e4).
/// Original: `GerFirst::~GerFirst` (0x5d9be0, ger_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_ger_first(this: u32) {
    drop_plain_league((League(this)).addr(), 0x96b0e4);
}

/// The scalar deleting destructor of the German First Division (`delete_through`).
/// Original: `GerFirst::scalar_deleting_destructor` (0x5d9bc0, ger_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_ger_first(this: u32, flags: u32) -> u32 {
    delete_through(this, flags, 0x5d9be0)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_ger_first(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_DROP_GER_FIRST as u32)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_ger_first(this: u32, flags: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_DELETE_GER_FIRST as u32)(this, flags)
}

/// Rule: the Bundesliga has 18 clubs; prize fund by the share of 200,000 per place; TV pays 5,000,000 to each club. In
/// 2001 the clubs of the four old regional divisions are first gathered into the Regionalliga (their division kept as
/// the reserve division).
///
/// `GerFirst::create_table()`: `league::CLUB_COUNT` = 18; in 2001 (`league::YEAR` = 2001) `move_group_clubs_to_division`
/// (sbE_2) of `KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_WEST_SOUTHWEST`, `_EAST`, `_NORTH` and `_SOUTH` into
/// `KEY_CLUB_COMP_GERMAN_REGIONAL`; then `eng_prm_fill_league_table` with the clubs of
/// `KEY_CLUB_COMP_GERMAN_FIRST_DIVISION` (the box of ger_first.cpp (0x9cd414) at line 0x26e; not full: 0), the share
/// 0x30d40 and the TV money (League::pay_tv_rights, 0x4c4b40 to every club).
/// Original: `GerFirst::create_table` (0x5db230, ger_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_first_create_table(this: u32) -> u32 {
    let l = League(this);
    l.set_club_count(0x12);
    if l.year() == 0x7d1 {
        covered!("sbE_3 german regional divisions gathered");
        move_group_clubs_to_division(&[KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_WEST_SOUTHWEST, KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_EAST,
            KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_NORTH, KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_SOUTH], KEY_CLUB_COMP_GERMAN_REGIONAL); // sbE_3: the four old divisions
    }
    eng_prm_fill_league_table(l, 0x12, 0x9cd414, 0x26e, KEY_CLUB_COMP_GERMAN_FIRST_DIVISION, 0x30d40, || {
        eng_prm_pay_tv_rights(this, 0x4c4b40, 0); // sbE_3: the TV money of each club
    })
}

/// Comparer for `ger_first_create_table`: only the original runs, against the plan (`compare_nation_league_table`);
/// in 2001 no club may still be in one of the four old regional divisions.
pub(crate) unsafe extern "thiscall" fn compare_ger_first_create_table(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_GER_FIRST_CREATE_TABLE as u32);
    let r = compare_nation_league_table("ger_first_create_table", League(this), 0x12, KEY_CLUB_COMP_GERMAN_FIRST_DIVISION, Some(0x30d40), || o(this));
    if League(this).year() == 0x7d1 {
        let old = [KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_WEST_SOUTHWEST, KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_EAST, KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_NORTH, KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_SOUTH].map(|k| read_u32(k));
        let left = (0..injury_club_count_without_nations()).map(|i| club_at(i as i32)).filter(|c| !c.division().is_null() && old.contains(&read_u32(c.division().addr()))).count();
        SCOREBOARD.record(left == 0, || format!("ger_first_create_table({:#x}): {} clubs left in the old regional divisions", this, left));
    }
    r
}

/// Rule: the 36 Regionalliga clubs are split into its North and South sections of 18 by the latitude of their city:
/// north of a line that moves south and south of a line that moves north until every club with a city is placed; the
/// clubs without one fill the sections by their old section, then wherever there is room; last, clubs that changed
/// section swap back in pairs (or rotate in threes) when that keeps both sections at 18.
///
/// `german_regional_clubs`; not exactly 36: the box of ger_first.cpp (0x9cd414) at line 0x419 and nothing else. The
/// lines start at 54.321 (north) and 47.55 (south): a club whose city latitude (`city::LATITUDE`) is above the north line
/// goes to the North list (while it has room), otherwise one below the south line to the South list; each pass moves the
/// north line down by 0.3 (`rdata::F64_0_3`) and the south line up by 0.278 until the placed clubs equal the clubs with
/// a city. Then two passes over the rest: the first by the old section (`club::RESERVE_DIVISION` the record of
/// `KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_NORTH` for North, `_SOUTH` for South), the second wherever there is room.
/// The old sections of the South list then the North list (in that order, 36 places) are noted, and each club gets its
/// new section in `club::RESERVE_DIVISION`. Then, for each place k (0 to 34) whose club changed section, the first later
/// place j that changed the other way (its old section is k's new one and its new one is k's old one) and both take
/// their old section back; then, for each place i that changed, the first j ≠ i that changed with i's new section
/// equal to j's old one, and the first m ≠ i, j that changed with j's new section equal to m's old one and m's new
/// section equal to i's old one: the three take their old sections back. The object it is called on is not read.
/// Original: `ger_first_split_regional_north_south` (0x5dbbd0, ger_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_first_split_regional_north_south(_this: u32) {
    let north_section = comp_record_of(KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_NORTH);
    let south_section = comp_record_of(KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_SOUTH);
    let (mut pool, located) = german_regional_clubs();
    if pool.len() != 0x24 {
        return show_error_at(0x9cd414, 0x419);
    }
    covered!("sbE_3 german regional split");
    let (mut north, mut south) = (Vec::new(), Vec::new());
    let (mut north_line, mut south_line) = (read_f64(rdata::F64_54_321), read_f64(rdata::F64_47_55)); // 54.321 and 47.55
    loop {
        for slot in pool.iter_mut() {
            let city = if *slot == 0 { 0 } else { club_city(*slot) };
            if city == 0 {
                continue;
            }
            let latitude = read_f64(city + city::LATITUDE);
            if (latitude > north_line && take_into_section(&mut north, *slot)) || (latitude < south_line && take_into_section(&mut south, *slot)) {
                *slot = 0;
            }
        }
        if located as i32 == (north.len() + south.len()) as i32 {
            break;
        }
        north_line -= read_f64(rdata::F64_0_3);
        south_line += read_f64(rdata::F64_0_278); // sbE_3: 0.278 a pass
    }
    for pass in 0..2 {
        for slot in pool.iter_mut() {
            if *slot == 0 {
                continue;
            }
            let old = read_usize(*slot + club::RESERVE_DIVISION);
            if ((pass == 1 || old == north_section) && take_into_section(&mut north, *slot)) || ((pass == 1 || old == south_section) && take_into_section(&mut south, *slot)) {
                *slot = 0;
            }
        }
    }
    let placed: Vec<u32> = south.iter().chain(north.iter()).copied().collect();
    let old: Vec<u32> = placed.iter().map(|&c| read_usize(c + club::RESERVE_DIVISION)).collect();
    for &c in &north {
        write_usize(c + club::RESERVE_DIVISION, north_section);
    }
    for &c in &south {
        write_usize(c + club::RESERVE_DIVISION, south_section);
    }
    let new = |k: u32| read_usize(placed[k as usize] + club::RESERVE_DIVISION);
    let set = |k: u32, v: u32| write_usize(placed[k as usize] + club::RESERVE_DIVISION, v);
    for k in 0..0x23 {
        if new(k) == old[k as usize] {
            continue;
        }
        let new_k = new(k);
        if let Some(j) = (k + 1..0x24).find(|&j| new(j) != old[j as usize] && old[j as usize] == new_k && new(j) == old[k as usize]) {
            set(k, old[k as usize]); // sbE_3: the pair takes its old sections back
            set(j, old[j as usize]);
        }
    }
    for i in 0..0x24 {
        if new(i) == old[i as usize] {
            continue;
        }
        let found = (0..0x24).filter(|&j| j != i && new(j) != old[j as usize]).find_map(|j| {
            (0..0x24).find(|&m| m != i && m != j && new(m) != old[m as usize] && new(i) == old[j as usize] && new(j) == old[m as usize] && new(m) == old[i as usize]).map(|m| (j, m))
        });
        if let Some((j, m)) = found {
            set(i, old[i as usize]);
            set(j, old[j as usize]);
            set(m, old[m as usize]);
        }
    }
}

/// Comparer for `ger_first_split_regional_north_south`: side by side on the reserve division of the Regionalliga's
/// clubs (both run: it only reads the clubs and writes their sections); with other than 36 clubs, only the original
/// (the box).
pub(crate) unsafe extern "thiscall" fn compare_ger_first_split_regional_north_south(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_GER_FIRST_SPLIT_REGIONAL_NORTH_SOUTH as u32);
    let (pool, _) = german_regional_clubs();
    if pool.len() != 0x24 {
        return o(this);
    }
    let regions: Vec<(u32, u32)> = pool.iter().map(|&c| (c + club::RESERVE_DIVISION, 4)).collect();
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || ger_first_split_regional_north_south(this));
    SCOREBOARD.record(same, || format!("ger_first_split_regional_north_south: original={:x?} rust={:x?}", mo, mr));
}

/// The Regionalliga clubs in database order (index up to `injury_club_count_without_nations`, read again at each
/// step), at most 36: those whose division (`club::DIVISION`) has the id of `KEY_CLUB_COMP_GERMAN_REGIONAL`; with the
/// number of them whose stadium (`club::STADIUM`) has a city (the stadium's +0x38, [inference] its city record).
pub(crate) unsafe fn german_regional_clubs() -> (Vec<u32>, i8) {
    let (mut v, mut located) = (Vec::new(), 0i8);
    let mut i = 0i32;
    while i < injury_club_count_without_nations() && v.len() < 0x24 {
        let c = club_at(i as i32);
        let d = c.division().addr();
        if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_GERMAN_REGIONAL) {
            v.push(c.addr());
            if club_city(c.addr()) != 0 {
                located = located.wrapping_add(1);
            }
        }
        i += 1;
    }
    (v, located)
}

/// The city of a club's stadium (`club::STADIUM`, then the stadium's +0x38), or 0 when either is missing.
pub(crate) unsafe fn club_city(club: u32) -> u32 {
    let club = Club(club);
    let stadium = club.stadium().addr();
    if stadium == 0 { 0 } else { read_usize(stadium + stadium::CITY) } // stadium +0x38: the city [inference]
}

/// Puts `club` in a section list of at most 18 (`list`); false when the list is full.
pub(crate) fn take_into_section(list: &mut Vec<u32>, club: u32) -> bool {
    if list.len() >= 0x12 {
        return false;
    }
    list.push(club);
    true
}

/// Rule: at the German turnover with the Regionalliga loaded, the relegated clubs of both its sections go down to the
/// lower division, and as many German lower division clubs (one fewer when the Regionalliga has 19 clubs), sorted by
/// strength with the best ones shuffled, go up into the Regionalliga; with too few candidates, the box and nothing goes
/// up.
///
/// `german_lower_division_candidates`; then for the Regionalliga (`KEY_CLUB_COMP_GERMAN_REGIONAL`) and its stage 0, each
/// row with `league_table_row::STATUS` 3 goes down (League::relegate_club_to_division
/// `exe::league_relegate_club_to_division`(this, club, the lower division's record, 1)), one more counted, and its
/// club's `club::RESERVE_DIVISION` = 0. A Regionalliga of 19 clubs counts one fewer. Fewer candidates than the count
/// (16-bit): the ger_first.cpp (0x9cd414) box at line 0x3d8 and return. Otherwise
/// `exe::comp_util_sort_and_shuffle_top_clubs`(list, n, count) and the first candidates move up
/// (League::move_club_to_division(this, club, the Regionalliga's record, 1)) while the count lasts.
/// Original: `ger_first_exchange_regional_lower_division_clubs` (0x5db980, ger_first.cpp, thiscall: ecx = the
/// Bundesliga, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_first_exchange_regional_lower_division_clubs(this: u32) {
    let mut list = german_lower_division_candidates();
    let mut down: i16 = 0;
    for group in [-1i8, 0] {
        let regional = League(comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL));
        let g = if group == -1 { regional } else { League(read_usize(regional.stages() + 4 * group as u32)) };
        let mut k: i16 = 0;
        while k < g.club_count() {
            let row = LeagueTableRow(g.table() + k as u32 * league_table_row::SIZE);
            if row.status() == 3 {
                exe::league_relegate_club_to_division(this, row.club() as u32, comp_record_of(KEY_CLUB_COMP_A_LOWER_DIVISION), 1);
                down += 1;
                write_usize(row.club() as u32 + club::RESERVE_DIVISION, 0); // sbE_11: out of its section
            }
            k += 1;
        }
    }
    if League(comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL)).club_count() == 0x13 {
        down -= 1;
    }
    let n = list.len() as i16;
    if n < down {
        return show_error_at(0x9cd414, 0x3d8);
    }
    covered!("sbE_11 german lower division up");
    exe::comp_util_sort_and_shuffle_top_clubs(list.as_mut_ptr() as u32, n as u32, down as u16 as u32);
    for &club in list.iter() {
        if down == 0 {
            break;
        }
        exe::league_move_club_to_division(this, club, comp_record_of(KEY_CLUB_COMP_GERMAN_REGIONAL), 1);
        down -= 1;
    }
}

/// Comparer for `ger_first_exchange_regional_lower_division_clubs`: only the original runs (it draws and moves clubs);
/// the Regionalliga's relegated rows must end in the lower division.
pub(crate) unsafe extern "thiscall" fn compare_ger_first_exchange_regional_lower_division_clubs(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_GER_FIRST_EXCHANGE_REGIONAL_LOWER_DIVISION_CLUBS as u32)(this);
    let regional = League(comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL));
    let wrong: Vec<u32> = (0..regional.club_count().max(0) as u32).map(|k| regional.table() + k * league_table_row::SIZE)
        .filter(|&row| read_u8(row + league_table_row::STATUS) == 3 && read_usize(read_usize(row) + club::DIVISION) != comp_record_of(KEY_CLUB_COMP_A_LOWER_DIVISION))
        .map(|row| read_usize(row)).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("ger_first_exchange_regional_lower_division_clubs({:#x}) relegated clubs not in the lower division: {:x?}", this, wrong));
}

/// Rule: a Regionalliga B team whose senior club goes down from the 2. Bundesliga is marked relegated too (a B team may
/// not play in the same division as its senior club), with the override news.
///
/// For each row k of the 2. Bundesliga (`KEY_CLUB_COMP_GERMAN_SECOND_DIVISION`, 16-bit index, the count read again):
/// with a partner (`exe::club_get_linked_b_team`(club, &flag, 1), cdecl) and the flag not 0 whose division is the
/// Regionalliga, its row in the section of its `club::RESERVE_DIVISION` (read without a null check): the Regionalliga's
/// table for `KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_NORTH`, its stage 0 for `_SOUTH` (League::find_club_row(partner,
/// 0)); for any other section the row of the previous turn is kept (at first the stage 0 object itself: a defect of the
/// original). No row: the ger_first.cpp box at line 0x4d2. When the senior club's row has `league_table_row::STATUS` 3
/// and the partner's row not, the partner's row gets 3 and the Regionalliga sends the override news
/// (Comp::send_promotion_relegation_override_news `exe::comp_send_promotion_relegation_override_news`(the Regionalliga;
/// the 2. Bundesliga's competition, the partner, the club, 1)). The object it is called on is not read.
/// Original: `ger_first_relegate_b_teams_of_relegated_clubs` (0x5dbf50, ger_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ger_first_relegate_b_teams_of_relegated_clubs(_this: u32) {
    let second = League(comp_by_global(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION));
    let regional = League(comp_by_global(KEY_CLUB_COMP_GERMAN_REGIONAL));
    let south = read_usize(regional.stages());
    let mut found = south;
    let mut flag: u32 = 0;
    let mut k: i16 = 0;
    while k < second.club_count() {
        let row = second.table() + k as u32 * league_table_row::SIZE;
        let club = read_usize(row);
        let partner = Club(exe::club_get_linked_b_team(club, &mut flag, 1));
        let pd = if !partner.is_null() && flag != 0 { partner.division().addr() } else { 0 };
        if pd != 0 && read_u32(pd) == read_u32(KEY_CLUB_COMP_GERMAN_REGIONAL) {
            let section = read_u32(partner.reserve_division().addr());
            if section == read_u32(KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_NORTH) {
                found = exe::league_find_club_row(regional, partner, 0);
            } else if section == read_u32(KEY_CLUB_COMP_GERMAN_REGIONAL_DIVISION_SOUTH) {
                found = exe::league_find_club_row(south, partner, 0);
            }
            if found == 0 {
                show_error_at(0x9cd414, 0x4d2);
            } else if read_u8(row + league_table_row::STATUS) == 3 && read_u8(found + league_table_row::STATUS) != 3 {
                covered!("sbE_11 german b team relegated");
                write_u8(found + league_table_row::STATUS, 3); // sbE_11: the B team goes down with its senior club
                exe::comp_send_promotion_relegation_override_news(regional, second.competition(), partner, club, 1);
            }
        }
        k += 1;
    }
}

/// Comparer for `ger_first_relegate_b_teams_of_relegated_clubs`: only the original runs (it marks rows and sends news).
pub(crate) unsafe extern "thiscall" fn compare_ger_first_relegate_b_teams_of_relegated_clubs(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_GER_FIRST_RELEGATE_B_TEAMS_OF_RELEGATED_CLUBS as u32)(this)
}

/// The German clubs that may go up into the Regionalliga: the clubs (index up to `injury_club_count_without_nations`,
/// read again at each step) of `KEY_NATION_GERMANY` (`club::NATION`) with no division or in the lower division
/// (`KEY_CLUB_COMP_A_LOWER_DIVISION`), except those with a partner (`exe::club_get_linked_b_team`(club, &flag, 1), cdecl)
/// and the flag 0 whose division is missing, the Regionalliga's or the lower division's; at most 200.
pub(crate) unsafe fn german_lower_division_candidates() -> Vec<u32> {
    let mut v = Vec::new();
    let mut flag: u32 = 0;
    let mut i = 0i32;
    while i < injury_club_count_without_nations() {
        let c = club_at(i as i32);
        let nation = c.nation().addr();
        let d = c.division().addr();
        if nation != 0 && read_u32(nation) == read_u32(KEY_NATION_GERMANY) && (d == 0 || read_u32(d) == read_u32(KEY_CLUB_COMP_A_LOWER_DIVISION)) {
            let partner = Club(exe::club_get_linked_b_team(c, &mut flag, 1));
            let pd = if !partner.is_null() { partner.division().addr() } else { 0 };
            let kept_out = !partner.is_null() && flag == 0
                && (pd == 0 || read_u32(pd) == read_u32(KEY_CLUB_COMP_GERMAN_REGIONAL) || read_u32(pd) == read_u32(KEY_CLUB_COMP_A_LOWER_DIVISION));
            if !kept_out {
                v.push(c.addr());
                if v.len() == 200 {
                    break;
                }
            }
        }
        i += 1;
    }
    v
}
