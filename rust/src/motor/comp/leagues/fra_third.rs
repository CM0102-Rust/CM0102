use super::*;

/// Describes one round of the 0x41-byte table.
///
/// It holds the date (day, month 0..11, years to add to the league year +0x40, the weekday the date is moved to), the
/// code of byte +4 ([inference] the half of the season) and the TV slots in order (weekday, half, how many matches; the
/// list ends with −1).
pub(crate) type FraThirdLeagueRound = (i8, i8, i8, i8, i8, &'static [(i8, i8, i8)]);

/// Sets the dates and match slots of rounds `primeira`.. of table `t`, in the original routine's order.
///
/// For each round, the date (`league_round_set_date`: push 0; push year; push code; push week; push years; push month; push day; push
/// i; push t; add esp -> cdecl: value 0) and the slots (`store_round_match`: push 0; push c; push b; push a; push j; push i; push
/// t; add esp -> cdecl, value 0).
pub(crate) unsafe fn fra_third_write_league_rounds(t: usize, year: u32, first: i32, table: &[FraThirdLeagueRound]) {
    for (k, &(day, mes, anos, semana, code, faixas)) in table.iter().enumerate() {
        let i = first + k as i32;
        exe::league_round_set_date(t, i, day as i32, mes as i32, anos as i32, semana as i32, code as i32, year, 0);
        for (j, &(a, b, c)) in faixas.iter().enumerate() {
            exe::league_round_set_match_slot(t, i, j as i32, a as i32, b as i32, c as i32, 0);
        }
    }
}

/// Collects the bytes of an n-round league table the game reads: date, +0x3d..+0x40 and match slots up to the
/// terminator in the guide table.
pub(crate) unsafe fn written_league_round_bytes(t: usize, guia: usize, n: usize) -> Vec<u8> {
    let mut v = Vec::new();
    for r in 0..n {
        let e = t + r * 0x41;
        v.extend_from_slice(core::slice::from_raw_parts(e as *const u8, 5));
        v.extend_from_slice(core::slice::from_raw_parts((e + league_round_date::VENUE_VALUE) as *const u8, 4));
        for j in 0..8usize {
            v.extend_from_slice(core::slice::from_raw_parts((e + 5 + j * 7) as *const u8, 7));
            if read_i8(guia + r * 0x41 + 5 + j * 7 + 4) == -1 {
                break;
            }
        }
    }
    v
}

/// O que muda entre as ligas de fase única.
pub(crate) struct FraThirdSingleStageLeague {
    pub(crate) rounds: i16,
    pub(crate) file: usize,
    pub(crate) row: u32,
    pub(crate) table: &'static [FraThirdLeagueRound],
    pub(crate) branch: &'static str,
}

/// The common create_schedule body (thiscall(league, stage, &rounds, &extra, &é_liga), ret 0x10; no saved state): only
/// the main stage (−1; the others return 0 without writing anything).
///
/// é_liga (if requested) = 1, the rounds, extra = 0, the table of rounds × 0x41 bytes (malloc `exe::crt_malloc`: push; add esp,
/// 4 -> cdecl; out of memory: the box and 0) with the league's dates and slots. Returns the table.
pub(crate) unsafe fn create_league_schedule(this: League, stage: u32, rodadas: *mut i16, extra: *mut i16, league: *mut i32, p: &FraThirdSingleStageLeague) -> usize {
    if stage as u8 != 0xff {
        return 0;
    }
    if !league.is_null() {
        *league = 1;
    }
    *rodadas = p.rounds;
    *extra = 0;
    let t = exe::crt_malloc(p.rounds as u32 * 0x41);
    if t == 0 {
        show_error_at(p.file, p.row);
        return 0;
    }
    covered!(p.branch);
    let ano = (this.year() as u16) as u32;
    fra_third_write_league_rounds(t, ano, 0, p.table);
    t
}

/// a terceira divisão (o National), 38 rodadas de 7/ago a 20/mai, sem faixas de TV
pub(crate) const FRENCH_THIRD_DIVISION_ROUNDS: [FraThirdLeagueRound; 38] = [
    (7, 7, 0, 5, 2, &[(-1, -1, -1)]), // 0: 7/ago
    (13, 7, 0, 4, 2, &[(-1, -1, -1)]), // 1: 13/ago
    (17, 7, 0, 1, 2, &[(-1, -1, -1)]), // 2: 17/ago
    (21, 7, 0, 5, 2, &[(-1, -1, -1)]), // 3: 21/ago
    (28, 7, 0, 5, 2, &[(-1, -1, -1)]), // 4: 28/ago
    (3, 8, 0, 4, 2, &[(-1, -1, -1)]), // 5: 3/set
    (7, 8, 0, 1, 2, &[(-1, -1, -1)]), // 6: 7/set
    (11, 8, 0, 5, 2, &[(-1, -1, -1)]), // 7: 11/set
    (18, 8, 0, 5, 2, &[(-1, -1, -1)]), // 8: 18/set
    (25, 8, 0, 5, 2, &[(-1, -1, -1)]), // 9: 25/set
    (2, 9, 0, 5, 2, &[(-1, -1, -1)]), // 10: 2/out
    (8, 9, 0, 4, 2, &[(-1, -1, -1)]), // 11: 8/out
    (12, 9, 0, 1, 2, &[(-1, -1, -1)]), // 12: 12/out
    (16, 9, 0, 5, 2, &[(-1, -1, -1)]), // 13: 16/out
    (30, 9, 0, 5, 2, &[(-1, -1, -1)]), // 14: 30/out
    (12, 10, 0, 4, 2, &[(-1, -1, -1)]), // 15: 12/nov
    (20, 10, 0, 5, 2, &[(-1, -1, -1)]), // 16: 20/nov
    (1, 11, 0, 2, 2, &[(-1, -1, -1)]), // 17: 1/dez
    (4, 11, 0, 5, 2, &[(-1, -1, -1)]), // 18: 4/dez
    (11, 11, 0, 5, 2, &[(-1, -1, -1)]), // 19: 11/dez
    (7, 0, 1, 4, 2, &[(-1, -1, -1)]), // 20: 7/jan (+1 ano)
    (15, 0, 1, 5, 2, &[(-1, -1, -1)]), // 21: 15/jan (+1 ano)
    (28, 0, 1, 4, 2, &[(-1, -1, -1)]), // 22: 28/jan (+1 ano)
    (5, 1, 1, 5, 2, &[(-1, -1, -1)]), // 23: 5/fev (+1 ano)
    (18, 1, 1, 4, 2, &[(-1, -1, -1)]), // 24: 18/fev (+1 ano)
    (26, 1, 1, 5, 2, &[(-1, -1, -1)]), // 25: 26/fev (+1 ano)
    (3, 2, 1, 4, 2, &[(-1, -1, -1)]), // 26: 3/mar (+1 ano)
    (11, 2, 1, 5, 2, &[(-1, -1, -1)]), // 27: 11/mar (+1 ano)
    (18, 2, 1, 5, 2, &[(-1, -1, -1)]), // 28: 18/mar (+1 ano)
    (25, 2, 1, 5, 2, &[(-1, -1, -1)]), // 29: 25/mar (+1 ano)
    (31, 2, 1, 4, 2, &[(-1, -1, -1)]), // 30: 31/mar (+1 ano)
    (8, 3, 1, 5, 2, &[(-1, -1, -1)]), // 31: 8/abr (+1 ano)
    (15, 3, 1, 5, 2, &[(-1, -1, -1)]), // 32: 15/abr (+1 ano)
    (21, 3, 1, 4, 2, &[(-1, -1, -1)]), // 33: 21/abr (+1 ano)
    (29, 3, 1, 5, 2, &[(-1, -1, -1)]), // 34: 29/abr (+1 ano)
    (5, 4, 1, 4, 2, &[(-1, -1, -1)]), // 35: 5/mai (+1 ano)
    (13, 4, 1, 5, 2, &[(-1, -1, -1)]), // 36: 13/mai (+1 ano)
    (20, 4, 1, 5, 2, &[(-1, -1, -1)]), // 37: 20/mai (+1 ano)
];

/// The second division: 38 rounds from 31 July to 20 May; 18 rounds with one TV slot (day 5, half 1, 1 match).
pub(crate) const SECOND_DIVISION_ROUNDS: [FraThirdLeagueRound; 38] = [
    (31, 6, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 0: 31/jul
    (7, 7, 0, 5, 2, &[(-1, -1, -1)]), // 1: 7/ago
    (13, 7, 0, 4, 2, &[(-1, -1, -1)]), // 2: 13/ago
    (18, 7, 0, 1, 2, &[(-1, -1, -1)]), // 3: 18/ago
    (21, 7, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 4: 21/ago
    (27, 7, 0, 4, 2, &[(-1, -1, -1)]), // 5: 27/ago
    (3, 8, 0, 4, 2, &[(-1, -1, -1)]), // 6: 3/set
    (7, 8, 0, 1, 2, &[(-1, -1, -1)]), // 7: 7/set
    (11, 8, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 8: 11/set
    (18, 8, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 9: 18/set
    (25, 8, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 10: 25/set
    (1, 9, 0, 4, 2, &[(-1, -1, -1)]), // 11: 1/out
    (8, 9, 0, 4, 2, &[(-1, -1, -1)]), // 12: 8/out
    (16, 9, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 13: 16/out
    (23, 9, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 14: 23/out
    (30, 9, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 15: 30/out
    (6, 10, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 16: 6/nov
    (9, 10, 0, 1, 2, &[(-1, -1, -1)]), // 17: 9/nov
    (12, 10, 0, 4, 2, &[(-1, -1, -1)]), // 18: 12/nov
    (20, 10, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 19: 20/nov
    (4, 11, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 20: 4/dez
    (11, 11, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 21: 11/dez
    (15, 0, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 22: 15/jan (+1 ano)
    (26, 0, 1, 2, 2, &[(-1, -1, -1)]), // 23: 26/jan (+1 ano)
    (2, 1, 1, 2, 2, &[(-1, -1, -1)]), // 24: 2/fev (+1 ano)
    (5, 1, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 25: 5/fev (+1 ano)
    (16, 1, 1, 2, 2, &[(-1, -1, -1)]), // 26: 16/fev (+1 ano)
    (26, 1, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 27: 26/fev (+1 ano)
    (11, 2, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 28: 11/mar (+1 ano)
    (24, 2, 1, 4, 2, &[(-1, -1, -1)]), // 29: 24/mar (+1 ano)
    (28, 2, 1, 1, 2, &[(-1, -1, -1)]), // 30: 28/mar (+1 ano)
    (8, 3, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 31: 8/abr (+1 ano)
    (15, 3, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 32: 15/abr (+1 ano)
    (21, 3, 1, 4, 2, &[(-1, -1, -1)]), // 33: 21/abr (+1 ano)
    (28, 3, 1, 4, 2, &[(-1, -1, -1)]), // 34: 28/abr (+1 ano)
    (5, 4, 1, 4, 2, &[(-1, -1, -1)]), // 35: 5/mai (+1 ano)
    (13, 4, 1, 5, 2, &[(-1, -1, -1)]), // 36: 13/mai (+1 ano)
    (20, 4, 1, 5, 2, &[(-1, -1, -1)]), // 37: 20/mai (+1 ano)
];

/// The bottom division: the same table as the second one, with the TV slot also in the last two rounds.
pub(crate) const LOWER_DIVISION_ROUNDS: [FraThirdLeagueRound; 38] = [
    (31, 6, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 0: 31/jul
    (7, 7, 0, 5, 2, &[(-1, -1, -1)]), // 1: 7/ago
    (13, 7, 0, 4, 2, &[(-1, -1, -1)]), // 2: 13/ago
    (18, 7, 0, 1, 2, &[(-1, -1, -1)]), // 3: 18/ago
    (21, 7, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 4: 21/ago
    (27, 7, 0, 4, 2, &[(-1, -1, -1)]), // 5: 27/ago
    (3, 8, 0, 4, 2, &[(-1, -1, -1)]), // 6: 3/set
    (7, 8, 0, 1, 2, &[(-1, -1, -1)]), // 7: 7/set
    (11, 8, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 8: 11/set
    (18, 8, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 9: 18/set
    (25, 8, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 10: 25/set
    (1, 9, 0, 4, 2, &[(-1, -1, -1)]), // 11: 1/out
    (8, 9, 0, 4, 2, &[(-1, -1, -1)]), // 12: 8/out
    (16, 9, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 13: 16/out
    (23, 9, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 14: 23/out
    (30, 9, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 15: 30/out
    (6, 10, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 16: 6/nov
    (9, 10, 0, 1, 2, &[(-1, -1, -1)]), // 17: 9/nov
    (12, 10, 0, 4, 2, &[(-1, -1, -1)]), // 18: 12/nov
    (20, 10, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 19: 20/nov
    (4, 11, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 20: 4/dez
    (11, 11, 0, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 21: 11/dez
    (15, 0, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 22: 15/jan (+1 ano)
    (26, 0, 1, 2, 2, &[(-1, -1, -1)]), // 23: 26/jan (+1 ano)
    (2, 1, 1, 2, 2, &[(-1, -1, -1)]), // 24: 2/fev (+1 ano)
    (5, 1, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 25: 5/fev (+1 ano)
    (16, 1, 1, 2, 2, &[(-1, -1, -1)]), // 26: 16/fev (+1 ano)
    (26, 1, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 27: 26/fev (+1 ano)
    (11, 2, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 28: 11/mar (+1 ano)
    (24, 2, 1, 4, 2, &[(-1, -1, -1)]), // 29: 24/mar (+1 ano)
    (28, 2, 1, 1, 2, &[(-1, -1, -1)]), // 30: 28/mar (+1 ano)
    (8, 3, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 31: 8/abr (+1 ano)
    (15, 3, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 32: 15/abr (+1 ano)
    (21, 3, 1, 4, 2, &[(-1, -1, -1)]), // 33: 21/abr (+1 ano)
    (28, 3, 1, 4, 2, &[(-1, -1, -1)]), // 34: 28/abr (+1 ano)
    (5, 4, 1, 4, 2, &[(-1, -1, -1)]), // 35: 5/mai (+1 ano)
    (13, 4, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 36: 13/mai (+1 ano)
    (20, 4, 1, 5, 2, &[(5, 1, 1), (-1, -1, -1)]), // 37: 20/mai (+1 ano)
];

pub(crate) const FRENCH_THIRD_LEAGUE: FraThirdSingleStageLeague = FraThirdSingleStageLeague { rounds: 0x26, file: 0x9ccc80, row: 0xa6, table: &FRENCH_THIRD_DIVISION_ROUNDS, branch: "cqo_4 calendario da terceira francesa" };
pub(crate) const FRENCH_SECOND_DIVISION_LEAGUE: FraThirdSingleStageLeague = FraThirdSingleStageLeague { rounds: 0x26, file: 0x9ccc0c, row: 0xa7, table: &SECOND_DIVISION_ROUNDS, branch: "cqo_4 calendario da segunda francesa" };
pub(crate) const LOWER_DIVISION_LEAGUE: FraThirdSingleStageLeague = FraThirdSingleStageLeague { rounds: 0x26, file: 0x9ccbd0, row: 0xa9, table: &LOWER_DIVISION_ROUNDS, branch: "cqo_4 calendario da divisao de baixo francesa" };

/// the National schedule: 38 rounds (home and away with 20 clubs), from 7 August to 20 May of the next year, mostly at
/// weekends and some midweek; round 21 already on 7 January; no TV slots (no match moves day); main stage only
/// Original: `FraThird::create_schedule` (0x5bfe30, fra_third.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn fra_third_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    create_league_schedule(League(this), stage, rounds, extra, league, &FRENCH_THIRD_LEAGUE)
}

/// Sets up the rules of the French National: 4 go up in 2001 and 3 afterwards, 4 go down (no league below in the game);
/// 3 substitutes and 3 substitutions. `FraThird::set_up_rules()`: the common rules, 2 rounds, 3 points; 4 promoted in
/// 2001 and 3 afterwards (`+0xbe`), 4 relegated (`+0xc1`); the second division above
/// (`KEY_CLUB_COMP_FRENCH_SECOND_DIVISION`), none below (`+0x20` = −1), `+0xa7` (the season's matches) = −1 (recomputed
/// by `0x687430`) and 3 substitutes (`+0x49`).
/// Original: `FraThird::set_up_rules` (0x5c0700, fra_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_third_set_up_rules(this: usize) -> u32 {
    covered!("cqj_5 national rules");
    fra_first_apply_league_rules(League(this), &national_division_rules(this))
}

/// the National has 20 clubs; prize fund of 20,000 per place; TV pays 200,000 to each club
/// Original: `FraThird::create_table` (0x5c05d0, fra_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_third_create_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(0x14);
    if fra_first_fill_league_table(this, 0x9ccc80, 0x15d, KEY_CLUB_COMP_FRENCH_NATIONAL) != Some(true) {
        return 0;
    }
    set_prize_fund(this, 0x4e20);
    eng_prm_pay_tv_rights(this.addr(), 0x30d40, 0);
    1
}

/// the French third division (the National): discipline 0xc, only the league
/// Original: `FraThird::FraThird` (0x5bfb40, fra_third.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_fra_third(this: usize, year: u32, record: usize) -> usize {
    construct_division_league(League(this), year, record, &FRENCH_THIRD_DIVISION)
}

/// The season turnover of the French National: the season archived in the statistics, the table, the round dates and the stages
/// cleared, the year moved on by one and the rules, the table, the fixtures and the order rebuilt; then the predicted
/// positions, the board expectations and the referee renewal.
///
/// The league turnover template of Brazil's Series B (`bra_nat_second_start_new_season`, checked instruction by
/// instruction): `league::SEASON_CLOSED` = 0, then `rebuild_season`: the table freed (League::free_table
/// `exe::league_free_table`, thiscall(this, 0), ret 4); `.round_dates()` freed (`exe::crt_free`) and zeroed; with
/// statistics, Comp_Stats::archive_season_and_reset (`exe::comp_stats_archive_season_and_reset`, thiscall(stats, 1),
/// ret 4); with a current stage ≥ 0, the stages 0..=`.current_stage()` destroyed (virtual 0 with 1; the stage array
/// itself is kept); the year up by one and `league::CURRENT_STAGE` = −1. Then, each with its own box (fra_third.cpp, lines 0x1ce, 0x1d5,
/// 0x1db and 0x1e2) when it returns 0: the rules (virtual `comp_vtable::SET_UP_RULES`), the table (FraThird::create_table at 0x5c05d0, thiscall, ret 0),
/// the fixtures (League::create_fixtures `exe::league_create_fixtures`) and the order (League::sort_table
/// `exe::league_sort_table`, thiscall(this, 0), ret 4); then the predicted positions (virtual
/// `comp_vtable::SET_PREDICTED_POSITIONS`), the board expectations (League::set_club_season_expectations) and the
/// referee renewal (OfficialsManager::renew_officials `exe::officialsmanager_renew_officials`,
/// thiscall([`G_OFFICIALS_MANAGER`], `.competition()`), ret 4), whose eax it returns. After a box the copy returns 0
/// (the original returns the box's eax; the turnover's caller does not read it).
/// Original: `FraThird::start_new_season` (0x5c07c0, fra_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_third_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    if !rebuild_season(this, 0x5c05d0, 0x9ccc80, [0x1ce, 0x1d5, 0x1db, 0x1e2], 1) { // mwf7: the turnover of the French National
        return 0;
    }
    covered!("mwf_7 French National rollover");
    set_expectations_and_renew_officials(this)
}

/// Comparer for `fra_third_start_new_season`: only the original runs (it frees and rebuilds the league); the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_fra_third_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_FRA_THIRD_START_NEW_SEASON);
    compare_state_league_new_season("fra_third_start_new_season", League(this), || o(this))
}

/// Destroys the French Third Division (`drop_stats_league` with the vtable 0x96ad80).
/// Original: `FraThird::~FraThird` (0x5bfd70, fra_third.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_fra_third(this: usize) {
    drop_stats_league(this, 0x96ad80);
}

/// The scalar deleting destructor of the French Third Division (`delete_through`).
/// Original: `FraThird::scalar_deleting_destructor` (0x5bfd50, fra_third.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_fra_third(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x5bfd70)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_fra_third(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_FRA_THIRD)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_fra_third(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_FRA_THIRD)(this, flags)
}
