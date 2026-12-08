use super::*;

/// Destroys the Portuguese Second Division B (`drop_stats_league` with the vtable 0x96e858).
/// Original: `PorSecondB::~PorSecondB` (0x7d1b80, por_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_por_second_b(this: usize) {
    drop_stats_league(this, 0x96e858);
}

/// The scalar deleting destructor of the Portuguese Second Division B (`delete_through`).
/// Original: `PorSecondB::scalar_deleting_destructor` (0x7d1b60, por_second_b.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_por_second_b(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x7d1b80)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_por_second_b(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_POR_SECOND_B)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_por_second_b(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_POR_SECOND_B)(this, flags)
}

/// Rule: the Portuguese Segunda B is a league of the game's year under the Portuguese discipline rules, in three
/// zones (North in its own table, Central and South as stages); with nothing saved, its rules, North table, order,
/// statistics, fixtures, the two zone stages and the predicted positions are made.
///
/// `construct_divided_league` with `SEGUNDA_B` (the original pushes the zone index with the statistics pointer's high
/// bytes; the zone routine reads the byte for its stage slot, but passes the whole dword to virtual
/// `comp_vtable::CREATE_SCHEDULE`, which reads the byte too).
/// Original: `PorSecondB::PorSecondB` (0x7d1920, por_second_b.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_por_second_b(this: usize, year: u32, record: usize) -> usize {
    covered!("rx10_7 new segunda b");
    construct_divided_league(this, year, record, &SEGUNDA_B)
}

/// Comparer for `construct_por_second_b` (`compare_divided_league_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_por_second_b(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_POR_SECOND_B);
    compare_divided_league_ctor("construct_por_second_b", this, year, record, &SEGUNDA_B, || o(this, year, record))
}

/// Rule: the Segunda B is played home and away, 3 points a win and 1 a draw; each zone's champion goes up to the Liga
/// de Honra and four go down, with no league below; 7 substitutes named and 3 used.
///
/// The fields of `segunda_b_rules`, then the round table (virtual `comp_vtable::CREATE_SCHEDULE`(−1,
/// &`league::ROUND_COUNT`, &`league::STAGE_ID`, 0)) in `league::ROUND_DATES` (`eng_prm_apply_league_rules`). Returns 1.
/// Original: `PorSecondB::set_up_rules` (0x7d2610, por_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn por_second_b_set_up_rules(this: usize) -> u32 {
    covered!("rx10_7 segunda b rules");
    eng_prm_apply_league_rules(League(this), &segunda_b_rules())
}

/// Comparer for `por_second_b_set_up_rules`, as a dry run (`eng_prm_compare_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POR_SECOND_B_SET_UP_RULES);
    eng_prm_compare_league_rules("por_second_b_set_up_rules", League(this), segunda_b_rules(), || o(this), || por_second_b_set_up_rules(this))
}

/// Rule: the Segunda B North has 20 clubs: the Segunda B clubs of the North zone, in database order. In 2001 the
/// clubs of the three old zone divisions are first gathered into the Segunda B, the zone kept as their section.
///
/// `league::CLUB_COUNT` = 20; in 2001 the clubs before the national teams whose division id is one of
/// `SEGUNDA_B_ZONES` get `club::RESERVE_DIVISION` = that division and `club::DIVISION` = this league's record; then
/// `fill_section_table` with the Segunda B (`KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B`) and the North zone, no B team
/// marks, the boxes at lines 0x192 and 0x1a3. No prize fund. Returns 1 when full.
/// Original: `PorSecondB::create_table` (0x7d2400, por_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn por_second_b_create_table(this: usize) -> u32 {
    let l = League(this);
    l.set_club_count(0x14); // rx10_7: 20 in each zone
    if l.year() == 0x7d1 {
        covered!("rx10_7 segunda b gathered");
        let mut i = 0i32;
        while i < read_usize(G_CLUB_COUNT) as i32 - 2 * read_usize(G_NATION_COUNT) as i32 {
            let club = Club(read_usize(G_CLUB_TABLE) + i as usize * club::SIZE);
            let d = club.division().addr();
            if d != 0 && SEGUNDA_B_ZONES.iter().any(|&g| read_usize(d) == read_usize(g)) {
                write_usize(club.addr() + club::RESERVE_DIVISION, d);
                write_usize(club.addr() + club::DIVISION, l.competition().addr());
            }
            i += 1;
        }
    }
    fill_section_table(l, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_NORTH, false, 0xa78798, [0x192, 0x1a3])
}

/// Comparer for `por_second_b_create_table`: only the original (in 2001 it moves clubs), with the plan
/// (`compare_section_table`).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POR_SECOND_B_CREATE_TABLE);
    compare_section_table("por_second_b_create_table", this, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_NORTH, || o(this))
}

/// Rule: the Segunda B schedule, the same for the three zones: 38 rounds from 29 August to 11 June, mostly on
/// weekday 6 [inference: Sunday], some on weekday 5, and two midweek rounds.
///
/// `PorSecondB::create_schedule(stage, &rounds, &extra, &league)` (virtual `comp_vtable::CREATE_SCHEDULE`). Stage 2 or
/// above (signed byte): 0 with nothing written. Otherwise league = 1 (if asked), 38 rounds, extra 0x453 for stage −1,
/// 0x457 for stage 0 and 0x456 for any other, all written before the table (`exe::crt_malloc`(0x9a6); none: the box at
/// line 0xb9 and 0); each round's date and its empty match slot (`eng_second_set_league_rounds` with
/// `SEGUNDA_B_ROUNDS` and the year, a word). Returns the table.
/// Original: `PorSecondB::create_schedule` (0x7d1c40, por_second_b.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn por_second_b_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let l = League(this);
    let s = stage as u8 as i8;
    if s >= 2 {
        return 0;
    }
    if !league.is_null() {
        *league = 1;
    }
    *rounds = 0x26;
    *extra = match s {
        -1 => 0x453,
        0 => 0x457,
        _ => 0x456,
    };
    let t = exe::crt_malloc(0x9a6);
    if t == 0 {
        show_error_at(0xa78798, 0xb9);
        return 0;
    }
    covered!("rx10_8 segunda b calendar");
    eng_second_set_league_rounds(t, l.year() as u16 as u32, 0, &SEGUNDA_B_ROUNDS);
    t
}

/// Comparer for `por_second_b_create_schedule` (`compare_section_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_POR_SECOND_B_CREATE_SCHEDULE);
    compare_section_schedule("por_second_b_create_schedule", stage, rounds, extra, league, || o(this, stage, rounds, extra, league), |r, e, l| por_second_b_create_schedule(this, stage, r, e, l))
}

/// Rule: the Segunda B Central (stage 0) and South (stage 1) zones are stages of their own, 20 clubs each, home and
/// away, with the league's places (one up, four down).
///
/// `divided_league_section_stage` with `SEGUNDA_B_ZONE` and the zone of `segunda_b_zone(k)` (the index a byte; the round table
/// asked with the whole dword).
/// Original: `PorSecondB::create_zone_stage` (0x7d2870, por_second_b.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn por_second_b_create_zone_stage(this: usize, k: u32) {
    covered!("rx10_8 segunda b zone stage");
    divided_league_section_stage(this, k as u8, segunda_b_zone(k as u8), &SEGUNDA_B_ZONE)
}

/// Comparer for `por_second_b_create_zone_stage`: only the original, with the plan (`compare_section_stage`).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_create_zone_stage(this: usize, k: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_POR_SECOND_B_CREATE_ZONE_STAGE);
    compare_section_stage("por_second_b_create_zone_stage", this, k as u8, segunda_b_zone(k as u8), &SEGUNDA_B_ZONE, || o(this, k))
}

/// Rule: the Segunda B's club array: 60 places, the North table's 20 clubs first; but both zone stages are copied from
/// index 20 (the South over the Central), so the Central zone's clubs are lost and the last 20 places are never
/// written (a defect of the original).
///
/// `divided_league_club_array` with 60, two sections bounded by this league's own count and the box at line 0x290.
/// Original: `PorSecondB::get_club_array` (0x7d2b80, por_second_b.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn por_second_b_get_club_array(this: usize, out: *mut usize, count: *mut i16) {
    covered!("rx10_8 segunda b clubs");
    divided_league_club_array(this, out, count, 0x3c, 2, false, 0xa78798, 0x290)
}

/// Comparer for `por_second_b_get_club_array`: side by side (`compare_divided_league_club_array`, the 40 entries the
/// routine writes).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_get_club_array(this: usize, out: *mut usize, count: *mut i16) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, *mut usize, *mut i16)>(IDX_POR_SECOND_B_GET_CLUB_ARRAY);
    compare_divided_league_club_array("por_second_b_get_club_array", this, out, count, 0x28, || o(this, out, count), |a, n| por_second_b_get_club_array(this, a, n))
}

/// Rule: the Segunda B's predicted positions: each zone's clubs by reputation, the best first, placed 1, 4, 7, ...
/// (the three zones get the same places).
///
/// `section_predicted_positions` with two zone stages, step 3 and the boxes of por_second_b.cpp at lines 0x2b7 (no
/// statistics) and 0x2bf (no memory).
/// Original: `PorSecondB::set_predicted_positions` (0x7d2cd0, por_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn por_second_b_set_predicted_positions(this: usize) {
    covered!("rx10_9 segunda b predicted");
    section_predicted_positions(this, 2, 3, 0xa78798, [0x2b7, 0x2bf]) // rx10_9: places 1, 4, 7...
}

/// Comparer for `por_second_b_set_predicted_positions`: the original, then the copy (`compare_section_predicted`).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POR_SECOND_B_SET_PREDICTED_POSITIONS);
    compare_section_predicted("por_second_b_set_predicted_positions", this, 2, || o(this), || por_second_b_set_predicted_positions(this))
}

/// Rule: at the season turn the Segunda B archives the season, clears the North table, the dates and the zone stages,
/// moves the year on and rebuilds the rules, the North table, the order, the fixtures and the two zones; then the
/// predicted positions and the referee renewal.
///
/// `divided_league_turnover` with `SEGUNDA_B` and the boxes of por_second_b.cpp at lines 0x1fe, 0x205, 0x20c and
/// 0x212 (the zone index pushed clean).
/// Original: `PorSecondB::start_new_season` (0x7d26b0, por_second_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn por_second_b_start_new_season(this: usize) -> u32 {
    covered!("rx10_9 segunda b turnover");
    divided_league_turnover(this, &SEGUNDA_B, [0x1fe, 0x205, 0x20c, 0x212])
}

/// Comparer for `por_second_b_start_new_season`: only the original (it frees and rebuilds the league); the year must go
/// up by one (`compare_state_league_new_season`).
pub(crate) unsafe extern "thiscall" fn compare_por_second_b_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_POR_SECOND_B_START_NEW_SEASON);
    compare_state_league_new_season("por_second_b_start_new_season", League(this), || o(this))
}

/// The rule writes of the Portuguese Segunda B (offset, size, value).
///
/// Two legs, 3 points a win and 1 a draw, category 2, national clubs, tie-breaks 4, 1 and 2, one promoted from each
/// zone to the Liga de Honra (`KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION` in `league::UPPER_DIVISION_ID`), no play-off,
/// 4 relegated with no league below (−1), `league::SQUAD_FLAGS` = 2, 7 substitutes named and 3 used.
pub(crate) unsafe fn segunda_b_rules() -> Vec<(usize, u8, u32)> {
    let mut v = vec![(0x3c, 2, 2), (0xc2, 1, 3), (0xc3, 1, 1), (0xc4, 1, 2), (0x42, 1, 1), (0xc5, 1, 4), (0xc6, 1, 1), (0xc7, 1, 2), (0xbe, 1, 1), (0xbf, 1, 0), (0xc0, 1, 0)];
    v.push((0xc1, 1, 4)); // rx10_7: four go down from each zone
    v.extend_from_slice(&[(0x1c, 4, read_usize(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION) as u32), (0x52, 1, 2), (0x20, 4, 0xffff_ffff), (0x49, 1, 7), (0x4a, 1, 3)]);
    v
}

/// The zone of Segunda B stage k: Central for 0, South for any other.
pub(crate) fn segunda_b_zone(k: u8) -> usize {
    if k == 0 { KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_CENTRAL } else { KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_SOUTH }
}

/// The Portuguese Segunda Divisão B: vtable 0x96e858, the Portuguese discipline rules, two section stages (the Central
/// and South zones), its set_up_rules 0x7d2610, create_table 0x7d2400, create_zone_stage 0x7d2870 and
/// set_predicted_positions 0x7d2cd0, the boxes of por_second_b.cpp at lines 0x47, 0x4e, 0x55, 0x5d and 0x66.
pub(crate) const SEGUNDA_B: DividedLeague = DividedLeague { vtable: 0x96e858, discipline: discipline_rule::PORTUGAL, sections: 2, set_up_rules: 0x7d2610,
    create_table: 0x7d2400, section_stage: 0x7d2870, predicted: 0x7d2cd0, file: 0xa78798, lines: [0x47, 0x4e, 0x55, 0x5d, 0x66] };

/// The three Segunda B zones (North, Central, South) as division keys.
pub(crate) const SEGUNDA_B_ZONES: [usize; 3] = [KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_NORTH, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_CENTRAL,
    KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_SOUTH];

/// A Segunda B zone stage: 20 clubs of the Segunda B (`KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B`), the league's own
/// places, no B team marks, the boxes of por_second_b.cpp at lines 0x246, 0x257, 0x264 and 0x26f.
pub(crate) const SEGUNDA_B_ZONE: SectionStage = SectionStage { count: 0x14, division: Some(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B), places: None, mark_b_teams: false,
    file: 0xa78798, lines: [0x246, 0x257, 0x264, 0x26f] };

/// The Segunda B rounds (every stage): 38, from 29 August to 11 June, each with one empty match slot.
pub(crate) const SEGUNDA_B_ROUNDS: [EngSecondScheduleRound; 38] = [
    (29, 7, 0, 6, 1, &[(-1, -1, -1)]), // 0: 29 Aug
    (12, 8, 0, 6, 1, &[(-1, -1, -1)]), // 1: 12 Sep
    (26, 8, 0, 6, 1, &[(-1, -1, -1)]), // 2: 26 Sep
    (2, 9, 0, 5, 1, &[(-1, -1, -1)]), // 3: 2 Oct
    (17, 9, 0, 6, 1, &[(-1, -1, -1)]), // 4: 17 Oct
    (24, 9, 0, 6, 1, &[(-1, -1, -1)]), // 5: 24 Oct
    (31, 9, 0, 6, 1, &[(-1, -1, -1)]), // 6: 31 Oct
    (7, 10, 0, 6, 1, &[(-1, -1, -1)]), // 7: 7 Nov
    (21, 10, 0, 6, 1, &[(-1, -1, -1)]), // 8: 21 Nov
    (28, 10, 0, 6, 1, &[(-1, -1, -1)]), // 9: 28 Nov
    (4, 11, 0, 5, 1, &[(-1, -1, -1)]), // 10: 4 Dec
    (8, 11, 0, 2, 2, &[(-1, -1, -1)]), // 11: 8 Dec
    (12, 11, 0, 6, 1, &[(-1, -1, -1)]), // 12: 12 Dec
    (19, 11, 0, 6, 1, &[(-1, -1, -1)]), // 13: 19 Dec
    (2, 0, 1, 6, 1, &[(-1, -1, -1)]), // 14: 2 Jan (+1 year)
    (16, 0, 1, 6, 1, &[(-1, -1, -1)]), // 15: 16 Jan (+1 year)
    (23, 0, 1, 6, 1, &[(-1, -1, -1)]), // 16: 23 Jan (+1 year)
    (30, 0, 1, 6, 1, &[(-1, -1, -1)]), // 17: 30 Jan (+1 year)
    (6, 1, 1, 6, 1, &[(-1, -1, -1)]), // 18: 6 Feb (+1 year)
    (13, 1, 1, 6, 1, &[(-1, -1, -1)]), // 19: 13 Feb (+1 year)
    (20, 1, 1, 6, 1, &[(-1, -1, -1)]), // 20: 20 Feb (+1 year)
    (27, 1, 1, 6, 1, &[(-1, -1, -1)]), // 21: 27 Feb (+1 year)
    (4, 2, 1, 5, 1, &[(-1, -1, -1)]), // 22: 4 Mar (+1 year)
    (12, 2, 1, 6, 1, &[(-1, -1, -1)]), // 23: 12 Mar (+1 year)
    (19, 2, 1, 6, 1, &[(-1, -1, -1)]), // 24: 19 Mar (+1 year)
    (26, 2, 1, 6, 1, &[(-1, -1, -1)]), // 25: 26 Mar (+1 year)
    (2, 3, 1, 6, 1, &[(-1, -1, -1)]), // 26: 2 Apr (+1 year)
    (9, 3, 1, 6, 1, &[(-1, -1, -1)]), // 27: 9 Apr (+1 year)
    (16, 3, 1, 6, 1, &[(-1, -1, -1)]), // 28: 16 Apr (+1 year)
    (22, 3, 1, 5, 1, &[(-1, -1, -1)]), // 29: 22 Apr (+1 year)
    (30, 3, 1, 6, 1, &[(-1, -1, -1)]), // 30: 30 Apr (+1 year)
    (7, 4, 1, 6, 1, &[(-1, -1, -1)]), // 31: 7 May (+1 year)
    (10, 4, 1, 2, 2, &[(-1, -1, -1)]), // 32: 10 May (+1 year)
    (14, 4, 1, 6, 1, &[(-1, -1, -1)]), // 33: 14 May (+1 year)
    (20, 4, 1, 5, 1, &[(-1, -1, -1)]), // 34: 20 May (+1 year)
    (28, 4, 1, 6, 1, &[(-1, -1, -1)]), // 35: 28 May (+1 year)
    (4, 5, 1, 6, 1, &[(-1, -1, -1)]), // 36: 4 Jun (+1 year)
    (11, 5, 1, 6, 1, &[(-1, -1, -1)]), // 37: 11 Jun (+1 year)
];
