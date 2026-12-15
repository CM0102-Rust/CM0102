use super::*;

/// Writes one cup round (a 0x68-byte record).
///
/// The draw (day, month with 0 = January, years to add to the cup year +0x40, weekday or −1) goes through `cup_set_round_draw_date`; the
/// match (the same, plus the leg at +6 and the venue at +0x13) through `cup_set_round_match_date`.
///
/// Then the fields: +7 the round name, +9 the index, +0xb the draw bits, +0xd and +0xf the tie-breakers (single match
/// and two legs), +0x17 the category copied into each match, +0x18/+0x1a/+0x1c/+0x1e teams, matches, new teams and
/// entrants already in, +0x20/+0x21/+0x22 replay, matches per tie and days between them, +0x5c/+0x60/+0x64 the prize
/// money (reaching, winning, losing).
#[derive(Clone, Copy)]
pub(crate) struct EngCcCupCupRound {
    pub(crate) draw: (u32, u32, u32, u32),
    pub(crate) game: (u32, u32, u32, u32, u32, u32),
    pub(crate) code: u16,
    pub(crate) bits: (u16, u16, u16),
    pub(crate) category: u8,
    pub(crate) teams: (u16, u16, u16, u16),
    pub(crate) tie: (u8, u8, u8),
    pub(crate) prizes: (u32, u32, u32),
}

/// A linha da tabela: (sorteio), (jogo), nome, (bits do sorteio, desempate, desempate de ida e volta), categoria,
/// (times, jogos, novos, inscritos), (replay, jogos por confronto, dias entre eles), (prêmios).
pub(crate) const fn cql10r(sorteio: (u32, u32, u32, u32), jogo: (u32, u32, u32, u32, u32, u32), codigo: u16, bits: (u16, u16, u16), categoria: u8,
    times: (u16, u16, u16, u16), confronto: (u8, u8, u8), premios: (u32, u32, u32)) -> EngCcCupCupRound {
    EngCcCupCupRound { draw: sorteio, game: jogo, code: codigo, bits, category: categoria, teams: times, tie: confronto, prizes: premios }
}

/// Writes round i of a cup round table: draw and match dates (`cup_set_round_draw_date`, `cup_set_round_match_date`) and the round fields (code, bits,
/// category, team counts, tie flags, prizes).
pub(crate) unsafe fn eng_cc_cup_write_cup_round(t: usize, i: u32, r: &EngCcCupCupRound, year: u32) {
    exe::cup_set_round_draw_date(t, i, r.draw.0, r.draw.1, r.draw.2, r.draw.3, year);
    exe::cup_set_round_match_date(t, i, r.game.0, r.game.1, r.game.2, r.game.3, r.game.4, year, r.game.5);
    let e = CupRound(t + i as usize * cup_round::SIZE);
    let w = |o: usize, v: u16| write_u16(e.addr() + o, v);
    let d = |o: usize, v: u32| write_u32(e.addr() + o, v);
    w(7, r.code);
    w(9, i as u16);
    w(cup_round::DRAW_RULES, r.bits.0);
    w(cup_round::TIE_RULES, r.bits.1);
    w(cup_round::TWO_LEG_TIE_RULES, r.bits.2);
    e.set_match_category(r.category);
    w(cup_round::TEAMS, r.teams.0);
    w(cup_round::TIES, r.teams.1);
    w(cup_round::NEW_TEAMS, r.teams.2);
    w(cup_round::FIRST_NEW_TEAM, r.teams.3);
    e.set_single_leg_flag(r.tie.0);
    e.set_legs(r.tie.1);
    e.set_leg_gap_days(r.tie.2);
    d(0x5c, r.prizes.0);
    d(cup_round::WINNER_PRIZE, r.prizes.1);
    d(cup_round::LOSER_PRIZE, r.prizes.2);
}

/// Common body of virtual `+0x3c` (`create_round_table(fase, &rodadas, &extra, &saida)`, thiscall, ret 0x10) for
/// single-stage cups.
///
/// Outside stage −1 (the byte), returns 0 without writing anything. At −1: `saida` (if requested) = 0, `rodadas` = the
/// table size, `extra` = 0; allocates the table (`0x944e46` of 0x68 × rounds; out of memory, the box `linha` of
/// `arquivo` and returns 0) and fills each round; returns the table.
pub(crate) unsafe fn eng_cc_cup_create_single_stage_round_table(this: Cup, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32, table: &[EngCcCupCupRound], file: usize, row: u32, name: &'static str) -> usize {
    if stage as u8 != 0xff {
        return 0;
    }
    if !out.is_null() {
        *out = 0;
    }
    *rounds = table.len() as i16;
    *extra = 0;
    let t = exe::crt_malloc(table.len() as u32 * 0x68);
    if t == 0 {
        show_error_at(file, row);
        return 0;
    }
    covered!(name);
    let year = this.year() as i32 as u32;
    for (i, r) in table.iter().enumerate() {
        eng_cc_cup_write_cup_round(t, i as u32, r, year);
    }
    t
}

/// Collects the bytes the original writes in each 0x68-byte round (+0..+0x10, +0x13..+0x22, +0x5c..+0x67).
pub(crate) unsafe fn eng_cc_cup_written_round_bytes(t: usize, n: i16) -> Vec<u8> {
    let mut v = Vec::new();
    for r in 0..n.max(0) as usize {
        let e = t + r * 0x68;
        for &(a, b) in &[(0usize, 0x11usize), (0x13, 0x23), (0x5c, 0x68)] {
            v.extend_from_slice(core::slice::from_raw_parts((e + a) as *const u8, b - a));
        }
    }
    v
}

/// A Copa da Liga inglesa (EngCcCup): sete rodadas de agosto a março do ano seguinte; as três primeiras dependem de
/// +0xb2 (os clubes nas copas europeias, que entram mais tarde) e vêm à parte (`league_cup_rounds`).
pub(crate) const LEAGUE_CUP_ROUNDS: [EngCcCupCupRound; 7] = [
    cql10r((0x17, 6, 0, 5), (0x16, 7, 0, 1, 2, 0), 0xa, (0, 0x403, 0), 4, (0, 0, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql10r((0x17, 7, 0, 2), (0x14, 8, 0, 2, 2, 0), 0x14, (0, 0x403, 0), 4, (0, 0, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)), // cql10: the 2nd round of the League Cup
    cql10r((0x1c, 8, 0, 3), (0x1c, 9, 0, 2, 2, 0), 0x1e, (0, 3, 0), 4, (0x20, 0x10, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql10r((0x1d, 9, 0, 3), (0xb, 0xa, 0, 2, 2, 0), 0x28, (0, 0x203, 0), 4, (0x10, 8, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql10r((0xc, 0xa, 0, 3), (2, 0xb, 0, 2, 2, 0), 0x78, (0, 0x203, 0), 6, (8, 4, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql10r((3, 0xb, 0, 3), (0x1b, 0, 1, 2, 2, 0), 0x82, (0, 0x4200, 0x4003), 6, (4, 2, 0, 0), (0, 2, 0x15), (0, 0xffff_ffff, 0)),
    cql10r((0x12, 1, 1, 3), (1, 3, 1, 6, 1, 4), 0x96, (0, 3, 0), 6, (2, 1, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
];

/// Builds the English League Cup round table, with team, match and entrant counts adjusted by `b` = +0xb2 (signed byte;
/// the number of European entrants; arithmetic done in 16 bits as in the original).
///
/// 1st round: 2b + 0x38 teams, b + 0x1c matches, 2b + 0x38 new entrants. 2nd round: (0x20 − b) × 2 teams, 0x20 − b
/// matches, (0xc − b) × 3 new entrants and 2b + 0x38 entrants carried over. 3rd round: b new entrants and 0x5c − b
/// entrants carried over.
pub(crate) fn league_cup_rounds(b: i16) -> [EngCcCupCupRound; 7] {
    let mut t = LEAGUE_CUP_ROUNDS;
    let x = |v: i16| v as u16;
    t[0].teams = (x(b.wrapping_mul(2).wrapping_add(0x38)), x(b.wrapping_add(0x1c)), x(b.wrapping_mul(2).wrapping_add(0x38)), 0);
    t[1].teams = (x(0x20i16.wrapping_sub(b).wrapping_mul(2)), x(0x20i16.wrapping_sub(b)), x(0xci16.wrapping_sub(b).wrapping_mul(3)), x(b.wrapping_mul(2).wrapping_add(0x38)));
    t[2].teams.2 = x(b);
    t[2].teams.3 = x(0x5ci16.wrapping_sub(b));
    t
}

/// rule: the English League Cup has 7 single-leg rounds, except the two-legged semi-final (21 days apart): 1st round
/// drawn on 23/7 and played on 22/8; 2nd draw 23/8, match 20/9; 3rd 28/9 and 28/10; 4th 29/10 and 11/11; quarter-finals
/// 12/11 and 2/12; semi-final 3/12 and 27/1 of the next year; final drawn 18/2, played on 1/4 at a neutral ground
/// [inference: venue 4], dates moved to each one's weekday; clubs in Europe (`eng_cc_cup::EUROPEAN_ENTRANT_COUNT`) only
/// enter in the 3rd round (1st round 2b + 56 teams, 2nd (32 − b) × 2, (12 − b) × 3 new entrants; the b enter in the
/// 3rd); category 4 up to the 4th round and 6 after; no prize per round (−1)
/// Original: `EngCcCup::create_round_table` (0x56c570, eng_cc_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn eng_cc_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let t = league_cup_rounds(read_i8(this + eng_cc_cup::EUROPEAN_ENTRANT_COUNT) as i16);
    eng_cc_cup_create_single_stage_round_table(Cup(this), stage, rounds, extra, out, &t, 0x9c4224, 0xa2, "cql_10 tabela da copa da liga")
}

/// The English FA Cup (EngFaCup): nine rounds from October to May of the following year, with replays (`+0x20` = 1) up
/// to the quarter-finals.
///
/// Rounds 2 to 5 depend on `+0xb3` (exemptions), `+0xb4` (the choice of entry in the 5th round) and `+0x3e` (the
/// entrants), and are built separately (`fa_cup_rounds`).
///
/// The original routine also writes `+0x13` = 0 in rounds 0 to 6, which the fixture date had already left with home
/// advantage 0.
pub(crate) const FA_CUP_ROUNDS: [EngCcCupCupRound; 9] = [
    cql10r((9, 9, 0, 5), (0x10, 9, 0, 5, 1, 0), 0xdc, (0, 0, 3), 4, (0x38, 0x1c, 0x38, 0), (1, 0, 0xa), (0, 0x2710, 0)),
    cql10r((0x11, 9, 0, 6), (0x12, 0xa, 0, 5, 1, 0), 0xa, (0, 0, 3), 4, (0x50, 0x28, 0x34, 0x38), (1, 1, 0xa), (0, 0x4e20, 0)),
    cql10r((0x13, 0xa, 0, 6), (9, 0xb, 0, 5, 1, 0), 0x14, (0, 0, 3), 4, (0, 0, 0, 0), (1, 1, 0xa), (0, 0x4e20, 0)), // cql10: the 2nd round of the FA Cup
    cql10r((0xa, 0xb, 0, 6), (6, 0, 1, 5, 1, 0), 0x1e, (0, 0, 3), 4, (0, 0, 0, 0), (1, 1, 0xa), (0, 0x7530, 0)),
    cql10r((7, 0, 1, 6), (0x1b, 0, 1, 5, 1, 0), 0x28, (0, 0, 3), 4, (0, 0, 0, 0), (1, 1, 0xa), (0, 0xc350, 0)),
    cql10r((0x1c, 0, 1, 6), (0x11, 1, 1, 5, 1, 0), 0x32, (0, 0, 3), 4, (0x10, 8, 0, 0), (1, 1, 0xa), (0, 0x124f8, 0)),
    cql10r((0x12, 1, 1, 6), (0xa, 2, 1, 5, 1, 0), 0x78, (0, 0, 3), 6, (8, 4, 0, 0), (1, 1, 0xa), (0, 0x249f0, 0)),
    cql10r((0xb, 2, 1, 6), (8, 3, 1, 6, 1, 0x2a), 0x82, (0, 3, 0), 6, (4, 2, 0, 0), (0, 1, 0xa), (0, 0x61a80, 0)),
    cql10r((9, 3, 1, 0), (0xc, 4, 1, 5, 1, 4), 0x96, (0, 3, 0), 6, (2, 1, 0, 0), (0, 1, 0), (0, 0x1e8480, 0xf4240)),
];

/// Builds the FA Cup round table, adjusting team, match and entrant counts by `b`, the entry mode and the entrants.
///
/// Here `b` = +0xb3 (signed byte), `entrada` = +0xb4 and `inscritos` = +0x3e (16-bit counts).
///
/// With +0xb4 = 1, the 1st round proper has 0x28 teams, 0x13 matches and no new teams, and the 2nd has 0x40 teams, 0x20
/// matches, 0x2b new teams and 0x6c entrants. Otherwise, the first has 6b + 0x28 teams, 3b + 0x14 matches, 6b new teams
/// and 0x6c entrants, and the second (0x10 − b) × 4 teams, (0x10 − b) × 2 matches, 0x2c − 7b new teams and (b + 0x12) ×
/// 6 entrants.
///
/// The 3rd has (0x10 − b) × 2 teams and 0x10 − b matches; the 4th, b new teams and +0x3e − b entrants.
pub(crate) fn fa_cup_rounds(b: i16, entry: u8, entrants: i16) -> [EngCcCupCupRound; 9] {
    let mut t = FA_CUP_ROUNDS;
    let x = |v: i16| v as u16;
    if entry == 1 {
        t[2].teams = (0x28, 0x13, 0, 0);
        t[3].teams = (0x40, 0x20, 0x2b, 0x6c);
    } else {
        t[2].teams = (x(b.wrapping_mul(6).wrapping_add(0x28)), x(b.wrapping_mul(3).wrapping_add(0x14)), x(b.wrapping_mul(6)), 0x6c);
        t[3].teams = (x(0x10i16.wrapping_sub(b).wrapping_mul(4)), x(0x10i16.wrapping_sub(b).wrapping_mul(2)), x(0x2ci16.wrapping_sub(b.wrapping_mul(7))),
            x(b.wrapping_add(0x12).wrapping_mul(6)));
    }
    t[4].teams.0 = x(0x10i16.wrapping_sub(b).wrapping_mul(2));
    t[4].teams.1 = x(0x10i16.wrapping_sub(b));
    t[5].teams.2 = x(b);
    t[5].teams.3 = x(entrants.wrapping_sub(b));
    t
}

/// A Supercopa inglesa (Charity Shield): uma rodada, um jogo em agosto.
pub(crate) const CHARITY_SHIELD_ROUNDS: [EngCcCupCupRound; 1] = [
    cql10r((5, 6, 0, 5), (0xd, 7, 0, 6, 1, 4), 0, (0, 1, 0), 6, (2, 1, 2, 0), (0, 1, 0), (0, 0, 0)), // cql10: the English Super Cup match
];

/// Returns club i of the club table ([G_CLUB_TABLE] + i × 0x245).
pub(crate) unsafe fn eng_cc_cup_club_by_index(i: i16) -> usize {
    read_usize(G_CLUB_TABLE) + i as isize as usize * club::SIZE
}

/// Returns the id of the club's division competition (club +0x57 → +0), or None without a division.
pub(crate) unsafe fn division_comp_id(c: usize) -> Option<usize> {
    let c = Club(c);
    let d = c.division().addr();
    if d == 0 { None } else { Some(read_usize(d)) }
}

/// Writes entrant k of the cup entrant list (+0xa7, 6 bytes: club, class +4, status +5 = 0).
pub(crate) unsafe fn eng_cc_cup_write_entrant(this: Cup, k: i32, club: usize, class: u8) {
    let e = this.team_table() + k as usize * 6;
    write_u32(e, club as u32);
    write_u8(e + 4, class);
    write_u8(e + 5, 0);
}

/// One pass over the clubs of division id outside European cups (+0x1db = −1), adding them with class(club) until the
/// list (+0x3e) is full.
pub(crate) unsafe fn eng_cc_cup_enter_division_clubs(this: Cup, n: &mut i32, id: usize, class: impl Fn(usize) -> u8) {
    let mut i: i16 = 0;
    while (i as i32) < read_usize(G_CLUB_COUNT) as i32 {
        let c = Club(eng_cc_cup_club_by_index(i));
        if let Some(d) = division_comp_id(c.addr()) {
            if *n != this.team_count() as i32 && d == read_usize(id) && (c.continental_comp_id() as usize) as i32 == -1 {
                eng_cc_cup_write_entrant(this, *n, c.addr(), class(c.addr()));
                *n += 1;
                if *n == this.team_count() as i32 {
                    return;
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

/// True if the club's last-season competition (+0x5b) is division `de`.
pub(crate) unsafe fn came_from_division(c: usize, of: usize) -> bool {
    let c = Club(c);
    let p = c.last_division().addr();
    p != 0 && read_usize(p) == read_usize(of)
}

/// `EngCcCup::collect_entrants()` (`eng_cc_cup_collect_entrants`, thiscall, ret 0, eng_cc_cup.cpp): fills the League Cup entrant list from
/// the four English divisions with seeding classes, sorts it and sets +0xb2; returns the result and the count.
///
/// +0x3e = 92 and +0xb2 = 0; the list is allocated (`exe::crt_malloc` of 0x228 bytes at +0xa7; out of memory, the error box for
/// line 0x18f and −1).
///
/// Clubs not in the European cups, in this order: the Third ([0x9cf5c8]) and the Second ([0x9cf5c4]) with class 0; the
/// First ([0x9cf5c0]) with 0x46 − position if the club came down from the Premier ([0x9cf5bc]), 0x28 − position if it
/// was already in the First, 0 otherwise; the Premier with 0x78 − position if it was already in the Premier, 0x64 −
/// position if it came up from the First, 0 otherwise. Then the clubs of the four divisions that are in the European
/// cups (+0x1db ≠ −1), with class 0x78, each adding 1 to +0xb2.
///
/// The list goes to qsort (`exe::crt_qsort` with `cup_compare_entries_by_level_asc`: lower class first, ties broken by reputation) and the class then
/// becomes 1 (Premier), 2 (First) or 3 (the others). With the list full: +0xb2 capped at 12 (signed byte) and result 1;
/// otherwise 0. Also returns how many entered (for the comparer).
pub(crate) unsafe fn collect_league_cup_entrants(this: Cup) -> (i32, i32) {
    this.set_team_count(0x5c);
    write_u8(this.addr() + eng_cc_cup::EUROPEAN_ENTRANT_COUNT, 0);
    let l = exe::crt_malloc(0x228);
    this.set_team_table((l as u32) as usize);
    if l == 0 {
        show_error_at(0x9c4224, 0x18f);
        return (-1, 0);
    }
    let mut n = 0i32;
    eng_cc_cup_enter_division_clubs(this, &mut n, KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION, |_| 0);
    eng_cc_cup_enter_division_clubs(this, &mut n, KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, |_| 0);
    eng_cc_cup_enter_division_clubs(this, &mut n, KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, |c| {
        let pos = read_u8(c + club::LAST_POSITION);
        if came_from_division(c, KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION) {
            covered!("cqm_10 relegated from premier");
            0x46u8.wrapping_sub(pos) // cqm10: quem caiu da Premier
        } else if came_from_division(c, KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION) {
            0x28u8.wrapping_sub(pos)
        } else {
            0
        }
    });
    eng_cc_cup_enter_division_clubs(this, &mut n, KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, |c| {
        let pos = read_u8(c + club::LAST_POSITION);
        if came_from_division(c, KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION) {
            0x78u8.wrapping_sub(pos)
        } else if came_from_division(c, KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION) {
            0x64u8.wrapping_sub(pos)
        } else {
            0
        }
    });
    let mut i: i16 = 0;
    while (i as i32) < read_usize(G_CLUB_COUNT) as i32 {
        let c = eng_cc_cup_club_by_index(i);
        if let Some(d) = division_comp_id(c) {
            if n != this.team_count() as i32
                && (d == read_usize(KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION) || d == read_usize(KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION) || d == read_usize(KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION) || d == read_usize(KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION))
                && read_usize(c + club::CONTINENTAL_COMP_ID) as i32 != -1
            {
                covered!("cqm_10 club in european cups");
                write_u8(this.addr() + eng_cc_cup::EUROPEAN_ENTRANT_COUNT, read_u8(this.addr() + eng_cc_cup::EUROPEAN_ENTRANT_COUNT).wrapping_add(1));
                eng_cc_cup_write_entrant(this, n, c, 0x78);
                n += 1;
                if n == this.team_count() as i32 {
                    break;
                }
            }
        }
        i = i.wrapping_add(1);
    }
    exe::crt_qsort(this.team_table(), n as u32, 6, 0x5221c0);
    covered!("cqm_10 league cup entrants");
    let mut k: i16 = 0;
    while (k as i32) < n {
        let e = this.team_table() + k as usize * 6;
        let c = read_usize(e);
        let d = if c != 0 { division_comp_id(c) } else { None };
        write_u8(e + 4, match d {
            Some(x) if x == read_usize(KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION) => 1, // cqm10: the Premier class
            Some(x) if x == read_usize(KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION) => 2,
            _ => 3,
        });
        k = k.wrapping_add(1);
    }
    if n != this.team_count() as i32 {
        return (0, n);
    }
    if read_i8(this.addr() + eng_cc_cup::EUROPEAN_ENTRANT_COUNT) > 0xc {
        write_u8(this.addr() + eng_cc_cup::EUROPEAN_ENTRANT_COUNT, 0xc);
    }
    (1, n)
}

/// rule: the League Cup takes the 92 clubs of the four English divisions, in the order Third, Second, First and Premier
/// (outside the European cups), then those in European cups (counted in `eng_cc_cup::EUROPEAN_ENTRANT_COUNT`, at most
/// 12: they enter in the 3rd round); each one's class orders the list (qsort, smallest first, ties by smallest
/// reputation): 0 in the Third and Second, in the First 0x46 − position for clubs relegated from the Premier and 0x28 −
/// position for the others, in the Premier 0x78 − position for clubs that stayed and 0x64 − position for promoted ones,
/// 0x78 for the European clubs; after sorting the class becomes 1 (Premier), 2 (First) or 3
/// Original: `EngCcCup::collect_entrants` (0x56ccc0, eng_cc_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_cc_cup_collect_entrants(this: usize) -> i32 {
    collect_league_cup_entrants(Cup(this)).0
}

/// Side-by-side comparer for routines that allocate the entrant list +0xa7: compares regions and the first bytes(n) of
/// both lists, frees the copy's list.
pub(crate) unsafe fn eng_cc_cup_compare_entrant_list(name: &str, this: Cup, reg: &[(usize, usize)], o: impl FnOnce() -> i32, c: impl FnOnce() -> (i32, i32),
    bytes: impl Fn(i32, i32) -> usize) -> i32 {
    let lo = core::cell::Cell::new(0usize);
    let lr = core::cell::Cell::new(0usize);
    let nr = core::cell::Cell::new(0i32);
    let mut regs = [(0usize, 0usize); 8];
    let n = reg.len().min(7);
    regs[..n].copy_from_slice(&reg[..n]);
    regs[n] = comp_history_region();
    let (a, b, igual, _, _) = crate::comparison::side_by_side(&regs[..n + 1], || {
        let r = o();
        lo.set(this.team_table());
        r
    }, || {
        let (r, n) = c();
        lr.set(this.team_table());
        nr.set(n);
        this.set_team_table((lo.get() as u32) as usize);
        r
    });
    let (lo, lr) = (lo.get(), lr.get());
    let k = bytes(a, nr.get());
    let list = if lo != 0 && lr != 0 {
        core::slice::from_raw_parts(lo as *const u8, k) == core::slice::from_raw_parts(lr as *const u8, k)
    } else {
        lo == 0 && lr == 0
    };
    if lr != 0 && lr != lo {
        exe::crt_free(lr);
    }
    SCOREBOARD.record(igual && a == b && list, || format!("{}({:#x}) returned {} x {} memory {} list {} ({} bytes)", name, this.addr(), a, b, igual, list, k));
    a
}

/// `EngAutoCup::collect_entrants()` (`0x56b3c0`, thiscall, ret 0, `eng_auto_cup.cpp`): builds the entrant list with the
/// second half of the 56 chosen clubs.
///
/// Sets `+0x3e` = 28; allocates the list (`0x944e46` of 0xa8 into `+0xa7`; out of memory, the box of line `0x19f` and
/// −1) with the second half of the 56 chosen clubs (the pointer vector at `+0xb2`, from the 28th on: `+0x70`), class
/// and status 0. Returns 1.
pub(crate) unsafe fn collect_auto_cup_entrants(this: Cup) -> (i32, i32) {
    this.set_team_count(0x1c);
    let l = exe::crt_malloc(0xa8);
    this.set_team_table((l as u32) as usize);
    if l == 0 {
        show_error_at(0x9c4180, 0x19f);
        return (-1, 0);
    }
    covered!("cqm_10 league trophy second section");
    let mut k: i16 = 0;
    if this.team_count() > 0 {
        loop {
            let c = read_usize(read_usize(this.addr() + eng_auto_cup::SELECTED_CLUBS) + 0x70 + k as usize * 4); // cqm10: the k-th of the second half
            eng_cc_cup_write_entrant(this, k as i32, c, 0);
            k = k.wrapping_add(1);
            if k >= this.team_count() {
                break;
            }
        }
    }
    (1, k as i32)
}

/// The competition history table as a memory region, for the comparers that run a routine calling
/// `latest_placed_club` twice: `comp_util_get_latest_placed_club` sorts the table (`exe::crt_qsort`), so without
/// restoring it the copy searches a table ordered differently from the one the original searched.
pub(crate) unsafe fn comp_history_region() -> (usize, usize) {
    (read_usize(G_CLUB_COMP_HISTORY_TABLE), 0x1a * read_i32(G_CLUB_COMP_HISTORY_COUNT).max(0) as usize)
}

/// Club that finished at place (0 champion, 1 runner-up) last season in competition id (`comp_util_get_latest_placed_club`).
pub(crate) unsafe fn latest_placed_club(id: usize, place: u32) -> usize {
    exe::comp_util_get_latest_placed_club(read_usize(G_CLUB_COMP_TABLE).wrapping_add(read_usize(id).wrapping_mul(0x6b)), place)
}

/// `EngCharity::select_teams()` (`0x56d780`, thiscall, ret 0, `eng_charity.cpp`): picks the Premier League champion and
/// the FA Cup winner.
///
/// Sets `+0x3e` = 2; allocates the list (`0x944e46` of 0xc into `+0xa7`; out of memory, the box of line `0xc5` and −1).
/// The Premier champion ([`0x9cf5bc`]; without it, box `0xce` and 0) and the FA Cup winner ([`0x9cf74c`]; without it,
/// `0xd7` and 0); if both are the same club, the second becomes the Premier runner-up (without it, `0xe3` and 0). Class
/// and status 0 for both; returns 1.
pub(crate) unsafe fn select_charity_shield_teams(this: Cup) -> (i32, i32) {
    this.set_team_count(2);
    let l = exe::crt_malloc(0xc);
    this.set_team_table((l as u32) as usize);
    if l == 0 {
        show_error_at(0x9c425c, 0xc5);
        return (-1, 0);
    }
    let a = latest_placed_club(KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, 0); // cqm10: the English champion
    write_u32(l, a as u32);
    if a == 0 {
        show_error_at(0x9c425c, 0xce);
        return (0, 0);
    }
    let b = latest_placed_club(KEY_CLUB_COMP_ENGLISH_FA_CUP, 0);
    write_u32(l + 6, b as u32);
    if b == 0 {
        show_error_at(0x9c425c, 0xd7);
        return (0, 0);
    }
    if a == b {
        covered!("cqm_10 english double");
        let b = latest_placed_club(KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, 1);
        write_u32(l + 6, b as u32);
        if b == 0 {
            show_error_at(0x9c425c, 0xe3);
            return (0, 0);
        }
    }
    covered!("cqm_10 english super cup clubs");
    write_u8(l + 4, 0);
    write_u8(l + 5, 0);
    write_u8(l + cup_team_entry::SEED_LEVEL + 6, 0);
    write_u8(l + cup_team_entry::STATUS + 6, 0);
    (1, 2)
}

/// First dword of Date(day, month, year, weekday) (`exe::date_date_549f70`): low word day of year, high word year.
pub(crate) unsafe fn make_date_dword(day: u32, month: u32, year: u32, week: u32) -> u32 {
    let mut d = [0u32; 2];
    exe::date_date_549f70((&mut d) as *mut [u32; 2] as *mut [u16; 4], day, month, year, week);
    d[0]
}

/// True if the date dword equals the caller's today Date (year then day).
pub(crate) unsafe fn is_date_today(d: u32, today: usize) -> bool {
    (d >> 16) as u16 == read_i16(today + 2) as u16 && d as u16 == read_i16(today) as u16
}

/// Frees the season tables before rebuilding them.
///
/// It frees the entrant list (+0xa7), the rounds table (+0xa3) and the per-round ties (+0xad, one vector per round,
/// +0x3c rounds), each one only if it exists (`exe::crt_free`, cdecl). The pointers are left as they are (the following
/// routines rebuild them).
pub(crate) unsafe fn free_season_tables(this: Cup) {
    if this.team_table() != 0 {
        exe::crt_free(this.team_table());
    }
    if this.round_table() != 0 {
        exe::crt_free(this.round_table());
    }
    if this.tie_tables() != 0 {
        let mut i = 0i32;
        while i < this.round_count() as i32 {
            let p = read_usize(this.tie_tables() + i as usize * 4);
            if p != 0 {
                exe::crt_free(p);
            }
            i += 1;
        }
        exe::crt_free(this.tie_tables());
    }
}

/// Calls the base cup update (FN_CUP_UPDATE_FOR_DATE, `cup_update_for_date`) with today and the stage, returning its result.
pub(crate) unsafe fn eng_cc_cup_cup_update_for_date(this: Cup, today: usize, stage: u32) -> u32 {
    exe::cup_update_for_date(this, today, stage)
}

/// rule: the English League Cup is rebuilt once per season (`.season_set_up()`), on the first day the game year reaches
/// the cup year: the old tables are freed and the 92 entrants, the 7 rounds, the tie tree and the predicted order are
/// built; then, every day, the cup update (draws and matches on the table dates)
/// Original: `EngCcCup::update_for_date` (0x56caf0, eng_cc_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn eng_cc_cup_update_for_date(this: usize, today: usize, stage: u32) -> u32 {
    let this = Cup(this);
    if this.season_set_up() == 0 && read_i16(read_usize(G_UEFA_SEEDING) + uefa_seeding::SEASON_YEAR) as u16 as i32 == this.year() as i32 && stage != 0 {
        free_season_tables(this);
        covered!("cqn_10 league cup rollover");
        this.set_season_set_up((1) as usize); // cqn10: the League Cup redone once
        // simplification: in the message boxes the original zeroes only al (the rest of eax comes from the box); the caller reads the byte
        if exe::engcccup_collect_entrants(this) < 0 {
            show_error_at(0x9c4224, 0x161);
            return 0;
        }
        if call_cup_virtual(this, comp_vtable::SET_UP_RULES) < 0 {
            show_error_at(0x9c4224, 0x168);
            return 0;
        }
        if call_cup_virtual(this, cup_vtable::MAP_FIXTURE_TREE) < 0 {
            show_error_at(0x9c4224, 0x16f);
            return 0;
        }
        call_cup_virtual(this, comp_vtable::SET_PREDICTED_POSITIONS);
    }
    eng_cc_cup_cup_update_for_date(this, today, stage)
}

// simplification: the season turn frees and rebuilds the tables and the cup update plays and draws: they do not run twice. Only the
// original; the plan: +0x45 goes to 1 when the condition holds, otherwise it stays.

// simplification: like the League Cup one, original only; the plan: +0x45 goes to 1 on 3 October (with +0x45 = 0 and the stage), outside
// of the 1999 path.

// simplification: the call-up touches the squads and the cup update plays: they do not run twice. Only the original runs.

/// The season turnover of the League Cup: last season's tables freed, the season archived, the year plus one, an empty
/// team table of the same size, the rounds and the tie tree (no predicted positions).
///
/// `start_new_cup_season_empty_teams` with the eng_cc_cup.cpp boxes at lines 0x2ad, 0x2b4 and 0x2bb.
/// Original: `EngCcCup::start_new_season` (0x56d130, eng_cc_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_cc_cup_start_new_season(this: usize) -> u32 {
    start_new_cup_season_empty_teams(Cup(this), 0x9c4224, [0x2ad, 0x2b4, 0x2bb], 1, false, false, "mwf_5 league cup rollover") // mwf5: the League Cup turnover
}

/// Comparer for `eng_cc_cup_start_new_season`: only the original runs (it frees and rebuilds the cup); the year must go
/// up by one.
pub(crate) unsafe extern "thiscall" fn compare_eng_cc_cup_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ENG_CC_CUP_START_NEW_SEASON);
    compare_cup_new_season("eng_cc_cup_start_new_season", Cup(this), || o(this))
}

/// The constructor of the English League Cup: with a table of 92 entrants (6-byte records, zeroed); type 1 (clubs of
/// one nation), 92 teams, prize fund of 1,000,000, bench and substitutions from the base, discipline rule 9; on a new
/// cup, in order: the rounds (the cup's own virtual `comp_vtable::CREATE_SCHEDULE`, into `cup::ROUND_TABLE`); the tie
/// tree (Cup::map_fixture_tree, `map_fixture_tree`, 0x518790, thiscall, ret 0; the error box of line 0x5e if it returns
/// a negative value); the statistics at Comp +8 (the error box of line 0x65 without them). Over the base Cup::Cup
/// (`exe::new_cup`, thiscall, ret 0) it writes the fixed fields in the original's order (the vtable 0x969934, the
/// competition record at Comp +4, `cup::YEAR` and those of `LEAGUE_CUP_CONSTRUCTOR_FIELDS`); if the saved state loads
/// (Cup::load_from_disk 0x51fc00: push 1; mov ecx, this -> thiscall, ret 4; returns ≠ 0) it returns this. Each step
/// that fails shows its own error box (`show_error_at`) and returns this. Returns this.
/// Original: `EngCcCup::EngCcCup` (0x56c2a0, eng_cc_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_eng_cc_cup(this: usize, year: u32, record: usize) -> usize {
    construct_eng_cc_cup_body(Cup(this), year, record) // cqu5: the League Cup
}

/// Comparer for `construct_eng_cc_cup`: only the original runs (it allocates, draws and reads the save file), and the plan
/// is checked (`eng_fa_cup_check_constructor_plan`).
pub(crate) unsafe extern "thiscall" fn compare_construct_eng_cc_cup(this: usize, year: u32, record: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ENG_CC_CUP)(this, year, record);
    let error = eng_fa_cup_check_constructor_plan(Cup(this), r, year, record, 0x969934, &LEAGUE_CUP_CONSTRUCTOR_FIELDS, true);
    SCOREBOARD.record(error.is_none(), || format!("construct_eng_cc_cup({:#x}, {}, {:#x}): {}", this, year as u16, record, error.clone().unwrap_or_default()));
    r
}

/// The season turnover of a cup whose clubs come in round by round (the English League Cup and FA Cup, the Copa del
/// Rey): the same frees and archive as `start_new_cup_season`, but the team table is not filled by an entrants routine:
/// a zeroed one of the same size is allocated and the clubs are placed when their round is drawn [inference: from the
/// entrant book `cup::ENTRANT_BOOK`, built when the cup was created].
///
/// `cup::SEASON_CLOSED` = 0; the team table (`cup::TEAM_TABLE`) and the round table (`cup::ROUND_TABLE`) freed
/// (`exe::crt_free`) and zeroed; the ties of each round (`cup::TIE_TABLES`, `cup::ROUND_COUNT` rounds, a signed word)
/// freed and zeroed, then the array freed and zeroed; with statistics, Comp_Stats::archive_season_and_reset
/// (`exe::comp_stats_archive_season_and_reset`, thiscall(stats, 1), ret 4); the year (`cup::YEAR`) up by `year` (1);
/// `cup::CURRENT_ROUND` = 0, `cup::RUN_BY_STAGES` = 0 and `cup::SEASON_SET_UP` = 0; with `fa_cup`, also
/// `cup::NEXT_DRAW_ROUND` = 0 and `eng_fa_cup::FIFTH_ROUND_QUESTION_ASKED` = 0 (a byte). The new team table:
/// calloc(`cup::TEAM_COUNT` (a signed word, read before the year moves), 6) (`exe::crt_calloc`, cdecl) into
/// `cup::TEAM_TABLE`; out of memory, the box of line `rows[0]`.
///
/// Then, each with its own box (lines `rows[1]` and `rows[2]`) when it returns a negative value: the round table
/// (virtual `comp_vtable::SET_UP_RULES`) and the tie tree (virtual `cup_vtable::MAP_FIXTURE_TREE`); with `predicted`,
/// the predicted positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`), whose eax it returns, otherwise the tie
/// tree's eax. After a box the copy returns 0 (the original returns the box's eax; the turnover's caller does not read
/// it).
pub(crate) unsafe fn start_new_cup_season_empty_teams(this: Cup, file: usize, rows: [u32; 3], year: i16, fa_cup: bool, predicted: bool, ramo: &'static str) -> u32 {
    this.set_season_closed(0);
    for o in [cup::TEAM_TABLE, cup::ROUND_TABLE] {
        let l = read_usize(this.addr() + o);
        if l != 0 {
            exe::crt_free(l);
            write_usize(this.addr() + o, 0);
        }
    }
    if this.tie_tables() != 0 {
        let mut i = 0i32;
        while i < this.round_count() as i32 {
            let p = read_usize(this.tie_tables() + i as usize * 4);
            if p != 0 {
                exe::crt_free(p);
                write_usize(this.tie_tables() + i as usize * 4, 0);
            }
            i += 1;
        }
        exe::crt_free(this.tie_tables());
        this.set_tie_tables(0);
    }
    let stats = read_usize(this.addr() + 8);
    if stats != 0 {
        exe::comp_stats_archive_season_and_reset(stats, 1);
    }
    let teams = this.team_count() as i32;
    let a = this.year();
    this.set_year(a.wrapping_add(year));
    covered!(ramo);
    if fa_cup {
        this.set_next_draw_round(0);
    }
    this.set_current_round(0);
    this.set_run_by_stages(0);
    this.set_season_set_up(0);
    if fa_cup {
        write_u8(this.addr() + eng_fa_cup::FIFTH_ROUND_QUESTION_ASKED, 0);
    }
    let t = exe::crt_calloc(teams as u32, 6);
    this.set_team_table(t);
    if t == 0 {
        show_error_at(file, rows[0]);
        return 0;
    }
    if call_cup_virtual(this, comp_vtable::SET_UP_RULES) < 0 {
        show_error_at(file, rows[1]);
        return 0;
    }
    let r = call_cup_virtual(this, cup_vtable::MAP_FIXTURE_TREE);
    if r < 0 {
        show_error_at(file, rows[2]);
        return 0;
    }
    if !predicted {
        return r as u32;
    }
    call_cup_virtual(this, comp_vtable::SET_PREDICTED_POSITIONS) as u32
}

/// The plan the comparer checks after the original constructor: the return value (this), the vtable, the competition
/// record (Comp +4) and `cup::YEAR`; on a new cup (`cup::STAGE_INDEX` = `stage_index::MAIN`), every fixed field the
/// constructor writes (offset, width, value) and the round table and statistics created. `None` = as planned.
pub(crate) unsafe fn eng_fa_cup_check_constructor_plan(this: Cup, r: usize, year: u32, record: usize, vtable: usize, fields: &[(usize, u8, u32)], rounds: bool) -> Option<String> {
    if r != this.addr() || read_usize(this.addr()) != vtable || read_usize(this.addr() + 4) != record || (!league_will_load_saved_state(record) && read_u16(this.addr() + cup::YEAR) != year as u16) {
        return Some(format!("returned {:#x}, vtable {:#x}, +4 {:#x}, year {}", r, read_usize(this.addr()), read_usize(this.addr() + 4), read_u16(this.addr() + cup::YEAR)));
    }
    if this.stage_index() != stage_index::MAIN || league_will_load_saved_state(record) {
        return None;
    }
    for &(o, w, v) in fields {
        let x = match w {
            1 => read_u8(this.addr() + o) as u32,
            2 => read_u16(this.addr() + o) as u32,
            _ => read_u32(this.addr() + o),
        };
        if x != v {
            return Some(format!("+{:#x} = {:#x}, the constructor writes {:#x}", o, x, v));
        }
    }
    if (rounds && this.round_table() == 0) || read_usize(this.addr() + 8) == 0 {
        return Some(format!("rounds {:#x}, statistics {:#x}", this.round_table(), read_usize(this.addr() + 8)));
    }
    None
}

/// The body of `construct_eng_cc_cup` (its arguments are what the mutation tests change).
pub(crate) unsafe fn construct_eng_cc_cup_body(this: Cup, year: u32, record: usize) -> usize {
    exe::new_cup(this);
    write_usize(this.addr() + 4, record); // the competition record (Comp +4)
    write_usize(this.addr(), 0x969934); // the vtable
    write_u16(this.addr() + cup::YEAR, year as u16);
    this.set_current_round(0);
    this.set_stage_index(stage_index::MAIN);
    this.set_stage_count(0);
    write_i32(this.addr() + cup::CURRENT_STAGE, -1);
    this.set_club_sides(1);
    this.set_discipline_index(discipline_rule::ENGLAND);
    this.set_run_by_stages(0);
    this.set_season_set_up(0);
    write_u8(this.addr() + eng_cc_cup::EUROPEAN_ENTRANT_COUNT, 0);
    let load: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(FN_CUP_LOAD_FROM_DISK); // Cup::load_from_disk
    if load(this.addr(), 1) != 0 {
        return this.addr();
    }
    covered!("cqu_5 league cup new");
    this.set_team_count(0x5c);
    let v = exe::crt_calloc(0x5c, 6);
    this.set_team_table(v);
    if v == 0 {
        show_error_at(0x9c4224, 0x50);
        return this.addr();
    }
    this.set_prize_fund(0xf4240);
    eng_fa_cup_create_rounds(this);
    let map_fixture_tree: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_CUP_MAP_FIXTURE_TREE); // Cup::map_fixture_tree
    let r = map_fixture_tree(this.addr());
    if r < 0 {
        show_error_at(0x9c4224, 0x5e);
        return this.addr();
    }
    if !eng_fa_cup_create_comp_stats(this) {
        show_error_at(0x9c4224, 0x65);
        return this.addr();
    }
    this.addr()
}

/// Builds the cup's round table through its own virtual `comp_vtable::CREATE_SCHEDULE` (create_round_table(−1,
/// &`cup::ROUND_COUNT`, &`cup::STAGE_LABEL`, null): push 0; push &+0x3a; push &+0x3c; push −1; mov ecx, this ->
/// thiscall, ret 0x10) and stores it in `cup::ROUND_TABLE`.
pub(crate) unsafe fn eng_fa_cup_create_rounds(this: Cup) {
    let f: unsafe extern "thiscall" fn(usize, u32, usize, usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let t = f(this.addr(), 0xffff_ffff, this.addr() + cup::ROUND_COUNT, this.addr() + cup::STAGE_LABEL, 0);
    this.set_round_table(t);
}

/// Creates the cup's statistics at Comp +8 (operator new `exe::crt_operator_new` of 0x5ce, cdecl, and
/// Comp_Stats::Comp_Stats `exe::new_comp_stats`: push this; mov ecx, new -> thiscall, ret 4; the original's SEH frame
/// covers only that new; 0 without memory). Returns whether they were created.
pub(crate) unsafe fn eng_fa_cup_create_comp_stats(this: Cup) -> bool {
    let n = exe::crt_operator_new(0x5ce);
    let s = if n != 0 { exe::new_comp_stats(n, this) } else { 0 };
    write_usize(this.addr() + 8, s); // Comp +8: the Comp_Stats object
    s != 0
}

/// The fixed fields `construct_eng_cc_cup` writes on a new cup, for the comparer: (offset, width, value).
pub(crate) const LEAGUE_CUP_CONSTRUCTOR_FIELDS: [(usize, u8, u32); 11] = [(cup::PRIZE_FUND, 4, 0xf4240), (cup::STAGE_COUNT, 4, 0x0), (cup::CURRENT_STAGE, 4, 0xffffffff), (cup::TEAM_COUNT, 2, 0x5c), (cup::CLUB_SIDES, 1, 0x1), (cup::STAGE_INDEX, 1, 0xff), (cup::SEASON_SET_UP, 4, 0x0), (cup::DISCIPLINE_INDEX, 1, 0x9), (cup::CURRENT_ROUND, 1, 0x0), (cup::RUN_BY_STAGES, 1, 0x0), (eng_cc_cup::EUROPEAN_ENTRANT_COUNT, 1, 0x0)];

/// Reads the League Cup's own data from the saved game: the count of entrants in the European cups
/// (`eng_cc_cup::EUROPEAN_ENTRANT_COUNT`, 1 byte; `exe::crt_fread`). A short read shows the eng_cc_cup.cpp box (line
/// 0x2e4) and returns 0; otherwise 1.
/// Original: `EngCcCup::load_extra_data` (0x56d2e0, eng_cc_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn eng_cc_cup_load_extra_data(this: usize, file: usize) -> u32 {
    if exe::crt_fread(this + eng_cc_cup::EUROPEAN_ENTRANT_COUNT, 1, 1, file) != 1 {
        show_error_at(0x9c4224, 0x2e4); // eng_cc_cup.cpp
        return 0;
    }
    covered!("cx02_13 league cup data loaded");
    1
}

pub(crate) unsafe extern "thiscall" fn compare_eng_cc_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_ENG_CC_CUP_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("eng_cc_cup_load_extra_data", this, file, &[(eng_cc_cup::EUROPEAN_ENTRANT_COUNT, 1)], || o(this, file), || eng_cc_cup_load_extra_data(this, file))
}

/// Comparer of the cups' own data readers: the original reads first; then the file goes back to where it was and the
/// copy reads the same bytes again over the `fields` (the object as the original left it is put back); the returns,
/// the fields and the file positions must match.
pub(crate) unsafe fn compare_cup_extra_data_load(name: &str, this: usize, file: usize, fields: &[(usize, usize)], original: impl FnOnce() -> u32, copy: impl FnOnce() -> u32) -> u32 {
    let at = exe::crt_ftell(file);
    let (mut end_o, mut end_c) = (0, 0);
    let regions: Vec<(usize, usize)> = fields.iter().map(|&(o, n)| (this + o, n)).collect();
    let (r, c, same, mo, mc) = crate::comparison::side_by_side(&regions, || {
        let r = original();
        end_o = exe::crt_ftell(file);
        r
    }, || {
        exe::crt_fseek(file, at, 0);
        let c = copy();
        end_c = exe::crt_ftell(file);
        c
    });
    exe::crt_fseek(file, end_o, 0);
    SCOREBOARD.record(same && r == c && end_o == end_c, || format!("{}({:#x}) returned {} x {}, file at {} x {} (from {}), original {:x?} copy {:x?}", name, this, r, c, end_o, end_c, at, mo, mc));
    r
}

/// Destroys the League Cup (`drop_national_cup`).
/// Original: `EngCcCup::~EngCcCup` (0x56c4a0, eng_cc_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_eng_cc_cup(this: usize) {
    drop_national_cup(this, 0x969934);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_eng_cc_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ENG_CC_CUP)(this)
}

/// The scalar deleting destructor of the English League Cup: `EngCcCup::~EngCcCup` (0x56c4a0),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Original: `EngCcCup::scalar_deleting_destructor` (0x56c480, eng_cc_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_eng_cc_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x56c4a0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_eng_cc_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ENG_CC_CUP)(this, flags)
}
