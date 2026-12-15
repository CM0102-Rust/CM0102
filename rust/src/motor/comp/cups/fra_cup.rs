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
pub(crate) struct FraCupCupRound {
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
pub(crate) const fn cql11r(sorteio: (u32, u32, u32, u32), jogo: (u32, u32, u32, u32, u32, u32), codigo: u16, bits: (u16, u16, u16), categoria: u8,
    times: (u16, u16, u16, u16), confronto: (u8, u8, u8), premios: (u32, u32, u32)) -> FraCupCupRound {
    FraCupCupRound { draw: sorteio, game: jogo, code: codigo, bits, category: categoria, teams: times, tie: confronto, prizes: premios }
}

/// Writes round i of cup round table t: draw and match dates (`cup_set_round_draw_date`/`cup_set_round_match_date`) and the round fields.
pub(crate) unsafe fn fra_cup_write_cup_round(t: usize, i: u32, r: &FraCupCupRound, year: u32) {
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

/// Shared body of virtual +0x3c (`create_round_table(fase, &rodadas, &extra, &saida)`, thiscall, ret 0x10) of the
/// single-stage cups: only stage −1 builds the round table.
///
/// Outside stage −1 (the byte), returns 0 without writing anything. In −1: saida (if requested) = 0, rodadas = the
/// table size, extra = 0; the table (`exe::crt_malloc` of 0x68 × rodadas; when out of memory, the error box `linha` of `arquivo`
/// and returns 0) is filled with each round.
///
/// Returns the table.
pub(crate) unsafe fn single_stage_round_table(this: Cup, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32, table: &[FraCupCupRound], file: usize, row: u32, name: &'static str) -> usize {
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
        fra_cup_write_cup_round(t, i as u32, r, year);
    }
    t
}

/// A Copa da França (FraCup): nove rodadas de outubro a maio do ano seguinte, a partir da 6ª rodada nacional (código
/// 0x3c); o clube da divisão mais baixa joga em casa (+0xb = 1) da 7ª rodada à semifinal.
pub(crate) const FRENCH_CUP_ROUNDS: [FraCupCupRound; 9] = [
    cql11r((0xa, 9, 0, 0xffff_ffff), (6, 0xa, 0, 5, 2, 0), 0x3c, (0, 3, 0), 4, (0x28, 0x14, 0x28, 0), (0, 1, 0), (0, 0, 0)),
    cql11r((0xc, 0xa, 0, 4), (0x1b, 0xa, 0, 5, 2, 0), 0x46, (1, 3, 0), 4, (0xb8, 0x5c, 0xa4, 0x28), (0, 1, 0), (0, 0, 0)), // cql11: the 7th round of the Coupe de France
    cql11r((3, 0xb, 0, 4), (0x12, 0xb, 0, 5, 2, 0), 0x50, (1, 3, 0), 4, (0x5c, 0x2e, 0, 0xcc), (0, 1, 0), (0, 0, 0)),
    cql11r((6, 0, 1, 3), (0x16, 0, 1, 5, 2, 0), 0x5a, (1, 3, 0), 4, (0x40, 0x20, 0x12, 0xcc), (0, 1, 0), (0, 0, 0)),
    cql11r((0x1b, 0, 1, 3), (0xc, 1, 1, 5, 2, 0), 0x64, (1, 3, 0), 4, (0x20, 0x10, 0, 0), (0, 1, 0), (0, 0, 0)),
    cql11r((0x14, 1, 1, 6), (4, 2, 1, 5, 2, 0), 0x6e, (1, 3, 0), 4, (0x10, 8, 0, 0), (0, 1, 0), (0, 0, 0x186a0)),
    cql11r((5, 2, 1, 6), (0x13, 2, 1, 6, 2, 0), 0x78, (1, 3, 0), 6, (8, 4, 0, 0), (0, 1, 0), (0, 0, 0x30d40)),
    cql11r((0x14, 2, 1, 0), (0xc, 3, 1, 2, 2, 0), 0x82, (1, 3, 0), 6, (4, 2, 0, 0), (0, 1, 0), (0, 0, 0x61a80)),
    cql11r((0xd, 3, 1, 3), (6, 4, 1, 5, 2, 4), 0x96, (0, 3, 0), 6, (2, 1, 0, 0), (0, 1, 0), (0, 0xf4240, 0xc3500)),
];

/// rule: the Coupe de France has 9 single-leg rounds, from the 6th national round (40 teams) to the final: 6th drawn
/// 10/10 (no fixed weekday), played 6/11; 7th 12/11 and 27/11 (164 clubs enter, 184 teams); 8th 3/12 and 18/12; last
/// 128 6/1 and 22/1 (18 enter); last 64 27/1 and 12/2; last 16 20/2 and 4/3; quarter-finals 5/3 and 19/3; semi-final
/// 20/3 and 12/4; final drawn 13/4, played 6/5 at a neutral ground [inference: venue 4]; from the 7th round to the
/// semi-final the lower-division club plays at home (`cup_round::DRAW_RULES` = 1); the prize (`cup_round::LOSER_PRIZE`)
/// of 100 thousand in the last 16, 200 thousand in the quarter-finals, 400 thousand in the semi-final, and in the final
/// 1 million (`cup_round::WINNER_PRIZE`) and 800 thousand (`cup_round::LOSER_PRIZE`); category 4 up to the last 16 and
/// 6 after
/// Original: `FraCup::create_round_table` (0x5ba3f0, fra_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn fra_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    single_stage_round_table(Cup(this), stage, rounds, extra, out, &FRENCH_CUP_ROUNDS, 0x9ccb28, 0xa6, "cql_11 tabela da copa da franca")
}

/// A Copa da Liga francesa (FraLgeCup): sete rodadas de setembro a abril do ano seguinte.
pub(crate) const FRENCH_LEAGUE_CUP_ROUNDS: [FraCupCupRound; 7] = [
    cql11r((1, 8, 0, 3), (5, 9, 0, 1, 2, 0), 0xe6, (0, 3, 0), 4, (0x10, 8, 0x10, 0), (0, 1, 0), (0, 0x493e0, 0)),
    cql11r((0xf, 9, 0, 4), (0x10, 0xa, 0, 1, 2, 0), 0xa, (0, 3, 0), 4, (0x1c, 0xe, 0x14, 0x10), (0, 1, 0), (0, 0x493e0, 0)), // cql11: the 1st round of the French League Cup
    cql11r((0x1a, 0xa, 0, 4), (8, 0, 1, 5, 2, 0), 0x14, (0, 3, 0), 4, (0x20, 0x10, 0x12, 0x24), (0, 1, 0), (0, 0x493e0, 0)),
    cql11r((0xe, 0, 1, 4), (0x1d, 0, 1, 5, 2, 0), 0x1e, (0, 3, 0), 4, (0x10, 8, 0, 0x24), (0, 1, 0), (0, 0x493e0, 0)),
    cql11r((3, 1, 1, 4), (0x13, 1, 1, 5, 2, 0), 0x78, (0, 3, 0), 4, (8, 4, 0, 0), (0, 1, 0), (0, 0x493e0, 0)),
    cql11r((4, 2, 1, 4), (1, 3, 1, 5, 2, 0), 0x82, (0, 3, 0), 6, (4, 2, 0, 0), (0, 1, 0), (0, 0x493e0, 0)),
    cql11r((2, 3, 1, 6), (0x16, 3, 1, 5, 2, 4), 0x96, (0, 3, 0), 6, (2, 1, 0, 0), (0, 1, 0), (0, 0x16e360, 0)),
];

/// The Copa del Rey (SpaCup): seven rounds from August to May of the following year.
///
/// The club from the lower division plays at home and clubs from the same nation are kept apart (`+0xb` = 3) up to the
/// semi-final; from the 3rd round to the semi-final, ties are two-legged.
pub(crate) const COPA_DEL_REY_ROUNDS: [FraCupCupRound; 7] = [
    cql11r((0x12, 7, 0, 4), (0x1e, 7, 0, 2, 2, 0), 0xe6, (3, 3, 0), 4, (0x26, 0x13, 0x26, 0), (0, 1, 7), (0, 0xffff_ffff, 0)),
    cql11r((8, 8, 0, 4), (0xd, 0xb, 0, 2, 2, 0), 0xa, (3, 3, 0), 4, (0x40, 0x20, 0x2d, 0x26), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql11r((0xf, 0xb, 0, 4), (3, 0, 1, 2, 2, 0), 0x14, (3, 3, 0), 4, (0x20, 0x10, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)), // cql11: the 2nd round of the Copa del Rey
    cql11r((5, 0, 1, 4), (0xa, 0, 1, 2, 2, 0), 0x1e, (3, 0, 3), 4, (0x10, 8, 0, 0), (0, 2, 7), (0, 0xffff_ffff, 0)),
    cql11r((0x13, 0, 1, 4), (0x1f, 0, 1, 2, 2, 0), 0x78, (3, 0, 3), 6, (8, 4, 0, 0), (0, 2, 7), (0, 0xffff_ffff, 0)),
    cql11r((0x17, 1, 1, 4), (0xb, 3, 1, 2, 2, 0), 0x82, (3, 0, 3), 6, (4, 2, 0, 0), (0, 2, 0xe), (0, 0xffff_ffff, 0)),
    cql11r((0x1a, 3, 1, 3), (0x1a, 4, 1, 5, 1, 4), 0x96, (0, 3, 0), 6, (2, 1, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
];

/// Id of the competition pointed to by c + o, or None.
pub(crate) unsafe fn comp_id_at(c: usize, o: usize) -> Option<usize> {
    let d = read_usize(c + o);
    if d == 0 { None } else { Some(read_usize(d)) }
}

/// Writes entrant n (club, class 0, status 0) in the 6-byte list at +0xa7 and counts it.
pub(crate) unsafe fn add_entrant(this: Cup, n: &mut i32, club: usize) {
    let e = this.team_table() + *n as usize * 6;
    write_u32(e, club as u32);
    write_u8(e + 4, 0);
    write_u8(e + 5, 0);
    *n += 1;
}

/// One pass over the first clubs adding those accepted by `entra`; optionally stops when the list fills (+0x3e).
pub(crate) unsafe fn enter_clubs_pass(this: Cup, n: &mut i32, ate: impl Fn() -> i32, para: bool, enters: impl Fn(usize, i32) -> bool) {
    let mut i: i16 = 0;
    while (i as i32) < ate() {
        let c = eng_cc_cup_club_by_index(i);
        if enters(c, *n) {
            add_entrant(this, n, c);
            if para && *n == this.team_count() as i32 {
                return;
            }
        }
        i = i.wrapping_add(1);
    }
}

/// Adds clubs of division [id] while they fit (n < +0x3e).
pub(crate) unsafe fn fra_cup_enter_division_clubs(this: Cup, n: &mut i32, id: usize) {
    enter_clubs_pass(this, n, || read_usize(G_CLUB_COUNT) as i32, true, |c, n| comp_id_at(c, 0x57) == Some(read_usize(id)) && n < this.team_count() as i32);
}

/// Amateur entrant limit of the French Cup: 0xb8 in 2001, 0xb6 otherwise.
pub(crate) unsafe fn french_cup_amateur_limit(this: Cup) -> i32 {
    if this.year() == 0x7d1 { 0xb8 } else { 0xb6 }
}

/// `FraCup::collect_entrants()` (`fra_cup_collect_entrants`, thiscall, ret 0, fra_cup.cpp): builds the 222-entrant French Cup list;
/// returns (full flag, count).
///
/// +0x3e = 222; the list is allocated (`exe::crt_malloc` of 0x534 bytes at +0xa7; out of memory, the error box for line 0x16f
/// and −1).
///
/// In this order: all clubs of division [0x9cf5d4] (without checking the space left); the clubs of division [0x9cf764]
/// linked (+0x60) to [0x9cf5d8]; the French clubs (+0x53 = [0x9cf300]) of [0x9cf764] with no link; the French clubs
/// with no division that are not national teams (`exe::database_is_national_team`), among the clubs before the 2 × [0xae2350] national teams at
/// the end — these last three groups up to `french_cup_amateur_limit`; then the Second ([0x9cf5d0]) and the First
/// ([0x9cf5cc]) while they fit.
///
/// Returns 1 if the list is full, otherwise 0 (and how many entered, for the comparer).
pub(crate) unsafe fn french_cup_collect_entrants(this: Cup) -> (i32, i32) {
    this.set_team_count(0xde);
    let l = exe::crt_malloc(0x534);
    this.set_team_table((l as u32) as usize);
    if l == 0 {
        show_error_at(0x9ccb28, 0x16f);
        return (-1, 0);
    }
    let mut n = 0i32;
    let all = || read_usize(G_CLUB_COUNT) as i32;
    enter_clubs_pass(this, &mut n, all, false, |c, _| comp_id_at(c, 0x57) == Some(read_usize(KEY_CLUB_COMP_FRENCH_NATIONAL)));
    enter_clubs_pass(this, &mut n, all, true, |c, n| {
        comp_id_at(c, 0x57) == Some(read_usize(KEY_CLUB_COMP_A_LOWER_DIVISION)) && comp_id_at(c, 0x60) == Some(read_usize(KEY_CLUB_COMP_FRENCH_CFA)) && n < french_cup_amateur_limit(this)
    });
    enter_clubs_pass(this, &mut n, all, true, |c, n| {
        comp_id_at(c, 0x53) == Some(read_usize(KEY_NATION_FRANCE)) && comp_id_at(c, 0x57) == Some(read_usize(KEY_CLUB_COMP_A_LOWER_DIVISION)) && read_usize(c + club::RESERVE_DIVISION) == 0
            && n < french_cup_amateur_limit(this)
    });
    enter_clubs_pass(this, &mut n, || read_usize(G_CLUB_COUNT) as i32 - 2 * read_usize(G_NATION_COUNT) as i32, true, |c, n| {
        read_usize(c + club::NATION) != 0 && exe::database_is_national_team(c) == 0 && read_usize(c + club::DIVISION) == 0 && comp_id_at(c, 0x53) == Some(read_usize(KEY_NATION_FRANCE))
            && n < french_cup_amateur_limit(this)
    });
    covered!("cqm_11 french cup entrants");
    fra_cup_enter_division_clubs(this, &mut n, KEY_CLUB_COMP_FRENCH_SECOND_DIVISION); // cqm11: the French Second Division in the Coupe de France
    fra_cup_enter_division_clubs(this, &mut n, KEY_CLUB_COMP_FRENCH_FIRST_DIVISION); // cqm11: the French First Division in the Coupe de France
    ((n == this.team_count() as i32) as i32, n)
}

/// rule: the Coupe de France takes 222 clubs, in this order (the order decides the entry round: the first 40 in the 6th
/// round, the next 164 in the 7th and the last 18, the First Division, in the last 128): all clubs of division
/// `KEY_CLUB_COMP_FRENCH_NATIONAL` (the National [inference]); those of `KEY_CLUB_COMP_A_LOWER_DIVISION` linked
/// (`club::RESERVE_DIVISION`) to `KEY_CLUB_COMP_FRENCH_CFA` (the CFA [inference]); the French ones of
/// `KEY_CLUB_COMP_A_LOWER_DIVISION` without a link; the French clubs with no division that are not national teams —
/// these three groups up to 184 entrants in 2001 and 182 in other years; the Second and the First Division; with an
/// incomplete list it returns 0
/// Original: `FraCup::collect_entrants` (0x5baa50, fra_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_cup_collect_entrants(this: usize) -> i32 {
    french_cup_collect_entrants(Cup(this)).0
}

/// `FraLgeCup::collect_entrants()` (`0x5bd160`, thiscall, ret 0, `fra_lge_cup.cpp`): builds the list of 54 French
/// League Cup entrants.
///
/// Sets `+0x3e` = 54; allocates the list (`0x944e46` of 0x144 into `+0xa7`; out of memory, the box of line `0x146` and
/// −1). In order: the clubs of division [`0x9cf5d4`] that did not come (`+0x5b`, with competition) from [`0x9cf5d8`],
/// up to 16 in 2001 (`+0x40` = 0x7d1) and 14 in other years; the clubs of [`0x9cf5d4`] that came from [`0x9cf5d8`]
/// while the list has fewer than 16; then the Second division ([`0x9cf5d0`]) and the First ([`0x9cf5cc`]) while they
/// fit.
///
/// Returns 1 with the list full, otherwise 0.
pub(crate) unsafe fn french_league_cup_collect_entrants(this: Cup) -> (i32, i32) {
    this.set_team_count(0x36);
    let l = exe::crt_malloc(0x144);
    this.set_team_table((l as u32) as usize);
    if l == 0 {
        show_error_at(0x9ccb98, 0x146);
        return (-1, 0);
    }
    let mut n = 0i32;
    let all = || read_usize(G_CLUB_COUNT) as i32;
    let limit = if this.year() == 0x7d1 { 0x10 } else { 0xe };
    enter_clubs_pass(this, &mut n, all, true, |c, n| {
        comp_id_at(c, 0x57) == Some(read_usize(KEY_CLUB_COMP_FRENCH_NATIONAL)) && read_usize(c + club::LAST_DIVISION) != 0 && comp_id_at(c, 0x5b) != Some(read_usize(KEY_CLUB_COMP_FRENCH_CFA)) && n < limit
    });
    // the original tests the size before each club: the pass stops when the list reaches 16
    let mut i: i16 = 0;
    while (i as i32) < read_usize(G_CLUB_COUNT) as i32 && n * 6 < 0x60 {
        let c = eng_cc_cup_club_by_index(i);
        if comp_id_at(c, 0x57) == Some(read_usize(KEY_CLUB_COMP_FRENCH_NATIONAL)) && comp_id_at(c, 0x5b) == Some(read_usize(KEY_CLUB_COMP_FRENCH_CFA)) {
            add_entrant(this, &mut n, c);
            if n == this.team_count() as i32 {
                break;
            }
        }
        i = i.wrapping_add(1);
    }
    covered!("cqm_11 french league cup entrants");
    fra_cup_enter_division_clubs(this, &mut n, KEY_CLUB_COMP_FRENCH_SECOND_DIVISION); // cqm11: the French Second Division in the League Cup
    fra_cup_enter_division_clubs(this, &mut n, KEY_CLUB_COMP_FRENCH_FIRST_DIVISION); // cqm11: the French First Division in the League Cup
    ((n == this.team_count() as i32) as i32, n)
}

/// `FraSuper::select_teams()` (`fra_super_select_teams`, thiscall, ret 0, fra_super.cpp): picks the First Division champion and the
/// French Cup winner, or the First Division runner-up when they are the same club.
///
/// Sets +0x3e = 2 and allocates the list (`exe::crt_malloc` of 0xc at +0xa7; when out of memory, the error box for line 0xc4 and
/// −1). The First Division champion ([0x9cf5cc]; if missing, error box 0xcd and 0) and the French Cup winner
/// ([0x9cf70c]; if missing, 0xd6 and 0); if they are the same club, the second one becomes the First Division runner-up
/// (if missing, 0xe2 and 0).
///
/// Class and status 0 for both; returns 1.
pub(crate) unsafe fn french_super_cup_select_teams(this: Cup) -> (i32, i32) {
    this.set_team_count(2);
    let l = exe::crt_malloc(0xc);
    this.set_team_table((l as u32) as usize);
    if l == 0 {
        show_error_at(0x9ccc48, 0xc4);
        return (-1, 0);
    }
    let a = latest_placed_club(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION, 0); // cqm11: the French champion
    write_u32(l, a as u32);
    if a == 0 {
        show_error_at(0x9ccc48, 0xcd);
        return (0, 0);
    }
    let b = latest_placed_club(KEY_CLUB_COMP_FRENCH_CUP, 0);
    write_u32(l + 6, b as u32);
    if b == 0 {
        show_error_at(0x9ccc48, 0xd6);
        return (0, 0);
    }
    if a == b {
        covered!("cqm_11 french double");
        let b = latest_placed_club(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION, 1);
        write_u32(l + 6, b as u32);
        if b == 0 {
            show_error_at(0x9ccc48, 0xe2);
            return (0, 0);
        }
    }
    covered!("cqm_11 french super cup clubs");
    write_u8(l + 4, 0);
    write_u8(l + 5, 0);
    write_u8(l + cup_team_entry::SEED_LEVEL + 6, 0);
    write_u8(l + cup_team_entry::STATUS + 6, 0);
    (1, 2)
}

/// The season turnover of the Coupe de France: last season's entrant, round and tie tables freed, the season archived in the
/// statistics, the year moved on by one and the entrants, the round table and the tie tree rebuilt; finally the predicted positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`), whose eax it returns.
///
/// The cup turnover template (`start_new_cup_season`, checked instruction by instruction against the sisters): `cup::SEASON_CLOSED` = 0;
/// the team table (`cup::TEAM_TABLE`) and the round table (`cup::ROUND_TABLE`) freed (`exe::crt_free`) and zeroed; the
/// ties of each round (`cup::TIE_TABLES`, `cup::ROUND_COUNT` rounds) freed and zeroed, then the array; with statistics,
/// Comp_Stats::archive_season_and_reset (`exe::comp_stats_archive_season_and_reset`, thiscall(stats, 1), ret 4); the
/// year (`cup::YEAR`) up by one; `cup::CURRENT_ROUND` = 0 and `cup::RUN_BY_STAGES` = 0. Then, each with its own box
/// (fra_cup.cpp, lines 0x23a, 0x241 and 0x248) when it returns a negative value: the entrants (FraCup::collect_entrants at 0x5baa50, thiscall, ret 0), the round
/// table (virtual `comp_vtable::SET_UP_RULES`) and the tie tree (virtual `cup_vtable::MAP_FIXTURE_TREE`).
/// After a box the copy returns 0 (the original returns the box's eax; the turnover's caller does not read it).
/// Original: `FraCup::start_new_season` (0x5bae50, fra_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_cup_start_new_season(this: usize) -> u32 {
    start_new_cup_season(Cup(this), 0x5baa50, 0x9ccb28, [0x23a, 0x241, 0x248], 1, "mwf_1 Coupe de France rollover") // mwf1: the turnover of the Coupe de France
}

/// Comparer for `fra_cup_start_new_season`: only the original runs (it frees and rebuilds the cup); the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_fra_cup_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_FRA_CUP_START_NEW_SEASON);
    compare_cup_new_season("fra_cup_start_new_season", Cup(this), || o(this))
}

/// The constructor of the Coupe de France: with no entrant table of its own; type 1 (clubs of one nation), prize fund
/// of 1,000,000, 3 substitutes on the bench and 3 substitutions, discipline rule 12; on a new cup, in order: the 222
/// entrants (FraCup::collect_entrants, `fra_cup_collect_entrants`, 0x5baa50, thiscall, ret 0; the error box of line
/// 0x4c if it returns 0); the rounds (the cup's own virtual `comp_vtable::CREATE_SCHEDULE`, into `cup::ROUND_TABLE`);
/// the tie tree (Cup::map_fixture_tree, `map_fixture_tree`, 0x518790, thiscall, ret 0; the error box of line 0x5b if it
/// returns 0); the statistics at Comp +8 (the error box of line 0x62 without them); the final ranking (Cup::rank_teams,
/// `cup_rank_teams`, 0x5223a0, thiscall, ret 0, unchecked). Over the base Cup::Cup (`exe::new_cup`, thiscall, ret 0) it
/// writes the fixed fields in the original's order (the vtable 0x96a864, the competition record at Comp +4, `cup::YEAR`
/// and those of `COUPE_DE_FRANCE_CONSTRUCTOR_FIELDS`); if the saved state loads (Cup::load_from_disk 0x51fc00: push 1;
/// mov ecx, this -> thiscall, ret 4; returns ≠ 0) it returns this. Each step that fails shows its own error box
/// (`show_error_at`) and returns this. Returns this.
/// Original: `FraCup::FraCup` (0x5ba130, fra_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_fra_cup(this: usize, year: u32, record: usize) -> usize {
    construct_fra_cup_body(Cup(this), year, record) // cqu7: the Coupe de France
}

/// Comparer for `construct_fra_cup`: only the original runs (it allocates, draws and reads the save file), and the plan
/// is checked (`fra_cup_check_constructor_plan`).
pub(crate) unsafe extern "thiscall" fn compare_construct_fra_cup(this: usize, year: u32, record: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_FRA_CUP)(this, year, record);
    let error = fra_cup_check_constructor_plan(Cup(this), r, year, record, 0x96a864, &COUPE_DE_FRANCE_CONSTRUCTOR_FIELDS, true);
    SCOREBOARD.record(error.is_none(), || format!("construct_fra_cup({:#x}, {}, {:#x}): {}", this, year as u16, record, error.clone().unwrap_or_default()));
    r
}

/// The plan the comparer checks after the original constructor: the return value (this), the vtable, the competition
/// record (Comp +4) and `cup::YEAR`; on a new cup (`cup::STAGE_INDEX` = `stage_index::MAIN`), every fixed field the
/// constructor writes (offset, width, value) and the round table and statistics created. `None` = as planned.
pub(crate) unsafe fn fra_cup_check_constructor_plan(this: Cup, r: usize, year: u32, record: usize, vtable: usize, fields: &[(usize, u8, u32)], rounds: bool) -> Option<String> {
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

/// The body of `construct_fra_cup` (its arguments are what the mutation tests change).
pub(crate) unsafe fn construct_fra_cup_body(this: Cup, year: u32, record: usize) -> usize {
    exe::new_cup(this);
    write_u16(this.addr() + cup::YEAR, year as u16);
    write_usize(this.addr() + 4, record); // the competition record (Comp +4)
    write_usize(this.addr(), 0x96a864); // the vtable
    this.set_current_round(0);
    this.set_stage_index(stage_index::MAIN);
    write_i32(this.addr() + cup::CURRENT_STAGE, -1);
    this.set_stage_count(0);
    this.set_club_sides(1);
    this.set_substitutes_named(3);
    this.set_substitutions_allowed(3);
    this.set_discipline_index(discipline_rule::FRANCE);
    this.set_run_by_stages(0);
    let load: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(FN_CUP_LOAD_FROM_DISK); // Cup::load_from_disk
    if load(this.addr(), 1) != 0 {
        return this.addr();
    }
    covered!("cqu_7 coupe de france new");
    let collect_entrants: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_FRACUP_COLLECT_ENTRANTS); // FraCup::collect_entrants
    let r = collect_entrants(this.addr());
    if r == 0 {
        show_error_at(0x9ccb28, 0x4c);
        return this.addr();
    }
    this.set_prize_fund(0xf4240);
    fra_cup_create_rounds(this);
    let map_fixture_tree: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_CUP_MAP_FIXTURE_TREE); // Cup::map_fixture_tree
    let r = map_fixture_tree(this.addr());
    if r == 0 {
        show_error_at(0x9ccb28, 0x5b);
        return this.addr();
    }
    if !fra_cup_create_comp_stats(this) {
        show_error_at(0x9ccb28, 0x62);
        return this.addr();
    }
    let rank_teams: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_CUP_RANK_TEAMS); // Cup::rank_teams
    rank_teams(this.addr());
    this.addr()
}

/// Builds the cup's round table through its own virtual `comp_vtable::CREATE_SCHEDULE` (create_round_table(−1,
/// &`cup::ROUND_COUNT`, &`cup::STAGE_LABEL`, null): push 0; push &+0x3a; push &+0x3c; push −1; mov ecx, this ->
/// thiscall, ret 0x10) and stores it in `cup::ROUND_TABLE`.
pub(crate) unsafe fn fra_cup_create_rounds(this: Cup) {
    let f: unsafe extern "thiscall" fn(usize, u32, usize, usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let t = f(this.addr(), 0xffff_ffff, this.addr() + cup::ROUND_COUNT, this.addr() + cup::STAGE_LABEL, 0);
    this.set_round_table(t);
}

/// Creates the cup's statistics at Comp +8 (operator new `exe::crt_operator_new` of 0x5ce, cdecl, and
/// Comp_Stats::Comp_Stats `exe::new_comp_stats`: push this; mov ecx, new -> thiscall, ret 4; the original's SEH frame
/// covers only that new; 0 without memory). Returns whether they were created.
pub(crate) unsafe fn fra_cup_create_comp_stats(this: Cup) -> bool {
    let n = exe::crt_operator_new(0x5ce);
    let s = if n != 0 { exe::new_comp_stats(n, this) } else { 0 };
    write_usize(this.addr() + 8, s); // Comp +8: the Comp_Stats object
    s != 0
}

/// The fixed fields `construct_fra_cup` writes on a new cup, for the comparer: (offset, width, value).
pub(crate) const COUPE_DE_FRANCE_CONSTRUCTOR_FIELDS: [(usize, u8, u32); 10] = [(cup::PRIZE_FUND, 4, 0xf4240), (cup::STAGE_COUNT, 4, 0x0), (cup::CURRENT_STAGE, 4, 0xffffffff), (cup::CLUB_SIDES, 1, 0x1), (cup::STAGE_INDEX, 1, 0xff), (cup::SUBSTITUTES_NAMED, 1, 0x3), (cup::SUBSTITUTIONS_ALLOWED, 1, 0x3), (cup::DISCIPLINE_INDEX, 1, 0xc), (cup::CURRENT_ROUND, 1, 0x0), (cup::RUN_BY_STAGES, 1, 0x0)];

/// The rounds of the cups that share this virtual (the Coupe de France, the English League Cup, the German Cup, the
/// Scottish FA and League Cups, the Spanish Cup and the US Open Cup): a prize fund of 1,000,000 and the round table
/// (`set_up_prize_rounds`). Returns 1.
/// Original: `FraCup::set_up_rounds` (0x5bb000, fra_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_cup_set_up_rounds(this: usize) -> i32 {
    covered!("cx02_4 cup rounds with a 1,000,000 prize fund");
    set_up_prize_rounds(Cup(this), 1_000_000)
}

pub(crate) unsafe extern "thiscall" fn compare_fra_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_FRA_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("fra_cup_set_up_rounds", Cup(this), || o(this), || fra_cup_set_up_rounds(this))
}

/// Destroys the Coupe de France (`drop_national_cup`).
/// Original: `FraCup::~FraCup` (0x5ba320, fra_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_fra_cup(this: usize) {
    drop_national_cup(this, 0x96a864);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_fra_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_FRA_CUP)(this)
}

/// The scalar deleting destructor of the French Cup: `FraCup::~FraCup` (0x5ba320),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Original: `FraCup::scalar_deleting_destructor` (0x5ba300, fra_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_fra_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x5ba320)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_fra_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_FRA_CUP)(this, flags)
}

/// The French cups' bench rules for a fixture (the Coupe de France and the French League Cup): the final
/// (`fixture::ROUND_NAME` 0x96) names 5 substitutes, other rounds the cup's `SUBSTITUTES_NAMED` (& 0xf), into the low
/// nibble of the fixture's `SQUAD_RULES`; then the cup's `SUBSTITUTIONS_ALLOWED` (& 0xf) into the next nibble, the
/// other bits kept.
/// Original: `FraCup::set_fixture_substitutes` (0x5bb100, fra_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn fra_cup_set_fixture_substitutes(this: usize, fixture: usize) {
    let (cup, fixture) = (Cup(this), Fixture(fixture));
    if fixture.round_name() == 0x96 {
        covered!("cx02_6 french cup final bench");
        fixture.set_squad_rules((fixture.squad_rules() & 0xfff5) | 5);
    } else {
        fixture.set_squad_rules((fixture.squad_rules() & 0xfff0) | (cup.substitutes_named() & 0xf) as u16);
    }
    fixture.set_squad_rules((fixture.squad_rules() & 0xff0f) | ((cup.substitutions_allowed() & 0xf) as u16) << 4);
}

/// The club that gets home advantage in a Coupe de France tie because the other plays in a higher division, or 0.
/// Only clubs of the top French tiers count, by their division (`club::DIVISION`, a competition record): with `a` in
/// the First Division, `b` unless it plays in the First or Second Division (a `b` with no division counts as lower);
/// with `a` in the Second Division, `b` when its division's reputation is below the National's; with `a` in the
/// National, `b` when its division's reputation is below the CFA's; otherwise (or `a` with no division) 0.
/// Original: `FraCup::club_in_higher_division` (0x5bb030, fra_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn fra_cup_club_in_higher_division(_this: usize, a: usize, b: usize) -> usize {
    let (da, db) = (Club(a).division(), Club(b).division());
    if da.is_null() {
        return 0;
    }
    let id = read_u32(da.addr());
    let below = |key: usize| db.is_null() || db.reputation() < Competition(comp_record_of(key)).reputation();
    if id == read_u32(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION) {
        covered!("cx02_6 first division club");
        let top = !db.is_null() && (read_u32(db.addr()) == read_u32(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION) || read_u32(db.addr()) == read_u32(KEY_CLUB_COMP_FRENCH_SECOND_DIVISION));
        return if top { 0 } else { b };
    }
    if id == read_u32(KEY_CLUB_COMP_FRENCH_SECOND_DIVISION) {
        return if below(KEY_CLUB_COMP_FRENCH_NATIONAL) { b } else { 0 };
    }
    if id == read_u32(KEY_CLUB_COMP_FRENCH_NATIONAL) {
        return if below(KEY_CLUB_COMP_FRENCH_CFA) { b } else { 0 };
    }
    0
}

/// Comparer for `fra_cup_set_fixture_substitutes`: the fixture's `SQUAD_RULES` word side by side.
pub(crate) unsafe extern "thiscall" fn compare_fra_cup_set_fixture_substitutes(this: usize, fixture: usize) {
    let fixture = Fixture(fixture);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FRA_CUP_SET_FIXTURE_SUBSTITUTES);
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(fixture.addr() + fixture::SQUAD_RULES, 2)], || o(this, fixture.addr()), || fra_cup_set_fixture_substitutes(this, fixture.addr()));
    SCOREBOARD.record(same, || format!("fra_cup_set_fixture_substitutes({:#x}): original {:x?} rust {:x?}", fixture.addr(), mo, mr));
}
