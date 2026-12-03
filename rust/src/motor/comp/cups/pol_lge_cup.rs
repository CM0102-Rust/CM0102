use super::*;

/// Rule: the Polish League Cup takes 36 clubs in 2001 and 34 afterwards, all class 0: the Second Division clubs that
/// came up from below (or have no last division), then the other Second Division clubs, then the First Division clubs
/// placed below 7th last season, then those placed up to 7th, each in database order until the list is full; returns
/// 1 when it is full.
///
/// `team_count` = 36 when the cup's year (+0x40) is 2001, else 34; the list (`exe::crt_malloc` of 6 × team_count; out
/// of memory: the box of pol_lge_cup.cpp at line 0x168 and −1). Four passes over the clubs (a 16-bit index up to
/// [`G_CLUB_COUNT`]), each adding at the next entry while the count is below `team_count`: division id of
/// `KEY_CLUB_COMP_POLISH_SECOND_DIVISION` with no `club::LAST_DIVISION` or one whose id is neither the First nor the
/// Second Division's; the same division with a last division that is one of them; division id of
/// `KEY_CLUB_COMP_POLISH_FIRST_DIVISION` with `club::LAST_POSITION` (a signed byte) above 7; and at most 7. Class and
/// status 0. Returns count == `team_count`.
/// Original: `PolLgeCup::collect_entrants` (0x7cad30, pol_lge_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_lge_cup_collect_entrants(this: usize) -> i32 {
    let this = Cup(this);
    let mut k = 0i32;
    this.set_team_count(if read_i16(this.addr() + cup::YEAR) == 0x7d1 { 0x24 } else { 0x22 });
    let l = exe::crt_malloc((this.team_count() as i32 * 6) as u32);
    this.set_team_table(l);
    if l == 0 {
        show_error_at(0xa785d4, 0x168);
        return -1;
    }
    covered!("mwd_30 polish league cup entrants");
    for pass in 0..4 {
        let mut club = read_usize(G_CLUB_TABLE);
        let mut i = 0i16;
        while (i as i32) < read_usize(G_CLUB_COUNT) as i32 {
            let d = read_usize(club + club::DIVISION);
            let fits = if pass < 2 {
                d != 0 && read_usize(d) == read_usize(KEY_CLUB_COMP_POLISH_SECOND_DIVISION) && k < this.team_count() as i32 && {
                    let last = read_usize(club + club::LAST_DIVISION);
                    let upper = last != 0 && (read_usize(last) == read_usize(KEY_CLUB_COMP_POLISH_FIRST_DIVISION) || read_usize(last) == read_usize(KEY_CLUB_COMP_POLISH_SECOND_DIVISION));
                    if pass == 0 { !upper } else { upper }
                }
            } else {
                d != 0 && read_usize(d) == read_usize(KEY_CLUB_COMP_POLISH_FIRST_DIVISION) && k < this.team_count() as i32 && {
                    let pos = read_i8(club + club::LAST_POSITION);
                    if pass == 2 { pos > 7 } else { pos < 8 } // mwd30: the First Division, the lower half first
                }
            };
            if fits {
                set_cup_entry(this, k as usize, club, 0);
                k += 1;
            }
            i = i.wrapping_add(1);
            club = club.wrapping_add(club::SIZE);
        }
    }
    (k == this.team_count() as i32) as i32
}

/// Comparer for `pol_lge_cup_collect_entrants` (side by side, every entry compared).
pub(crate) unsafe extern "thiscall" fn compare_pol_lge_cup_collect_entrants(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_POL_LGE_CUP_COLLECT_ENTRANTS);
    compare_entrants_with_seeds("pol_lge_cup_collect_entrants", Cup(this), || o(this), || pol_lge_cup_collect_entrants(this), |_| true)
}

/// Rule: the Polish League Cup at career creation: discipline rule 0x1f and, with no saved state, its entrants, a
/// 400,000 prize fund, the rounds (7 substitutes and 3 substitutions set after them), the fixture tree, the statistics
/// and the predicted positions (`construct_east_nation_cup`).
/// Original: `PolLgeCup::PolLgeCup` (0x7ca4e0, pol_lge_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_pol_lge_cup(this: usize, year: u32, record: usize) -> usize {
    construct_east_nation_cup(Cup(this), year, record, &POLISH_LEAGUE_CUP, "mwd_18 polish league cup new")
}

/// Comparer for `construct_pol_lge_cup`.
pub(crate) unsafe extern "thiscall" fn compare_construct_pol_lge_cup(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_POL_LGE_CUP);
    compare_east_nation_cup_ctor("construct_pol_lge_cup", Cup(this), year, record, &POLISH_LEAGUE_CUP, || o(this, year, record))
}

/// Rule: the Polish League Cup season turnover, as the Croatian Cup's, with its entrants (`PolLgeCup::collect_entrants`
/// 0x7cad30; lines 0x1f3, 0x1fa, 0x201 of pol_lge_cup.cpp).
/// Original: `PolLgeCup::start_new_season` (0x7cafe0, pol_lge_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_lge_cup_start_new_season(this: usize) -> u32 {
    start_new_cup_season(Cup(this), 0x7cad30, 0xa785d4, [0x1f3, 0x1fa, 0x201], 1, "mwd_9 polish league cup turnover")
}

/// Comparer for `pol_lge_cup_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_pol_lge_cup_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POL_LGE_CUP_START_NEW_SEASON);
    compare_cup_new_season("pol_lge_cup_start_new_season", Cup(this), || o(this))
}

/// The Polish League Cup: discipline rule 0x1f, 400,000 prize fund, the substitutes written after the round table.
pub(crate) const POLISH_LEAGUE_CUP: EastNationCup = EastNationCup {
    vtable: 0x96e414,
    discipline: 0x1f,
    entrants: 0x7cad30,
    prize: Some(0x61a80),
    late_substitutes: true,
    stage_vector: false,
    rank: true,
    file: 0xa785d4,
    rows: [0x3b, 0x4a, 0x51],
};

/// Destroys the Polish League Cup (`drop_national_cup`).
/// Original: `PolLgeCup::~PolLgeCup` (0x7ca6d0, pol_lge_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_pol_lge_cup(this: usize) {
    drop_national_cup(this, 0x96e414);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_pol_lge_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_POL_LGE_CUP)(this)
}

/// The scalar deleting destructor of the Polish League Cup: `PolLgeCup::~PolLgeCup` and, with bit 0 of `flags`, the object (`delete_through`).
/// Original: `PolLgeCup::scalar_deleting_destructor` (0x7ca6b0, pol_lge_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_pol_lge_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x7ca6d0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_pol_lge_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_POL_LGE_CUP)(this, flags)
}

/// The rounds of the Polish League Cup: a prize fund of 400,000 and the round table (`set_up_prize_rounds`), then 7
/// substitutes named and 3 substitutions allowed. Returns 1.
/// Original: `PolLgeCup::set_up_rounds` (0x7cb190, pol_lge_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pol_lge_cup_set_up_rounds(this: usize) -> i32 {
    let cup = Cup(this);
    let r = set_up_prize_rounds(cup, 400_000);
    covered!("cx03_6 polish league cup rounds");
    cup.set_substitutes_named(7);
    cup.set_substitutions_allowed(3);
    r
}

/// rule: the Polish League Cup has six two-legged rounds, all played on weekday 2: two rounds of 18 clubs in July (19/7
/// with all 18, 26/7 with 9 new ones), the round of 16 on 30/8 (7 new ones), the quarter-finals on 21/2, the
/// semi-finals on 21/3 and the final on 9/5 of the next year; in 2001 an opening round of 4 clubs on 12/7 comes first
/// and the first round has 16 new clubs; prizes from 4,000/2,000 per tie in the opening round to 120,000/60,000 in the
/// final; category 4 up to the round of 16, 6 after.
///
/// Outside stage −1 (the byte), 0; at −1 (`fra_super_create_single_stage_round_table`): `out` (if requested) = 0, the
/// rounds = 6, or 7 when the cup year (`cup::YEAR`) is 2001, the extra = 0, the table (`exe::crt_malloc` of 0x68 per
/// round; out of memory, the box of line 0x9c of pol_lge_cup.cpp and 0) with the rounds of
/// `POLISH_LEAGUE_CUP_2001_ROUNDS` or `POLISH_LEAGUE_CUP_ROUNDS`; then the first match day of the 26/7 round (index
/// rounds − 5: `exe::cup_set_round_match_day`(table, round, slot 0, any weekday, time and code, venue 0), cdecl). The
/// original writes each round's fields after its dates and patches the code and the new-club counts of the earlier
/// round while building the next one: the same bytes in the end.
/// Original: `PolLgeCup::create_round_table` (0x7ca7a0, pol_lge_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn pol_lge_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let cup = Cup(this);
    let table: &[FraSuperCupRound] = if cup.year() == 2001 { &POLISH_LEAGUE_CUP_2001_ROUNDS } else { &POLISH_LEAGUE_CUP_ROUNDS };
    let t = fra_super_create_single_stage_round_table(cup, stage, rounds, extra, out, table, 0xa785d4, 0x9c, "cx03_6 polish league cup round table", |_| {});
    if t != 0 {
        exe::cup_set_round_match_day(t, table.len() as i32 - 5, 0, -1, -1, -1, 0); // cx03_6: the round of 16's match day
    }
    t
}

pub(crate) unsafe extern "thiscall" fn compare_pol_lge_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_POL_LGE_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("pol_lge_cup_set_up_rounds", Cup(this), || o(this), || pol_lge_cup_set_up_rounds(this))
}

/// Comparer for `pol_lge_cup_create_round_table` (side by side, the written rounds compared).
pub(crate) unsafe extern "thiscall" fn compare_pol_lge_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_POL_LGE_CUP_CREATE_ROUND_TABLE);
    compare_cup_round_table("pol_lge_cup_create_round_table", stage, rounds, extra, out, || o(this, stage, rounds, extra, out), |r, e, s| pol_lge_cup_create_round_table(this, stage, r, e, s))
}

/// The Polish League Cup of 2001: an opening round of 4 clubs, then the six rounds of the other years shifted by one.
pub(crate) const POLISH_LEAGUE_CUP_2001_ROUNDS: [FraSuperCupRound; 7] = [
    cql12r((5, 6, 0, 2), (0xc, 6, 0, 2, 2, 0), 0xa, (0, 0, 1), 4, (4, 2, 4, 0), (0, 2, 3), (0, 0xfa0, 0x7d0)),
    cql12r((0x10, 6, 0, 6), (0x13, 6, 0, 2, 2, 0), 0x14, (0, 0, 1), 4, (0x12, 9, 0x10, 4), (0, 2, 3), (0, 0x1770, 0xbb8)),
    cql12r((0x17, 6, 0, 6), (0x1a, 6, 0, 2, 2, 0), 0x1e, (0, 0, 1), 4, (0x12, 9, 9, 0x14), (0, 2, 7), (0, 0x2710, 0x1388)),
    cql12r((6, 7, 0, 6), (0x1e, 7, 0, 2, 2, 0), 0x28, (0, 0, 1), 4, (0x10, 8, 7, 0x1d), (0, 2, 7), (0, 0xafc8, 0x61a8)),
    cql12r((0xa, 8, 0, 6), (0x15, 1, 1, 2, 2, 0), 0x78, (0, 0, 1), 6, (8, 4, 0, 0), (0, 2, 7), (0, 0xd6d8, 0x7530)),
    cql12r((4, 2, 1, 6), (0x15, 2, 1, 2, 2, 0), 0x82, (0, 0, 1), 6, (4, 2, 0, 0), (0, 2, 0xe), (0, 0xfde8, 0x88b8)),
    cql12r((5, 3, 1, 3), (9, 4, 1, 2, 2, 0), 0x96, (0, 0, 1), 6, (2, 1, 0, 0), (0, 2, 8), (0, 0x1d4c0, 0xea60)),
];

/// The Polish League Cup of the other years: six two-legged rounds from June to April.
pub(crate) const POLISH_LEAGUE_CUP_ROUNDS: [FraSuperCupRound; 6] = [
    cql12r((0x10, 6, 0, 6), (0x13, 6, 0, 2, 2, 0), 0xa, (0, 0, 1), 4, (0x12, 9, 0x12, 0), (0, 2, 3), (0, 0x1770, 0xbb8)),
    cql12r((0x17, 6, 0, 6), (0x1a, 6, 0, 2, 2, 0), 0x14, (0, 0, 1), 4, (0x12, 9, 9, 0x12), (0, 2, 7), (0, 0x2710, 0x1388)),
    cql12r((6, 7, 0, 6), (0x1e, 7, 0, 2, 2, 0), 0x1e, (0, 0, 1), 4, (0x10, 8, 7, 0x1b), (0, 2, 7), (0, 0xafc8, 0x61a8)),
    cql12r((0xa, 8, 0, 6), (0x15, 1, 1, 2, 2, 0), 0x78, (0, 0, 1), 6, (8, 4, 0, 0), (0, 2, 7), (0, 0xd6d8, 0x7530)),
    cql12r((4, 2, 1, 6), (0x15, 2, 1, 2, 2, 0), 0x82, (0, 0, 1), 6, (4, 2, 0, 0), (0, 2, 0xe), (0, 0xfde8, 0x88b8)),
    cql12r((5, 3, 1, 3), (9, 4, 1, 2, 2, 0), 0x96, (0, 0, 1), 6, (2, 1, 0, 0), (0, 2, 8), (0, 0x1d4c0, 0xea60)),
];
