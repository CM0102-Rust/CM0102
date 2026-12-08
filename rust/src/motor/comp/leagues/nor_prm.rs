use super::*;

/// The Norwegian turnover, led by the Tippeligaen: the promotion and relegation chain (with 1), the First and Second
/// Division clubs swapped (`nor_prm_swap_first_and_second_division_clubs` 0x792960) and the unnamed step 0x792b40
/// [inference: the Second Division groups regrouped], the Tippeligaen rebuilt for the next year, then the First
/// Division turnover, the predicted positions, the board expectations and the referee renewal.
///
/// `NorPrm::start_new_season()`: `top_division_turnover` with, before, virtual
/// `league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN`(1) and the direct calls 0x792960 and 0x792b40 (thiscall, ret 0);
/// the table `NorPrm::create_table` (0x7925e0) and the boxes of nor_prm.cpp (0xa6977c) at 0x212, 0x219, 0x21f, 0x226;
/// after, the Norwegian First Division's start_new_season (`KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION`, no null check).
/// Original: `NorPrm::start_new_season` (0x7927a0, nor_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nor_prm_start_new_season(this: usize) -> u32 {
    let this = League(this);
    top_division_turnover(this, || {
        covered!("mwe_14 norwegian turnover");
        promotion_relegation_chain(this, 1); // mwe14: the Norwegian chain
        call_on_league(0x792960, this); // mwe14: the Norwegian First and Second Division clubs swapped
        call_on_league(0x792b40, this);
    }, 0x7925e0, 0xa6977c, [0x212, 0x219, 0x21f, 0x226], || {
        bra_nat_first_call_virtual_no_args(comp_by_global(KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION), comp_vtable::START_NEW_SEASON);
    })
}

/// Comparer for `nor_prm_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_nor_prm_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_NOR_PRM_START_NEW_SEASON);
    compare_state_league_new_season("nor_prm_start_new_season", League(this), || o(this))
}

/// Builds the Norwegian Premier Division: discipline rule 21 (the Norwegian league one), the league only (no
/// play-off stage); with no saved state, the rules, the table, the fixtures, the order, the stats and the predicted
/// positions.
///
/// `NorPrm::NorPrm(year, record)`: the body of `construct_division_league` (checked instruction by instruction against
/// the French and Spanish constructors: only the vtable 0x96ded4, the discipline byte +0x50 = 0x15, the two calls and
/// the source and lines change): League::League (`exe::new_league`), the record (`league::COMPETITION`), the vtable,
/// the year (`.set_year()`, word) and the discipline rule; the saved state (`exe::league_load_from_temp_file`, push 1)
/// ends it. Otherwise stage index 0xff, current stage −1, no extra stages (`+0x2c` = 0, `+0xc` = 0), then
/// `NorPrm::set_up_rules` and `NorPrm::create_table` (direct calls, thiscall, ret 0), `exe::league_create_fixtures`,
/// `exe::league_sort_table`(0), the Comp_Stats (operator new of 0x5ce and `exe::new_comp_stats`) into `+8` and
/// `exe::league_set_predicted_positions`; each step that fails shows the box of its line (nor_prm.cpp 0x45, 0x4c, 0x53,
/// 0x5c, 0x63) and returns. Returns this.
/// Original: `NorPrm::NorPrm` (0x791500, nor_prm.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_nor_prm(this: usize, year: u32, record: usize) -> usize {
    covered!("mwe_1 norwegian premier division");
    construct_division_league(League(this), year, record, &NORWEGIAN_PREMIER_DIVISION)
}

/// Comparer for `construct_nor_prm`: only the original runs (it allocates the league), then the fields
/// (`compare_division_league_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_nor_prm(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_NOR_PRM);
    compare_division_league_ctor("construct_nor_prm", League(this), year, record, &NORWEGIAN_PREMIER_DIVISION, || o(this, year, record))
}

/// Sets up the rules of the Norwegian Premier Division (14 clubs): two legs, 3 points for a win; nobody goes up, the
/// 12th goes to the relegation play-off and the bottom 2 go down to the First Division; 7 substitutes and 3
/// substitutions.
///
/// `NorPrm::set_up_rules()`: the writes of `norwegian_premier_rules` (legs, points, category, flags, tie-breaks 1, 2,
/// 3, the bands 0 / 0 / 1 / 2, no division above, the First Division below, substitutions, squad flags 2 and
/// substitutes) and the main-stage round table (virtual `comp_vtable::CREATE_SCHEDULE`: push 0; push &+0x3a; push
/// &+0xa9; push −1; mov ecx -> thiscall, ret 0x10) into `league::ROUND_DATES`. Returns 1.
/// Original: `NorPrm::set_up_rules` (0x792700, nor_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nor_prm_set_up_rules(this: usize) -> u32 {
    covered!("mwe_3 norwegian premier rules");
    eng_prm_apply_league_rules(League(this), &norwegian_premier_rules())
}

/// Comparer for `nor_prm_set_up_rules`: the dry run of `eng_prm_compare_league_rules` (the original builds the round
/// table; the copy writes the rules only).
pub(crate) unsafe extern "thiscall" fn compare_nor_prm_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_NOR_PRM_SET_UP_RULES);
    eng_prm_compare_league_rules("nor_prm_set_up_rules", League(this), norwegian_premier_rules(), || o(this), || nor_prm_set_up_rules(this))
}

/// Creates the Norwegian Premier Division table: 14 clubs, those of the division in database order; the prize fund
/// by a share of 50,000 per place; no TV money.
///
/// `NorPrm::create_table()`: the body of `eng_prm_fill_league_table` (checked instruction by instruction):
/// `.set_club_count()` = 14, the table (`exe::crt_malloc` of 14 × 0x3b; out of memory: the box of nor_prm.cpp
/// (0xa6977c) line 0x1a7 and 0); the clubs whose division (`club::DIVISION`) has the id of
/// `KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION`, in database order, each into the next row (`exe::league_init_table_row`:
/// push 0; push 0; push club; push row -> thiscall, ret 0x10) until full; not full: 0. Full: the prize fund
/// (`exe::league_calc_prize_fund`, push 50,000), `.set_prize_mode()` = 1 and 1.
/// Original: `NorPrm::create_table` (0x7925e0, nor_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn nor_prm_create_table(this: usize) -> u32 {
    covered!("mwe_6 tippeligaen table");
    eng_prm_fill_league_table(League(this), 0xe, 0xa6977c, 0x1a7, KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION, 0xc350, || ()) // mwe6: the Tippeligaen prize share
}

/// Comparer for `nor_prm_create_table`: only the original runs (it allocates the table), against the plan of
/// `eng_prm_compare_league_table` (the division's clubs in database order, the count, the return value and the prize
/// fund).
pub(crate) unsafe extern "thiscall" fn compare_nor_prm_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_NOR_PRM_CREATE_TABLE);
    eng_prm_compare_league_table("nor_prm_create_table", League(this), 0xe, KEY_CLUB_COMP_NORWEGIAN_PREMIER_DIVISION, 0xc350, || o(this))
}

/// The rule writes of the Norwegian Premier Division (Tippeligaen, 14 clubs), in the original's order.
///
/// Two legs (`league::LEGS`), 3 points for a win and 1 for a draw, league matches (category 2), no match rule flags
/// and no round draw rules, club sides; tie-breaks goal difference, goals for and code 3; nobody goes up (no division
/// above: −1), no promotion play-off, 1 club to the relegation play-off against the First Division (the 12th) and 2
/// relegated directly; the First Division below; 3 substitutions, the squad flags 2 and 7 substitutes named.
pub(crate) unsafe fn norwegian_premier_rules() -> Vec<(usize, u8, u32)> {
    let mut v = vec![(league::LEGS, 2, 2), (league::WIN_POINTS, 1, 3), (league::DRAW_POINTS, 1, 1), (league::MATCH_CATEGORY, 1, 2), (league::MATCH_RULES, 2, 0), (league::ROUND_DRAW_RULES, 2, 0), (league::CLUB_SIDES, 1, 1)];
    v.extend_from_slice(&[(league::TIEBREAKS, 1, 1), (league::TIEBREAKS + 1, 1, 2), (league::TIEBREAKS + 2, 1, 3)]);
    v.extend_from_slice(&[(league::PROMOTED_COUNT, 1, 0), (league::PROMOTION_PLAYOFF_COUNT, 1, 0)]);
    v.push((league::RELEGATION_PLAYOFF_COUNT, 1, 1)); // mwe3: the Norwegian Premier relegation play-off place
    v.push((league::RELEGATED_COUNT, 1, 2)); // mwe3: the Norwegian Premier relegates 2
    v.extend_from_slice(&[(league::UPPER_DIVISION_ID, 4, 0xffff_ffff), (league::SUBSTITUTIONS_ALLOWED, 1, 3), (league::SQUAD_FLAGS, 1, 2)]);
    v.extend_from_slice(&[(league::LOWER_DIVISION_ID, 4, read_usize(KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION) as u32), (league::SUBSTITUTES_NAMED, 1, 7)]);
    v
}

/// The Norwegian Premier Division in the common division constructor: its vtable, discipline rule 21 (the Norwegian
/// league one), its rules (`nor_prm_set_up_rules`, 0x792700) and table (`nor_prm_create_table`, 0x7925e0), source
/// nor_prm.cpp (0xa6977c) and the box lines 0x45, 0x4c, 0x53, 0x5c, 0x63.
pub(crate) const NORWEGIAN_PREMIER_DIVISION: LeagueDivision = LeagueDivision {
    vtabela: 0x96ded4,
    discipline: discipline_rule::NORWAY_LEAGUE, // mwe1: the Norwegian league discipline rule
    rules: 0x792700,
    table: 0x7925e0,
    file: 0xa6977c,
    rows: [0x45, 0x4c, 0x53, 0x5c, 0x63],
    low: false,
};

/// Destroys the Norwegian Premier Division: the table, the round dates and the statistics (no stages), then
/// League::~League (`drop_plain_league` with the vtable 0x96ded4).
/// Original: `NorPrm::~NorPrm` (0x791730, nor_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_nor_prm(this: usize) {
    drop_plain_league((League(this)).addr(), 0x96ded4);
}

/// The scalar deleting destructor of the Norwegian Premier Division (`delete_through`).
/// Original: `NorPrm::scalar_deleting_destructor` (0x791710, nor_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_nor_prm(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x791730)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_nor_prm(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_NOR_PRM)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_nor_prm(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_NOR_PRM)(this, flags)
}

/// The Norwegian Premier Division schedule: only stage −1 (the byte; otherwise 0 with nothing written), 26 rounds from
/// April to October, with one set of dates in even years and another in odd ones (the signed year's remainder by 2).
///
/// Defect of the original: in odd years round 0's first match slot is written twice, the fixed match (5, 1, 1) and then
/// the terminator over it, so that round keeps no fixed match.
/// Original: `NorPrm::create_schedule` (0x7917c0, nor_prm.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn nor_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    if stage as u8 != 0xff {
        return 0;
    }
    let this = League(this);
    let odd = this.year() as i32 % 2 != 0;
    let (start, end): (&[NorwayRound], &[NorwayRound]) = if odd {
        (&NORWEGIAN_PREMIER_ODD_START, &NORWEGIAN_PREMIER_ODD_END)
    } else {
        (&NORWEGIAN_PREMIER_EVEN_START, &NORWEGIAN_PREMIER_EVEN_END) // cx12_13: the even years
    };
    covered!("cx12_13 norwegian premier schedule");
    norway_league_schedule(this, 0x1a, rounds, extra, out, start, end, 0xa6977c, 0xa0).0
}

/// Comparer for `nor_prm_create_schedule`: side by side over the outputs and the written table (`compare_c1_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_nor_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_NOR_PRM_CREATE_SCHEDULE);
    compare_c1_schedule("nor_prm_create_schedule", stage, rounds, extra, out, || o(this, stage, rounds, extra, out), |r, e, l| nor_prm_create_schedule(this, stage, r, e, l))
}

/// The Norwegian Premier Division's first rounds in odd years.
pub(crate) const NORWEGIAN_PREMIER_ODD_START: [NorwayRound; 2] = [
    (12, 3, 0, 6, 1, &[(0, 5, 1, 1), (0, -1, -1, -1)]), // 12 apr
    (19, 3, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 19 apr
];

/// The Norwegian Premier Division's rounds after mid-May in odd years.
pub(crate) const NORWEGIAN_PREMIER_ODD_END: [NorwayRound; 18] = [
    (24, 4, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 24 may
    (31, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 31 may
    (14, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 14 jun
    (17, 5, 0, 2, 2, &[(0, -1, -1, -1)]), // 17 jun
    (21, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 21 jun
    (28, 5, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 28 jun
    (5, 6, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 5 jul
    (12, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 12 jul
    (26, 6, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 26 jul
    (2, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 2 aug
    (9, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 9 aug
    (23, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 23 aug
    (30, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 30 aug
    (13, 8, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 13 sep
    (20, 8, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 20 sep
    (27, 8, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 27 sep
    (4, 9, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 4 oct
    (18, 9, 0, 6, 1, &[(0, -1, -1, -1)]), // 18 oct
];

/// The Norwegian Premier Division's first rounds in even years.
pub(crate) const NORWEGIAN_PREMIER_EVEN_START: [NorwayRound; 5] = [
    (5, 3, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 5 apr
    (8, 3, 0, 2, 2, &[(0, -1, -1, -1)]), // 8 apr
    (12, 3, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 12 apr
    (15, 3, 0, 2, 2, &[(0, -1, -1, -1)]), // 15 apr
    (19, 3, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 19 apr
];

/// The Norwegian Premier Division's rounds after mid-May in even years.
pub(crate) const NORWEGIAN_PREMIER_EVEN_END: [NorwayRound; 15] = [
    (24, 4, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 24 may
    (31, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 31 may
    (26, 6, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 26 jul
    (29, 6, 0, 2, 2, &[(0, -1, -1, -1)]), // 29 jul
    (2, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 2 aug
    (5, 7, 0, 2, 2, &[(0, -1, -1, -1)]), // 5 aug
    (9, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 9 aug
    (23, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 23 aug
    (30, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 30 aug
    (13, 8, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 13 sep
    (20, 8, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 20 sep
    (27, 8, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 27 sep
    (30, 8, 0, 2, 2, &[(0, -1, -1, -1)]), // 30 sep
    (4, 9, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 4 oct
    (18, 9, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 18 oct
];

/// The club's progress codes in the Norwegian Premier Division (`premier_play_off_progress`): code 12 (the play-off
/// place) becomes 11 as the best and 14 as the worst.
/// Original: `NorPrm::set_club_progress` (0x792d40, nor_prm.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn nor_prm_set_club_progress(this: usize, club: usize, _stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx12_12 norwegian premier progress");
    premier_play_off_progress(this, club, current, best, worst, 0xc, 0xb, 0xe) // cx12_12: the play-off place
}

/// Promotes four Norwegian Second Division clubs and relegates the First Division's bottom clubs, at the turnover.
///
/// A list of `G_CLUB_COUNT` pointers (`exe::crt_malloc`; out of memory, the error box at line 0x24b of nor_prm.cpp) gets,
/// in club table order, every club with a division and a nation whose division is one of the eight Second Division
/// groups and whose nation is Norway (`KEY_NATION_NORWAY`). With at least one, the list is sorted and shuffled
/// (`exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 4)) and its first four go to the First Division
/// (`exe::league_move_club_to_division`(this, club, the First Division's record, 1)); then every row of the First
/// Division's table with status 3 (relegated) goes to Group 1 (`exe::league_relegate_club_to_division`(this, club,
/// Group 1's record, 1)). The list is freed.
///
/// Defect of the original: with fewer than four candidates, the move reads list entries never written (the rest of the
/// allocation).
/// Original: `nor_prm_swap_first_and_second_division_clubs` (0x792960, nor_prm.cpp, called with ecx = the Premier
/// Division object and no arguments, ret 0).
pub(crate) unsafe extern "thiscall" fn nor_prm_swap_first_and_second_division_clubs(this: usize) {
    let first = League(comp_object_of_key(KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION));
    let list = exe::crt_malloc(read_u32(G_CLUB_COUNT).wrapping_mul(4));
    if list == 0 {
        return show_error_at(0xa6977c, 0x24b);
    }
    let mut n = 0u32;
    let mut k = 0i32;
    while k < read_i32(G_CLUB_COUNT) {
        let club = club_at(k as isize);
        let (division, nation) = (club.division().addr(), club.nation().addr());
        if division != 0 && nation != 0 && is_norwegian_second_division(read_u32(division)) && read_u32(nation) == read_u32(KEY_NATION_NORWAY) {
            write_usize(list + n as usize * 4, club.addr());
            n += 1;
        }
        k += 1;
    }
    if n as u16 != 0 {
        covered!("cx12_12 norwegian second division promotion");
        exe::comp_util_sort_and_shuffle_top_clubs(list, n, 4);
        for j in 0..4 { // cx12_12: four clubs go up
            exe::league_move_club_to_division(this, read_usize(list + j * 4), comp_record_of_key(KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION), 1);
        }
        let mut row = 0i32;
        while row < first.club_count() as i32 {
            let r = LeagueTableRow(exe::league_get_table_row(first, row));
            if r.status() == 3 {
                exe::league_relegate_club_to_division(this, r.club() as usize, comp_record_of_key(NORWEGIAN_SECOND_DIVISION_GROUPS[0]), 1);
            }
            row += 1;
        }
    }
    exe::crt_free(list);
}

/// Regroups the Norwegian Second Division at the turnover: its clubs (`norwegian_second_division_clubs`, up to 96,
/// sorted by their city's latitude) go to the eight groups in blocks of twelve (`norwegian_second_division_group`), each
/// club's `club::DIVISION` set to its group's competition record.
/// Original: `nor_prm_regroup_second_division_clubs` (0x792b40, nor_prm.cpp, called with ecx = the Premier Division
/// object and no arguments, ret 0).
pub(crate) unsafe extern "thiscall" fn nor_prm_regroup_second_division_clubs(_this: usize) {
    let (list, n) = norwegian_second_division_clubs();
    covered!("cx12_12 norwegian second division regrouping");
    for k in 0..n as i16 {
        Club(list[k as usize]).set_division(Competition(comp_record_of_key(norwegian_second_division_group(k)))); // cx12_12: by latitude
    }
}

/// Comparer for `nor_prm_set_club_progress`: side by side on the 3 bytes of the club's entry (`compare_c1_club_progress`).
pub(crate) unsafe extern "thiscall" fn compare_nor_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_NOR_PRM_SET_CLUB_PROGRESS);
    compare_c1_club_progress("nor_prm_set_club_progress", this, club, || o(this, club, stage, current, best, worst), || nor_prm_set_club_progress(this, club, stage, current, best, worst))
}

/// Comparer for `nor_prm_swap_first_and_second_division_clubs`: only the original (it moves clubs after a shuffle).
pub(crate) unsafe extern "thiscall" fn compare_nor_prm_swap_first_and_second_division_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_NOR_PRM_SWAP_FIRST_AND_SECOND_DIVISION_CLUBS)(this)
}

/// Comparer for `nor_prm_regroup_second_division_clubs`: only the original (it moves the clubs); the plan, made before
/// (the same sorted list), must match every club's new division.
pub(crate) unsafe extern "thiscall" fn compare_nor_prm_regroup_second_division_clubs(this: usize) {
    let (list, n) = norwegian_second_division_clubs();
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_NOR_PRM_REGROUP_SECOND_DIVISION_CLUBS)(this);
    let wrong: Vec<(usize, usize)> = (0..n.max(0) as i16)
        .filter(|&k| Club(list[k as usize]).division().addr() != comp_record_of_key(norwegian_second_division_group(k)))
        .map(|k| (list[k as usize], Club(list[k as usize]).division().addr())).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("nor_prm_regroup_second_division_clubs: {} clubs, (club, division) out of plan {:x?}", n, wrong));
}

/// Whether a division id is one of the eight Second Division groups.
pub(crate) unsafe fn is_norwegian_second_division(id: u32) -> bool {
    NORWEGIAN_SECOND_DIVISION_GROUPS.iter().any(|&k| read_u32(k) == id)
}

/// The Second Division group of the k-th club from the north: blocks of twelve, Group 1 for the first twelve and so on,
/// Group 8 for the 85th on.
pub(crate) fn norwegian_second_division_group(k: i16) -> usize {
    NORWEGIAN_SECOND_DIVISION_GROUPS[(k / 12).clamp(0, 7) as usize]
}

/// The Norwegian Second Division clubs, in club table order (the index a word compared with `G_CLUB_COUNT`, re-read
/// each turn; nothing when the count is not positive), whose `club::DIVISION` is one of the eight group records, up to
/// 96 (the count a signed byte), sorted by their city's latitude (`exe::crt_qsort` with the comparer 0x53fd40).
pub(crate) unsafe fn norwegian_second_division_clubs() -> ([usize; 0x60], i8) {
    let records = NORWEGIAN_SECOND_DIVISION_GROUPS.map(|k| comp_record_of_key(k));
    let mut list = [0usize; 0x60];
    let mut n = 0i8;
    if read_i32(G_CLUB_COUNT) > 0 {
        let mut k = 0i16;
        while n < 0x60 {
            let club = club_at(k as isize);
            if records.contains(&club.division().addr()) {
                list[n as usize] = club.addr();
                n += 1;
            }
            k = k.wrapping_add(1);
            if k as i32 >= read_i32(G_CLUB_COUNT) {
                break;
            }
        }
    }
    exe::crt_qsort(list.as_mut_ptr() as usize, n as i32 as u32, 4, 0x53fd40usize);
    (list, n)
}

/// The eight groups of the Norwegian Second Division, by key.
pub(crate) const NORWEGIAN_SECOND_DIVISION_GROUPS: [usize; 8] = [0x9cf6c4, 0x9cf6c8, 0x9cf6cc, 0x9cf6d0, 0x9cf6d4, 0x9cf6d8, 0x9cf6dc, 0x9cf6e0];
