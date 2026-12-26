use super::*;

/// the Serie B schedule: 38 rounds (20 clubs), from 29 August to 14 May, on the same weekday (6) except one (6
/// January); in nearly all, two matches in each of two TV slots (days 4 and 0, slot 2). The play-off match as in the
/// Serie A, on 15 and 21 May
/// Original: `ItaSerB::create_schedule` (0x645af0, ita_ser_b.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ita_ser_b_create_schedule(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> u32 {
    italian_schedule(League(this), stage, rounds, extra, league, &SERIE_B_WITH_TIEBREAK)
}

/// `ItaSerB::update_for_date(today, full)` (slot +0x14): the Serie B day. Like the Serie A one, with the fixed Serie B
/// bands (the champion, 3 more promotion places so 4 go up, and the 4 relegated of 20) and without stopping at the
/// first pair: each tied pair of neighbours on a boundary is ordered by head-to-head
/// (`exe::ita_league_sort_clubs_level_on_points`: push edi, the points in the low word and the rest of `full` in the
/// high bits, which `exe::ita_league_sort_clubs_level_on_points` does not read; mov ecx -> thiscall, ret 4); if there
/// is any, the tie-break stage (`.stage_count()` = 1, `.stages()` = malloc of 4, virtual `comp_vtable::ADVANCE_STAGE`).
/// With none: `.complete()` = 0, `.tiebreak_matches()` = 0 and virtual `league_vtable::UPDATE_POSITIONS_AND_STATUS`.
/// Original: `ItaSerB::update_for_date` (0x647050, ita_ser_b.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn ita_ser_b_update_for_date(this: u32, today: u32, full: u32) -> u32 {
    let this = League(this);
    let r = exe::league_update_for_date(this, today, full) as u32;
    if this.complete() == 0 || this.stage_count() != 0 || full == 0 || this.tiebreak_matches() == 0 {
        return r;
    }
    let z = serie_b_zones();
    this.set_season_closed(0);
    covered!("cql_4 serie b end");
    let mut found = false;
    let mut i: i16 = 0;
    while (i as i32) < this.club_count() as i32 - 1 {
        let l = LeagueTableRow(ita_ser_a_table_row(this, i as u32));
        let points = l.points();
        if points == read_i16(l.addr() + league_table_row::POINTS + 0x3b) && z[(i as u32).min(63) as usize] != z[(i as u32 + 1).min(63) as usize] { // cql4: the Serie B pair at the boundary
            found = true;
            exe::ita_league_sort_clubs_level_on_points(this, points as u16 as u32);
        }
        i = i.wrapping_add(1);
    }
    if found {
        this.set_stage_count(1);
        let v = exe::crt_malloc(4);
        this.set_stages(v);
        let proxima: unsafe extern "thiscall" fn(u32) = core::mem::transmute((read_usize(read_usize(this.addr()) + comp_vtable::ADVANCE_STAGE)) as usize);
        proxima(this.addr());
        return r;
    }
    this.set_complete(0);
    this.set_tiebreak_matches(0);
    let status: unsafe extern "thiscall" fn(u32) = core::mem::transmute((read_usize(read_usize(this.addr()) + league_vtable::UPDATE_POSITIONS_AND_STATUS)) as usize);
    status(this.addr());
    r
}

/// `ita_league_sort_clubs_level_on_points(points)` (also called by the Serie A one): clubs level on points are ordered
/// by the head-to-head among them and the table positions are renumbered. Builds the head-to-head at +4 of each row
/// (League::build_h2h_table `exe::league_rank_by_head_to_head`: push `.table()`; mov ecx, this -> thiscall, ret 4),
/// finds the block of rows with those points (the first one and how many; the table is already sorted by points), sorts
/// the block by the head-to-head comparison (qsort `exe::crt_qsort` with `league_compare_table_rows_h2h`, rows of 0x3b:
/// push; add esp, 0x10 -> cdecl; with no row, qsort receives 0 and 0) and renumbers the position (+4) of all rows.
/// Original: `ita_league_sort_clubs_level_on_points` (0x6471a0, ita_ser_b.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn ita_league_sort_clubs_level_on_points(this: u32, points: u32) {
    let this = League(this);
    exe::league_rank_by_head_to_head(this, this.table());
    let n = this.club_count();
    let mut first = 0u32;
    let mut how_many: u32 = 0;
    if n > 0 {
        let mut l = this.table();
        for _ in 0..n as i32 {
            if read_i16(l + league_table_row::POINTS) == points as u16 as i16 {
                if first == 0 {
                    first = l;
                }
                how_many = how_many.wrapping_add(1);
            }
            l += 0x3b;
        }
    }
    exe::crt_qsort(first, (how_many as u16 as i16 as i32) as u32, 0x3b, 0x683410); // cql4: the block of tied clubs
    let mut i: i16 = 0;
    while i < this.club_count() {
        write_u8(ita_ser_a_table_row(this, i as u32) + 4, i as u8);
        i += 1;
    }
}

/// Serie B: discipline 0x11, only the league, the real 2001/02 fixture list
/// Original: `ItaSerB::ItaSerB` (0x645810, ita_ser_b.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ita_ser_b(this: u32, year: u32, record: u32) -> u32 {
    construct_italian_division(League(this), year, record, &SERIE_B_DIVISION)
}

/// the 2001/02 Serie B: the 380 matches (38 rounds of 10) fixed, with the same rule
/// Original: `ItaSerB::set_up_fixed_fixtures` (0x647230, ita_ser_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_b_set_up_fixed_fixtures(this: u32) {
    set_up_fixed_fixtures(League(this), &SERIE_B_FIXTURES, 0x9ea384, 0x39a)
}

/// Serie B (20): the top 4 go up to A, the bottom 4 go down to C1; the rest as in A (tie-break match too)
/// Original: `ItaSerB::set_up_rules` (0x6468a0, ita_ser_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_b_set_up_rules(this: u32) -> u32 {
    covered!("cqi_6 serie b rules");
    ita_ser_a_apply_league_rules(League(this), &serie_b_rules(this))
}

/// Serie B has 20 clubs; prize fund of 70,000 per place; no TV money
/// Original: `ItaSerB::create_table` (0x646780, ita_ser_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_b_create_table(this: u32) -> u32 {
    match ita_ser_a_fill_league_table(League(this), 0x14, 0x9ea384, 0x19d, KEY_CLUB_COMP_ITALIAN_SERIE_B) {
        Some(true) => {}
        _ => return 0,
    }
    set_prize_fund(League(this), 0x11170);
    1
}

/// The season turnover of Serie B: the season archived, the table and the dates cleared, the stage array dropped, the
/// year plus one, then the rules, the 20 Serie B clubs, the fixtures and the order rebuilt; then the predicted
/// positions, the board expectations and the referee renewal.
///
/// `league::SEASON_CLOSED` = 0; the table freed (League::free_table `exe::league_free_table`, thiscall(this, 0), ret 4);
/// `.round_dates()` freed (`exe::crt_free`) and zeroed; with statistics, Comp_Stats::archive_season_and_reset
/// (`exe::comp_stats_archive_season_and_reset`, thiscall(stats, 1), ret 4); the stage array (`.stages()`) freed when
/// there is one, without destroying the stage objects (Serie B has none [inference]), and zeroed, `league::STAGE_COUNT`
/// = 0; the year up by one; `league::CURRENT_STAGE` = −1; and `league::SEASON_CLOSED` = 1 (as Serie A's turnover
/// also does; the other sisters leave 0; a possible defect of the original [inference: the end of the next season may
/// be taken as already closed]).
///
/// Then, each with its own box (ita_ser_b.cpp, lines 0x20c, 0x213, 0x219 and 0x220) when it returns 0: the rules
/// (virtual `comp_vtable::SET_UP_RULES`), the table (ItaSerB::create_table 0x646780, thiscall, ret 0: the 20 Serie B
/// clubs and a prize fund from 70000), the fixtures (League::create_fixtures `exe::league_create_fixtures`) and the
/// order (League::sort_table `exe::league_sort_table`, thiscall(this, 0), ret 4); then `set_expectations_and_renew_officials`
/// after the predicted positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`), whose eax (the referee renewal's)
/// it returns. After a box the copy returns 0 (the original returns the box's eax; the turnover's caller does not read
/// it).
/// Original: `ItaSerB::start_new_season` (0x646960, ita_ser_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_b_start_new_season(this: u32) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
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
    if this.stages() != 0 {
        exe::crt_free(this.stages());
    }
    let a = this.year();
    this.set_year(a.wrapping_add(1)); // mwf10: the year of Serie B
    this.set_stages(0);
    write_u32(this.addr() + league::STAGE_COUNT, 0);
    write_i32(this.addr() + league::CURRENT_STAGE, -1);
    this.set_season_closed(1);
    covered!("mwf_10 serie b rollover");
    if bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_UP_RULES) == 0 {
        show_error_at(0x9ea384, 0x20c);
        return 0;
    }
    let table: unsafe extern "thiscall" fn(u32) -> u32 = core::mem::transmute(FN_ITASERB_CREATE_TABLE as usize);
    if table(this.addr()) == 0 {
        show_error_at(0x9ea384, 0x213);
        return 0;
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(0x9ea384, 0x219);
        return 0;
    }
    if exe::league_sort_table(this, 0) == 0 {
        show_error_at(0x9ea384, 0x220);
        return 0;
    }
    bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_PREDICTED_POSITIONS);
    set_expectations_and_renew_officials(this)
}

/// Comparer for `ita_ser_b_start_new_season`: only the original runs (it frees and rebuilds the league); the year must
/// go up by one.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_b_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_ITA_SER_B_START_NEW_SEASON as u32);
    compare_state_league_new_season("ita_ser_b_start_new_season", League(this), || o(this))
}

/// Destroys the Italian Serie B (`drop_plain_league` with the vtable 0x96c480).
/// Original: `ItaSerB::~ItaSerB` (0x645a60, ita_ser_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_ita_ser_b(this: u32) {
    drop_plain_league((League(this)).addr(), 0x96c480);
}

/// The scalar deleting destructor of the Italian Serie B (`delete_through`).
/// Original: `ItaSerB::scalar_deleting_destructor` (0x645a40, ita_ser_b.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_ita_ser_b(this: u32, flags: u32) -> u32 {
    delete_through(this, flags, 0x645a60)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_ita_ser_b(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_DROP_ITA_SER_B as u32)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_ita_ser_b(this: u32, flags: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_DELETE_ITA_SER_B as u32)(this, flags)
}

/// The next stage of Serie B: as Serie A's (`state_league_advance_stage`), with the box of `ita_ser_b.cpp` line 0x23d
/// and the Serie B play-off (`ItaSerB::create_tiebreak_playoff_stage`).
/// Original: `ItaSerB::advance_stage` (0x646b20, ita_ser_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_b_advance_stage(this: u32) {
    covered!("rx12_14 serie b next stage");
    state_league_advance_stage(League(this), 0x9ea384, 0x23d, 0x646bb0);
}

/// Comparer for `ita_ser_b_advance_stage`: side by side on the current stage when no play-off is built; else only the
/// original.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_b_advance_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ITA_SER_B_ADVANCE_STAGE as u32);
    ita_ser_c1a_compare_advance_stage("ita_ser_b_advance_stage", League(this), || o(this), || ita_ser_b_advance_stage(this))
}

/// The Serie B tie-break play-off: two clubs level on points in different bands (the title, the promotion places, the
/// four relegated: `serie_b_zones`) play off for the place, as `create_italian_tiebreak_playoff` (the box at line
/// 0x28e). Unlike Serie A's, with no tie the positions are not recomputed (the play-off is only built after a tie was
/// found, so the branch does not run).
/// Original: `ItaSerB::create_tiebreak_playoff_stage` (0x646bb0, ita_ser_b.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_ser_b_create_tiebreak_playoff_stage(this: u32) {
    create_italian_tiebreak_playoff(League(this), &serie_b_zones(), 0x9ea384, 0x28e, false); // rx12_15: the Serie B bands
}

/// Comparer for `ita_ser_b_create_tiebreak_playoff_stage` (`compare_italian_tiebreak_playoff` with the Serie B bands).
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_b_create_tiebreak_playoff_stage(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ITA_SER_B_CREATE_TIEBREAK_PLAYOFF_STAGE as u32);
    compare_italian_tiebreak_playoff("ita_ser_b_create_tiebreak_playoff_stage", League(this), &serie_b_zones(), || o(this));
}

/// The staff records by a club's status in Serie B. In the league (stage 0xff) the common routine
/// (`exe::league_update_staff_records_for_status` with the stage −1, the other arguments as they came), whose result it
/// returns.
///
/// In the tie-break play-off the winner (status 1) is put at the top of the pair: going down the table (a signed word
/// count) to the club's row k, when the row above (k − 1, only for k > 0) holds one of the game's clubs
/// (`fixture::HOME_CLUB`, `fixture::AWAY_CLUB` of `game`), rows k and k − 1 are swapped (`swap_table_rows`) and given
/// their positions (`league_table_row::POSITION` k and k − 1); otherwise, when the row below (k + 1, read even past the
/// last row, a defect of the original) holds one of them, rows k and k + 1 keep their places with the positions k and k
/// + 1; either way both rows get the status 0xff (not decided) and the search ends. Then, once no row has the status 1,
/// the season closes: no tie-break matches (`league::TIEBREAK_MATCHES` = 0), the stage reopened (`league::COMPLETE` =
/// 0) for the positions and statuses (virtual `league_vtable::UPDATE_POSITIONS_AND_STATUS`) and the completion check
/// (virtual `comp_vtable::CHECK_COMPLETE`(0, 0)), then closed again (1). The play-off always returns −1; a loser (any
/// other status) changes nothing. Unlike Serie A's, the table is not sorted first.
/// Original: `ItaSerB::update_staff_records_for_status` (0x646e70, ita_ser_b.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn ita_ser_b_update_staff_records_for_status(this: u32, club: u32, status: u32, stage: u32, a4: u32, game: u32, a6: u32) -> u32 {
    let game = Fixture(game);
    if stage as u8 == 0xff {
        covered!("rx12_15 serie b staff records");
        return exe::league_update_staff_records_for_status(this, club, status, 0xffff_ffff, a4, game, a6);
    }
    if status as u8 != 1 {
        return 0xffff_ffff;
    }
    covered!("rx12_15 serie b play-off winner");
    let l = League(this);
    let in_game = |c: u32| c == game.home_club().addr() || c == game.away_club().addr();
    let row = |k: i16| l.table() + (k as i32 as u32).wrapping_mul(league_table_row::SIZE);
    let mut k: i16 = 0;
    while k < l.club_count() {
        if read_usize(row(k)) == club {
            if k > 0 && in_game(read_usize(row(k - 1))) {
                swap_table_rows(row(k), row(k - 1)); // rx12_15: the winner goes above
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
    let n = l.club_count();
    if (0..n.max(0)).any(|k| read_u8(row(k) + league_table_row::STATUS) == 1) {
        return 0xffff_ffff;
    }
    l.set_tiebreak_matches(0);
    l.set_complete(0);
    bra_nat_first_call_virtual_no_args(this, league_vtable::UPDATE_POSITIONS_AND_STATUS);
    let check: unsafe extern "thiscall" fn(u32, u32, u32) -> u32 = core::mem::transmute((read_usize(read_usize(this) + comp_vtable::CHECK_COMPLETE)) as usize);
    check(this, 0, 0);
    l.set_complete(1);
    0xffff_ffff
}

/// Comparer for `ita_ser_b_update_staff_records_for_status`: only the original (it adds records, or reorders the table
/// and recomputes the statuses); in the play-off the result must be −1.
pub(crate) unsafe extern "thiscall" fn compare_ita_ser_b_update_staff_records_for_status(this: u32, club: u32, status: u32, stage: u32, a4: u32, game: u32, a6: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32) -> u32>(IDX_ITA_SER_B_UPDATE_STAFF_RECORDS_FOR_STATUS as u32)(this, club, status, stage, a4, game, a6);
    SCOREBOARD.record(stage as u8 == 0xff || r == 0xffff_ffff, || format!("ita_ser_b_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {}) original={}", this, club, status as u8, stage as u8 as i8, r as i32));
    r
}
