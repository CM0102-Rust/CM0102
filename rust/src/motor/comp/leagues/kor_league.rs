use super::*;

/// Rule: the K League at career creation: discipline rule 42, only the league (no stages); with no saved state, the
/// rules, the table with its ten clubs, the fixtures, the order, the statistics and the predicted positions
/// (`construct_nation_division`, the GerFirst body checked instruction by instruction: only the discipline rule, the
/// vtable, the rules and table routines and the file change).
/// Original: `KorLeague::KorLeague` (0x66ae70, kor_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_kor_league(this: usize, year: u32, record: usize) -> usize {
    construct_nation_division(League(this), year, record, &KOR_LEAGUE_DIVISION, || {})
}

/// Comparer for `construct_kor_league`: only the original runs (`compare_nation_division_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_kor_league(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_KOR_LEAGUE);
    compare_nation_division_ctor("construct_kor_league", League(this), year, record, &KOR_LEAGUE_DIVISION, || o(this, year, record))
}

/// The season turnover of the Korean league (the K League): the final positions recorded first, then the season
/// archived, the table and the dates cleared, the year plus one, the rules, the ten clubs, the fixtures and the order
/// rebuilt; then the predicted positions, the board expectations and the referee renewal. Unlike the sisters it does
/// not touch the stages (the K League has none) nor `league::CURRENT_STAGE`.
///
/// `league::SEASON_CLOSED` = 0; the final positions (virtual `league_vtable::RECORD_FINAL_POSITIONS`, thiscall, ret 0);
/// the table freed (League::free_table `exe::league_free_table`, thiscall(this, 0), ret 4); `.round_dates()` freed
/// (`exe::crt_free`) and zeroed; with statistics, Comp_Stats::archive_season_and_reset
/// (`exe::comp_stats_archive_season_and_reset`, thiscall(stats, 1), ret 4); the year up by one. Then, each with its own
/// box (kor_league.cpp, lines 0x206, 0x20d, 0x213 and 0x21a) when it returns 0: the rules (virtual
/// `comp_vtable::SET_UP_RULES`), the table (KorLeague::create_table 0x66bba0, thiscall, ret 0: the ten clubs of the
/// division and the prize fund), the fixtures (League::create_fixtures `exe::league_create_fixtures`) and the order
/// (League::sort_table `exe::league_sort_table`, thiscall(this, 0), ret 4); then the predicted positions (virtual
/// `comp_vtable::SET_PREDICTED_POSITIONS`) and `set_expectations_and_renew_officials`, whose eax (the referee
/// renewal's) it returns. After a box the copy returns 0 (the original returns the box's eax; the turnover's caller
/// does not read it).
/// Original: `KorLeague::start_new_season` (0x66bd60, kor_league.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    bra_nat_first_call_virtual_no_args(this.addr(), league_vtable::RECORD_FINAL_POSITIONS);
    exe::league_free_table(this, 0);
    let l = this.round_dates();
    if l != 0 {
        exe::crt_free(l);
        this.set_round_dates(0);
    }
    let stats = this.comp_stats();
    if stats != 0 {
        exe::comp_stats_archive_season_and_reset(stats, 1);
    }
    let a = this.year();
    this.set_year(a.wrapping_add(1)); // mwf11: the year of the K League
    covered!("mwf_11 k league rollover");
    if bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_UP_RULES) == 0 {
        show_error_at(0x9eb120, 0x206);
        return 0;
    }
    let table: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(FN_KORLEAGUE_CREATE_TABLE);
    if table(this.addr()) == 0 {
        show_error_at(0x9eb120, 0x20d);
        return 0;
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(0x9eb120, 0x213);
        return 0;
    }
    if exe::league_sort_table(this, 0) == 0 {
        show_error_at(0x9eb120, 0x21a);
        return 0;
    }
    bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_PREDICTED_POSITIONS);
    set_expectations_and_renew_officials(this)
}

/// Comparer for `kor_league_start_new_season`: only the original runs (it frees and rebuilds the league); the year must
/// go up by one.
pub(crate) unsafe extern "thiscall" fn compare_kor_league_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_KOR_LEAGUE_START_NEW_SEASON);
    compare_state_league_new_season("kor_league_start_new_season", League(this), || o(this))
}

/// The K League rules: a triple round robin (3 legs), 3 points a win and 1 a draw, tiebreakers 1, 2 and 3, no
/// promotion or relegation (no league above or below), club sides, league category, 7 substitutes and 3 changes, fixed
/// squad numbers; then the season schedule.
///
/// Writes the bytes and words of `set_k_league_rules` (`+0xab` and `+0xdb` words 0, `+0xbe`..`+0xc1` 0, `+0x3c` word
/// 3, `+0xc2` 3, `+0xc7` 3, `+0x4a` 3, `+0xc4` 2, `+0xc6` 2, `+0x52` 2, `+0xc3` 1, `+0x42` 1, `+0xc5` 1, `+0x1c` and
/// `+0x20` −1, `+0x49` 7), then the round table of stage −1 (virtual +0x3c: push 0; push &`+0x3a`; push &`+0xa9`;
/// push −1 -> thiscall, ret 0x10) into `.round_dates()` (`create_main_schedule`). Returns 1.
/// Original: `KorLeague::set_up_rules` (0x66bcc0, kor_league.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_set_up_rules(this: usize) -> u32 {
    set_k_league_rules(this);
    covered!("mwf_11 k league rules");
    create_main_schedule(League(this));
    1
}

/// Comparer for `kor_league_set_up_rules`: side by side over the league object without the schedule outputs (+0x3a,
/// +0xa9, +0xba, which the virtual +0x3c allocates); the copy only writes the rule fields.
pub(crate) unsafe extern "thiscall" fn compare_kor_league_set_up_rules(this: usize) -> u32 {
    let reg = league_regions_without_schedule(this);
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&reg, || original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_KOR_LEAGUE_SET_UP_RULES)(this), || {
        set_k_league_rules(this);
        1
    });
    SCOREBOARD.record(same && r == n, || format!("kor_league_set_up_rules({:x}) original={} rust={} {:?} {:?}", this, r, n, mo, mr));
    r
}

/// Writes the K League rule fields (what `kor_league_set_up_rules` writes before the schedule).
pub(crate) unsafe fn set_k_league_rules(o: usize) {
    write_u16_at(o, 0xab, 0); // no match rule bits
    write_u16_at(o, 0xdb, 0);
    write_u8_at(o, 0xbe, 0); // nobody goes up or down
    write_u8_at(o, 0xbf, 0);
    write_u8_at(o, 0xc0, 0);
    write_u8_at(o, 0xc1, 0);
    write_u16_at(o, 0x3c, 3); // three round robins
    write_u8_at(o, 0xc2, 3); // mwf11: the K League points per win
    write_u8_at(o, 0xc7, 3);
    write_u8_at(o, 0x4a, 3); // substitutions
    write_u8_at(o, 0xc4, 2); // match category: league
    write_u8_at(o, 0xc6, 2);
    write_u8_at(o, 0x52, 2); // fixed squad numbering
    write_u8_at(o, 0xc3, 1); // points per draw
    write_u8_at(o, 0x42, 1); // club sides
    write_u8_at(o, 0xc5, 1); // tiebreakers 1, 2, 3
    write_u32_at(o, 0x1c, 0xffff_ffff); // no league above
    write_u32_at(o, 0x20, 0xffff_ffff); // no league below
    write_u8_at(o, 0x49, 7); // substitutes on the bench
}

pub(crate) const KOR_LEAGUE_DIVISION: NationDivision = NationDivision {
    vtable: 0x96cdd0,
    bench: None,
    discipline: discipline_rule::KOREA, // mwf22: the K League discipline rule
    stages: 0,
    set_up_rules: 0x66bcc0,
    create_table: 0x66bba0,
    source_file: 0x9eb120,
    box_lines: [0x47, 0x4e, 0x55, 0x5e, 0x65],
};

/// Destroys the Korean league: the table, the round dates and the statistics (no stages), then League::~League
/// (`drop_plain_league` with the vtable 0x96cdd0).
/// Original: `KorLeague::~KorLeague` (0x66b0a0, kor_league.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_kor_league(this: usize) {
    drop_plain_league((League(this)).addr(), 0x96cdd0);
}

/// The scalar deleting destructor of the Korean league (`delete_through`).
/// Original: `KorLeague::scalar_deleting_destructor` (0x66b080, kor_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_kor_league(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x66b0a0)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_kor_league(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_KOR_LEAGUE)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_kor_league(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_KOR_LEAGUE)(this, flags)
}

/// The K League schedule: only stage −1 (the byte; otherwise 0 with nothing written): `*out` (when given) = 1,
/// `*rounds` = 27, `*extra` = 0 and the table (`exe::crt_malloc` of 27 × 0x41; out of memory, the error box at line
/// 0xa1 of kor_league.cpp and 0) with `KOREAN_LEAGUE_2002` when the league's year is 2002 (the original passes the
/// literal 2002 as the year of round 0 there, the same value) and `KOREAN_LEAGUE_ROUNDS` otherwise
/// (`fra_third_write_league_rounds`). Returns the table.
/// Original: `KorLeague::create_schedule` (0x66b130, kor_league.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn kor_league_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    if stage as u8 != 0xff {
        return 0;
    }
    let this = League(this);
    if !out.is_null() {
        *out = 1;
    }
    *rounds = 0x1b;
    *extra = 0;
    let t = exe::crt_malloc(0x6db);
    if t == 0 {
        show_error_at(0x9eb120, 0xa1);
        return 0;
    }
    covered!("cx12_14 korean schedule");
    let table: &[FraThirdLeagueRound] = if this.year() == 0x7d2 { &KOREAN_LEAGUE_2002 } else { &KOREAN_LEAGUE_ROUNDS }; // cx12_14: the 2002 dates
    fra_third_write_league_rounds(t, this.year() as u16 as u32, 0, table);
    t
}

/// The K League table: 10 clubs (`league::CLUB_COUNT`), the table allocated (`exe::crt_malloc` of 10 × 0x3b; out of
/// memory, the error box at line 0x1a1 of kor_league.cpp and 0); every club of the database (`G_CLUB_COUNT`, re-read
/// each turn) whose `club::DIVISION` is this league's competition record (the pointer, not the id) takes the next row
/// (`exe::league_init_table_row`(row, club, 0, 0)) until the ten rows are full; with fewer, 0. Full: the prize fund for
/// a 10,000 share per place (`set_prize_fund`: `league::PRIZE_FUND`, `league::PRIZE_MODE` = 1) and 1.
/// Original: `KorLeague::create_table` (0x66bba0, kor_league.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn kor_league_create_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(0xa);
    let t = exe::crt_malloc(0x24e);
    this.set_table(t);
    if t == 0 {
        show_error_at(0x9eb120, 0x1a1);
        return 0;
    }
    let mut rows = 0u8;
    let mut k = 0i32;
    while k < read_i32(G_CLUB_COUNT) {
        let club = club_at(k as isize);
        let division = club.division().addr();
        if division != 0 && division == this.competition().addr() {
            exe::league_init_table_row(this, rows as u32, club, 0, 0);
            rows = rows.wrapping_add(1);
            if rows as i8 as i16 == this.club_count() {
                break;
            }
        }
        k += 1;
    }
    if rows as i8 as i16 != this.club_count() {
        return 0;
    }
    covered!("cx12_14 korean table");
    set_prize_fund(this, 0x2710); // cx12_14: the Korean quota
    1
}

/// Comparer for `kor_league_create_schedule`: side by side over the outputs and the written table (`compare_c1_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_kor_league_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_KOR_LEAGUE_CREATE_SCHEDULE);
    compare_c1_schedule("kor_league_create_schedule", stage, rounds, extra, out, || o(this, stage, rounds, extra, out), |r, e, l| kor_league_create_schedule(this, stage, r, e, l))
}

/// Comparer for `kor_league_create_table`: only the original runs (it allocates), against the plan
/// (`compare_japanese_table` with the Korean league's key, no clearing, the 10,000 share).
pub(crate) unsafe extern "thiscall" fn compare_kor_league_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_KOR_LEAGUE_CREATE_TABLE);
    compare_japanese_table("kor_league_create_table", League(this), 0xa, KEY_CLUB_COMP_KOREAN_LEAGUE, false, 0x2710, || o(this))
}

/// The K League rounds of the 2002 season: 28 July to 27 October.
pub(crate) const KOREAN_LEAGUE_2002: [FraThirdLeagueRound; 27] = [
    (28, 6, 0, 5, 1, &[(-1, -1, -1)]), // 0: 28 jul
    (1, 7, 0, 2, 2, &[(-1, -1, -1)]), // 1: 1 aug
    (4, 7, 0, 5, 1, &[(-1, -1, -1)]), // 2: 4 aug
    (8, 7, 0, 2, 2, &[(-1, -1, -1)]), // 3: 8 aug
    (11, 7, 0, 5, 1, &[(-1, -1, -1)]), // 4: 11 aug
    (15, 7, 0, 2, 2, &[(-1, -1, -1)]), // 5: 15 aug
    (18, 7, 0, 5, 1, &[(-1, -1, -1)]), // 6: 18 aug
    (22, 7, 0, 2, 2, &[(-1, -1, -1)]), // 7: 22 aug
    (25, 7, 0, 5, 1, &[(-1, -1, -1)]), // 8: 25 aug
    (29, 7, 0, 2, 2, &[(-1, -1, -1)]), // 9: 29 aug
    (1, 8, 0, 5, 1, &[(-1, -1, -1)]), // 10: 1 sep
    (4, 8, 0, 2, 2, &[(-1, -1, -1)]), // 11: 4 sep
    (8, 8, 0, 5, 1, &[(-1, -1, -1)]), // 12: 8 sep
    (12, 8, 0, 2, 2, &[(-1, -1, -1)]), // 13: 12 sep
    (15, 8, 0, 5, 1, &[(-1, -1, -1)]), // 14: 15 sep
    (19, 8, 0, 2, 2, &[(-1, -1, -1)]), // 15: 19 sep
    (22, 8, 0, 5, 1, &[(-1, -1, -1)]), // 16: 22 sep
    (26, 8, 0, 2, 2, &[(-1, -1, -1)]), // 17: 26 sep
    (29, 8, 0, 5, 2, &[(-1, -1, -1)]), // 18: 29 sep
    (3, 9, 0, 2, 1, &[(-1, -1, -1)]), // 19: 3 oct
    (6, 9, 0, 5, 2, &[(-1, -1, -1)]), // 20: 6 oct
    (10, 9, 0, 2, 1, &[(-1, -1, -1)]), // 21: 10 oct
    (13, 9, 0, 5, 2, &[(-1, -1, -1)]), // 22: 13 oct
    (17, 9, 0, 2, 1, &[(-1, -1, -1)]), // 23: 17 oct
    (20, 9, 0, 5, 2, &[(-1, -1, -1)]), // 24: 20 oct
    (24, 9, 0, 2, 1, &[(-1, -1, -1)]), // 25: 24 oct
    (27, 9, 0, 5, 2, &[(-1, -1, -1)]), // 26: 27 oct
];

/// The K League rounds of any other season: 16 June to 27 October.
pub(crate) const KOREAN_LEAGUE_ROUNDS: [FraThirdLeagueRound; 27] = [
    (16, 5, 0, 5, 1, &[(-1, -1, -1)]), // 0: 16 jun
    (20, 5, 0, 2, 2, &[(-1, -1, -1)]), // 1: 20 jun
    (23, 5, 0, 5, 1, &[(-1, -1, -1)]), // 2: 23 jun
    (27, 5, 0, 2, 2, &[(-1, -1, -1)]), // 3: 27 jun
    (30, 5, 0, 5, 1, &[(-1, -1, -1)]), // 4: 30 jun
    (7, 6, 0, 5, 1, &[(-1, -1, -1)]), // 5: 7 jul
    (11, 6, 0, 2, 2, &[(-1, -1, -1)]), // 6: 11 jul
    (14, 6, 0, 5, 2, &[(-1, -1, -1)]), // 7: 14 jul
    (21, 6, 0, 5, 1, &[(-1, -1, -1)]), // 8: 21 jul
    (25, 6, 0, 2, 2, &[(-1, -1, -1)]), // 9: 25 jul
    (28, 6, 0, 5, 1, &[(-1, -1, -1)]), // 10: 28 jul
    (1, 7, 0, 2, 2, &[(-1, -1, -1)]), // 11: 1 aug
    (18, 7, 0, 5, 1, &[(-1, -1, -1)]), // 12: 18 aug
    (22, 7, 0, 2, 2, &[(-1, -1, -1)]), // 13: 22 aug
    (25, 7, 0, 5, 1, &[(-1, -1, -1)]), // 14: 25 aug
    (29, 7, 0, 2, 2, &[(-1, -1, -1)]), // 15: 29 aug
    (1, 8, 0, 5, 1, &[(-1, -1, -1)]), // 16: 1 sep
    (5, 8, 0, 2, 2, &[(-1, -1, -1)]), // 17: 5 sep
    (8, 8, 0, 5, 2, &[(-1, -1, -1)]), // 18: 8 sep
    (19, 8, 0, 2, 1, &[(-1, -1, -1)]), // 19: 19 sep
    (22, 8, 0, 5, 2, &[(-1, -1, -1)]), // 20: 22 sep
    (26, 8, 0, 2, 1, &[(-1, -1, -1)]), // 21: 26 sep
    (13, 9, 0, 5, 2, &[(-1, -1, -1)]), // 22: 13 oct
    (17, 9, 0, 2, 1, &[(-1, -1, -1)]), // 23: 17 oct
    (20, 9, 0, 5, 2, &[(-1, -1, -1)]), // 24: 20 oct
    (24, 9, 0, 2, 1, &[(-1, -1, -1)]), // 25: 24 oct
    (27, 9, 0, 5, 2, &[(-1, -1, -1)]), // 26: 27 oct
];
