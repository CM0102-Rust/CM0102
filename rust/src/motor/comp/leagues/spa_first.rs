use super::*;

/// Describes one round of the 0x41-byte table.
///
/// It holds the date (day, month 0..11, years to add to the league year +0x40, the weekday the date is moved to), the
/// code of byte +4 ([inference] the half of the season) and the TV slots in order (weekday, half, how many matches; the
/// list ends with −1).
pub(crate) type SpaFirstLeagueRound = (i8, i8, i8, i8, i8, &'static [(i8, i8, i8)]);

/// Sets the dates and match slots of rounds `primeira`.. of table `t`, in the original routine's order.
///
/// For each round, the date (`league_round_set_date`: push 0; push year; push code; push week; push years; push month; push day; push
/// i; push t; add esp -> cdecl: value 0) and the slots (`store_round_match`: push 0; push c; push b; push a; push j; push i; push
/// t; add esp -> cdecl, value 0).
pub(crate) unsafe fn spa_first_write_league_rounds(t: usize, year: u32, first: i32, table: &[SpaFirstLeagueRound]) {
    for (k, &(dia, mes, anos, semana, codigo, faixas)) in table.iter().enumerate() {
        let i = first + k as i32;
        exe::league_round_set_date(t, i, dia as i32, mes as i32, anos as i32, semana as i32, codigo as i32, year, 0);
        for (j, &(a, b, c)) in faixas.iter().enumerate() {
            exe::league_round_set_match_slot(t, i, j as i32, a as i32, b as i32, c as i32, 0);
        }
    }
}

/// The main stage with the Christmas rounds.
///
/// The opening rounds in sequence; then the date of 1 December of the year (Date::Date `exe::date_date_549f70`: push −1; push year;
/// push 0xb; push 1; lea ecx, local -> thiscall, ret 0x10) and the case chosen by the day of the reference round (+0,
/// word; a round of `casos` moved to the weekday): k = (round day − date day + 1, in 16 bits) − `ajuste`; from 0 to 6
/// it picks the Christmas rounds; outside that, the error box for line `linha` and those of the default case (the
/// eighth); then the closing rounds.
pub(crate) struct SpaFirstChristmasSchedule {
    pub(crate) comeco: &'static [SpaFirstLeagueRound],
    pub(crate) reference: usize,
    pub(crate) adjust: i32,
    pub(crate) cases: [&'static [SpaFirstLeagueRound]; 8],
    pub(crate) end: &'static [SpaFirstLeagueRound],
    pub(crate) row: u32,
}

/// Writes the league round table with a winter break: start rounds, a middle block chosen by the day offset from 1
/// November, and end rounds [inference].
pub(crate) unsafe fn write_rounds_winter_break(t: usize, year: u32, n: &SpaFirstChristmasSchedule, file: usize) {
    spa_first_write_league_rounds(t, year, 0, n.comeco);
    let mut d = [0u16; 4];
    exe::date_date_549f70(&mut d, 1, 0xb, year, 0xffff_ffff);
    let day = read_u16(t + n.reference * 0x41);
    let k = (day.wrapping_sub(d[0]).wrapping_add(1) as i16 as i32).wrapping_sub(n.adjust);
    let case = if k as u32 > 6 {
        show_error_at(file, n.row);
        7
    } else {
        k as usize
    };
    let middle = n.cases[case];
    spa_first_write_league_rounds(t, year, n.comeco.len() as i32, middle);
    spa_first_write_league_rounds(t, year, (n.comeco.len() + middle.len()) as i32, n.end);
}

/// Side-by-side comparer for create_round_table at all stages: the original routine with the caller's outputs, the copy
/// with its own outputs, starting from the same [0xb67a34].
///
/// The outputs and the written bytes of both tables must be equal (at stage −1 the league rounds,
/// `written_league_round_bytes`; at the others the cup rounds, `eng_cc_cup_written_round_bytes`); the copy's table is
/// freed (`exe::crt_free`, cdecl).
pub(crate) unsafe fn compare_league_round_table(name: &str, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32,
                       original: impl FnOnce() -> usize, copy: impl FnOnce(*mut i16, *mut i16, *mut i32) -> usize) -> usize {
    let (mut r2, mut e2, mut l2) = (0i16, 0i16, 0i32);
    let reg = [(0xb67a34usize, 4usize)];
    let pl2 = if league.is_null() { core::ptr::null_mut() } else { &mut l2 as *mut i32 };
    let (a, b, igual, _, _) = crate::comparison::side_by_side(&reg, original, || copy(&mut r2, &mut e2, pl2));
    let gravou = a != 0 || b != 0;
    let outs = !gravou || (*rounds == r2 && *extra == e2 && (league.is_null() || *league == l2));
    let table = if a != 0 && b != 0 {
        if stage as u8 == 0xff {
            let n = *rounds as usize;
            written_league_round_bytes(a, a, n) == written_league_round_bytes(b, a, n)
        } else {
            eng_cc_cup_written_round_bytes(a, *rounds) == eng_cc_cup_written_round_bytes(b, *rounds)
        }
    } else {
        a == 0 && b == 0
    };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(igual && outs && table, || format!("{}(stage {}): outs {} table {}", name, stage as u8 as i8, outs, table));
    a
}

/// a Primera espanhola: as rodadas antes do Natal (ano par)
pub(crate) const PRIMERA_EVEN_YEAR_EARLY_ROUNDS: [SpaFirstLeagueRound; 15] = [
    (30, 7, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 0: 30/ago
    (13, 8, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 1: 13/set
    (20, 8, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 2: 20/set
    (27, 8, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 3: 27/set
    (4, 9, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 4: 4/out
    (18, 9, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 5: 18/out
    (25, 9, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 6: 25/out
    (1, 10, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 7: 1/nov
    (8, 10, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 8: 8/nov
    (15, 10, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 9: 15/nov
    (22, 10, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 10: 22/nov
    (29, 10, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 11: 29/nov
    (6, 11, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 12: 6/dez
    (13, 11, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 13: 13/dez
    (20, 11, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 14: 20/dez
];

/// as rodadas do Natal quando a rodada 14 (a de referência) cai em 17/dez (ano par)
pub(crate) const PRIMERA_EVEN_YEAR_CHRISTMAS_ROUNDS_0: [SpaFirstLeagueRound; 1] = [
    (26, 11, 0, -1, 2, &[(-1, -1, -1)]), // 15: 26/dez
];

/// as rodadas do Natal quando a rodada 14 (a de referência) cai em 18/dez (ano par)
pub(crate) const PRIMERA_EVEN_YEAR_CHRISTMAS_1: [SpaFirstLeagueRound; 1] = [
    (26, 11, 0, -1, 2, &[(-1, -1, -1)]), // 15: 26/dez
];

/// as rodadas do Natal quando a rodada 14 (a de referência) cai em 19/dez (ano par)
pub(crate) const PRIMERA_EVEN_CHRISTMAS_ROUNDS_2: [SpaFirstLeagueRound; 1] = [
    (26, 11, 0, -1, 1, &[(-1, -1, -1)]), // 15: 26/dez
];

/// as rodadas do Natal quando a rodada 14 (a de referência) cai em 20/dez (ano par)
pub(crate) const PRIMERA_EVEN_YEAR_CHRISTMAS_ROUNDS_3: [SpaFirstLeagueRound; 1] = [
    (27, 11, 0, -1, 1, &[(5, 1, 1), (-1, -1, -1)]), // 15: 27/dez
];

/// as rodadas do Natal quando a rodada 14 (a de referência) cai em 21/dez (ano par)
pub(crate) const PRIMERA_EVEN_YEAR_CHRISTMAS_4: [SpaFirstLeagueRound; 1] = [
    (28, 11, 0, -1, 1, &[(5, 1, 1), (-1, -1, -1)]), // 15: 28/dez
];

/// as rodadas do Natal quando a rodada 14 (a de referência) cai em 22/dez (ano par)
pub(crate) const PRIMERA_EVEN_CHRISTMAS_ROUNDS_5: [SpaFirstLeagueRound; 1] = [
    (29, 11, 0, -1, 1, &[(5, 1, 1), (-1, -1, -1)]), // 15: 29/dez
];

/// as rodadas do Natal quando a rodada 14 (a de referência) cai em 23/dez (ano par)
pub(crate) const PRIMERA_EVEN_YEAR_CHRISTMAS_ROUNDS_6: [SpaFirstLeagueRound; 1] = [
    (30, 11, 0, -1, 1, &[(5, 1, 1), (-1, -1, -1)]), // 15: 30/dez
];

/// as rodadas do Natal no caso padrão (a rodada 14 fora de 17 a 23/dez: a caixa) (ano par)
pub(crate) const PRIMERA_EVEN_YEAR_CHRISTMAS_DEFAULT: [SpaFirstLeagueRound; 1] = [
    (27, 11, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 15: 27/dez
];

/// a Primera espanhola: as rodadas depois do Natal (ano par)
pub(crate) const PRIMERA_EVEN_YEAR_END: [SpaFirstLeagueRound; 22] = [
    (3, 0, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 16: 3/jan (+1 ano)
    (10, 0, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 17: 10/jan (+1 ano)
    (17, 0, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 18: 17/jan (+1 ano)
    (24, 0, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 19: 24/jan (+1 ano)
    (31, 0, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 20: 31/jan (+1 ano)
    (7, 1, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 21: 7/fev (+1 ano)
    (14, 1, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 22: 14/fev (+1 ano)
    (21, 1, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 23: 21/fev (+1 ano)
    (28, 1, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 24: 28/fev (+1 ano)
    (7, 2, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 25: 7/mar (+1 ano)
    (14, 2, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 26: 14/mar (+1 ano)
    (21, 2, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 27: 21/mar (+1 ano)
    (4, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 28: 4/abr (+1 ano)
    (11, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 29: 11/abr (+1 ano)
    (18, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 30: 18/abr (+1 ano)
    (25, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 31: 25/abr (+1 ano)
    (2, 4, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 32: 2/mai (+1 ano)
    (9, 4, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 33: 9/mai (+1 ano)
    (16, 4, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 34: 16/mai (+1 ano)
    (23, 4, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 35: 23/mai (+1 ano)
    (30, 4, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 36: 30/mai (+1 ano)
    (6, 5, 1, 6, 1, &[(-1, -1, -1)]), // 37: 6/jun (+1 ano)
];

/// a Primera espanhola: as rodadas antes do Natal (ano impar)
pub(crate) const PRIMERA_ODD_YEAR_START: [SpaFirstLeagueRound; 16] = [
    (22, 7, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 0: 22/ago
    (29, 7, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 1: 29/ago
    (12, 8, 0, 6, 2, &[(5, 1, 1), (-1, -1, -1)]), // 2: 12/set
    (19, 8, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 3: 19/set
    (26, 8, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 4: 26/set
    (3, 9, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 5: 3/out
    (17, 9, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 6: 17/out
    (20, 9, 0, 2, 2, &[(-1, -1, -1)]), // 7: 20/out
    (24, 9, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 8: 24/out
    (31, 9, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 9: 31/out
    (7, 10, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 10: 7/nov
    (21, 10, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 11: 21/nov
    (28, 10, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 12: 28/nov
    (5, 11, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 13: 5/dez
    (12, 11, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 14: 12/dez
    (19, 11, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 15: 19/dez
];

/// as rodadas do Natal quando a rodada 15 (a de referência) cai em 16/dez (ano impar)
pub(crate) const PRIMERA_ODD_YEAR_CHRISTMAS_0: [SpaFirstLeagueRound; 1] = [
    (23, 11, 0, -1, 1, &[(-1, -1, -1)]), // 16: 23/dez
];

/// as rodadas do Natal quando a rodada 15 (a de referência) cai em 17/dez (ano impar)
pub(crate) const PRIMERA_ODD_CHRISTMAS_ROUNDS_1: [SpaFirstLeagueRound; 1] = [
    (20, 11, 0, -1, 2, &[(-1, -1, -1)]), // 16: 20/dez
];

/// as rodadas do Natal quando a rodada 15 (a de referência) cai em 18/dez (ano impar)
pub(crate) const PRIMERA_ODD_YEAR_CHRISTMAS_ROUNDS_2: [SpaFirstLeagueRound; 1] = [
    (21, 11, 0, -1, 2, &[(-1, -1, -1)]), // 16: 21/dez
];

/// as rodadas do Natal quando a rodada 15 (a de referência) cai em 19/dez (ano impar)
pub(crate) const PRIMERA_ODD_YEAR_CHRISTMAS_3: [SpaFirstLeagueRound; 1] = [
    (22, 11, 0, -1, 1, &[(-1, -1, -1)]), // 16: 22/dez
];

/// as rodadas do Natal quando a rodada 15 (a de referência) cai em 20/dez (ano impar)
pub(crate) const PRIMERA_ODD_CHRISTMAS_ROUNDS_4: [SpaFirstLeagueRound; 1] = [
    (3, 0, 1, -1, 1, &[(-1, -1, -1)]), // 16: 3/jan (+1 ano)
];

/// as rodadas do Natal quando a rodada 15 (a de referência) cai em 21/dez (ano impar)
pub(crate) const PRIMERA_ODD_YEAR_CHRISTMAS_ROUNDS_5: [SpaFirstLeagueRound; 1] = [
    (28, 11, 0, -1, 1, &[(-1, -1, -1)]), // 16: 28/dez
];

/// as rodadas do Natal quando a rodada 15 (a de referência) cai em 22/dez (ano impar)
pub(crate) const PRIMERA_ODD_YEAR_CHRISTMAS_6: [SpaFirstLeagueRound; 1] = [
    (29, 11, 0, -1, 1, &[(5, 1, 1), (-1, -1, -1)]), // 16: 29/dez
];

/// as rodadas do Natal no caso padrão (a rodada 15 fora de 16 a 22/dez: a caixa) (ano impar)
pub(crate) const PRIMERA_ODD_CHRISTMAS_ROUNDS_DEFAULT: [SpaFirstLeagueRound; 1] = [
    (27, 11, 0, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 16: 27/dez
];

/// a Primera espanhola: as rodadas depois do Natal (ano impar)
pub(crate) const PRIMERA_ODD_LATE_ROUNDS: [SpaFirstLeagueRound; 21] = [
    (5, 0, 1, 2, 2, &[(-1, -1, -1)]), // 17: 5/jan (+1 ano)
    (9, 0, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 18: 9/jan (+1 ano)
    (16, 0, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 19: 16/jan (+1 ano)
    (23, 0, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 20: 23/jan (+1 ano)
    (30, 0, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 21: 30/jan (+1 ano)
    (6, 1, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 22: 6/fev (+1 ano)
    (13, 1, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 23: 13/fev (+1 ano)
    (20, 1, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 24: 20/fev (+1 ano)
    (27, 1, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 25: 27/fev (+1 ano)
    (5, 2, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 26: 5/mar (+1 ano)
    (12, 2, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 27: 12/mar (+1 ano)
    (19, 2, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 28: 19/mar (+1 ano)
    (26, 2, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 29: 26/mar (+1 ano)
    (2, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 30: 2/abr (+1 ano)
    (9, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 31: 9/abr (+1 ano)
    (16, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 32: 16/abr (+1 ano)
    (23, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 33: 23/abr (+1 ano)
    (30, 3, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 34: 30/abr (+1 ano)
    (7, 4, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 35: 7/mai (+1 ano)
    (14, 4, 1, 6, 1, &[(5, 1, 1), (-1, -1, -1)]), // 36: 14/mai (+1 ano)
    (21, 4, 1, 6, 1, &[(-1, -1, -1)]), // 37: 21/mai (+1 ano)
];

pub(crate) const PRIMERA_EVEN_CHRISTMAS_SCHEDULE: SpaFirstChristmasSchedule = SpaFirstChristmasSchedule { comeco: &PRIMERA_EVEN_YEAR_EARLY_ROUNDS, reference: 14, adjust: 17, cases: [&PRIMERA_EVEN_YEAR_CHRISTMAS_ROUNDS_0, &PRIMERA_EVEN_YEAR_CHRISTMAS_1, &PRIMERA_EVEN_CHRISTMAS_ROUNDS_2, &PRIMERA_EVEN_YEAR_CHRISTMAS_ROUNDS_3, &PRIMERA_EVEN_YEAR_CHRISTMAS_4, &PRIMERA_EVEN_CHRISTMAS_ROUNDS_5, &PRIMERA_EVEN_YEAR_CHRISTMAS_ROUNDS_6, &PRIMERA_EVEN_YEAR_CHRISTMAS_DEFAULT], end: &PRIMERA_EVEN_YEAR_END, row: 0x11b };
pub(crate) const PRIMERA_ODD_YEAR_CHRISTMAS: SpaFirstChristmasSchedule = SpaFirstChristmasSchedule { comeco: &PRIMERA_ODD_YEAR_START, reference: 15, adjust: 16, cases: [&PRIMERA_ODD_YEAR_CHRISTMAS_0, &PRIMERA_ODD_CHRISTMAS_ROUNDS_1, &PRIMERA_ODD_YEAR_CHRISTMAS_ROUNDS_2, &PRIMERA_ODD_YEAR_CHRISTMAS_3, &PRIMERA_ODD_CHRISTMAS_ROUNDS_4, &PRIMERA_ODD_YEAR_CHRISTMAS_ROUNDS_5, &PRIMERA_ODD_YEAR_CHRISTMAS_6, &PRIMERA_ODD_CHRISTMAS_ROUNDS_DEFAULT], end: &PRIMERA_ODD_LATE_ROUNDS, row: 0x1e1 };

/// the Primera schedule: 38 rounds (20 clubs), nearly all on Sunday (day 6) with one TV slot (one match on day 5); two
/// tables, by the parity of the year: in odd years (2001/02) from 22 August to 21 May, in even years from 30 August to
/// 6 June; in each, one fixed-date Christmas round (between 20 and 30 December, or 3 January) chosen by the day the
/// mid-December round falls on
/// Original: `SpaFirst::create_schedule` (0x84e450, spa_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn spa_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    match stage as u8 {
        0xff => {
            if !league.is_null() {
                *league = 1;
            }
            *rounds = 38;
            *extra = 0;
            let t = exe::crt_malloc(0x9a6);
            if t == 0 {
                show_error_at(0xa82844, 0xb0);
                return 0;
            }
            covered!("cqp_6 primera calendar");
            let year = (this.year() as u16) as u32;
            if (year as i16) % 2 != 0 {
                write_rounds_winter_break(t, year, &PRIMERA_ODD_YEAR_CHRISTMAS, 0xa82844);
            } else {
                write_rounds_winter_break(t, year, &PRIMERA_EVEN_CHRISTMAS_SCHEDULE, 0xa82844);
            }
            t
        }
        _ => 0,
    }
}

/// In the rehearsal (the comparer) the copy writes the rules and does not call virtual +0x3c (the round table, which
/// allocates).
pub(crate) static SPA_FIRST_RULES_DRY_RUN: AtomicBool = AtomicBool::new(false);

/// Writes the (offset, size, value) rules into the league and builds the main stage round table via virtual +0x3c into
/// +0xba (skipped in rehearsal); returns 1.
pub(crate) unsafe fn spa_first_apply_league_rules(this: League, written: &[(usize, u8, u32)]) -> u32 {
    for &(d, t, v) in written {
        match t {
            1 => *((this.addr() + d) as *mut u8) = v as u8,
            2 => write_u16(this.addr() + d, v as u16),
            _ => write_u32(this.addr() + d, v),
        }
    }
    if !SPA_FIRST_RULES_DRY_RUN.load(Relaxed) {
        let rounds: unsafe extern "thiscall" fn(usize, u32, usize, usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
        let t = rounds(this.addr(), 0xffff_ffff, this.addr() + league::ROUND_COUNT, this.addr() + league::STAGE_ID, 0);
        this.set_round_dates(t);
    }
    1
}

/// The rules common to the three Spanish leagues.
///
/// 1 point for a draw (+0xc3), category 2 for the matches (+0xc4), national clubs (+0x42 = 1), tie-breakers 4, 1 and 2
/// (+0xc5..+0xc7: head-to-head first [inference from code 4], then goal difference and goals scored), no relegation
/// play-off (+0xc0 = 0), rule bits +0xd9 = 0x43 (champion, top promotion places and the fixed round order), 7
/// substitutes (+0x49) and 3 substitutions (+0x4a).
pub(crate) fn spanish_common_rules() -> Vec<(usize, u8, u32)> {
    vec![(0xc3, 1, 1), (0xc4, 1, 2), (0x42, 1, 1), (0xc5, 1, 4), (0xc6, 1, 1), (0xc7, 1, 2), (0xc0, 1, 0), (0xd9, 2, 0x43), (0x49, 1, 7), (0x4a, 1, 3)]
}

/// La Primera (20 clubs, 38 rounds): 2 rounds, 3 points for a win and 1 for a draw; nobody goes up, the bottom 3 go
/// down to the Segunda; tie-breaks 4, 1, 2 and 3 [codes; inference: head to head, goal difference, goals for, wins]; 7
/// substitutes and 3 substitutions; fixed round order
/// Original: `SpaFirst::set_up_rules` (0x84fdf0, spa_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn spa_first_set_up_rules(this: usize) -> u32 {
    let this = League(this);
    covered!("cqk_4 primera rules");
    this.set_round_count((0x26) as i16);
    spa_first_apply_league_rules(this, &primera_rules())
}

/// Rule list for the Spanish First Division: common rules plus 3 relegated to the Second Division.
pub(crate) unsafe fn primera_rules() -> Vec<(usize, u8, u32)> {
    let mut v = spanish_common_rules();
    v.extend_from_slice(&[(0x3c, 2, 2), (0xc2, 1, 3), (0xc8, 1, 3), (0xab, 2, 0), (0xdb, 2, 0), (0xbe, 1, 0), (0xbf, 1, 0)]);
    v.push((0xc1, 1, 3)); // cqk4: a Primera rebaixa 3
    v.extend_from_slice(&[(0x1c, 4, 0xffff_ffff), (0x20, 4, read_usize(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION) as u32), (0x52, 1, 2)]);
    v
}

/// Rule list for the Spanish Second Division: common rules, promotion to the First and relegation to Second B when
/// selected.
pub(crate) unsafe fn segunda_rules(this: usize) -> Vec<(usize, u8, u32)> {
    let mut v = spanish_common_rules();
    v.extend_from_slice(&[(0x3c, 2, 2), (0xc2, 1, 3)]); // cqk4: a Segunda joga 2 turnos
    v.extend_from_slice(&[(0xc8, 1, 3), (0xbe, 1, 3), (0xbf, 1, 0), (0xc1, 1, 4), (0x1c, 4, read_usize(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION) as u32)]);
    let nation = Nation(read_usize(read_usize(this + 4) + competition::NATION));
    let below = if nation.league_selected() & 4 != 0 { read_usize(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B) as u32 } else { 0xffff_ffff };
    v.extend_from_slice(&[(0x20, 4, below), (0x52, 1, 2)]);
    v
}

/// Rule list for the lower Spanish division: common rules, promotion places and the First Division above.
pub(crate) unsafe fn lower_division_rules() -> Vec<(usize, u8, u32)> {
    let mut v = spanish_common_rules();
    v.extend_from_slice(&[(0x3c, 2, 2), (0xc2, 1, 3)]); // cqk4: the lower division gives 3 points per win
    v.extend_from_slice(&[(0xbe, 1, 2), (0xbf, 1, 2), (0xc1, 1, 4), (0x1c, 4, read_usize(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION) as u32), (0x20, 4, 0xffff_ffff)]);
    v
}

/// The comparer of the three Spanish rule routines (dry run, like that of `cqi_4`).
///
/// The original routine runs fully; the range `+0x1c`..`+0xec` is restored and the copy writes the rules without
/// virtual `+0x3c`; the listed fields must equal the original's (the Primera's `+0xa9`, which the virtual rewrites, is
/// left out), and the return value 1; at the end the original's range is kept.
pub(crate) unsafe fn spa_first_compare_league_rules(name: &str, this: League, written: Vec<(usize, u8, u32)>, original: impl FnOnce() -> u32, copy: impl FnOnce() -> u32) -> u32 {
    let band = [(this.addr() + league::UPPER_DIVISION_ID, 0xd0)];
    let before = crate::comparison::MemorySnapshot::read(&band);
    let r = original();
    let mo = crate::comparison::MemorySnapshot::read(&band);
    before.write_back();
    SPA_FIRST_RULES_DRY_RUN.store(true, Relaxed);
    let rr = crate::rng::pause_trace(copy);
    SPA_FIRST_RULES_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&band);
    mo.write_back();
    let field = |m: &crate::comparison::MemorySnapshot, d: usize, t: u8| -> u32 {
        let b = &m.0[0].1[d - 0x1c..];
        match t {
            1 => b[0] as u32,
            2 => u16::from_le_bytes([b[0], b[1]]) as u32,
            _ => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        }
    };
    let difs: Vec<(usize, u32, u32)> = written.iter().filter(|e| field(&mo, e.0, e.1) != field(&mr, e.0, e.1)).map(|e| (e.0, field(&mo, e.0, e.1), field(&mr, e.0, e.1))).collect();
    SCOREBOARD.record(difs.is_empty() && r == rr, || format!("{}({:#x}) original={} rust={} (offset, original, rust)={:x?}", name, this.addr(), r, rr, difs));
    r
}

/// Creates the La Primera table of 20 clubs; first the clubs of the Spanish lower division move to the generic lower
/// division; prize fund of 250,000 per place; TV pays 5,000,000 to each club.
///
/// `SpaFirst::create_table()`. `set_club_count(20)` and the table (`set_table`, malloc `exe::crt_malloc` of 0x49c; out
/// of memory: the box with source 0xa82844, line 0x250, and 0). Before filling, the clubs of the Spanish lower division
/// ([`KEY_CLUB_COMP_SPANISH_LOWER_DIVISION`]) move to the generic lower division (`club::DIVISION` = the record of
/// [`KEY_CLUB_COMP_A_LOWER_DIVISION`], `comp_record_of`). Then the Primera clubs
/// ([`KEY_CLUB_COMP_SPANISH_FIRST_DIVISION`]) in database order, each in the next row (League::init_table_row
/// `exe::league_init_table_row`: thiscall(league, row, club, 0, 0), ret 0x10), until full (not filled: 0). Full: the
/// prize fund (`set_prize_fund` with League::calc_prize_fund `exe::league_calc_prize_fund` with the share of 250,000),
/// `set_prize_mode(1)`, the TV money of 5,000,000 to each club (`exe::league_pay_tv_rights`: thiscall(league, value,
/// 0), ret 8) and 1.
/// Original: `SpaFirst::create_table` (0x84fc70, spa_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn spa_first_create_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(0x14);
    let t = exe::crt_malloc(0x49c);
    this.set_table(t);
    if t == 0 {
        show_error_at(0xa82844, 0x250);
        return 0;
    }
    // the Spanish lower division becomes the generic one
    let mut i: i16 = 0;
    let mut field = read_usize(G_CLUB_TABLE) + club::DIVISION;
    while (i as i32) < read_usize(G_CLUB_COUNT) as i32 {
        let comp = read_usize(field);
        if comp != 0 && read_usize(comp) == read_usize(KEY_CLUB_COMP_SPANISH_LOWER_DIVISION) {
            write_usize(field, comp_record_of(KEY_CLUB_COMP_A_LOWER_DIVISION));
        }
        i = i.wrapping_add(1);
        field = field.wrapping_add(club::SIZE);
    }
    let mut k: u8 = 0;
    let mut i: i16 = 0;
    let mut club = read_usize(G_CLUB_TABLE);
    while (i as i32) < read_usize(G_CLUB_COUNT) as i32 {
        let comp = read_usize(club + club::DIVISION);
        if comp != 0 && read_usize(comp) == read_usize(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION) {
            let row = k; // cqk5: row k receives the k-th club of the Primera
            // simplification: the original pushes the row in eax with the high bits of the competition id; 0x687430 only reads
            // o byte.
            exe::league_init_table_row(this, row as u32, club, 0, 0);
            k = k.wrapping_add(1);
            if k as i8 as i16 == this.club_count() {
                break;
            }
        }
        i = i.wrapping_add(1);
        club = club.wrapping_add(club::SIZE);
    }
    if k as i8 as i16 != this.club_count() {
        return 0;
    }
    covered!("cqk_5 primera fixtures");
    let f = exe::league_calc_prize_fund(this, 0x3d090); // cqk5: the Primera quota
    this.set_prize_fund(f);
    this.set_prize_mode(1); // cqk5: the table prize at the end of the league
    exe::league_pay_tv_rights(this, 0x4c4b40, 0); // cqk5: the Primera TV money
    1
}

/// Writes the club's current, best and worst possible position into La Primera statistics; places 17 and 18 become 16
/// for the best and 19 for the worst.
///
/// `SpaFirst::set_club_progress(club, stage, current, best, worst)`, virtual +0x68 (from `update_positions_and_status`
/// for each table row): in the club's entry in the statistics (Comp_Stats::find_club_entry
/// `exe::comp_stats_find_club_entry`: thiscall(+8, club), ret 4) it writes the current position
/// (`set_current_position`), the best possible (`set_best_position`; 17 and 18 become 16) and the worst
/// (`set_worst_position`; 17 and 18 become 19): the 17 to 18 band of the Primera does not count as a band of its own
/// [inference: positions 17 to 18 join the neighbouring band above for the best and the one below for the worst].
/// Original: `SpaFirst::set_club_progress` (0x850880, spa_first.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn spa_first_set_club_progress(this: usize, club: usize, _stage: u32, current: u32, best: u32, worst: u32) {
    let e = CompStatsClub(exe::comp_stats_find_club_entry(read_usize(this + 8), club));
    let m = match best as u8 {
        0x11 | 0x12 => 0x10,
        v => v,
    };
    let p = match worst as u8 {
        0x11 | 0x12 => 0x13,
        v => v,
    };
    e.set_current_position(current as u8);
    e.set_best_position(m);
    e.set_worst_position(p);
}

/// the Primera: discipline 0x1a, only the league; finally, if the nation lacks bit 4 of +0x11c [inference: the lower
/// division playable], it creates the Spanish lower division (the B teams and the best of Segunda B) at +0xee
/// Original: `SpaFirst::SpaFirst` (0x84e130, spa_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_spa_first(this: usize, year: u32, record: usize) -> usize {
    construct_division_league(League(this), year, record, &SPAIN_PRIMERA_DIVISION)
}

/// The Spanish promotion and relegation chain: records the final positions of the First and Second Divisions and
/// swaps the marked clubs between them; then, when Segunda B is loaded, records its own and its three first groups'
/// positions and swaps the Second Division with Segunda B and with each of those groups.
///
/// The final positions (virtual `league_vtable::RECORD_FINAL_POSITIONS`, thiscall, ret 0) of the First
/// ([`KEY_CLUB_COMP_SPANISH_FIRST_DIVISION`]) and the Second ([`KEY_CLUB_COMP_SPANISH_SECOND_DIVISION`]) Division
/// objects (`G_COMP_OBJECT_TABLE`, neither checked for null), and League::promote_and_relegate
/// (`exe::league_promote_and_relegate`, thiscall(this, upper, lower, 1, 1, −1, −1), ret 0x18) between them. When the
/// Segunda B object ([`KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B`]) exists: its final positions and those of its stages
/// 0, 1 and 2 (`league::STAGES`), then promote_and_relegate between the Second and Segunda B and between the Second
/// and each of those three stages; the last one's eax is returned. Without Segunda B it returns the competition
/// object table's address (the eax the original leaves; the caller does not read it).
/// Original: `SpaFirst::process_promotion_relegation_chain` (0x850700, spa_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn spa_first_process_promotion_relegation_chain(this: usize, _pairs: u32) -> u32 {
    let (first, second) = (KEY_CLUB_COMP_SPANISH_FIRST_DIVISION, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION);
    covered!("mwf_14 spanish chain");
    bra_nat_first_call_virtual_no_args(comp_by_global(first), league_vtable::RECORD_FINAL_POSITIONS);
    bra_nat_first_call_virtual_no_args(comp_by_global(second), league_vtable::RECORD_FINAL_POSITIONS);
    exe::league_promote_and_relegate(this, comp_by_global(first), comp_by_global(second), 1, 1, -1, -1); // mwf14: the First and the Second
    let b = League(comp_by_global(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B));
    if b.is_null() {
        return read_usize(G_COMP_OBJECT_TABLE) as u32;
    }
    covered!("mwf_14 segunda b chain");
    bra_nat_first_call_virtual_no_args(b.addr(), league_vtable::RECORD_FINAL_POSITIONS);
    for k in 0..3 {
        bra_nat_first_call_virtual_no_args(read_usize(b.stages() + 4 * k), league_vtable::RECORD_FINAL_POSITIONS);
    }
    let mut r = exe::league_promote_and_relegate(this, comp_by_global(second), b, 1, 1, -1, -1);
    for k in 0..3 {
        let group = read_usize(read_usize(comp_by_global(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B) + league::STAGES) + 4 * k);
        r = exe::league_promote_and_relegate(this, comp_by_global(second), group, 1, 1, -1, -1);
    }
    r
}

/// Comparer for `spa_first_process_promotion_relegation_chain`: only the original (it moves the clubs between the
/// divisions, as the Brazilian chain's comparer).
pub(crate) unsafe extern "thiscall" fn compare_spa_first_process_promotion_relegation_chain(this: usize, pairs: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_SPA_FIRST_PROCESS_PROMOTION_RELEGATION_CHAIN)(this, pairs)
}

/// Without Segunda B: the Second Division's relegated clubs go down to group B1 and as many clubs come up, first from
/// the Spanish lower division table, then from the clubs of groups B1 to B4; a B team never goes up into the division
/// of its senior club, and a B team whose senior club is now in the Second Division is forced down.
///
/// Over the Second Division object's table (`.club_count()` rows, a signed word; League::get_table_row
/// `exe::league_get_table_row`): a B team whose senior club plays in the Second Division
/// (`senior_in_second_division`) and which is not itself in the First Division (the club's division, not checked for
/// null) gets `league_table_row::STATUS` = 3 and the news (Comp::send_promotion_relegation_override_news 0x48ece0,
/// thiscall(second, `.competition()`, club, senior, 1), ret 0x10); every row with status 3 counts one (a byte) and its
/// club goes down to group B1 (League::relegate_club_to_division 0x6831a0, thiscall(this, club, B1 record, 1), ret
/// 0xc).
///
/// Then, while fewer than that count came up, the clubs of the lower division table (`spa_first_fields::LOWER_DIVISION`,
/// in row order) and then the clubs of the club table (`G_CLUB_TABLE`, `G_CLUB_COUNT`) whose division is B1, B2, B3 or
/// B4, each unless it is a B team whose senior club is in the Second Division, go up (League::move_club_to_division
/// `exe::league_move_club_to_division`, thiscall(this, club, the Second Division record, 1), ret 0xc). The counts are
/// compared as words.
/// Original: `SpaFirst::exchange_second_division_clubs_unplayed` (0x8500c0, spa_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn spa_first_exchange_second_division_clubs_unplayed(this: usize) {
    let this = League(this);
    let second = League(comp_by_global(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION));
    let mut is_senior = 0u32;
    let mut down = 0u8;
    let mut i = 0i32;
    while i < second.club_count() as i32 {
        let club = read_usize(exe::league_get_table_row(second, i));
        if let Some(senior) = senior_in_second_division(club, &mut is_senior) {
            if read_u32(read_usize(club + club::DIVISION)) != read_u32(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION) {
                covered!("mwf_14 b team forced down");
                write_u8(exe::league_get_table_row(second, i) + league_table_row::STATUS, 3);
                let news: unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) = core::mem::transmute(FN_COMP_SEND_PROMOTION_RELEGATION_OVERRIDE_NEWS);
                news(second.addr(), this.competition().addr(), club, senior, 1);
            }
        }
        if read_u8(exe::league_get_table_row(second, i) + league_table_row::STATUS) == 3 {
            down = down.wrapping_add(1);
            covered!("mwf_14 relegated to b1");
            exe::league_relegate_club_to_division(this, read_usize(exe::league_get_table_row(second, i)), spanish_b1_record(), 1); // mwf14: down to group B1
        }
        i += 1;
    }
    let wanted = down as i8 as i16;
    let mut up = 0i16;
    let lower = League(read_usize(this.addr() + spa_first_fields::LOWER_DIVISION));
    let mut j = 0i32;
    if lower.club_count() > 0 {
        while up < wanted {
            let club = read_usize(exe::league_get_table_row(lower, j));
            if senior_in_second_division(club, &mut is_senior).is_none() {
                exe::league_move_club_to_division(this, club, comp_record_of_key(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION), 1);
                up += 1;
            }
            j += 1;
            if j >= lower.club_count() as i32 {
                break;
            }
        }
    }
    if up >= wanted {
        return;
    }
    covered!("mwf_14 up from the b groups");
    let groups = [KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B1, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B2, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B3, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B4];
    let mut k = 0i32;
    while k < read_i32(G_CLUB_COUNT) {
        if up >= wanted {
            break;
        }
        let club = read_usize(G_CLUB_TABLE) + k as usize * club::SIZE;
        let d = read_usize(club + club::DIVISION);
        if d != 0 && groups.iter().any(|&g| read_u32(d) == read_u32(g)) && senior_in_second_division(club, &mut is_senior).is_none() {
            exe::league_move_club_to_division(this, club, comp_record_of_key(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION), 1);
            up += 1;
        }
        k += 1;
    }
}

/// Comparer for `spa_first_exchange_second_division_clubs_unplayed`: only the original runs (it moves clubs and sends
/// news); afterwards every club in a Second Division row marked relegated (status 3) must be in group B1.
pub(crate) unsafe extern "thiscall" fn compare_spa_first_exchange_second_division_clubs_unplayed(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SPA_FIRST_EXCHANGE_SECOND_DIVISION_CLUBS_UNPLAYED)(this);
    let second = League(comp_by_global(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION));
    let b1 = spanish_b1_record();
    let wrong: Vec<usize> = (0..second.club_count().max(0) as i32)
        .map(|i| exe::league_get_table_row(second, i))
        .filter(|&row| read_u8(row + league_table_row::STATUS) == 3 && read_usize(read_usize(row) + club::DIVISION) != b1)
        .map(|row| read_usize(row))
        .collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("spa_first_exchange_second_division_clubs_unplayed({:#x}) relegated clubs not in B1: {:x?}", this, wrong));
}

/// The Spanish season turnover, led by the First Division: the B team clashes and the promotion and relegation chain,
/// the exchange with Segunda B (or, without it, with the lower division), then the First Division rebuilt (next year,
/// rules, 20 clubs, fixtures, order) and the Second Division and Segunda B (or the lower division) turned over; then
/// the predicted positions, the board expectations and the referee renewal.
///
/// `league::SEASON_CLOSED` = 0; with Segunda B ([`KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B`] in `G_COMP_OBJECT_TABLE`),
/// SpaFirst::resolve_b_team_clashes (0x850970, thiscall, ret 0); the chain (virtual
/// `league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN`, thiscall(this, 1), ret 4); with Segunda B, the Segunda B
/// exchange and the group assignment (0x850300 and 0x850530, called with ecx = this, no arguments), without it
/// SpaFirst::exchange_second_division_clubs_unplayed (0x8500c0); the table freed (League::free_table
/// `exe::league_free_table`, thiscall(this, 0), ret 4); `.round_dates()` freed and zeroed; with statistics,
/// Comp_Stats::archive_season_and_reset (`exe::comp_stats_archive_season_and_reset`, thiscall(stats, 1), ret 4); the year
/// up by one (the stages and `league::CURRENT_STAGE` are not touched).
///
/// Then, each with its own box (spa_first.cpp, lines 0x2da, 0x2e1, 0x2e7 and 0x2ee) when it returns 0: the rules
/// (virtual `comp_vtable::SET_UP_RULES`), the exe::spafirst_create_table(SpaFirst::create_table 0x84fc70), the fixtures
/// (League::create_fixtures `exe::league_create_fixtures`) and the order (League::sort_table `exe::league_sort_table`,
/// thiscall(this, 0), ret 4). Then the turnover (virtual `comp_vtable::START_NEW_SEASON`) of the Second Division (not
/// checked for null) and of Segunda B, or, without it, of the lower division
/// ([`KEY_CLUB_COMP_SPANISH_LOWER_DIVISION`]); the predicted positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`)
/// and `set_expectations_and_renew_officials`, whose eax (the referee renewal's) it returns. After a box the copy
/// returns 0 (the original returns the box's eax; the turnover's caller does not read it).
/// Original: `SpaFirst::start_new_season` (0x84feb0, spa_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn spa_first_start_new_season(this: usize) -> u32 {
    let this = League(this);
    let call = |f: usize| {
        let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(f);
        f(this.addr());
    };
    this.set_season_closed(0);
    if comp_by_global(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B) != 0 {
        call(0x850970);
    }
    let chain: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this.addr()) + league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN));
    chain(this.addr(), 1);
    if comp_by_global(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B) != 0 {
        call(0x850300);
        call(0x850530);
    } else {
        call(0x8500c0); // mwf14: the exchange without Segunda B
    }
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
    this.set_year(a.wrapping_add(1)); // mwf14: the year of the First Division
    covered!("mwf_14 primera rollover");
    if bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_UP_RULES) == 0 {
        show_error_at(0xa82844, 0x2da);
        return 0;
    }
    if exe::spafirst_create_table(this) == 0 {
        show_error_at(0xa82844, 0x2e1);
        return 0;
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(0xa82844, 0x2e7);
        return 0;
    }
    if exe::league_sort_table(this, 0) == 0 {
        show_error_at(0xa82844, 0x2ee);
        return 0;
    }
    bra_nat_first_call_virtual_no_args(comp_by_global(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION), comp_vtable::START_NEW_SEASON);
    let b = comp_by_global(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B);
    let lower = if b != 0 { b } else { comp_by_global(KEY_CLUB_COMP_SPANISH_LOWER_DIVISION) };
    bra_nat_first_call_virtual_no_args(lower, comp_vtable::START_NEW_SEASON);
    bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_PREDICTED_POSITIONS);
    set_expectations_and_renew_officials(this)
}

/// Comparer for `spa_first_start_new_season`: only the original runs (it moves clubs and rebuilds the Spanish
/// leagues); the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_spa_first_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_SPA_FIRST_START_NEW_SEASON);
    compare_state_league_new_season("spa_first_start_new_season", League(this), || o(this))
}

/// The Segunda B group B1 record (the 0x6b-byte competition record of [`KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B1`]).
pub(crate) unsafe fn spanish_b1_record() -> usize {
    comp_record_of_key(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B1)
}

/// Is `club` a B team whose senior club plays in the Second Division? The pair from `exe::club_get_linked_b_team`
/// (cdecl(club, &is_senior, 1)): a linked club, `club` not the senior (`is_senior` = 0) and the linked club's division
/// with the Second Division's id. `is_senior` is the same local in every call, as in the original.
pub(crate) unsafe fn senior_in_second_division(club: usize, is_senior: &mut u32) -> Option<usize> {
    let senior = Club(exe::club_get_linked_b_team(club, is_senior, 1));
    if senior.is_null() || *is_senior != 0 {
        return None;
    }
    let d = senior.division().addr();
    if d == 0 || read_u32(d) != read_u32(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION) {
        return None;
    }
    Some(senior.addr())
}

/// rule: at the Spanish turnover with a played Segunda B, the clubs relegated from its four groups go down to the
/// generic lower division, and as many Spanish clubs of the lower division (one more when a group had 19 clubs), the
/// strongest first, go up into the Segunda B; a reserve side whose first team is already in the Segunda B is skipped
///
/// Up to 200 candidates in club table order (`club_sides_count`): division [`KEY_CLUB_COMP_A_LOWER_DIVISION`] and
/// nation [`KEY_NATION_SPAIN`]. For the Segunda B ([`KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B`]) and its stages 0 to 2
/// (`league_group`): a group of 19 clubs sets the extra place; every row with `league_table_row::STATUS` 3 sends its club
/// down (`exe::league_relegate_club_to_division`(this, club, the lower division's record, 1)) and clears its
/// `club::RESERVE_DIVISION` [the dword at +0x60: here the Segunda B group]. The places are the relegated plus the extra
/// one. Fewer candidates: the box of spa_first.cpp line 0x3b7 (the relegations stay). Otherwise the candidates are
/// sorted (`exe::comp_util_sort_and_shuffle_top_clubs`(list, n, places)) and, in that order while places are left,
/// each goes up (`exe::league_move_club_to_division`(this, club, the Segunda B record, 1)), unless it is a B team
/// (`exe::club_get_linked_b_team`(club, &is_a, 1) gives a partner and is_a is 0) whose partner's division is the Segunda
/// B.
/// Original: `spa_first_exchange_second_division_b_clubs` (0x850300, spa_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn spa_first_exchange_second_division_b_clubs(this: usize) {
    let this = League(this);
    let mut list = [0usize; 200];
    let mut n = 0usize;
    for i in 0..club_sides_count().max(0) as usize {
        let c = read_usize(G_CLUB_TABLE) + i * club::SIZE;
        let d = read_usize(c + club::DIVISION);
        let nation = read_usize(c + club::NATION);
        if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_A_LOWER_DIVISION) && nation != 0 && read_u32(nation) == read_u32(KEY_NATION_SPAIN) {
            list[n] = c;
            n += 1;
            if n == 200 {
                break;
            }
        }
    }
    let second_b = League(comp_by_global(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B));
    let mut places = 0i16;
    let mut extra = false;
    for k in -1i8..3 {
        let g = league_group(second_b, k);
        if g.club_count() == 0x13 {
            extra = true; // rx13_16: a group of 19
        }
        for r in 0..g.club_count().max(0) as usize {
            let row = g.table() + r * 0x3b;
            if read_u8(row + league_table_row::STATUS) == 3 {
                exe::league_relegate_club_to_division(this, read_usize(row), comp_record_of_key(KEY_CLUB_COMP_A_LOWER_DIVISION), 1);
                places += 1;
                write_u32(read_usize(row) + club::RESERVE_DIVISION, 0);
            }
        }
    }
    if extra {
        places += 1;
    }
    if (n as i16) < places {
        show_error_at(SPA_FIRST_CPP, 0x3b7);
        return;
    }
    covered!("rx13_16 segunda b exchange");
    exe::comp_util_sort_and_shuffle_top_clubs(list.as_mut_ptr() as usize, n as u32, places as u16 as u32);
    for &c in &list[..n] {
        if places == 0 {
            break;
        }
        let mut is_a = 0u32;
        let partner = exe::club_get_linked_b_team(c, &mut is_a, 1);
        if partner != 0 && is_a == 0 {
            let d = read_usize(partner + club::DIVISION);
            if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B) {
                covered!("rx13_16 b team kept down");
                continue;
            }
        }
        exe::league_move_club_to_division(this, c, comp_record_of_key(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B), 1);
        places -= 1;
    }
}

/// rule: the 80 Segunda B clubs are dealt into its four groups of 20 by geography: sorted from south to north by their
/// stadium city, the 20 southernmost go to group 4; the other 60, sorted from west to east, 20 each to groups 1, 2 and
/// 3; with a number other than 80 nothing is dealt (an error box)
///
/// In club table order (`club_sides_count`, stopping at 80), the clubs whose division is the Segunda B. Not 80: the
/// box of spa_first.cpp line 0x3f7. Otherwise `exe::crt_qsort`(list, 80, 4, `CLUB_LATITUDE_COMPARE`), then the last 60
/// with `CLUB_LONGITUDE_COMPARE`; entry k's `club::RESERVE_DIVISION` [the dword at +0x60: the Segunda B group] becomes
/// the record of group 4 (k < 20), 1, 2 or 3.
/// Original: `spa_first_assign_second_division_b_groups` (0x850530, spa_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn spa_first_assign_second_division_b_groups(_this: usize) {
    let groups = [KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B4, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B1,
        KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B2, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B3].map(|k| comp_record_of_key(k));
    let mut list = [0usize; 80];
    let mut n = 0usize;
    for i in 0..club_sides_count().max(0) as usize {
        let c = read_usize(G_CLUB_TABLE) + i * club::SIZE;
        let d = read_usize(c + club::DIVISION);
        if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B) {
            list[n] = c;
            n += 1;
            if n == 80 {
                break;
            }
        }
    }
    if n != 80 {
        show_error_at(SPA_FIRST_CPP, 0x3f7);
        return;
    }
    covered!("rx13_16 segunda b groups");
    exe::crt_qsort(list.as_mut_ptr() as usize, 80, 4, CLUB_LATITUDE_COMPARE);
    exe::crt_qsort(list[20..].as_mut_ptr() as usize, 60, 4, CLUB_LONGITUDE_COMPARE); // rx13_16: the northern 60 by longitude
    for (k, &c) in list.iter().enumerate() {
        write_usize(c + club::RESERVE_DIVISION, groups[k / 20]);
    }
}

/// Comparer for `spa_first_exchange_second_division_b_clubs`: only the original runs (it draws in the sort and moves
/// clubs); afterwards no relegated row of the four groups may still hold a club in the Segunda B.
pub(crate) unsafe extern "thiscall" fn compare_spa_first_exchange_second_division_b_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SPA_FIRST_EXCHANGE_SECOND_DIVISION_B_CLUBS)(this);
    let second_b = League(comp_by_global(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B));
    let record = comp_record_of_key(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B);
    let wrong: Vec<usize> = (-1i8..3).flat_map(|k| {
        let g = league_group(second_b, k);
        (0..g.club_count().max(0) as usize).map(move |r| g.table() + r * 0x3b)
    }).filter(|&row| read_u8(row + league_table_row::STATUS) == 3 && read_usize(read_usize(row) + club::DIVISION) == record)
        .map(|row| read_usize(row)).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("spa_first_exchange_second_division_b_clubs({:#x}) relegated clubs still in the Second B: {:x?}", this, wrong));
}

/// Comparer for `spa_first_assign_second_division_b_groups`: side by side over the +0x60 dword of the 80 clubs (the
/// copy's sorts on a copy of the list give the same order).
pub(crate) unsafe extern "thiscall" fn compare_spa_first_assign_second_division_b_groups(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SPA_FIRST_ASSIGN_SECOND_DIVISION_B_GROUPS);
    let regions: Vec<(usize, usize)> = (0..club_sides_count().max(0) as usize)
        .map(|i| read_usize(G_CLUB_TABLE) + i * club::SIZE)
        .filter(|&c| { let d = read_usize(c + club::DIVISION); d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B) })
        .take(80)
        .map(|c| (c + club::RESERVE_DIVISION, 4))
        .collect();
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || spa_first_assign_second_division_b_groups(this));
    SCOREBOARD.record(equal, || format!("spa_first_assign_second_division_b_groups {:?}", first_differences(&mo, &mr)));
}

/// The club table's clubs (the national teams at its end, two per nation, left out), as the Spanish turnover reads it.
pub(crate) unsafe fn club_sides_count() -> i32 {
    read_i32(G_CLUB_COUNT) - 2 * read_i32(G_NATION_COUNT)
}

/// Group `k` of a league split in groups: the league itself for −1, its stage `k` otherwise (`league::STAGES`).
pub(crate) unsafe fn league_group(main: League, k: i8) -> League {
    if k < 0 { main } else { League(read_usize(main.stages() + k as usize * 4)) }
}

/// The `qsort` comparers of two club pointers by their stadium city's latitude and longitude.
pub(crate) const CLUB_LATITUDE_COMPARE: usize = 0x53fd40;

pub(crate) const CLUB_LONGITUDE_COMPARE: usize = 0x53fe50;

/// "E:\dev\CM3\cm3 00-01\cm3\code\comp\leagues\spa_first.cpp" (the error boxes).
pub(crate) const SPA_FIRST_CPP: usize = 0xa82844;

/// After a saved game is loaded, the Spanish First Division rebuilds its Spanish lower division (`lower_division`):
/// when the nation of its competition does not have the lower divisions loaded (`league_selected` without
/// `league_selected::LOWER_DIVISIONS_LOADED`), a new one (operator new `exe::crt_operator_new` of 0xee and
/// SpaLower::SpaLower `exe::new_spalower` with the year; null when out of memory), otherwise none (0). Nothing is
/// read from the file; returns 1. The original pushes the year as a dword whose high half is not set; SpaLower::SpaLower
/// only reads the word.
/// Original: `SpaFirst::load_extra_data` (0x8508c0, spa_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn spa_first_load_extra_data(this: usize, _file: usize) -> u32 {
    let l = League(this);
    let f = SpaFirstFields(this);
    if l.competition().nation().league_selected() & league_selected::LOWER_DIVISIONS_LOADED != 0 {
        f.set_lower_division(0);
        return 1;
    }
    covered!("cx13_10 spanish lower division rebuilt");
    let p = exe::crt_operator_new(0xee);
    let lower = if p != 0 { exe::new_spalower(p, l.year() as u16 as u32) } else { 0 }; // cx13_10: the lower division
    f.set_lower_division(lower);
    1
}

/// Comparer for `spa_first_load_extra_data`: only the original (it builds the lower division); afterwards the lower
/// division exists exactly when the nation lacks the lower divisions, and the result is 1.
pub(crate) unsafe extern "thiscall" fn compare_spa_first_load_extra_data(this: usize, file: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_SPA_FIRST_LOAD_EXTRA_DATA)(this, file);
    let want = League(this).competition().nation().league_selected() & league_selected::LOWER_DIVISIONS_LOADED == 0;
    let lower = SpaFirstFields(this).lower_division();
    SCOREBOARD.record(r == 1 && (lower != 0) == want, || format!("spa_first_load_extra_data({:#x}) returned {} lower {:#x} expected {}", this, r, lower, want));
    r
}

/// Saves the Spanish First Division's own data: when it has a Spanish lower division (`lower_division`), that one's
/// virtual `comp_vtable::SAVE_TO_TEMP_FILE` with 1 (the file argument is not passed on). Returns what that returns;
/// without a lower division the original returns whatever eax held on entry, and the copy 0.
/// Original: `SpaFirst::save_extra_data` (0x850950, spa_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn spa_first_save_extra_data(this: usize, _file: usize) -> u32 {
    let lower = SpaFirstFields(this).lower_division();
    if lower == 0 {
        return 0;
    }
    covered!("cx13_10 spanish lower division saved");
    let save: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(lower) + comp_vtable::SAVE_TO_TEMP_FILE));
    save(lower, 1) // cx13_10: the lower division's temporary file
}

/// Comparer for `spa_first_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_spa_first_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_SPA_FIRST_SAVE_EXTRA_DATA)(this, file)
}

/// Destroys the Spanish First Division: the vtable 0x96fa68 back, the table freed (`exe::league_free_table` with 0),
/// the round dates freed and cleared, the statistics destroyed (left as they are), then the Spanish lower division it
/// created (`lower_division`) destroyed through its virtual slot 0 with 1 (the pointer left as it is), then
/// League::~League (`exe::drop_league`).
/// Original: `SpaFirst::~SpaFirst` (0x84e3b0, spa_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_spa_first(this: usize) {
    covered!("cx13_3 spanish first destroyed");
    let l = League(this);
    write_usize(this, 0x96fa68);
    exe::league_free_table(l, 0);
    if l.round_dates() != 0 {
        exe::crt_free(l.round_dates());
        l.set_round_dates(0);
    }
    delete_comp_stats(l.comp_stats());
    delete_owned_comp(SpaFirstFields(this).lower_division());
    exe::drop_league(l);
}

/// The scalar deleting destructor of the Spanish First Division (`delete_through`).
/// Original: `SpaFirst::scalar_deleting_destructor` (0x84e390, spa_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_spa_first(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x84e3b0)
}

/// Comparers of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_spa_first(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_SPA_FIRST)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_spa_first(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_SPA_FIRST)(this, flags)
}

/// Rule: at the Spanish turnover with Segunda B, no B team may end in the same division as its senior club. A B team
/// in the Second Division whose senior club goes down from the First is relegated with it (with the news); one that
/// would go up is held back, and its place goes to the next undecided club. A Segunda B team whose senior club goes down
/// from the First (or is in the Second) is held back from promotion (or, when the senior club comes down to Segunda B,
/// relegated with the news); its group's promotion place goes to the next undecided club. Each B team relegated from
/// the Second Division saves one relegated club.
///
/// `resolve_b_team_clashes` with `SPANISH_B_TEAM_LIMITS` (Segunda B in groups 1 to 4; the spa_first.cpp (0xa82844) boxes
/// at lines 0x4c1, 0x4fc and 0x52e).
/// Original: `SpaFirst::resolve_b_team_clashes` (0x850970, spa_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn spa_first_resolve_b_team_clashes(this: usize) {
    resolve_b_team_clashes(League(this), &SPANISH_B_TEAM_LIMITS);
}

/// Comparer for `spa_first_resolve_b_team_clashes` (`compare_b_team_clashes`).
pub(crate) unsafe extern "thiscall" fn compare_spa_first_resolve_b_team_clashes(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SPA_FIRST_RESOLVE_B_TEAM_CLASHES);
    compare_b_team_clashes("spa_first_resolve_b_team_clashes", &SPANISH_B_TEAM_LIMITS, || o(this));
}

/// The body of the Spanish and Portuguese B team rules (`BTeamLimits`).
///
/// The top division's rows (16-bit index): a partner (`exe::club_get_linked_b_team`(club, &flag, 1), cdecl) with the
/// flag not 0 and a division. In the second division: its row there (League::find_club_row(partner, 0); none: the box
/// `rows[0]`); not already 3: a promoted one (status 0) counts a place to hand over; with the senior club relegated (3)
/// the row gets 0xfb, the second division sends the override news
/// (`exe::comp_send_promotion_relegation_override_news`(the second division; this competition, partner, club, 1)) and
/// one more club is saved, otherwise the row gets 0xfe. In the groups' division (with a reserve division) and the senior
/// club relegated: its row in its group (`b_team_group_of`; with no group the row of the last lookup is kept, at first
/// the last group's object itself: a defect of the original; none: the box `rows[1]`); not 3: a promoted one counts a
/// place for its group, and the row gets 0xfe.
///
/// The second division's rows (index in a dword): a partner in the groups' division with a reserve division: its group
/// row (as above; the box `rows[2]`); not 3: a promoted one counts for its group; with the senior club relegated (3) the
/// row gets 3 and the groups' division sends the override news (this competition, partner, club, 1), otherwise 0xfe.
///
/// Then, in the second division's rows while places or saves remain: an undecided row (0xff) takes a held-back place
/// (0); otherwise a relegated row (3) is saved (0xfe). In each group, its undecided rows take its places. Last, the
/// second division's rows marked 0xfb become 3.
pub(crate) unsafe fn resolve_b_team_clashes(this: League, p: &BTeamLimits) {
    let second = League(comp_by_global(p.second_key));
    let groups = b_team_group_leagues(p);
    let mut freed = vec![0i8; groups.len()];
    let (mut held, mut saved) = (0i8, 0i8);
    let mut found = groups[groups.len() - 1].addr(); // the original's register, kept from one lookup to the next
    let mut flag: u32 = 0;
    let status = |row: usize| read_u8(row + league_table_row::STATUS);
    let count_place = |freed: &mut Vec<i8>, partner: usize| {
        if let Some(g) = b_team_group_of(p, partner) {
            freed[g] += 1;
        }
    };
    let mut k: i16 = 0;
    while k < this.club_count() {
        let row = this.table() + k as usize * league_table_row::SIZE;
        let club = read_usize(row);
        k += 1;
        let partner = exe::club_get_linked_b_team(club, &mut flag, 1);
        if partner == 0 || flag == 0 || read_usize(partner + club::DIVISION) == 0 {
            continue;
        }
        let division = read_u32(read_usize(partner + club::DIVISION));
        if division == read_u32(p.second_key) {
            found = exe::league_find_club_row(second, partner, 0);
            if found == 0 {
                show_error_at(p.file, p.rows[0]);
                continue;
            }
            if status(found) == 3 {
                continue;
            }
            if status(found) == 0 {
                held += 1;
            }
            if status(row) == 3 {
                covered!("sbE_12 b team down with its senior club");
                write_u8(found + league_table_row::STATUS, 0xfb); // sbE_12: down with the senior club
                exe::comp_send_promotion_relegation_override_news(second, this.competition(), partner, club, 1);
                saved += 1;
            } else {
                write_u8(found + league_table_row::STATUS, 0xfe);
            }
            continue;
        }
        if read_usize(partner + club::RESERVE_DIVISION) == 0 || division != read_u32(p.groups_key) || status(row) != 3 {
            continue;
        }
        if let Some(g) = b_team_group_of(p, partner) {
            found = exe::league_find_club_row(groups[g], partner, 0);
        }
        if found == 0 {
            show_error_at(p.file, p.rows[1]);
            continue;
        }
        if status(found) == 3 {
            continue;
        }
        if status(found) == 0 {
            count_place(&mut freed, partner);
        }
        write_u8(found + league_table_row::STATUS, 0xfe);
    }
    let mut k: i32 = 0;
    while (k as i16) < second.club_count() {
        let row = second.table() + k as i16 as usize * league_table_row::SIZE;
        let club = read_usize(row);
        k += 1;
        let partner = exe::club_get_linked_b_team(club, &mut flag, 1);
        if partner == 0 || flag == 0 || read_usize(partner + club::DIVISION) == 0 || read_usize(partner + club::RESERVE_DIVISION) == 0
            || read_u32(read_usize(partner + club::DIVISION)) != read_u32(p.groups_key) {
            continue;
        }
        if let Some(g) = b_team_group_of(p, partner) {
            found = exe::league_find_club_row(groups[g], partner, 0);
        }
        if found == 0 {
            show_error_at(p.file, p.rows[2]);
            continue;
        }
        if status(found) == 3 {
            continue;
        }
        if status(found) == 0 {
            count_place(&mut freed, partner);
        }
        if status(row) == 3 {
            covered!("sbE_12 group b team down");
            write_u8(found + league_table_row::STATUS, 3);
            exe::comp_send_promotion_relegation_override_news(groups[0], this.competition(), partner, club, 1);
        } else {
            write_u8(found + league_table_row::STATUS, 0xfe);
        }
    }
    let mut k: i16 = 0;
    while k < second.club_count() && (held != 0 || saved != 0) {
        let row = second.table() + k as usize * league_table_row::SIZE;
        if held != 0 && status(row) == 0xff {
            write_u8(row + league_table_row::STATUS, 0); // sbE_12: the place handed over
            held -= 1;
        } else if saved != 0 && status(row) == 3 {
            write_u8(row + league_table_row::STATUS, 0xfe);
            saved -= 1;
        }
        k += 1;
    }
    for (g, &league) in groups.iter().enumerate() {
        let mut places = freed[g];
        let mut k: i16 = 0;
        while k < league.club_count() && places != 0 {
            let row = league.table() + k as usize * league_table_row::SIZE;
            if status(row) == 0xff {
                write_u8(row + league_table_row::STATUS, 0);
                places -= 1;
            }
            k += 1;
        }
    }
    let mut k: i16 = 0;
    while k < second.club_count() {
        let row = second.table() + k as usize * league_table_row::SIZE;
        if status(row) == 0xfb {
            write_u8(row + league_table_row::STATUS, 3);
        }
        k += 1;
    }
}

/// Comparer body of the B team rules: only the original runs (it marks rows and sends news); afterwards no second
/// division row may be left with the temporary mark 0xfb.
pub(crate) unsafe fn compare_b_team_clashes(name: &str, p: &BTeamLimits, original: impl FnOnce()) {
    original();
    let second = League(comp_by_global(p.second_key));
    let marked = (0..second.club_count().max(0) as usize).filter(|&k| read_u8(second.table() + k * league_table_row::SIZE + league_table_row::STATUS) == 0xfb).count();
    SCOREBOARD.record(marked == 0, || format!("{}: {} rows left marked 0xfb", name, marked));
}

/// The leagues of the groups of `p` (the groups' league for the first, its stage k − 1 for group k).
pub(crate) unsafe fn b_team_group_leagues(p: &BTeamLimits) -> Vec<League> {
    let b = League(comp_by_global(p.groups_key));
    (0..p.group_keys.len()).map(|k| if k == 0 { b } else { League(read_usize(b.stages() + 4 * (k - 1))) }).collect()
}

/// The index of the group whose key has the id of the club's reserve division (`club::RESERVE_DIVISION`, read without a
/// null check), or None.
pub(crate) unsafe fn b_team_group_of(p: &BTeamLimits, club: usize) -> Option<usize> {
    let club = Club(club);
    let id = read_u32(club.reserve_division().addr());
    p.group_keys.iter().position(|&key| id == read_u32(key))
}

/// The Spanish B team rule: the Second Division, Segunda B in groups 1 to 4, spa_first.cpp.
pub(crate) const SPANISH_B_TEAM_LIMITS: BTeamLimits = BTeamLimits {
    second_key: KEY_CLUB_COMP_SPANISH_SECOND_DIVISION,
    groups_key: KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B,
    group_keys: &[KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B1, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B2, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B3, KEY_CLUB_COMP_SPANISH_SECOND_DIVISION_B4],
    file: 0xa82844,
    rows: [0x4c1, 0x4fc, 0x52e],
};

/// A nation's B team rule at the turnover: the second division, the division below it played in groups (the league
/// itself for the first group and its stages 0, 1, ... for the others) and the boxes of its source file (the second
/// division row missing, a group row missing in the top division's pass and in the second division's pass).
pub(crate) struct BTeamLimits {
    pub(crate) second_key: usize,
    pub(crate) groups_key: usize,
    pub(crate) group_keys: &'static [usize],
    pub(crate) file: usize,
    pub(crate) rows: [u32; 3],
}
