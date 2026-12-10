use super::*;

/// Rule: the Russian Premier League: 2 legs, 3 points a win and 1 a draw; tie-breaks wins, head to head, goal
/// difference, goals for; points ties across a band go to tie-break matches; nobody goes up, 2 go down; rule bit 0x40
/// (`rus_prm_rules`).
/// Original: `RusPrm::set_up_rules` (0x7eb740, rus_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn rus_prm_set_up_rules(this: usize) -> u32 {
    covered!("mwd_14 russian premier league rules");
    apply_league_rules_with_flags(League(this), 0x40, &rus_prm_rules())
}

/// Comparer for `rus_prm_set_up_rules` (the rehearsal of `eng_prm_compare_league_rules`).
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_set_up_rules(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_RUS_PRM_SET_UP_RULES);
    eng_prm_compare_league_rules("rus_prm_set_up_rules", League(this), rus_prm_rules(), || o(this), || rus_prm_set_up_rules(this))
}

/// Rule: the Russian Premier League has 16 clubs (`KEY_CLUB_COMP_RUSSIAN_PREMIER_DIVISION`); when full, the prize fund
/// (50,000 a share) and TV pays 300,000 to each club (the box at line 0x13c).
/// Original: `RusPrm::create_table` (0x7eb610, rus_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn rus_prm_create_table(this: usize) -> u32 {
    eng_prm_fill_league_table(League(this), 0x10, 0xa7acc8, 0x13c, KEY_CLUB_COMP_RUSSIAN_PREMIER_DIVISION, 0xc350, || {
        covered!("mwd_15 russian premier league tv money");
        eng_prm_pay_tv_rights(this, 0x493e0, 0)
    })
}

/// Comparer for `rus_prm_create_table`.
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_create_table(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_RUS_PRM_CREATE_TABLE);
    eng_prm_compare_league_table("rus_prm_create_table", League(this), 0x10, KEY_CLUB_COMP_RUSSIAN_PREMIER_DIVISION, 0xc350, || o(this))
}

/// Rule: the Russian turnover, led by the Premier League: the season reopened; promotion and relegation along the chain
/// (virtual `league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN`: push 1); the exchange between the First Division and
/// the six second division zones (`rus_prm_exchange_first_and_second_division_clubs`, ecx = this); the Premier League
/// rebuilt for the next year (`rebuild_croatian_league`, reopening: lines 0x1b4, 0x1bb, 0x1c1, 0x1c8); the First
/// Division's division tier capped (League::limit_club_division_tier(1, 3, −3, 1)) and its turnover (virtual
/// `comp_vtable::START_NEW_SEASON`); then the predicted positions, the board expectations and the officials.
/// Original: `RusPrm::start_new_season` (0x7eb800, rus_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn rus_prm_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    let chain: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this.addr()) + league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN));
    chain(this.addr(), 1);
    exe::rus_prm_exchange_first_and_second_division_clubs(this); // mwd23: the First and second division exchange
    covered!("mwd_23 russian premier league turnover");
    if !rebuild_croatian_league(this, 0x7eb610, 0xa7acc8, [0x1b4, 0x1bb, 0x1c1, 0x1c8], true) {
        return 0;
    }
    let first = comp_by_global(KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION);
    exe::league_limit_club_division_tier(first, 1, 3, -3, 1);
    bra_nat_first_call_virtual_no_args(first, comp_vtable::START_NEW_SEASON);
    finish_croatian_turnover(this)
}

/// Rule: at the Russian turnover, the best club of each pair of second division zones (west/central, south/Volga,
/// east/Ural) goes up to the First Division, and the First Division's last three go down: the last to the central
/// zone, the second last to the south zone, the third last to the Ural zone; with fewer than 3 candidates nobody moves.
///
/// The zone records are `G_CLUB_COMP_TABLE` + 0x6b × id (`comp_record_of`). A list of `G_CLUB_COUNT` pointers
/// (`exe::crt_malloc`; out of memory: the box at line 0x2bd and return) with the clubs (the first [`G_CLUB_COUNT`] − 2 ×
/// [`G_NATION_COUNT`]) whose division pointer (`club::DIVISION`) is one of the six zone records, in database order
/// (16-bit index). Fewer than 3: the list freed and return. Otherwise `exe::comp_util_sort_and_shuffle_top_clubs`(list,
/// n, 3) and, along the list until all three pairs have a club, the first club of each pair is moved to the First
/// Division (League::move_club_to_division(this, club, the First Division's record, 1)); then the First Division's rows
/// `club_count` − 1, − 2 and − 3 (League::get_table_row) go down (League::relegate_club_to_division(this, club, zone, 1))
/// to the central, south and Ural zones, whatever their status; the list is freed.
/// Original: `rus_prm_exchange_first_and_second_division_clubs` (0x7ebe20, rus_prm.cpp, thiscall: ecx = the Premier League, ret 0).
pub(crate) unsafe extern "thiscall" fn rus_prm_exchange_first_and_second_division_clubs(this: usize) {
    let first = comp_by_global(KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION);
    let list = exe::crt_malloc((read_usize(G_CLUB_COUNT) as u32).wrapping_mul(4));
    if list == 0 {
        show_error_at(0xa7acc8, 0x2bd);
        return;
    }
    let zones: [[usize; 2]; 3] = RUSSIAN_ZONE_PAIRS.map(|p| p.map(|g| unsafe { comp_record_of(g) }));
    let limit = || (read_usize(G_CLUB_COUNT) as i32).wrapping_sub((read_usize(G_NATION_COUNT) as i32).wrapping_mul(2));
    let mut n: u32 = 0;
    let mut club = read_usize(G_CLUB_TABLE);
    let mut i = 0i32;
    while i < limit() {
        let d = read_usize(club + club::DIVISION);
        if zones.iter().any(|p| d == p[0] || d == p[1]) {
            write_usize(list + (n as u16 as i16 as isize as usize).wrapping_mul(4), club);
            n = n.wrapping_add(1);
        }
        i += 1;
        club = club.wrapping_add(club::SIZE);
    }
    if (n as u16 as i16) < 3 {
        exe::crt_free(list);
        return;
    }
    covered!("mwd_23 russian zones up");
    exe::comp_util_sort_and_shuffle_top_clubs(list, n, 3); // mwd23: the best nine shuffled
    let mut taken = [false; 3];
    let m = n as u16 as i16 as i32;
    let mut k = 0i32;
    while k < m {
        if taken.iter().all(|&t| t) {
            break;
        }
        let c = Club(read_usize(list + 4 * k as usize));
        let d = c.division().addr();
        if let Some(z) = zones.iter().position(|p| d == p[0] || d == p[1]) {
            if !taken[z] {
                taken[z] = true;
                exe::league_move_club_to_division(this, c, comp_record_of(KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION), 1); // mwd23: the best of the pair up
            }
        } else {
            exe::league_move_club_to_division(this, c, comp_record_of(KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION), 1);
        }
        k += 1;
    }
    for (back, zone) in [(1i32, zones[0][1]), (2, zones[1][0]), (3, zones[2][1])] {
        let row = exe::league_get_table_row(first, League(first).club_count() as i32 - back);
        exe::league_relegate_club_to_division(this, read_usize(row), zone, 1);
    }
    exe::crt_free(list);
}

/// Comparer for `rus_prm_start_new_season`.
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_RUS_PRM_START_NEW_SEASON);
    compare_state_league_new_season("rus_prm_start_new_season", League(this), || o(this))
}

/// Comparer for `rus_prm_exchange_first_and_second_division_clubs`: only the original runs (it draws); with at least 3
/// candidates, the First Division's last three clubs must end in the central, south and Ural zones.
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_exchange_first_and_second_division_clubs(this: usize) {
    let zones: [[usize; 2]; 3] = RUSSIAN_ZONE_PAIRS.map(|p| p.map(|g| unsafe { comp_record_of(g) }));
    let limit = (read_usize(G_CLUB_COUNT) as i32 - 2 * read_usize(G_NATION_COUNT) as i32).max(0) as usize;
    let candidates = (0..limit).filter(|&i| {
        let d = read_usize(read_usize(G_CLUB_TABLE) + i * club::SIZE + club::DIVISION);
        zones.iter().any(|p| d == p[0] || d == p[1])
    }).count();
    let first = League(comp_by_global(KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION));
    let n = first.club_count() as usize;
    let plan: Vec<(usize, usize)> = if candidates >= 3 && first.table() != 0 && n >= 3 {
        vec![(read_usize(first.table() + (n - 1) * 0x3b), zones[0][1]), (read_usize(first.table() + (n - 2) * 0x3b), zones[1][0]), (read_usize(first.table() + (n - 3) * 0x3b), zones[2][1])]
    } else {
        Vec::new()
    };
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_RUS_PRM_EXCHANGE_FIRST_AND_SECOND_DIVISION_CLUBS)(this);
    let wrong: Vec<(usize, usize)> = plan.iter().copied().filter(|&(c, z)| read_usize(c + club::DIVISION) != z).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("rus_prm_exchange_first_and_second_division_clubs({:#x}): relegated clubs not in their zone {:x?}", this, wrong));
}

/// Rule: the Russian Premier League at career creation: discipline rule 0x27 and, with no saved state, no tie-break
/// pairs, the season open and the rest of the division template (`construct_tiebreak_league`, the Croatian template).
/// Original: `RusPrm::RusPrm` (0x7eaa80, rus_prm.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_rus_prm(this: usize, year: u32, record: usize) -> usize {
    construct_tiebreak_league(League(this), year, record, &RUSSIAN_PREMIER_LEAGUE, "mwd_12 russian premier league new")
}

/// Comparer for `construct_rus_prm` (`compare_tiebreak_league_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_rus_prm(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_RUS_PRM);
    compare_tiebreak_league_ctor("construct_rus_prm", League(this), year, record, &RUSSIAN_PREMIER_LEAGUE, || o(this, year, record))
}

/// The rules of the Russian Premier League: 2 legs, 3 points a win and 1 a draw; tie-breaks 3, 4, 1, 2 (wins, head to
/// head, goal difference, goals for); nobody goes up, 2 go down (+0xc1) to the First Division
/// (`KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION`); +0x52 = 2; 7 substitutes, 3 substitutions; points ties settled by
/// tie-break matches (+0xe6 = 1); the rule bit 0x40 (+0xd9, listed for the comparer).
pub(crate) unsafe fn rus_prm_rules() -> Vec<(usize, u8, u32)> {
    vec![(0x3c, 2, 2), (0xc2, 1, 3), (0xc3, 1, 1), (0xc4, 1, 2), (0xab, 2, 0), (0xdb, 2, 0), (0x42, 1, 1), (0xc5, 1, 3), (0xc6, 1, 4), (0xc7, 1, 1),
        (0xc8, 1, 2), (0xbe, 1, 0), (0xbf, 1, 0), (0xc0, 1, 0), (0xc1, 1, 2), (0x1c, 4, 0xffff_ffff), (0x52, 1, 2), (0x4a, 1, 3),
        (0x20, 4, read_usize(KEY_CLUB_COMP_RUSSIAN_FIRST_DIVISION) as u32), (0x49, 1, 7), (0xe6, 4, 1), (league::LEAGUE_FLAGS, 1, 0)]
}

/// Comparer for the tie-break league constructors: only the original runs; checks the return, vtable, year, record and
/// discipline rule and, for a new league (not loaded), the stage fields, `TIEBREAK_PAIRS` = 0 and `season_closed` = 1.
pub(crate) unsafe fn compare_tiebreak_league_ctor(name: &str, this: League, year: u32, record: usize, p: &LeagueDivision, original: impl FnOnce() -> usize) -> usize {
    let loaded = league_will_load_saved_state(record);
    let r = original();
    let mut ok = r == this.addr() && read_usize(this.addr()) == p.vtabela && built_year_ok(this.year() as u16, year as u16)
        && this.competition().addr() == record && this.discipline_rule() == p.discipline;
    if this.stage_index() == stage_index::MAIN && this.comp_stats() != 0 && !loaded {
        ok = ok && this.stage_count() == 0 && this.stages() == 0 && read_u8(this.addr() + TIEBREAK_PAIRS) == 0 && this.season_closed() == 1;
    }
    SCOREBOARD.record(ok, || format!("{}({:#x}) [year {} arg {}, record {:#x} arg {:#x}, discipline {}]: returned {:#x}, vtable {:#x}, +0x2c = {}, +0xee = {}, +0x4c = {}, +8 = {:#x}", name, this.addr(), this.year(), year as u16, this.competition().addr(), record, this.discipline_rule(), r, read_usize(this.addr()), this.stage_count(), read_u8(this.addr() + TIEBREAK_PAIRS), this.season_closed(), this.comp_stats()));
    r
}

/// The Russian Premier League (Top Division): discipline rule 0x27; points ties settled by tie-break matches.
pub(crate) const RUSSIAN_PREMIER_LEAGUE: LeagueDivision = LeagueDivision {
    vtabela: 0x96f278,
    discipline: 0x27,
    rules: 0x7eb740,
    table: 0x7eb610,
    file: 0xa7acc8,
    rows: [0x50, 0x57, 0x5e, 0x67, 0x6e],
    low: false,
};

/// Writes the Russian Premier League's play-off pair count (the byte +0xee, set by the title play-off) to the saved
/// game (`exe::crt_fwrite` of 1 record of 1 byte) and returns what fwrite returns.
/// Original: `RusPrm::save_extra_data` (0x7ec1f0, rus_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rus_prm_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx13_10 russian play-off count saved");
    exe::crt_fwrite(this + rus_prm::TITLE_PLAYOFF_PAIR_COUNT, 1, 1, file) // cx13_10: the play-off pair count
}

/// Comparer for `rus_prm_save_extra_data`: only the original (it writes the saved game).
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_RUS_PRM_SAVE_EXTRA_DATA)(this, file)
}

/// Destroys the Russian Premier League (`drop_plain_league` with the vtable 0x96f278).
/// Original: `RusPrm::~RusPrm` (0x7eacc0, rus_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_rus_prm(this: usize) {
    drop_plain_league((League(this)).addr(), 0x96f278);
}

/// The scalar deleting destructor of the Russian Premier League (`delete_through`).
/// Original: `RusPrm::scalar_deleting_destructor` (0x7eaca0, rus_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_rus_prm(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x7eacc0)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_rus_prm(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_RUS_PRM)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_rus_prm(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_RUS_PRM)(this, flags)
}

/// The next stage of the Russian Premier League: past the last stage, the rus_prm.cpp box of line 0x1ec; otherwise the
/// current stage goes up by one and, on reaching 0, the title play-off is built (`advance_league_stage` with
/// RusPrm::create_title_playoff_stage, through its address).
/// Original: `RusPrm::advance_stage` (0x7eba00, rus_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn rus_prm_advance_stage(this: usize) {
    advance_league_stage(League(this), 0xa7acc8, 0x1ec, 0x7eba90, "cx13_11 russian title play-off stage") // cx13_11: the title play-off
}

/// Comparer for `rus_prm_advance_stage` (`compare_stage_advance`: side by side on the current stage, only the
/// original at the last stage or when the play-off is built).
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_advance_stage(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_RUS_PRM_ADVANCE_STAGE);
    compare_stage_advance("rus_prm_advance_stage", League(this), || o(this), || rus_prm_advance_stage(this))
}

/// The Russian title play-off. When the top two rows are level on points (`top_two_level`), their clubs are the pair;
/// the first row gets the worst possible position 2 (`league_table_row::WORST_POSSIBLE_POSITION`) and the second the
/// best possible 1 (`league_table_row::BEST_POSSIBLE_POSITION`), both the status 1. The pair count (the byte +0xee) is
/// 1 or 0.
///
/// Without a pair: no stages (`league::STAGE_COUNT` = 0, `league::CURRENT_STAGE` = −1), no tie-break matches
/// (`league::TIEBREAK_MATCHES` = 0), and the positions and statuses are worked out again (virtual
/// `league_vtable::UPDATE_POSITIONS_AND_STATUS`).
///
/// With the pair: the round table of stage 0 (virtual `comp_vtable::CREATE_SCHEDULE`(0, &rounds, &extra, null)); the
/// stage (operator new `exe::crt_operator_new` of 0xb2; Cup_Stage::Cup_Stage `FN_CUP_STAGE_CUP_STAGE`(this, 2, the pair,
/// the rounds, the competition record, the round table, the year, 0, 1, the extra, 0x14, 0, 0, 0, 0)) into the first
/// stage slot. Without a stage, the box of line 0x22e (the round table is not freed: a leak of the original);
/// otherwise the round table freed, the round set up (Cup::set_up_round `exe::cup_set_up_round` with 0), the current
/// stage 0 and the first tie-break code 6 (sort only, `league::TIEBREAKS`).
/// Original: `RusPrm::create_title_playoff_stage` (0x7eba90, rus_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn rus_prm_create_title_playoff_stage(this: usize) {
    let this = League(this);
    let l = this;
    let mut pair = [0usize; 2];
    let mut n = 0u32;
    if top_two_level(l) {
        let t = l.table();
        pair = [read_usize(t), read_usize(t + league_table_row::SIZE)];
        n = 2;
        write_u8(t + league_table_row::WORST_POSSIBLE_POSITION, 2);
        write_u8(t + league_table_row::SIZE + league_table_row::BEST_POSSIBLE_POSITION, 1);
        write_u8(t + league_table_row::STATUS, 1);
        write_u8(t + league_table_row::SIZE + league_table_row::STATUS, 1);
    }
    write_u8(this.addr() + rus_prm::TITLE_PLAYOFF_PAIR_COUNT, (n / 2) as u8); // the play-off pair count
    if n == 0 {
        l.set_stage_count(0);
        l.set_current_stage(0xffff_ffff);
        l.set_tiebreak_matches(0);
        bra_nat_first_call_virtual_no_args(this.addr(), league_vtable::UPDATE_POSITIONS_AND_STATUS);
        return;
    }
    covered!("cx13_11 russian title play-off");
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this.addr(), 0, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this.addr(), n, pair.as_ptr() as usize, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 0, 1, extra as u16 as u32, 0x14, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(l.stages(), stage);
    if read_usize(l.stages()) == 0 {
        return show_error_at(0xa7acc8, 0x22e); // rus_prm.cpp
    }
    exe::crt_free(table);
    exe::cup_set_up_round(read_usize(l.stages()), 0);
    l.set_current_stage(0);
    write_u8(this.addr() + league::TIEBREAKS, 6); // sort only
}

/// Comparer for `rus_prm_create_title_playoff_stage`: only the original (it builds the stage); the pair count
/// against the plan, and with a pair a stage in the first slot.
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_create_title_playoff_stage(this: usize) {
    let l = League(this);
    let plan = top_two_level(l) as u8;
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_RUS_PRM_CREATE_TITLE_PLAYOFF_STAGE)(this);
    let n = read_u8(this + rus_prm::TITLE_PLAYOFF_PAIR_COUNT);
    let ok = n == plan && (plan == 0 || read_usize(l.stages()) != 0);
    SCOREBOARD.record(ok, || format!("rus_prm_create_title_playoff_stage({:#x}) pairs {} plan {}", this, n, plan));
}

/// The Russian Premier League's daily update: League::update_for_date (`exe::league_update_for_date`) first, whose
/// result it returns. Then, when the league stage is complete (`league::COMPLETE`), it has no stages yet, `flag` is set
/// and a points tie was left to tie-break matches (`league::TIEBREAK_MATCHES`): the season is reopened
/// (`league::SEASON_CLOSED` = 0) and, with the top two level (`top_two_level`), one stage is made (`league::STAGES` =
/// malloc of 4, `league::STAGE_COUNT` = 1) and the league moves to it (virtual `comp_vtable::ADVANCE_STAGE`);
/// otherwise the tie is dropped (`league::COMPLETE` and `league::TIEBREAK_MATCHES` = 0) and the positions and statuses
/// are worked out again (virtual `league_vtable::UPDATE_POSITIONS_AND_STATUS`).
/// Original: `RusPrm::update_for_date` (0x7ec160, rus_prm.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rus_prm_update_for_date(this: usize, date: usize, flag: u32) -> u8 {
    let l = League(this);
    let r = exe::league_update_for_date(this, date, flag);
    if l.complete() == 0 || l.stage_count() != 0 || flag == 0 || l.tiebreak_matches() == 0 {
        return r;
    }
    covered!("cx13_11 russian season tie");
    l.set_season_closed(0);
    if top_two_level(l) { // cx13_11: the title tie
        l.set_stage_count(1);
        l.set_stages(exe::crt_malloc(4));
        bra_nat_first_call_virtual_no_args(this, comp_vtable::ADVANCE_STAGE);
        return r;
    }
    l.set_complete(0);
    l.set_tiebreak_matches(0);
    bra_nat_first_call_virtual_no_args(this, league_vtable::UPDATE_POSITIONS_AND_STATUS);
    r
}

/// Comparer for `rus_prm_update_for_date`: only the original (the day's matches and news run inside it).
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_update_for_date(this: usize, date: usize, flag: u32) -> u8 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u8>(IDX_RUS_PRM_UPDATE_FOR_DATE)(this, date, flag)
}

/// The staff records by a club's status in the Russian Premier League. In the league (stage 0xff) the common routine
/// (League::update_staff_records_for_status `exe::league_update_staff_records_for_status` with the stage −1, the other
/// arguments as they came), whose result it returns.
///
/// In the title play-off the winner (status 1) is put at the top of the pair: going down the table (a signed word
/// count) to the club's row k, when the row above (k − 1, only for k > 0) holds one of the game's clubs
/// (`fixture::HOME_CLUB`, `fixture::AWAY_CLUB` of `game`), rows k and k − 1 are swapped and given their positions
/// (`league_table_row::POSITION` k and k − 1); otherwise, when the row below (k + 1, read even past the last row) holds
/// one of them, rows k and k + 1 keep their places with the positions k and k + 1; either way both rows get the status
/// 0xff (not decided) and the search ends. Then, once no row has the status 1, the tie is settled: no tie-break
/// matches (`league::TIEBREAK_MATCHES` = 0), the stage reopened (`league::COMPLETE` = 0) for the positions and
/// statuses (virtual `league_vtable::UPDATE_POSITIONS_AND_STATUS`) and closed again (1). The play-off always returns
/// −1; a loser (any other status) changes nothing.
/// Original: `RusPrm::update_staff_records_for_status` (0x7ebc40, rus_prm.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn rus_prm_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, game: usize, a6: u32) -> u32 {
    let game = Fixture(game);
    if stage as u8 == 0xff {
        covered!("cx13_12 russian staff records");
        return exe::league_update_staff_records_for_status(this, club, status, 0xffff_ffff, a4, game, a6); // cx13_12: the common records
    }
    if status as u8 != 1 {
        return 0xffff_ffff;
    }
    covered!("cx13_12 russian play-off winner");
    let l = League(this);
    let in_game = |c: usize| c == game.home_club().addr() || c == game.away_club().addr();
    let row = |k: i16| l.table() + (k as isize as usize).wrapping_mul(league_table_row::SIZE);
    let mut k: i16 = 0;
    while k < l.club_count() as i16 {
        if read_usize(row(k)) == club {
            if k > 0 && in_game(read_usize(row(k - 1))) {
                swap_table_rows(row(k), row(k - 1)); // cx13_12: the winner goes above
                write_u8(row(k) + league_table_row::POSITION, k as u8);
                write_u8(row(k - 1) + league_table_row::POSITION, (k as u8).wrapping_sub(1));
                write_u8(row(k) + league_table_row::STATUS, 0xff);
                write_u8(row(k - 1) + league_table_row::STATUS, 0xff);
                break;
            }
            if in_game(read_usize(row(k + 1))) {
                write_u8(row(k) + league_table_row::POSITION, k as u8);
                write_u8(row(k + 1) + league_table_row::POSITION, (k as u8).wrapping_add(1));
                write_u8(row(k) + league_table_row::STATUS, 0xff);
                write_u8(row(k + 1) + league_table_row::STATUS, 0xff);
                break;
            }
        }
        k += 1;
    }
    let n = l.club_count() as i16;
    if (0..n.max(0)).any(|k| read_u8(row(k) + league_table_row::STATUS) == 1) {
        return 0xffff_ffff;
    }
    l.set_tiebreak_matches(0);
    l.set_complete(0);
    bra_nat_first_call_virtual_no_args(this, league_vtable::UPDATE_POSITIONS_AND_STATUS);
    l.set_complete(1);
    0xffff_ffff
}

/// Comparer for `rus_prm_update_staff_records_for_status`: only the original (it adds records, or reorders the table
/// and recomputes the statuses); in the play-off the result must be −1.
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, game: usize, a6: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_RUS_PRM_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, game, a6);
    SCOREBOARD.record(stage as u8 == 0xff || r == 0xffff_ffff, || format!("rus_prm_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {}) original={}", this, club, status as u8, stage as u8 as i8, r as i32));
    r
}

/// Rule: the Russian Premier League schedule: the season (the main stage) in 30 rounds from 25 March to 12 November;
/// when Russia plays at the World Cup or the European Championship, other dates with midweek rounds and a break from
/// 31 May to 22 July; no TV slots. The title play-off (stage 0, two clubs tied at the top) a single-leg round on 18
/// November.
///
/// `RusPrm::create_schedule(stage, &rounds, &extra, &is_league)`: at −1 is_league (if asked) = 1, rounds = 30, extra =
/// 0, the table of 30 × 0x41 bytes (`exe::crt_malloc`; none: the rus_prm.cpp (0xa7acc8) box at line 0xaa and 0); the
/// dates (`russia_at_finals`: the finals dates, otherwise the usual ones) and the empty slots of the 30 rounds
/// (`write_dates_then_empty_slots`; the box of line 0xfc is never reached). At 0: is_league = 0, rounds = 1, extra = 0,
/// the table of 0x68 bytes (the box at line 0x10f) with `rus_prm_title_play_off_round` (`write_play_off_round`). Any
/// other stage: 0, nothing written.
/// Defect of the original: the finals dates are 31 (round 30 on 12 November), written past the end of the 30-round table
/// (a heap overflow of the round record at index 30); the copy reserves room for it (correction, 24/11/2026).
/// Original: `RusPrm::create_schedule` (0x7ead50, rus_prm.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn rus_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let l = League(this);
    match stage as u8 {
        0xff => {
            if !league.is_null() {
                *league = 1;
            }
            *rounds = 0x1e;
            *extra = 0;
            let finals = russia_at_finals();
            // correction of the original (24/11/2026, Lucas): with Russia at the finals the 31 dates are written into a
            // 30-round table (a heap overflow of one round record); the copy reserves the 31st (docs/DEFEITOS_DO_ORIGINAL.md)
            let t = exe::crt_malloc(if finals { 0x1f * 0x41 } else { 0x1e * 0x41 });
            if t == 0 {
                show_error_at(0xa7acc8, 0xaa);
                return 0;
            }
            let table: &[FraThirdLeagueRound] = if finals { &RUS_PRM_FINALS_ROUNDS } else { &RUS_PRM_ROUNDS }; // sbE_8: the finals dates
            covered!("sbE_8 russian premier league schedule");
            write_dates_then_empty_slots(t, (l.year() as u16) as u32, table, 0x1e);
            t
        }
        0 => {
            if !league.is_null() {
                *league = 0;
            }
            *rounds = 1;
            *extra = 0;
            let t = exe::crt_malloc(0x68);
            if t == 0 {
                show_error_at(0xa7acc8, 0x10f);
                return 0;
            }
            covered!("sbE_8 russian title play-off round");
            write_play_off_round(l, t, 0, &rus_prm_title_play_off_round(l));
            t
        }
        _ => 0,
    }
}

/// Comparer for `rus_prm_create_schedule`: side by side (`compare_staged_schedule`; the season as league rounds, the
/// play-off as cup rounds); with Russia at the finals only the original (its table overflow is not done twice).
pub(crate) unsafe extern "thiscall" fn compare_rus_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_RUS_PRM_CREATE_SCHEDULE);
    if stage as u8 == 0xff && russia_at_finals() {
        return o(this, stage, rounds, extra, league);
    }
    let kind = if stage as u8 == 0 { ScheduleTable::CupRounds } else { ScheduleTable::LeagueRounds };
    compare_staged_schedule("rus_prm_create_schedule", stage, rounds, extra, league, kind,
        || o(this, stage, rounds, extra, league), |r, e, lg| rus_prm_create_schedule(this, stage, r, e, lg))
}

/// Whether the top two rows of a league table are level on points (`league_table_row::POINTS`, words).
pub(crate) unsafe fn top_two_level(l: League) -> bool {
    read_i16(l.table() + league_table_row::POINTS) == read_i16(l.table() + league_table_row::SIZE + league_table_row::POINTS)
}

/// Swaps two table rows of 0x3b bytes (`league_table_row::SIZE`), through a copy of the first.
pub(crate) unsafe fn swap_table_rows(a: usize, b: usize) {
    let mut tmp = [0u8; league_table_row::SIZE];
    core::ptr::copy_nonoverlapping(a as *const u8, tmp.as_mut_ptr(), league_table_row::SIZE);
    core::ptr::copy_nonoverlapping(b as *const u8, a as *mut u8, league_table_row::SIZE);
    core::ptr::copy_nonoverlapping(tmp.as_ptr(), b as *mut u8, league_table_row::SIZE);
}

/// True when Russia plays at the finals this season: with the competition table (`G_COMP_OBJECT_TABLE`), the World
/// Cup (`KEY_CLUB_COMP_FIFA_WORLD_CUP`) or else the European Championship
/// (`KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP`) object exists and includes (Comp::includes_club
/// `exe::comp_includes_club`, thiscall, ret 4, the byte) Russia's national side (`exe::database_get_national_team` of the
/// nation record of `KEY_NATION_RUSSIA`, cdecl).
pub(crate) unsafe fn russia_at_finals() -> bool {
    let table = read_usize(G_COMP_OBJECT_TABLE);
    if table == 0 {
        return false;
    }
    let russia = || exe::database_get_national_team(read_usize(G_NATION_TABLE) + read_usize(KEY_NATION_RUSSIA).wrapping_mul(nation::SIZE));
    [KEY_CLUB_COMP_FIFA_WORLD_CUP, KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP].iter().any(|&key| {
        let finals = read_usize(table + 4 * read_usize(key));
        finals != 0 && exe::comp_includes_club(finals, russia()) != 0
    })
}

/// The title play-off round with p = `RUS_PRM_PLAY_OFF_PAIRS` (a signed byte, 16-bit arithmetic): 2p teams, p ties and 2p
/// new entrants.
pub(crate) unsafe fn rus_prm_title_play_off_round(this: League) -> EngCcCupCupRound {
    let p = read_i8(this.addr() + RUS_PRM_PLAY_OFF_PAIRS) as i16;
    let mut r = RUS_PRM_TITLE_PLAY_OFF_ROUND;
    r.teams = ((p << 1) as u16, p as u16, (p << 1) as u16, 0);
    r
}

/// The Russian Premier League's play-off pair count (a byte; written by RusPrm::create_title_playoff_stage 0x7eba90).
pub(crate) const RUS_PRM_PLAY_OFF_PAIRS: usize = 0xee;

/// The Russian title play-off (stage 0): one single-leg round drawn on 13 November and played on 18 November; the team,
/// tie and entrant counts come from the play-off pair count (`rus_prm_title_play_off_round`).
pub(crate) const RUS_PRM_TITLE_PLAY_OFF_ROUND: EngCcCupCupRound = cql10r((0xd, 0xa, 0, 0), (0x12, 0xa, 0, 5, 1, 0), 0xa0, (0, 0x203, 0), 5, (0, 0, 0, 0), (0, 1, 0), (0, 0, 0));

/// The Russian Premier League: 30 rounds (date; the slots apart).
pub(crate) const RUS_PRM_ROUNDS: [FraThirdLeagueRound; 30] = [
    (25, 2, 0, 5, 1, &[(-1, -1, -1)]), // 0: 25 Mar
    (1, 3, 0, 5, 1, &[(-1, -1, -1)]), // 1: 1 Apr
    (8, 3, 0, 5, 1, &[(-1, -1, -1)]), // 2: 8 Apr
    (15, 3, 0, 5, 1, &[(-1, -1, -1)]), // 3: 15 Apr
    (22, 3, 0, 5, 1, &[(-1, -1, -1)]), // 4: 22 Apr
    (30, 3, 0, 6, 1, &[(-1, -1, -1)]), // 5: 30 Apr
    (7, 4, 0, 6, 1, &[(-1, -1, -1)]), // 6: 7 May
    (13, 4, 0, 5, 1, &[(-1, -1, -1)]), // 7: 13 May
    (17, 4, 0, 2, 2, &[(-1, -1, -1)]), // 8: 17 May
    (26, 4, 0, 6, 1, &[(-1, -1, -1)]), // 9: 26 May
    (8, 5, 0, 3, 2, &[(-1, -1, -1)]), // 10: 8 Jun
    (12, 5, 0, 0, 2, &[(-1, -1, -1)]), // 11: 12 Jun
    (18, 5, 0, 6, 1, &[(-1, -1, -1)]), // 12: 18 Jun
    (23, 5, 0, 6, 1, &[(-1, -1, -1)]), // 13: 23 Jun
    (27, 5, 0, 1, 2, &[(-1, -1, -1)]), // 14: 27 Jun
    (8, 6, 0, 5, 1, &[(-1, -1, -1)]), // 15: 8 Jul
    (15, 6, 0, 5, 1, &[(-1, -1, -1)]), // 16: 15 Jul
    (22, 6, 0, 5, 1, &[(-1, -1, -1)]), // 17: 22 Jul
    (29, 6, 0, 5, 1, &[(-1, -1, -1)]), // 18: 29 Jul
    (5, 7, 0, 5, 1, &[(-1, -1, -1)]), // 19: 5 Aug
    (13, 7, 0, 6, 1, &[(-1, -1, -1)]), // 20: 13 Aug
    (19, 7, 0, 5, 1, &[(-1, -1, -1)]), // 21: 19 Aug
    (27, 7, 0, 6, 1, &[(-1, -1, -1)]), // 22: 27 Aug
    (6, 8, 0, 2, 2, &[(-1, -1, -1)]), // 23: 6 Sep
    (23, 8, 0, 5, 1, &[(-1, -1, -1)]), // 24: 23 Sep
    (1, 9, 0, 6, 1, &[(-1, -1, -1)]), // 25: 1 Oct
    (14, 9, 0, 5, 1, &[(-1, -1, -1)]), // 26: 14 Oct
    (21, 9, 0, 5, 1, &[(-1, -1, -1)]), // 27: 21 Oct
    (5, 10, 0, 6, 1, &[(-1, -1, -1)]), // 28: 5 Nov
    (12, 10, 0, 6, 1, &[(-1, -1, -1)]), // 29: 12 Nov
];

/// The Russian Premier League with Russia at the finals: 31 dates for 30 rounds (the last past the table; the slots apart).
pub(crate) const RUS_PRM_FINALS_ROUNDS: [FraThirdLeagueRound; 31] = [
    (25, 2, 0, 5, 1, &[(-1, -1, -1)]), // 0: 25 Mar
    (1, 3, 0, 5, 1, &[(-1, -1, -1)]), // 1: 1 Apr
    (8, 3, 0, 5, 1, &[(-1, -1, -1)]), // 2: 8 Apr
    (12, 3, 0, 2, 2, &[(-1, -1, -1)]), // 3: 12 Apr
    (15, 3, 0, 5, 1, &[(-1, -1, -1)]), // 4: 15 Apr
    (22, 3, 0, 5, 1, &[(-1, -1, -1)]), // 5: 22 Apr
    (26, 3, 0, 2, 2, &[(-1, -1, -1)]), // 6: 26 Apr
    (30, 3, 0, 6, 1, &[(-1, -1, -1)]), // 7: 30 Apr
    (7, 4, 0, 6, 1, &[(-1, -1, -1)]), // 8: 7 May
    (13, 4, 0, 5, 1, &[(-1, -1, -1)]), // 9: 13 May
    (17, 4, 0, 2, 2, &[(-1, -1, -1)]), // 10: 17 May
    (20, 4, 0, 5, 1, &[(-1, -1, -1)]), // 11: 20 May
    (28, 4, 0, 6, 1, &[(-1, -1, -1)]), // 12: 28 May
    (31, 4, 0, 2, 2, &[(-1, -1, -1)]), // 13: 31 May
    (22, 6, 0, 5, 1, &[(-1, -1, -1)]), // 14: 22 Jul
    (29, 6, 0, 5, 1, &[(-1, -1, -1)]), // 15: 29 Jul
    (5, 7, 0, 5, 1, &[(-1, -1, -1)]), // 16: 5 Aug
    (9, 7, 0, 2, 2, &[(-1, -1, -1)]), // 17: 9 Aug
    (13, 7, 0, 6, 1, &[(-1, -1, -1)]), // 18: 13 Aug
    (19, 7, 0, 5, 1, &[(-1, -1, -1)]), // 19: 19 Aug
    (27, 7, 0, 6, 1, &[(-1, -1, -1)]), // 20: 27 Aug
    (30, 7, 0, 2, 2, &[(-1, -1, -1)]), // 21: 30 Aug
    (6, 8, 0, 2, 2, &[(-1, -1, -1)]), // 22: 6 Sep
    (20, 8, 0, 2, 2, &[(-1, -1, -1)]), // 23: 20 Sep
    (23, 8, 0, 5, 1, &[(-1, -1, -1)]), // 24: 23 Sep
    (1, 9, 0, 6, 1, &[(-1, -1, -1)]), // 25: 1 Oct
    (14, 9, 0, 5, 1, &[(-1, -1, -1)]), // 26: 14 Oct
    (21, 9, 0, 5, 1, &[(-1, -1, -1)]), // 27: 21 Oct
    (28, 9, 0, 5, 1, &[(-1, -1, -1)]), // 28: 28 Oct
    (5, 10, 0, 6, 1, &[(-1, -1, -1)]), // 29: 5 Nov
    (12, 10, 0, 6, 1, &[]), // 30: 12 Nov
];
